use egui::{
    Align, Align2, Area, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Id, Layout, Order,
    Pos2, Rect, RichText, ScrollArea, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
    epaint::RectShape, scroll_area::ScrollBarVisibility,
};
use viewer_core::{
    CropRectNorm, ExportFormat, HistogramData, Language, SamplingFilter, ThemeMode,
    TransparencyBackdrop, WheelBehavior,
};
use viewer_render::GpuRenderer;

use crate::hotkeys::HOTKEY_BINDINGS;
use crate::icons::{Icon, paint_icon};
use crate::state::{CropAspect, CropDragMode, HistogramChannel, ViewerState, ZoomMode};
use crate::theme::{
    NeoGlassPalette, configure_egui_style, glass_badge, glass_button, glass_menu_row,
    glass_pill_wrap, glass_section_card, glass_slider_f32, glass_slider_usize, menu_divider,
    paint_glass_chip_at, paint_glass_icon_at, paint_glass_surface, paint_logo_tile,
    paint_toolbar_divider_at,
};

/// Builds the responsive, localized, smoothly animated Neo Glass HUD.
pub fn build_ui(
    ctx: &egui::Context,
    state: &mut ViewerState,
    renderer: &mut GpuRenderer,
    viewport_w: u32,
    viewport_h: u32,
) {
    let pal = NeoGlassPalette::resolve(
        state.is_light_theme(),
        state.settings.glass_opacity,
        state.hud_alpha,
    );
    let style_key = (
        pal.is_light,
        (state.settings.glass_opacity * 1000.0).round() as u16,
        (state.hud_alpha * 255.0).round() as u8,
    );
    if state.last_style_key != Some(style_key) {
        configure_egui_style(ctx, &pal);
        state.last_style_key = Some(style_key);
    }

    let screen = ctx.screen_rect();
    let ppp = ctx.pixels_per_point();

    let text_focus = ctx.wants_keyboard_input();
    if !text_focus {
        handle_keyboard_shortcuts(ctx, state, renderer, viewport_w, viewport_h, ppp);
    }

    let mut hud_hovered = false;
    let mut more_anchor = Pos2::new(screen.center().x + 190.0, screen.min.y + 58.0);

    if !state.has_image() {
        // Clean Neo Glass Welcome Home Screen (no default sample images)
        let (home_hov, anchor) = draw_welcome_home_screen(ctx, state, screen, &pal);
        hud_hovered |= home_hov;
        more_anchor = anchor;
    } else if state.crop_session.active {
        // Direct-manipulation interactive on-canvas Crop Mode
        draw_interactive_crop_overlay(ctx, state, screen, &pal, viewport_w, viewport_h, ppp);
        hud_hovered = true;
    } else {
        // 1. Canvas interaction area (pan with grab cursor, double-click zoom, right-click menu, wheel)
        handle_canvas_gestures(ctx, state, screen, viewport_w, viewport_h, ppp);

        // 2. Floating Neo Glass HUD layers
        if state.hud_alpha > 0.02 {
            let (top_hovered, anchor) =
                draw_top_floating_bars(ctx, state, screen, &pal, viewport_w, viewport_h, ppp);
            if top_hovered {
                hud_hovered = true;
            }
            more_anchor = anchor;

            if draw_edge_nav_arrows(ctx, state, screen, &pal) {
                hud_hovered = true;
            }

            if state.inspector_anim > 0.01
                && draw_inspector_drawer(ctx, state, renderer, screen)
            {
                hud_hovered = true;
            }

            if state.filmstrip_anim > 0.01 && draw_filmstrip(ctx, state, screen) {
                hud_hovered = true;
            }

            if draw_animation_pill(ctx, state, screen, &pal) {
                hud_hovered = true;
            }

            if draw_transparency_pill(ctx, state, screen, &pal) {
                hud_hovered = true;
            }
        }
    }

    // 3. Smoothly animated Popover & Context menus
    if state.more_menu_anim > 0.01 {
        draw_more_popover(ctx, state, renderer, screen, more_anchor);
        if state.show_more_menu {
            hud_hovered = true;
        }
    }
    if let Some(pos) = state.context_menu_pos {
        draw_context_menu(ctx, state, renderer, screen, pos, viewport_w, viewport_h, ppp);
        hud_hovered = true;
    }

    // 4. Loading / Error badge & Drag-and-drop overlay
    draw_status_overlay(ctx, state, &pal);
    if state.is_file_hovered {
        draw_drop_overlay(ctx, state, screen, &pal);
    }

    // 5. Smoothly animated Modals (responsive to any window size, click-outside-to-dismiss)
    let any_modal = state.show_settings || state.show_hotkeys || state.rename_dialog.open;
    if any_modal && state.modal_anim > 0.01 {
        let modal_pal = NeoGlassPalette::resolve(
            state.is_light_theme(),
            state.settings.glass_opacity,
            state.modal_anim,
        );
        draw_modal_scrim(ctx, state, screen, &modal_pal, state.modal_anim);
        let slide_y = ((1.0 - state.modal_anim) * -8.0).round();
        if state.show_settings {
            draw_settings_modal(ctx, state, screen, &modal_pal, slide_y);
        }
        if state.show_hotkeys {
            draw_hotkeys_modal(ctx, state, screen, &modal_pal, slide_y);
        }
        if state.rename_dialog.open {
            draw_rename_modal(ctx, state, renderer, screen, &modal_pal, slide_y);
        }
        hud_hovered = true;
    }

    // 6. Animated Toast notification banner
    draw_toast(ctx, state, screen);

    state.hud_hovered = hud_hovered;
}

fn handle_canvas_gestures(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    viewport_w: u32,
    viewport_h: u32,
    ppp: f32,
) {
    let modal_open = state.show_settings || state.show_hotkeys || state.rename_dialog.open;
    if modal_open {
        return;
    }

    Area::new(Id::new("canvas_gesture_stage"))
        .order(Order::Background)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let resp = ui.allocate_rect(screen, Sense::click_and_drag());

            if resp.clicked_by(egui::PointerButton::Primary) {
                state.show_more_menu = false;
                state.context_menu_pos = None;
            }

            if resp.secondary_clicked() {
                state.show_more_menu = false;
                state.context_menu_pos = resp.interact_pointer_pos();
                state.notify_interaction();
            }

            if resp.dragged_by(egui::PointerButton::Primary) {
                state.show_more_menu = false;
                state.context_menu_pos = None;
                let delta = resp.drag_delta();
                state.zoom_mode = ZoomMode::Custom;
                state.target_pan_px[0] += delta.x * ppp;
                state.target_pan_px[1] += delta.y * ppp;
                state.pan_px[0] += delta.x * ppp;
                state.pan_px[1] += delta.y * ppp;
                state.notify_interaction();
                ctx.set_cursor_icon(CursorIcon::Grabbing);
            } else if resp.hovered() && is_image_pannable(state, viewport_w, viewport_h, ppp) {
                ctx.set_cursor_icon(CursorIcon::Grab);
            }

            if resp.double_clicked() {
                let (_, stage_size) = state.stage_offset_and_size(viewport_w, viewport_h, ppp);
                let next_mode = if state.zoom_mode == ZoomMode::ActualPixels {
                    ZoomMode::Fit
                } else {
                    ZoomMode::ActualPixels
                };
                state.set_zoom_mode(next_mode, stage_size);
            }

            if resp.hovered() {
                let raw_y = ctx.input(|i| i.raw_scroll_delta.y);
                if raw_y.abs() > 0.01 {
                    state.show_more_menu = false;
                    state.context_menu_pos = None;
                    match state.settings.wheel_behavior {
                        WheelBehavior::Zoom => {
                            let notches = (raw_y / 50.0).clamp(-2.5, 2.5);
                            let sens = state.settings.zoom_sensitivity.clamp(0.25, 2.5);
                            let step_base = 1.0 + 0.08 * sens;
                            let factor = step_base.powf(notches);
                            let (stage_off, _) =
                                state.stage_offset_and_size(viewport_w, viewport_h, ppp);
                            let stage_center_x = viewport_w as f32 * 0.5 + stage_off[0];
                            let stage_center_y = viewport_h as f32 * 0.5 + stage_off[1];
                            let cursor_rel = ctx
                                .pointer_hover_pos()
                                .map(|p| [p.x * ppp - stage_center_x, p.y * ppp - stage_center_y])
                                .unwrap_or([0.0, 0.0]);
                            state.zoom_toward(factor, cursor_rel);
                        }
                        WheelBehavior::Navigate => {
                            state.wheel_nav_accum += raw_y;
                            if state.wheel_nav_accum >= 36.0 {
                                state.wheel_nav_accum = 0.0;
                                state.navigate_delta(-1);
                            } else if state.wheel_nav_accum <= -36.0 {
                                state.wheel_nav_accum = 0.0;
                                state.navigate_delta(1);
                            }
                        }
                    }
                }
            }
        });
}

fn is_image_pannable(state: &ViewerState, viewport_w: u32, viewport_h: u32, ppp: f32) -> bool {
    let Some(img) = state.active_image.as_ref() else {
        return false;
    };
    let (_, stage_size) = state.stage_offset_and_size(viewport_w, viewport_h, ppp);
    let (iw, ih) = if state.quarter_turns_cw % 2 == 1 {
        (img.height as f32, img.width as f32)
    } else {
        (img.width as f32, img.height as f32)
    };
    iw * state.zoom_scale > stage_size[0] + 4.0 || ih * state.zoom_scale > stage_size[1] + 4.0
}

