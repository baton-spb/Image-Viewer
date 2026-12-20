use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use rayon::prelude::*;

use crate::color::ColorProfileInfo;
use crate::decoder::{
    DecodedFrame, DecodedImage, ThumbnailImage, analyze_pixels, thumbnail_from_frame,
};
use crate::exif::{ExifMetadata, ExifOrientation};
use crate::scanner::{ImageEntry, ImageFormatKind};

/// Curated built-in sample gallery shown when the viewer starts without an explicit file/folder.
/// Switching to any user file or folder immediately replaces the sample gallery.
pub fn sample_entries() -> Vec<ImageEntry> {
    let specs = [
        ("Nordic_Aurora_Fjord.png", ImageFormatKind::Png, 4_286_400),
        ("Neo_Prism_Refraction.png", ImageFormatKind::Png, 3_912_100),
        ("Alpine_Amber_Dusk.jpg", ImageFormatKind::Jpeg, 2_845_600),
        ("Kyoto_Glass_Pavilion.webp", ImageFormatKind::WebP, 2_190_300),
        ("Chromatic_Studio_Reference.png", ImageFormatKind::Png, 3_440_000),
    ];

    specs
        .into_iter()
        .enumerate()
        .map(|(idx, (name, format, fake_size))| ImageEntry {
            path: PathBuf::from(format!("sample://{name}")),
            file_name: name.to_owned(),
            format,
            file_size: fake_size,
            modified_unix_secs: None,
            sample_id: Some(idx),
        })
        .collect()
}

/// Renders one of the built-in high-resolution procedural sample images in parallel.
pub fn generate_sample_image(sample_id: usize) -> DecodedImage {
    let width = 1440u32;
    let height = 900u32;
    let row_stride = (width as usize) * 4;
    let mut pixels = vec![0u8; row_stride * (height as usize)];

    pixels
        .par_chunks_exact_mut(row_stride)
        .enumerate()
        .for_each(|(y, row)| {
            let v = y as f32 / (height - 1) as f32;
            for x in 0..width as usize {
                let u = x as f32 / (width - 1) as f32;
                let (r, g, b) = match sample_id % 5 {
                    0 => shade_aurora_fjord(u, v),
                    1 => shade_glass_prism(u, v),
                    2 => shade_alpine_dusk(u, v),
                    3 => shade_glass_pavilion(u, v),
                    _ => shade_chromatic_studio(u, v),
                };
                let base = x * 4;
                row[base] = to_u8(r);
                row[base + 1] = to_u8(g);
                row[base + 2] = to_u8(b);
                row[base + 3] = 255;
            }
        });

    let analysis = analyze_pixels(&pixels, width, height);
    let (format, file_size, exif, profile) = sample_metadata(sample_id);

    DecodedImage {
        width,
        height,
        original_width: width,
        original_height: height,
        is_preview: false,
        format,
        file_size,
        frames: vec![DecodedFrame {
            width,
            height,
            pixels: Arc::new(pixels),
            delay: Duration::ZERO,
        }],
        exif,
        color_profile: profile,
        histogram: analysis.histogram,
        ambient: analysis.ambient,
        has_alpha: analysis.has_alpha,
        pixel_format: "RGBA 8-bit".to_owned(),
        dominant_colors: analysis.dominant_colors,
        modified_unix_secs: None,
        created_unix_secs: None,
        sha256_hex: None,
    }
}

pub fn generate_sample_thumbnail(sample_id: usize) -> ThumbnailImage {
    let width = 176u32;
    let height = 110u32;
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    for y in 0..height as usize {
        let v = y as f32 / (height - 1) as f32;
        for x in 0..width as usize {
            let u = x as f32 / (width - 1) as f32;
            let (r, g, b) = match sample_id % 5 {
                0 => shade_aurora_fjord(u, v),
                1 => shade_glass_prism(u, v),
                2 => shade_alpine_dusk(u, v),
                3 => shade_glass_pavilion(u, v),
                _ => shade_chromatic_studio(u, v),
            };
            let base = (y * width as usize + x) * 4;
            pixels[base] = to_u8(r);
            pixels[base + 1] = to_u8(g);
            pixels[base + 2] = to_u8(b);
            pixels[base + 3] = 255;
        }
    }
    let frame = DecodedFrame {
        width,
        height,
        pixels: Arc::new(pixels),
        delay: Duration::ZERO,
    };
    thumbnail_from_frame(&frame).unwrap_or(ThumbnailImage {
        width,
        height,
        pixels: frame.pixels,
    })
}

