//! Non-destructive canvas annotations (Arrows, Rectangles, Highlights, Privacy Pixelate Blur,
//! and Callouts) that render live on screen and rasterize cleanly onto full-resolution RGBA8
//! copies for clipboard copy or export without modifying the original file.

use image::RgbaImage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AnnotationTool {
    #[default]
    Arrow,
    Rectangle,
    Highlight,
    PrivacyBlur,
    Freehand,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnnotationItem {
    pub tool: AnnotationTool,
    /// Normalized `[0.0..=1.0]` image-space start & end points.
    pub start_uv: [f32; 2],
    pub end_uv: [f32; 2],
    /// Polyline points in normalized `[0.0..=1.0]` coordinates (used by `Freehand`).
    pub points_uv: Vec<[f32; 2]>,
    pub color: [u8; 4],
    /// Stroke thickness expressed as a fraction of the image's shortest edge (e.g. `0.006`).
    pub thickness_norm: f32,
}

/// Rasterizes all `items` onto `img` in place, safely clamping all coordinates to image bounds.
pub fn rasterize_annotations_rgba(img: &mut RgbaImage, items: &[AnnotationItem]) {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 || items.is_empty() {
        return;
    }
    let wf = w as f32;
    let hf = h as f32;
    let min_side = wf.min(hf).max(1.0);

    for item in items {
        let stroke = (item.thickness_norm * min_side).clamp(2.0, 48.0);
        let p0 = [
            item.start_uv[0].clamp(0.0, 1.0) * (wf - 1.0),
            item.start_uv[1].clamp(0.0, 1.0) * (hf - 1.0),
        ];
        let p1 = [
            item.end_uv[0].clamp(0.0, 1.0) * (wf - 1.0),
            item.end_uv[1].clamp(0.0, 1.0) * (hf - 1.0),
        ];

        match item.tool {
            AnnotationTool::PrivacyBlur => {
                let x0 = p0[0].min(p1[0]).round() as u32;
                let y0 = p0[1].min(p1[1]).round() as u32;
                let x1 = p0[0].max(p1[0]).round() as u32;
                let y1 = p0[1].max(p1[1]).round() as u32;
                let block = ((min_side * 0.018).round() as u32).clamp(8, 36);
                apply_privacy_pixelate(img, x0, y0, x1, y1, block);
            }
            AnnotationTool::Rectangle => {
                let x0 = p0[0].min(p1[0]);
                let y0 = p0[1].min(p1[1]);
                let x1 = p0[0].max(p1[0]);
                let y1 = p0[1].max(p1[1]);
                draw_thick_segment(img, [x0, y0], [x1, y0], stroke, item.color);
                draw_thick_segment(img, [x1, y0], [x1, y1], stroke, item.color);
                draw_thick_segment(img, [x1, y1], [x0, y1], stroke, item.color);
                draw_thick_segment(img, [x0, y1], [x0, y0], stroke, item.color);
            }
            AnnotationTool::Highlight => {
                let x0 = p0[0].min(p1[0]).round() as u32;
                let y0 = p0[1].min(p1[1]).round() as u32;
                let x1 = p0[0].max(p1[0]).round() as u32;
                let y1 = p0[1].max(p1[1]).round() as u32;
                let hl_col = [item.color[0], item.color[1], item.color[2], 96];
                fill_rect_alpha(img, x0, y0, x1, y1, hl_col);
            }
            AnnotationTool::Arrow => {
                draw_thick_segment(img, p0, p1, stroke, item.color);
                let dx = p1[0] - p0[0];
                let dy = p1[1] - p0[1];
                let len = dx.hypot(dy);
                if len > 2.0 {
                    let ux = dx / len;
                    let uy = dy / len;
                    let head_len = (stroke * 4.2).min(len * 0.48).max(10.0);
                    let angle = 0.46_f32;
                    let (sin_a, cos_a) = angle.sin_cos();
                    let left = [
                        p1[0] - head_len * (ux * cos_a - uy * sin_a),
                        p1[1] - head_len * (uy * cos_a + ux * sin_a),
                    ];
                    let right = [
                        p1[0] - head_len * (ux * cos_a + uy * sin_a),
                        p1[1] - head_len * (uy * cos_a - ux * sin_a),
                    ];
                    draw_thick_segment(img, p1, left, stroke, item.color);
                    draw_thick_segment(img, p1, right, stroke, item.color);
                }
            }
            AnnotationTool::Freehand => {
                if item.points_uv.len() >= 2 {
                    for win in item.points_uv.windows(2) {
                        let a = [
                            win[0][0].clamp(0.0, 1.0) * (wf - 1.0),
                            win[0][1].clamp(0.0, 1.0) * (hf - 1.0),
                        ];
                        let b = [
                            win[1][0].clamp(0.0, 1.0) * (wf - 1.0),
                            win[1][1].clamp(0.0, 1.0) * (hf - 1.0),
                        ];
                        draw_thick_segment(img, a, b, stroke, item.color);
                    }
                }
            }
        }
    }
}

/// Applies irreversible block-averaged privacy pixelation (mosaic) inside `(x0..x1, y0..y1)`.
pub fn apply_privacy_pixelate(
    img: &mut RgbaImage,
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
    block_size: u32,
) {
    let (w, h) = img.dimensions();
    let x_start = x0.min(w);
    let y_start = y0.min(h);
    let x_end = x1.min(w);
    let y_end = y1.min(h);
    let step = block_size.max(2);
    if x_start >= x_end || y_start >= y_end {
        return;
    }

    let mut by = y_start;
    while by < y_end {
        let by_end = (by + step).min(y_end);
        let mut bx = x_start;
        while bx < x_end {
            let bx_end = (bx + step).min(x_end);
            let mut sum = [0u64; 4];
            let mut cnt = 0u64;
            for py in by..by_end {
                for px in bx..bx_end {
                    let p = img.get_pixel(px, py).0;
                    sum[0] += u64::from(p[0]);
                    sum[1] += u64::from(p[1]);
                    sum[2] += u64::from(p[2]);
                    sum[3] += u64::from(p[3]);
                    cnt += 1;
                }
            }
            let denom = cnt.max(1);
            let avg = image::Rgba([
                (sum[0] / denom) as u8,
                (sum[1] / denom) as u8,
                (sum[2] / denom) as u8,
                (sum[3] / denom) as u8,
            ]);
            for py in by..by_end {
                for px in bx..bx_end {
                    img.put_pixel(px, py, avg);
                }
            }
            bx = bx_end;
        }
        by = by_end;
    }
}

fn blend_pixel(img: &mut RgbaImage, x: i32, y: i32, color: [u8; 4], coverage: f32) {
    let (w, h) = img.dimensions();
    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
        return;
    }
    let alpha = (f32::from(color[3]) / 255.0) * coverage.clamp(0.0, 1.0);
    if alpha <= 0.001 {
        return;
    }
    let dst = img.get_pixel_mut(x as u32, y as u32);
    let inv = 1.0 - alpha;
    dst.0[0] = (f32::from(color[0]) * alpha + f32::from(dst.0[0]) * inv).round() as u8;
    dst.0[1] = (f32::from(color[1]) * alpha + f32::from(dst.0[1]) * inv).round() as u8;
    dst.0[2] = (f32::from(color[2]) * alpha + f32::from(dst.0[2]) * inv).round() as u8;
    dst.0[3] = dst.0[3].max((alpha * 255.0).round() as u8);
}