/// Top HUD with exact manual pixel slot layout and clean responsive breakpoints:
/// - Wide (>= 860px): Top-left Logo + Filename + Dimensions pill + Dead-center Action Capsule
/// - Medium (620..860px): Top-left Logo + Filename pill + Dead-center Action Capsule
/// - Compact (< 620px): Dead-center Action Capsule only
#[allow(clippy::too_many_arguments)]
fn draw_top_floating_bars(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
    viewport_w: u32,
    viewport_h: u32,
    ppp: f32,
) -> (bool, Pos2) {
    let s = state.strings();
    let mut hovered = false;
    let top_y = (screen.min.y + 12.0).round();
    let bar_h = 40.0;

    // Exact mathematical slot widths inside the floating Action Capsule (symmetric 6px left/right!)
    let pad_x = 6.0_f32;
    let pad_y = 5.0_f32;
    let btn_w = 30.0_f32;
    let chip_w = 46.0_f32;
    let div_w = 11.0_f32;
    let gap = 2.0_f32;
    // 10 buttons + 1 chip + 2 dividers = 13 slots -> 12 gaps
    let slots_total = 10.0 * btn_w + chip_w + 2.0 * div_w + 12.0 * gap;
    let toolbar_w = (slots_total + pad_x * 2.0).round(); // 404.0 exact symmetric

    let show_left_pill = screen.width() >= 640.0;
    let show_subtitle = screen.width() >= 900.0;

    let file_name = state
        .active_entry()
        .map(|e| e.file_name.clone())
        .unwrap_or_else(|| "Image-Viewer".to_owned());
    let subtitle = if !show_subtitle {
        String::new()
    } else {
        match (state.active_image.as_ref(), state.entries.is_empty()) {
            (Some(img), false) => format!(
                "{}×{} · {}/{}",
                img.original_width,
                img.original_height,
                state.active_index + 1,
                state.entries.len()
            ),
            (None, false) => format!("{}/{}", state.active_index + 1, state.entries.len()),
            _ => String::new(),
        }
    };

    let title_max_chars = if screen.width() >= 1100.0 { 26 } else { 18 };
    let title_str = truncate_middle(&file_name, title_max_chars);
    let title_font = FontId::new(12.5, FontFamily::Proportional);
    let sub_font = FontId::new(11.5, FontFamily::Proportional);

    let (title_galley, sub_galley) = ctx.fonts(|fonts| {
        let tg = fonts.layout_no_wrap(title_str, title_font, pal.text_primary);
        let sg = fonts.layout_no_wrap(subtitle.clone(), sub_font, pal.text_muted);
        (tg, sg)
    });

    let has_logo = state.logo_texture.is_some();
    let logo_slot = if has_logo { 24.0 + 9.0 } else { 0.0 };
    let pill_pad_l = if has_logo { 8.0 } else { 14.0 };
    let pill_pad_r = 14.0;
    let gap_x = if subtitle.is_empty() { 0.0 } else { 10.0 };
    let natural_left_w =
        (pill_pad_l + logo_slot + title_galley.size().x + gap_x + sub_galley.size().x + pill_pad_r)
            .ceil();

    // Available space on the left while keeping the toolbar strictly dead-center!
    let space_left_of_center = ((screen.width() - toolbar_w) * 0.5 - 26.0).max(0.0);
    let left_pill_w = natural_left_w.min(space_left_of_center.clamp(120.0, 420.0));

    // Keep toolbar strictly dead-center whenever it fits; only nudge on very tight medium widths.
    let ideal_center_x = screen.center().x;
    let min_center_x = if show_left_pill {
        screen.min.x + 14.0 + left_pill_w + 12.0 + toolbar_w * 0.5
    } else {
        ideal_center_x
    };
    let toolbar_center_x = ideal_center_x
        .max(min_center_x)
        .min(screen.max.x - toolbar_w * 0.5 - 12.0);

    let toolbar_rect = Rect::from_min_size(
        Pos2::new((toolbar_center_x - toolbar_w * 0.5).round(), top_y),
        Vec2::new(toolbar_w, bar_h),
    );

    // --- 1. Responsive Top-Left Brand Logo + Clickable File Capsule ---
    if show_left_pill && space_left_of_center >= 110.0 {
        let left_rect = Rect::from_min_size(
            Pos2::new((screen.min.x + 14.0).round(), top_y),
            Vec2::new(left_pill_w, bar_h),
        );

        Area::new(Id::new("neo_glass_title_pill"))
            .order(Order::Foreground)
            .fixed_pos(left_rect.min)
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(left_rect.size(), Sense::click());
                let p = ui.painter();
                paint_glass_surface(p, rect, 12.0, pal, resp.hovered());
                if resp.hovered() {
                    hovered = true;
                    ctx.set_cursor_icon(CursorIcon::PointingHand);
                }

                let mut cursor_x = rect.min.x + pill_pad_l;
                if let Some(logo) = &state.logo_texture {
                    let logo_rect = Rect::from_min_size(
                        Pos2::new(cursor_x.round(), (rect.center().y - 12.0).round()),
                        Vec2::splat(24.0),
                    );
                    paint_logo_tile(p, logo_rect, logo, 6.0, pal);
                    cursor_x += 24.0 + 9.0;
                }

                let clip = Rect::from_min_max(
                    Pos2::new(cursor_x, rect.min.y + 2.0),
                    Pos2::new(rect.max.x - pill_pad_r, rect.max.y - 2.0),
                );
                let clipped = p.with_clip_rect(clip);
                let title_pos = Pos2::new(
                    cursor_x.round(),
                    (rect.center().y - title_galley.size().y * 0.5).round(),
                );
                clipped.galley(title_pos, title_galley.clone(), pal.text_primary);

                if !subtitle.is_empty() {
                    let sub_pos = Pos2::new(
                        (title_pos.x + title_galley.size().x + gap_x).round(),
                        (rect.center().y - sub_galley.size().y * 0.5).round(),
                    );
                    clipped.galley(sub_pos, sub_galley.clone(), pal.text_muted);
                }

                if resp.clicked() {
                    state.show_more_menu = false;
                    state.context_menu_pos = None;
                    state.action_open_file_dialog();
                }
                resp.on_hover_text(s.open_tooltip());
            });
    }

    // --- 2. Pixel-Exact Symmetric Centered Action Capsule ---
    let mut more_anchor = Pos2::new(toolbar_rect.max.x, toolbar_rect.max.y + 8.0);
    Area::new(Id::new("neo_glass_action_capsule"))
        .order(Order::Foreground)
        .fixed_pos(toolbar_rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(toolbar_rect.size());
            ui.set_max_size(toolbar_rect.size());
            paint_glass_surface(ui.painter(), toolbar_rect, 12.0, pal, false);
            if ui.rect_contains_pointer(toolbar_rect) {
                hovered = true;
            }

            let y = toolbar_rect.min.y + pad_y;
            let mut x = toolbar_rect.min.x + pad_x;
            let slot = |cur_x: &mut f32, w: f32| -> Rect {
                let r = Rect::from_min_size(Pos2::new(cur_x.round(), y.round()), Vec2::new(w, 30.0));
                *cur_x += w + gap;
                r
            };

            // Group 1: Zoom controls
            if paint_glass_icon_at(
                ui,
                "tb_zout",
                slot(&mut x, btn_w),
                Icon::ZoomOut,
                false,
                s.tip_zoom_out(),
                pal,
            )
            .clicked()
            {
                state.zoom_toward(1.0 / 1.14, [0.0, 0.0]);
            }

            let zoom_pct = (state.zoom_scale * 100.0).round() as i32;
            let zoom_lbl = format!("{zoom_pct}%");
            if paint_glass_chip_at(
                ui,
                "tb_zpct",
                slot(&mut x, chip_w),
                &zoom_lbl,
                state.zoom_mode == ZoomMode::ActualPixels,
                s.tip_zoom_toggle(),
                pal,
            )
            .clicked()
            {
                let (_, stage_size) = state.stage_offset_and_size(viewport_w, viewport_h, ppp);
                let next = if state.zoom_mode == ZoomMode::ActualPixels {
                    ZoomMode::Fit
                } else {
                    ZoomMode::ActualPixels
                };
                state.set_zoom_mode(next, stage_size);
            }

            if paint_glass_icon_at(
                ui,
                "tb_zin",
                slot(&mut x, btn_w),
                Icon::ZoomIn,
                false,
                s.tip_zoom_in(),
                pal,
            )
            .clicked()
            {
                state.zoom_toward(1.14, [0.0, 0.0]);
            }

            if paint_glass_icon_at(
                ui,
                "tb_fit",
                slot(&mut x, btn_w),
                Icon::FitScreen,
                state.zoom_mode == ZoomMode::Fit,
                s.tip_fit(),
                pal,
            )
            .clicked()
            {
                let (_, stage_size) = state.stage_offset_and_size(viewport_w, viewport_h, ppp);
                state.set_zoom_mode(ZoomMode::Fit, stage_size);
            }

            paint_toolbar_divider_at(ui.painter(), slot(&mut x, div_w), pal);

            // Group 2: Image actions
            if paint_glass_icon_at(
                ui,
                "tb_rot",
                slot(&mut x, btn_w),
                Icon::RotateCw,
                state.quarter_turns_cw != 0,
                s.tip_rotate(),
                pal,
            )
            .clicked()
            {
                if ui.input(|i| i.modifiers.shift) {
                    state.rotate_ccw();
                } else {
                    state.rotate_cw();
                }
            }

            if paint_glass_icon_at(
                ui,
                "tb_copy",
                slot(&mut x, btn_w),
                Icon::Copy,
                false,
                s.tip_copy(),
                pal,
            )
            .clicked()
            {
                state.action_copy_image();
            }

            if paint_glass_icon_at(
                ui,
                "tb_crop",
                slot(&mut x, btn_w),
                Icon::Crop,
                state.crop_session.active,
                s.tip_crop(),
                pal,
            )
            .clicked()
            {
                let (_, stage_size) = state.stage_offset_and_size(viewport_w, viewport_h, ppp);
                state.action_enter_crop_mode(stage_size);
            }

            paint_toolbar_divider_at(ui.painter(), slot(&mut x, div_w), pal);

            // Group 3: Panels, Fullscreen & More
            if paint_glass_icon_at(
                ui,
                "tb_info",
                slot(&mut x, btn_w),
                Icon::Info,
                state.settings.show_inspector,
                s.tip_info(),
                pal,
            )
            .clicked()
            {
                state.settings.show_inspector = !state.settings.show_inspector;
                state.save_settings();
            }

            if paint_glass_icon_at(
                ui,
                "tb_film",
                slot(&mut x, btn_w),
                Icon::Filmstrip,
                state.settings.show_filmstrip,
                s.tip_filmstrip(),
                pal,
            )
            .clicked()
            {
                state.settings.show_filmstrip = !state.settings.show_filmstrip;
                state.save_settings();
            }

            if paint_glass_icon_at(
                ui,
                "tb_full",
                slot(&mut x, btn_w),
                Icon::Fullscreen,
                state.fullscreen,
                s.tip_fullscreen(),
                pal,
            )
            .clicked()
            {
                state.pending_fullscreen_toggle = true;
            }

            let more_rect = slot(&mut x, btn_w);
            more_anchor = Pos2::new(toolbar_rect.max.x, toolbar_rect.max.y + 8.0);
            if paint_glass_icon_at(
                ui,
                "tb_more",
                more_rect,
                Icon::MoreHorizontal,
                state.show_more_menu,
                s.tip_more(),
                pal,
            )
            .clicked()
            {
                state.show_more_menu = !state.show_more_menu;
                state.context_menu_pos = None;
                state.notify_interaction();
            }
        });

    (hovered, more_anchor)
}

/// Computes exact popover width & height dynamically from localized text measurements
/// so menu items NEVER clip at the bottom or overflow horizontally in any language.
fn measure_menu_size(
    ctx: &egui::Context,
    rows: &[(&str, &str)],
    divider_count: usize,
    screen: Rect,
) -> Vec2 {
    let pad = 8.0;
    let row_h = 30.0;
    let div_h = 9.0;
    let item_gap = 2.0;
    let total_items = rows.len() + divider_count;

    let max_row_w = ctx.fonts(|fonts| {
        rows.iter()
            .map(|(lbl, sc)| {
                let lw = fonts
                    .layout_no_wrap(
                        (*lbl).to_owned(),
                        FontId::new(12.5, FontFamily::Proportional),
                        Color32::WHITE,
                    )
                    .size()
                    .x;
                let sw = if sc.is_empty() {
                    0.0
                } else {
                    fonts
                        .layout_no_wrap(
                            (*sc).to_owned(),
                            FontId::new(11.0, FontFamily::Monospace),
                            Color32::WHITE,
                        )
                        .size()
                        .x
                        + 24.0
                };
                lw + sw + 24.0
            })
            .fold(204.0_f32, f32::max)
    });

    let width = (max_row_w + pad * 2.0)
        .ceil()
        .clamp(216.0, (screen.width() - 24.0).max(216.0));
    let height = (rows.len() as f32 * row_h
        + divider_count as f32 * div_h
        + total_items.saturating_sub(1) as f32 * item_gap
        + pad * 2.0)
        .ceil()
        .min((screen.height() - 24.0).max(160.0));
    Vec2::new(width, height)
}

/// Smoothly animated, dynamically measured `⋯` More popover menu.
fn draw_more_popover(
    ctx: &egui::Context,
    state: &mut ViewerState,
    renderer: &mut GpuRenderer,
    screen: Rect,
    anchor_top_right: Pos2,
) {
    let s = state.strings();
    let anim = state.more_menu_anim;
    let pal = NeoGlassPalette::resolve(
        state.is_light_theme(),
        state.settings.glass_opacity,
        anim,
    );

    let has_img = state.has_image();
    let size = if has_img {
        let rows: [(&str, &str); 12] = [
            (s.menu_open(), "O"),
            (s.menu_open_folder(), "Ctrl+Shift+O"),
            (s.menu_copy_path(), "Ctrl+Shift+C"),
            (s.menu_explorer(), "Ctrl+E"),
            (s.menu_rotate_ccw(), "["),
            (s.menu_flip_h(), "H"),
            (s.menu_flip_v(), "V"),
            (s.menu_cycle_backdrop(), "T"),
            (s.menu_rename(), "F2"),
            (s.menu_trash(), "Del"),
            (s.menu_settings(), "S"),
            (s.menu_shortcuts(), "?"),
        ];
        measure_menu_size(ctx, &rows, 3, screen)
    } else {
        let rows: [(&str, &str); 4] = [
            (s.menu_open(), "O"),
            (s.menu_open_folder(), "Ctrl+Shift+O"),
            (s.menu_settings(), "S"),
            (s.menu_shortcuts(), "?"),
        ];
        measure_menu_size(ctx, &rows, 1, screen)
    };

    let slide_y = ((1.0 - anim) * -7.0).round();
    let min_x = (anchor_top_right.x - size.x).clamp(screen.min.x + 12.0, screen.max.x - size.x - 12.0);
    let min_y = (anchor_top_right.y + slide_y).clamp(screen.min.y + 12.0, screen.max.y - size.y - 12.0);
    let rect = Rect::from_min_size(Pos2::new(min_x.round(), min_y.round()), size);

    let mut close = false;
    Area::new(Id::new("neo_glass_more_popover"))
        .order(Order::Tooltip)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            paint_glass_surface(ui.painter(), rect, 12.0, &pal, true);

            let inner = rect.shrink(8.0);
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;

                if glass_menu_row(ui, s.menu_open(), "O", false, &pal).clicked() {
                    close = true;
                    state.action_open_file_dialog();
                }
                if glass_menu_row(ui, s.menu_open_folder(), "Ctrl+Shift+O", false, &pal).clicked() {
                    close = true;
                    state.action_open_folder_dialog();
                }

                if has_img {
                    if glass_menu_row(ui, s.menu_copy_path(), "Ctrl+Shift+C", false, &pal).clicked() {
                        close = true;
                        state.action_copy_path();
                    }
                    if glass_menu_row(ui, s.menu_explorer(), "Ctrl+E", false, &pal).clicked() {
                        close = true;
                        state.action_reveal_in_explorer();
                    }

                    menu_divider(ui, &pal);

                    if glass_menu_row(ui, s.menu_rotate_ccw(), "[", false, &pal).clicked() {
                        close = true;
                        state.rotate_ccw();
                    }
                    if glass_menu_row(ui, s.menu_flip_h(), "H", false, &pal).clicked() {
                        close = true;
                        state.toggle_flip_h();
                    }
                    if glass_menu_row(ui, s.menu_flip_v(), "V", false, &pal).clicked() {
                        close = true;
                        state.toggle_flip_v();
                    }
                    if glass_menu_row(ui, s.menu_cycle_backdrop(), "T", false, &pal).clicked() {
                        close = true;
                        let next = state.settings.transparency_backdrop.next();
                        state.settings.transparency_backdrop = next;
                        state.save_settings();
                        let msg = state.strings().toast_backdrop_changed(next);
                        state.show_toast(msg, false, None);
                    }

                    menu_divider(ui, &pal);

                    if glass_menu_row(ui, s.menu_rename(), "F2", false, &pal).clicked() {
                        close = true;
                        state.action_open_rename();
                    }
                    if glass_menu_row(ui, s.menu_trash(), "Del", true, &pal).clicked() {
                        close = true;
                        state.action_delete_to_recycle_bin(renderer);
                    }
                }

                menu_divider(ui, &pal);

                if glass_menu_row(ui, s.menu_settings(), "S", false, &pal).clicked() {
                    close = true;
                    state.show_settings = true;
                }
                if glass_menu_row(ui, s.menu_shortcuts(), "?", false, &pal).clicked() {
                    close = true;
                    state.show_hotkeys = true;
                }
            });
        });

    if close {
        state.show_more_menu = false;
    }
}

/// Dynamically measured right-click context menu anywhere on the image canvas.
#[allow(clippy::too_many_arguments)]
fn draw_context_menu(
    ctx: &egui::Context,
    state: &mut ViewerState,
    renderer: &mut GpuRenderer,
    screen: Rect,
    pos: Pos2,
    viewport_w: u32,
    viewport_h: u32,
    ppp: f32,
) {
    let s = state.strings();
    let pal = NeoGlassPalette::resolve(state.is_light_theme(), state.settings.glass_opacity, 1.0);

    let rows: [(&str, &str); 9] = [
        (s.menu_copy_image(), "Ctrl+C"),
        (s.menu_open(), "O"),
        (s.menu_fit(), "0"),
        (s.menu_actual_size(), "1"),
        (s.menu_rotate_cw(), "]"),
        (s.menu_export(), "E"),
        (s.menu_explorer(), "Ctrl+E"),
        (s.menu_rename(), "F2"),
        (s.menu_trash(), "Del"),
    ];
    let size = measure_menu_size(ctx, &rows, 2, screen);

    let x = pos.x.clamp(screen.min.x + 10.0, screen.max.x - size.x - 10.0);
    let y = pos.y.clamp(screen.min.y + 10.0, screen.max.y - size.y - 10.0);
    let rect = Rect::from_min_size(Pos2::new(x.round(), y.round()), size);

    let (_, stage_size) = state.stage_offset_and_size(viewport_w, viewport_h, ppp);
    let mut close = false;

    Area::new(Id::new("neo_glass_context_menu"))
        .order(Order::Tooltip)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            paint_glass_surface(ui.painter(), rect, 12.0, &pal, true);

            let inner = rect.shrink(8.0);
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;

                if glass_menu_row(ui, s.menu_copy_image(), "Ctrl+C", false, &pal).clicked() {
                    close = true;
                    state.action_copy_image();
                }
                if glass_menu_row(ui, s.menu_open(), "O", false, &pal).clicked() {
                    close = true;
                    state.action_open_file_dialog();
                }

                menu_divider(ui, &pal);

                if glass_menu_row(ui, s.menu_fit(), "0", false, &pal).clicked() {
                    close = true;
                    state.set_zoom_mode(ZoomMode::Fit, stage_size);
                }
                if glass_menu_row(ui, s.menu_actual_size(), "1", false, &pal).clicked() {
                    close = true;
                    state.set_zoom_mode(ZoomMode::ActualPixels, stage_size);
                }
                if glass_menu_row(ui, s.menu_rotate_cw(), "]", false, &pal).clicked() {
                    close = true;
                    state.rotate_cw();
                }
                if glass_menu_row(ui, s.menu_export(), "E", false, &pal).clicked() {
                    close = true;
                    state.action_enter_crop_mode(stage_size);
                }

                menu_divider(ui, &pal);

                if glass_menu_row(ui, s.menu_explorer(), "Ctrl+E", false, &pal).clicked() {
                    close = true;
                    state.action_reveal_in_explorer();
                }
                if glass_menu_row(ui, s.menu_rename(), "F2", false, &pal).clicked() {
                    close = true;
                    state.action_open_rename();
                }
                if glass_menu_row(ui, s.menu_trash(), "Del", true, &pal).clicked() {
                    close = true;
                    state.action_delete_to_recycle_bin(renderer);
                }
            });
        });

    if close {
        state.context_menu_pos = None;
    }
}

