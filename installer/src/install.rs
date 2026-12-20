use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant, SystemTime};

use tao::event_loop::EventLoopProxy;

use crate::Signal;

const PAYLOAD: &[u8] = include_bytes!(env!("NOXGLOW_PAYLOAD"));
const TICK: Duration = Duration::from_millis(120);

fn app_bytes() -> f64 {
    env!("NOXGLOW_APP_BYTES")
        .parse::<f64>()
        .unwrap_or(36_000_000.0)
}

pub fn install_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("Noxglow")
}

pub fn app_exe() -> PathBuf {
    install_dir().join("noxglow.exe")
}

fn write_payload() -> std::io::Result<PathBuf> {
    let path = std::env::temp_dir().join(format!("noxglow-setup-{}.exe", std::process::id()));
    std::fs::write(&path, PAYLOAD)?;
    Ok(path)
}

pub fn eased(elapsed: Duration) -> f64 {
    0.9 * (1.0 - (-elapsed.as_secs_f64() / 5.0).exp())
}

pub fn written(started: SystemTime) -> f64 {
    let Ok(meta) = std::fs::metadata(app_exe()) else {
        return 0.0;
    };
    let fresh = meta.modified().map(|time| time >= started).unwrap_or(false);
    if !fresh {
        return 0.0;
    }
    (meta.len() as f64 / app_bytes()).min(1.0)
}

pub fn progress(elapsed: Duration, written: f64) -> f64 {
    eased(elapsed).max(written * 0.95).min(0.97)
}

pub fn stage(value: f64) -> &'static str {
    match value {
        v if v < 0.08 => "prepare",
        v if v < 0.8 => "copy",
        v if v < 0.95 => "shortcuts",
        _ => "finish",
    }
}

fn forwarded_args_from(args: &[OsString]) -> Vec<OsString> {
    let mut forwarded = Vec::new();
    let mut index = 0;
    while index < args.len() {
        let token = args[index].to_string_lossy();
        if token.eq_ignore_ascii_case("/ARGS") {
            forwarded.push(args[index].clone());
            forwarded.extend(args[index + 1..].iter().cloned());
            break;
        }
        if ["/UPDATE", "/R", "/NS"]
            .iter()
            .any(|flag| token.eq_ignore_ascii_case(flag))
        {
            forwarded.push(args[index].clone());
        }
        index += 1;
    }
    forwarded
}

fn forwarded_args() -> Vec<OsString> {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    forwarded_args_from(&args)
}

fn payload_arguments(shortcut: bool, extra: &[OsString]) -> Vec<OsString> {
    let mut args = vec![OsString::from("/S")];
    let has_no_shortcut = extra
        .iter()
        .any(|arg| arg.to_string_lossy().eq_ignore_ascii_case("/NS"));
    if !shortcut && !has_no_shortcut {
        args.push(OsString::from("/NS"));
    }
    args.extend(extra.iter().cloned());
    args
}

fn watch(proxy: &EventLoopProxy<Signal>, mut child: std::process::Child) -> Result<(), String> {
    let clock = Instant::now();
    let started = SystemTime::now() - Duration::from_secs(1);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => {
                return Err(format!("code {}", status.code().unwrap_or(-1)));
            }
            Ok(None) => {
                let value = progress(clock.elapsed(), written(started));
                let _ = proxy.send_event(Signal::Progress(value, stage(value)));
                std::thread::sleep(TICK);
            }
            Err(error) => return Err(error.to_string()),
        }
    }
}

pub fn run(proxy: EventLoopProxy<Signal>, shortcut: bool) {
    let extra = forwarded_args();
    std::thread::spawn(move || {
        let outcome = write_payload()
            .map_err(|error| error.to_string())
            .and_then(|path| {
                let result = Command::new(&path)
                    .args(payload_arguments(shortcut, &extra))
                    .spawn()
                    .map_err(|error| error.to_string())
                    .and_then(|child| watch(&proxy, child));
                let _ = std::fs::remove_file(&path);
                result
            });
        let signal = match outcome {
            Ok(()) => Signal::Done,
            Err(reason) => Signal::Failed(reason),
        };
        let _ = proxy.send_event(signal);
    });
}

pub fn demo(proxy: EventLoopProxy<Signal>) {
    std::thread::spawn(move || {
        let clock = Instant::now();
        while clock.elapsed() < Duration::from_secs(6) {
            let share = clock.elapsed().as_secs_f64() / 6.0;
            let value = progress(clock.elapsed(), share);
            let _ = proxy.send_event(Signal::Progress(value, stage(value)));
            std::thread::sleep(TICK);
        }
        let _ = proxy.send_event(Signal::Done);
    });
}

pub fn silent() -> bool {
    let Ok(path) = write_payload() else {
        return false;
    };
    let extra = forwarded_args();
    let result = Command::new(&path)
        .args(payload_arguments(true, &extra))
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    let _ = std::fs::remove_file(&path);
    result
}

pub fn classic() -> bool {
    let args: Vec<OsString> = std::env::args_os()
        .skip(1)
        .filter(|arg| arg.to_string_lossy() != "--demo")
        .collect();
    write_payload()
        .and_then(|path| Command::new(path).args(args).spawn())
        .is_ok()
}

pub fn launch() -> bool {
    Command::new(app_exe()).spawn().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_never_claims_the_finish_line() {
        assert!(progress(Duration::from_secs(600), 1.0) < 1.0);
        assert!(progress(Duration::ZERO, 0.0) == 0.0);
        assert!(progress(Duration::from_millis(500), 0.6) >= 0.57);
    }

    #[test]
    fn stages_follow_the_bar() {
        assert_eq!(stage(0.0), "prepare");
        assert_eq!(stage(0.5), "copy");
        assert_eq!(stage(0.9), "shortcuts");
        assert_eq!(stage(0.97), "finish");
    }

    #[test]
    fn no_shortcut_asks_nsis_to_skip_it() {
        let none: Vec<OsString> = Vec::new();
        assert_eq!(payload_arguments(true, &none), vec![OsString::from("/S")]);
        assert_eq!(
            payload_arguments(false, &none),
            vec![OsString::from("/S"), OsString::from("/NS")]
        );
    }

    #[test]
    fn updater_flags_reach_the_embedded_installer() {
        let raw: Vec<OsString> = ["/P", "/UPDATE", "/R", "/ARGS", "--hidden"]
            .into_iter()
            .map(OsString::from)
            .collect();
        let extra = forwarded_args_from(&raw);
        assert_eq!(
            payload_arguments(true, &extra),
            ["/S", "/UPDATE", "/R", "/ARGS", "--hidden"]
                .into_iter()
                .map(OsString::from)
                .collect::<Vec<_>>()
        );
    }
}
