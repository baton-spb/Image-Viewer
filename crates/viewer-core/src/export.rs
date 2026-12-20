use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageFormat, RgbaImage};
use rayon::prelude::*;

use crate::decoder::DecodedFrame;
use crate::error::{CoreError, CoreResult};

/// Non-destructive color adjustments shared 1:1 between the live GPU shader and CPU export.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorGrade {
    /// Exposure compensation in EV stops (`-2.0..=+2.0`).
    pub exposure: f32,
    /// Contrast adjustment (`-1.0..=+1.0`).
    pub contrast: f32,
    /// Saturation adjustment (`-1.0..=+1.0`).
    pub saturation: f32,
    /// Warm/cool white balance shift (`-1.0..=+1.0`).
    pub temperature: f32,
    /// Subtle unsharp mask intensity (`0.0..=1.0`).
    pub sharpness: f32,
}

impl Default for ColorGrade {
    fn default() -> Self {
        Self {
            exposure: 0.0,
            contrast: 0.0,
            saturation: 0.0,
            temperature: 0.0,
            sharpness: 0.0,
        }
    }
}

impl ColorGrade {
    pub fn is_neutral(self) -> bool {
        self.exposure.abs() < 0.002
            && self.contrast.abs() < 0.002
            && self.saturation.abs() < 0.002
            && self.temperature.abs() < 0.002
            && self.sharpness.abs() < 0.002
    }

    /// Applies the exact same exposure/temperature/contrast/saturation/sharpness math
    /// as the WGSL fragment shader to an RGBA8 image in parallel.
    pub fn apply_to_rgba_in_place(self, img: &mut RgbaImage) {
        if self.is_neutral() {
            return;
        }
        let exp = self.exposure.clamp(-2.0, 2.0);
        let contrast = self.contrast.clamp(-1.0, 1.0);
        let sat = self.saturation.clamp(-1.0, 1.0);
        let temp = self.temperature.clamp(-1.0, 1.0);
        let sharp = self.sharpness.clamp(0.0, 1.0);

        if sharp > 0.002 {
            apply_unsharp_mask_in_place(img, sharp);
        }

        let exp_mul = 2.0_f32.powf(exp);
        let r_wb = (1.0 + temp * 0.18).max(0.2);
        let b_wb = (1.0 - temp * 0.18).max(0.2);
        let c_mul = 1.0 + contrast * 0.85;
        let s_mul = (1.0 + sat).max(0.0);

        img.as_mut()
            .par_chunks_mut(64 * 1024)
            .for_each(|chunk| {
                for px in chunk.as_chunks_mut::<4>().0 {
                    // Convert sRGB -> approximate linear for exposure & temperature, then back
                    let mut r = srgb_to_linear(f32::from(px[0]) / 255.0) * exp_mul * r_wb;
                    let mut g = srgb_to_linear(f32::from(px[1]) / 255.0) * exp_mul;
                    let mut b = srgb_to_linear(f32::from(px[2]) / 255.0) * exp_mul * b_wb;

                    r = linear_to_srgb(r);
                    g = linear_to_srgb(g);
                    b = linear_to_srgb(b);

                    // Contrast in perceptual sRGB space
                    r = ((r - 0.5) * c_mul + 0.5).clamp(0.0, 1.0);
                    g = ((g - 0.5) * c_mul + 0.5).clamp(0.0, 1.0);
                    b = ((b - 0.5) * c_mul + 0.5).clamp(0.0, 1.0);

                    // Rec.709 luminance saturation
                    let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                    r = (luma + (r - luma) * s_mul).clamp(0.0, 1.0);
                    g = (luma + (g - luma) * s_mul).clamp(0.0, 1.0);
                    b = (luma + (b - luma) * s_mul).clamp(0.0, 1.0);

                    px[0] = (r * 255.0).round() as u8;
                    px[1] = (g * 255.0).round() as u8;
                    px[2] = (b * 255.0).round() as u8;
                }
            });
    }
}