fn draw_animation_pill(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
) -> bool {
    let Some(img) = &state.active_image else {
        return false;
    };
    if !img.is_animated() {
        return false;
    }
    let total = img.frames.len();
    let current = state.anim_frame_index + 1;
    let pill_w = 104.0;
    let pill_h = 34.0;
    let bottom_y = screen.max.y - (16.0 + 70.0 * state.filmstrip_anim) - pill_h;
    let rect = Rect::from_min_size(
        Pos2::new((screen.min.x + 16.0).round(), bottom_y.round()),
        Vec2::new(pill_w, pill_h),
    );
    let mut hovered = false;

    Area::new(Id::new("neo_glass_anim_pill"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            let (r, resp) = ui.allocate_exact_size(rect.size(), Sense::click());
            paint_glass_surface(ui.painter(), r, 10.0, pal, resp.hovered());
            if resp.hovered() {
                hovered = true;
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
            let icon = if state.anim_paused {
                Icon::Play
            } else {
                Icon::Pause
            };
            paint_icon(
                ui.painter(),
                Rect::from_center_size(Pos2::new(r.min.x + 18.0, r.center().y), Vec2::splat(13.0)),
                icon,
                pal.text_primary,
            );
            let txt = format!("{current}/{total}");
            let galley = ui.painter().layout_no_wrap(
                txt,
                FontId::new(11.5, FontFamily::Monospace),
                pal.text_secondary,
            );
            ui.painter().galley(
                Pos2::new(
                    (r.min.x + 34.0).round(),
                    (r.center().y - galley.size().y * 0.5).round(),
                ),
                galley,
                pal.text_secondary,
            );
            if resp.clicked() {
                state.anim_paused = !state.anim_paused;
                state.notify_interaction();
            }
            resp.on_hover_text("Play / Pause (Space)");
        });

    hovered
}

/// Minimalistic floating Neo Glass backdrop switcher shown ONLY when the active image has
/// transparency (PNG / SVG / WebP / ICO / GIF with alpha), letting the user switch studio
/// backings (Clean, Subtle Grid, Light, Dark, Gray) and toggle the subtle PNG canvas outline
/// in one click without cluttering ordinary photos.
fn draw_transparency_pill(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
) -> bool {
    let Some(img) = &state.active_image else {
        return false;
    };
    if !img.has_alpha {
        return false;
    }

    let s = state.strings();
    let modes = [
        TransparencyBackdrop::None,
        TransparencyBackdrop::SubtleChecker,
        TransparencyBackdrop::Light,
        TransparencyBackdrop::Dark,
        TransparencyBackdrop::NeutralGray,
    ];

    let swatch_d = 18.0_f32;
    let gap = 7.0_f32;
    let pad_x = 10.0_f32;
    let div_w = 10.0_f32;
    let bounds_btn = 24.0_f32;
    let pill_w = pad_x * 2.0 + (modes.len() as f32) * swatch_d + ((modes.len() - 1) as f32) * gap + div_w + bounds_btn;
    let pill_h = 34.0_f32;

    let left_x = if img.is_animated() {
        screen.min.x + 16.0 + 104.0 + 8.0
    } else {
        screen.min.x + 16.0
    };
    let bottom_y = screen.max.y - (16.0 + 70.0 * state.filmstrip_anim) - pill_h;
    if left_x + pill_w > screen.max.x - 16.0 {
        return false;
    }

    let rect = Rect::from_min_size(
        Pos2::new(left_x.round(), bottom_y.round()),
        Vec2::new(pill_w.round(), pill_h),
    );
    let mut hovered = false;
    let mut changed = false;

    Area::new(Id::new("neo_glass_transparency_pill"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            paint_glass_surface(ui.painter(), rect, 11.0, pal, false);
            if ui.rect_contains_pointer(rect) {
                hovered = true;
            }

            let cy = rect.center().y;
            let mut cx = rect.min.x + pad_x + swatch_d * 0.5;

            for (idx, mode) in modes.iter().copied().enumerate() {
                let is_active = state.settings.transparency_backdrop == mode;
                let hit = Rect::from_center_size(Pos2::new(cx, cy), Vec2::splat(swatch_d + 4.0));
                let resp = ui.interact(hit, ui.make_persistent_id(("tr_sw", idx)), Sense::click());
                if resp.hovered() {
                    hovered = true;
                    ctx.set_cursor_icon(CursorIcon::PointingHand);
                }
                let hov = ui
                    .ctx()
                    .animate_bool_responsive(ui.make_persistent_id(("tr_hov", idx)), resp.hovered());

                let r = swatch_d * 0.5;
                let center = Pos2::new(cx.round(), cy.round());
                let p = ui.painter();

                match mode {
                    TransparencyBackdrop::None => {
                        // Clean floating canvas swatch (glass tint + crisp diagonal slash)
                        p.circle_filled(center, r - 1.5, pal.pill_fill);
                        let d = r * 0.48;
                        p.line_segment(
                            [Pos2::new(center.x - d, center.y + d), Pos2::new(center.x + d, center.y - d)],
                            Stroke::new(1.3_f32, pal.text_secondary),
                        );
                    }
                    TransparencyBackdrop::SubtleChecker => {
                        // Crisp 2x2 subtle checker swatch
                        let c_a = if pal.is_light {
                            Color32::from_rgb(232, 236, 242)
                        } else {
                            Color32::from_rgb(44, 50, 64)
                        };
                        let c_b = if pal.is_light {
                            Color32::from_rgb(198, 204, 216)
                        } else {
                            Color32::from_rgb(76, 84, 102)
                        };
                        p.circle_filled(center, r - 1.5, c_a);
                        let q = 4.2_f32;
                        p.rect_filled(
                            Rect::from_min_size(Pos2::new(center.x - q, center.y - q), Vec2::splat(q)),
                            CornerRadius::same(1),
                            c_b,
                        );
                        p.rect_filled(
                            Rect::from_min_size(Pos2::new(center.x, center.y), Vec2::splat(q)),
                            CornerRadius::same(1),
                            c_b,
                        );
                    }
                    TransparencyBackdrop::Light => {
                        p.circle_filled(center, r - 1.5, Color32::from_rgb(245, 247, 250));
                    }
                    TransparencyBackdrop::Dark => {
                        p.circle_filled(center, r - 1.5, Color32::from_rgb(18, 21, 28));
                    }
                    TransparencyBackdrop::NeutralGray => {
                        p.circle_filled(center, r - 1.5, Color32::from_rgb(124, 129, 138));
                    }
                }

                // Subtle rim on every swatch + crisp Neo Teal focus ring when active
                if is_active {
                    p.circle_stroke(center, r + 0.5, Stroke::new(1.6_f32, pal.accent));
                } else {
                    let ring_col = if hov > 0.05 {
                        pal.border_hover
                    } else {
                        pal.border_hairline
                    };
                    p.circle_stroke(center, r - 1.2, Stroke::new(1.0_f32, ring_col));
                }

                if resp.clicked() {
                    state.settings.transparency_backdrop = mode;
                    changed = true;
                    state.notify_interaction();
                }
                resp.on_hover_text(format!("{} (T)", s.transparency_label(mode)));

                cx += swatch_d + gap;
            }

            // Hairline vertical separator
            let div_x = (cx - swatch_d * 0.5 - gap + div_w * 0.5).round();
            paint_toolbar_divider_at(
                ui.painter(),
                Rect::from_center_size(Pos2::new(div_x, cy), Vec2::new(1.0, 16.0)),
                pal,
            );

            // Minimalist PNG canvas bounds outline toggle
            let b_rect = Rect::from_center_size(
                Pos2::new((div_x + div_w * 0.5 + bounds_btn * 0.5).round(), cy.round()),
                Vec2::splat(bounds_btn),
            );
            let b_resp = ui.interact(b_rect, ui.make_persistent_id("tr_bounds_btn"), Sense::click());
            if b_resp.hovered() {
                hovered = true;
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
            let b_active = state.settings.show_transparent_bounds;
            let p = ui.painter();
            if b_active {
                p.rect_filled(b_rect, CornerRadius::same(6), pal.accent_soft);
                p.rect_stroke(
                    b_rect,
                    CornerRadius::same(6),
                    Stroke::new(1.0_f32, pal.accent),
                    StrokeKind::Inside,
                );
            } else if b_resp.hovered() {
                p.rect_filled(b_rect, CornerRadius::same(6), pal.pill_hover);
            }
            // Draw crisp 4-corner frame glyph inside `b_rect`
            let fr = Rect::from_center_size(b_rect.center(), Vec2::splat(11.0));
            let fg = if b_active {
                if pal.is_light { pal.accent } else { Color32::from_rgb(232, 248, 248) }
            } else if b_resp.hovered() {
                pal.icon_hover
            } else {
                pal.icon_default
            };
            let st = Stroke::new(1.3_f32, fg);
            let arm = 3.2_f32;
            p.line_segment([fr.left_top(), Pos2::new(fr.min.x + arm, fr.min.y)], st);
            p.line_segment([fr.left_top(), Pos2::new(fr.min.x, fr.min.y + arm)], st);
            p.line_segment([fr.right_top(), Pos2::new(fr.max.x - arm, fr.min.y)], st);
            p.line_segment([fr.right_top(), Pos2::new(fr.max.x, fr.min.y + arm)], st);
            p.line_segment([fr.left_bottom(), Pos2::new(fr.min.x + arm, fr.max.y)], st);
            p.line_segment([fr.left_bottom(), Pos2::new(fr.min.x, fr.max.y - arm)], st);
            p.line_segment([fr.right_bottom(), Pos2::new(fr.max.x - arm, fr.max.y)], st);
            p.line_segment([fr.right_bottom(), Pos2::new(fr.max.x, fr.max.y - arm)], st);

            if b_resp.clicked() {
                state.settings.show_transparent_bounds = !state.settings.show_transparent_bounds;
                changed = true;
                state.notify_interaction();
            }
            b_resp.on_hover_text(s.tip_transparent_bounds());
        });

    if changed {
        state.save_settings();
    }
    hovered
}

fn draw_drop_overlay(
    ctx: &egui::Context,
    state: &ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
) {
    let s = state.strings();
    Area::new(Id::new("neo_glass_drop_overlay"))
        .order(Order::Tooltip)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let p = ui.painter();
            let scrim = if pal.is_light {
                Color32::from_rgba_unmultiplied(240, 245, 250, 155)
            } else {
                Color32::from_rgba_unmultiplied(12, 14, 20, 160)
            };
            p.rect_filled(screen, CornerRadius::ZERO, scrim);

            let card = Rect::from_center_size(
                screen.center(),
                Vec2::new(320.0_f32.min(screen.width() - 32.0), 96.0),
            );
            paint_glass_surface(p, card, 16.0, pal, true);
            p.rect_stroke(
                card.shrink(6.0),
                CornerRadius::same(11),
                Stroke::new(1.5_f32, pal.accent),
                StrokeKind::Inside,
            );
            p.text(
                Pos2::new(card.center().x, card.center().y - 8.0),
                Align2::CENTER_CENTER,
                s.drop_title(),
                FontId::new(15.0, FontFamily::Proportional),
                pal.text_primary,
            );
            p.text(
                Pos2::new(card.center().x, card.center().y + 14.0),
                Align2::CENTER_CENTER,
                "PNG · JPEG · WebP · GIF · SVG · TIFF · BMP · ICO",
                FontId::new(11.0, FontFamily::Proportional),
                pal.text_muted,
            );
        });
}

fn draw_modal_scrim(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
    anim: f32,
) {
    Area::new(Id::new("neo_glass_modal_scrim"))
        .order(Order::Tooltip)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let resp = ui.allocate_rect(screen, Sense::click());
            let base_a = if pal.is_light { 58.0 } else { 132.0 };
            let a = (base_a * anim.clamp(0.0, 1.0)).round() as u8;
            let scrim = if pal.is_light {
                Color32::from_rgba_unmultiplied(15, 23, 42, a)
            } else {
                Color32::from_rgba_unmultiplied(0, 0, 0, a)
            };
            ui.painter().rect_filled(screen, CornerRadius::ZERO, scrim);
            if resp.clicked() {
                state.show_settings = false;
                state.show_hotkeys = false;
                state.rename_dialog.open = false;
            }
        });
}

fn draw_edge_nav_arrows(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
) -> bool {
    if state.entries.len() <= 1 {
        return false;
    }
    let s = state.strings();
    let mut hovered = false;
    let drawer_w = (screen.width() * 0.34).clamp(284.0, 316.0);
    let right_limit = screen.max.x - 16.0 - (drawer_w + 14.0) * state.inspector_anim;
    let bottom_limit = screen.max.y - (16.0 + 68.0 * state.filmstrip_anim);
    let mid_y = ((screen.min.y + 56.0 + bottom_limit) * 0.5).round();
    let btn_sz = Vec2::splat(34.0);

    let left_rect = Rect::from_center_size(Pos2::new((screen.min.x + 28.0).round(), mid_y), btn_sz);
    Area::new(Id::new("nav_prev_glass"))
        .order(Order::Foreground)
        .fixed_pos(left_rect.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(btn_sz, Sense::click());
            paint_glass_surface(ui.painter(), rect, 17.0, pal, resp.hovered());
            paint_icon(
                ui.painter(),
                Rect::from_center_size(rect.center(), Vec2::splat(15.0)),
                Icon::ChevronLeft,
                if resp.hovered() {
                    pal.icon_hover
                } else {
                    pal.icon_default
                },
            );
            if resp.hovered() {
                hovered = true;
            }
            if resp.clicked() {
                state.navigate_delta(-1);
            }
            resp.on_hover_text(s.tip_prev());
        });

    let right_rect =
        Rect::from_center_size(Pos2::new((right_limit - 18.0).round(), mid_y), btn_sz);
    Area::new(Id::new("nav_next_glass"))
        .order(Order::Foreground)
        .fixed_pos(right_rect.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(btn_sz, Sense::click());
            paint_glass_surface(ui.painter(), rect, 17.0, pal, resp.hovered());
            paint_icon(
                ui.painter(),
                Rect::from_center_size(rect.center(), Vec2::splat(15.0)),
                Icon::ChevronRight,
                if resp.hovered() {
                    pal.icon_hover
                } else {
                    pal.icon_default
                },
            );
            if resp.hovered() {
                hovered = true;
            }
            if resp.clicked() {
                state.navigate_delta(1);
            }
            resp.on_hover_text(s.tip_next());
        });

    hovered
}


