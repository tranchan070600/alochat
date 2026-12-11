//! Release artifact selection and persisted Windows downloads.
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;
mod authenticated;
pub(crate) use authenticated::{UpdateManifest, MANIFEST_NAME, embedded_public_key, download_limited};

pub(crate) async fn release_manifest(
    release: &Value, tag: &str, name: &str, url: &str,
) -> anyhow::Result<UpdateManifest> {
    anyhow::ensure!(!embedded_public_key().is_empty(), "Bản dựng chưa cấu hình khóa xác thực cập nhật");
    let manifest_url = release.get("assets").and_then(Value::as_array)
        .and_then(|assets| assets.iter().find(|a| a.get("name").and_then(Value::as_str) == Some(MANIFEST_NAME)))
        .and_then(download_url).ok_or_else(|| anyhow::anyhow!("Bản phát hành chưa có thông tin cập nhật được ký"))?;
    let http = zalo_proto::reqwest::Client::builder().https_only(true)
        .connect_timeout(std::time::Duration::from_secs(10)).timeout(std::time::Duration::from_secs(30)).build()?;
    let bytes = download_limited(&http, manifest_url, 256 * 1024).await?;
    let manifests: Vec<UpdateManifest> = serde_json::from_slice(&bytes)?;
    let mut matches = manifests.into_iter().filter(|m| m.filename == name
        && m.os == std::env::consts::OS && m.arch == std::env::consts::ARCH);
    let manifest = matches.next().ok_or_else(|| anyhow::anyhow!("Chưa có chữ ký cho gói cập nhật này"))?;
    anyhow::ensure!(matches.next().is_none(), "Gói cập nhật có nhiều bản ghi chữ ký trùng tên");
    manifest.verify(embedded_public_key(), tag, std::env::consts::OS, std::env::consts::ARCH, name, url)?;
    Ok(manifest)
}

fn asset_priority(name: &str, os: &str, arch: &str) -> Option<u8> {
    match (os, arch) {
        ("windows", "x86_64") => {
            if name.eq_ignore_ascii_case("AloChat-windows-x86_64-setup.exe") {
                Some(0)
            } else if name.eq_ignore_ascii_case("AloChat-windows-x86_64.zip") {
                Some(1)
            } else {
                None
            }
        }
        ("macos", _) if name.eq_ignore_ascii_case("AloChat-macOS.zip") => Some(0),
        _ => None,
    }
}

pub(crate) fn select_release_asset<'a>(release: &'a Value, os: &str, arch: &str) -> Option<&'a Value> {
    release.get("assets")?.as_array()?.iter()
        .filter_map(|asset| {
            let priority = asset_priority(asset.get("name")?.as_str()?, os, arch)?;
            download_url(asset)?;
            Some((priority, asset))
        })
        .min_by_key(|(priority, _)| *priority)
        .map(|(_, asset)| asset)
}

pub(crate) fn download_url(asset: &Value) -> Option<&str> {
    ["browser_download_url", "url"].into_iter().find_map(|key| {
        asset.get(key)?.as_str().filter(|url| url.starts_with("https://"))
    })
}

/// Only known Windows filenames are accepted; allocate a fresh directory atomically.
pub(crate) fn save_windows_update(root: &Path, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    if asset_priority(name, "windows", "x86_64").is_none() || bytes.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Invalid Windows update package"));
    }
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
    for _ in 0..16 {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let directory = root.join(format!("alochat-update-{}-{timestamp}-{id}", std::process::id()));
        match std::fs::create_dir(&directory) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
            Ok(()) => {}
        }
        let destination = directory.join(name);
        let result = (|| {
            let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&destination)?;
            file.write_all(bytes)?;
            file.sync_all()
        })();
        if let Err(error) = result {
            let _ = std::fs::remove_file(&destination);
            let _ = std::fs::remove_dir(&directory);
            return Err(error);
        }
        return Ok(destination);
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, "Cannot allocate update directory"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn release(names: &[&str]) -> Value {
        json!({"assets": names.iter().map(|name| json!({
            "name": name, "browser_download_url": format!("https://example.org/{name}")
        })).collect::<Vec<_>>()})
    }

    #[test]
    fn windows_prefers_installer_and_never_selects_macos() {
        let data = release(&["AloChat-macOS.zip", "AloChat-windows-x86_64.zip", "AloChat-windows-x86_64-setup.exe"]);
        assert_eq!(select_release_asset(&data, "windows", "x86_64").unwrap()["name"], "AloChat-windows-x86_64-setup.exe");
        assert_eq!(select_release_asset(&data, "macos", "aarch64").unwrap()["name"], "AloChat-macOS.zip");
        assert!(select_release_asset(&data, "windows", "aarch64").is_none());
    }

    #[test]
    fn windows_zip_is_supported_but_unrelated_archives_are_not() {
        let data = release(&["source.zip", "AloChat-macOS.zip", "AloChat-windows-x86_64.zip"]);
        assert_eq!(select_release_asset(&data, "windows", "x86_64").unwrap()["name"], "AloChat-windows-x86_64.zip");
        for data in [release(&["source.zip", "AloChat-macOS.zip"]), json!({}), json!({"assets": []})] {
            assert!(select_release_asset(&data, "windows", "x86_64").is_none());
        }
    }

    #[test]
    fn invalid_urls_are_skipped_and_api_url_can_be_used() {
        let data = json!({"assets": [
            {"name":"AloChat-windows-x86_64-setup.exe", "browser_download_url":""},
            {"name":"AloChat-windows-x86_64.zip", "url":"https://api.github.com/repos/owner/repo/releases/assets/1"}
        ]});
        assert_eq!(select_release_asset(&data, "windows", "x86_64").unwrap()["name"], "AloChat-windows-x86_64.zip");
    }

    #[test]
    fn downloaded_bytes_are_saved_without_overwriting_previous_downloads() {
        let root = std::env::temp_dir();
        let first = save_windows_update(&root, "AloChat-windows-x86_64.zip", b"first package").unwrap();
        let second = save_windows_update(&root, "AloChat-windows-x86_64.zip", b"second package").unwrap();
        assert_ne!(first, second);
        assert_eq!(std::fs::read(&first).unwrap(), b"first package");
        assert_eq!(std::fs::read(&second).unwrap(), b"second package");
        for file in [first, second] {
            std::fs::remove_file(&file).unwrap();
            std::fs::remove_dir(file.parent().unwrap()).unwrap();
        }
    }

    #[test]
    fn unsafe_names_empty_downloads_and_unwritable_roots_fail() {
        for name in ["../evil.exe", "C:\\evil.exe", "AloChat-macOS.zip", "folder/AloChat-windows-x86_64.zip", "AloChat-windows-x86_64.zip:stream"] {
            assert!(save_windows_update(&std::env::temp_dir(), name, b"package").is_err());
        }
        assert!(save_windows_update(&std::env::temp_dir(), "AloChat-windows-x86_64.zip", b"").is_err());
        let file = save_windows_update(&std::env::temp_dir(), "AloChat-windows-x86_64.zip", b"package").unwrap();
        assert!(save_windows_update(&file, "AloChat-windows-x86_64.zip", b"package").is_err());
        std::fs::remove_file(&file).unwrap();
        std::fs::remove_dir(file.parent().unwrap()).unwrap();
    }
}
