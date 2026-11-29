use crate::error::Result;
use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub fn cache_key(value: &str) -> String {
    let digest = Sha256::digest(value.as_bytes());
    hex::encode(&digest[..16])
}

pub fn store(dir: &Path, key: &str, bytes: &[u8]) -> Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(format!("{key}.img"));
    if !path.exists() {
        std::fs::write(&path, bytes)?;
    }
    Ok(path)
}

const URI_COMPONENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

pub fn asset_url(path: &Path) -> Option<String> {
    let origin = if cfg!(windows) {
        "http://asset.localhost"
    } else {
        "asset://localhost"
    };
    let path = path.to_str()?;
    Some(format!(
        "{origin}/{}",
        utf8_percent_encode(path, URI_COMPONENT)
    ))
}

pub fn asset_path(url: &str) -> Option<PathBuf> {
    let encoded = url
        .strip_prefix("http://asset.localhost/")
        .or_else(|| url.strip_prefix("asset://localhost/"))?;
    let path = percent_encoding::percent_decode_str(encoded)
        .decode_utf8()
        .ok()?;
    Some(PathBuf::from(path.as_ref()))
}

pub fn prune(dir: &Path, max_bytes: u64) {
    let mut entries: Vec<(PathBuf, u64, std::time::SystemTime)> = Vec::new();
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in read_dir.flatten() {
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if !metadata.is_file() {
            continue;
        }
        let modified = metadata.modified().unwrap_or(std::time::UNIX_EPOCH);
        entries.push((entry.path(), metadata.len(), modified));
    }
    let total: u64 = entries.iter().map(|(_, size, _)| size).sum();
    if total <= max_bytes {
        return;
    }
    entries.sort_by_key(|(_, _, modified)| *modified);
    let mut remaining = total;
    for (path, size, _) in entries {
        if remaining <= max_bytes {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            remaining = remaining.saturating_sub(size);
        }
    }
}
