use super::common::{next_step, push_frames, to_mono, CaptureStep, IDLE_POLL_MS};
use super::{system_tap_open, tap_limit, CaptureHandle, RECORD_TAP};
use crate::audio::analyzer::Analyzer;
use crate::contract::BeatFrame;
use crate::error::{AppError, Result};
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const BLOCK_ALIGN: usize = 8;

pub fn start(latest: Arc<Mutex<BeatFrame>>) -> Result<CaptureHandle> {
    use std::sync::mpsc;

    let paused = Arc::new(AtomicBool::new(true));
    let (ready_tx, ready_rx) = mpsc::channel::<std::result::Result<(), String>>();
    let flag = paused.clone();
    std::thread::Builder::new()
        .name("noxglow-pipewire".into())
        .spawn(move || {
            let mut reported = false;
            loop {
                match run_capture(&latest, &flag, &ready_tx, &mut reported) {
                    Ok(()) => break,
                    Err(error) => {
                        if !reported {
                            let _ = ready_tx.send(Err(error.to_string()));
                            reported = true;
                        }
                        tracing::warn!(%error, "pipewire capture restarting");
                        std::thread::sleep(std::time::Duration::from_secs(2));
                    }
                }
            }
        })
        .map_err(|error| AppError::Audio(error.to_string()))?;
    match ready_rx.recv_timeout(std::time::Duration::from_secs(6)) {
        Ok(Ok(())) | Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
            Ok(CaptureHandle { paused })
        }
        Ok(Err(message)) => Err(AppError::Audio(message)),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            Err(AppError::Audio("capture thread exited".into()))
        }
    }
}

fn pick_tool() -> Option<(&'static str, Vec<String>)> {
    if which("pw-record") {
        return Some((
            "pw-record",
            vec![
                "--raw".into(),
                "--rate".into(),
                "48000".into(),
                "--channels".into(),
                "2".into(),
                "--format".into(),
                "f32".into(),
                "-P".into(),
                "{\"stream.capture.sink\": true}".into(),
                "-".into(),
            ],
        ));
    }
    if which("parecord") {
        return Some((
            "parecord",
            vec![
                "--rate=48000".into(),
                "--channels=2".into(),
                "--format=float32le".into(),
                "--device=@DEFAULT_MONITOR@".into(),
            ],
        ));
    }
    None
}

fn which(program: &str) -> bool {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path).any(|dir| {
        let candidate = dir.join(program);
        candidate.is_file() || candidate.with_extension("exe").is_file()
    })
}

fn run_capture(
    latest: &Arc<Mutex<BeatFrame>>,
    paused: &Arc<AtomicBool>,
    ready: &std::sync::mpsc::Sender<std::result::Result<(), String>>,
    reported: &mut bool,
) -> Result<()> {
    let (tool, args) = pick_tool()
        .ok_or_else(|| AppError::Audio("neither pw-record nor parecord is available".into()))?;
    let mut child = Command::new(tool)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| AppError::Audio(error.to_string()))?;
    if !*reported {
        let _ = ready.send(Ok(()));
        *reported = true;
        tracing::info!(tool, "system audio capture running");
    }
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| AppError::Audio("capture stdout unavailable".into()))?;
    let mut analyzer = Analyzer::new(48000.0);
    let mut buffer = vec![0u8; BLOCK_ALIGN * 1024];
    let mut mono: Vec<f32> = Vec::with_capacity(4096);
    let mut streaming = true;
    loop {
        let paused_now = paused.load(Ordering::Relaxed);
        match next_step(paused_now, streaming) {
            CaptureStep::Read => {}
            CaptureStep::Pause => {
                std::thread::sleep(std::time::Duration::from_millis(IDLE_POLL_MS));
                if paused.load(Ordering::Relaxed) {
                    let _ = child.kill();
                    streaming = false;
                    tracing::debug!("pipewire capture paused");
                }
                continue;
            }
            CaptureStep::Idle => {
                std::thread::sleep(std::time::Duration::from_millis(IDLE_POLL_MS));
                continue;
            }
            CaptureStep::Resume => {
                let (tool, args) = pick_tool().ok_or_else(|| {
                    AppError::Audio("neither pw-record nor parecord is available".into())
                })?;
                child = Command::new(tool)
                    .args(&args)
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .spawn()
                    .map_err(|error| AppError::Audio(error.to_string()))?;
                stdout = child
                    .stdout
                    .take()
                    .ok_or_else(|| AppError::Audio("capture stdout unavailable".into()))?;
                analyzer = Analyzer::new(48000.0);
                streaming = true;
                tracing::debug!("pipewire capture resumed");
            }
        }
        match stdout.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                let usable = read - (read % BLOCK_ALIGN);
                if usable == 0 {
                    continue;
                }
                if system_tap_open() {
                    if let Ok(mut tap) = RECORD_TAP.lock() {
                        if let Some(samples) = tap.as_mut() {
                            push_frames(samples, &buffer[..usable], BLOCK_ALIGN, tap_limit());
                        }
                    }
                }
                crate::tv::audio::push(&buffer[..usable], BLOCK_ALIGN);
                mono.clear();
                to_mono(&buffer[..usable], BLOCK_ALIGN, &mut mono);
                for frame in analyzer.push(&mono) {
                    if let Ok(mut slot) = latest.lock() {
                        *slot = frame;
                    }
                }
            }
            Err(error) => {
                let _ = child.kill();
                return Err(AppError::Audio(error.to_string()));
            }
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    Err(AppError::Audio("capture process exited".into()))
}