/// Smoothly sliding, responsive Inspector drawer organized into clean Neo Glass cards.
fn draw_inspector_drawer(
    ctx: &egui::Context,
    state: &mut ViewerState,
    renderer: &mut GpuRenderer,
    screen: Rect,
) -> bool {
    let s = state.strings();
    let anim = state.inspector_anim;
    let pal = NeoGlassPalette::resolve(
        state.is_light_theme(),
        state.settings.glass_opacity,
        state.hud_alpha * anim,
    );

    let drawer_w = (screen.width() * 0.34).clamp(284.0, 316.0).round();
    let top_y = (screen.min.y + 62.0).round();
    let bottom_y = screen.max.y - (16.0 + 70.0 * state.filmstrip_anim);
    let drawer_h = (bottom_y - top_y).max(200.0).round();
    let slide_x = ((1.0 - anim) * 26.0).round();
    let rect = Rect::from_min_size(
        Pos2::new((screen.max.x - drawer_w - 14.0 + slide_x).round(), top_y),
        Vec2::new(drawer_w, drawer_h),
    );
    let mut hovered = false;
    let mut clicked_hex: Option<[u8; 3]> = None;

    Area::new(Id::new("neo_glass_inspector"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            paint_glass_surface(ui.painter(), rect, 14.0, &pal, true);
            if ui.rect_contains_pointer(rect) {
                hovered = true;
            }

            // Fixed non-scrolling header
            let header_h = 44.0;
            let header_rect = Rect::from_min_size(
                Pos2::new(rect.min.x + 16.0, rect.min.y + 6.0),
                Vec2::new(rect.width() - 32.0, header_h - 6.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(header_rect), |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(
                        RichText::new(s.details_title())
                            .color(pal.text_primary)
                            .strong()
                            .size(14.0),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(entry) = state.active_entry() {
                            glass_badge(ui, entry.format.display_badge(), true, &pal);
                        }
                    });
                });
            });

            // Crisp hairline divider separating header from scrollable body
            let div_y = (rect.min.y + header_h + 2.0).round();
            ui.painter().line_segment(
                [Pos2::new(rect.min.x + 1.0, div_y), Pos2::new(rect.max.x - 1.0, div_y)],
                Stroke::new(1.0_f32, pal.divider),
            );

            // Scrollable body with strict right scrollbar gutter
            let body_rect = Rect::from_min_max(
                Pos2::new(rect.min.x + 12.0, div_y + 8.0),
                Pos2::new(rect.max.x - 6.0, rect.max.y - 10.0),
            );
            let content_w = (body_rect.width() - 12.0).max(180.0);

            ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(content_w);
                        ui.spacing_mut().item_spacing.y = 8.0;

                        if let Some(img) = state.active_image.clone() {
                            // Card 1: Live Histogram + Brightness + Clickable Dominant Palette
                            glass_section_card(ui, &pal, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(s.histogram())
                                            .color(pal.text_secondary)
                                            .strong()
                                            .size(11.5),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let modes = [
                                            ("B", HistogramChannel::Blue),
                                            ("G", HistogramChannel::Green),
                                            ("R", HistogramChannel::Red),
                                            ("L", HistogramChannel::LumaOnly),
                                            ("RGB", HistogramChannel::RgbAndLuma),
                                        ];
                                        for (lbl, ch) in modes {
                                            let sel = state.histogram_channel == ch;
                                            let btn = ui.add(
                                                egui::Button::new(
                                                    RichText::new(lbl).size(10.0).color(if sel {
                                                        if pal.is_light {
                                                            pal.accent
                                                        } else {
                                                            Color32::from_rgb(232, 248, 248)
                                                        }
                                                    } else {
                                                        pal.text_muted
                                                    }),
                                                )
                                                .fill(if sel {
                                                    pal.accent_soft
                                                } else {
                                                    Color32::TRANSPARENT
                                                })
                                                .corner_radius(CornerRadius::same(5)),
                                            );
                                            if btn.clicked() {
                                                state.histogram_channel = ch;
                                            }
                                        }
                                    });
                                });
                                ui.add_space(4.0);
                                draw_histogram_widget(
                                    ui,
                                    &img.histogram,
                                    state.histogram_channel,
                                    &pal,
                                );
                                ui.add_space(4.0);
                                let luma_pct = (img.histogram.mean_luma * 100.0).round() as i32;
                                inspector_row(
                                    ui,
                                    s.row_brightness(),
                                    &format!("{luma_pct}%"),
                                    None,
                                    &pal,
                                );

                                if !img.dominant_colors.is_empty() {
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(s.sec_palette())
                                            .color(pal.text_muted)
                                            .size(11.0),
                                    );
                                    ui.add_space(2.0);
                                    if let Some(rgb) = draw_color_palette_swatches(
                                        ui,
                                        &img.dominant_colors,
                                        s.tip_copy_hex(),
                                        &pal,
                                    ) {
                                        clicked_hex = Some(rgb);
                                    }
                                }
                            });

                            // Card 2: File & Image Properties
                            glass_section_card(ui, &pal, |ui| {
                                inspector_card_title(ui, s.sec_image(), &pal);
                                if let Some(entry) = state.active_entry() {
                                    inspector_row(
                                        ui,
                                        s.row_file(),
                                        &entry.file_name,
                                        Some(entry.file_name.as_str()),
                                        &pal,
                                    );
                                    if let Some(parent) = entry.path.parent() {
                                        let folder_short = parent
                                            .file_name()
                                            .and_then(|n| n.to_str())
                                            .unwrap_or_else(|| {
                                                parent.to_str().unwrap_or("")
                                            });
                                        let full_parent = parent.display().to_string();
                                        if !folder_short.is_empty() {
                                            inspector_row(
                                                ui,
                                                s.row_folder(),
                                                folder_short,
                                                Some(&full_parent),
                                                &pal,
                                            );
                                        }
                                    }
                                }

                                let mp = (f64::from(img.original_width)
                                    * f64::from(img.original_height))
                                    / 1_000_000.0;
                                inspector_row(
                                    ui,
                                    s.row_dimensions(),
                                    &format!(
                                        "{} × {} ({:.1} MP)",
                                        img.original_width, img.original_height, mp
                                    ),
                                    None,
                                    &pal,
                                );
                                inspector_row(
                                    ui,
                                    s.row_aspect(),
                                    &format_aspect_ratio(img.original_width, img.original_height),
                                    None,
                                    &pal,
                                );
                                inspector_row(
                                    ui,
                                    s.row_bit_depth(),
                                    &img.pixel_format,
                                    None,
                                    &pal,
                                );
                                inspector_row(
                                    ui,
                                    s.row_alpha(),
                                    if img.has_alpha {
                                        s.alpha_yes()
                                    } else {
                                        s.alpha_no()
                                    },
                                    None,
                                    &pal,
                                );
                                inspector_row(
                                    ui,
                                    s.row_size(),
                                    &format_bytes(img.file_size),
                                    None,
                                    &pal,
                                );
                                let prof_display =
                                    s.format_color_profile(&img.color_profile.label);
                                inspector_row(
                                    ui,
                                    s.row_color(),
                                    &prof_display,
                                    Some(&img.color_profile.label),
                                    &pal,
                                );
                                if let Some(ts) = img.modified_unix_secs {
                                    inspector_row(
                                        ui,
                                        s.row_modified(),
                                        &format_unix_timestamp(ts),
                                        None,
                                        &pal,
                                    );
                                }
                                if img.is_animated() {
                                    let total = img.frames.len();
                                    let delay_ms = img
                                        .frames
                                        .get(state.anim_frame_index)
                                        .map(|f| f.delay.as_millis())
                                        .unwrap_or(80);
                                    inspector_row(
                                        ui,
                                        s.row_animation(),
                                        &format!(
                                            "{}/{total} · {delay_ms} ms",
                                            state.anim_frame_index + 1
                                        ),
                                        None,
                                        &pal,
                                    );
                                }
                            });

                            // Card 3: Camera & EXIF Metadata
                            glass_section_card(ui, &pal, |ui| {
                                inspector_card_title(ui, s.sec_exif(), &pal);
                                let mut any_exif = false;
                                if let Some(cam) = img.exif.camera_display() {
                                    inspector_row(ui, s.row_camera(), &cam, Some(&cam), &pal);
                                    any_exif = true;
                                }
                                if let Some(lens) = &img.exif.lens_model {
                                    inspector_row(ui, s.row_lens(), lens, Some(lens), &pal);
                                    any_exif = true;
                                }
                                let exposure_summary = [
                                    img.exif.focal_length.as_deref(),
                                    img.exif.f_number.as_deref(),
                                    img.exif.exposure_time.as_deref(),
                                    img.exif.iso.as_deref(),
                                ]
                                .into_iter()
                                .flatten()
                                .collect::<Vec<_>>()
                                .join(" · ");
                                if !exposure_summary.is_empty() {
                                    inspector_row(
                                        ui,
                                        s.row_exposure(),
                                        &exposure_summary,
                                        Some(&exposure_summary),
                                        &pal,
                                    );
                                    any_exif = true;
                                }
                                if let Some(dt) = &img.exif.date_taken {
                                    inspector_row(ui, s.row_date(), dt, None, &pal);
                                    any_exif = true;
                                }
                                if img.exif.orientation != viewer_core::ExifOrientation::Normal {
                                    inspector_row(
                                        ui,
                                        s.row_orientation(),
                                        img.exif.orientation.label(),
                                        None,
                                        &pal,
                                    );
                                    any_exif = true;
                                }
                                if let Some(sw) = &img.exif.software {
                                    inspector_row(ui, s.row_software(), sw, Some(sw), &pal);
                                    any_exif = true;
                                }
                                if !any_exif {
                                    ui.label(
                                        RichText::new(s.no_exif())
                                            .color(pal.text_muted)
                                            .size(11.5),
                                    );
                                }
                            });
                        }

                        // Card 4: Graphics Engine & Performance
                        glass_section_card(ui, &pal, |ui| {
                            inspector_card_title(ui, s.sec_engine(), &pal);
                            let l2 = state.engine.l2_stats();
                            let engine_display =
                                format!("wgpu · {}", friendly_backend_name(renderer.backend_name()));
                            inspector_row(
                                ui,
                                s.row_engine(),
                                &engine_display,
                                Some(&engine_display),
                                &pal,
                            );
                            let full_gpu = renderer.adapter_name();
                            let short_gpu = full_gpu
                                .replace("NVIDIA GeForce ", "")
                                .replace("AMD Radeon ", "")
                                .replace("Intel(R) ", "Intel ");
                            inspector_row(
                                ui,
                                s.row_gpu(),
                                &short_gpu,
                                Some(full_gpu),
                                &pal,
                            );
                            inspector_row(
                                ui,
                                s.row_filter(),
                                s.filter_label(state.settings.sampling_filter),
                                None,
                                &pal,
                            );
                            inspector_row(
                                ui,
                                s.row_cache(),
                                &format!(
                                    "{} MB VRAM · {} MB RAM",
                                    renderer.l1_vram_bytes() / (1024 * 1024),
                                    l2.used_bytes / (1024 * 1024)
                                ),
                                None,
                                &pal,
                            );
                        });

                        // Quick file actions
                        ui.add_space(2.0);
                        let actions = [
                            (s.btn_copy_path(), false),
                            (s.btn_explorer(), false),
                            (s.btn_rename(), false),
                        ];
                        if let Some(clicked) = glass_pill_wrap(ui, &actions, &pal) {
                            match clicked {
                                0 => state.action_copy_path(),
                                1 => state.action_reveal_in_explorer(),
                                _ => state.action_open_rename(),
                            }
                        }
                    });
            });
        });

    if let Some(rgb) = clicked_hex {
        state.action_copy_hex(rgb);
    }

    hovered
}


fn draw_histogram_widget(
    ui: &mut Ui,
    hist: &HistogramData,
    channel: HistogramChannel,
    pal: &NeoGlassPalette,
) {
    let desired = Vec2::new(ui.available_width(), 80.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let p = ui.painter();

    p.rect_filled(rect, CornerRadius::same(8), pal.card_fill);
    p.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, pal.border_subtle),
        StrokeKind::Inside,
    );

    for q in 1..4 {
        let x = rect.min.x + rect.width() * (q as f32 / 4.0);
        p.line_segment(
            [Pos2::new(x, rect.min.y + 4.0), Pos2::new(x, rect.max.y - 4.0)],
            Stroke::new(0.6_f32, pal.divider),
        );
    }

    let plot = rect.shrink2(Vec2::new(4.0, 5.0));
    let draw_curve = |bins: &[f32; 256], stroke_col: Color32, fill_col: Color32| {
        let step = 2usize;
        let mut line_pts = Vec::with_capacity(130);
        for i in (0..256).step_by(step) {
            let t = i as f32 / 255.0;
            let v = bins[i].clamp(0.0, 1.0);
            let x = plot.min.x + t * plot.width();
            let y = plot.max.y - v * plot.height();
            line_pts.push(Pos2::new(x, y));
        }
        for pt in &line_pts {
            p.line_segment(
                [Pos2::new(pt.x, plot.max.y), *pt],
                Stroke::new(2.0_f32, fill_col),
            );
        }
        p.add(Shape::line(line_pts, Stroke::new(1.3_f32, stroke_col)));
    };

    match channel {
        HistogramChannel::RgbAndLuma => {
            draw_curve(
                &hist.red,
                Color32::from_rgba_unmultiplied(248, 113, 113, 200),
                Color32::from_rgba_unmultiplied(248, 113, 113, 36),
            );
            draw_curve(
                &hist.green,
                Color32::from_rgba_unmultiplied(74, 222, 128, 200),
                Color32::from_rgba_unmultiplied(74, 222, 128, 36),
            );
            draw_curve(
                &hist.blue,
                Color32::from_rgba_unmultiplied(96, 165, 250, 210),
                Color32::from_rgba_unmultiplied(96, 165, 250, 42),
            );
            let luma_stroke = if pal.is_light {
                Color32::from_rgba_unmultiplied(54, 62, 78, 130)
            } else {
                Color32::from_rgba_unmultiplied(240, 245, 255, 160)
            };
            let luma_fill = if pal.is_light {
                Color32::from_rgba_unmultiplied(54, 62, 78, 18)
            } else {
                Color32::from_rgba_unmultiplied(240, 245, 255, 18)
            };
            draw_curve(&hist.luma, luma_stroke, luma_fill);
        }
        HistogramChannel::LumaOnly => {
            draw_curve(
                &hist.luma,
                pal.text_primary,
                Color32::from_rgba_unmultiplied(
                    pal.text_primary.r(),
                    pal.text_primary.g(),
                    pal.text_primary.b(),
                    45,
                ),
            );
        }
        HistogramChannel::Red => {
            draw_curve(
                &hist.red,
                Color32::from_rgb(248, 113, 113),
                Color32::from_rgba_unmultiplied(248, 113, 113, 70),
            );
        }
        HistogramChannel::Green => {
            draw_curve(
                &hist.green,
                Color32::from_rgb(74, 222, 128),
                Color32::from_rgba_unmultiplied(74, 222, 128, 70),
            );
        }
        HistogramChannel::Blue => {
            draw_curve(
                &hist.blue,
                Color32::from_rgb(96, 165, 250),
                Color32::from_rgba_unmultiplied(96, 165, 250, 70),
            );
        }
    }
}

