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
    Sliders,
    PanelRightClose,
    Eyedropper,
    Pin,
    Grid,
    SplitCompare,
    Star,
    StarFilled,
    Annotate,
    StepBack,
    StepForward,
    Download,
    Undo,
    Redo,
}

/// Renders a crisp geometric vector icon centered inside `rect` with generous
/// negative space and clean stroke weights so every symbol stays legible at a glance.
pub fn paint_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = Pos2::new(rect.center().x.round(), rect.center().y.round());
    let s = rect.width().min(rect.height()) * 0.5;
    let sw = (rect.width().min(rect.height()) * 0.095).clamp(1.4, 1.75);
    let stroke = Stroke::new(sw, color);

    match icon {
        Icon::ZoomOut => {
            let lens = Pos2::new(c.x - s * 0.14, c.y - s * 0.14);
            let r = s * 0.58;
            painter.circle_stroke(lens, r, stroke);
            let diag = std::f32::consts::FRAC_1_SQRT_2;
            painter.line_segment(
                [
                    Pos2::new(lens.x + r * diag, lens.y + r * diag),
                    Pos2::new(c.x + s * 0.80, c.y + s * 0.80),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(lens.x - r * 0.48, lens.y),
                    Pos2::new(lens.x + r * 0.48, lens.y),
                ],
                stroke,
            );
        }
        Icon::ZoomIn => {
            let lens = Pos2::new(c.x - s * 0.14, c.y - s * 0.14);
            let r = s * 0.58;
            painter.circle_stroke(lens, r, stroke);
            let diag = std::f32::consts::FRAC_1_SQRT_2;
            painter.line_segment(
                [
                    Pos2::new(lens.x + r * diag, lens.y + r * diag),
                    Pos2::new(c.x + s * 0.80, c.y + s * 0.80),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(lens.x - r * 0.48, lens.y),
                    Pos2::new(lens.x + r * 0.48, lens.y),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(lens.x, lens.y - r * 0.48),
                    Pos2::new(lens.x, lens.y + r * 0.48),
                ],
                stroke,
            );
        }
        Icon::FitScreen => {
            // Four crisp corner viewfinder brackets with generous open center
            let d = s * 0.74;
            let l = s * 0.36;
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
            // Open 270-degree clockwise circular arrow with unmistakable top-right chevron
            let r = s * 0.68;
            draw_arc(painter, c, r, 0.20 * PI, 1.72 * PI, stroke);
            let tip = Pos2::new(
                c.x + (1.72 * PI).cos() * r,
                c.y + (1.72 * PI).sin() * r,
            );
            painter.add(Shape::line(
                vec![
                    Pos2::new(tip.x - s * 0.40, tip.y + s * 0.02),
                    tip,
                    Pos2::new(tip.x - s * 0.04, tip.y - s * 0.40),
                ],
                stroke,
            ));
        }
        Icon::Copy => {
            // Crisp two-sheet copy icon with clean negative-space separation (never merges!)
            let front = Rect::from_min_max(
                Pos2::new(c.x - s * 0.16, c.y - s * 0.16),
                Pos2::new(c.x + s * 0.76, c.y + s * 0.76),
            );
            painter.rect_stroke(front, CornerRadius::same(2), stroke, StrokeKind::Middle);
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x - s * 0.40, c.y + s * 0.24),
                    Pos2::new(c.x - s * 0.72, c.y + s * 0.24),
                    Pos2::new(c.x - s * 0.72, c.y - s * 0.72),
                    Pos2::new(c.x + s * 0.24, c.y - s * 0.72),
                    Pos2::new(c.x + s * 0.24, c.y - s * 0.40),
                ],
                stroke,
            ));
        }
        Icon::Crop => {
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x - s * 0.40, c.y - s * 0.80),
                    Pos2::new(c.x - s * 0.40, c.y + s * 0.42),
                    Pos2::new(c.x + s * 0.80, c.y + s * 0.42),
                ],
                stroke,
            ));
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x - s * 0.80, c.y - s * 0.42),
                    Pos2::new(c.x + s * 0.40, c.y - s * 0.42),
                    Pos2::new(c.x + s * 0.40, c.y + s * 0.80),
                ],
                stroke,
            ));
        }
        Icon::Info => {
            painter.circle_stroke(c, s * 0.78, stroke);
            painter.circle_filled(Pos2::new(c.x, c.y - s * 0.34), (sw * 0.78).max(1.2), color);
            painter.line_segment(
                [Pos2::new(c.x, c.y - s * 0.04), Pos2::new(c.x, c.y + s * 0.42)],
                stroke,
            );
        }
        Icon::Filmstrip => {
            // Spacious, unmistakable Gallery / Filmstrip: large top viewport + 3 distinct bottom thumb frames
            let top_r = Rect::from_min_max(
                Pos2::new(c.x - s * 0.78, c.y - s * 0.72),
                Pos2::new(c.x + s * 0.78, c.y + s * 0.12),
            );
            painter.rect_stroke(top_r, CornerRadius::same(2), stroke, StrokeKind::Middle);
            let thumb_y0 = c.y + s * 0.36;
            let thumb_y1 = c.y + s * 0.76;
            let tw = s * 0.42;
            for dx in [-0.57_f32, 0.0, 0.57] {
                let tr = Rect::from_min_max(
                    Pos2::new(c.x + dx * s - tw * 0.5, thumb_y0),
                    Pos2::new(c.x + dx * s + tw * 0.5, thumb_y1),
                );
                painter.rect_filled(tr, CornerRadius::same(1), color);
            }
        }
        Icon::Fullscreen => {
            let d = s * 0.74;
            let l = s * 0.40;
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
                    Pos2::new(c.x + s * 0.18, c.y - s * 0.18),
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
                    Pos2::new(c.x - s * 0.18, c.y + s * 0.18),
                ],
                stroke,
            );
        }
        Icon::MoreHorizontal => {
            // Three crisply spaced horizontal dots with generous breathing room
            for dx in [-0.62_f32, 0.0, 0.62] {
                painter.circle_filled(Pos2::new(c.x + dx * s, c.y), 1.65, color);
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
        Icon::Sliders => {
            // Two crisp well-separated slider tracks with open ring knobs (never blurs into a blob!)
            let kr = (s * 0.27).max(2.2);
            for &(dy, kx) in &[(-0.38_f32, -0.24_f32), (0.38, 0.26)] {
                let y = (c.y + dy * s).round();
                let knob_x = c.x + kx * s;
                let left_end = knob_x - kr - 0.5;
                let right_start = knob_x + kr + 0.5;
                if left_end > c.x - s * 0.76 {
                    painter.line_segment(
                        [Pos2::new(c.x - s * 0.76, y), Pos2::new(left_end, y)],
                        stroke,
                    );
                }
                if right_start < c.x + s * 0.76 {
                    painter.line_segment(
                        [Pos2::new(right_start, y), Pos2::new(c.x + s * 0.76, y)],
                        stroke,
                    );
                }
                painter.circle_stroke(Pos2::new(knob_x, y), kr, stroke);
            }
        }
        Icon::PanelRightClose => {
            // Crisp `›|` glyph with clear spacing communicating "collapse right panel"
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x - s * 0.52, c.y - s * 0.46),
                    Pos2::new(c.x - s * 0.04, c.y),
                    Pos2::new(c.x - s * 0.52, c.y + s * 0.46),
                ],
                stroke,
            ));
            painter.line_segment(
                [
                    Pos2::new(c.x + s * 0.48, c.y - s * 0.62),
                    Pos2::new(c.x + s * 0.48, c.y + s * 0.62),
                ],
                stroke,
            );
        }
        Icon::Eyedropper => {
            // Clean diagonal pipette: tip at bottom-left, bulb at top-right, collar in middle
            let st = Stroke::new(1.45_f32, color);
            // Barrel + tip
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x - s * 0.62, c.y + s * 0.64),
                    Pos2::new(c.x - s * 0.44, c.y + s * 0.22),
                    Pos2::new(c.x + s * 0.14, c.y - s * 0.36),
                ],
                st,
            ));
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x - s * 0.62, c.y + s * 0.64),
                    Pos2::new(c.x - s * 0.20, c.y + s * 0.46),
                    Pos2::new(c.x + s * 0.36, c.y - s * 0.12),
                ],
                st,
            ));
            // Collar bar perpendicular to pipette axis
            painter.line_segment(
                [
                    Pos2::new(c.x + s * 0.02, c.y - s * 0.48),
                    Pos2::new(c.x + s * 0.48, c.y - s * 0.02),
                ],
                Stroke::new(1.6_f32, color),
            );
            // Top bulb
            painter.circle_stroke(
                Pos2::new(c.x + s * 0.44, c.y - s * 0.44),
                s * 0.26,
                st,
            );
        }
        Icon::Pin => {
            let st = Stroke::new(1.4_f32, color);
            // Minimalist upright push-pin
            painter.line_segment(
                [Pos2::new(c.x - s * 0.42, c.y - s * 0.62), Pos2::new(c.x + s * 0.42, c.y - s * 0.62)],
                st,
            );
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x - s * 0.26, c.y - s * 0.62),
                    Pos2::new(c.x - s * 0.42, c.y + s * 0.08),
                    Pos2::new(c.x + s * 0.42, c.y + s * 0.08),
                    Pos2::new(c.x + s * 0.26, c.y - s * 0.62),
                ],
                st,
            ));
            painter.line_segment(
                [Pos2::new(c.x, c.y + s * 0.08), Pos2::new(c.x, c.y + s * 0.72)],
                st,
            );
        }
        Icon::Grid => {
            let st = Stroke::new(1.3_f32, color);
            let cell = s * 0.58;
            let off = s * 0.40;
            for &(dx, dy) in &[(-off, -off), (off, -off), (-off, off), (off, off)] {
                let r = Rect::from_center_size(Pos2::new(c.x + dx, c.y + dy), Vec2::splat(cell));
                painter.rect_stroke(r, CornerRadius::same(2), st, StrokeKind::Middle);
            }
        }
        Icon::SplitCompare => {
            let st = Stroke::new(1.35_f32, color);
            let box_r = Rect::from_center_size(c, Vec2::new(s * 1.46, s * 1.16));
            painter.rect_stroke(box_r, CornerRadius::same(2), st, StrokeKind::Middle);
            painter.line_segment(
                [Pos2::new(c.x, box_r.min.y - s * 0.16), Pos2::new(c.x, box_r.max.y + s * 0.16)],
                Stroke::new(1.5_f32, color),
            );
        }
        Icon::Star | Icon::StarFilled => {
            let mut pts = Vec::with_capacity(10);
            for k in 0..10 {
                let angle = -PI * 0.5 + (k as f32) * (PI / 5.0);
                let rad = if k % 2 == 0 { s * 0.74 } else { s * 0.34 };
                pts.push(Pos2::new(c.x + angle.cos() * rad, c.y + angle.sin() * rad));
            }
            if matches!(icon, Icon::StarFilled) {
                painter.add(Shape::closed_line(pts.clone(), Stroke::new(1.4_f32, color)));
                painter.circle_filled(c, s * 0.34, color);
            } else {
                painter.add(Shape::closed_line(pts, Stroke::new(1.35_f32, color)));
            }
        }
        Icon::Annotate => {
            let st = Stroke::new(1.4_f32, color);
            // Crisp diagonal pen/pencil
            painter.line_segment(
                [Pos2::new(c.x - s * 0.56, c.y + s * 0.56), Pos2::new(c.x + s * 0.42, c.y - s * 0.42)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x + s * 0.14, c.y - s * 0.58), Pos2::new(c.x + s * 0.58, c.y - s * 0.14)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.62, c.y + s * 0.62), Pos2::new(c.x - s * 0.24, c.y + s * 0.52)],
                st,
            );
        }
        Icon::StepBack => {
            let st = Stroke::new(1.45_f32, color);
            painter.line_segment(
                [Pos2::new(c.x - s * 0.46, c.y - s * 0.46), Pos2::new(c.x - s * 0.46, c.y + s * 0.46)],
                st,
            );
            let pts = vec![
                Pos2::new(c.x + s * 0.48, c.y - s * 0.46),
                Pos2::new(c.x - s * 0.24, c.y),
                Pos2::new(c.x + s * 0.48, c.y + s * 0.46),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::StepForward => {
            let st = Stroke::new(1.45_f32, color);
            painter.line_segment(
                [Pos2::new(c.x + s * 0.46, c.y - s * 0.46), Pos2::new(c.x + s * 0.46, c.y + s * 0.46)],
                st,
            );
            let pts = vec![
                Pos2::new(c.x - s * 0.48, c.y - s * 0.46),
                Pos2::new(c.x + s * 0.24, c.y),
                Pos2::new(c.x - s * 0.48, c.y + s * 0.46),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Download => {
            let st = Stroke::new(1.45_f32, color);
            painter.line_segment(
                [Pos2::new(c.x, c.y - s * 0.62), Pos2::new(c.x, c.y + s * 0.32)],
                st,
            );
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x - s * 0.36, c.y - s * 0.02),
                    Pos2::new(c.x, c.y + s * 0.36),
                    Pos2::new(c.x + s * 0.36, c.y - s * 0.02),
                ],
                st,
            ));
            painter.line_segment(
                [Pos2::new(c.x - s * 0.56, c.y + s * 0.64), Pos2::new(c.x + s * 0.56, c.y + s * 0.64)],
                st,
            );
        }
        Icon::Undo => {
            // Crisp Lucide-style curved Undo arrow (clear top-left chevron + smooth return curve)
            let top_y = c.y - s * 0.30;
            let tip = Pos2::new(c.x - s * 0.66, top_y);
            painter.add(Shape::line(
                vec![
                    Pos2::new(tip.x + s * 0.34, tip.y - s * 0.34),
                    tip,
                    Pos2::new(tip.x + s * 0.34, tip.y + s * 0.34),
                ],
                stroke,
            ));
            painter.line_segment([tip, Pos2::new(c.x + s * 0.22, top_y)], stroke);
            let arc_r = s * 0.46;
            let arc_c = Pos2::new(c.x + s * 0.22, top_y + arc_r);
            draw_arc(painter, arc_c, arc_r, -0.5 * PI, 0.5 * PI, stroke);
            painter.line_segment(
                [
                    Pos2::new(c.x + s * 0.22, top_y + arc_r * 2.0),
                    Pos2::new(c.x - s * 0.16, top_y + arc_r * 2.0),
                ],
                stroke,
            );
        }
        Icon::Redo => {
            // Crisp Lucide-style curved Redo arrow (mirror of Undo)
            let top_y = c.y - s * 0.30;
            let tip = Pos2::new(c.x + s * 0.66, top_y);
            painter.add(Shape::line(
                vec![
                    Pos2::new(tip.x - s * 0.34, tip.y - s * 0.34),
                    tip,
                    Pos2::new(tip.x - s * 0.34, tip.y + s * 0.34),
                ],
                stroke,
            ));
            painter.line_segment([tip, Pos2::new(c.x - s * 0.22, top_y)], stroke);
            let arc_r = s * 0.46;
            let arc_c = Pos2::new(c.x - s * 0.22, top_y + arc_r);
            draw_arc(painter, arc_c, arc_r, -0.5 * PI, -1.5 * PI, stroke);
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.22, top_y + arc_r * 2.0),
                    Pos2::new(c.x + s * 0.16, top_y + arc_r * 2.0),
                ],
                stroke,
            );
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