fn sample_metadata(sample_id: usize) -> (ImageFormatKind, u64, ExifMetadata, ColorProfileInfo) {
    match sample_id % 5 {
        0 => (
            ImageFormatKind::Png,
            4_286_400,
            ExifMetadata {
                orientation: ExifOrientation::Normal,
                camera_make: Some("Hasselblad".to_owned()),
                camera_model: Some("X2D 100C".to_owned()),
                lens_model: Some("XCD 38mm f/2.5V".to_owned()),
                iso: Some("ISO 400".to_owned()),
                exposure_time: Some("1/15s".to_owned()),
                f_number: Some("f/2.5".to_owned()),
                focal_length: Some("38 mm".to_owned()),
                date_taken: Some("2026-11-18 23:14:09".to_owned()),
                color_space: Some("Display P3 -> sRGB".to_owned()),
                ..ExifMetadata::default()
            },
            ColorProfileInfo {
                label: "Display P3 -> sRGB".to_owned(),
                transformed_to_srgb: true,
            },
        ),
        1 => (
            ImageFormatKind::Png,
            3_912_100,
            ExifMetadata {
                orientation: ExifOrientation::Normal,
                camera_make: Some("Leica".to_owned()),
                camera_model: Some("SL3".to_owned()),
                lens_model: Some("APO-Summicron-SL 50mm".to_owned()),
                iso: Some("ISO 100".to_owned()),
                exposure_time: Some("1/320s".to_owned()),
                f_number: Some("f/2.0".to_owned()),
                focal_length: Some("50 mm".to_owned()),
                date_taken: Some("2026-10-04 16:42:31".to_owned()),
                color_space: Some("sRGB".to_owned()),
                ..ExifMetadata::default()
            },
            ColorProfileInfo::default(),
        ),
        2 => (
            ImageFormatKind::Jpeg,
            2_845_600,
            ExifMetadata {
                orientation: ExifOrientation::Normal,
                camera_make: Some("Sony".to_owned()),
                camera_model: Some("ILCE-7RM5".to_owned()),
                lens_model: Some("FE 24-70mm F2.8 GM II".to_owned()),
                iso: Some("ISO 160".to_owned()),
                exposure_time: Some("1/125s".to_owned()),
                f_number: Some("f/4.0".to_owned()),
                focal_length: Some("35 mm".to_owned()),
                date_taken: Some("2026-09-21 19:27:55".to_owned()),
                color_space: Some("Adobe RGB -> sRGB".to_owned()),
                ..ExifMetadata::default()
            },
            ColorProfileInfo {
                label: "Adobe RGB (1998) -> sRGB".to_owned(),
                transformed_to_srgb: true,
            },
        ),
        3 => (
            ImageFormatKind::WebP,
            2_190_300,
            ExifMetadata {
                orientation: ExifOrientation::Normal,
                camera_make: Some("Fujifilm".to_owned()),
                camera_model: Some("GFX 100 II".to_owned()),
                lens_model: Some("GF 45mm f/2.8 R WR".to_owned()),
                iso: Some("ISO 200".to_owned()),
                exposure_time: Some("1/500s".to_owned()),
                f_number: Some("f/5.6".to_owned()),
                focal_length: Some("45 mm".to_owned()),
                date_taken: Some("2026-08-12 07:15:12".to_owned()),
                color_space: Some("sRGB".to_owned()),
                ..ExifMetadata::default()
            },
            ColorProfileInfo::default(),
        ),
        _ => (
            ImageFormatKind::Png,
            3_440_000,
            ExifMetadata {
                orientation: ExifOrientation::Normal,
                camera_make: Some("Phase One".to_owned()),
                camera_model: Some("IQ4 150MP".to_owned()),
                lens_model: Some("Schneider 80mm LS f/2.8".to_owned()),
                iso: Some("ISO 50".to_owned()),
                exposure_time: Some("1/160s".to_owned()),
                f_number: Some("f/8.0".to_owned()),
                focal_length: Some("80 mm".to_owned()),
                date_taken: Some("2026-12-01 11:00:00".to_owned()),
                color_space: Some("sRGB IEC61966-2.1".to_owned()),
                ..ExifMetadata::default()
            },
            ColorProfileInfo {
                label: "sRGB IEC61966-2.1".to_owned(),
                transformed_to_srgb: false,
            },
        ),
    }
}