/// Smoothly sliding, symmetrically centered floating thumbnail strip.
fn draw_filmstrip(ctx: &egui::Context, state: &mut ViewerState, screen: Rect) -> bool {
    if state.entries.is_empty() {
        return false;
    }

    let anim = state.filmstrip_anim;
    let pal = NeoGlassPalette::resolve(
        state.is_light_theme(),
        state.settings.glass_opacity,
        state.hud_alpha * anim,
    );

    let item_w = 80.0;
    let item_h = 46.0;
    let gap = 8.0;
    let pad = 8.0;
    let dock_h = item_h + pad * 2.0;
    let n = state.entries.len();
    let content_w = (n as f32) * item_w + (n.saturating_sub(1) as f32) * gap;
    let max_dock_w = (screen.width() - 32.0).max(item_w + pad * 2.0);
    let needs_scroll = content_w + pad * 2.0 > max_dock_w;
    let dock_w = (content_w + pad * 2.0).min(max_dock_w).round();
    let slide_y = ((1.0 - anim) * 20.0).round();

    let dock_rect = Rect::from_min_size(
        Pos2::new(
            (screen.center().x - dock_w * 0.5).round(),
            (screen.max.y - dock_h - 12.0 + slide_y).round(),
        ),
        Vec2::new(dock_w, dock_h),
    );
    let mut hovered = false;
    let mut visible_indices = Vec::new();
    let mut clicked_index = None;

    let render_thumbs = |ui: &mut Ui,
                         visible_indices: &mut Vec<usize>,
                         clicked_index: &mut Option<usize>| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (idx, entry) in state.entries.iter().enumerate() {
                let is_active = idx == state.active_index;
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(item_w, item_h), Sense::click());

                if ui.is_rect_visible(rect.expand(item_w * 2.0)) {
                    visible_indices.push(idx);
                }

                let hov_t = ui
                    .ctx()
                    .animate_bool_responsive(ui.make_persistent_id(("th_hov", idx)), resp.hovered());

                let p = ui.painter();
                let cr = CornerRadius::same(7);
                p.rect_filled(rect, cr, pal.card_fill);

                if let Some(tex) = state.thumb_textures.get(&entry.path) {
                    let uv = aspect_cover_uv(tex.size_vec2(), rect.size());
                    let base_a = if is_active {
                        255.0
                    } else {
                        205.0 + 50.0 * hov_t
                    };
                    let tint = Color32::from_rgba_unmultiplied(
                        255,
                        255,
                        255,
                        (base_a * anim * state.hud_alpha).round() as u8,
                    );
                    let img_rect = rect.shrink(1.0);
                    let img_cr = CornerRadius::same(6);
                    p.add(RectShape::filled(img_rect, img_cr, tint).with_texture(tex.id(), uv));
                } else {
                    p.text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        entry.format.display_badge(),
                        FontId::new(10.0, FontFamily::Monospace),
                        pal.text_muted,
                    );
                }

                let border_stroke = if is_active {
                    Stroke::new(1.5_f32, pal.text_primary)
                } else if resp.hovered() {
                    Stroke::new(1.0_f32, pal.border_hover)
                } else {
                    Stroke::NONE
                };
                if border_stroke != Stroke::NONE {
                    p.rect_stroke(rect, cr, border_stroke, StrokeKind::Inside);
                }

                if resp.clicked() {
                    *clicked_index = Some(idx);
                }
                resp.on_hover_text(&entry.file_name);
            }
        });
    };

    Area::new(Id::new("neo_glass_filmstrip"))
        .order(Order::Foreground)
        .fixed_pos(dock_rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(dock_rect.size());
            ui.set_max_size(dock_rect.size());
            paint_glass_surface(ui.painter(), dock_rect, 12.0, &pal, false);
            if ui.rect_contains_pointer(dock_rect) {
                hovered = true;
            }

            let inner = dock_rect.shrink(pad);
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                if needs_scroll {
                    ScrollArea::horizontal()
                        .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            render_thumbs(ui, &mut visible_indices, &mut clicked_index);
                        });
                } else {
                    render_thumbs(ui, &mut visible_indices, &mut clicked_index);
                }
            });
        });

    state.visible_thumb_indices = visible_indices;
    if let Some(idx) = clicked_index {
        state.select_index(idx);
    }
    hovered
}


fn draw_status_overlay(ctx: &egui::Context, state: &ViewerState, pal: &NeoGlassPalette) {
    let s = state.strings();
    let message = if let Some(err) = &state.active_error {
        Some((err.clone(), true))
    } else if state.loading_active && state.active_image.is_none() {
        Some((s.loading().to_owned(), false))
    } else {
        None
    };

    if let Some((text, is_err)) = message {
        Area::new(Id::new("center_status_badge"))
            .order(Order::Foreground)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                let desired = Vec2::new(260.0, 40.0);
                let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
                paint_glass_surface(ui.painter(), rect, 12.0, pal, true);
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    text,
                    FontId::new(12.5, FontFamily::Proportional),
                    if is_err { pal.danger } else { pal.text_primary },
                );
            });
    }
}

fn draw_settings_modal(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
    slide_y: f32,
) {
    let s = state.strings();
    let size = Vec2::new(
        504.0_f32.min((screen.width() - 28.0).max(300.0)),
        660.0_f32.min((screen.height() - 36.0).max(300.0)),
    );
    let center = Pos2::new(screen.center().x.round(), (screen.center().y + slide_y).round());
    let rect = Rect::from_center_size(center, size);
    let mut changed = false;

    Area::new(Id::new("neo_glass_settings_modal"))
        .order(Order::Tooltip)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(size);
            ui.set_max_size(size);
            paint_glass_surface(ui.painter(), rect, 16.0, pal, true);

            // Fixed non-scrolling header
            let header_h = 56.0;
            let header_rect = Rect::from_min_size(
                Pos2::new(rect.min.x + 20.0, rect.min.y + 14.0),
                Vec2::new(rect.width() - 40.0, header_h - 14.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(header_rect), |ui| {
                ui.horizontal_centered(|ui| {
                    if let Some(logo) = &state.logo_texture {
                        let (lr, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                        paint_logo_tile(ui.painter(), lr, logo, 8.0, pal);
                        ui.add_space(6.0);
                    }
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Image-Viewer")
                                .color(pal.text_primary)
                                .strong()
                                .size(14.5),
                        );
                        ui.label(
                            RichText::new(s.settings_subtitle())
                                .color(pal.text_muted)
                                .size(11.0),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if glass_button(ui, s.btn_done(), false, "Esc", pal).clicked() {
                            state.show_settings = false;
                        }
                    });
                });
            });

            // Crisp hairline divider separating header from scrollable body (prevents top clipping!)
            let div_y = (rect.min.y + header_h + 6.0).round();
            ui.painter().line_segment(
                [Pos2::new(rect.min.x + 1.0, div_y), Pos2::new(rect.max.x - 1.0, div_y)],
                Stroke::new(1.0_f32, pal.divider),
            );

            // Scrollable body with strict right scrollbar gutter so nothing EVER touches/crosses edge
            let body_rect = Rect::from_min_max(
                Pos2::new(rect.min.x + 18.0, div_y + 10.0),
                Pos2::new(rect.max.x - 10.0, rect.max.y - 14.0),
            );
            let content_w = (body_rect.width() - 14.0).max(200.0);

            ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(content_w);
                        ui.spacing_mut().item_spacing.y = 10.0;

                        // Card 1: Language & Appearance
                        glass_section_card(ui, pal, |ui| {
                            ui.label(
                                RichText::new(s.sec_language())
                                    .color(pal.text_secondary)
                                    .strong()
                                    .size(12.0),
                            );
                            ui.add_space(4.0);
                            let langs = [
                                Language::Auto,
                                Language::Russian,
                                Language::English,
                                Language::German,
                                Language::Spanish,
                                Language::French,
                            ];
                            let lang_items: Vec<(&str, bool)> = langs
                                .iter()
                                .map(|&l| (l.native_label(), state.settings.language == l))
                                .collect();
                            if let Some(i) = glass_pill_wrap(ui, &lang_items, pal) {
                                state.settings.language = langs[i];
                                changed = true;
                            }

                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(s.sec_appearance())
                                    .color(pal.text_secondary)
                                    .strong()
                                    .size(12.0),
                            );
                            ui.add_space(4.0);
                            let themes = [
                                ThemeMode::NeoDarkGlass,
                                ThemeMode::NeoLightFrosted,
                                ThemeMode::Auto,
                            ];
                            let theme_items: Vec<(&str, bool)> = themes
                                .iter()
                                .map(|&t| (s.theme_label(t), state.settings.theme == t))
                                .collect();
                            if let Some(i) = glass_pill_wrap(ui, &theme_items, pal) {
                                state.settings.theme = themes[i];
                                changed = true;
                            }
                        });

                        // Card 2: Navigation & Zoom
                        glass_section_card(ui, pal, |ui| {
                            ui.label(
                                RichText::new(s.sec_navigation())
                                    .color(pal.text_secondary)
                                    .strong()
                                    .size(12.0),
                            );
                            ui.add_space(4.0);
                            let wheels = [WheelBehavior::Zoom, WheelBehavior::Navigate];
                            let wheel_items: Vec<(&str, bool)> = wheels
                                .iter()
                                .map(|&w| (s.wheel_label(w), state.settings.wheel_behavior == w))
                                .collect();
                            if let Some(i) = glass_pill_wrap(ui, &wheel_items, pal) {
                                state.settings.wheel_behavior = wheels[i];
                                changed = true;
                            }

                            ui.add_space(8.0);
                            let step_pct = (8.0 * state.settings.zoom_sensitivity).round() as i32;
                            changed |= glass_slider_f32(
                                ui,
                                "set_zoom_sens",
                                s.slider_zoom_sens(),
                                &s.slider_zoom_value(step_pct),
                                &mut state.settings.zoom_sensitivity,
                                0.25..=2.5,
                                pal,
                            );
                        });

                        // Card 3: Image Scaling Quality with clear human explanation
                        glass_section_card(ui, pal, |ui| {
                            ui.label(
                                RichText::new(s.sec_quality())
                                    .color(pal.text_secondary)
                                    .strong()
                                    .size(12.0),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(s.desc_quality())
                                    .color(pal.text_muted)
                                    .size(11.0),
                            );
                            ui.add_space(6.0);
                            let filters = [
                                SamplingFilter::Nearest,
                                SamplingFilter::Bilinear,
                                SamplingFilter::Bicubic,
                                SamplingFilter::Lanczos3,
                            ];
                            let filter_items: Vec<(&str, bool)> = filters
                                .iter()
                                .map(|&f| (s.filter_label(f), state.settings.sampling_filter == f))
                                .collect();
                            if let Some(i) = glass_pill_wrap(ui, &filter_items, pal) {
                                state.settings.sampling_filter = filters[i];
                                changed = true;
                            }
                        });

                        // Card 3.5: Transparent Images (PNG / SVG / WebP) backdrop tools & settings
                        glass_section_card(ui, pal, |ui| {
                            ui.label(
                                RichText::new(s.sec_transparency())
                                    .color(pal.text_secondary)
                                    .strong()
                                    .size(12.0),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(s.desc_transparency())
                                    .color(pal.text_muted)
                                    .size(11.0),
                            );
                            ui.add_space(6.0);
                            let modes = [
                                TransparencyBackdrop::None,
                                TransparencyBackdrop::SubtleChecker,
                                TransparencyBackdrop::Light,
                                TransparencyBackdrop::Dark,
                                TransparencyBackdrop::NeutralGray,
                            ];
                            let mode_items: Vec<(&str, bool)> = modes
                                .iter()
                                .map(|&m| {
                                    (
                                        s.transparency_label(m),
                                        state.settings.transparency_backdrop == m,
                                    )
                                })
                                .collect();
                            if let Some(i) = glass_pill_wrap(ui, &mode_items, pal) {
                                state.settings.transparency_backdrop = modes[i];
                                changed = true;
                            }

                            if state.settings.transparency_backdrop
                                == TransparencyBackdrop::SubtleChecker
                            {
                                ui.add_space(8.0);
                                let cell_txt =
                                    format!("{} px", state.settings.checker_cell_size.round() as i32);
                                changed |= glass_slider_f32(
                                    ui,
                                    "set_checker_size",
                                    s.slider_checker_size(),
                                    &cell_txt,
                                    &mut state.settings.checker_cell_size,
                                    8.0..=28.0,
                                    pal,
                                );
                            }

                            ui.add_space(6.0);
                            changed |= ui
                                .checkbox(
                                    &mut state.settings.show_transparent_bounds,
                                    s.chk_transparent_bounds(),
                                )
                                .changed();
                        });

                        // Card 4: Glass & Performance
                        glass_section_card(ui, pal, |ui| {
                            ui.label(
                                RichText::new(s.sec_glass())
                                    .color(pal.text_secondary)
                                    .strong()
                                    .size(12.0),
                            );
                            ui.add_space(6.0);
                            let op_txt = format!("{}%", (state.settings.glass_opacity * 100.0).round() as i32);
                            changed |= glass_slider_f32(
                                ui,
                                "set_opacity",
                                s.slider_glass_opacity(),
                                &op_txt,
                                &mut state.settings.glass_opacity,
                                0.45..=0.96,
                                pal,
                            );
                            let amb_txt = format!("{}%", (state.settings.ambient_glow * 100.0).round() as i32);
                            changed |= glass_slider_f32(
                                ui,
                                "set_ambient",
                                s.slider_ambient(),
                                &amb_txt,
                                &mut state.settings.ambient_glow,
                                0.0..=1.0,
                                pal,
                            );
                            let gr_txt = format!("{}%", (state.settings.film_grain * 100.0).round() as i32);
                            changed |= glass_slider_f32(
                                ui,
                                "set_grain",
                                s.slider_grain(),
                                &gr_txt,
                                &mut state.settings.film_grain,
                                0.0..=1.0,
                                pal,
                            );
                            let ah_txt = s.slider_autohide_value(state.settings.hud_autohide_secs);
                            changed |= glass_slider_f32(
                                ui,
                                "set_autohide",
                                s.slider_autohide(),
                                &ah_txt,
                                &mut state.settings.hud_autohide_secs,
                                0.0..=10.0,
                                pal,
                            );
                            let ram_txt = format!("{} MB", state.settings.ram_cache_limit_mb);
                            changed |= glass_slider_usize(
                                ui,
                                "set_ram",
                                s.slider_ram(),
                                &ram_txt,
                                &mut state.settings.ram_cache_limit_mb,
                                128..=2048,
                                pal,
                            );
                            ui.add_space(4.0);
                            changed |= ui
                                .checkbox(&mut state.settings.use_windows_backdrop, s.chk_backdrop())
                                .changed();
                        });

                        // Card 5: Windows File Associations with clear explanation
                        glass_section_card(ui, pal, |ui| {
                            ui.label(
                                RichText::new(s.sec_windows())
                                    .color(pal.text_secondary)
                                    .strong()
                                    .size(12.0),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(s.desc_windows_assoc())
                                    .color(pal.text_muted)
                                    .size(11.0),
                            );
                            ui.add_space(6.0);
                            let btn_items = [(s.btn_register_assoc(), false)];
                            if glass_pill_wrap(ui, &btn_items, pal).is_some()
                                && let Ok(exe) = std::env::current_exe()
                            {
                                match viewer_win32::register_file_associations(&exe) {
                                    Ok(()) => state.show_toast(
                                        "Windows file associations registered",
                                        false,
                                        None,
                                    ),
                                    Err(e) => state.show_toast(format!("{e}"), true, None),
                                }
                            }
                        });
                    });
            });
        });

    if changed {
        state.save_settings();
    }
}

