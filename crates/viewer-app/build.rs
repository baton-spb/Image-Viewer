//! Embeds the multi-resolution Windows `.ico` and PE VersionInfo into `Image-Viewer.exe`
//! on both MSVC (`rc.exe`, used on GitHub Actions `windows-latest`) and GNU (`windres.exe`,
//! used on MinGW toolchains) with zero external crate dependencies and full Unicode path safety.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let ico_src = manifest_dir.join("assets").join("app.ico");
    if !ico_src.exists() {
        return;
    }

    // Copy icon & .rc script into an ASCII-safe temp directory so `rc.exe` / `windres.exe`
    // never fail when the workspace path contains non-ASCII characters or spaces.
    let work_dir = env::temp_dir().join("image_viewer_winres");
    if fs::create_dir_all(&work_dir).is_err() {
        return;
    }
    let ico_dst = work_dir.join("app.ico");
    if fs::copy(&ico_src, &ico_dst).is_err() {
        return;
    }

    let ver = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "1.0.0".to_owned());
    let parts: Vec<u16> = ver
        .split('.')
        .filter_map(|s| s.parse::<u16>().ok())
        .collect();
    let (maj, min, pat) = (
        parts.first().copied().unwrap_or(1),
        parts.get(1).copied().unwrap_or(0),
        parts.get(2).copied().unwrap_or(0),
    );

    let rc_content = format!(
        r#"1 ICON "app.ico"

1 VERSIONINFO
FILEVERSION {maj},{min},{pat},0
PRODUCTVERSION {maj},{min},{pat},0
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "baton-spb"
      VALUE "FileDescription", "Image-Viewer — Native GPU Image Viewer"
      VALUE "FileVersion", "{maj}.{min}.{pat}.0"
      VALUE "InternalName", "Image-Viewer"
      VALUE "OriginalFilename", "Image-Viewer.exe"
      VALUE "ProductName", "Image-Viewer"
      VALUE "ProductVersion", "{maj}.{min}.{pat}.0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#
    );

    let rc_path = work_dir.join("app.rc");
    if fs::write(&rc_path, rc_content).is_err() {
        return;
    }

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "msvc" {
        let res_path = work_dir.join("app.res");
        if let Some(rc_exe) = find_msvc_rc() {
            let status = Command::new(rc_exe)
                .current_dir(&work_dir)
                .args(["/nologo", "/fo"])
                .arg(&res_path)
                .arg(&rc_path)
                .status();
            if status.is_ok_and(|s| s.success()) && res_path.exists() {
                println!("cargo:rustc-link-arg={}", res_path.display());
            }
        }
    } else if target_env == "gnu" {
        let obj_path = work_dir.join("app_res.o");
        let windres = ["windres", "x86_64-w64-mingw32-windres"]
            .into_iter()
            .find(|cmd| Command::new(cmd).arg("--version").output().is_ok());
        if let Some(cmd) = windres {
            let status = Command::new(cmd)
                .current_dir(&work_dir)
                .args(["-O", "coff", "-i"])
                .arg(&rc_path)
                .arg("-o")
                .arg(&obj_path)
                .status();
            if status.is_ok_and(|s| s.success()) && obj_path.exists() {
                println!("cargo:rustc-link-arg={}", obj_path.display());
            }
        }
    }
}

fn find_msvc_rc() -> Option<PathBuf> {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }
    let kits_root = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let entries = fs::read_dir(kits_root).ok()?;
    let mut versions: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    versions.sort();
    versions.reverse();
    for dir in versions {
        let candidate = dir.join("x64").join("rc.exe");
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}
