//! In-app GitHub Releases update checker, SHA-256 verifier, and atomic in-place binary updater.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use sha2::{Digest, Sha256};

pub const GITHUB_REPO: &str = "baton-spb/Image-Viewer";
pub const GITHUB_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/baton-spb/Image-Viewer/releases/latest";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Lightweight Semantic Version (`major.minor.patch`) for reliable release comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SemVer {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl SemVer {
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim().trim_start_matches(['v', 'V']);
        let core = trimmed.split(['-', '+']).next()?;
        let mut parts = core.split('.');
        let major = parts.next()?.parse::<u32>().ok()?;
        let minor = parts.next().unwrap_or("0").parse::<u32>().ok()?;
        let patch = parts.next().unwrap_or("0").parse::<u32>().ok()?;
        Some(Self {
            major,
            minor,
            patch,
        })
    }

    pub fn current() -> Self {
        Self::parse(CURRENT_VERSION).unwrap_or(Self {
            major: 1,
            minor: 0,
            patch: 0,
        })
    }
}

/// Parsed release metadata returned by GitHub Releases API.
#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub version: SemVer,
    pub tag_name: String,
    pub notes: String,
    pub html_url: String,
    pub asset_name: String,
    pub download_url: String,
    pub asset_size: u64,
    pub checksums_url: Option<String>,
}

impl ReleaseInfo {
    pub fn is_newer_than_current(&self) -> bool {
        self.version > SemVer::current()
    }
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

/// Parses GitHub `/releases/latest` JSON and locates the appropriate self-update asset
/// for the current operating system and CPU architecture.
pub fn parse_github_release_json(json_bytes: &[u8]) -> Result<ReleaseInfo, String> {
    let gh: GhRelease =
        serde_json::from_slice(json_bytes).map_err(|e| format!("Invalid release JSON: {e}"))?;

    let version = SemVer::parse(&gh.tag_name)
        .ok_or_else(|| format!("Unrecognized release version '{}'", gh.tag_name))?;

    let checksums_url = gh
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
        .map(|a| a.browser_download_url.clone());

    let asset = select_platform_asset(&gh.assets)
        .ok_or_else(|| format!("No compatible binary found in release {}", gh.tag_name))?;

    let clean_notes = gh
        .body
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("**Full Changelog**"))
        .take(5)
        .collect::<Vec<_>>()
        .join("\n");

    Ok(ReleaseInfo {
        version,
        tag_name: gh.tag_name,
        notes: clean_notes,
        html_url: gh.html_url,
        asset_name: asset.name.clone(),
        download_url: asset.browser_download_url.clone(),
        asset_size: asset.size,
        checksums_url,
    })
}

fn select_platform_asset(assets: &[GhAsset]) -> Option<&GhAsset> {
    if cfg!(windows) {
        // Prefer standalone self-swappable Windows executable (`Image-Viewer-vX.Y.Z-windows-x64.exe`),
        // explicitly excluding the Inno Setup wizard (`-setup.exe`).
        assets.iter().find(|a| {
            let low = a.name.to_ascii_lowercase();
            low.ends_with(".exe") && low.contains("windows") && !low.contains("setup")
        })
    } else if cfg!(target_os = "macos") {
        let arch_hint = if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "x64"
        };
        assets.iter().find(|a| {
            let low = a.name.to_ascii_lowercase();
            low.ends_with(".dmg") && low.contains(arch_hint)
        })
    } else {
        assets
            .iter()
            .find(|a| a.name.to_ascii_lowercase().ends_with(".appimage"))
    }
}