fn draw_hotkeys_modal(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
    slide_y: f32,
) {
    let s = state.strings();
    let size = Vec2::new(
        480.0_f32.min((screen.width() - 28.0).max(280.0)),
        460.0_f32.min((screen.height() - 28.0).max(260.0)),
    );
    let center = Pos2::new(screen.center().x.round(), (screen.center().y + slide_y).round());
    let rect = Rect::from_center_size(center, size);

    Area::new(Id::new("neo_glass_hotkeys_modal"))
        .order(Order::Tooltip)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(size);
            ui.set_max_size(size);
            paint_glass_surface(ui.painter(), rect, 16.0, pal, true);

            let header_h = 48.0;
            let header_rect = Rect::from_min_size(
                Pos2::new(rect.min.x + 20.0, rect.min.y + 10.0),
                Vec2::new(rect.width() - 40.0, header_h - 10.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(header_rect), |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(
                        RichText::new(s.menu_shortcuts())
                            .color(pal.text_primary)
                            .strong()
                            .size(15.0),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if glass_button(ui, s.btn_done(), false, "Esc", pal).clicked() {
                            state.show_hotkeys = false;
                        }
                    });
                });
            });

            let div_y = (rect.min.y + header_h + 4.0).round();
            ui.painter().line_segment(
                [Pos2::new(rect.min.x + 1.0, div_y), Pos2::new(rect.max.x - 1.0, div_y)],
                Stroke::new(1.0_f32, pal.divider),
            );

            let body_rect = Rect::from_min_max(
                Pos2::new(rect.min.x + 18.0, div_y + 10.0),
                Pos2::new(rect.max.x - 10.0, rect.max.y - 14.0),
            );
            let content_w = (body_rect.width() - 14.0).max(180.0);

            ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(content_w);
                        let mut last_cat = "";
                        for binding in HOTKEY_BINDINGS {
                            if binding.category != last_cat {
                                if !last_cat.is_empty() {
                                    ui.add_space(6.0);
                                }
                                last_cat = binding.category;
                                ui.label(
                                    RichText::new(s.hotkey_category(binding.category))
                                        .color(pal.text_muted)
                                        .strong()
                                        .size(11.0),
                                );
                            }
                            ui.horizontal_wrapped(|ui| {
                                glass_badge(ui, binding.keys, false, pal);
                                ui.label(
                                    RichText::new(s.hotkey_desc(binding.description))
                                        .color(pal.text_primary)
                                        .size(12.0),
                                );
                            });
                        }
                    });
            });
        });
}

fn draw_rename_modal(
    ctx: &egui::Context,
    state: &mut ViewerState,
    renderer: &mut GpuRenderer,
    screen: Rect,
    pal: &NeoGlassPalette,
    slide_y: f32,
) {
    let s = state.strings();
    let size = Vec2::new(380.0_f32.min((screen.width() - 28.0).max(260.0)), 144.0);
    let center = Pos2::new(screen.center().x, screen.center().y + slide_y);
    let rect = Rect::from_center_size(center, size);
    let mut commit = false;

    Area::new(Id::new("neo_glass_rename_modal"))
        .order(Order::Tooltip)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(size);
            ui.set_max_size(size);
            paint_glass_surface(ui.painter(), rect, 16.0, pal, true);

            let inner = rect.shrink2(Vec2::new(18.0, 16.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.label(
                    RichText::new(s.rename_title())
                        .color(pal.text_primary)
                        .strong()
                        .size(14.5),
                );
                ui.add_space(8.0);
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut state.rename_dialog.new_name)
                        .desired_width(f32::INFINITY),
                );
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    commit = true;
                }
                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if glass_button(ui, s.btn_done(), true, "Enter", pal).clicked() {
                        commit = true;
                    }
                    if glass_button(ui, s.btn_cancel(), false, "Esc", pal).clicked() {
                        state.rename_dialog.open = false;
                    }
                });
            });
        });

    if commit {
        state.action_commit_rename(renderer);
    }
}

/// Clean, calm Neo Glass Welcome Home Screen shown when launched without an image.
fn draw_welcome_home_screen(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
) -> (bool, Pos2) {
    let s = state.strings();
    let mut hovered = false;

    // Minimal top-right glass utility pill (Settings + Fullscreen + More)
    let pill_w = 78.0;
    let pill_h = 40.0;
    let top_rect = Rect::from_min_size(
        Pos2::new((screen.max.x - pill_w - 14.0).round(), (screen.min.y + 12.0).round()),
        Vec2::new(pill_w, pill_h),
    );
    let more_anchor = Pos2::new(top_rect.max.x, top_rect.max.y + 8.0);

    Area::new(Id::new("neo_glass_home_top_pill"))
        .order(Order::Foreground)
        .fixed_pos(top_rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(top_rect.size());
            ui.set_max_size(top_rect.size());
            paint_glass_surface(ui.painter(), top_rect, 12.0, pal, false);
            if ui.rect_contains_pointer(top_rect) {
                hovered = true;
            }
            let r1 = Rect::from_min_size(
                Pos2::new((top_rect.min.x + 6.0).round(), (top_rect.min.y + 5.0).round()),
                Vec2::splat(30.0),
            );
            let r2 = Rect::from_min_size(
                Pos2::new((top_rect.min.x + 42.0).round(), (top_rect.min.y + 5.0).round()),
                Vec2::splat(30.0),
            );
            if paint_glass_icon_at(
                ui,
                "home_full",
                r1,
                Icon::Fullscreen,
                state.fullscreen,
                s.tip_fullscreen(),
                pal,
            )
            .clicked()
            {
                state.pending_fullscreen_toggle = true;
            }
            if paint_glass_icon_at(
                ui,
                "home_more",
                r2,
                Icon::MoreHorizontal,
                state.show_more_menu,
                s.tip_more(),
                pal,
            )
            .clicked()
            {
                state.show_more_menu = !state.show_more_menu;
                state.notify_interaction();
            }
        });

    // Centered branded Neo Glass Welcome Card
    let card_w = 436.0_f32.min((screen.width() - 32.0).max(280.0));
    let card_h = 276.0_f32.min((screen.height() - 80.0).max(220.0));
    let card_rect = Rect::from_center_size(screen.center(), Vec2::new(card_w, card_h));

    Area::new(Id::new("neo_glass_welcome_card"))
        .order(Order::Foreground)
        .fixed_pos(card_rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(card_rect.size());
            ui.set_max_size(card_rect.size());
            let p = ui.painter();
            paint_glass_surface(p, card_rect, 20.0, pal, false);
            if ui.rect_contains_pointer(card_rect) {
                hovered = true;
            }

            let inner = card_rect.shrink2(Vec2::new(28.0, 26.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.vertical_centered(|ui| {
                    // Custom App Logo Tile with soft subtle ambient halo
                    if let Some(logo) = &state.logo_texture {
                        let (lr, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                        let halo = Color32::from_rgba_unmultiplied(
                            pal.accent.r(),
                            pal.accent.g(),
                            pal.accent.b(),
                            if pal.is_light { 26 } else { 36 },
                        );
                        ui.painter().circle_filled(lr.center(), 44.0, halo);
                        paint_logo_tile(ui.painter(), lr, logo, 15.0, pal);
                    }

                    ui.add_space(16.0);
                    ui.label(
                        RichText::new("Image-Viewer")
                            .color(pal.text_primary)
                            .strong()
                            .size(21.0),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(s.home_subtitle())
                            .color(pal.text_secondary)
                            .size(13.0),
                    );

                    ui.add_space(22.0);
                    // Centered primary + secondary action buttons
                    let btn_font = FontId::new(13.0, FontFamily::Proportional);
                    let open_w = ui
                        .painter()
                        .layout_no_wrap(s.btn_open_image().to_owned(), btn_font.clone(), pal.text_primary)
                        .size()
                        .x
                        + 34.0;
                    let folder_w = ui
                        .painter()
                        .layout_no_wrap(s.btn_open_folder().to_owned(), btn_font, pal.text_primary)
                        .size()
                        .x
                        + 34.0;
                    let total_row_w = open_w + 10.0 + folder_w;
                    let row_rect = Rect::from_center_size(
                        Pos2::new(ui.max_rect().center().x, ui.cursor().min.y + 18.0),
                        Vec2::new(total_row_w.min(ui.available_width()), 36.0),
                    );
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::hover());

                    let b1 = Rect::from_min_size(row_rect.min, Vec2::new(open_w.min(row_rect.width() * 0.56), 36.0));
                    let b2 = Rect::from_min_size(
                        Pos2::new(b1.max.x + 10.0, row_rect.min.y),
                        Vec2::new((row_rect.max.x - (b1.max.x + 10.0)).max(90.0), 36.0),
                    );

                    if paint_welcome_button(ui, "home_open_img", b1, s.btn_open_image(), true, pal)
                        .clicked()
                    {
                        state.action_open_file_dialog();
                    }
                    if paint_welcome_button(ui, "home_open_dir", b2, s.btn_open_folder(), false, pal)
                        .clicked()
                    {
                        state.action_open_folder_dialog();
                    }

                    ui.add_space(18.0);
                    ui.label(
                        RichText::new("PNG · JPEG · WebP · GIF · SVG · TIFF · BMP · ICO")
                            .color(pal.text_muted)
                            .size(11.0),
                    );
                });
            });
        });

    (hovered, more_anchor)
}

fn paint_welcome_button(
    ui: &mut Ui,
    id_salt: &str,
    rect: Rect,
    label: &str,
    primary: bool,
    pal: &NeoGlassPalette,
) -> egui::Response {
    let resp = ui.interact(rect, ui.make_persistent_id(id_salt), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let hov = ui
        .ctx()
        .animate_bool_responsive(ui.make_persistent_id((id_salt, "hov")), resp.hovered());
    let p = ui.painter();
    let cr = CornerRadius::same(10);

    let (fill, stroke_col, fg) = if primary {
        let base_a = (210.0 + 45.0 * hov).round() as u8;
        (
            Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), base_a),
            pal.accent,
            Color32::WHITE,
        )
    } else {
        (
            if resp.hovered() {
                pal.pill_hover
            } else {
                pal.pill_fill
            },
            if resp.hovered() {
                pal.border_hover
            } else {
                pal.border_subtle
            },
            pal.text_primary,
        )
    };

    p.rect_filled(rect, cr, fill);
    p.rect_stroke(rect, cr, Stroke::new(1.0_f32, stroke_col), StrokeKind::Inside);
    let galley = p.layout_no_wrap(label.to_owned(), FontId::new(13.0, FontFamily::Proportional), fg);
    p.galley(
        Pos2::new(
            (rect.center().x - galley.size().x * 0.5).round(),
            (rect.center().y - galley.size().y * 0.5).round(),
        ),
        galley,
        fg,
    );
    resp
}

