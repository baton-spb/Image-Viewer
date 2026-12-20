use egui::{
    Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, TextStyle,
    Ui, Vec2,
};

use crate::icons::{Icon, paint_icon};

/// Unified minimalist Neo Glass design tokens applied consistently across every bar,
/// button, thumbnail card, drawer, modal, and toast in the application.
#[derive(Debug, Clone, Copy)]
pub struct NeoGlassPalette {
    pub is_light: bool,
    pub panel_fill: Color32,
    pub panel_fill_strong: Color32,
    pub card_fill: Color32,
    pub border_hairline: Color32,
    pub border_subtle: Color32,
    pub border_hover: Color32,
    pub divider: Color32,
    pub shadow_outer: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub icon_default: Color32,
    pub icon_hover: Color32,
    pub icon_active_bg: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub danger: Color32,
    pub pill_fill: Color32,
    pub pill_hover: Color32,
}

impl NeoGlassPalette {
    pub fn resolve(is_light: bool, glass_opacity: f32, hud_alpha: f32) -> Self {
        let op = glass_opacity.clamp(0.45, 0.96) * hud_alpha.clamp(0.0, 1.0);
        let a = |base: f32| -> u8 { (base * op * 255.0).round().clamp(0.0, 255.0) as u8 };
        let a_hud = |base: f32| -> u8 {
            (base * hud_alpha.clamp(0.0, 1.0) * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        let premul = |r: f32, g: f32, b: f32, alpha: f32| -> Color32 {
            let h = hud_alpha.clamp(0.0, 1.0);
            Color32::from_rgba_premultiplied(
                (r * h).round().clamp(0.0, 255.0) as u8,
                (g * h).round().clamp(0.0, 255.0) as u8,
                (b * h).round().clamp(0.0, 255.0) as u8,
                (alpha * h * 255.0).round().clamp(0.0, 255.0) as u8,
            )
        };

        if is_light {
            Self {
                is_light: true,
                panel_fill: Color32::from_rgba_unmultiplied(250, 251, 253, a(0.86)),
                panel_fill_strong: Color32::from_rgba_unmultiplied(252, 253, 255, a_hud(0.995)),
                card_fill: Color32::from_rgba_unmultiplied(244, 246, 250, a_hud(0.96)),
                border_hairline: premul(2.0, 4.0, 9.0, 0.085),
                border_subtle: premul(2.0, 4.0, 9.0, 0.055),
                border_hover: premul(4.0, 7.0, 14.0, 0.18),
                divider: premul(2.0, 4.0, 9.0, 0.06),
                shadow_outer: Color32::from_rgba_unmultiplied(15, 23, 42, a_hud(0.09)),
                text_primary: Color32::from_rgba_unmultiplied(22, 26, 34, a_hud(0.95)),
                text_secondary: Color32::from_rgba_unmultiplied(70, 80, 96, a_hud(0.88)),
                text_muted: Color32::from_rgba_unmultiplied(102, 112, 128, a_hud(0.88)),
                icon_default: Color32::from_rgba_unmultiplied(54, 62, 76, a_hud(0.86)),
                icon_hover: Color32::from_rgba_unmultiplied(15, 19, 28, a_hud(1.0)),
                icon_active_bg: Color32::from_rgba_unmultiplied(15, 23, 42, a_hud(0.09)),
                accent: Color32::from_rgba_unmultiplied(24, 126, 132, a_hud(0.98)),
                accent_soft: Color32::from_rgba_unmultiplied(224, 244, 245, a_hud(0.96)),
                danger: Color32::from_rgba_unmultiplied(220, 38, 38, a_hud(0.92)),
                pill_fill: Color32::from_rgba_unmultiplied(235, 239, 245, a_hud(0.94)),
                pill_hover: Color32::from_rgba_unmultiplied(224, 230, 240, a_hud(0.96)),
            }
        } else {
            Self {
                is_light: false,
                panel_fill: Color32::from_rgba_unmultiplied(22, 25, 32, a(0.84)),
                panel_fill_strong: Color32::from_rgba_unmultiplied(20, 23, 30, a_hud(0.995)),
                card_fill: Color32::from_rgba_unmultiplied(29, 33, 43, a_hud(0.96)),
                border_hairline: premul(18.0, 21.0, 27.0, 0.11),
                border_subtle: premul(12.0, 14.0, 19.0, 0.08),
                border_hover: premul(36.0, 42.0, 54.0, 0.22),
                divider: premul(12.0, 14.0, 19.0, 0.08),
                shadow_outer: Color32::from_rgba_unmultiplied(0, 0, 0, a_hud(0.28)),
                text_primary: Color32::from_rgba_unmultiplied(240, 243, 248, a_hud(0.96)),
                text_secondary: Color32::from_rgba_unmultiplied(186, 194, 208, a_hud(0.90)),
                text_muted: Color32::from_rgba_unmultiplied(146, 155, 172, a_hud(0.88)),
                icon_default: Color32::from_rgba_unmultiplied(204, 210, 222, a_hud(0.88)),
                icon_hover: Color32::from_rgba_unmultiplied(255, 255, 255, a_hud(1.0)),
                icon_active_bg: Color32::from_rgba_unmultiplied(54, 62, 78, a_hud(0.85)),
                accent: Color32::from_rgba_unmultiplied(72, 188, 192, a_hud(0.98)),
                accent_soft: Color32::from_rgba_unmultiplied(28, 76, 82, a_hud(0.92)),
                danger: Color32::from_rgba_unmultiplied(248, 113, 113, a_hud(0.94)),
                pill_fill: Color32::from_rgba_unmultiplied(39, 45, 57, a_hud(0.94)),
                pill_hover: Color32::from_rgba_unmultiplied(50, 58, 73, a_hud(0.96)),
            }
        }
    }
}

/// Applies unified clean typography and widget styling across all controls.
pub fn configure_egui_style(ctx: &egui::Context, pal: &NeoGlassPalette) {
    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (TextStyle::Heading, FontId::new(15.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(12.5, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(11.5, FontFamily::Monospace)),
        (TextStyle::Button, FontId::new(12.0, FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(11.0, FontFamily::Proportional)),
    ]
    .into();

    let mut visuals = if pal.is_light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.window_fill = pal.panel_fill_strong;
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_stroke = Stroke::new(1.0_f32, pal.border_hairline);
    visuals.window_corner_radius = CornerRadius::same(14);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.inactive.bg_fill = pal.pill_fill;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
    visuals.widgets.hovered.bg_fill = pal.pill_hover;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    visuals.widgets.active.bg_fill = pal.accent_soft;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, pal.accent);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);
    visuals.selection.bg_fill = pal.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, pal.accent);
    style.visuals = visuals;
    style.spacing.item_spacing = Vec2::new(5.0, 5.0);
    ctx.set_style(style);
}

/// Paints a single, seamless Neo Glass surface with true Gaussian-feathered ambient
/// shadow, frosted translucent fill, and one whisper-thin 1px optical edge hairline.
pub fn paint_glass_surface(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    pal: &NeoGlassPalette,
    strong: bool,
) {
    let cr = CornerRadius::same(radius.round() as u8);

    // True feathered Gaussian elevation shadow (zero hard edges or stepped gray rings)
    let shadow_color = if strong {
        pal.shadow_outer
    } else {
        scale_alpha(pal.shadow_outer, 0.72)
    };
    let shadow = egui::Shadow {
        offset: if strong { [0, 8] } else { [0, 4] },
        blur: if strong { 22 } else { 16 },
        spread: 0,
        color: shadow_color,
    };
    painter.add(shadow.as_shape(rect, cr));

    // Translucent frosted glass body
    let fill = if strong {
        pal.panel_fill_strong
    } else {
        pal.panel_fill
    };
    painter.rect_filled(rect, cr, fill);

    // Whisper-thin 1px optical rim inside the rounded perimeter
    painter.rect_stroke(
        rect,
        cr,
        Stroke::new(1.0_f32, pal.border_hairline),
        StrokeKind::Inside,
    );
}

/// Minimalist floating icon button placed at an exact pixel `rect` (zero layout drift)
/// with smooth responsive hover/active/press micro-animations.
pub fn paint_glass_icon_at(
    ui: &mut Ui,
    id_salt: &str,
    rect: Rect,
    icon: Icon,
    active: bool,
    tooltip: &str,
    pal: &NeoGlassPalette,
) -> egui::Response {
    let resp = ui.interact(rect, ui.make_persistent_id(id_salt), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let hover_t = ui
        .ctx()
        .animate_bool_responsive(ui.make_persistent_id((id_salt, "hov")), resp.hovered());
    let active_t = ui
        .ctx()
        .animate_bool_responsive(ui.make_persistent_id((id_salt, "act")), active);
    let press_t = ui.ctx().animate_bool_responsive(
        ui.make_persistent_id((id_salt, "prs")),
        resp.is_pointer_button_down_on(),
    );
    let p = ui.painter();

    if active_t > 0.01 {
        let bg = scale_alpha(pal.icon_active_bg, active_t);
        p.rect_filled(rect, CornerRadius::same(8), bg);
        p.rect_stroke(
            rect,
            CornerRadius::same(8),
            Stroke::new(1.0_f32, scale_alpha(pal.border_subtle, active_t)),
            StrokeKind::Inside,
        );
        // Subtle 10x2px accent pill cleanly tucked along the bottom edge of active buttons
        let bar_a = (active_t * f32::from(pal.accent.a())).round().clamp(0.0, 255.0) as u8;
        let bar_r = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.max.y - 2.2),
            Vec2::new(10.0, 2.0),
        );
        p.rect_filled(
            bar_r,
            CornerRadius::same(1),
            Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), bar_a),
        );
    } else if hover_t > 0.01 {
        p.rect_filled(rect, CornerRadius::same(8), scale_alpha(pal.pill_hover, hover_t));
    }

    let icon_color = if active {
        pal.text_primary
    } else {
        lerp_color(pal.icon_default, pal.icon_hover, hover_t)
    };

    let base_sz = (rect.width().min(rect.height()) * 0.56).clamp(15.5, 19.0);
    let icon_sz = base_sz * (1.0 - 0.09 * press_t);
    let icon_center = Pos2::new(rect.center().x, rect.center().y - active_t * 0.9);
    let icon_rect = Rect::from_center_size(icon_center, Vec2::splat(icon_sz));
    paint_icon(p, icon_rect, icon, icon_color);

    if !tooltip.is_empty() {
        resp.on_hover_text(tooltip)
    } else {
        resp
    }
}

