use crate::decoder::MAX_SAFE_DIMENSION;
use crate::error::{CoreError, CoreResult};

/// Maximum single-frame decoded RGBA8 allocation allowed (~1 GB guard against decompression bombs).
pub const MAX_SAFE_RGBA_BYTES: usize = 1024 * 1024 * 1024;

/// Windows reserved device filenames (case-insensitive, with or without extension).
const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Validates that a user-supplied filename (for rename or export) cannot escape the target
/// directory, inject NUL/control characters, or collide with reserved Windows device names.
pub fn sanitize_filename(raw: &str) -> CoreResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CoreError::Settings("Filename cannot be empty".to_owned()));
    }
    if trimmed.len() > 240 {
        return Err(CoreError::Settings("Filename is too long".to_owned()));
    }
    if trimmed == "." || trimmed == ".." || trimmed.contains("..") {
        return Err(CoreError::Settings(
            "Filename cannot contain parent directory references".to_owned(),
        ));
    }
    if trimmed.ends_with('.') || trimmed.ends_with(' ') {
        return Err(CoreError::Settings(
            "Filename cannot end with a dot or space".to_owned(),
        ));
    }
    for ch in trimmed.chars() {
        if ch.is_control()
            || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
        {
            return Err(CoreError::Settings(format!(
                "Filename contains forbidden character '{ch}'"
            )));
        }
    }
    let stem = trimmed.split('.').next().unwrap_or(trimmed);
    if WINDOWS_RESERVED_NAMES
        .iter()
        .any(|res| stem.eq_ignore_ascii_case(res))
    {
        return Err(CoreError::Settings(format!(
            "'{stem}' is a reserved Windows device name"
        )));
    }
    Ok(trimmed.to_owned())
}

/// Validates image dimensions and returns the exact checked RGBA8 byte size,
/// rejecting zero dimensions, oversized axes, integer overflow, and decompression bombs.
pub fn validate_rgba_dimensions(width: u32, height: u32) -> CoreResult<usize> {
    if width == 0 || height == 0 || width > MAX_SAFE_DIMENSION || height > MAX_SAFE_DIMENSION {
        return Err(CoreError::InvalidDimensions { width, height });
    }
    let pixels = (width as usize)
        .checked_mul(height as usize)
        .ok_or(CoreError::InvalidDimensions { width, height })?;
    let bytes = pixels
        .checked_mul(4)
        .ok_or(CoreError::InvalidDimensions { width, height })?;
    if bytes > MAX_SAFE_RGBA_BYTES {
        return Err(CoreError::InvalidDimensions { width, height });
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_filename_accepts_unicode_and_normal_names() {
        assert_eq!(
            sanitize_filename("photo_01.png").expect("valid"),
            "photo_01.png"
        );
        assert_eq!(
            sanitize_filename("Отпуск 2026.jpg").expect("valid unicode"),
            "Отпуск 2026.jpg"
        );
        assert_eq!(
            sanitize_filename("  trimmed.webp ").expect("valid trimmed"),
            "trimmed.webp"
        );
    }

    #[test]
    fn sanitize_filename_blocks_path_traversal_and_illegal_chars() {
        assert!(sanitize_filename("").is_err());
        assert!(sanitize_filename("   ").is_err());
        assert!(sanitize_filename("..").is_err());
        assert!(sanitize_filename("../secret.png").is_err());
        assert!(sanitize_filename("..\\secret.png").is_err());
        assert!(sanitize_filename("a/b.png").is_err());
        assert!(sanitize_filename("a\\b.png").is_err());
        assert!(sanitize_filename("evil\0.png").is_err());
        assert!(sanitize_filename("file:stream.png").is_err());
        assert!(sanitize_filename("trailing.").is_err());
    }

    #[test]
    fn sanitize_filename_blocks_windows_reserved_devices() {
        assert!(sanitize_filename("CON").is_err());
        assert!(sanitize_filename("con.png").is_err());
        assert!(sanitize_filename("NUL.jpg").is_err());
        assert!(sanitize_filename("LPT1.webp").is_err());
        assert!(sanitize_filename("COM9.txt").is_err());
        // Valid names merely starting with reserved prefix are fine
        assert!(sanitize_filename("console.png").is_ok());
    }

    #[test]
    fn validate_dimensions_blocks_bombs_and_overflow() {
        assert!(validate_rgba_dimensions(0, 100).is_err());
        assert!(validate_rgba_dimensions(100, 0).is_err());
        assert!(validate_rgba_dimensions(u32::MAX, u32::MAX).is_err());
        assert!(validate_rgba_dimensions(MAX_SAFE_DIMENSION + 1, 10).is_err());
        // 20000 x 20000 x 4 = 1.6 GB > MAX_SAFE_RGBA_BYTES (1 GB)
        assert!(validate_rgba_dimensions(20_000, 20_000).is_err());
        assert_eq!(
            validate_rgba_dimensions(1920, 1080).expect("valid HD"),
            1920 * 1080 * 4
        );
    }
}
