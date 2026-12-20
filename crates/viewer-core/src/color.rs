use qcms::{DataType, Intent, Profile, Transform};
use rayon::prelude::*;

/// Describes the color profile applied during decoding.
#[derive(Debug, Clone)]
pub struct ColorProfileInfo {
    pub label: String,
    pub transformed_to_srgb: bool,
}

impl Default for ColorProfileInfo {
    fn default() -> Self {
        Self {
            label: "sRGB (default)".to_owned(),
            transformed_to_srgb: false,
        }
    }
}

/// Converts an RGBA8 pixel buffer in-place from an embedded ICC profile to sRGB
/// using `qcms` (pure Rust, Firefox's CMS). Falls back safely if the profile is
/// missing, invalid, or already standard sRGB.
pub fn convert_icc_to_srgb_in_place(rgba: &mut [u8], icc_bytes: Option<&[u8]>) -> ColorProfileInfo {
    let Some(bytes) = icc_bytes else {
        return ColorProfileInfo::default();
    };
    if bytes.is_empty() {
        return ColorProfileInfo::default();
    }

    let Some(src_profile) = Profile::new_from_slice(bytes, false) else {
        return ColorProfileInfo {
            label: "sRGB (unrecognized ICC fallback)".to_owned(),
            transformed_to_srgb: false,
        };
    };

    let profile_desc = extract_icc_description(bytes).unwrap_or_else(|| "Embedded ICC".to_owned());

    // Skip costly transform if description clearly indicates standard sRGB.
    let lower = profile_desc.to_ascii_lowercase();
    if lower.contains("srgb") && !lower.contains("display p3") && !lower.contains("adobe") {
        return ColorProfileInfo {
            label: profile_desc,
            transformed_to_srgb: false,
        };
    }

    let dst_profile = Profile::new_sRGB();
    let Some(transform) = Transform::new_to(
        &src_profile,
        &dst_profile,
        DataType::RGBA8,
        DataType::RGBA8,
        Intent::Perceptual,
    ) else {
        return ColorProfileInfo {
            label: format!("{profile_desc} (passthrough)"),
            transformed_to_srgb: false,
        };
    };

    // Parallelize ICC transform across CPU cores for large buffers (> 256 KB).
    if rgba.len() >= 256 * 1024 {
        rgba.par_chunks_mut(256 * 1024).for_each(|chunk| {
            transform.apply(chunk);
        });
    } else {
        transform.apply(rgba);
    }

    ColorProfileInfo {
        label: format!("{profile_desc} -> sRGB"),
        transformed_to_srgb: true,
    }
}

/// Best-effort ASCII/UTF-16BE extraction of the ICC `desc` tag so the Inspector
/// shows human-readable profile names like "Display P3" or "Adobe RGB (1998)".
fn extract_icc_description(bytes: &[u8]) -> Option<String> {
    if bytes.len() < 132 {
        return None;
    }
    let tag_count = u32::from_be_bytes([bytes[128], bytes[129], bytes[130], bytes[131]]) as usize;
    let table_start = 132usize;

    for i in 0..tag_count.min(128) {
        let off = table_start.checked_add(i * 12)?;
        if off + 12 > bytes.len() {
            break;
        }
        if &bytes[off..off + 4] == b"desc" {
            let tag_offset = u32::from_be_bytes([
                bytes[off + 4],
                bytes[off + 5],
                bytes[off + 6],
                bytes[off + 7],
            ]) as usize;
            let tag_size = u32::from_be_bytes([
                bytes[off + 8],
                bytes[off + 9],
                bytes[off + 10],
                bytes[off + 11],
            ]) as usize;
            if tag_offset + tag_size > bytes.len() || tag_size < 12 {
                return None;
            }
            let slice = &bytes[tag_offset..tag_offset + tag_size];
            if &slice[0..4] == b"desc" && slice.len() >= 12 {
                let ascii_len = u32::from_be_bytes([slice[8], slice[9], slice[10], slice[11]]) as usize;
                let end = (12 + ascii_len).min(slice.len());
                let text = String::from_utf8_lossy(&slice[12..end])
                    .trim_matches('\0')
                    .trim()
                    .to_owned();
                if !text.is_empty() {
                    return Some(text);
                }
            } else if &slice[0..4] == b"mluc" && slice.len() >= 28 {
                let str_len = u32::from_be_bytes([slice[20], slice[21], slice[22], slice[23]]) as usize;
                let str_off = u32::from_be_bytes([slice[24], slice[25], slice[26], slice[27]]) as usize;
                if str_off + str_len <= slice.len() && str_len >= 2 {
                    let utf16: Vec<u16> = slice[str_off..str_off + str_len]
                        .as_chunks::<2>().0.iter()
                        .map(|c| u16::from_be_bytes([c[0], c[1]]))
                        .collect();
                    let text = String::from_utf16_lossy(&utf16)
                        .trim_matches('\0')
                        .trim()
                        .to_owned();
                    if !text.is_empty() {
                        return Some(text);
                    }
                }
            }
        }
    }
    None
}
