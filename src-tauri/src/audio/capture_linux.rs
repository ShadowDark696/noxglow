use super::common::{
    next_step, now_ms, push_frames, restart_delay_ms, run_was_healthy, stalled, to_mono,
    usable_bytes, CaptureStep, IDLE_POLL_MS,
};
use super::{system_tap_open, tap_limit, CaptureHandle, RECORD_TAP};
use crate::audio::analyzer::Analyzer;
use crate::contract::BeatFrame;
use crate::error::{AppError, Result};
use std::io::Read;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const BLOCK_ALIGN: usize = 8;

static APP_TAP_ACTIVE: AtomicBool = AtomicBool::new(false);
static APP_TAP_CHILD: Mutex<Option<Child>> = Mutex::new(None);

pub(crate) fn app_tap_active() -> bool {
    APP_TAP_ACTIVE.load(Ordering::Relaxed)
}

pub fn start(latest: Arc<Mutex<BeatFrame>>) -> Result<CaptureHandle> {
    use std::sync::mpsc;

    let paused = Arc::new(AtomicBool::new(true));
    let (ready_tx, ready_rx) = mpsc::channel::<std::result::Result<(), String>>();
    let flag = paused.clone();
    std::thread::Builder::new()
        .name("noxglow-pipewire".into())
        .spawn(move || {
            let mut reported = false;
            let mut failures = 0u32;
            loop {
                let began = std::time::Instant::now();
                match run_capture(&latest, &flag, &ready_tx, &mut reported) {
                    Ok(()) => break,
                    Err(error) => {
                        if !reported {
                            let _ = ready_tx.send(Err(error.to_string()));
                            reported = true;
                        }
                        if run_was_healthy(began.elapsed().as_millis() as u64) {
                            failures = 0;
                        }
                        let delay = restart_delay_ms(failures);
                        failures = failures.saturating_add(1);
                        tracing::warn!(%error, delay_ms = delay, "pipewire capture restarting");
                        std::thread::sleep(Duration::from_millis(delay));
                    }
                }
            }
        })
        .map_err(|error| AppError::Audio(error.to_string()))?;
    match ready_rx.recv_timeout(Duration::from_secs(6)) {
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

type ChildSlot = Arc<Mutex<Option<Child>>>;

struct Watchdog {
    done: Arc<AtomicBool>,
}

impl Drop for Watchdog {
    fn drop(&mut self) {
        self.done.store(true, Ordering::Relaxed);
    }
}

fn spawn_capture(slot: &ChildSlot, tool: &str, args: &[String]) -> Result<ChildStdout> {
    let mut child = Command::new(tool)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| AppError::Audio(error.to_string()))?;
    let stdout = match child.stdout.take() {
        Some(stdout) => stdout,
        None => {
            let _ = child.kill();
            return Err(AppError::Audio("capture stdout unavailable".into()));
        }
    };
    match slot.lock() {
        Ok(mut guard) => *guard = Some(child),
        Err(_) => return Err(AppError::Audio("capture slot poisoned".into())),
    }
    Ok(stdout)
}

fn kill_capture(slot: &ChildSlot) {
    let child = slot.lock().ok().and_then(|mut guard| guard.take());
    if let Some(mut child) = child {
        let _ = child.kill();
        let _ = child.wait();
    }
}

fn spawn_watchdog(
    slot: ChildSlot,
    last_sample: Arc<AtomicU64>,
    paused: Arc<AtomicBool>,
) -> Watchdog {
    let done = Arc::new(AtomicBool::new(false));
    let stop = done.clone();
    std::thread::Builder::new()
        .name("noxglow-pipewire-watchdog".into())
        .spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(IDLE_POLL_MS));
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                if stalled(
                    last_sample.load(Ordering::Relaxed),
                    now_ms(),
                    true,
                    paused.load(Ordering::Relaxed),
                ) {
                    tracing::warn!("pipewire capture stalled, reopening the stream");
                    kill_capture(&slot);
                    break;
                }
            }
        })
        .ok();
    Watchdog { done }
}

