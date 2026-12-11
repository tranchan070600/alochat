//! Authenticated release metadata, independently implemented for AloChat.
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use ring::signature::{ED25519, UnparsedPublicKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const MANIFEST_NAME: &str = "alochat-update-manifest.json";
pub const MAX_PACKAGE_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateManifest {
    pub schema: u32,
    pub version: String,
    pub os: String,
    pub arch: String,
    pub filename: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
    pub signature: String,
}

impl UpdateManifest {
    fn signed_bytes(&self) -> Vec<u8> {
        format!(
            "AloChat update manifest v1\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n",
            self.version, self.os, self.arch, self.filename, self.url, self.size, self.sha256
        )
        .into_bytes()
    }

    pub fn verify(
        &self,
        key: &str,
        version: &str,
        os: &str,
        arch: &str,
        filename: &str,
        url: &str,
    ) -> Result<()> {
        ensure!(self.schema == 1, "Định dạng bản cập nhật không được hỗ trợ");
        ensure!(
            self.version == version
                && self.os == os
                && self.arch == arch
                && self.filename == filename
                && self.url == url,
            "Thông tin bản cập nhật không khớp bản phát hành"
        );
        ensure!(
            super::asset_priority(filename, os, arch).is_some(),
            "Gói cập nhật không đúng nền tảng"
        );
        for field in [
            &self.version,
            &self.os,
            &self.arch,
            &self.filename,
            &self.url,
            &self.sha256,
        ] {
            ensure!(
                !field.is_empty() && !field.chars().any(char::is_control),
                "Thông tin bản cập nhật không hợp lệ"
            );
        }
        ensure!(
            self.url.starts_with("https://"),
            "Đường dẫn cập nhật phải dùng HTTPS"
        );
        ensure!(
            self.size > 0 && self.size <= MAX_PACKAGE_BYTES,
            "Kích thước gói cập nhật không hợp lệ"
        );
        ensure!(
            self.sha256.len() == 64
                && self
                    .sha256
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "Mã SHA-256 không hợp lệ"
        );
        ensure!(
            !key.is_empty(),
            "Bản dựng chưa cấu hình khóa xác thực cập nhật"
        );
        let public = STANDARD
            .decode(key)
            .context("Khóa xác thực cập nhật không hợp lệ")?;
        ensure!(public.len() == 32, "Khóa Ed25519 phải dài 32 byte");
        let signature = STANDARD
            .decode(&self.signature)
            .context("Chữ ký cập nhật không hợp lệ")?;
        ensure!(signature.len() == 64, "Chữ ký Ed25519 phải dài 64 byte");
        UnparsedPublicKey::new(&ED25519, public)
            .verify(&self.signed_bytes(), &signature)
            .map_err(|_| anyhow::anyhow!("Không xác thực được chữ ký bản cập nhật"))
    }

    pub fn verify_package(&self, bytes: &[u8]) -> Result<()> {
        ensure!(
            bytes.len() as u64 == self.size,
            "Gói cập nhật tải chưa đủ hoặc sai kích thước"
        );
        let digest = format!("{:x}", Sha256::digest(bytes));
        ensure!(
            digest == self.sha256,
            "Gói cập nhật không khớp SHA-256; hãy tải lại"
        );
        Ok(())
    }
}

pub fn embedded_public_key() -> &'static str {
    option_env!("ALOCHAT_UPDATER_PUBLIC_KEY").unwrap_or("")
}

/// Bound actual bytes even for chunked responses with no Content-Length.
pub async fn download_limited(
    http: &zalo_proto::reqwest::Client,
    url: &str,
    limit: u64,
) -> Result<Vec<u8>> {
    ensure!(
        url.starts_with("https://"),
        "Đường dẫn tải không dùng HTTPS"
    );
    let mut response = http
        .get(url)
        .header("User-Agent", "AloChat-Updater")
        .header("Accept", "application/octet-stream")
        .send()
        .await?
        .error_for_status()?;
    ensure!(
        response.url().scheme() == "https",
        "Chuyển hướng tải xuống không an toàn"
    );
    ensure!(
        response.content_length().is_none_or(|size| size <= limit),
        "Gói tải vượt giới hạn dung lượng"
    );
    let mut result = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if (result.len() as u64).saturating_add(chunk.len() as u64) > limit {
            bail!("Gói tải vượt giới hạn dung lượng");
        }
        result.extend_from_slice(&chunk);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::{Ed25519KeyPair, KeyPair};

    fn fixture() -> (UpdateManifest, String) {
        let signer = Ed25519KeyPair::from_seed_unchecked(&[42; 32]).unwrap();
        let mut m = UpdateManifest {
            schema: 1,
            version: "v9.0.0".into(),
            os: "windows".into(),
            arch: "x86_64".into(),
            filename: "AloChat-windows-x86_64-setup.exe".into(),
            url: "https://example.invalid/setup.exe".into(),
            size: 7,
            sha256: format!("{:x}", Sha256::digest(b"package")),
            signature: String::new(),
        };
        m.signature = STANDARD.encode(signer.sign(&m.signed_bytes()).as_ref());
        (m, STANDARD.encode(signer.public_key().as_ref()))
    }
    fn verify(m: &UpdateManifest, key: &str) -> Result<()> {
        m.verify(
            key,
            "v9.0.0",
            "windows",
            "x86_64",
            "AloChat-windows-x86_64-setup.exe",
            "https://example.invalid/setup.exe",
        )
    }
    #[test]
    fn signed_update_accepts_only_expected_metadata_and_exact_bytes() {
        let (m, key) = fixture();
        verify(&m, &key).unwrap();
        m.verify_package(b"package").unwrap();
        assert!(m.verify_package(b"packagE").is_err());
        assert!(m.verify_package(b"packag").is_err());
        assert!(m.verify_package(b"packageX").is_err());
        assert!(verify(&m, "").is_err());
        assert!(verify(&m, &STANDARD.encode([0; 32])).is_err());
    }

    #[test]
    fn signed_update_verifies_python_signing_tool_fixture() {
        let manifest: UpdateManifest =
            serde_json::from_str(include_str!("test-manifest.json")).unwrap();
        let (_, key) = fixture();
        verify(&manifest, &key).unwrap();
        manifest.verify_package(b"package").unwrap();
    }
    #[test]
    fn signed_update_rejects_tampering_and_cross_platform_replay() {
        let (m, key) = fixture();
        for field in [
            "version",
            "os",
            "arch",
            "filename",
            "url",
            "size",
            "sha256",
            "signature",
            "schema",
        ] {
            let mut json = serde_json::to_value(&m).unwrap();
            json[field] = match field {
                "size" | "schema" => serde_json::json!(2),
                _ => serde_json::json!("changed"),
            };
            let changed: UpdateManifest = serde_json::from_value(json).unwrap();
            assert!(verify(&changed, &key).is_err(), "accepted tampered {field}");
        }
        assert!(
            m.verify(&key, "v9.0.0", "macos", "aarch64", &m.filename, &m.url)
                .is_err()
        );
    }
}
