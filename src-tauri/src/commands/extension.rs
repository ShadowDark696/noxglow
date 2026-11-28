use crate::contract::{BridgeBrowser, BridgeSetup, ExtensionSetup};
use crate::error::{AppError, Result};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

const FOLDER: &str = "extension";
const MANIFEST: &str = "manifest.json";

struct Browser {
    name: &'static str,
    page: &'static str,
    root: PathBuf,
}

fn browsers() -> Vec<Browser> {
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_default();
    let roaming = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_default();
    vec![
        Browser {
            name: "Chrome",
            page: "chrome://extensions",
            root: local.join("Google").join("Chrome").join("User Data"),
        },
        Browser {
            name: "Edge",
            page: "edge://extensions",
            root: local.join("Microsoft").join("Edge").join("User Data"),
        },
        Browser {
            name: "Brave",
            page: "brave://extensions",
            root: local
                .join("BraveSoftware")
                .join("Brave-Browser")
                .join("User Data"),
        },
        Browser {
            name: "Vivaldi",
            page: "chrome://extensions",
            root: local.join("Vivaldi").join("User Data"),
        },
        Browser {
            name: "Opera",
            page: "opera://extensions",
            root: roaming.join("Opera Software").join("Opera Stable"),
        },
    ]
}

fn detected() -> Option<(String, String)> {
    browsers()
        .into_iter()
        .find(|browser| browser.root.is_dir())
        .map(|browser| (browser.name.to_string(), browser.page.to_string()))
}

fn source_folder(app: &AppHandle) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(resources) = app.path().resource_dir() {
        candidates.push(resources.join("browser-extension"));
    }
    if let Ok(current) = std::env::current_dir() {
        candidates.push(current.join("browser-extension"));
        candidates.push(current.join("..").join("browser-extension"));
    }
    candidates
        .into_iter()
        .find(|dir| dir.join(MANIFEST).is_file())
}

fn install_folder(app: &AppHandle) -> Result<Option<PathBuf>> {
    let Some(source) = source_folder(app) else {
        return Ok(None);
    };
    let target = app.path().app_local_data_dir()?.join(FOLDER);
    let fresh = manifest_version(&source);
    if !target.join(MANIFEST).is_file() || manifest_version(&target) != fresh {
        copy_tree(&source, &target)?;
        tracing::info!(path = %target.display(), "browser extension copied");
    }
    Ok(Some(target))
}

fn copy_tree(source: &Path, target: &Path) -> Result<()> {
    std::fs::create_dir_all(target)?;
    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        if entry.file_name() == "tests" {
            continue;
        }
        let path = entry.path();
        let destination = target.join(entry.file_name());
        if path.is_dir() {
            copy_tree(&path, &destination)?;
        } else {
            std::fs::copy(&path, &destination)?;
        }
    }
    Ok(())
}

fn manifest_version(dir: &Path) -> Option<String> {
    let raw = std::fs::read_to_string(dir.join(MANIFEST)).ok()?;
    let value: serde_json::Value = serde_json::from_str(&raw).ok()?;
    value.get("version")?.as_str().map(str::to_string)
}

pub fn state(app: &AppHandle) -> ExtensionSetup {
    let folder = install_folder(app).ok().flatten();
    let version = folder.as_ref().and_then(|dir| manifest_version(dir));
    let (browser, page) = match detected() {
        Some((browser, page)) => (Some(browser), Some(page)),
        None => (None, None),
    };
    ExtensionSetup {
        connected: crate::media::browser_bridge::is_connected(),
        copied: folder.is_some(),
        version,
        browser,
        page,
        folder: folder.map(|dir| dir.to_string_lossy().into_owned()),
    }
}

pub fn open_folder(app: &AppHandle) -> Result<()> {
    let Some(folder) = install_folder(app)? else {
        return Err(AppError::NotConfigured(
            "browser extension not bundled".into(),
        ));
    };
    #[cfg(target_os = "windows")]
    let program = "explorer";
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(all(unix, not(target_os = "macos")))]
    let program = "xdg-open";
    std::process::Command::new(program).arg(&folder).spawn()?;
    Ok(())
}

#[tauri::command]
pub fn extension_state(app: AppHandle) -> ExtensionSetup {
    state(&app)
}

#[tauri::command]
pub fn extension_open_folder(app: AppHandle) -> Result<()> {
    open_folder(&app)
}

#[tauri::command]
pub fn bridge_setup(app: AppHandle, browser: BridgeBrowser) -> Result<BridgeSetup> {
    let Some(folder) = install_folder(&app)? else {
        return Err(AppError::NotConfigured(
            "browser extension not bundled".into(),
        ));
    };
    Ok(BridgeSetup {
        path: folder.to_string_lossy().into_owned(),
        opened: open_extensions_page(browser),
    })
}

fn extensions_url(browser: BridgeBrowser) -> &'static str {
    match browser {
        BridgeBrowser::Edge => "edge://extensions",
        BridgeBrowser::Brave => "brave://extensions",
        BridgeBrowser::Chrome => "chrome://extensions",
    }
}

#[cfg(windows)]
fn open_extensions_page(browser: BridgeBrowser) -> bool {
    let relative = match browser {
        BridgeBrowser::Chrome => r"Google\Chrome\Application\chrome.exe",
        BridgeBrowser::Edge => r"Microsoft\Edge\Application\msedge.exe",
        BridgeBrowser::Brave => r"BraveSoftware\Brave-Browser\Application\brave.exe",
    };
    let roots = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"];
    let Some(exe) = roots
        .iter()
        .filter_map(std::env::var_os)
        .map(|root| PathBuf::from(root).join(relative))
        .find(|path| path.is_file())
    else {
        return false;
    };
    std::process::Command::new(exe)
        .arg(extensions_url(browser))
        .spawn()
        .is_ok()
}

#[cfg(not(windows))]
fn open_extensions_page(browser: BridgeBrowser) -> bool {
    let program = match browser {
        BridgeBrowser::Chrome => "google-chrome",
        BridgeBrowser::Edge => "microsoft-edge",
        BridgeBrowser::Brave => "brave-browser",
    };
    std::process::Command::new(program)
        .arg(extensions_url(browser))
        .spawn()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("noxglow-ext-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn manifest_version_is_read() {
        let dir = temp_dir();
        std::fs::write(dir.join(MANIFEST), "{\"version\":\"0.5.3\"}").expect("manifest");
        assert_eq!(manifest_version(&dir), Some("0.5.3".into()));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn corrupt_manifest_has_no_version() {
        let dir = temp_dir();
        std::fs::write(dir.join(MANIFEST), "not json").expect("manifest");
        assert_eq!(manifest_version(&dir), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn missing_manifest_has_no_version() {
        let dir = temp_dir();
        assert_eq!(manifest_version(&dir), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn manifest_without_version_has_no_version() {
        let dir = temp_dir();
        std::fs::write(dir.join(MANIFEST), "{\"name\":\"bridge\"}").expect("manifest");
        assert_eq!(manifest_version(&dir), None);
        let _ = std::fs::remove_dir_all(dir);
    }
}
