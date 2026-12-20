//! Native Windows 10/11 OS integration layer.
//!
//! Covers:
//! - DWM backdrop effects (Mica / Acrylic / dark titlebar / rounded corners)
//! - Shell Recycle Bin deletion (`SHFileOperationW`) and Explorer reveal
//! - System clipboard (RGBA image & path copy)
//! - System theme & Reduced Motion detection
//! - Per-user Windows file association registration (`HKCU\Software\Classes`)

pub mod assoc;
pub mod backdrop;
pub mod clipboard;
pub mod http;
pub mod shell;

pub use assoc::{
    ASSOCIATED_EXTENSIONS, generate_registration_reg_script, register_file_associations,
    unregister_file_associations,
};
pub use backdrop::{BackdropStyle, apply_window_backdrop, place_window_behind_no_activate};
pub use clipboard::{
    copy_image_rgba_to_clipboard, copy_text_to_clipboard, paste_image_rgba_from_clipboard,
    paste_text_from_clipboard,
};
pub use http::{http_download_to_file, http_get_bytes};
pub use shell::{
    Win32Error, is_reduced_motion_enabled, is_windows_light_theme, move_to_recycle_bin,
    reveal_in_explorer, windows_primary_language_id,
};