/// Paints a crisp 1px vertical hairline divider centered inside `rect`.
pub fn paint_toolbar_divider_at(painter: &egui::Painter, rect: Rect, pal: &NeoGlassPalette) {
    let x = rect.center().x.round();
    painter.line_segment(
        [
            Pos2::new(x, (rect.center().y - 7.5).round()),
            Pos2::new(x, (rect.center().y + 7.5).round()),
        ],
        Stroke::new(1.0_f32, pal.divider),
    );
}

/// Quiet centered zoom-percentage chip placed at exact `rect` with smooth hover animation.
pub fn paint_glass_chip_at(
    ui: &mut Ui,
    id_salt: &str,
    rect: Rect,
    label: &str,
    active: bool,
    tooltip: &str,
    pal: &NeoGlassPalette,
) -> egui::Response {
    let resp = ui.interact(rect, ui.make_persistent_id(id_salt), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let hover_t = ui
        .ctx()
        .animate_bool_responsive(ui.make_persistent_id((id_salt, "hov")), resp.hovered());
    let active_t = ui
        .ctx()
        .animate_bool_responsive(ui.make_persistent_id((id_salt, "act")), active);

    let p = ui.painter();
    if active_t > 0.01 {
        p.rect_filled(rect, CornerRadius::same(8), scale_alpha(pal.icon_active_bg, active_t));
        p.rect_stroke(
            rect,
            CornerRadius::same(8),
            Stroke::new(1.0_f32, scale_alpha(pal.border_subtle, active_t)),
            StrokeKind::Inside,
        );
    } else if hover_t > 0.01 {
        p.rect_filled(rect, CornerRadius::same(8), scale_alpha(pal.pill_hover, hover_t));
    }

    let fg = lerp_color(pal.text_secondary, pal.text_primary, active_t.max(hover_t));
    let galley = p.layout_no_wrap(label.to_owned(), FontId::new(11.5, FontFamily::Monospace), fg);
    p.galley(
        Pos2::new(
            (rect.center().x - galley.size().x * 0.5).round(),
            (rect.center().y - galley.size().y * 0.5).round(),
        ),
        galley,
        fg,
    );
    if !tooltip.is_empty() {
        resp.on_hover_text(tooltip)
    } else {
        resp
    }
}

fn scale_alpha(c: Color32, factor: f32) -> Color32 {
    let f = factor.clamp(0.0, 1.0);
    Color32::from_rgba_premultiplied(
        (f32::from(c.r()) * f).round() as u8,
        (f32::from(c.g()) * f).round() as u8,
        (f32::from(c.b()) * f).round() as u8,
        (f32::from(c.a()) * f).round() as u8,
    )
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8 };
    Color32::from_rgba_premultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

/// Unified glass pill button used inside modals, bars, and Inspector drawer
/// with silky hover color blending and subtle tactile press feel.
pub fn glass_button(
    ui: &mut Ui,
    label: &str,
    active: bool,
    tooltip: &str,
    pal: &NeoGlassPalette,
) -> egui::Response {
    let font = FontId::new(12.0, FontFamily::Proportional);
    let fg = if active {
        pal.accent
    } else {
        pal.text_primary
    };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, fg);
    let desired = Vec2::new((galley.size().x + 18.0).max(32.0), 28.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let hov_t = ui
        .ctx()
        .animate_bool_responsive(resp.id.with("gb_hov"), resp.hovered());
    let prs_t = ui
        .ctx()
        .animate_bool_responsive(resp.id.with("gb_prs"), resp.is_pointer_button_down_on());

    let draw_rect = rect.shrink(0.6 * prs_t);
    let fill = if active {
        lerp_color(pal.accent_soft, pal.pill_hover, hov_t * 0.25)
    } else {
        lerp_color(pal.pill_fill, pal.pill_hover, hov_t)
    };
    let stroke_col = if active {
        pal.accent
    } else {
        lerp_color(pal.border_subtle, pal.border_hover, hov_t)
    };

    let p = ui.painter();
    p.rect_filled(draw_rect, CornerRadius::same(8), fill);
    p.rect_stroke(
        draw_rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, stroke_col),
        StrokeKind::Inside,
    );
    p.galley(
        Pos2::new(
            (draw_rect.center().x - galley.size().x * 0.5).round(),
            (draw_rect.center().y - galley.size().y * 0.5).round(),
        ),
        galley,
        fg,
    );
    if !tooltip.is_empty() {
        resp.on_hover_text(tooltip)
    } else {
        resp
    }
}