fn shade_aurora_fjord(u: f32, v: f32) -> (f32, f32, f32) {
    // Deep arctic twilight sky
    let sky_t = v.clamp(0.0, 1.0);
    let mut r = lerp(0.02, 0.05, sky_t);
    let mut g = lerp(0.04, 0.12, sky_t);
    let mut b = lerp(0.11, 0.24, sky_t);

    // Subtle stars in upper sky
    let star_h = hash21((u * 420.0).floor(), (v * 260.0).floor());
    if v < 0.58 && star_h > 0.9965 {
        let twinkle = (star_h - 0.9965) / 0.0035;
        let s = twinkle * (1.0 - v * 1.4).max(0.0) * 0.95;
        r += s * 0.85;
        g += s * 0.92;
        b += s;
    }

    // Flowing aurora ribbons (emerald -> cyan -> violet crown)
    let wave1 = 0.28 + 0.075 * (u * 5.2 + 0.4).sin() + 0.03 * (u * 11.7).cos();
    let wave2 = 0.36 + 0.065 * (u * 4.1 - 1.1).sin() + 0.025 * (u * 9.3 + 1.0).sin();
    let d1 = ((v - wave1) / 0.14).abs();
    let d2 = ((v - wave2) / 0.17).abs();
    let curtain = (0.55 + 0.45 * (u * 34.0 + v * 6.0).sin()) * (1.0 - (v - 0.10).clamp(0.0, 1.0) * 0.65);

    let glow1 = (-d1 * d1 * 2.6).exp() * curtain * 0.92;
    let glow2 = (-d2 * d2 * 2.2).exp() * (0.6 + 0.4 * (u * 23.0 - 2.0).cos()) * 0.72;

    r += glow1 * 0.10 + glow2 * 0.48;
    g += glow1 * 0.88 + glow2 * 0.34;
    b += glow1 * 0.66 + glow2 * 0.92;

    // Distant snowy fjord peaks
    let horizon = 0.63;
    let peak_far = horizon
        - 0.13 * (u * 6.2 + 0.8).sin().abs().powf(1.3)
        - 0.05 * (u * 17.0).cos().abs();
    let peak_near = horizon + 0.02
        - 0.11 * ((u - 0.18) * 5.4).cos().abs().powf(1.5)
        - 0.035 * (u * 23.0 + 0.5).sin().abs();

    if v > peak_far && v <= horizon + 0.03 {
        let snow = smoothstep(peak_far, peak_far + 0.035, v);
        r = lerp(0.11, 0.05, snow) + glow1 * 0.05;
        g = lerp(0.20, 0.09, snow) + glow1 * 0.16;
        b = lerp(0.30, 0.16, snow) + glow2 * 0.15;
    }

    if v > peak_near && v <= horizon + 0.04 {
        let ridge = smoothstep(peak_near, peak_near + 0.012, v);
        r = lerp(0.08, 0.025, ridge) + glow1 * 0.02;
        g = lerp(0.14, 0.045, ridge) + glow1 * 0.07;
        b = lerp(0.20, 0.085, ridge) + glow2 * 0.08;
    }

    // Fjord water reflection below horizon
    if v > horizon + 0.03 {
        let depth = ((v - horizon) / (1.0 - horizon)).clamp(0.0, 1.0);
        let ripple = 0.012 * (v * 140.0 + u * 22.0).sin() * (0.3 + depth);
        let ref_v = (horizon - (v - horizon) * 0.82 + ripple).clamp(0.05, horizon);
        let rd1 = ((ref_v - wave1) / 0.16).abs();
        let rd2 = ((ref_v - wave2) / 0.20).abs();
        let rg1 = (-rd1 * rd1 * 2.2).exp() * 0.58;
        let rg2 = (-rd2 * rd2 * 1.9).exp() * 0.44;
        let shimmer = 0.88 + 0.12 * (u * 90.0 + v * 210.0).sin();
        r = (0.02 + rg1 * 0.08 + rg2 * 0.34) * shimmer;
        g = (0.05 + rg1 * 0.62 + rg2 * 0.24) * shimmer;
        b = (0.10 + rg1 * 0.48 + rg2 * 0.68) * shimmer;
        // Soft foreground moonlight path
        let path_d = ((u - 0.52) / (0.08 + depth * 0.18)).abs();
        let moon_path = (-path_d * path_d * 3.0).exp() * (0.12 + 0.14 * (v * 180.0).cos().abs());
        r += moon_path * 0.5;
        g += moon_path * 0.85;
        b += moon_path * 0.95;
    }

    (r, g, b)
}

