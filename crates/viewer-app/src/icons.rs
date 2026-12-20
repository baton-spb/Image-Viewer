use std::f32::consts::PI;

use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

/// Crisp custom-drawn vector line icons (ImageGlass 9 / Snow Shot minimalist aesthetic).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    ZoomOut,
    ZoomIn,
    FitScreen,
    RotateCw,
    Copy,
    Crop,
    Info,
    Filmstrip,
    Fullscreen,
    MoreHorizontal,
    Play,
    Pause,
    ChevronLeft,
    ChevronRight,
}

/// Renders a crisp 1.45px geometric vector icon centered inside `rect`.
pub fn paint_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.5;
    let stroke = Stroke::new(1.45_f32, color);

    match icon {
        Icon::ZoomOut => {
            let lens = Pos2::new(c.x - s * 0.12, c.y - s * 0.12);
            let r = s * 0.54;
            painter.circle_stroke(lens, r, stroke);
            painter.line_segment(
                [
                    Pos2::new(lens.x + r * 0.72, lens.y + r * 0.72),
                    Pos2::new(c.x + s * 0.78, c.y + s * 0.78),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(lens.x - r * 0.45, lens.y),
                    Pos2::new(lens.x + r * 0.45, lens.y),
                ],
                stroke,
            );
        }
        Icon::ZoomIn => {
            let lens = Pos2::new(c.x - s * 0.12, c.y - s * 0.12);
            let r = s * 0.54;
            painter.circle_stroke(lens, r, stroke);
            painter.line_segment(
                [
                    Pos2::new(lens.x + r * 0.72, lens.y + r * 0.72),
                    Pos2::new(c.x + s * 0.78, c.y + s * 0.78),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(lens.x - r * 0.45, lens.y),
                    Pos2::new(lens.x + r * 0.45, lens.y),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(lens.x, lens.y - r * 0.45),
                    Pos2::new(lens.x, lens.y + r * 0.45),
                ],
                stroke,
            );
        }
        Icon::FitScreen => {
            // Four corner viewfinder brackets
            let d = s * 0.68;
            let l = s * 0.34;
            for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let corner = Pos2::new(c.x + sx * d, c.y + sy * d);
                painter.add(Shape::line(
                    vec![
                        Pos2::new(corner.x - sx * l, corner.y),
                        corner,
                        Pos2::new(corner.x, corner.y - sy * l),
                    ],
                    stroke,
                ));
            }
        }
        Icon::RotateCw => {
            draw_arc(painter, c, s * 0.62, -0.65 * PI, 0.85 * PI, stroke);
            let tip = Pos2::new(
                c.x + (0.85 * PI).cos() * s * 0.62,
                c.y + (0.85 * PI).sin() * s * 0.62,
            );
            painter.add(Shape::line(
                vec![
                    Pos2::new(tip.x - s * 0.04, tip.y - s * 0.34),
                    tip,
                    Pos2::new(tip.x + s * 0.34, tip.y - s * 0.06),
                ],
                stroke,
            ));
        }
        Icon::Copy => {
            let front = Rect::from_min_max(
                Pos2::new(c.x - s * 0.22, c.y - s * 0.22),
                Pos2::new(c.x + s * 0.68, c.y + s * 0.70),
            );
            painter.rect_stroke(front, CornerRadius::same(2), stroke, StrokeKind::Middle);
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x - s * 0.22, c.y + s * 0.24),
                    Pos2::new(c.x - s * 0.64, c.y + s * 0.24),
                    Pos2::new(c.x - s * 0.64, c.y - s * 0.68),
                    Pos2::new(c.x + s * 0.24, c.y - s * 0.68),
                    Pos2::new(c.x + s * 0.24, c.y - s * 0.22),
                ],
                stroke,
            ));
        }
        Icon::Crop => {
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x - s * 0.38, c.y - s * 0.76),
                    Pos2::new(c.x - s * 0.38, c.y + s * 0.40),
                    Pos2::new(c.x + s * 0.76, c.y + s * 0.40),
                ],
                stroke,
            ));
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x - s * 0.76, c.y - s * 0.40),
                    Pos2::new(c.x + s * 0.38, c.y - s * 0.40),
                    Pos2::new(c.x + s * 0.38, c.y + s * 0.76),
                ],
                stroke,
            ));
        }
        Icon::Info => {
            painter.circle_stroke(c, s * 0.70, stroke);
            painter.circle_filled(Pos2::new(c.x, c.y - s * 0.30), 1.15, color);
            painter.line_segment(
                [Pos2::new(c.x, c.y - s * 0.04), Pos2::new(c.x, c.y + s * 0.36)],
                stroke,
            );
        }
        Icon::Filmstrip => {
            let box_r = Rect::from_center_size(c, Vec2::new(s * 1.48, s * 1.06));
            painter.rect_stroke(box_r, CornerRadius::same(2), stroke, StrokeKind::Middle);
            let y_div = c.y + s * 0.16;
            painter.line_segment(
                [Pos2::new(box_r.min.x, y_div), Pos2::new(box_r.max.x, y_div)],
                Stroke::new(1.1_f32, color),
            );
            for dx in [-0.28_f32, 0.28] {
                painter.line_segment(
                    [
                        Pos2::new(c.x + dx * s, y_div),
                        Pos2::new(c.x + dx * s, box_r.max.y),
                    ],
                    Stroke::new(1.1_f32, color),
                );
            }
        }
        Icon::Fullscreen => {
            let d = s * 0.66;
            let l = s * 0.36;
            // Top-right expand
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x + d - l, c.y - d),
                    Pos2::new(c.x + d, c.y - d),
                    Pos2::new(c.x + d, c.y - d + l),
                ],
                stroke,
            ));
            painter.line_segment(
                [
                    Pos2::new(c.x + d, c.y - d),
                    Pos2::new(c.x + s * 0.14, c.y - s * 0.14),
                ],
                stroke,
            );
            // Bottom-left expand
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x - d + l, c.y + d),
                    Pos2::new(c.x - d, c.y + d),
                    Pos2::new(c.x - d, c.y + d - l),
                ],
                stroke,
            ));
            painter.line_segment(
                [
                    Pos2::new(c.x - d, c.y + d),
                    Pos2::new(c.x - s * 0.14, c.y + s * 0.14),
                ],
                stroke,
            );
        }
        Icon::MoreHorizontal => {
            for dx in [-0.46_f32, 0.0, 0.46] {
                painter.circle_filled(Pos2::new(c.x + dx * s, c.y), 1.45, color);
            }
        }
        Icon::Play => {
            let pts = vec![
                Pos2::new(c.x - s * 0.34, c.y - s * 0.52),
                Pos2::new(c.x + s * 0.54, c.y),
                Pos2::new(c.x - s * 0.34, c.y + s * 0.52),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Pause => {
            let bar_w = s * 0.28;
            let bar_h = s * 0.96;
            let left = Rect::from_center_size(Pos2::new(c.x - s * 0.28, c.y), Vec2::new(bar_w, bar_h));
            let right = Rect::from_center_size(Pos2::new(c.x + s * 0.28, c.y), Vec2::new(bar_w, bar_h));
            painter.rect_filled(left, CornerRadius::same(1), color);
            painter.rect_filled(right, CornerRadius::same(1), color);
        }
        Icon::ChevronLeft => {
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x + s * 0.24, c.y - s * 0.48),
                    Pos2::new(c.x - s * 0.26, c.y),
                    Pos2::new(c.x + s * 0.24, c.y + s * 0.48),
                ],
                Stroke::new(1.7_f32, color),
            ));
        }
        Icon::ChevronRight => {
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x - s * 0.24, c.y - s * 0.48),
                    Pos2::new(c.x + s * 0.26, c.y),
                    Pos2::new(c.x - s * 0.24, c.y + s * 0.48),
                ],
                Stroke::new(1.7_f32, color),
            ));
        }
    }
}

fn draw_arc(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    stroke: Stroke,
) {
    let steps = 14usize;
    let pts: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let a = start_angle + (end_angle - start_angle) * t;
            Pos2::new(center.x + a.cos() * radius, center.y + a.sin() * radius)
        })
        .collect();
    painter.add(Shape::line(pts, stroke));
}