fn srgb_to_linear(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn apply_unsharp_mask_in_place(img: &mut RgbaImage, strength: f32) {
    let (w, h) = img.dimensions();
    if w < 3 || h < 3 {
        return;
    }
    let src = img.as_raw().to_vec();
    let stride = (w as usize) * 4;
    let amount = strength * 0.45;
    let hu = h as usize;
    let wu = w as usize;

    img.as_mut()
        .par_chunks_exact_mut(stride)
        .enumerate()
        .for_each(|(y, row)| {
            if y == 0 || y + 1 == hu {
                return;
            }
            for x in 1..(wu - 1) {
                let i = y * stride + x * 4;
                let il = i - 4;
                let ir = i + 4;
                let iu = i - stride;
                let id = i + stride;
                for c in 0..3 {
                    let center = f32::from(src[i + c]);
                    let avg = (f32::from(src[il + c])
                        + f32::from(src[ir + c])
                        + f32::from(src[iu + c])
                        + f32::from(src[id + c]))
                        * 0.25;
                    let out = (center + (center - avg) * amount * 4.0).clamp(0.0, 255.0);
                    row[x * 4 + c] = out.round() as u8;
                }
            }
        });
}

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

/// Resizes an RGBA8 image cleanly with high-quality Lanczos3 resampling when target dimensions differ.
pub fn resize_rgba_high_quality(img: &RgbaImage, target_w: u32, target_h: u32) -> RgbaImage {
    let tw = target_w.clamp(1, crate::decoder::MAX_SAFE_DIMENSION);
    let th = target_h.clamp(1, crate::decoder::MAX_SAFE_DIMENSION);
    if img.width() == tw && img.height() == th {
        return img.clone();
    }
    image::imageops::resize(img, tw, th, image::imageops::FilterType::Lanczos3)
}

/// Encodes an RGBA8 image into in-memory bytes (used for live file-size estimation and file export).
pub fn encode_rgba_to_bytes(
    img: &RgbaImage,
    format: ExportFormat,
    jpeg_quality: u8,
) -> CoreResult<Vec<u8>> {
    let mut out = Vec::new();
    match format {
        ExportFormat::Png => {
            DynamicImage::ImageRgba8(img.clone())
                .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
                .map_err(|e| CoreError::Export {
                    path: PathBuf::from("<memory>"),
                    message: e.to_string(),
                })?;
        }
        ExportFormat::Jpeg => {
            let rgb = DynamicImage::ImageRgba8(img.clone()).to_rgb8();
            let q = jpeg_quality.clamp(10, 100);
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, q);
            enc.encode_image(&rgb).map_err(|e| CoreError::Export {
                path: PathBuf::from("<memory>"),
                message: e.to_string(),
            })?;
        }
        ExportFormat::WebP => {
            DynamicImage::ImageRgba8(img.clone())
                .write_to(&mut Cursor::new(&mut out), ImageFormat::WebP)
                .map_err(|e| CoreError::Export {
                    path: PathBuf::from("<memory>"),
                    message: e.to_string(),
                })?;
        }
    }
    Ok(out)
}

/// Saves an already-prepared RGBA8 image to `dest_path` in the chosen format & JPEG quality.
pub fn save_rgba_to_file(
    img: &RgbaImage,
    dest_path: &Path,
    format: ExportFormat,
    jpeg_quality: u8,
) -> CoreResult<PathBuf> {
    if let Some(parent) = dest_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|source| CoreError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let bytes = encode_rgba_to_bytes(img, format, jpeg_quality)?;
    std::fs::write(dest_path, bytes).map_err(|source| CoreError::Io {
        path: dest_path.to_path_buf(),
        source,
    })?;
    Ok(dest_path.to_path_buf())
}

/// Exports a single animation frame directly to a lossless PNG file.
pub fn export_frame_png(frame: &DecodedFrame, dest_path: &Path) -> CoreResult<PathBuf> {
    let img = RgbaImage::from_raw(frame.width, frame.height, (*frame.pixels).clone())
        .ok_or_else(|| CoreError::Export {
            path: dest_path.to_path_buf(),
            message: "Invalid frame RGBA buffer dimensions".to_owned(),
        })?;
    save_rgba_to_file(&img, dest_path, ExportFormat::Png, 95)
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

    #[test]
    fn color_grade_neutral_is_noop_and_extremes_clamp_safely() {
        let mut img = RgbaImage::from_pixel(16, 16, image::Rgba([100, 140, 180, 255]));
        let orig = img.clone();
        ColorGrade::default().apply_to_rgba_in_place(&mut img);
        assert_eq!(img, orig);

        let extreme = ColorGrade {
            exposure: 99.0,
            contrast: 99.0,
            saturation: -99.0,
            temperature: 99.0,
            sharpness: 99.0,
        };
        extreme.apply_to_rgba_in_place(&mut img);
        // Desaturated + high exposure must stay clamped in 0..=255 and preserve alpha
        let px = img.get_pixel(8, 8).0;
        assert_eq!(px[3], 255);
        assert!(px[0] == px[1] && px[1] == px[2]);
    }

    #[test]
    fn resize_and_encode_respects_jpeg_quality_and_dimensions() {
        let mut img = RgbaImage::new(120, 80);
        for (x, y, px) in img.enumerate_pixels_mut() {
            *px = image::Rgba([((x * 7) % 255) as u8, ((y * 11) % 255) as u8, 128, 255]);
        }
        let resized = resize_rgba_high_quality(&img, 60, 40);
        assert_eq!(resized.dimensions(), (60, 40));

        let low_q = encode_rgba_to_bytes(&resized, ExportFormat::Jpeg, 25).expect("low jpeg");
        let high_q = encode_rgba_to_bytes(&resized, ExportFormat::Jpeg, 98).expect("high jpeg");
        assert!(high_q.len() > low_q.len());
    }
}