/// Clean keycap badge for the Hotkeys overlay.
pub fn glass_badge(ui: &mut Ui, text: &str, accent: bool, pal: &NeoGlassPalette) {
    let font = FontId::new(10.5, FontFamily::Monospace);
    let fg = if accent {
        pal.accent
    } else {
        pal.text_secondary
    };
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, fg);
    let desired = Vec2::new(galley.size().x + 12.0, 20.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let bg = if accent { pal.accent_soft } else { pal.pill_fill };
    ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(0.8_f32, pal.border_subtle),
        StrokeKind::Inside,
    );
    ui.painter().galley(
        Pos2::new(
            (rect.center().x - galley.size().x * 0.5).round(),
            (rect.center().y - galley.size().y * 0.5).round(),
        ),
        galley,
        fg,
    );
}

/// Renders the custom application logo inside a crisp rounded frosted icon tile so its
/// navy frame, teal mountains, and amber sun stay sharp on both Dark and Light themes.
pub fn paint_logo_tile(
    painter: &egui::Painter,
    rect: Rect,
    logo: &egui::TextureHandle,
    radius: f32,
    pal: &NeoGlassPalette,
) {
    let cr = CornerRadius::same(radius.round() as u8);
    let tile_bg = if pal.is_light {
        Color32::from_rgba_unmultiplied(255, 255, 255, 235)
    } else {
        Color32::from_rgba_unmultiplied(244, 247, 251, 240)
    };
    painter.rect_filled(rect, cr, tile_bg);
    let inset = (rect.width() * 0.10).max(1.5);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    painter.add(
        egui::epaint::RectShape::filled(
            rect.shrink(inset),
            CornerRadius::same((radius * 0.65).round() as u8),
            Color32::WHITE,
        )
        .with_texture(logo.id(), uv),
    );
    painter.rect_stroke(
        rect,
        cr,
        Stroke::new(0.8_f32, pal.border_subtle),
        StrokeKind::Inside,
    );
}

