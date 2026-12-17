use super::engine;
use crate::error::{AppError, Result};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tauri::{AppHandle, Manager};

const UV_VERSION: &str = "0.13.13";
#[cfg(windows)]
const UV_ASSET: (&str, &str) = (
    "uv-x86_64-pc-windows-msvc.zip",
    "b656d0fee47bfac6d2656743c74131b248aaadcfa7359fa0b0c05b07d8ed576a",
);
#[cfg(target_os = "linux")]
const UV_ASSET: (&str, &str) = (
    "uv-x86_64-unknown-linux-gnu.tar.gz",
    "f5721ccf97321af0b405ca7d615a830a332848e3dfb293bcd93e95c829ab37a9",
);
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
const UV_ASSET: (&str, &str) = (
    "uv-aarch64-apple-darwin.tar.gz",
    "9e859ab62a9ad9a37ad8f33bb6982fd1529f1d6cd166355b77eb30fec703a5e5",
);
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
const UV_ASSET: (&str, &str) = (
    "uv-x86_64-apple-darwin.tar.gz",
    "3d03adbdd9f943190a6cc21042396d084f5389a2f2fdeea947616ed8f39d90f5",
);
const PYTHON_VERSION: &str = "3.11";
const TORCH_INDEX: &str = "https://download.pytorch.org/whl/cpu";
const STEP_LIMIT: Duration = Duration::from_secs(60 * 60);
const MARKER: &str = "ready";

pub fn home(app: &AppHandle) -> Result<PathBuf> {
    Ok(app.path().app_local_data_dir()?.join("voice-studio"))
}

pub fn python(home: &Path) -> PathBuf {
    if cfg!(windows) {
        home.join("venv").join("Scripts").join("python.exe")
    } else {
        home.join("venv").join("bin").join("python")
    }
}

fn uv(home: &Path) -> PathBuf {
    let tools = home.join("uv");
    if cfg!(windows) {
        return tools.join("uv.exe");
    }
    let folder = UV_ASSET.0.trim_end_matches(".tar.gz");
    tools.join(folder).join("uv")
}

pub fn installed(app: &AppHandle) -> bool {
    home(app)
        .map(|home| python(&home).is_file() && home.join(MARKER).is_file())
        .unwrap_or(false)
}

pub async fn install(
    app: &AppHandle,
    http: &reqwest::Client,
    progress: impl Fn(f64),
) -> Result<()> {
    let home = home(app)?;
    let tools = home.join("uv");
    tokio::fs::create_dir_all(&tools).await?;
    if !uv(&home).is_file() {
        let archive = tools.join(UV_ASSET.0);
        let url = format!(
            "https://github.com/astral-sh/uv/releases/download/{UV_VERSION}/{}",
            UV_ASSET.0
        );
        engine::download(http, &url, UV_ASSET.1, &archive, |value| {
            progress(value * 0.05)
        })
        .await?;
        engine::extract(&archive, &tools).await?;
        let _ = tokio::fs::remove_file(&archive).await;
    }
    progress(0.05);
    let venv = home.join("venv");
    if !python(&home).is_file() {
        let venv_text = venv.to_string_lossy().to_string();
        run(&home, &["venv", "--python", PYTHON_VERSION, &venv_text]).await?;
    }
    progress(0.15);
    let target = python(&home).to_string_lossy().to_string();
    let mut torch = vec!["pip", "install", "--python", &target, "torch", "torchaudio"];
    if !cfg!(target_os = "macos") {
        torch.extend(["--index-url", TORCH_INDEX]);
    }
    run(&home, &torch).await?;
    progress(0.6);
    run(
        &home,
        &[
            "pip",
            "install",
            "--python",
            &target,
            "demucs",
            "faster-whisper",
            "scipy",
        ],
    )
    .await?;
    progress(0.95);
    tokio::fs::write(home.join(MARKER), UV_VERSION).await?;
    let _ = tokio::fs::remove_dir_all(home.join("cache")).await;
    progress(1.0);
    Ok(())
}

async fn run(home: &Path, args: &[&str]) -> Result<()> {
    let mut command = tokio::process::Command::new(uv(home));
    command
        .args(args)
        .env("UV_PYTHON_INSTALL_DIR", home.join("python"))
        .env("UV_CACHE_DIR", home.join("cache"))
        .env("UV_PYTHON_PREFERENCE", "only-managed")
        .env("UV_NO_PROGRESS", "1")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    engine::hide(&mut command);
    let output = tokio::time::timeout(STEP_LIMIT, command.output())
        .await
        .map_err(|_| AppError::Message("La instalacion tardo demasiado".into()))??;
    if output.status.success() {
        return Ok(());
    }
    let detail: String = String::from_utf8_lossy(&output.stderr)
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default()
        .chars()
        .take(200)
        .collect();
    tracing::warn!(step = args.first().copied().unwrap_or_default(), %detail, "voice studio step failed");
    Err(AppError::Message(format!("No se pudo instalar: {detail}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_studio_python_lives_inside_its_own_venv() {
        let home = Path::new("studio");
        let found = python(home);
        assert!(found.starts_with(home.join("venv")));
        assert!(uv(home).starts_with(home.join("uv")));
    }
}