/// Extracts the expected lowercase hex SHA-256 hash for `asset_name` from a `SHA256SUMS.txt` file.
pub fn parse_sha256_for_asset(sums_text: &str, asset_name: &str) -> Option<String> {
    for line in sums_text.lines() {
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(name) = parts.next() else {
            continue;
        };
        let clean_name = name.trim_start_matches('*');
        if clean_name.eq_ignore_ascii_case(asset_name) && hash.len() == 64 {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

/// Computes the SHA-256 digest of `path` and verifies it matches `expected_hex`.
pub fn verify_file_sha256(path: &Path, expected_hex: &str) -> Result<bool, String> {
    let mut file = File::open(path).map_err(|e| format!("Cannot open '{}': {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Checksum read error: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let actual_bytes = hasher.finalize();
    let mut actual_hex = String::with_capacity(64);
    for b in actual_bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut actual_hex, "{b:02x}");
    }
    Ok(actual_hex.eq_ignore_ascii_case(expected_hex.trim()))
}

/// Returns the staging file path right next to `current_exe` (e.g. `Image-Viewer.exe.new`).
pub fn staging_path_for(current_exe: &Path) -> PathBuf {
    let mut os = current_exe.as_os_str().to_os_string();
    os.push(".new");
    PathBuf::from(os)
}

/// Returns the backup file path right next to `current_exe` (e.g. `Image-Viewer.exe.old`).
pub fn backup_path_for(current_exe: &Path) -> PathBuf {
    let mut os = current_exe.as_os_str().to_os_string();
    os.push(".old");
    PathBuf::from(os)
}

/// Atomically swaps `staged_new` in place of `current_exe` with automatic rollback on error.
/// On Windows, renaming a running executable to `.old` is explicitly allowed by NTFS, enabling
/// zero-reinstall seamless updates without launching a separate installer wizard.
pub fn apply_in_place_binary_update(staged_new: &Path, current_exe: &Path) -> Result<(), String> {
    let meta = fs::metadata(staged_new)
        .map_err(|e| format!("Downloaded binary missing: {e}"))?;
    if meta.len() < 64 * 1024 {
        let _ = fs::remove_file(staged_new);
        return Err("Downloaded update file is unexpectedly small or incomplete".to_owned());
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(staged_new, fs::Permissions::from_mode(0o755));
    }

    let backup = backup_path_for(current_exe);
    if backup.exists() {
        let _ = fs::remove_file(&backup);
    }

    fs::rename(current_exe, &backup).map_err(|e| {
        let _ = fs::remove_file(staged_new);
        format!("Cannot replace current executable (folder may require permissions): {e}")
    })?;

    if let Err(e) = fs::rename(staged_new, current_exe) {
        // Roll back immediately so the user's installation is never left broken.
        let _ = fs::rename(&backup, current_exe);
        let _ = fs::remove_file(staged_new);
        return Err(format!("Failed to install new executable: {e}"));
    }

    Ok(())
}

/// Cleans up leftover `.old` / `.new` files from a completed in-place update on startup.
pub fn cleanup_previous_update_backup() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let backup = backup_path_for(&exe);
    if backup.exists() {
        let _ = fs::remove_file(&backup);
    }
    let staged = staging_path_for(&exe);
    if staged.exists() {
        let _ = fs::remove_file(&staged);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_parsing_and_ordering() {
        let v102 = SemVer::parse("v1.0.2").expect("v1.0.2");
        let v103 = SemVer::parse("1.0.3").expect("1.0.3");
        let v110 = SemVer::parse("v1.10.0").expect("v1.10.0");
        let v200 = SemVer::parse("v2.0.0-rc.1").expect("v2.0.0-rc.1");

        assert!(v102 < v103);
        assert!(v103 < v110);
        assert!(v110 < v200);
        assert_eq!(SemVer::parse("v1.0.2"), Some(v102));
        assert_eq!(SemVer::parse("invalid"), None);
    }

    #[test]
    fn github_release_json_selects_standalone_asset_and_checksums() {
        let sample = br#"{
            "tag_name": "v1.2.0",
            "html_url": "https://github.com/baton-spb/Image-Viewer/releases/tag/v1.2.0",
            "body": "- Faster PNG decoding\n- In-app auto-updater",
            "assets": [
                {
                    "name": "Image-Viewer-v1.2.0-windows-x64-setup.exe",
                    "browser_download_url": "https://example.test/setup.exe",
                    "size": 8000000
                },
                {
                    "name": "Image-Viewer-v1.2.0-windows-x64.exe",
                    "browser_download_url": "https://example.test/Image-Viewer.exe",
                    "size": 9500000
                },
                {
                    "name": "Image-Viewer-v1.2.0-linux-x64.AppImage",
                    "browser_download_url": "https://example.test/app.AppImage",
                    "size": 9100000
                },
                {
                    "name": "Image-Viewer-v1.2.0-macos-arm64.dmg",
                    "browser_download_url": "https://example.test/arm64.dmg",
                    "size": 9200000
                },
                {
                    "name": "Image-Viewer-v1.2.0-macos-x64.dmg",
                    "browser_download_url": "https://example.test/x64.dmg",
                    "size": 9300000
                },
                {
                    "name": "SHA256SUMS.txt",
                    "browser_download_url": "https://example.test/SHA256SUMS.txt",
                    "size": 512
                }
            ]
        }"#;

        let info = parse_github_release_json(sample).expect("parse release json");
        assert_eq!(info.version, SemVer { major: 1, minor: 2, patch: 0 });
        assert_eq!(
            info.checksums_url.as_deref(),
            Some("https://example.test/SHA256SUMS.txt")
        );
        if cfg!(windows) {
            assert_eq!(info.asset_name, "Image-Viewer-v1.2.0-windows-x64.exe");
        }
    }

    #[test]
    fn sha256_parsing_and_verification_round_trip() {
        let dir = std::env::temp_dir().join("image_viewer_sha_test");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("payload.bin");
        fs::write(&path, b"hello-image-viewer").expect("write test payload");

        let expected = "7162506f1b102566744c445303f17d2023a0b6137c6d7f23210b3943c32556b4";
        let sums = format!(
            "0000000000000000000000000000000000000000000000000000000000000000  other.zip\n{expected}  Image-Viewer.exe\n"
        );
        let parsed = parse_sha256_for_asset(&sums, "Image-Viewer.exe").expect("find hash");
        assert_eq!(parsed, expected);

        let mut hasher = Sha256::new();
        hasher.update(b"hello-image-viewer");
        let actual_hex: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
        assert!(verify_file_sha256(&path, &actual_hex).expect("verify ok"));
        assert!(!verify_file_sha256(&path, expected).expect("verify mismatch"));

        let _ = fs::remove_file(&path);
    }
}