fn shade_glass_prism(u: f32, v: f32) -> (f32, f32, f32) {
    let cx = (u - 0.5) * 1.6;
    let cy = v - 0.5;

    // Obsidian architectural studio backdrop
    let bg = 0.04 + 0.06 * (1.0 - (cx * cx + cy * cy).sqrt()).max(0.0);
    let mut r = bg * 0.85;
    let mut g = bg * 0.95;
    let mut b = bg * 1.35;

    // Three layered refractive glass orbs/lenses
    let orbs = [
        (-0.28f32, -0.06f32, 0.33f32, (0.18f32, 0.72f32, 0.98f32)),
        (0.22, 0.05, 0.36, (0.86, 0.28, 0.76)),
        (0.0, -0.02, 0.26, (0.30, 0.95, 0.78)),
    ];

    for (ox, oy, rad, (cr, cg, cb)) in orbs {
        let dx = cx - ox;
        let dy = cy - oy;
        let dist = (dx * dx + dy * dy).sqrt();
        // Outer caustic halo
        let halo = (-((dist - rad).max(0.0) / 0.14).powi(2) * 2.5).exp() * 0.32;
        r += cr * halo;
        g += cg * halo;
        b += cb * halo;

        if dist < rad {
            let nd = dist / rad;
            let fresnel = nd.powf(3.2);
            let spec = (-(dx + rad * 0.35).powi(2) * 18.0 - (dy + rad * 0.38).powi(2) * 18.0).exp();
            let rim = (-((nd - 0.96) / 0.035).powi(2)).exp();
            r = r * 0.55 + cr * (0.28 + fresnel * 0.62) + spec * 0.85 + rim * 0.55;
            g = g * 0.55 + cg * (0.28 + fresnel * 0.62) + spec * 0.90 + rim * 0.62;
            b = b * 0.55 + cb * (0.28 + fresnel * 0.62) + spec * 0.98 + rim * 0.70;
        }
    }

    // Dispersive light beam cutting diagonally through the prism
    let beam_dist = ((cy + 0.18 * cx) - 0.02 * (cx * 6.0).sin()).abs();
    let beam = (-beam_dist * beam_dist * 420.0).exp();
    let dispersion = smoothstep(-0.15, 0.55, cx);
    r += beam * lerp(0.95, 1.0, dispersion) * 0.65;
    g += beam * lerp(0.95, 0.65, dispersion) * 0.65;
    b += beam * lerp(0.98, 0.35, dispersion) * 0.65;

    (r, g, b)
}

fn shade_alpine_dusk(u: f32, v: f32) -> (f32, f32, f32) {
    // Warm golden-hour gradient from deep indigo zenith to coral/amber horizon
    let horizon = 0.62;
    let sky_t = (v / horizon).clamp(0.0, 1.0);
    let mut r = lerp(0.09, 0.98, sky_t.powf(1.5));
    let mut g = lerp(0.11, 0.48, sky_t.powf(1.7));
    let mut b = lerp(0.26, 0.30, sky_t.powf(0.8));

    // Glowing setting sun disk
    let sx = (u - 0.64) * 1.6;
    let sy = v - 0.48;
    let sd = (sx * sx + sy * sy).sqrt();
    let sun_glow = (-sd * sd * 14.0).exp() * 0.85 + (-sd * sd * 160.0).exp() * 1.2;
    r += sun_glow * 1.0;
    g += sun_glow * 0.72;
    b += sun_glow * 0.34;

    // Three layered mountain ridges with atmospheric perspective
    let layers = [
        (0.56f32, 0.10f32, 4.5f32, 0.4f32, (0.36f32, 0.22f32, 0.34f32)),
        (0.64, 0.11, 6.2, 2.1, (0.20, 0.13, 0.24)),
        (0.74, 0.09, 8.8, 0.9, (0.08, 0.07, 0.13)),
    ];

    for (base_h, amp, freq, phase, (mr, mg, mb)) in layers {
        let ridge = base_h
            - amp * (u * freq + phase).sin().abs().powf(1.2)
            - amp * 0.28 * (u * freq * 2.7 - phase).cos().abs();
        if v > ridge {
            let mist = smoothstep(ridge, ridge + 0.18, v);
            let rim = (-((v - ridge) / 0.008).powi(2)).exp() * 0.28;
            r = lerp(mr, mr * 0.65, mist) + rim * 1.0;
            g = lerp(mg, mg * 0.65, mist) + rim * 0.55;
            b = lerp(mb, mb * 0.75, mist) + rim * 0.30;
        }
    }

    (r, g, b)
}

