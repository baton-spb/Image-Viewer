#[cfg(windows)]
use std::ffi::c_void;

/// Native Windows DWM backdrop material.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackdropStyle {
    None,
    Mica,
    Acrylic,
}

/// Applies native Windows DWM styling: immersive dark/light titlebar on Windows 10 & 11,
/// plus Windows 11 rounded corners, matching caption/border color, and Mica/Acrylic backdrop.
///
/// NOTE: Deliberately avoids the undocumented Windows 10 `SetWindowCompositionAttribute`
/// (`ACCENT_ENABLE_ACRYLICBLURBEHIND`) hack on decorated windows, because Windows 10 DWM
/// paints that accent policy over the invisible 7px `SM_CXSIZEFRAME` resize margins outside
/// the visible 1px window border (creating dark bars sticking out past the window edges).
#[cfg(windows)]
pub fn apply_window_backdrop(hwnd: isize, dark_mode: bool, style: BackdropStyle) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;

    let hwnd_ptr = hwnd as HWND;
    if hwnd_ptr.is_null() {
        return;
    }

    // DWMWA_USE_IMMERSIVE_DARK_MODE: 20 (Win10 20H1+ / Win11), 19 (older Win10 1903/1909)
    const DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1: u32 = 19;
    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    // DWMWA_WINDOW_CORNER_PREFERENCE (33) -> DWMWCP_ROUND (2) [Windows 11+]
    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_ROUND: u32 = 2;
    // DWMWA_BORDER_COLOR (34) & DWMWA_CAPTION_COLOR (35) [Windows 11+, COLORREF = 0x00BBGGRR]
    const DWMWA_BORDER_COLOR: u32 = 34;
    const DWMWA_CAPTION_COLOR: u32 = 35;
    // DWMWA_SYSTEMBACKDROP_TYPE (38) -> 1 = None, 2 = Mica, 3 = Acrylic [Windows 11 22H2+]
    const DWMWA_SYSTEMBACKDROP_TYPE: u32 = 38;

    let dark_val: i32 = i32::from(dark_mode);
    // SAFETY: `hwnd_ptr` is a valid top-level window handle obtained from winit's raw-window-handle,
    // and `dark_val` is a valid 4-byte BOOL passed by pointer with exact matching size.
    unsafe {
        let hr = DwmSetWindowAttribute(
            hwnd_ptr,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const dark_val).cast::<c_void>(),
            std::mem::size_of::<i32>() as u32,
        );
        if hr != 0 {
            let _ = DwmSetWindowAttribute(
                hwnd_ptr,
                DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1,
                (&raw const dark_val).cast::<c_void>(),
                std::mem::size_of::<i32>() as u32,
            );
        }
    }

    let corner_pref: u32 = DWMWCP_ROUND;
    // SAFETY: `corner_pref` is a 4-byte DWM_WINDOW_CORNER_PREFERENCE value passed with exact size.
    // Safely no-ops with E_INVALIDARG on Windows 10.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd_ptr,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const corner_pref).cast::<c_void>(),
            std::mem::size_of::<u32>() as u32,
        );
    }

    // Match titlebar & 1px border tone seamlessly on Windows 11 (COLORREF is 0x00BBGGRR).
    // Safely ignored on Windows 10 without affecting the invisible resize margin.
    let caption_color: u32 = if dark_mode { 0x001E_1714 } else { 0x00FB_F8F6 };
    let border_color: u32 = if dark_mode { 0x0034_2B26 } else { 0x00E4_DCE0 };
    // SAFETY: Both COLORREF values are valid 4-byte u32 values passed with exact size.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd_ptr,
            DWMWA_CAPTION_COLOR,
            (&raw const caption_color).cast::<c_void>(),
            std::mem::size_of::<u32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd_ptr,
            DWMWA_BORDER_COLOR,
            (&raw const border_color).cast::<c_void>(),
            std::mem::size_of::<u32>() as u32,
        );
    }

    let backdrop_val: u32 = match style {
        BackdropStyle::None => 1,
        BackdropStyle::Mica => 2,
        BackdropStyle::Acrylic => 3,
    };

    // SAFETY: `backdrop_val` is a 4-byte DWM_SYSTEMBACKDROP_TYPE enum value passed with exact size.
    // Supported natively on Windows 11 22H2+; safely ignored on Windows 10 so the non-client
    // resize frame stays completely transparent and crisp.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd_ptr,
            DWMWA_SYSTEMBACKDROP_TYPE,
            (&raw const backdrop_val).cast::<c_void>(),
            std::mem::size_of::<u32>() as u32,
        );
    }

    // Replace the default bright-white Win32 window background brush with a matching dark/light
    // Neo Glass tone so startup and live window resizing NEVER flash blinding white.
    set_window_background_brush(hwnd_ptr, dark_mode);
}

#[cfg(windows)]
fn set_window_background_brush(hwnd: windows_sys::Win32::Foundation::HWND, dark_mode: bool) {
    use windows_sys::Win32::Graphics::Gdi::{CreateSolidBrush, DeleteObject};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GCLP_HBRBACKGROUND, SetClassLongPtrW};

    // COLORREF is 0x00BBGGRR: dark #12151c vs light #f2f4f8
    let colorref: u32 = if dark_mode { 0x001C_1512 } else { 0x00F8_F4F2 };
    // SAFETY: `hwnd` is a valid top-level window handle; `CreateSolidBrush` returns a valid GDI
    // brush (or null on failure). Replacing `GCLP_HBRBACKGROUND` returns the previous brush handle.
    unsafe {
        let brush = CreateSolidBrush(colorref);
        if !brush.is_null() {
            let prev = SetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND, brush as isize);
            // Only delete custom GDI brushes (system stock colors are small integer constants <= 32).
            if prev > 32 {
                let _ = DeleteObject(prev as *mut c_void);
            }
        }
    }
}

/// Ensures a window stays at the bottom of the Z-order without activating or stealing focus.
/// Used during headless-friendly `--screenshot` captures on Windows.
#[cfg(windows)]
pub fn place_window_behind_no_activate(hwnd: isize) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        HWND_BOTTOM, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos,
    };

    let hwnd_ptr = hwnd as HWND;
    if hwnd_ptr.is_null() {
        return;
    }
    // SAFETY: `hwnd_ptr` is a valid window handle; `SetWindowPos` with `HWND_BOTTOM | SWP_NOACTIVATE`
    // only adjusts Z-order without changing geometry or taking focus.
    unsafe {
        let _ = SetWindowPos(
            hwnd_ptr,
            HWND_BOTTOM,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

#[cfg(not(windows))]
pub fn apply_window_backdrop(_hwnd: isize, _dark_mode: bool, _style: BackdropStyle) {}

#[cfg(not(windows))]
pub fn place_window_behind_no_activate(_hwnd: isize) {}
