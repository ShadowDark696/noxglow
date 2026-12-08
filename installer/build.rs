use std::path::{Path, PathBuf};

fn tauri_version(root: &Path) -> String {
    let path = root.join("src-tauri").join("tauri.conf.json");
    println!("cargo:rerun-if-changed={}", path.display());
    let text = std::fs::read_to_string(&path).expect("tauri.conf.json");
    let config: serde_json::Value = serde_json::from_str(&text).expect("tauri.conf.json is json");
    config["version"].as_str().unwrap_or("0.0.0").to_string()
}

fn payload(root: &Path, version: &str) -> PathBuf {
    println!("cargo:rerun-if-env-changed=NOXGLOW_PAYLOAD");
    let path = std::env::var("NOXGLOW_PAYLOAD")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            root.join("src-tauri/target/release/bundle/nsis")
                .join(format!("Noxglow_{version}_x64-setup.exe"))
        });
    assert!(path.is_file(), "missing NSIS payload at {}", path.display());
    println!("cargo:rerun-if-changed={}", path.display());
    path
}

fn app_bytes(root: &Path) -> String {
    println!("cargo:rerun-if-env-changed=NOXGLOW_APP_BYTES");
    std::env::var("NOXGLOW_APP_BYTES").unwrap_or_else(|_| {
        let exe = root.join("src-tauri/target/release/noxglow.exe");
        std::fs::metadata(exe)
            .map(|meta| meta.len())
            .unwrap_or(36_000_000)
            .to_string()
    })
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let root = manifest.parent().expect("repo root").to_path_buf();
    let version = tauri_version(&root);
    for asset in ["index.html", "app.js", "app.css"] {
        let path = manifest.join("ui/dist").join(asset);
        assert!(
            path.is_file(),
            "missing {}: build the ui first",
            path.display()
        );
        println!("cargo:rerun-if-changed={}", path.display());
    }
    println!(
        "cargo:rustc-env=NOXGLOW_PAYLOAD={}",
        payload(&root, &version).display()
    );
    println!("cargo:rustc-env=NOXGLOW_APP_BYTES={}", app_bytes(&root));
    println!("cargo:rustc-env=NOXGLOW_VERSION={version}");
    let icon = root.join("src-tauri/icons/icon.ico");
    let mut resource = tauri_winres::WindowsResource::new();
    resource
        .set_icon(icon.to_str().expect("icon path"))
        .set("FileDescription", "Noxglow Setup")
        .set("ProductName", "Noxglow")
        .set("OriginalFilename", "noxglow-setup.exe");
    resource.compile().expect("windows resources");
}