fn run_capture(
    latest: &Arc<Mutex<BeatFrame>>,
    paused: &Arc<AtomicBool>,
    ready: &std::sync::mpsc::Sender<std::result::Result<(), String>>,
    reported: &mut bool,
) -> Result<()> {
    let (tool, args) = pick_tool()
        .ok_or_else(|| AppError::Audio("neither pw-record nor parecord is available".into()))?;
    let slot: ChildSlot = Arc::new(Mutex::new(None));
    let last_sample = Arc::new(AtomicU64::new(now_ms()));
    let _watchdog = spawn_watchdog(slot.clone(), last_sample.clone(), paused.clone());
    let mut stdout = spawn_capture(&slot, tool, &args)?;
    if !*reported {
        let _ = ready.send(Ok(()));
        *reported = true;
        tracing::info!(tool, "system audio capture running");
    }
    let mut analyzer = Analyzer::new(48000.0);
    let mut buffer = vec![0u8; BLOCK_ALIGN * 1024];
    let mut mono: Vec<f32> = Vec::with_capacity(4096);
    let mut streaming = true;
    loop {
        let paused_now = paused.load(Ordering::Relaxed);
        match next_step(paused_now, streaming) {
            CaptureStep::Read => {}
            CaptureStep::Pause => {
                std::thread::sleep(Duration::from_millis(IDLE_POLL_MS));
                if paused.load(Ordering::Relaxed) {
                    kill_capture(&slot);
                    streaming = false;
                    tracing::debug!("pipewire capture paused");
                }
                continue;
            }
            CaptureStep::Idle => {
                std::thread::sleep(Duration::from_millis(IDLE_POLL_MS));
                continue;
            }
            CaptureStep::Resume => {
                let (tool, args) = pick_tool().ok_or_else(|| {
                    AppError::Audio("neither pw-record nor parecord is available".into())
                })?;
                stdout = spawn_capture(&slot, tool, &args)?;
                analyzer = Analyzer::new(48000.0);
                last_sample.store(now_ms(), Ordering::Relaxed);
                streaming = true;
                tracing::debug!("pipewire capture resumed");
            }
        }
        match stdout.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                let usable = usable_bytes(read, BLOCK_ALIGN);
                if usable == 0 {
                    continue;
                }
                last_sample.store(now_ms(), Ordering::Relaxed);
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
                kill_capture(&slot);
                return Err(AppError::Audio(error.to_string()));
            }
        }
    }
    kill_capture(&slot);
    Err(AppError::Audio("capture process exited".into()))
}

fn app_tap_args(tool: &str, target: Option<&str>) -> Vec<String> {
    if tool == "parecord" {
        return vec![
            "--rate=48000".into(),
            "--channels=2".into(),
            "--format=float32le".into(),
            format!("--device={}", target.unwrap_or("@DEFAULT_MONITOR@")),
        ];
    }
    vec![
        "--raw".into(),
        "--rate".into(),
        "48000".into(),
        "--channels".into(),
        "2".into(),
        "--format".into(),
        "f32".into(),
        "--target".into(),
        target.unwrap_or("@DEFAULT_SINK@").into(),
        "-".into(),
    ]
}

fn app_tap_command(target: Option<&str>) -> Option<(&'static str, Vec<String>)> {
    if which("pw-record") {
        return Some(("pw-record", app_tap_args("pw-record", target)));
    }
    if which("parecord") {
        return Some(("parecord", app_tap_args("parecord", target)));
    }
    None
}

pub(crate) fn app_tap_stop() {
    APP_TAP_ACTIVE.store(false, Ordering::Relaxed);
    let child = APP_TAP_CHILD.lock().ok().and_then(|mut slot| slot.take());
    if let Some(mut child) = child {
        let _ = child.kill();
        let _ = child.wait();
    }
}

pub(crate) fn app_tap_start() {
    if app_tap_active() {
        return;
    }
    std::thread::Builder::new()
        .name("noxglow-pipewire-app-tap".into())
        .spawn(|| {
            let target = find_app_target();
            let Some((tool, args)) = app_tap_command(target.as_deref()) else {
                tracing::warn!("no pipewire or pulseaudio tool for the playing app, using system audio");
                return;
            };
            let mut child = match Command::new(tool)
                .args(&args)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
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
            if let Ok(mut slot) = APP_TAP_CHILD.lock() {
                *slot = Some(child);
            }
            APP_TAP_ACTIVE.store(true, Ordering::Relaxed);
            tracing::info!(target = target.as_deref().unwrap_or("default"), "recording audio from the playing app only");
            let mut buffer = vec![0u8; BLOCK_ALIGN * 1024];
            loop {
                match stdout.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(read) => {
                        let usable = usable_bytes(read, BLOCK_ALIGN);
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
            app_tap_stop();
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
    fn app_tap_args_follow_the_chosen_tool() {
        let pipewire = app_tap_args("pw-record", Some("41"));
        assert!(pipewire.iter().any(|arg| arg == "41"));
        assert!(pipewire.iter().any(|arg| arg == "--target"));
        let pulse = app_tap_args("parecord", Some("41"));
        assert!(pulse.iter().any(|arg| arg == "--device=41"));
        let default = app_tap_args("parecord", None);
        assert!(default
            .iter()
            .any(|arg| arg == "--device=@DEFAULT_MONITOR@"));
        let default_pipewire = app_tap_args("pw-record", None);
        assert!(default_pipewire.iter().any(|arg| arg == "@DEFAULT_SINK@"));
    }

    #[test]
    fn the_app_tap_marks_the_system_tap_closed() {
        assert!(!app_tap_active());
        APP_TAP_ACTIVE.store(true, Ordering::Relaxed);
        assert!(app_tap_active());
        app_tap_stop();
        assert!(!app_tap_active());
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
