use std::path::Path;
use std::process::Command;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Win32Error {
    #[error("Recycle Bin operation failed (code {0})")]
    RecycleBin(i32),
    #[error("Explorer launch failed: {0}")]
    Explorer(String),
    #[error("Clipboard error: {0}")]
    Clipboard(String),
    #[error("File association registry error: {0}")]
    Registry(String),
    #[error("Network error: {0}")]
    Http(String),
}

/// Moves a file safely into the Windows Recycle Bin (`FOF_ALLOWUNDO`) so the user can restore it.
#[cfg(windows)]
pub fn move_to_recycle_bin(path: &Path) -> Result<(), Win32Error> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::{
        FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, SHFILEOPSTRUCTW,
        SHFileOperationW,
    };

    // SHFILEOPSTRUCTW::pFrom requires a double-NUL-terminated UTF-16 path string.
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);
    wide.push(0);

    let mut op = SHFILEOPSTRUCTW {
        hwnd: std::ptr::null_mut(),
        wFunc: FO_DELETE,
        pFrom: wide.as_ptr(),
        pTo: std::ptr::null(),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI) as u16,
        fAnyOperationsAborted: 0,
        hNameMappings: std::ptr::null_mut(),
        lpszProgressTitle: std::ptr::null(),
    };

    // SAFETY: `wide` lives for the entire duration of `SHFileOperationW` and is properly
    // double-NUL-terminated as required by the Win32 Shell API specification.
    let res = unsafe { SHFileOperationW(&raw mut op) };
    if res == 0 && op.fAnyOperationsAborted == 0 {
        Ok(())
    } else {
        Err(Win32Error::RecycleBin(res))
    }
}

#[cfg(not(windows))]
pub fn move_to_recycle_bin(path: &Path) -> Result<(), Win32Error> {
    std::fs::remove_file(path).map_err(|_| Win32Error::RecycleBin(-1))
}

/// Opens the native OS file manager with `path` selected (Explorer / Finder / xdg-open).
pub fn reveal_in_explorer(path: &Path) -> Result<(), Win32Error> {
    #[cfg(windows)]
    {
        let arg = format!("/select,{}", path.display());
        Command::new("explorer.exe")
            .arg(arg)
            .spawn()
            .map_err(|e| Win32Error::Explorer(e.to_string()))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg("-R")
            .arg(path)
            .spawn()
            .map_err(|e| Win32Error::Explorer(e.to_string()))?;
        Ok(())
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let target = path.parent().unwrap_or(path);
        Command::new("xdg-open")
            .arg(target)
            .spawn()
            .map_err(|e| Win32Error::Explorer(e.to_string()))?;
        Ok(())
    }
}

/// Queries Windows Personalization registry (`AppsUseLightTheme`) to support `Auto` theme.
#[cfg(windows)]
pub fn is_windows_light_theme() -> bool {
    use std::ffi::c_void;
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW,
    };

    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
        .encode_utf16()
        .collect();
    let value: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();
    let mut data: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;

    // SAFETY: Both UTF-16 buffers are NUL-terminated; `data` is a 4-byte DWORD output buffer
    // whose exact byte length is passed in `size`.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&raw mut data).cast::<c_void>(),
            &raw mut size,
        )
    };
    if status == 0 {
        data != 0
    } else {
        false
    }
}

#[cfg(not(windows))]
pub fn is_windows_light_theme() -> bool {
    false
}

/// Detects the Windows system *Reduced Motion* accessibility setting
/// (`SPI_GETCLIENTAREAANIMATION` == 0 means animations are disabled by the user).
#[cfg(windows)]
pub fn is_reduced_motion_enabled() -> bool {
    use std::ffi::c_void;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
    };

    let mut animations_enabled: i32 = 1;
    // SAFETY: `animations_enabled` is a valid 4-byte BOOL receiving `SPI_GETCLIENTAREAANIMATION`.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&raw mut animations_enabled).cast::<c_void>(),
            0,
        )
    };
    ok != 0 && animations_enabled == 0
}

#[cfg(not(windows))]
pub fn is_reduced_motion_enabled() -> bool {
    false
}

/// Returns the Windows primary language identifier (`LANGID & 0x3FF`, e.g. `0x19` for Russian,
/// `0x09` for English, `0x07` for German) so `Language::Auto` matches the OS UI language.
#[cfg(windows)]
pub fn windows_primary_language_id() -> u16 {
    use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
    // SAFETY: `GetUserDefaultUILanguage` takes no pointers and returns a plain u16 LANGID.
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    lang_id & 0x03FF
}

#[cfg(not(windows))]
pub fn windows_primary_language_id() -> u16 {
    let lang = std::env::var("LC_ALL")
        .or_else(|_| std::env::var("LANG"))
        .unwrap_or_default()
        .to_ascii_lowercase();
    if lang.starts_with("ru") {
        0x19
    } else if lang.starts_with("de") {
        0x07
    } else if lang.starts_with("es") {
        0x0A
    } else if lang.starts_with("fr") {
        0x0C
    } else {
        0x09
    }
}
