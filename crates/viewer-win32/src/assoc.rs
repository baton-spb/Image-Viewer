use std::path::Path;

use crate::shell::Win32Error;

pub const ASSOCIATED_EXTENSIONS: &[&str] = &[
    ".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp", ".tif", ".tiff", ".ico", ".svg", ".tga",
    ".hdr", ".dng", ".cr2", ".nef", ".arw",
];

const PROG_ID: &str = "ImageViewer.Image";
const APP_EXE_NAME: &str = "Image-Viewer.exe";

/// Registers per-user Windows file associations (`HKCU\Software\Classes`) without requiring
/// administrator elevation, so the app appears cleanly as "Image-Viewer" in Windows "Open with".
#[cfg(windows)]
pub fn register_file_associations(exe_path: &Path) -> Result<(), Win32Error> {
    use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};

    let exe_str = exe_path.display().to_string();
    let command = format!("\"{exe_str}\" \"%1\"");

    set_hkcu_reg_sz(&format!("Software\\Classes\\{PROG_ID}"), None, "Image-Viewer")?;
    set_hkcu_reg_sz(
        &format!("Software\\Classes\\{PROG_ID}"),
        Some("FriendlyTypeName"),
        "Image-Viewer",
    )?;
    set_hkcu_reg_sz(
        &format!("Software\\Classes\\{PROG_ID}\\Application"),
        Some("ApplicationName"),
        "Image-Viewer",
    )?;
    set_hkcu_reg_sz(
        &format!("Software\\Classes\\{PROG_ID}\\DefaultIcon"),
        None,
        &format!("\"{exe_str}\",0"),
    )?;
    set_hkcu_reg_sz(
        &format!("Software\\Classes\\{PROG_ID}\\shell\\open\\command"),
        None,
        &command,
    )?;

    // Also set clean FriendlyAppName under Applications\Image-Viewer.exe for Windows "Open with"
    set_hkcu_reg_sz(
        &format!("Software\\Classes\\Applications\\{APP_EXE_NAME}"),
        Some("FriendlyAppName"),
        "Image-Viewer",
    )?;
    set_hkcu_reg_sz(
        &format!("Software\\Classes\\Applications\\{APP_EXE_NAME}\\DefaultIcon"),
        None,
        &format!("\"{exe_str}\",0"),
    )?;
    set_hkcu_reg_sz(
        &format!("Software\\Classes\\Applications\\{APP_EXE_NAME}\\shell\\open\\command"),
        None,
        &command,
    )?;

    for ext in ASSOCIATED_EXTENSIONS {
        set_hkcu_reg_sz(
            &format!("Software\\Classes\\{ext}\\OpenWithProgids"),
            Some(PROG_ID),
            "",
        )?;
    }

    // SAFETY: Notifies Windows Explorer to refresh file association caches; null pointers are valid
    // for `SHCNE_ASSOCCHANGED`.
    unsafe {
        SHChangeNotify(
            SHCNE_ASSOCCHANGED as i32,
            SHCNF_IDLIST,
            std::ptr::null(),
            std::ptr::null(),
        );
    }

    Ok(())
}

#[cfg(windows)]
pub fn unregister_file_associations() -> Result<(), Win32Error> {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RegDeleteTreeW};
    use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};

    let key: Vec<u16> = format!("Software\\Classes\\{PROG_ID}\0")
        .encode_utf16()
        .collect();
    // SAFETY: `key` is NUL-terminated UTF-16 and deletes only our own HKCU ProgID subtree.
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, key.as_ptr());
        SHChangeNotify(
            SHCNE_ASSOCCHANGED as i32,
            SHCNF_IDLIST,
            std::ptr::null(),
            std::ptr::null(),
        );
    }
    Ok(())
}

#[cfg(windows)]
fn set_hkcu_reg_sz(subkey: &str, value_name: Option<&str>, data: &str) -> Result<(), Win32Error> {
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, REG_SZ, RegCloseKey, RegCreateKeyW, RegSetValueExW,
    };

    let subkey_w: Vec<u16> = format!("{subkey}\0").encode_utf16().collect();
    let val_name_w: Option<Vec<u16>> =
        value_name.map(|n| format!("{n}\0").encode_utf16().collect());
    let data_w: Vec<u16> = format!("{data}\0").encode_utf16().collect();

    let mut hkey: HKEY = std::ptr::null_mut();
    // SAFETY: All UTF-16 strings are NUL-terminated and live throughout the Win32 registry calls.
    // The opened handle is closed unconditionally before returning.
    unsafe {
        let status = RegCreateKeyW(HKEY_CURRENT_USER, subkey_w.as_ptr(), &raw mut hkey);
        if status != 0 {
            return Err(Win32Error::Registry(format!(
                "RegCreateKeyW('{subkey}') failed: {status}"
            )));
        }

        let name_ptr = val_name_w.as_ref().map_or(std::ptr::null(), |v| v.as_ptr());
        let set_status = RegSetValueExW(
            hkey,
            name_ptr,
            0,
            REG_SZ,
            data_w.as_ptr().cast::<u8>(),
            (data_w.len() * 2) as u32,
        );
        let _ = RegCloseKey(hkey);

        if set_status != 0 {
            return Err(Win32Error::Registry(format!(
                "RegSetValueExW('{subkey}') failed: {set_status}"
            )));
        }
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn register_file_associations(_exe_path: &Path) -> Result<(), Win32Error> {
    Err(Win32Error::Registry(
        "Windows Registry associations are only available on Windows".to_owned(),
    ))
}

#[cfg(not(windows))]
pub fn unregister_file_associations() -> Result<(), Win32Error> {
    Err(Win32Error::Registry(
        "Windows Registry associations are only available on Windows".to_owned(),
    ))
}

/// Produces a portable `.reg` script for optional manual/enterprise Windows registration.
pub fn generate_registration_reg_script(exe_path: &Path) -> String {
    let escaped = exe_path.display().to_string().replace('\\', "\\\\");
    let mut out = String::from("Windows Registry Editor Version 5.00\r\n\r\n");
    out.push_str(&format!(
        "[HKEY_CURRENT_USER\\Software\\Classes\\{PROG_ID}]\r\n@=\"Image-Viewer\"\r\n\"FriendlyTypeName\"=\"Image-Viewer\"\r\n\r\n"
    ));
    out.push_str(&format!(
        "[HKEY_CURRENT_USER\\Software\\Classes\\{PROG_ID}\\shell\\open\\command]\r\n@=\"\\\"{escaped}\\\" \\\"%1\\\"\"\r\n\r\n"
    ));
    out.push_str(&format!(
        "[HKEY_CURRENT_USER\\Software\\Classes\\Applications\\{APP_EXE_NAME}]\r\n\"FriendlyAppName\"=\"Image-Viewer\"\r\n\r\n"
    ));
    for ext in ASSOCIATED_EXTENSIONS {
        out.push_str(&format!(
            "[HKEY_CURRENT_USER\\Software\\Classes\\{ext}\\OpenWithProgids]\r\n\"{PROG_ID}\"=\"\"\r\n\r\n"
        ));
    }
    out
}