fn shade_glass_pavilion(u: f32, v: f32) -> (f32, f32, f32) {
    // Clean Scandinavian / Kyoto architectural minimalism in cool morning light
    let mut r = lerp(0.84, 0.62, v);
    let mut g = lerp(0.89, 0.72, v);
    let mut b = lerp(0.95, 0.82, v);

    // Architectural concrete & glass vertical facade bays
    if u > 0.14 && u < 0.86 && v > 0.18 && v < 0.74 {
        let bay = ((u - 0.14) * 10.0).fract();
        let mullion = bay < 0.05 || bay > 0.95;
        let roof = v < 0.22;
        if roof {
            r = 0.18;
            g = 0.21;
            b = 0.25;
        } else if mullion {
            r = 0.14;
            g = 0.17;
            b = 0.21;
        } else {
            // Warm interior cedar glow filtered through frosted glass
            let glass_t = (v - 0.22) / 0.52;
            let warm = (-((u - 0.52) / 0.28).powi(2)).exp() * 0.45;
            r = lerp(0.32, 0.54, glass_t) + warm * 0.48;
            g = lerp(0.45, 0.52, glass_t) + warm * 0.30;
            b = lerp(0.58, 0.48, glass_t) + warm * 0.10;
            // Diagonal skylight reflection
            let sheen = (-((u * 1.4 - v - 0.18) / 0.08).powi(2)).exp() * 0.22;
            r += sheen;
            g += sheen * 1.05;
            b += sheen * 1.12;
        }
    }

    // Reflecting pool foreground
    if v >= 0.74 {
        let pool_t = (v - 0.74) / 0.26;
        let wave = 0.025 * (v * 110.0 + u * 18.0).sin();
        r = lerp(0.30, 0.16, pool_t) + wave;
        g = lerp(0.39, 0.24, pool_t) + wave;
        b = lerp(0.48, 0.34, pool_t) + wave;
    }

    (r, g, b)
}

fn shade_chromatic_studio(u: f32, v: f32) -> (f32, f32, f32) {
    // High-precision color & resolution test card (useful for testing Bicubic/Lanczos shaders!)
    let bg = 0.08 + 0.04 * (1.0 - v);
    let mut r = bg;
    let mut g = bg;
    let mut b = bg * 1.08;

    // Top grayscale ramp (16 calibrated steps)
    if v > 0.08 && v < 0.20 && u > 0.08 && u < 0.92 {
        let step = (((u - 0.08) / 0.84) * 16.0).floor() / 15.0;
        return (step, step, step);
    }

    // Center color-checker swatches (6x3)
    if v > 0.26 && v < 0.72 && u > 0.08 && u < 0.62 {
        let gx = ((u - 0.08) / 0.54) * 6.0;
        let gy = ((v - 0.26) / 0.46) * 3.0;
        let fx = gx.fract();
        let fy = gy.fract();
        if fx > 0.08 && fx < 0.92 && fy > 0.08 && fy < 0.92 {
            let ix = (gx.floor() as usize).min(5);
            let iy = (gy.floor() as usize).min(2);
            let hue = (ix as f32 * 60.0 + iy as f32 * 18.0) % 360.0;
            let sat = match iy {
                0 => 0.82,
                1 => 0.56,
                _ => 0.92,
            };
            let val = match iy {
                0 => 0.92,
                1 => 0.76,
                _ => 0.62,
            };
            return hsv_to_rgb(hue, sat, val);
        }
    }

    // Right circular Siemens star for testing Lanczos3 / Bicubic sharpness!
    let sx = (u - 0.79) * 1.6;
    let sy = v - 0.49;
    let dist = (sx * sx + sy * sy).sqrt();
    if dist < 0.24 {
        let angle = sy.atan2(sx);
        let spokes = (angle * 24.0).sin();
        let val = if spokes >= 0.0 { 0.94 } else { 0.09 };
        let ring = smoothstep(0.225, 0.238, dist);
        r = lerp(val, 0.35, ring);
        g = lerp(val, 0.78, ring);
        b = lerp(val, 0.98, ring);
    }

    // Bottom smooth spectrum gradient (tests anti-banding!)
    if v > 0.78 && v < 0.90 && u > 0.08 && u < 0.92 {
        let hue = ((u - 0.08) / 0.84) * 360.0;
        return hsv_to_rgb(hue, 0.85, 0.92);
    }

    (r, g, b)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h as u32 / 60) % 6 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (r + m, g + m, b + m)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0).max(1e-5)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash21(x: f32, y: f32) -> f32 {
    let n = (x * 127.1 + y * 311.7).sin() * 43_758.547;
    n.fract().abs()
}

fn to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}
