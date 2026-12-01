use crate::contract::TvCastStatus;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

const APK: &[u8] = include_bytes!("../../resources/NoxglowTV.apk");
const APK_VERSION: u32 = 1;
const PACKAGE: &str = "app.noxglow.tv";
const ACTIVITY: &str = "app.noxglow.tv/.MainActivity";
const DEBUG_PORT: u16 = 5555;

pub fn cast(host: &str, url: &str, cache: &Path) -> TvCastStatus {
    let Some(adb) = find_adb() else {
        return TvCastStatus::NoAdb;
    };
    let serial = format!("{host}:{DEBUG_PORT}");
    if let Err(status) = connect(&adb, &serial) {
        return status;
    }
    if needs_install(&adb, &serial) && !install(&adb, &serial, cache) {
        return TvCastStatus::Failed;
    }
    let opened = run(
        &adb,
        &[
            "-s",
            &serial,
            "shell",
            "am",
            "start",
            "-n",
            ACTIVITY,
            "-e",
            "url",
            &format!("'{url}'"),
        ],
    );
    match opened {
        Some(output) if !output.contains("Error") => TvCastStatus::Playing,
        _ => TvCastStatus::Failed,
    }
}

pub fn stop(host: &str) {
    if let Some(adb) = find_adb() {
        let serial = format!("{host}:{DEBUG_PORT}");
        run(&adb, &["-s", &serial, "shell", "am", "force-stop", PACKAGE]);
    }
}

fn connect(adb: &Path, serial: &str) -> Result<(), TvCastStatus> {
    start_server(adb);
    let answer = run(adb, &["connect", serial]).ok_or(TvCastStatus::Failed)?;
    if answer.contains("failed") || answer.contains("cannot") {
        return Err(TvCastStatus::Unreachable);
    }
    for _ in 0..6 {
        let state = run(adb, &["-s", serial, "get-state"]).unwrap_or_default();
        if state.contains("unauthorized") {
            return Err(TvCastStatus::NeedsApproval);
        }
        if state.trim() == "device" {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    Err(TvCastStatus::NeedsApproval)
}

fn needs_install(adb: &Path, serial: &str) -> bool {
    let report =
        run(adb, &["-s", serial, "shell", "dumpsys", "package", PACKAGE]).unwrap_or_default();
    installed_version(&report).is_none_or(|version| version < APK_VERSION)
}

fn installed_version(report: &str) -> Option<u32> {
    let rest = report.split("versionCode=").nth(1)?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

fn install(adb: &Path, serial: &str, cache: &Path) -> bool {
    let apk = cache.join("NoxglowTV.apk");
    if std::fs::create_dir_all(cache).is_err() || std::fs::write(&apk, APK).is_err() {
        return false;
    }
    let Some(path) = apk.to_str() else {
        return false;
    };
    let answer = run(adb, &["-s", serial, "install", "-r", path]).unwrap_or_default();
    if answer.contains("Success") {
        return true;
    }
    if answer.contains("INSTALL_FAILED_UPDATE_INCOMPATIBLE") {
        run(adb, &["-s", serial, "uninstall", PACKAGE]);
        let retry = run(adb, &["-s", serial, "install", path]).unwrap_or_default();
        return retry.contains("Success");
    }
    tracing::warn!(%answer, "noxglow tv install failed");
    false
}

fn find_adb() -> Option<PathBuf> {
    let name = format!("adb{}", std::env::consts::EXE_SUFFIX);
    let homes = ["ANDROID_HOME", "ANDROID_SDK_ROOT"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from);
    let usual = [
        std::env::var_os("LOCALAPPDATA")
            .map(|base| PathBuf::from(base).join("Android").join("Sdk")),
        std::env::var_os("HOME").map(|base| PathBuf::from(base).join("Library/Android/sdk")),
        std::env::var_os("HOME").map(|base| PathBuf::from(base).join("Android/Sdk")),
    ];
    let found = homes
        .chain(usual.into_iter().flatten())
        .map(|sdk| sdk.join("platform-tools").join(&name))
        .find(|candidate| candidate.is_file());
    found.or_else(|| {
        let mut probe = Command::new(&name);
        probe
            .arg("version")
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        quiet(&mut probe);
        probe
            .status()
            .ok()
            .filter(|status| status.success())
            .map(|_| PathBuf::from(&name))
    })
}

fn start_server(adb: &Path) {
    let mut command = Command::new(adb);
    command
        .arg("start-server")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    quiet(&mut command);
    if let Err(error) = command.status() {
        tracing::warn!(%error, "adb server did not start");
    }
}

fn run(adb: &Path, args: &[&str]) -> Option<String> {
    let mut command = Command::new(adb);
    command.args(args).stdin(Stdio::null());
    quiet(&mut command);
    let output = command.output().ok()?;
    Some(format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    ))
}

#[cfg(windows)]
fn quiet(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    command.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
fn quiet(_command: &mut Command) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_installed_version() {
        let report = "    versionCode=3 minSdk=21 targetSdk=34\n";
        assert_eq!(installed_version(report), Some(3));
    }

    #[test]
    fn missing_package_has_no_version() {
        assert_eq!(installed_version("Unable to find package"), None);
    }

    #[test]
    fn bundled_apk_is_a_zip() {
        assert_eq!(&APK[..2], b"PK");
    }
}