pub(crate) fn app_tap_start() {
    std::thread::Builder::new()
        .name("noxglow-pipewire-app-tap".into())
        .spawn(|| {
            let target = find_app_target().unwrap_or_else(|| "@DEFAULT_SINK@".into());
            let mut child = match Command::new("pw-record")
                .args([
                    "--raw",
                    "--rate",
                    "48000",
                    "--channels",
                    "2",
                    "--format",
                    "f32",
                    "--target",
                    &target,
                    "-",
                ])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .spawn()
            {
                Ok(child) => child,
                Err(error) => {
                    tracing::warn!(%error, "per-app pipewire capture unavailable, using system audio");
                    return;
                }
            };
            let mut stdout = match child.stdout.take() {
                Some(stdout) => stdout,
                None => return,
            };
            tracing::info!(target, "recording audio from the playing app only");
            let mut buffer = vec![0u8; BLOCK_ALIGN * 1024];
            loop {
                match stdout.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(read) => {
                        let usable = read - (read % BLOCK_ALIGN);
                        if usable == 0 {
                            continue;
                        }
                        if let Ok(mut tap) = RECORD_TAP.lock() {
                            if let Some(samples) = tap.as_mut() {
                                push_frames(
                                    samples,
                                    &buffer[..usable],
                                    BLOCK_ALIGN,
                                    tap_limit(),
                                );
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            let _ = child.kill();
        })
        .ok();
}

pub(crate) fn find_app_target() -> Option<String> {
    let dump = Command::new("pw-dump")
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    let value: serde_json::Value = serde_json::from_slice(&dump.stdout).ok()?;
    app_target_from_dump(&value)
}

pub(crate) fn app_target_from_dump(value: &serde_json::Value) -> Option<String> {
    let objects = value.as_array()?;
    for object in objects {
        let info = object.get("info")?;
        let props = info.get("props")?;
        if props.get("media.class")?.as_str()? != "Stream/Output/Audio" {
            continue;
        }
        let node = object.get("id")?.as_u64()?;
        return Some(node.to_string());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_target_picks_first_output_stream() {
        let value = serde_json::json!([
            {"id": 30, "info": {"props": {"media.class": "Audio/Sink"}}},
            {"id": 41, "info": {"props": {"media.class": "Stream/Output/Audio"}}},
            {"id": 42, "info": {"props": {"media.class": "Stream/Output/Audio"}}}
        ]);
        assert_eq!(app_target_from_dump(&value).as_deref(), Some("41"));
    }

    #[test]
    fn app_target_is_none_without_streams() {
        let value = serde_json::json!([
            {"id": 30, "info": {"props": {"media.class": "Audio/Sink"}}}
        ]);
        assert!(app_target_from_dump(&value).is_none());
        assert!(app_target_from_dump(&serde_json::Value::Null).is_none());
    }

    #[test]
    fn tool_args_request_sink_monitor() {
        let tool = pick_tool();
        if let Some((name, args)) = tool {
            if name == "pw-record" {
                assert!(args.iter().any(|arg| arg.contains("stream.capture.sink")));
                assert!(args.iter().any(|arg| arg == "f32"));
            }
        }
    }
}