/// Clean popover / context-menu item row with smooth hover glass pill and right-aligned hotkey hint.
pub fn glass_menu_row(
    ui: &mut Ui,
    label: &str,
    shortcut: &str,
    danger: bool,
    pal: &NeoGlassPalette,
) -> egui::Response {
    let desired = Vec2::new(ui.available_width().max(180.0), 30.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let hover_t = ui
        .ctx()
        .animate_bool_responsive(ui.make_persistent_id(("menu_row", label)), resp.hovered());
    let p = ui.painter();

    if hover_t > 0.01 {
        let base_bg = if danger {
            Color32::from_rgba_unmultiplied(239, 68, 68, 34)
        } else {
            pal.pill_hover
        };
        p.rect_filled(rect, CornerRadius::same(7), scale_alpha(base_bg, hover_t));
    }

    let fg = if danger {
        pal.danger
    } else {
        pal.text_primary
    };
    let label_galley = p.layout_no_wrap(
        label.to_owned(),
        FontId::new(12.5, FontFamily::Proportional),
        fg,
    );
    p.galley(
        Pos2::new(
            (rect.min.x + 10.0).round(),
            (rect.center().y - label_galley.size().y * 0.5).round(),
        ),
        label_galley,
        fg,
    );

    if !shortcut.is_empty() {
        let sc_galley = p.layout_no_wrap(
            shortcut.to_owned(),
            FontId::new(11.0, FontFamily::Monospace),
            pal.text_muted,
        );
        p.galley(
            Pos2::new(
                (rect.max.x - 10.0 - sc_galley.size().x).round(),
                (rect.center().y - sc_galley.size().y * 0.5).round(),
            ),
            sc_galley,
            pal.text_muted,
        );
    }

    resp
}

/// Horizontal hairline divider inside menus and modals.
pub fn menu_divider(ui: &mut Ui, pal: &NeoGlassPalette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 9.0), Sense::hover());
    let y = rect.center().y.round();
    ui.painter().line_segment(
        [Pos2::new(rect.min.x + 6.0, y), Pos2::new(rect.max.x - 6.0, y)],
        Stroke::new(1.0_f32, pal.divider),
    );
}