/// Interactive direct-manipulation visual Crop Tool drawn right over the active image:
/// - Dimmed outer scrim + rule-of-thirds grid + 8 tactile corner/edge handles + live px readout
/// - Drag corners/edges to resize, drag inside to reposition, drag outside to draw a new box
/// - Sleek floating bottom Snow Shot-style toolbar with Aspect Ratios, Format, Copy, Save As, Cancel
fn draw_interactive_crop_overlay(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
    viewport_w: u32,
    viewport_h: u32,
    ppp: f32,
) {
    let s = state.strings();
    let Some(img) = state.active_image.clone() else {
        state.crop_session.active = false;
        return;
    };

    // Exact screen rect of the displayed image in egui logical points
    let (stage_off, _) = state.stage_offset_and_size(viewport_w, viewport_h, ppp);
    let (disp_w_src, disp_h_src) = if state.quarter_turns_cw % 2 == 1 {
        (img.height as f32, img.width as f32)
    } else {
        (img.width as f32, img.height as f32)
    };
    let center_x = (viewport_w as f32 * 0.5 + state.pan_px[0] + stage_off[0]) / ppp;
    let center_y = (viewport_h as f32 * 0.5 + state.pan_px[1] + stage_off[1]) / ppp;
    let disp_w = (disp_w_src * state.zoom_scale) / ppp;
    let disp_h = (disp_h_src * state.zoom_scale) / ppp;
    let img_rect = Rect::from_center_size(Pos2::new(center_x, center_y), Vec2::new(disp_w, disp_h));

    // --- 1. Fullscreen interactive crop canvas layer ---
    Area::new(Id::new("neo_glass_crop_canvas"))
        .order(Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let resp = ui.allocate_rect(screen, Sense::click_and_drag());
            let c = state.crop_session.rect;
            let crop_rect = Rect::from_min_size(
                Pos2::new(
                    img_rect.min.x + c.x * img_rect.width(),
                    img_rect.min.y + c.y * img_rect.height(),
                ),
                Vec2::new(c.w * img_rect.width(), c.h * img_rect.height()),
            );

            // Hit-test pointer for cursor feedback & drag start
            let hit_mode = |pos: Pos2| -> CropDragMode {
                let hr = 13.0_f32;
                let near = |a: Pos2, b: Pos2| (a.x - b.x).abs() <= hr && (a.y - b.y).abs() <= hr;
                if near(pos, crop_rect.left_top()) {
                    CropDragMode::ResizeNw
                } else if near(pos, crop_rect.right_top()) {
                    CropDragMode::ResizeNe
                } else if near(pos, crop_rect.left_bottom()) {
                    CropDragMode::ResizeSw
                } else if near(pos, crop_rect.right_bottom()) {
                    CropDragMode::ResizeSe
                } else if (pos.y - crop_rect.min.y).abs() <= 9.0
                    && pos.x >= crop_rect.min.x
                    && pos.x <= crop_rect.max.x
                {
                    CropDragMode::ResizeN
                } else if (pos.y - crop_rect.max.y).abs() <= 9.0
                    && pos.x >= crop_rect.min.x
                    && pos.x <= crop_rect.max.x
                {
                    CropDragMode::ResizeS
                } else if (pos.x - crop_rect.min.x).abs() <= 9.0
                    && pos.y >= crop_rect.min.y
                    && pos.y <= crop_rect.max.y
                {
                    CropDragMode::ResizeW
                } else if (pos.x - crop_rect.max.x).abs() <= 9.0
                    && pos.y >= crop_rect.min.y
                    && pos.y <= crop_rect.max.y
                {
                    CropDragMode::ResizeE
                } else if crop_rect.contains(pos) {
                    CropDragMode::Move
                } else {
                    CropDragMode::DrawNew
                }
            };

            let pos_to_uv = |pos: Pos2| -> [f32; 2] {
                [
                    ((pos.x - img_rect.min.x) / img_rect.width().max(1.0)).clamp(0.0, 1.0),
                    ((pos.y - img_rect.min.y) / img_rect.height().max(1.0)).clamp(0.0, 1.0),
                ]
            };

            // Hover cursor feedback
            if let Some(hover_pos) = resp.hover_pos() {
                let mode = state.crop_session.drag_mode.unwrap_or_else(|| hit_mode(hover_pos));
                let cursor = match mode {
                    CropDragMode::ResizeNw | CropDragMode::ResizeSe => CursorIcon::ResizeNwSe,
                    CropDragMode::ResizeNe | CropDragMode::ResizeSw => CursorIcon::ResizeNeSw,
                    CropDragMode::ResizeN | CropDragMode::ResizeS => CursorIcon::ResizeVertical,
                    CropDragMode::ResizeE | CropDragMode::ResizeW => CursorIcon::ResizeHorizontal,
                    CropDragMode::Move => {
                        if state.crop_session.drag_mode.is_some() {
                            CursorIcon::Grabbing
                        } else {
                            CursorIcon::Grab
                        }
                    }
                    CropDragMode::DrawNew => CursorIcon::Crosshair,
                };
                ctx.set_cursor_icon(cursor);
            }

            // Handle mouse drag start / update / end
            if resp.drag_started_by(egui::PointerButton::Primary)
                && let Some(pos) = resp.interact_pointer_pos()
            {
                let mode = hit_mode(pos);
                state.crop_session.drag_mode = Some(mode);
                state.crop_session.drag_start_uv = pos_to_uv(pos);
                state.crop_session.drag_start_rect = state.crop_session.rect;
            }

            if resp.dragged_by(egui::PointerButton::Primary)
                && let (Some(mode), Some(pos)) =
                    (state.crop_session.drag_mode, resp.interact_pointer_pos())
            {
                let uv = pos_to_uv(pos);
                let start_uv = state.crop_session.drag_start_uv;
                let sr = state.crop_session.drag_start_rect;
                let min_s = 0.04_f32;
                let img_aspect = disp_w_src / disp_h_src.max(1.0);
                let locked_norm_ratio = state
                    .crop_session
                    .aspect
                    .ratio()
                    .map(|r| r / img_aspect.max(0.01));

                let mut next = sr;
                match mode {
                    CropDragMode::Move => {
                        let dx = uv[0] - start_uv[0];
                        let dy = uv[1] - start_uv[1];
                        next.x = (sr.x + dx).clamp(0.0, (1.0 - sr.w).max(0.0));
                        next.y = (sr.y + dy).clamp(0.0, (1.0 - sr.h).max(0.0));
                    }
                    CropDragMode::DrawNew => {
                        let x0 = start_uv[0].min(uv[0]);
                        let y0 = start_uv[1].min(uv[1]);
                        let mut w = (uv[0] - start_uv[0]).abs().max(min_s);
                        let mut h = (uv[1] - start_uv[1]).abs().max(min_s);
                        if let Some(nr) = locked_norm_ratio {
                            h = (w / nr).clamp(min_s, 1.0 - y0);
                            w = (h * nr).min(1.0 - x0);
                        }
                        next = CropRectNorm {
                            x: x0.min(1.0 - w),
                            y: y0.min(1.0 - h),
                            w,
                            h,
                        };
                    }
                    CropDragMode::ResizeN => {
                        let bottom = sr.y + sr.h;
                        let ny = uv[1].clamp(0.0, bottom - min_s);
                        next.y = ny;
                        next.h = bottom - ny;
                    }
                    CropDragMode::ResizeS => {
                        let ny = uv[1].clamp(sr.y + min_s, 1.0);
                        next.h = ny - sr.y;
                    }
                    CropDragMode::ResizeW => {
                        let right = sr.x + sr.w;
                        let nx = uv[0].clamp(0.0, right - min_s);
                        next.x = nx;
                        next.w = right - nx;
                    }
                    CropDragMode::ResizeE => {
                        let nx = uv[0].clamp(sr.x + min_s, 1.0);
                        next.w = nx - sr.x;
                    }
                    CropDragMode::ResizeNw => {
                        let right = sr.x + sr.w;
                        let bottom = sr.y + sr.h;
                        let mut nx = uv[0].clamp(0.0, right - min_s);
                        let mut ny = uv[1].clamp(0.0, bottom - min_s);
                        let mut w = right - nx;
                        let mut h = bottom - ny;
                        if let Some(nr) = locked_norm_ratio {
                            h = (w / nr).clamp(min_s, bottom);
                            w = (h * nr).min(right);
                            nx = right - w;
                            ny = bottom - h;
                        }
                        next = CropRectNorm { x: nx, y: ny, w, h };
                    }
                    CropDragMode::ResizeNe => {
                        let bottom = sr.y + sr.h;
                        let nx = uv[0].clamp(sr.x + min_s, 1.0);
                        let mut ny = uv[1].clamp(0.0, bottom - min_s);
                        let mut w = nx - sr.x;
                        let mut h = bottom - ny;
                        if let Some(nr) = locked_norm_ratio {
                            h = (w / nr).clamp(min_s, bottom);
                            w = (h * nr).min(1.0 - sr.x);
                            ny = bottom - h;
                        }
                        next = CropRectNorm {
                            x: sr.x,
                            y: ny,
                            w,
                            h,
                        };
                    }
                    CropDragMode::ResizeSw => {
                        let right = sr.x + sr.w;
                        let mut nx = uv[0].clamp(0.0, right - min_s);
                        let ny = uv[1].clamp(sr.y + min_s, 1.0);
                        let mut w = right - nx;
                        let mut h = ny - sr.y;
                        if let Some(nr) = locked_norm_ratio {
                            h = (w / nr).clamp(min_s, 1.0 - sr.y);
                            w = (h * nr).min(right);
                            nx = right - w;
                        }
                        next = CropRectNorm {
                            x: nx,
                            y: sr.y,
                            w,
                            h,
                        };
                    }
                    CropDragMode::ResizeSe => {
                        let nx = uv[0].clamp(sr.x + min_s, 1.0);
                        let ny = uv[1].clamp(sr.y + min_s, 1.0);
                        let mut w = nx - sr.x;
                        let mut h = ny - sr.y;
                        if let Some(nr) = locked_norm_ratio {
                            h = (w / nr).clamp(min_s, 1.0 - sr.y);
                            w = (h * nr).min(1.0 - sr.x);
                        }
                        next = CropRectNorm {
                            x: sr.x,
                            y: sr.y,
                            w,
                            h,
                        };
                    }
                }
                state.crop_session.rect = next;
            }

            if resp.drag_stopped() {
                state.crop_session.drag_mode = None;
            }

            // Recompute crop rect after any drag update for zero-latency drawing
            let c = state.crop_session.rect;
            let cr = Rect::from_min_size(
                Pos2::new(
                    (img_rect.min.x + c.x * img_rect.width()).round(),
                    (img_rect.min.y + c.y * img_rect.height()).round(),
                ),
                Vec2::new(
                    (c.w * img_rect.width()).round().max(8.0),
                    (c.h * img_rect.height()).round().max(8.0),
                ),
            );

            let p = ui.painter();
            let dim = Color32::from_rgba_unmultiplied(0, 0, 0, 148);
            // 4 exterior dimming strips around the bright selected crop window
            p.rect_filled(
                Rect::from_min_max(screen.min, Pos2::new(screen.max.x, cr.min.y)),
                CornerRadius::ZERO,
                dim,
            );
            p.rect_filled(
                Rect::from_min_max(Pos2::new(screen.min.x, cr.max.y), screen.max),
                CornerRadius::ZERO,
                dim,
            );
            p.rect_filled(
                Rect::from_min_max(Pos2::new(screen.min.x, cr.min.y), Pos2::new(cr.min.x, cr.max.y)),
                CornerRadius::ZERO,
                dim,
            );
            p.rect_filled(
                Rect::from_min_max(Pos2::new(cr.max.x, cr.min.y), Pos2::new(screen.max.x, cr.max.y)),
                CornerRadius::ZERO,
                dim,
            );

            // Subtle Rule-of-Thirds guide lines inside crop frame
            let grid_stroke = Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 72));
            for i in 1..=2 {
                let t = i as f32 / 3.0;
                let gx = (cr.min.x + cr.width() * t).round();
                let gy = (cr.min.y + cr.height() * t).round();
                p.line_segment([Pos2::new(gx, cr.min.y), Pos2::new(gx, cr.max.y)], grid_stroke);
                p.line_segment([Pos2::new(cr.min.x, gy), Pos2::new(cr.max.x, gy)], grid_stroke);
            }

            // Crisp outer selection border
            p.rect_stroke(
                cr,
                CornerRadius::ZERO,
                Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 235)),
                StrokeKind::Middle,
            );

            // 4 tactile L-shaped corner handles + 4 edge mid-bars
            let corner_len = 16.0_f32.min(cr.width() * 0.28).min(cr.height() * 0.28);
            let h_stroke = Stroke::new(3.0_f32, Color32::WHITE);
            for (corner, sx, sy) in [
                (cr.left_top(), 1.0_f32, 1.0_f32),
                (cr.right_top(), -1.0, 1.0),
                (cr.left_bottom(), 1.0, -1.0),
                (cr.right_bottom(), -1.0, -1.0),
            ] {
                p.line_segment(
                    [corner, Pos2::new(corner.x + sx * corner_len, corner.y)],
                    h_stroke,
                );
                p.line_segment(
                    [corner, Pos2::new(corner.x, corner.y + sy * corner_len)],
                    h_stroke,
                );
            }
            let edge_bar = 18.0_f32;
            if cr.width() > 64.0 {
                p.line_segment(
                    [
                        Pos2::new(cr.center().x - edge_bar * 0.5, cr.min.y),
                        Pos2::new(cr.center().x + edge_bar * 0.5, cr.min.y),
                    ],
                    h_stroke,
                );
                p.line_segment(
                    [
                        Pos2::new(cr.center().x - edge_bar * 0.5, cr.max.y),
                        Pos2::new(cr.center().x + edge_bar * 0.5, cr.max.y),
                    ],
                    h_stroke,
                );
            }
            if cr.height() > 64.0 {
                p.line_segment(
                    [
                        Pos2::new(cr.min.x, cr.center().y - edge_bar * 0.5),
                        Pos2::new(cr.min.x, cr.center().y + edge_bar * 0.5),
                    ],
                    h_stroke,
                );
                p.line_segment(
                    [
                        Pos2::new(cr.max.x, cr.center().y - edge_bar * 0.5),
                        Pos2::new(cr.max.x, cr.center().y + edge_bar * 0.5),
                    ],
                    h_stroke,
                );
            }

            // Live pixel size badge hovering cleanly above (or inside top-left of) the crop box
            let px_w = (c.w * disp_w_src).round().max(1.0) as u32;
            let px_h = (c.h * disp_h_src).round().max(1.0) as u32;
            let badge_txt = format!("{px_w} × {px_h} px");
            let galley = p.layout_no_wrap(
                badge_txt,
                FontId::new(11.5, FontFamily::Monospace),
                Color32::WHITE,
            );
            let b_size = Vec2::new(galley.size().x + 16.0, 24.0);
            let b_y = if cr.min.y - b_size.y - 8.0 > screen.min.y + 56.0 {
                cr.min.y - b_size.y - 8.0
            } else {
                cr.min.y + 8.0
            };
            let b_rect = Rect::from_min_size(
                Pos2::new(
                    cr.min.x.clamp(screen.min.x + 12.0, screen.max.x - b_size.x - 12.0),
                    b_y,
                ),
                b_size,
            );
            p.rect_filled(
                b_rect,
                CornerRadius::same(7),
                Color32::from_rgba_unmultiplied(18, 20, 26, 215),
            );
            p.rect_stroke(
                b_rect,
                CornerRadius::same(7),
                Stroke::new(1.0_f32, pal.border_hairline),
                StrokeKind::Inside,
            );
            p.galley(
                Pos2::new(
                    (b_rect.center().x - galley.size().x * 0.5).round(),
                    (b_rect.center().y - galley.size().y * 0.5).round(),
                ),
                galley,
                Color32::WHITE,
            );
        });

    // --- 2. Top subtle instructional hint pill ---
    let hint_galley = ctx.fonts(|f| {
        f.layout_no_wrap(
            s.crop_hint().to_owned(),
            FontId::new(12.5, FontFamily::Proportional),
            pal.text_primary,
        )
    });
    let hint_w = (hint_galley.size().x + 32.0).min(screen.width() - 28.0);
    let hint_rect = Rect::from_min_size(
        Pos2::new((screen.center().x - hint_w * 0.5).round(), (screen.min.y + 12.0).round()),
        Vec2::new(hint_w, 36.0),
    );
    Area::new(Id::new("neo_glass_crop_hint"))
        .order(Order::Foreground)
        .fixed_pos(hint_rect.min)
        .show(ctx, |ui| {
            paint_glass_surface(ui.painter(), hint_rect, 11.0, pal, true);
            ui.painter().galley(
                Pos2::new(
                    (hint_rect.center().x - hint_galley.size().x * 0.5).round(),
                    (hint_rect.center().y - hint_galley.size().y * 0.5).round(),
                ),
                hint_galley,
                pal.text_primary,
            );
        });

    // --- 3. Responsive Bottom Floating Crop Control Bar (1-row on wide, 2-row on narrow) ---
    let fmt_lbl = match state.crop_session.format {
        ExportFormat::Png => "PNG",
        ExportFormat::Jpeg => "JPG",
        ExportFormat::WebP => "WebP",
    };
    let left_labels = [s.crop_free(), "1:1", "16:9", "4:3", "3:2", s.crop_reset()];
    let right_labels = [fmt_lbl, s.btn_cancel(), s.crop_copy(), s.crop_save_as()];
    let measure_row = |labels: &[&str]| -> f32 {
        ctx.fonts(|fonts| {
            let sum: f32 = labels
                .iter()
                .map(|l| {
                    fonts
                        .layout_no_wrap(
                            (*l).to_owned(),
                            FontId::new(12.0, FontFamily::Proportional),
                            Color32::WHITE,
                        )
                        .size()
                        .x
                        + 18.0
                })
                .sum();
            sum + (labels.len().saturating_sub(1) as f32) * 5.0
        })
    };
    let left_w = measure_row(&left_labels);
    let right_w = measure_row(&right_labels);
    let max_bar_w = (screen.width() - 24.0).max(280.0);
    let single_row_w = (left_w + right_w + 26.0 + 20.0).ceil();
    let two_rows = single_row_w > max_bar_w;
    let bar_w = if two_rows {
        (left_w.max(right_w) + 24.0).ceil().min(max_bar_w)
    } else {
        single_row_w
    };
    let bar_h = if two_rows { 82.0 } else { 44.0 };
    let bar_rect = Rect::from_min_size(
        Pos2::new(
            (screen.center().x - bar_w * 0.5).round(),
            (screen.max.y - bar_h - 14.0).round(),
        ),
        Vec2::new(bar_w, bar_h),
    );
    Area::new(Id::new("neo_glass_crop_bar"))
        .order(Order::Foreground)
        .fixed_pos(bar_rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(bar_rect.size());
            ui.set_max_size(bar_rect.size());
            paint_glass_surface(ui.painter(), bar_rect, 13.0, pal, true);

            let inner = bar_rect.shrink2(Vec2::new(10.0, 7.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                let aspects = [
                    (s.crop_free(), CropAspect::Free),
                    ("1:1", CropAspect::Square1x1),
                    ("16:9", CropAspect::Wide16x9),
                    ("4:3", CropAspect::Classic4x3),
                    ("3:2", CropAspect::Photo3x2),
                ];

                if two_rows {
                    ui.vertical_centered(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(5.0, 6.0);
                        ui.horizontal(|ui| {
                            for (lbl, asp) in aspects {
                                if glass_button(ui, lbl, state.crop_session.aspect == asp, lbl, pal)
                                    .clicked()
                                {
                                    state.apply_crop_aspect(asp);
                                }
                            }
                            if glass_button(ui, s.crop_reset(), false, s.crop_reset(), pal)
                                .clicked()
                            {
                                state.crop_session.aspect = CropAspect::Free;
                                state.crop_session.rect = CropRectNorm::default();
                            }
                        });
                        ui.horizontal(|ui| {
                            if glass_button(ui, fmt_lbl, false, "Format", pal).clicked() {
                                state.crop_session.format = match state.crop_session.format {
                                    ExportFormat::Png => ExportFormat::Jpeg,
                                    ExportFormat::Jpeg => ExportFormat::WebP,
                                    ExportFormat::WebP => ExportFormat::Png,
                                };
                            }
                            if glass_button(ui, s.btn_cancel(), false, "Esc", pal).clicked() {
                                state.action_exit_crop_mode();
                            }
                            if glass_button(ui, s.crop_copy(), false, "Ctrl+C", pal).clicked() {
                                state.action_copy_cropped();
                            }
                            if glass_button(ui, s.crop_save_as(), true, "Enter", pal).clicked() {
                                state.action_save_cropped_dialog();
                            }
                        });
                    });
                } else {
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        for (lbl, asp) in aspects {
                            if glass_button(ui, lbl, state.crop_session.aspect == asp, lbl, pal)
                                .clicked()
                            {
                                state.apply_crop_aspect(asp);
                            }
                        }
                        if glass_button(ui, s.crop_reset(), false, s.crop_reset(), pal).clicked() {
                            state.crop_session.aspect = CropAspect::Free;
                            state.crop_session.rect = CropRectNorm::default();
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            if glass_button(ui, s.crop_save_as(), true, "Enter", pal).clicked() {
                                state.action_save_cropped_dialog();
                            }
                            if glass_button(ui, s.crop_copy(), false, "Ctrl+C", pal).clicked() {
                                state.action_copy_cropped();
                            }
                            if glass_button(ui, s.btn_cancel(), false, "Esc", pal).clicked() {
                                state.action_exit_crop_mode();
                            }
                            if glass_button(ui, fmt_lbl, false, "Format", pal).clicked() {
                                state.crop_session.format = match state.crop_session.format {
                                    ExportFormat::Png => ExportFormat::Jpeg,
                                    ExportFormat::Jpeg => ExportFormat::WebP,
                                    ExportFormat::WebP => ExportFormat::Png,
                                };
                            }
                        });
                    });
                }
            });
        });
}

