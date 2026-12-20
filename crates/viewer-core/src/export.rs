use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageFormat, RgbaImage};

use crate::decoder::DecodedFrame;
use crate::error::{CoreError, CoreResult};

/// Normalized crop rectangle in `[0.0, 1.0]` coordinates relative to the transformed image.
#[derive(Debug, Clone, Copy)]
pub struct CropRectNorm {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Default for CropRectNorm {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            w: 1.0,
            h: 1.0,
        }
    }
}

/// Non-destructive visual transform state that can be exported to a new copy.
#[derive(Debug, Clone, Copy, Default)]
pub struct TransformSpec {
    /// Clockwise 90-degree increments: 0, 1 (90°), 2 (180°), 3 (270°).
    pub quarter_turns_cw: u8,
    pub flip_horizontal: bool,
    pub flip_vertical: bool,
    pub crop: CropRectNorm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Png,
    Jpeg,
    WebP,
}

impl ExportFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::WebP => "webp",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG (Lossless)",
            Self::Jpeg => "JPEG (Quality 92)",
            Self::WebP => "WebP",
        }
    }
}

/// Suggests a non-destructive copy path next to `source_path` (e.g. `photo_edited.png`).
pub fn suggest_export_path(source_path: &Path, format: ExportFormat) -> PathBuf {
    let stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("image");
    let dir = source_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty() && p.exists())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| dirs::picture_dir().unwrap_or_else(|| PathBuf::from(".")));

    let ext = format.extension();
    let candidate = dir.join(format!("{stem}_edited.{ext}"));
    if !candidate.exists() {
        return candidate;
    }
    for n in 2..=999 {
        let next = dir.join(format!("{stem}_edited_{n}.{ext}"));
        if !next.exists() {
            return next;
        }
    }
    candidate
}

/// Applies rotation, flip, and normalized crop to `frame`, returning a new RGBA8 image
/// without touching the original buffer. Shared by both file export and Copy Cropped.
pub fn extract_transformed_rgba(
    frame: &DecodedFrame,
    spec: TransformSpec,
) -> CoreResult<RgbaImage> {
    let mut img = RgbaImage::from_raw(frame.width, frame.height, (*frame.pixels).clone())
        .ok_or_else(|| CoreError::Export {
            path: PathBuf::from("<memory>"),
            message: "Invalid RGBA frame buffer dimensions".to_owned(),
        })?;

    img = match spec.quarter_turns_cw % 4 {
        1 => image::imageops::rotate90(&img),
        2 => image::imageops::rotate180(&img),
        3 => image::imageops::rotate270(&img),
        _ => img,
    };
    if spec.flip_horizontal {
        img = image::imageops::flip_horizontal(&img);
    }
    if spec.flip_vertical {
        img = image::imageops::flip_vertical(&img);
    }

    let (w, h) = img.dimensions();
    let cx = (spec.crop.x.clamp(0.0, 0.99) * w as f32).round() as u32;
    let cy = (spec.crop.y.clamp(0.0, 0.99) * h as f32).round() as u32;
    let cw = ((spec.crop.w.clamp(0.01, 1.0) * w as f32).round() as u32)
        .max(1)
        .min(w.saturating_sub(cx).max(1));
    let ch = ((spec.crop.h.clamp(0.01, 1.0) * h as f32).round() as u32)
        .max(1)
        .min(h.saturating_sub(cy).max(1));

    Ok(image::imageops::crop_imm(&img, cx, cy, cw, ch).to_image())
}

/// Applies rotation, flip, and crop to `frame` and saves to `dest_path` without modifying the original.
pub fn export_transformed_copy(
    frame: &DecodedFrame,
    spec: TransformSpec,
    dest_path: &Path,
    format: ExportFormat,
) -> CoreResult<PathBuf> {
    let cropped = extract_transformed_rgba(frame, spec)?;

    if let Some(parent) = dest_path.parent()
        && !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }

    match format {
        ExportFormat::Png => {
            cropped
                .save_with_format(dest_path, ImageFormat::Png)
                .map_err(|e| CoreError::Export {
                    path: dest_path.to_path_buf(),
                    message: e.to_string(),
                })?;
        }
        ExportFormat::Jpeg => {
            let rgb = DynamicImage::ImageRgba8(cropped).to_rgb8();
            let mut out = std::fs::File::create(dest_path).map_err(|source| CoreError::Io {
                path: dest_path.to_path_buf(),
                source,
            })?;
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92);
            enc.encode_image(&rgb).map_err(|e| CoreError::Export {
                path: dest_path.to_path_buf(),
                message: e.to_string(),
            })?;
        }
        ExportFormat::WebP => {
            cropped
                .save_with_format(dest_path, ImageFormat::WebP)
                .map_err(|e| CoreError::Export {
                    path: dest_path.to_path_buf(),
                    message: e.to_string(),
                })?;
        }
    }

    Ok(dest_path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::time::Duration;

    #[test]
    fn export_rotates_and_crops_cleanly() {
        let frame = DecodedFrame {
            width: 40,
            height: 20,
            pixels: Arc::new(vec![180u8; 40 * 20 * 4]),
            delay: Duration::ZERO,
        };
        let dest = std::env::temp_dir().join("neo_glass_viewer_export_test.png");
        let spec = TransformSpec {
            quarter_turns_cw: 1,
            flip_horizontal: true,
            flip_vertical: false,
            crop: CropRectNorm {
                x: 0.0,
                y: 0.0,
                w: 0.5,
                h: 0.5,
            },
        };
        let saved = export_transformed_copy(&frame, spec, &dest, ExportFormat::Png)
            .expect("export should succeed");
        let decoded = image::open(&saved).expect("reopen exported png");
        assert_eq!(decoded.width(), 10);
        assert_eq!(decoded.height(), 20);
        let _ = std::fs::remove_file(&saved);
    }
}