/// Clean subtle frosted section card used to group Settings logically without clutter.
pub fn glass_section_card(ui: &mut Ui, pal: &NeoGlassPalette, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(pal.card_fill)
        .stroke(Stroke::new(1.0_f32, pal.border_subtle))
        .corner_radius(CornerRadius::same(11))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width((ui.available_width()).max(120.0));
            add_contents(ui);
        });
}

/// Minimalistic collapsible Neo Glass accordion card for Settings topics.
/// Clicking the full-width header smoothly toggles `open`, while `force_open`
/// automatically expands matching cards during live search.
#[allow(clippy::too_many_arguments)]
pub fn glass_collapsible_card(
    ui: &mut Ui,
    id_salt: &str,
    title: &str,
    summary: &str,
    summary_accent: bool,
    open: &mut bool,
    force_open: bool,
    pal: &NeoGlassPalette,
    add_contents: impl FnOnce(&mut Ui),
) {
    let is_open = *open || force_open;

    egui::Frame::new()
        .fill(pal.card_fill)
        .stroke(Stroke::new(1.0_f32, pal.border_subtle))
        .corner_radius(CornerRadius::same(11))
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            let avail_w = ui.available_width().max(120.0);
            ui.set_width(avail_w);

            // Full-width clickable accordion header row
            let (hdr_rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, 26.0), Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hov = ui
                .ctx()
                .animate_bool_responsive(ui.make_persistent_id((id_salt, "acc_hov")), resp.hovered());
            let open_t = ui
                .ctx()
                .animate_bool_responsive(ui.make_persistent_id((id_salt, "acc_open")), is_open);

            let p = ui.painter();
            if hov > 0.01 {
                p.rect_filled(
                    hdr_rect.expand2(Vec2::new(6.0, 2.0)),
                    CornerRadius::same(7),
                    scale_alpha(pal.pill_hover, hov * 0.65),
                );
            }

            // Smoothly rotating vector chevron glyph (`▸` -> `▾`)
            let ch_c = Pos2::new(hdr_rect.min.x + 6.0, hdr_rect.center().y);
            let angle = open_t * std::f32::consts::FRAC_PI_2;
            let (sa, ca) = angle.sin_cos();
            let rot = |dx: f32, dy: f32| -> Pos2 {
                Pos2::new(ch_c.x + dx * ca - dy * sa, ch_c.y + dx * sa + dy * ca)
            };
            let chev_col = if is_open || resp.hovered() {
                pal.text_primary
            } else {
                pal.text_muted
            };
            let ch_st = Stroke::new(1.5_f32, chev_col);
            p.line_segment([rot(-2.0, -4.0), rot(2.5, 0.0)], ch_st);
            p.line_segment([rot(2.5, 0.0), rot(-2.0, 4.0)], ch_st);

            // Section title
            let title_font = FontId::new(12.5, FontFamily::Proportional);
            let title_galley = p.layout_no_wrap(title.to_owned(), title_font, pal.text_primary);
            let title_x = (hdr_rect.min.x + 20.0).round();
            let title_w = title_galley.size().x;
            p.galley(
                Pos2::new(title_x, (hdr_rect.center().y - title_galley.size().y * 0.5).round()),
                title_galley,
                pal.text_primary,
            );

            // Compact current-value summary on right when collapsed (or accent badge if update available)
            if !summary.is_empty() && (!is_open || summary_accent) {
                let sum_col = if summary_accent {
                    pal.accent
                } else {
                    pal.text_muted
                };
                let sum_galley = p.layout_no_wrap(
                    summary.to_owned(),
                    FontId::new(11.0, FontFamily::Proportional),
                    sum_col,
                );
                let clip_min_x = (title_x + title_w + 10.0).min(hdr_rect.max.x - 16.0);
                let clip = Rect::from_min_max(Pos2::new(clip_min_x, hdr_rect.min.y), hdr_rect.max);
                let sum_x = (hdr_rect.max.x - sum_galley.size().x).max(clip_min_x).round();
                p.with_clip_rect(clip).galley(
                    Pos2::new(sum_x, (hdr_rect.center().y - sum_galley.size().y * 0.5).round()),
                    sum_galley,
                    sum_col,
                );
            }

            if resp.clicked() && !force_open {
                *open = !*open;
            }

            if is_open {
                ui.add_space(4.0);
                let (div_r, _) = ui.allocate_exact_size(Vec2::new(avail_w, 1.0), Sense::hover());
                let dy = div_r.center().y.round();
                ui.painter().line_segment(
                    [Pos2::new(div_r.min.x, dy), Pos2::new(div_r.max.x, dy)],
                    Stroke::new(1.0_f32, pal.divider),
                );
                ui.add_space(8.0);
                add_contents(ui);
            }
        });
}

