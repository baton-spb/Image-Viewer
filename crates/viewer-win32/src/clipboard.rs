use std::borrow::Cow;

use arboard::{Clipboard, ImageData};

use crate::shell::Win32Error;

/// Copies an RGBA8 image buffer to the Windows system clipboard.
pub fn copy_image_rgba_to_clipboard(
    width: usize,
    height: usize,
    rgba: &[u8],
) -> Result<(), Win32Error> {
    let mut clipboard =
        Clipboard::new().map_err(|e| Win32Error::Clipboard(e.to_string()))?;
    let data = ImageData {
        width,
        height,
        bytes: Cow::Borrowed(rgba),
    };
    clipboard
        .set_image(data)
        .map_err(|e| Win32Error::Clipboard(e.to_string()))
}

/// Copies a UTF-8 string (such as the active file path) to the Windows clipboard.
pub fn copy_text_to_clipboard(text: &str) -> Result<(), Win32Error> {
    let mut clipboard =
        Clipboard::new().map_err(|e| Win32Error::Clipboard(e.to_string()))?;
    clipboard
        .set_text(text.to_owned())
        .map_err(|e| Win32Error::Clipboard(e.to_string()))
}
