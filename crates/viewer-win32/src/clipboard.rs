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

/// Reads an RGBA8 image from the system clipboard (`Ctrl+V` instant paste),
/// strictly validating dimensions and buffer length before returning.
pub fn paste_image_rgba_from_clipboard() -> Result<(u32, u32, Vec<u8>), Win32Error> {
    let mut clipboard =
        Clipboard::new().map_err(|e| Win32Error::Clipboard(e.to_string()))?;
    let img = clipboard
        .get_image()
        .map_err(|e| Win32Error::Clipboard(e.to_string()))?;
    let w = u32::try_from(img.width)
        .map_err(|_| Win32Error::Clipboard("Clipboard image width overflow".to_owned()))?;
    let h = u32::try_from(img.height)
        .map_err(|_| Win32Error::Clipboard("Clipboard image height overflow".to_owned()))?;
    if w == 0 || h == 0 || w > 32_768 || h > 32_768 {
        return Err(Win32Error::Clipboard(format!(
            "Unsupported clipboard image dimensions: {w}x{h}"
        )));
    }
    let expected = (w as usize)
        .checked_mul(h as usize)
        .and_then(|p| p.checked_mul(4))
        .ok_or_else(|| Win32Error::Clipboard("Clipboard image byte size overflow".to_owned()))?;
    if img.bytes.len() < expected {
        return Err(Win32Error::Clipboard(
            "Clipboard image pixel buffer is truncated".to_owned(),
        ));
    }
    Ok((w, h, img.bytes[..expected].to_vec()))
}

/// Reads plain UTF-8 text from the clipboard (e.g. when the user copied a local file path).
pub fn paste_text_from_clipboard() -> Result<String, Win32Error> {
    let mut clipboard =
        Clipboard::new().map_err(|e| Win32Error::Clipboard(e.to_string()))?;
    clipboard
        .get_text()
        .map_err(|e| Win32Error::Clipboard(e.to_string()))
}