/// Strictly overflow-proof wrapping pill selector.
/// Pre-measures every pill width against `ui.available_width()` and wraps cleanly to a
/// new row before anything can ever touch or cross the right edge or scrollbar.
pub fn glass_pill_wrap(
    ui: &mut Ui,
    items: &[(&str, bool)],
    pal: &NeoGlassPalette,
) -> Option<usize> {
    let avail_w = ui.available_width().max(80.0);
    let gap_x = 6.0_f32;
    let gap_y = 6.0_f32;
    let pill_h = 28.0_f32;
    let font = FontId::new(12.0, FontFamily::Proportional);

    // Measure every item width upfront
    let widths: Vec<f32> = items
        .iter()
        .map(|(lbl, _)| {
            let tw = ui
                .painter()
                .layout_no_wrap((*lbl).to_owned(), font.clone(), pal.text_primary)
                .size()
                .x;
            (tw + 20.0).ceil().clamp(34.0, avail_w)
        })
        .collect();

    // Partition indices into rows strictly <= avail_w
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut cur_row: Vec<usize> = Vec::new();
    let mut cur_w = 0.0_f32;

    for (idx, &w) in widths.iter().enumerate() {
        let needed = if cur_row.is_empty() { w } else { cur_w + gap_x + w };
        if !cur_row.is_empty() && needed > avail_w + 0.5 {
            rows.push(cur_row);
            cur_row = vec![idx];
            cur_w = w;
        } else {
            cur_row.push(idx);
            cur_w = needed;
        }
    }
    if !cur_row.is_empty() {
        rows.push(cur_row);
    }

    let total_h = (rows.len() as f32) * pill_h + (rows.len().saturating_sub(1) as f32) * gap_y;
    let (group_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, total_h), Sense::hover());

    let mut clicked = None;
    for (r_idx, row) in rows.iter().enumerate() {
        let y = (group_rect.min.y + (r_idx as f32) * (pill_h + gap_y)).round();
        let mut x = group_rect.min.x;
        for &idx in row {
            let (label, active) = items[idx];
            let w = widths[idx];
            let rect = Rect::from_min_size(Pos2::new(x.round(), y), Vec2::new(w, pill_h));
            x += w + gap_x;

            let resp = ui.interact(rect, ui.make_persistent_id(("pill_wrap", label, idx)), Sense::click());
            let hov = ui
                .ctx()
                .animate_bool_responsive(ui.make_persistent_id(("pill_hov", label, idx)), resp.hovered());

            let fill = if active {
                pal.accent_soft
            } else {
                lerp_color(pal.pill_fill, pal.pill_hover, hov)
            };
            let stroke_col = if active {
                pal.accent
            } else {
                lerp_color(pal.border_subtle, pal.border_hover, hov)
            };
            let fg = if active {
                if pal.is_light {
                    pal.accent
                } else {
                    Color32::from_rgb(232, 248, 248)
                }
            } else {
                pal.text_primary
            };

            let p = ui.painter();
            let cr = CornerRadius::same(8);
            p.rect_filled(rect, cr, fill);
            p.rect_stroke(rect, cr, Stroke::new(1.0_f32, stroke_col), StrokeKind::Inside);
            let galley = p.layout_no_wrap(label.to_owned(), font.clone(), fg);
            let clip = rect.shrink2(Vec2::new(6.0, 2.0));
            p.with_clip_rect(clip).galley(
                Pos2::new(
                    (rect.center().x - galley.size().x * 0.5).round(),
                    (rect.center().y - galley.size().y * 0.5).round(),
                ),
                galley,
                fg,
            );

            if resp.clicked() {
                clicked = Some(idx);
            }
        }
    }

    clicked
}

