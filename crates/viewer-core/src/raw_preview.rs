//! Pure-Rust embedded JPEG preview extractor for Camera RAW (`DNG`, `CR2`, `NEF`, `ARW`,
//! `RAF`, `ORF`, `RW2`, `PEF`) and container formats containing an embedded JPEG preview.
//!
//! Modern DSLR/mirrorless RAW files embed a full-size sRGB JPEG preview (typically 1600–6000px)
//! inside the TIFF/IFD container. Scanning for valid SOI (`FF D8 FF`) .. EOI (`FF D9`) frames
//! and picking the largest decodable stream lets users browse folders of RAW photos at native
//! Rust speed with zero C/libraw dependencies.

/// Extracts the largest valid embedded JPEG stream (`FF D8 FF ... FF D9`) from `bytes`.
/// Ignores tiny thumbnails when a full-resolution preview is also present.
pub fn extract_embedded_jpeg_preview(bytes: &[u8]) -> Option<&[u8]> {
    if bytes.len() < 128 {
        return None;
    }

    let mut best: Option<&[u8]> = None;
    let mut i = 0usize;
    let limit = bytes.len().saturating_sub(4);

    while i < limit {
        // Look for JPEG SOI followed by a valid marker introducer (FF D8 FF xx)
        if bytes[i] == 0xFF
            && bytes[i + 1] == 0xD8
            && bytes[i + 2] == 0xFF
            && matches!(bytes[i + 3], 0xC0..=0xFE)
            && let Some(end) = find_jpeg_end(bytes, i)
        {
            let candidate = &bytes[i..end];
            // Skip tiny 160px EXIF thumbnails if we already found a larger preview,
            // otherwise record best candidate so far.
            if candidate.len() >= 1024
                && best.is_none_or(|prev| candidate.len() > prev.len())
            {
                best = Some(candidate);
            }
            i = end;
            continue;
        }
        i += 1;
    }

    best
}

/// Walks JPEG marker segments from `start` (at `FF D8`) to locate the matching EOI (`FF D9`)
/// cleanly without being fooled by stray bytes inside APP/EXIF segments.
fn find_jpeg_end(bytes: &[u8], start: usize) -> Option<usize> {
    let len = bytes.len();
    if start + 4 > len || bytes[start] != 0xFF || bytes[start + 1] != 0xD8 {
        return None;
    }
    let mut pos = start + 2;
    let mut saw_sof = false;

    while pos + 2 <= len {
        // Skip padding 0xFF bytes before marker
        if bytes[pos] != 0xFF {
            return None;
        }
        while pos < len && bytes[pos] == 0xFF {
            pos += 1;
        }
        if pos >= len {
            return None;
        }
        let marker = bytes[pos];
        pos += 1;

        match marker {
            // Standalone markers with no payload length
            0x00 | 0x01 | 0xD0..=0xD8 => continue,
            // EOI before SOS -> invalid/empty JPEG
            0xD9 => return if saw_sof { Some(pos) } else { None },
            // Start of Scan (SOS): skip header, then scan entropy-coded data for FF D9
            0xDA => {
                if pos + 2 > len {
                    return None;
                }
                let seg_len = u16::from_be_bytes([bytes[pos], bytes[pos + 1]]) as usize;
                if seg_len < 2 || pos + seg_len > len {
                    return None;
                }
                pos += seg_len;
                while pos + 1 < len {
                    if bytes[pos] == 0xFF {
                        let next = bytes[pos + 1];
                        if next == 0x00 || (0xD0..=0xD7).contains(&next) || next == 0xFF {
                            pos += 2;
                            continue;
                        }
                        if next == 0xD9 {
                            return Some(pos + 2);
                        }
                        // Another marker (e.g. progressive multi-scan SOS / DHT / DQT)
                        break;
                    }
                    pos += 1;
                }
            }
            // Start of Frame markers (baseline / extended / progressive)
            0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF => {
                saw_sof = true;
                if pos + 2 > len {
                    return None;
                }
                let seg_len = u16::from_be_bytes([bytes[pos], bytes[pos + 1]]) as usize;
                if seg_len < 2 || pos + seg_len > len {
                    return None;
                }
                pos += seg_len;
            }
            // Standard length-prefixed marker segments (APPn, DQT, DHT, DRI, COM, etc.)
            _ => {
                if pos + 2 > len {
                    return None;
                }
                let seg_len = u16::from_be_bytes([bytes[pos], bytes[pos + 1]]) as usize;
                if seg_len < 2 || pos + seg_len > len {
                    return None;
                }
                pos += seg_len;
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageEncoder, RgbImage};

    fn make_real_jpeg(w: u32, h: u32) -> Vec<u8> {
        let mut img = RgbImage::new(w, h);
        for (x, y, px) in img.enumerate_pixels_mut() {
            *px = image::Rgb([(x * 5 % 255) as u8, (y * 7 % 255) as u8, 128]);
        }
        let mut out = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85)
            .write_image(&img, w, h, image::ExtendedColorType::Rgb8)
            .expect("encode test jpeg");
        out
    }

    #[test]
    fn extracts_largest_embedded_jpeg_from_raw_container() {
        let small = make_real_jpeg(48, 32);
        let large = make_real_jpeg(320, 200);
        assert!(large.len() > small.len());

        let mut fake_raw = vec![0x49, 0x49, 0x2A, 0x00, 0x08, 0x00, 0x00, 0x00];
        fake_raw.extend_from_slice(&[0x11; 64]);
        fake_raw.extend_from_slice(&small);
        fake_raw.extend_from_slice(&[0x22; 128]);
        fake_raw.extend_from_slice(&large);
        fake_raw.extend_from_slice(&[0x33; 64]);

        let extracted = extract_embedded_jpeg_preview(&fake_raw).expect("should find preview");
        assert_eq!(extracted.len(), large.len());
        let decoded = image::load_from_memory(extracted).expect("extracted jpeg should decode");
        assert_eq!((decoded.width(), decoded.height()), (320, 200));
    }

    #[test]
    fn corrupt_or_empty_bytes_return_none_without_panicking() {
        assert!(extract_embedded_jpeg_preview(&[]).is_none());
        assert!(extract_embedded_jpeg_preview(&[0xFF; 512]).is_none());
        let mut truncated = make_real_jpeg(120, 80);
        truncated.truncate(truncated.len() / 2);
        assert!(extract_embedded_jpeg_preview(&truncated).is_none());
    }
}