fn fill_rect_alpha(img: &mut RgbaImage, x0: u32, y0: u32, x1: u32, y1: u32, color: [u8; 4]) {
    let (w, h) = img.dimensions();
    for y in y0.min(h)..y1.min(h) {
        for x in x0.min(w)..x1.min(w) {
            blend_pixel(img, x as i32, y as i32, color, 1.0);
        }
    }
}

/// Draws a smooth anti-aliased capsule segment from `a` to `b` with thickness `width`.
fn draw_thick_segment(img: &mut RgbaImage, a: [f32; 2], b: [f32; 2], width: f32, color: [u8; 4]) {
    let radius = (width * 0.5).max(0.75);
    let min_x = (a[0].min(b[0]) - radius - 1.5).floor() as i32;
    let max_x = (a[0].max(b[0]) + radius + 1.5).ceil() as i32;
    let min_y = (a[1].min(b[1]) - radius - 1.5).floor() as i32;
    let max_y = (a[1].max(b[1]) + radius + 1.5).ceil() as i32;

    let (w, h) = img.dimensions();
    let x0 = min_x.max(0);
    let x1 = max_x.min(w as i32 - 1);
    let y0 = min_y.max(0);
    let y1 = max_y.min(h as i32 - 1);

    let vx = b[0] - a[0];
    let vy = b[1] - a[1];
    let len_sq = vx * vx + vy * vy;

    for y in y0..=y1 {
        let py = y as f32;
        for x in x0..=x1 {
            let px = x as f32;
            let t = if len_sq > 1e-6 {
                (((px - a[0]) * vx + (py - a[1]) * vy) / len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let cx = a[0] + vx * t;
            let cy = a[1] + vy * t;
            let dist = (px - cx).hypot(py - cy);
            let cov = (radius + 0.5 - dist).clamp(0.0, 1.0);
            if cov > 0.0 {
                blend_pixel(img, x, y, color, cov);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn privacy_pixelate_averages_region_and_handles_out_of_bounds() {
        let mut img = RgbaImage::new(32, 32);
        for y in 0..32 {
            for x in 0..32 {
                let v = if (x + y) % 2 == 0 { 200 } else { 40 };
                img.put_pixel(x, y, image::Rgba([v, v, v, 255]));
            }
        }
        let item = AnnotationItem {
            tool: AnnotationTool::PrivacyBlur,
            start_uv: [0.0, 0.0],
            end_uv: [1.5, 1.5], // intentionally out of bounds to test clamping
            points_uv: Vec::new(),
            color: [255, 255, 255, 255],
            thickness_norm: 0.01,
        };
        rasterize_annotations_rgba(&mut img, &[item]);
        // Averaged 50/50 mix of 200 and 40 => 120
        assert_eq!(img.get_pixel(4, 4).0[0], 120);
    }

    #[test]
    fn arrow_and_rect_annotations_paint_target_pixels_without_panicking() {
        let mut img = RgbaImage::from_pixel(64, 64, image::Rgba([0, 0, 0, 255]));
        let items = vec![
            AnnotationItem {
                tool: AnnotationTool::Arrow,
                start_uv: [0.1, 0.5],
                end_uv: [0.9, 0.5],
                points_uv: Vec::new(),
                color: [240, 60, 60, 255],
                thickness_norm: 0.05,
            },
            AnnotationItem {
                tool: AnnotationTool::Rectangle,
                start_uv: [0.2, 0.2],
                end_uv: [0.8, 0.8],
                points_uv: Vec::new(),
                color: [40, 220, 180, 255],
                thickness_norm: 0.04,
            },
        ];
        rasterize_annotations_rgba(&mut img, &items);
        // Center pixel on the arrow shaft should be bright red
        assert!(img.get_pixel(32, 32).0[0] > 200);
    }
}