/// Modern two-line minimalist glass slider: crisp label on left, tabular value on right,
/// sleek full-width track + tactile circular thumb underneath (zero horizontal clipping).
pub fn glass_slider_f32(
    ui: &mut Ui,
    id_salt: &str,
    label: &str,
    value_text: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    pal: &NeoGlassPalette,
) -> bool {
    let avail_w = ui.available_width().max(100.0);
    let total_h = 38.0_f32;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, total_h), Sense::click_and_drag());
    let p = ui.painter();

    // Top row: label (left) + tabular readout (right)
    let lbl_galley = p.layout_no_wrap(
        label.to_owned(),
        FontId::new(12.0, FontFamily::Proportional),
        pal.text_primary,
    );
    let val_galley = p.layout_no_wrap(
        value_text.to_owned(),
        FontId::new(11.5, FontFamily::Monospace),
        pal.text_secondary,
    );
    let top_y = rect.min.y;
    p.galley(Pos2::new(rect.min.x, top_y), lbl_galley, pal.text_primary);
    p.galley(
        Pos2::new((rect.max.x - val_galley.size().x).round(), top_y + 0.5),
        val_galley,
        pal.text_secondary,
    );

    // Bottom row: sleek interactive slider track
    let thumb_r = 6.5_f32;
    let track_l = rect.min.x + thumb_r;
    let track_r = (rect.max.x - thumb_r).max(track_l + 1.0);
    let track_y = (rect.min.y + 28.0).round();

    let min_v = *range.start();
    let max_v = *range.end();
    let span = (max_v - min_v).max(1e-5);

    let mut changed = false;
    if (resp.clicked() || resp.dragged())
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let t = ((pos.x - track_l) / (track_r - track_l)).clamp(0.0, 1.0);
        let new_val = min_v + t * span;
        if (new_val - *value).abs() > 1e-4 {
            *value = new_val;
            changed = true;
        }
    }

    let t = ((*value - min_v) / span).clamp(0.0, 1.0);
    let thumb_x = (track_l + t * (track_r - track_l)).round();

    // Unfilled rail
    let rail_rect = Rect::from_min_max(
        Pos2::new(track_l, track_y - 2.0),
        Pos2::new(track_r, track_y + 2.0),
    );
    p.rect_filled(rail_rect, CornerRadius::same(2), pal.pill_hover);

    // Filled active rail
    let active_rect = Rect::from_min_max(
        Pos2::new(track_l, track_y - 2.0),
        Pos2::new(thumb_x.max(track_l), track_y + 2.0),
    );
    p.rect_filled(active_rect, CornerRadius::same(2), pal.accent);

    // Tactile glass thumb
    let hov = ui
        .ctx()
        .animate_bool_responsive(ui.make_persistent_id((id_salt, "sl_hov")), resp.hovered() || resp.dragged());
    let r = thumb_r + 1.0 * hov;
    p.circle_filled(Pos2::new(thumb_x, track_y), r, Color32::WHITE);
    p.circle_stroke(
        Pos2::new(thumb_x, track_y),
        r,
        Stroke::new(1.5_f32, pal.accent),
    );

    changed
}

pub fn glass_slider_usize(
    ui: &mut Ui,
    id_salt: &str,
    label: &str,
    value_text: &str,
    value: &mut usize,
    range: std::ops::RangeInclusive<usize>,
    pal: &NeoGlassPalette,
) -> bool {
    let mut f = *value as f32;
    let changed = glass_slider_f32(
        ui,
        id_salt,
        label,
        value_text,
        &mut f,
        (*range.start() as f32)..=(*range.end() as f32),
        pal,
    );
    let rounded = (f / 64.0).round() as usize * 64;
    let clamped = rounded.clamp(*range.start(), *range.end());
    if changed && clamped != *value {
        *value = clamped;
        true
    } else {
        false
    }
}