/// Smoothly fading & gliding toast notification banner.
fn draw_toast(ctx: &egui::Context, state: &ViewerState, screen: Rect) {
    let Some(toast) = &state.toast else {
        return;
    };
    let elapsed = toast.created_at.elapsed().as_secs_f32();
    let total = toast.duration.as_secs_f32().max(0.5);
    let fade_in = (elapsed / 0.16).clamp(0.0, 1.0);
    let fade_out = ((total - elapsed) / 0.25).clamp(0.0, 1.0);
    let alpha = if state.reduced_motion {
        1.0
    } else {
        fade_in.min(fade_out)
    };
    if alpha <= 0.01 {
        return;
    }

    let pal = NeoGlassPalette::resolve(state.is_light_theme(), state.settings.glass_opacity, alpha);
    let slide_y = ((1.0 - fade_in) * -8.0).round();

    let h = if toast.undo_hint.is_some() { 50.0 } else { 36.0 };
    let text_w = ctx.fonts(|fonts| {
        fonts
            .layout_no_wrap(
                toast.text.clone(),
                FontId::new(12.0, FontFamily::Proportional),
                pal.text_primary,
            )
            .size()
            .x
    });
    let w = (text_w + 42.0).clamp(180.0, (screen.width() - 32.0).max(180.0));
    let rect = Rect::from_min_size(
        Pos2::new(
            (screen.center().x - w * 0.5).round(),
            (screen.min.y + 62.0 + slide_y).round(),
        ),
        Vec2::new(w, h),
    );

    Area::new(Id::new("neo_glass_toast"))
        .order(Order::Tooltip)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            paint_glass_surface(ui.painter(), rect, 12.0, &pal, true);
            let inner = rect.shrink2(Vec2::new(14.0, 6.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(&toast.text)
                            .color(if toast.is_error {
                                pal.danger
                            } else {
                                pal.text_primary
                            })
                            .strong()
                            .size(12.0),
                    );
                    if let Some(hint) = &toast.undo_hint {
                        ui.label(RichText::new(hint).color(pal.accent).size(11.0));
                    }
                });
            });
        });
}

fn handle_keyboard_shortcuts(
    ctx: &egui::Context,
    state: &mut ViewerState,
    renderer: &mut GpuRenderer,
    viewport_w: u32,
    viewport_h: u32,
    ppp: f32,
) {
    let (_, stage_size) = state.stage_offset_and_size(viewport_w, viewport_h, ppp);

    ctx.input(|i| {
        if i.key_pressed(egui::Key::Escape) {
            if state.crop_session.active {
                state.action_exit_crop_mode();
            } else if state.show_settings
                || state.show_hotkeys
                || state.show_more_menu
                || state.context_menu_pos.is_some()
                || state.rename_dialog.open
            {
                state.show_settings = false;
                state.show_hotkeys = false;
                state.show_more_menu = false;
                state.context_menu_pos = None;
                state.rename_dialog.open = false;
            } else if state.fullscreen {
                state.pending_fullscreen_toggle = true;
            }
            return;
        }

        if state.crop_session.active {
            if i.key_pressed(egui::Key::Enter) {
                state.action_save_cropped_dialog();
            } else if i.key_pressed(egui::Key::C) && i.modifiers.ctrl {
                state.action_copy_cropped();
            }
            return;
        }

        if i.key_pressed(egui::Key::ArrowRight) {
            state.navigate_delta(1);
        } else if i.key_pressed(egui::Key::ArrowLeft) {
            state.navigate_delta(-1);
        } else if i.key_pressed(egui::Key::Home) {
            state.select_index(0);
        } else if i.key_pressed(egui::Key::End) && !state.entries.is_empty() {
            state.select_index(state.entries.len() - 1);
        } else if i.key_pressed(egui::Key::R) && !i.modifiers.ctrl {
            state.navigate_random();
        } else if i.key_pressed(egui::Key::Num0) {
            state.set_zoom_mode(ZoomMode::Fit, stage_size);
        } else if i.key_pressed(egui::Key::Num1) {
            state.set_zoom_mode(ZoomMode::ActualPixels, stage_size);
        } else if i.key_pressed(egui::Key::Num2) {
            state.set_zoom_mode(ZoomMode::Fill, stage_size);
        } else if i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals) {
            state.zoom_toward(1.14, [0.0, 0.0]);
        } else if i.key_pressed(egui::Key::Minus) {
            state.zoom_toward(1.0 / 1.14, [0.0, 0.0]);
        } else if i.key_pressed(egui::Key::OpenBracket) {
            state.rotate_ccw();
        } else if i.key_pressed(egui::Key::CloseBracket) {
            state.rotate_cw();
        } else if i.key_pressed(egui::Key::H) {
            state.toggle_flip_h();
        } else if i.key_pressed(egui::Key::V) && !i.modifiers.ctrl {
            state.toggle_flip_v();
        } else if i.key_pressed(egui::Key::I) {
            state.settings.show_inspector = !state.settings.show_inspector;
            state.save_settings();
        } else if i.key_pressed(egui::Key::B) {
            state.settings.show_filmstrip = !state.settings.show_filmstrip;
            state.save_settings();
        } else if i.key_pressed(egui::Key::T) && !i.modifiers.ctrl {
            let next = state.settings.transparency_backdrop.next();
            state.settings.transparency_backdrop = next;
            state.save_settings();
            let msg = state.strings().toast_backdrop_changed(next);
            state.show_toast(msg, false, None);
        } else if i.key_pressed(egui::Key::S) || i.key_pressed(egui::Key::Comma) {
            state.show_more_menu = false;
            state.show_settings = !state.show_settings;
            state.notify_interaction();
        } else if i.key_pressed(egui::Key::Questionmark)
            || i.key_pressed(egui::Key::Slash)
            || i.key_pressed(egui::Key::F1)
        {
            state.show_more_menu = false;
            state.show_hotkeys = !state.show_hotkeys;
            state.notify_interaction();
        } else if i.key_pressed(egui::Key::F) || i.key_pressed(egui::Key::F11) {
            state.pending_fullscreen_toggle = true;
        } else if i.key_pressed(egui::Key::Space) {
            state.anim_paused = !state.anim_paused;
            state.notify_interaction();
        } else if i.key_pressed(egui::Key::O) && i.modifiers.ctrl && i.modifiers.shift {
            state.action_open_folder_dialog();
        } else if i.key_pressed(egui::Key::O) {
            state.action_open_file_dialog();
        } else if i.key_pressed(egui::Key::C) && i.modifiers.ctrl && i.modifiers.shift {
            state.action_copy_path();
        } else if i.key_pressed(egui::Key::C) && i.modifiers.ctrl {
            state.action_copy_image();
        } else if i.key_pressed(egui::Key::E) && i.modifiers.ctrl {
            state.action_reveal_in_explorer();
        } else if i.key_pressed(egui::Key::E) && !i.modifiers.ctrl {
            state.action_enter_crop_mode(stage_size);
        } else if i.key_pressed(egui::Key::F2) {
            state.action_open_rename();
        } else if i.key_pressed(egui::Key::Delete) {
            state.action_delete_to_recycle_bin(renderer);
        }
    });
}

fn inspector_card_title(ui: &mut Ui, title: &str, pal: &NeoGlassPalette) {
    ui.label(
        RichText::new(title)
            .color(pal.text_secondary)
            .strong()
            .size(11.5),
    );
    ui.add_space(3.0);
}

fn inspector_row(
    ui: &mut Ui,
    key: &str,
    value: &str,
    tooltip: Option<&str>,
    pal: &NeoGlassPalette,
) {
    let avail_w = ui.available_width().max(120.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, 19.0), Sense::hover());
    let p = ui.painter();
    let font = FontId::new(11.5, FontFamily::Proportional);

    let key_galley = p.layout_no_wrap(key.to_owned(), font.clone(), pal.text_muted);
    let key_w = key_galley.size().x;
    p.galley(
        Pos2::new(rect.min.x, (rect.center().y - key_galley.size().y * 0.5).round()),
        key_galley,
        pal.text_muted,
    );

    let val_clip = Rect::from_min_max(
        Pos2::new((rect.min.x + key_w + 10.0).min(rect.max.x - 24.0), rect.min.y),
        rect.max,
    );
    let max_chars = ((val_clip.width() / 6.3).floor() as usize).clamp(10, 32);
    let display = truncate_middle(value, max_chars);
    let val_galley = p.layout_no_wrap(display.clone(), font, pal.text_primary);
    let val_x = (rect.max.x - val_galley.size().x).max(val_clip.min.x).round();
    p.with_clip_rect(val_clip).galley(
        Pos2::new(val_x, (rect.center().y - val_galley.size().y * 0.5).round()),
        val_galley,
        pal.text_primary,
    );

    if let Some(tip) = tooltip {
        if !tip.is_empty() && (display != value || tip != value) {
            resp.on_hover_text(tip);
        }
    } else if display != value {
        resp.on_hover_text(value);
    }
}

/// Interactive horizontal row of dominant color swatches inside the Inspector.
/// Clicking any swatch copies its `#HEX` color code directly to the clipboard.
fn draw_color_palette_swatches(
    ui: &mut Ui,
    colors: &[[u8; 3]],
    hint: &str,
    pal: &NeoGlassPalette,
) -> Option<[u8; 3]> {
    let avail_w = ui.available_width().max(120.0);
    let count = colors.len().min(5);
    if count == 0 {
        return None;
    }
    let gap = 6.0_f32;
    let swatch_h = 22.0_f32;
    let swatch_w = ((avail_w - gap * (count as f32 - 1.0)) / count as f32).max(24.0);
    let (group_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, swatch_h), Sense::hover());

    let mut clicked = None;
    for (i, &rgb) in colors.iter().take(count).enumerate() {
        let x = group_rect.min.x + (i as f32) * (swatch_w + gap);
        let rect = Rect::from_min_size(Pos2::new(x.round(), group_rect.min.y), Vec2::new(swatch_w.floor(), swatch_h));
        let resp = ui.interact(rect, ui.make_persistent_id(("pal_sw", i)), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        let cr = CornerRadius::same(6);
        let p = ui.painter();
        p.rect_filled(rect, cr, col);
        p.rect_stroke(
            rect,
            cr,
            Stroke::new(
                if resp.hovered() { 1.4_f32 } else { 1.0_f32 },
                if resp.hovered() { pal.accent } else { pal.border_subtle },
            ),
            StrokeKind::Inside,
        );
        let hex = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
        if resp.clicked() {
            clicked = Some(rgb);
        }
        resp.on_hover_text(format!("{hex} · {hint}"));
    }
    clicked
}

fn friendly_backend_name(raw: &str) -> &str {
    match raw {
        "Dx12" => "DirectX 12",
        "Vulkan" => "Vulkan",
        "Metal" => "Metal",
        "Gl" => "OpenGL",
        other => other,
    }
}

fn format_aspect_ratio(w: u32, h: u32) -> String {
    if w == 0 || h == 0 {
        return "—".to_owned();
    }
    let mut a = w;
    let mut b = h;
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    let rw = w / a.max(1);
    let rh = h / a.max(1);
    if rw <= 21 && rh <= 21 {
        format!("{rw}:{rh}")
    } else {
        let ratio = w as f64 / h as f64;
        format!("{ratio:.2}:1")
    }
}

/// Converts a Unix timestamp (UTC seconds) to `YYYY-MM-DD HH:MM` with zero external crates.
fn format_unix_timestamp(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;

    // Howard Hinnant's civil-from-days algorithm
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };

    format!("{year:04}-{m:02}-{d:02} {hour:02}:{minute:02}")
}

fn aspect_cover_uv(tex_size: Vec2, target_size: Vec2) -> Rect {
    let tex_aspect = tex_size.x / tex_size.y.max(1.0);
    let dst_aspect = target_size.x / target_size.y.max(1.0);
    if tex_aspect > dst_aspect {
        let keep = dst_aspect / tex_aspect;
        let pad = (1.0 - keep) * 0.5;
        Rect::from_min_max(Pos2::new(pad, 0.0), Pos2::new(1.0 - pad, 1.0))
    } else {
        let keep = tex_aspect / dst_aspect;
        let pad = (1.0 - keep) * 0.5;
        Rect::from_min_max(Pos2::new(0.0, pad), Pos2::new(1.0, 1.0 - pad))
    }
}

fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

fn truncate_middle(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars || max_chars < 6 {
        return s.to_owned();
    }
    let keep = (max_chars - 1) / 2;
    let head: String = chars[..keep].iter().collect();
    let tail: String = chars[chars.len() - (max_chars - 1 - keep)..].iter().collect();
    format!("{head}…{tail}")
}
