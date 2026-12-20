use egui::{
    Align, Align2, Area, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Id, Layout, Order,
    Pos2, Rect, RichText, ScrollArea, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
    epaint::RectShape, scroll_area::ScrollBarVisibility,
};
use viewer_core::{
    CURRENT_VERSION, CropRectNorm, DominantColor, ExportFormat, HistogramData, InspectorConfig,
    Language, SamplingFilter, ThemeMode, TransparencyBackdrop, WheelBehavior,
};
use viewer_render::GpuRenderer;

use crate::hotkeys::HOTKEY_BINDINGS;
use crate::icons::{Icon, paint_icon};
use crate::state::{
    CropAspect, CropDragMode, HistogramChannel, SampleRadius, UpdateStatus, ViewerState, ZoomMode,
};
use crate::theme::{
    NeoGlassPalette, configure_egui_style, glass_badge, glass_button, glass_collapsible_card,
    glass_menu_row, glass_pill_wrap, glass_section_card, glass_slider_f32, glass_slider_usize,
    menu_divider, paint_glass_chip_at, paint_glass_icon_at, paint_glass_surface, paint_logo_tile,
    paint_toolbar_divider_at,
};
use crate::tools_ui::{
    draw_annotation_overlay, draw_color_grade_drawer, draw_compare_overlay,
    draw_grid_gallery_overlay, draw_resize_export_modal, draw_slideshow_pill,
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
        let (home_hov, anchor) = draw_welcome_home_screen(ctx, state, renderer, screen, &pal);
        hud_hovered |= home_hov;
        more_anchor = anchor;
    } else if state.crop_session.active {
        // Direct-manipulation interactive on-canvas Crop Mode
        draw_interactive_crop_overlay(ctx, state, screen, &pal, viewport_w, viewport_h, ppp);
        hud_hovered = true;
    } else if state.annotate.active {
        // Direct-manipulation Screenshot Annotations & Privacy Blur Mode
        draw_annotation_overlay(ctx, state, screen, &pal, viewport_w, viewport_h, ppp);
        hud_hovered = true;
    } else {
        // 1. Canvas interaction area (pan with grab cursor, double-click zoom, right-click menu, wheel)
        handle_canvas_gestures(ctx, state, screen, viewport_w, viewport_h, ppp);

        // 2. Floating Neo Glass HUD layers
        if state.hud_alpha > 0.02 {
            let (top_hovered, anchor, dismiss_clip) =
                draw_top_floating_bars(ctx, state, screen, &pal, viewport_w, viewport_h, ppp);
            if top_hovered {
                hud_hovered = true;
            }
            more_anchor = anchor;
            if dismiss_clip {
                state.dismiss_clipboard_image(renderer);
            }

            if !state.compare.active && draw_edge_nav_arrows(ctx, state, screen, &pal) {
                hud_hovered = true;
            }

            if (state.inspector_anim > 0.01
                && draw_inspector_drawer(ctx, state, renderer, screen))
                || (!state.settings.show_inspector
                    && state.inspector_anim <= 0.05
                    && draw_inspector_restore_tab(ctx, state, screen, &pal))
            {
                hud_hovered = true;
            }

            if state.adjust_anim > 0.01 && draw_color_grade_drawer(ctx, state, screen, &pal) {
                hud_hovered = true;
            }

            if state.compare.active && draw_compare_overlay(ctx, state, screen, &pal) {
                hud_hovered = true;
            }

            if state.slideshow_active && draw_slideshow_pill(ctx, state, screen, &pal) {
                hud_hovered = true;
            }

            if state.always_on_top {
                let pin_r = Rect::from_min_size(
                    Pos2::new(
                        (screen.max.x - if state.slideshow_active { 262.0 } else { 44.0 }).round(),
                        (screen.min.y + 15.0).round(),
                    ),
                    Vec2::splat(34.0),
                );
                Area::new(Id::new("neo_glass_always_on_top_badge"))
                    .order(Order::Foreground)
                    .fixed_pos(pin_r.min)
                    .show(ctx, |ui| {
                        let (r, resp) = ui.allocate_exact_size(pin_r.size(), Sense::click());
                        paint_glass_surface(ui.painter(), r, 10.0, &pal, true);
                        paint_icon(
                            ui.painter(),
                            Rect::from_center_size(r.center(), Vec2::splat(15.0)),
                            Icon::Pin,
                            pal.accent,
                        );
                        if resp.hovered() {
                            hud_hovered = true;
                            ctx.set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if resp.clicked() {
                            state.action_toggle_always_on_top();
                        }
                        resp.on_hover_text(state.strings().menu_always_on_top());
                    });
            }

            if state.filmstrip_anim > 0.01 && draw_filmstrip(ctx, state, screen) {
                hud_hovered = true;
            }

            if draw_animation_pill(ctx, state, renderer, screen, &pal) {
                hud_hovered = true;
            }

            if draw_transparency_pill(ctx, state, screen, &pal) {
                hud_hovered = true;
            }
        }

        if state.eyedropper_active {
            draw_eyedropper_canvas_loupe(ctx, state, screen, &pal);
        }
    }

    // 3. Smoothly animated Popover & Context menus
    if state.more_menu_anim > 0.01 {
        draw_more_popover(ctx, state, renderer, screen, more_anchor, viewport_w, viewport_h, ppp);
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

    // 5. Smoothly animated Modals & Full-Folder Grid Gallery
    let any_modal = state.show_settings
        || state.show_hotkeys
        || state.rename_dialog.open
        || state.resize_dialog.open
        || state.grid_view_open;
    if any_modal && state.modal_anim > 0.01 {
        let modal_pal = NeoGlassPalette::resolve(
            state.is_light_theme(),
            state.settings.glass_opacity,
            state.modal_anim,
        );
        draw_modal_scrim(ctx, state, screen, &modal_pal, state.modal_anim);
        let slide_y = ((1.0 - state.modal_anim) * -8.0).round();
        if state.grid_view_open {
            draw_grid_gallery_overlay(ctx, state, screen, &modal_pal);
        }
        if state.show_settings {
            draw_settings_modal(ctx, state, screen, &modal_pal, slide_y);
        }
        if state.show_hotkeys {
            draw_hotkeys_modal(ctx, state, screen, &modal_pal, slide_y);
        }
        if state.rename_dialog.open {
            draw_rename_modal(ctx, state, renderer, screen, &modal_pal, slide_y);
        }
        if state.resize_dialog.open {
            draw_resize_export_modal(ctx, state, screen, &modal_pal, slide_y);
        }
        hud_hovered = true;
    }

    // 6. Floating Neo Glass Update Banner (shown only when a newer version is available/installing)
    if !any_modal && draw_update_banner(ctx, state, screen, &pal) {
        hud_hovered = true;
    }

    // 7. Transient Floating Zoom HUD Pill + Animated Toast notification banner
    draw_zoom_hud_pill(ctx, state, screen);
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
    let modal_open = state.show_settings
        || state.show_hotkeys
        || state.rename_dialog.open
        || state.resize_dialog.open
        || state.grid_view_open;
    if modal_open {
        return;
    }

    Area::new(Id::new("canvas_gesture_stage"))
        .order(Order::Background)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let resp = ui.allocate_rect(screen, Sense::click_and_drag());

            if state.eyedropper_active {
                if resp.hovered() {
                    ctx.set_cursor_icon(CursorIcon::Crosshair);
                    state.update_hovered_pixel(ctx.pointer_hover_pos(), viewport_w, viewport_h, ppp);
                } else {
                    state.loupe_patch = None;
                }
                if resp.clicked_by(egui::PointerButton::Primary) {
                    state.update_hovered_pixel(
                        resp.interact_pointer_pos().or_else(|| ctx.pointer_hover_pos()),
                        viewport_w,
                        viewport_h,
                        ppp,
                    );
                    if let Some(hp) = state.hovered_pixel {
                        state.pin_pixel(hp, true);
                    }
                }
                if resp.secondary_clicked() {
                    state.eyedropper_active = false;
                    state.loupe_patch = None;
                    state.notify_interaction();
                }
            } else {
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
            }

            if resp.hovered() {
                if !state.eyedropper_active {
                    state.update_hovered_pixel(ctx.pointer_hover_pos(), viewport_w, viewport_h, ppp);
                }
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
) -> (bool, Pos2, bool) {
    let s = state.strings();
    let mut hovered = false;
    let mut dismiss_clipboard = false;
    let top_y = (screen.min.y + 12.0).round();
    let bar_h = 44.0;

    // Exact mathematical slot widths inside the floating Action Capsule (symmetric 6px left/right!)
    let pad_x = 6.0_f32;
    let pad_y = 5.0_f32;
    let btn_w = 34.0_f32;
    let chip_w = 50.0_f32;
    let div_w = 12.0_f32;
    let gap = 3.0_f32;
    // 10 buttons + 1 chip + 2 dividers = 13 slots -> 12 gaps
    let slots_total = 10.0 * btn_w + chip_w + 2.0 * div_w + 12.0 * gap;
    let toolbar_w = (slots_total + pad_x * 2.0).round(); // 462.0 exact symmetric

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

        // One-click Neo Glass dismiss `×` button beside `Clipboard_N.png` so pasted images
        // can always be removed instantly with the mouse (in addition to Del / Esc / Ctrl+W).
        if state.active_is_clipboard() && left_rect.max.x + 48.0 < toolbar_rect.min.x {
            let close_rect = Rect::from_min_size(
                Pos2::new((left_rect.max.x + 8.0).round(), top_y),
                Vec2::new(bar_h, bar_h),
            );
            Area::new(Id::new("neo_glass_clip_dismiss_pill"))
                .order(Order::Foreground)
                .fixed_pos(close_rect.min)
                .show(ctx, |ui| {
                    let (r, resp) = ui.allocate_exact_size(close_rect.size(), Sense::click());
                    paint_glass_surface(ui.painter(), r, 12.0, pal, resp.hovered());
                    if resp.hovered() {
                        hovered = true;
                        ctx.set_cursor_icon(CursorIcon::PointingHand);
                    }
                    let c = r.center();
                    let d = 5.0_f32;
                    let col = if resp.hovered() {
                        pal.danger
                    } else {
                        pal.icon_default
                    };
                    let st = Stroke::new(1.5_f32, col);
                    ui.painter()
                        .line_segment([Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)], st);
                    ui.painter()
                        .line_segment([Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)], st);
                    if resp.clicked() {
                        dismiss_clipboard = true;
                    }
                    resp.on_hover_text(format!("{} (Del / Esc)", s.menu_remove_clipboard()));
                });
        }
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
                let r = Rect::from_min_size(Pos2::new(cur_x.round(), y.round()), Vec2::new(w, 34.0));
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

    // --- 3. Compact Floating Undo / Redo Capsule (appears cleanly beside toolbar only when edits exist) ---
    let can_undo = state.can_undo();
    let can_redo = state.can_redo();
    let hist_w = (pad_x * 2.0 + btn_w * 2.0 + gap).round(); // 74px
    let hist_x = (toolbar_rect.max.x + 8.0).round();
    if (can_undo || can_redo) && hist_x + hist_w <= screen.max.x - 52.0 {
        let hist_rect = Rect::from_min_size(Pos2::new(hist_x, top_y), Vec2::new(hist_w, bar_h));
        Area::new(Id::new("neo_glass_history_pill"))
            .order(Order::Foreground)
            .fixed_pos(hist_rect.min)
            .show(ctx, |ui| {
                ui.set_min_size(hist_rect.size());
                ui.set_max_size(hist_rect.size());
                paint_glass_surface(ui.painter(), hist_rect, 12.0, pal, false);
                if ui.rect_contains_pointer(hist_rect) {
                    hovered = true;
                }
                let hy = hist_rect.min.y + pad_y;
                let undo_r = Rect::from_min_size(
                    Pos2::new((hist_rect.min.x + pad_x).round(), hy.round()),
                    Vec2::new(btn_w, 34.0),
                );
                let redo_r = Rect::from_min_size(
                    Pos2::new((undo_r.max.x + gap).round(), hy.round()),
                    Vec2::new(btn_w, 34.0),
                );

                if can_undo {
                    if paint_glass_icon_at(
                        ui,
                        "tb_undo",
                        undo_r,
                        Icon::Undo,
                        false,
                        s.tip_undo(),
                        pal,
                    )
                    .clicked()
                    {
                        state.action_undo();
                    }
                } else {
                    paint_icon(
                        ui.painter(),
                        Rect::from_center_size(undo_r.center(), Vec2::splat(18.0)),
                        Icon::Undo,
                        pal.text_muted.gamma_multiply(0.45),
                    );
                }

                if can_redo {
                    if paint_glass_icon_at(
                        ui,
                        "tb_redo",
                        redo_r,
                        Icon::Redo,
                        false,
                        s.tip_redo(),
                        pal,
                    )
                    .clicked()
                    {
                        state.action_redo();
                    }
                } else {
                    paint_icon(
                        ui.painter(),
                        Rect::from_center_size(redo_r.center(), Vec2::splat(18.0)),
                        Icon::Redo,
                        pal.text_muted.gamma_multiply(0.45),
                    );
                }
            });
    }

    (hovered, more_anchor, dismiss_clipboard)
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
#[allow(clippy::too_many_arguments)]
fn draw_more_popover(
    ctx: &egui::Context,
    state: &mut ViewerState,
    renderer: &mut GpuRenderer,
    screen: Rect,
    anchor_top_right: Pos2,
    viewport_w: u32,
    viewport_h: u32,
    ppp: f32,
) {
    let s = state.strings();
    let anim = state.more_menu_anim;
    let pal = NeoGlassPalette::resolve(
        state.is_light_theme(),
        state.settings.glass_opacity,
        anim,
    );

    let has_img = state.has_image();
    let is_clip = state.active_is_clipboard();
    let size = if has_img && is_clip {
        let rows: [(&str, &str); 14] = [
            (s.menu_open(), "O"),
            (s.menu_open_folder(), "Ctrl+Shift+O"),
            (s.menu_paste(), "Ctrl+V"),
            (s.menu_save_as(), "Ctrl+S"),
            (s.menu_color_grade(), "A"),
            (s.menu_annotate(), "D"),
            (s.menu_resize_convert(), "Ctrl+Shift+S"),
            (s.menu_rotate_ccw(), "["),
            (s.menu_flip_h(), "H"),
            (s.menu_flip_v(), "V"),
            (s.menu_remove_clipboard(), "Del / Esc"),
            (s.menu_settings(), "S"),
            (s.menu_check_updates(), ""),
            (s.menu_shortcuts(), "?"),
        ];
        measure_menu_size(ctx, &rows, 3, screen)
    } else if has_img {
        let rows: [(&str, &str); 22] = [
            (s.menu_open(), "O"),
            (s.menu_open_folder(), "Ctrl+Shift+O"),
            (s.menu_paste(), "Ctrl+V"),
            (s.menu_close_image(), "Ctrl+W"),
            (s.menu_grid_view(), "G"),
            (s.menu_compare(), "M"),
            (s.menu_slideshow(), "F5"),
            (s.menu_always_on_top(), "Ctrl+T"),
            (s.menu_color_grade(), "A"),
            (s.menu_annotate(), "D"),
            (s.menu_resize_convert(), "Ctrl+Shift+S"),
            (s.menu_favorite(), "P"),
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
        measure_menu_size(ctx, &rows, 4, screen)
    } else {
        let rows: [(&str, &str); 7] = [
            (s.menu_open(), "O"),
            (s.menu_open_folder(), "Ctrl+Shift+O"),
            (s.menu_paste(), "Ctrl+V"),
            (s.menu_always_on_top(), "Ctrl+T"),
            (s.menu_settings(), "S"),
            (s.menu_check_updates(), ""),
            (s.menu_shortcuts(), "?"),
        ];
        measure_menu_size(ctx, &rows, 2, screen)
    };

    let slide_y = ((1.0 - anim) * -7.0).round();
    let min_x = (anchor_top_right.x - size.x).clamp(screen.min.x + 12.0, screen.max.x - size.x - 12.0);
    let min_y = (anchor_top_right.y + slide_y).clamp(screen.min.y + 12.0, screen.max.y - size.y - 12.0);
    let rect = Rect::from_min_size(Pos2::new(min_x.round(), min_y.round()), size);
    let (_, stage_size) = state.stage_offset_and_size(viewport_w, viewport_h, ppp);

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
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;

                        if glass_menu_row(ui, s.menu_open(), "O", false, &pal).clicked() {
                            close = true;
                            state.action_open_file_dialog();
                        }
                        if glass_menu_row(ui, s.menu_open_folder(), "Ctrl+Shift+O", false, &pal).clicked() {
                            close = true;
                            state.action_open_folder_dialog();
                        }
                        if glass_menu_row(ui, s.menu_paste(), "Ctrl+V", false, &pal).clicked() {
                            close = true;
                            state.action_paste_from_clipboard(renderer);
                        }

                        if has_img && is_clip {
                            if glass_menu_row(ui, s.menu_save_as(), "Ctrl+S", false, &pal).clicked() {
                                close = true;
                                state.action_save_graded_copy();
                            }

                            menu_divider(ui, &pal);

                            if glass_menu_row(ui, s.menu_color_grade(), "A", false, &pal).clicked() {
                                close = true;
                                state.show_adjust_panel = !state.show_adjust_panel;
                            }
                            if glass_menu_row(ui, s.menu_annotate(), "D", false, &pal).clicked() {
                                close = true;
                                state.action_enter_annotate_mode(stage_size);
                            }
                            if glass_menu_row(ui, s.menu_resize_convert(), "Ctrl+Shift+S", false, &pal).clicked() {
                                close = true;
                                state.action_open_resize_dialog();
                            }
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

                            menu_divider(ui, &pal);

                            if glass_menu_row(ui, s.menu_remove_clipboard(), "Del / Esc", true, &pal).clicked() {
                                close = true;
                                state.dismiss_clipboard_image(renderer);
                            }
                        } else if has_img {
                            if glass_menu_row(ui, s.menu_close_image(), "Ctrl+W", false, &pal).clicked() {
                                close = true;
                                state.action_close_image(renderer);
                            }

                            menu_divider(ui, &pal);

                            if glass_menu_row(ui, s.menu_grid_view(), "G", false, &pal).clicked() {
                                close = true;
                                state.grid_view_open = !state.grid_view_open;
                            }
                            if glass_menu_row(ui, s.menu_compare(), "M", false, &pal).clicked() {
                                close = true;
                                state.action_toggle_compare();
                            }
                            if glass_menu_row(ui, s.menu_slideshow(), "F5", false, &pal).clicked() {
                                close = true;
                                state.action_toggle_slideshow();
                            }
                            if glass_menu_row(ui, s.menu_always_on_top(), "Ctrl+T", false, &pal).clicked() {
                                close = true;
                                state.action_toggle_always_on_top();
                            }

                            menu_divider(ui, &pal);

                            if glass_menu_row(ui, s.menu_color_grade(), "A", false, &pal).clicked() {
                                close = true;
                                state.show_adjust_panel = !state.show_adjust_panel;
                            }
                            if glass_menu_row(ui, s.menu_annotate(), "D", false, &pal).clicked() {
                                close = true;
                                state.action_enter_annotate_mode(stage_size);
                            }
                            if glass_menu_row(ui, s.menu_resize_convert(), "Ctrl+Shift+S", false, &pal).clicked() {
                                close = true;
                                state.action_open_resize_dialog();
                            }
                            if glass_menu_row(ui, s.menu_favorite(), "P", false, &pal).clicked() {
                                close = true;
                                state.action_toggle_favorite();
                            }

                            menu_divider(ui, &pal);

                            if glass_menu_row(ui, s.menu_copy_path(), "Ctrl+Shift+C", false, &pal).clicked() {
                                close = true;
                                state.action_copy_path();
                            }
                            if glass_menu_row(ui, s.menu_explorer(), "Ctrl+E", false, &pal).clicked() {
                                close = true;
                                state.action_reveal_in_explorer();
                            }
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
                            if glass_menu_row(ui, s.menu_rename(), "F2", false, &pal).clicked() {
                                close = true;
                                state.action_open_rename();
                            }
                            if glass_menu_row(ui, s.menu_trash(), "Del", true, &pal).clicked() {
                                close = true;
                                state.action_delete_to_recycle_bin(renderer);
                            }
                        } else if glass_menu_row(ui, s.menu_always_on_top(), "Ctrl+T", false, &pal).clicked() {
                            close = true;
                            state.action_toggle_always_on_top();
                        }

                        menu_divider(ui, &pal);

                        if glass_menu_row(ui, s.menu_settings(), "S", false, &pal).clicked() {
                            close = true;
                            state.show_settings = true;
                        }
                        if glass_menu_row(ui, s.menu_check_updates(), "", false, &pal).clicked() {
                            close = true;
                            state.action_check_updates(false);
                        }
                        if glass_menu_row(ui, s.menu_shortcuts(), "?", false, &pal).clicked() {
                            close = true;
                            state.show_hotkeys = true;
                        }
                    });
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

    let is_clip = state.active_is_clipboard();
    let size = if is_clip {
        let rows: [(&str, &str); 8] = [
            (s.menu_copy_image(), "Ctrl+C"),
            (s.menu_save_as(), "Ctrl+S"),
            (s.menu_open(), "O"),
            (s.menu_fit(), "0"),
            (s.menu_actual_size(), "1"),
            (s.menu_rotate_cw(), "]"),
            (s.menu_export(), "E"),
            (s.menu_remove_clipboard(), "Del / Esc"),
        ];
        measure_menu_size(ctx, &rows, 2, screen)
    } else {
        let rows: [(&str, &str); 10] = [
            (s.menu_copy_image(), "Ctrl+C"),
            (s.menu_open(), "O"),
            (s.menu_fit(), "0"),
            (s.menu_actual_size(), "1"),
            (s.menu_rotate_cw(), "]"),
            (s.menu_export(), "E"),
            (s.menu_explorer(), "Ctrl+E"),
            (s.menu_rename(), "F2"),
            (s.menu_close_image(), "Ctrl+W"),
            (s.menu_trash(), "Del"),
        ];
        measure_menu_size(ctx, &rows, 2, screen)
    };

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
                if is_clip
                    && glass_menu_row(ui, s.menu_save_as(), "Ctrl+S", false, &pal).clicked()
                {
                    close = true;
                    state.action_save_graded_copy();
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

                if is_clip {
                    if glass_menu_row(ui, s.menu_remove_clipboard(), "Del / Esc", true, &pal).clicked() {
                        close = true;
                        state.dismiss_clipboard_image(renderer);
                    }
                } else {
                    if glass_menu_row(ui, s.menu_explorer(), "Ctrl+E", false, &pal).clicked() {
                        close = true;
                        state.action_reveal_in_explorer();
                    }
                    if glass_menu_row(ui, s.menu_rename(), "F2", false, &pal).clicked() {
                        close = true;
                        state.action_open_rename();
                    }
                    if glass_menu_row(ui, s.menu_close_image(), "Ctrl+W", false, &pal).clicked() {
                        close = true;
                        state.action_close_image(renderer);
                    }
                    if glass_menu_row(ui, s.menu_trash(), "Del", true, &pal).clicked() {
                        close = true;
                        state.action_delete_to_recycle_bin(renderer);
                    }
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
    renderer: &mut GpuRenderer,
    screen: Rect,
    pal: &NeoGlassPalette,
) -> bool {
    let Some(img) = &state.active_image else {
        return false;
    };
    if !img.is_animated() {
        return false;
    }
    let s = state.strings();
    let total = img.frames.len();
    let current = state.anim_frame_index + 1;
    let pill_w = 224.0_f32;
    let pill_h = 34.0_f32;
    let bottom_y = screen.max.y - (16.0 + 70.0 * state.filmstrip_anim) - pill_h;
    let rect = Rect::from_min_size(
        Pos2::new((screen.min.x + 16.0).round(), bottom_y.round()),
        Vec2::new(pill_w, pill_h),
    );
    let mut hovered = false;
    let mut step_delta = 0isize;
    let mut save_frame = false;

    Area::new(Id::new("neo_glass_anim_pill"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            paint_glass_surface(ui.painter(), rect, 10.0, pal, false);
            if ui.rect_contains_pointer(rect) {
                hovered = true;
            }
            let y = rect.min.y + 4.0;
            let mut x = rect.min.x + 6.0;
            let b_sz = Vec2::splat(26.0);

            if paint_glass_icon_at(
                ui,
                "anim_prev",
                Rect::from_min_size(Pos2::new(x, y), b_sz),
                Icon::StepBack,
                false,
                "Previous Frame (,)",
                pal,
            )
            .clicked()
            {
                step_delta = -1;
            }
            x += 27.0;

            let play_icon = if state.anim_paused {
                Icon::Play
            } else {
                Icon::Pause
            };
            if paint_glass_icon_at(
                ui,
                "anim_play",
                Rect::from_min_size(Pos2::new(x, y), b_sz),
                play_icon,
                false,
                "Play / Pause (Space)",
                pal,
            )
            .clicked()
            {
                state.anim_paused = !state.anim_paused;
                state.notify_interaction();
            }
            x += 27.0;

            if paint_glass_icon_at(
                ui,
                "anim_next",
                Rect::from_min_size(Pos2::new(x, y), b_sz),
                Icon::StepForward,
                false,
                "Next Frame (.)",
                pal,
            )
            .clicked()
            {
                step_delta = 1;
            }
            x += 30.0;

            let txt = format!("{current}/{total}");
            ui.painter().text(
                Pos2::new(x, rect.center().y),
                Align2::LEFT_CENTER,
                txt,
                FontId::new(11.0, FontFamily::Monospace),
                pal.text_secondary,
            );

            // Speed cycle chip (0.5x -> 1x -> 2x)
            let spd_lbl = if (state.anim_speed - 0.5).abs() < 0.1 {
                "0.5×"
            } else if state.anim_speed > 1.5 {
                "2×"
            } else {
                "1×"
            };
            let spd_rect = Rect::from_min_size(Pos2::new(rect.max.x - 66.0, y), Vec2::new(32.0, 26.0));
            if paint_glass_chip_at(ui, "anim_spd", spd_rect, spd_lbl, false, "Speed", pal).clicked() {
                state.anim_speed = if (state.anim_speed - 0.5).abs() < 0.1 {
                    1.0
                } else if state.anim_speed < 1.5 {
                    2.0
                } else {
                    0.5
                };
            }

            // Export current frame as PNG
            let dl_rect = Rect::from_min_size(Pos2::new(rect.max.x - 32.0, y), b_sz);
            if paint_glass_icon_at(
                ui,
                "anim_dl",
                dl_rect,
                Icon::Download,
                false,
                s.tip_save_frame(),
                pal,
            )
            .clicked()
            {
                save_frame = true;
            }
        });

    if step_delta != 0 {
        state.action_step_anim_frame(step_delta, renderer);
    }
    if save_frame {
        state.action_export_anim_frame();
    }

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
        screen.min.x + 16.0 + 224.0 + 8.0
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
                state.resize_dialog.open = false;
                state.grid_view_open = false;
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
    let drawer_w = state.effective_inspector_width(screen.width());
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
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let hov_t = ui
                .ctx()
                .animate_bool_responsive(ui.make_persistent_id("nav_prev_hov"), resp.hovered());
            let prs_t = ui.ctx().animate_bool_responsive(
                ui.make_persistent_id("nav_prev_prs"),
                resp.is_pointer_button_down_on(),
            );
            let draw_r = rect.expand(1.5 * hov_t - 1.2 * prs_t);
            paint_glass_surface(ui.painter(), draw_r, draw_r.width() * 0.5, pal, hov_t > 0.35);
            if hov_t > 0.02 {
                ui.painter().rect_stroke(
                    draw_r,
                    CornerRadius::same((draw_r.width() * 0.5).round() as u8),
                    Stroke::new(
                        1.0_f32,
                        Color32::from_rgba_unmultiplied(
                            pal.accent.r(),
                            pal.accent.g(),
                            pal.accent.b(),
                            (hov_t * 140.0).round() as u8,
                        ),
                    ),
                    StrokeKind::Inside,
                );
            }
            let ic_center = Pos2::new(draw_r.center().x - 1.5 * hov_t, draw_r.center().y);
            paint_icon(
                ui.painter(),
                Rect::from_center_size(ic_center, Vec2::splat(15.0)),
                Icon::ChevronLeft,
                if hov_t > 0.4 {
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
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let hov_t = ui
                .ctx()
                .animate_bool_responsive(ui.make_persistent_id("nav_next_hov"), resp.hovered());
            let prs_t = ui.ctx().animate_bool_responsive(
                ui.make_persistent_id("nav_next_prs"),
                resp.is_pointer_button_down_on(),
            );
            let draw_r = rect.expand(1.5 * hov_t - 1.2 * prs_t);
            paint_glass_surface(ui.painter(), draw_r, draw_r.width() * 0.5, pal, hov_t > 0.35);
            if hov_t > 0.02 {
                ui.painter().rect_stroke(
                    draw_r,
                    CornerRadius::same((draw_r.width() * 0.5).round() as u8),
                    Stroke::new(
                        1.0_f32,
                        Color32::from_rgba_unmultiplied(
                            pal.accent.r(),
                            pal.accent.g(),
                            pal.accent.b(),
                            (hov_t * 140.0).round() as u8,
                        ),
                    ),
                    StrokeKind::Inside,
                );
            }
            let ic_center = Pos2::new(draw_r.center().x + 1.5 * hov_t, draw_r.center().y);
            paint_icon(
                ui.painter(),
                Rect::from_center_size(ic_center, Vec2::splat(15.0)),
                Icon::ChevronRight,
                if hov_t > 0.4 {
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


/// Subtle floating Neo Glass restore tab docked near the top-right edge when the
/// Inspector ("Сведения") is hidden, allowing one-click reveal without cluttering the canvas.
fn draw_inspector_restore_tab(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
) -> bool {
    let s = state.strings();
    let tab_w = 22.0_f32;
    let tab_h = 46.0_f32;
    let rect = Rect::from_min_size(
        Pos2::new((screen.max.x - tab_w - 8.0).round(), (screen.min.y + 68.0).round()),
        Vec2::new(tab_w, tab_h),
    );
    let mut hovered = false;

    Area::new(Id::new("neo_glass_inspector_restore_tab"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            let (r, resp) = ui.allocate_exact_size(rect.size(), Sense::click());
            paint_glass_surface(ui.painter(), r, 9.0, pal, resp.hovered());
            if resp.hovered() {
                hovered = true;
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
            paint_icon(
                ui.painter(),
                Rect::from_center_size(r.center(), Vec2::splat(13.0)),
                Icon::ChevronLeft,
                if resp.hovered() {
                    pal.icon_hover
                } else {
                    pal.icon_default
                },
            );
            if resp.clicked() {
                state.settings.show_inspector = true;
                state.save_settings();
                state.notify_interaction();
            }
            resp.on_hover_text(s.tip_inspector_show());
        });

    hovered
}

/// Smoothly sliding, drag-resizable, customizable Neo Glass Inspector drawer ("Сведения").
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

    let drawer_w = state.effective_inspector_width(screen.width());
    let wide_layout = drawer_w >= 364.0;
    let top_y = (screen.min.y + 62.0).round();
    let bottom_y = screen.max.y - (16.0 + 70.0 * state.filmstrip_anim);
    let drawer_h = (bottom_y - top_y).max(200.0).round();
    let slide_x = ((1.0 - anim) * 26.0).round();
    let rect = Rect::from_min_size(
        Pos2::new((screen.max.x - drawer_w - 14.0 + slide_x).round(), top_y),
        Vec2::new(drawer_w, drawer_h),
    );
    let mut hovered = false;
    let mut settings_dirty = false;
    let mut clicked_hex: Option<[u8; 3]> = None;
    let mut copy_action: Option<(String, String)> = None;
    let mut copy_palette_req = false;
    let mut copy_all_req = false;
    let mut dismiss_clip_req = false;
    let mut save_clip_req = false;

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

            // Fixed non-scrolling header: Title + Format Badge + Customize & Hide buttons
            let header_h = 44.0;
            let header_rect = Rect::from_min_size(
                Pos2::new(rect.min.x + 14.0, rect.min.y + 6.0),
                Vec2::new(rect.width() - 24.0, header_h - 6.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(header_rect), |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(
                        RichText::new(s.details_title())
                            .color(pal.text_primary)
                            .strong()
                            .size(14.0),
                    );
                    if let Some(entry) = state.active_entry() {
                        glass_badge(ui, entry.format.display_badge(), true, &pal);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let btn_sz = Vec2::splat(28.0);
                        let (hide_r, _) = ui.allocate_exact_size(btn_sz, Sense::hover());
                        if paint_glass_icon_at(
                            ui,
                            "insp_hide_btn",
                            hide_r,
                            Icon::PanelRightClose,
                            false,
                            s.tip_inspector_hide(),
                            &pal,
                        )
                        .clicked()
                        {
                            state.settings.show_inspector = false;
                            state.inspector_customize_open = false;
                            settings_dirty = true;
                            state.notify_interaction();
                        }

                        let (cust_r, _) = ui.allocate_exact_size(btn_sz, Sense::hover());
                        if paint_glass_icon_at(
                            ui,
                            "insp_cust_btn",
                            cust_r,
                            Icon::Sliders,
                            state.inspector_customize_open,
                            s.tip_inspector_customize(),
                            &pal,
                        )
                        .clicked()
                        {
                            state.inspector_customize_open = !state.inspector_customize_open;
                            state.notify_interaction();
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
            let content_w = (body_rect.width() - 12.0).max(168.0);
            let compact = state.settings.inspector.compact;
            let row_h = if compact { 16.5 } else { 19.5 };

            ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(content_w);
                        ui.spacing_mut().item_spacing.y = if compact { 6.0 } else { 8.0 };

                        // --- Inline Customization Panel ---
                        if state.inspector_customize_open {
                            glass_section_card(ui, &pal, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(s.insp_customize_title())
                                            .color(pal.text_primary)
                                            .strong()
                                            .size(12.0),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new(s.insp_reset())
                                                        .size(10.5)
                                                        .color(pal.text_secondary),
                                                )
                                                .fill(pal.pill_fill)
                                                .corner_radius(CornerRadius::same(6)),
                                            )
                                            .clicked()
                                        {
                                            state.settings.inspector = InspectorConfig::default();
                                            settings_dirty = true;
                                        }
                                        glass_badge(
                                            ui,
                                            &format!("{} px", drawer_w.round() as i32),
                                            false,
                                            &pal,
                                        );
                                    });
                                });

                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(s.insp_width_label())
                                        .color(pal.text_muted)
                                        .size(11.0),
                                );
                                let cur_w = state.settings.inspector.width;
                                let width_presets = [
                                    (s.insp_width_narrow(), (cur_w - 260.0).abs() < 28.0),
                                    (s.insp_width_normal(), (cur_w - 316.0).abs() < 34.0),
                                    (s.insp_width_wide(), cur_w >= 390.0),
                                ];
                                if let Some(idx) = glass_pill_wrap(ui, &width_presets, &pal) {
                                    state.settings.inspector.width = match idx {
                                        0 => 260.0,
                                        1 => 316.0,
                                        _ => 430.0,
                                    };
                                    settings_dirty = true;
                                }

                                ui.add_space(5.0);
                                let cmp = state.settings.inspector.compact;
                                if glass_toggle_row(ui, "insp_compact_sw", s.insp_compact_mode(), cmp, &pal) {
                                    state.settings.inspector.compact = !cmp;
                                    settings_dirty = true;
                                }

                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(s.insp_sections_label())
                                        .color(pal.text_muted)
                                        .size(11.0),
                                );
                                let cfg = &mut state.settings.inspector;
                                let section_pills = [
                                    (s.histogram(), cfg.show_histogram),
                                    (s.sec_palette(), cfg.show_palette),
                                    (s.sec_pixel_loupe(), cfg.show_pixel_loupe),
                                    (s.sec_image(), cfg.show_image_info),
                                    (s.sec_analysis(), cfg.show_analysis),
                                    (s.sec_exif(), cfg.show_exif),
                                    (s.sec_engine(), cfg.show_engine),
                                    (s.sec_actions(), cfg.show_actions),
                                ];
                                if let Some(idx) = glass_pill_wrap(ui, &section_pills, &pal) {
                                    match idx {
                                        0 => cfg.show_histogram = !cfg.show_histogram,
                                        1 => cfg.show_palette = !cfg.show_palette,
                                        2 => cfg.show_pixel_loupe = !cfg.show_pixel_loupe,
                                        3 => cfg.show_image_info = !cfg.show_image_info,
                                        4 => cfg.show_analysis = !cfg.show_analysis,
                                        5 => cfg.show_exif = !cfg.show_exif,
                                        6 => cfg.show_engine = !cfg.show_engine,
                                        _ => cfg.show_actions = !cfg.show_actions,
                                    }
                                    settings_dirty = true;
                                }
                            });
                        }

                        if let Some(img) = state.active_image.clone() {
                            // --- Card 1: Expanded Interactive Histogram & Tone Analyzer ---
                            if state.settings.inspector.show_histogram {
                                let luma_pct = (img.histogram.mean_luma * 100.0).round() as i32;
                                let summary = format!("{luma_pct}%");
                                let mut open = state.settings.inspector.open_histogram;
                                inspector_collapsible_card(
                                    ui,
                                    "insp_card_hist",
                                    s.histogram(),
                                    &summary,
                                    &mut open,
                                    compact,
                                    &pal,
                                    |ui| {
                                        let log_scale = state.settings.inspector.histogram_log_scale;
                                        let expanded = state.settings.inspector.histogram_expanded;
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 3.0;
                                            let log_btn = ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new(if log_scale {
                                                            "Log"
                                                        } else {
                                                            "Lin"
                                                        })
                                                        .size(9.5)
                                                        .color(if log_scale {
                                                            if pal.is_light {
                                                                pal.accent
                                                            } else {
                                                                Color32::from_rgb(232, 248, 248)
                                                            }
                                                        } else {
                                                            pal.text_muted
                                                        }),
                                                    )
                                                    .fill(if log_scale {
                                                        pal.accent_soft
                                                    } else {
                                                        pal.pill_fill
                                                    })
                                                    .corner_radius(CornerRadius::same(5)),
                                                )
                                                .on_hover_text(s.tip_hist_log());
                                            if log_btn.clicked() {
                                                state.settings.inspector.histogram_log_scale =
                                                    !log_scale;
                                                settings_dirty = true;
                                            }

                                            let exp_btn = ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new(s.hist_expand_label(expanded))
                                                            .size(9.5)
                                                            .color(if expanded {
                                                                if pal.is_light {
                                                                    pal.accent
                                                                } else {
                                                                    Color32::from_rgb(232, 248, 248)
                                                                }
                                                            } else {
                                                                pal.text_muted
                                                            }),
                                                    )
                                                    .fill(if expanded {
                                                        pal.accent_soft
                                                    } else {
                                                        pal.pill_fill
                                                    })
                                                    .corner_radius(CornerRadius::same(5)),
                                                )
                                                .on_hover_text(s.tip_hist_expand());
                                            if exp_btn.clicked() {
                                                state.settings.inspector.histogram_expanded =
                                                    !expanded;
                                                settings_dirty = true;
                                            }

                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    ui.spacing_mut().item_spacing.x = 2.0;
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
                                                                RichText::new(lbl).size(9.5).color(
                                                                    if sel {
                                                                        if pal.is_light {
                                                                            pal.accent
                                                                        } else {
                                                                            Color32::from_rgb(
                                                                                232, 248, 248,
                                                                            )
                                                                        }
                                                                    } else {
                                                                        pal.text_muted
                                                                    },
                                                                ),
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
                                                },
                                            );
                                        });
                                        ui.add_space(4.0);
                                        let hist_h = if expanded {
                                            if wide_layout { 172.0 } else { 152.0 }
                                        } else if compact {
                                            74.0
                                        } else if wide_layout {
                                            110.0
                                        } else {
                                            92.0
                                        };
                                        let hovered_bin = draw_histogram_widget(
                                            ui,
                                            &img.histogram,
                                            state.histogram_channel,
                                            hist_h,
                                            log_scale,
                                            expanded,
                                            &mut state.histogram_range,
                                            &mut state.histogram_drag_anchor,
                                            &pal,
                                        );

                                        // Interactive live scrubber / dragged range readout
                                        ui.add_space(4.0);
                                        if let Some((lo, hi)) = state.histogram_range {
                                            let pct = img.histogram.range_percentage(lo, hi);
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(s.hist_range_readout(lo, hi, pct))
                                                        .color(pal.accent)
                                                        .size(10.5),
                                                );
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        if ui
                                                            .add(
                                                                egui::Button::new(
                                                                    RichText::new("×")
                                                                        .size(10.0)
                                                                        .color(pal.text_muted),
                                                                )
                                                                .fill(Color32::TRANSPARENT),
                                                            )
                                                            .clicked()
                                                        {
                                                            state.histogram_range = None;
                                                        }
                                                    },
                                                );
                                            });
                                        } else if let Some(lvl) = hovered_bin {
                                            let cdf = img.histogram.cumulative_percentage(lvl);
                                            ui.label(
                                                RichText::new(s.hist_level_readout(lvl, cdf))
                                                    .color(pal.text_primary)
                                                    .size(10.5),
                                            );
                                        } else {
                                            ui.label(
                                                RichText::new(s.hist_hover_hint())
                                                    .color(pal.text_muted)
                                                    .size(10.0),
                                            );
                                        }

                                        ui.add_space(4.0);
                                        draw_tone_balance_bar(ui, &img.histogram, &s, &pal);
                                        ui.add_space(4.0);
                                        let contrast_pct =
                                            (img.histogram.contrast_rms * 100.0).round() as i32;
                                        inspector_row_h(
                                            ui,
                                            s.row_brightness(),
                                            &format!("{luma_pct}%"),
                                            None,
                                            row_h,
                                            &pal,
                                        );
                                        inspector_row_h(
                                            ui,
                                            s.row_contrast(),
                                            &format!("{contrast_pct}%"),
                                            None,
                                            row_h,
                                            &pal,
                                        );
                                        if expanded {
                                            let med = img.histogram.median_luma;
                                            let med_pct =
                                                (f32::from(med) / 255.0 * 100.0).round() as i32;
                                            inspector_row_h(
                                                ui,
                                                s.row_median_luma(),
                                                &format!("{med}/255 ({med_pct}%)"),
                                                None,
                                                row_h,
                                                &pal,
                                            );
                                            let p05 = img.histogram.p05_luma;
                                            let p95 = img.histogram.p95_luma;
                                            let dr_pct = ((f32::from(p95.saturating_sub(p05))
                                                / 255.0)
                                                * 100.0)
                                                .round()
                                                as i32;
                                            inspector_row_h(
                                                ui,
                                                s.row_dynamic_range(),
                                                &format!("{p05}–{p95} ({dr_pct}%)"),
                                                None,
                                                row_h,
                                                &pal,
                                            );
                                            let [mr, mg, mb] = img.histogram.mean_rgb;
                                            inspector_row_h(
                                                ui,
                                                s.row_channel_means(),
                                                &format!(
                                                    "{:.0} · {:.0} · {:.0}",
                                                    mr, mg, mb
                                                ),
                                                None,
                                                row_h,
                                                &pal,
                                            );
                                        }
                                        if expanded
                                            || img.histogram.clipped_shadows_pct > 0.005
                                            || img.histogram.clipped_highlights_pct > 0.005
                                        {
                                            inspector_row_h(
                                                ui,
                                                s.row_clipping(),
                                                &format!(
                                                    "{:.1}% / {:.1}%",
                                                    img.histogram.clipped_shadows_pct * 100.0,
                                                    img.histogram.clipped_highlights_pct * 100.0
                                                ),
                                                None,
                                                row_h,
                                                &pal,
                                            );
                                        }
                                    },
                                );
                                if open != state.settings.inspector.open_histogram {
                                    state.settings.inspector.open_histogram = open;
                                    settings_dirty = true;
                                }
                            }

                            // --- Card 2: Dominant Color Palette ---
                            if state.settings.inspector.show_palette && !img.dominant_colors.is_empty()
                            {
                                let count_summary = format!("{}", img.dominant_colors.len());
                                let mut open = state.settings.inspector.open_palette;
                                inspector_collapsible_card(
                                    ui,
                                    "insp_card_palette",
                                    s.sec_palette(),
                                    &count_summary,
                                    &mut open,
                                    compact,
                                    &pal,
                                    |ui| {
                                        if let Some(rgb) = draw_color_palette_swatches(
                                            ui,
                                            &img.dominant_colors,
                                            s.tip_copy_hex(),
                                            wide_layout,
                                            &pal,
                                        ) {
                                            clicked_hex = Some(rgb);
                                        }
                                        ui.add_space(5.0);
                                        let sat_pct =
                                            (img.histogram.mean_saturation * 100.0).round() as i32;
                                        inspector_row_h(
                                            ui,
                                            s.row_saturation(),
                                            &format!("{sat_pct}%"),
                                            None,
                                            row_h,
                                            &pal,
                                        );
                                    },
                                );
                                if open != state.settings.inspector.open_palette {
                                    state.settings.inspector.open_palette = open;
                                    settings_dirty = true;
                                }
                            }

                            // --- Card 3: Studio Eyedropper ("Пипетка") with Pinning, Averaging & History ---
                            if state.settings.inspector.show_pixel_loupe {
                                let active_px = state.pinned_pixel.or(state.hovered_pixel);
                                let loupe_summary = active_px
                                    .map(|p| {
                                        format!(
                                            "#{:02X}{:02X}{:02X}",
                                            p.rgba[0], p.rgba[1], p.rgba[2]
                                        )
                                    })
                                    .unwrap_or_default();
                                let mut open = state.settings.inspector.open_pixel_loupe;
                                inspector_collapsible_card(
                                    ui,
                                    "insp_card_loupe",
                                    s.sec_pixel_loupe(),
                                    &loupe_summary,
                                    &mut open,
                                    compact,
                                    &pal,
                                    |ui| {
                                        // Top controls: Eyedropper Pick Mode button + 1x1 / 3x3 / 5x5 radius
                                        ui.horizontal(|ui| {
                                            let pick_active = state.eyedropper_active;
                                            let pick_lbl = if pick_active {
                                                s.btn_eyedropper_active()
                                            } else {
                                                s.btn_eyedropper_pick()
                                            };
                                            let pick_fg = if pick_active {
                                                if pal.is_light {
                                                    pal.accent
                                                } else {
                                                    Color32::from_rgb(232, 248, 248)
                                                }
                                            } else {
                                                pal.text_primary
                                            };
                                            let font = FontId::new(11.0, FontFamily::Proportional);
                                            let galley = ui.painter().layout_no_wrap(
                                                pick_lbl.to_owned(),
                                                font,
                                                pick_fg,
                                            );
                                            let btn_w = (galley.size().x + 30.0).max(88.0);
                                            let (btn_r, btn_resp) = ui.allocate_exact_size(
                                                Vec2::new(btn_w, 24.0),
                                                Sense::click(),
                                            );
                                            if btn_resp.hovered() {
                                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                            }
                                            let p = ui.painter();
                                            p.rect_filled(
                                                btn_r,
                                                CornerRadius::same(7),
                                                if pick_active {
                                                    pal.accent_soft
                                                } else if btn_resp.hovered() {
                                                    pal.pill_hover
                                                } else {
                                                    pal.pill_fill
                                                },
                                            );
                                            p.rect_stroke(
                                                btn_r,
                                                CornerRadius::same(7),
                                                Stroke::new(
                                                    1.0_f32,
                                                    if pick_active {
                                                        pal.accent
                                                    } else if btn_resp.hovered() {
                                                        pal.border_hover
                                                    } else {
                                                        pal.border_subtle
                                                    },
                                                ),
                                                StrokeKind::Inside,
                                            );
                                            paint_icon(
                                                p,
                                                Rect::from_center_size(
                                                    Pos2::new(btn_r.min.x + 13.0, btn_r.center().y),
                                                    Vec2::splat(12.0),
                                                ),
                                                Icon::Eyedropper,
                                                pick_fg,
                                            );
                                            p.galley(
                                                Pos2::new(
                                                    (btn_r.min.x + 23.0).round(),
                                                    (btn_r.center().y - galley.size().y * 0.5)
                                                        .round(),
                                                ),
                                                galley,
                                                pick_fg,
                                            );
                                            if btn_resp.clicked() {
                                                state.toggle_eyedropper();
                                            }
                                            btn_resp.on_hover_text(s.tip_eyedropper_mode());

                                            // Sample radius pills (1x1, 3x3, 5x5)
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    ui.spacing_mut().item_spacing.x = 2.0;
                                                    for rad in [
                                                        SampleRadius::Px5,
                                                        SampleRadius::Px3,
                                                        SampleRadius::Px1,
                                                    ] {
                                                        let sel = state.sample_radius == rad;
                                                        let rbtn = ui.add(
                                                            egui::Button::new(
                                                                RichText::new(rad.label())
                                                                    .size(9.5)
                                                                    .color(if sel {
                                                                        if pal.is_light {
                                                                            pal.accent
                                                                        } else {
                                                                            Color32::from_rgb(
                                                                                232, 248, 248,
                                                                            )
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
                                                        if rbtn.clicked() {
                                                            state.sample_radius = rad;
                                                        }
                                                    }
                                                },
                                            );
                                        });

                                        ui.add_space(6.0);

                                        let is_pinned = state.pinned_pixel.is_some();
                                        if let Some(px) = active_px {
                                            let [r, g, b, a] = px.rgba;
                                            let hex = format!("#{:02X}{:02X}{:02X}", r, g, b);
                                            let (h, sat, l) = rgb_to_hsl(r, g, b);
                                            let (c_p, m_p, y_p, k_p) = rgb_to_cmyk(r, g, b);
                                            let alpha_pct =
                                                (f32::from(a) / 255.0 * 100.0).round() as i32;

                                            // Swatch + HEX + Coordinates + Pin/Unpin status
                                            let avail_w = ui.available_width().max(120.0);
                                            let (strip, resp) = ui.allocate_exact_size(
                                                Vec2::new(avail_w, 38.0),
                                                Sense::click(),
                                            );
                                            if resp.hovered() {
                                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                            }
                                            let p = ui.painter();
                                            let sw_rect = Rect::from_min_size(
                                                Pos2::new(strip.min.x, strip.min.y + 1.0),
                                                Vec2::splat(36.0),
                                            );
                                            p.rect_filled(
                                                sw_rect,
                                                CornerRadius::same(8),
                                                pal.pill_fill,
                                            );
                                            p.rect_filled(
                                                sw_rect,
                                                CornerRadius::same(8),
                                                Color32::from_rgba_unmultiplied(r, g, b, a),
                                            );
                                            p.rect_stroke(
                                                sw_rect,
                                                CornerRadius::same(8),
                                                Stroke::new(
                                                    if is_pinned || resp.hovered() {
                                                        1.5_f32
                                                    } else {
                                                        1.0_f32
                                                    },
                                                    if is_pinned || resp.hovered() {
                                                        pal.accent
                                                    } else {
                                                        pal.border_subtle
                                                    },
                                                ),
                                                StrokeKind::Inside,
                                            );

                                            let tx = sw_rect.max.x + 10.0;
                                            let text_clip = Rect::from_min_max(
                                                Pos2::new(tx, strip.min.y),
                                                strip.max,
                                            );
                                            let clipped = p.with_clip_rect(text_clip);
                                            let badge_txt = if is_pinned {
                                                s.eyedropper_pinned_badge()
                                            } else {
                                                s.eyedropper_live_badge()
                                            };
                                            clipped.text(
                                                Pos2::new(tx.round(), (strip.min.y + 3.0).round()),
                                                Align2::LEFT_TOP,
                                                format!("{hex}  ·  {badge_txt}"),
                                                FontId::new(12.0, FontFamily::Monospace),
                                                if is_pinned {
                                                    pal.accent
                                                } else {
                                                    pal.text_primary
                                                },
                                            );
                                            let sub_line = if a < 255 || img.has_alpha {
                                                format!(
                                                    "X {} · Y {} · A {alpha_pct}%",
                                                    px.x, px.y
                                                )
                                            } else {
                                                format!(
                                                    "X {} · Y {} · {}",
                                                    px.x,
                                                    px.y,
                                                    state.sample_radius.label()
                                                )
                                            };
                                            clipped.text(
                                                Pos2::new(tx.round(), (strip.min.y + 21.0).round()),
                                                Align2::LEFT_TOP,
                                                sub_line,
                                                FontId::new(10.5, FontFamily::Proportional),
                                                pal.text_muted,
                                            );
                                            if resp.clicked() {
                                                clicked_hex = Some([r, g, b]);
                                            }
                                            resp.on_hover_text(format!("{hex} · {}", s.tip_copy_hex()));

                                            // Multi-format one-click copy chips + Pin/Unpin button
                                            ui.add_space(5.0);
                                            let rgb_str = if a < 255 {
                                                format!(
                                                    "rgba({r}, {g}, {b}, {:.2})",
                                                    f32::from(a) / 255.0
                                                )
                                            } else {
                                                format!("rgb({r}, {g}, {b})")
                                            };
                                            let hsl_str = format!("hsl({h}, {sat}%, {l}%)");
                                            let cmyk_str =
                                                format!("cmyk({c_p}%, {m_p}%, {y_p}%, {k_p}%)");
                                            let pin_lbl = if is_pinned {
                                                s.btn_unpin()
                                            } else {
                                                s.btn_pin_current()
                                            };
                                            let fmt_chips = [
                                                (hex.as_str(), false),
                                                ("RGB", false),
                                                ("HSL", false),
                                                ("CMYK", false),
                                                (pin_lbl, is_pinned),
                                            ];
                                            if let Some(ci) = glass_pill_wrap(ui, &fmt_chips, &pal)
                                            {
                                                match ci {
                                                    0 => clicked_hex = Some([r, g, b]),
                                                    1 => {
                                                        let toast =
                                                            s.toast_color_format_copied(&rgb_str);
                                                        copy_action = Some((rgb_str, toast));
                                                    }
                                                    2 => {
                                                        let toast =
                                                            s.toast_color_format_copied(&hsl_str);
                                                        copy_action = Some((hsl_str, toast));
                                                    }
                                                    3 => {
                                                        let toast =
                                                            s.toast_color_format_copied(&cmyk_str);
                                                        copy_action = Some((cmyk_str, toast));
                                                    }
                                                    _ => {
                                                        if is_pinned {
                                                            state.pinned_pixel = None;
                                                        } else {
                                                            state.pin_pixel(px, false);
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            ui.label(
                                                RichText::new(s.loupe_hint())
                                                    .color(pal.text_muted)
                                                    .size(11.0),
                                            );
                                        }

                                        // Recent Picked Color Swatches History (up to 6 pins)
                                        if !state.picked_history.is_empty() {
                                            ui.add_space(6.0);
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(s.eyedropper_history_label())
                                                        .color(pal.text_muted)
                                                        .size(10.5),
                                                );
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        if ui
                                                            .add(
                                                                egui::Button::new(
                                                                    RichText::new(
                                                                        s.btn_clear_short(),
                                                                    )
                                                                    .size(9.5)
                                                                    .color(pal.text_muted),
                                                                )
                                                                .fill(Color32::TRANSPARENT),
                                                            )
                                                            .clicked()
                                                        {
                                                            state.picked_history.clear();
                                                            state.pinned_pixel = None;
                                                        }
                                                    },
                                                );
                                            });
                                            ui.add_space(2.0);
                                            let hist_snap = state.picked_history.clone();
                                            let avail_w = ui.available_width().max(120.0);
                                            let count = hist_snap.len().min(6);
                                            let gap = 5.0_f32;
                                            let sw_w = ((avail_w - gap * 5.0) / 6.0).max(20.0);
                                            let (row_r, _) = ui.allocate_exact_size(
                                                Vec2::new(avail_w, 20.0),
                                                Sense::hover(),
                                            );
                                            for (i, &hpx) in
                                                hist_snap.iter().take(count).enumerate()
                                            {
                                                let x = row_r.min.x + (i as f32) * (sw_w + gap);
                                                let rct = Rect::from_min_size(
                                                    Pos2::new(x.round(), row_r.min.y),
                                                    Vec2::new(sw_w.floor(), 20.0),
                                                );
                                                let resp = ui.interact(
                                                    rct,
                                                    ui.make_persistent_id(("pick_hist", i)),
                                                    Sense::click(),
                                                );
                                                if resp.hovered() {
                                                    ui.ctx()
                                                        .set_cursor_icon(CursorIcon::PointingHand);
                                                }
                                                let [hr, hg, hb, ha] = hpx.rgba;
                                                let is_sel = state.pinned_pixel == Some(hpx);
                                                let p = ui.painter();
                                                p.rect_filled(
                                                    rct,
                                                    CornerRadius::same(5),
                                                    pal.pill_fill,
                                                );
                                                p.rect_filled(
                                                    rct,
                                                    CornerRadius::same(5),
                                                    Color32::from_rgba_unmultiplied(hr, hg, hb, ha),
                                                );
                                                p.rect_stroke(
                                                    rct,
                                                    CornerRadius::same(5),
                                                    Stroke::new(
                                                        if is_sel || resp.hovered() {
                                                            1.4_f32
                                                        } else {
                                                            1.0_f32
                                                        },
                                                        if is_sel || resp.hovered() {
                                                            pal.accent
                                                        } else {
                                                            pal.border_subtle
                                                        },
                                                    ),
                                                    StrokeKind::Inside,
                                                );
                                                let hhex = format!("#{hr:02X}{hg:02X}{hb:02X}");
                                                if resp.clicked() {
                                                    state.pinned_pixel = Some(hpx);
                                                    clicked_hex = Some([hr, hg, hb]);
                                                }
                                                resp.on_hover_text(format!(
                                                    "{hhex} ({}, {}) · {}",
                                                    hpx.x,
                                                    hpx.y,
                                                    s.tip_copy_hex()
                                                ));
                                            }
                                        }
                                    },
                                );
                                if open != state.settings.inspector.open_pixel_loupe {
                                    state.settings.inspector.open_pixel_loupe = open;
                                    settings_dirty = true;
                                }
                            }

                            // --- Card 4: Image & File Properties ---
                            if state.settings.inspector.show_image_info {
                                let dim_summary =
                                    format!("{}×{}", img.original_width, img.original_height);
                                let mut open = state.settings.inspector.open_image_info;
                                inspector_collapsible_card(
                                    ui,
                                    "insp_card_image",
                                    s.sec_image(),
                                    &dim_summary,
                                    &mut open,
                                    compact,
                                    &pal,
                                    |ui| {
                                        if let Some(entry) = state.active_entry() {
                                            if inspector_row_clickable(
                                                ui,
                                                s.row_file(),
                                                &entry.file_name,
                                                Some(&format!(
                                                    "{} · {}",
                                                    entry.file_name,
                                                    s.tip_click_copy()
                                                )),
                                                row_h,
                                                &pal,
                                            ) {
                                                copy_action = Some((
                                                    entry.file_name.clone(),
                                                    format!("{} ✓", entry.file_name),
                                                ));
                                            }
                                            if let Some(parent) = entry.path.parent() {
                                                let folder_short = parent
                                                    .file_name()
                                                    .and_then(|n| n.to_str())
                                                    .unwrap_or_else(|| parent.to_str().unwrap_or(""));
                                                let full_parent = parent.display().to_string();
                                                if !folder_short.is_empty() {
                                                    inspector_row_h(
                                                        ui,
                                                        s.row_folder(),
                                                        folder_short,
                                                        Some(&full_parent),
                                                        row_h,
                                                        &pal,
                                                    );
                                                }
                                            }
                                        }

                                        let mp = (f64::from(img.original_width)
                                            * f64::from(img.original_height))
                                            / 1_000_000.0;
                                        inspector_row_h(
                                            ui,
                                            s.row_dimensions(),
                                            &format!(
                                                "{} × {} ({:.1} MP)",
                                                img.original_width, img.original_height, mp
                                            ),
                                            None,
                                            row_h,
                                            &pal,
                                        );
                                        let layout_lbl = if img.original_width > img.original_height {
                                            s.layout_landscape()
                                        } else if img.original_height > img.original_width {
                                            s.layout_portrait()
                                        } else {
                                            s.layout_square()
                                        };
                                        inspector_row_h(
                                            ui,
                                            s.row_aspect(),
                                            &format!(
                                                "{} · {}",
                                                format_aspect_ratio(
                                                    img.original_width,
                                                    img.original_height
                                                ),
                                                layout_lbl
                                            ),
                                            None,
                                            row_h,
                                            &pal,
                                        );
                                        inspector_row_h(
                                            ui,
                                            s.row_bit_depth(),
                                            &img.pixel_format,
                                            None,
                                            row_h,
                                            &pal,
                                        );
                                        let alpha_str = if img.has_alpha {
                                            format!(
                                                "{} ({:.0}%)",
                                                s.alpha_yes(),
                                                img.histogram.transparent_pct * 100.0
                                            )
                                        } else {
                                            s.alpha_no().to_owned()
                                        };
                                        inspector_row_h(
                                            ui,
                                            s.row_alpha(),
                                            &alpha_str,
                                            None,
                                            row_h,
                                            &pal,
                                        );
                                        inspector_row_h(
                                            ui,
                                            s.row_size(),
                                            &format_bytes(img.file_size),
                                            None,
                                            row_h,
                                            &pal,
                                        );
                                        let prof_display =
                                            s.format_color_profile(&img.color_profile.label);
                                        inspector_row_h(
                                            ui,
                                            s.row_color(),
                                            &prof_display,
                                            Some(&img.color_profile.label),
                                            row_h,
                                            &pal,
                                        );
                                        if let Some(ts) = img.created_unix_secs {
                                            inspector_row_h(
                                                ui,
                                                s.row_created(),
                                                &format_unix_timestamp(ts),
                                                None,
                                                row_h,
                                                &pal,
                                            );
                                        }
                                        if let Some(ts) = img.modified_unix_secs {
                                            inspector_row_h(
                                                ui,
                                                s.row_modified(),
                                                &format_unix_timestamp(ts),
                                                None,
                                                row_h,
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
                                            inspector_row_h(
                                                ui,
                                                s.row_animation(),
                                                &format!(
                                                    "{}/{total} · {delay_ms} ms",
                                                    state.anim_frame_index + 1
                                                ),
                                                None,
                                                row_h,
                                                &pal,
                                            );
                                        }
                                    },
                                );
                                if open != state.settings.inspector.open_image_info {
                                    state.settings.inspector.open_image_info = open;
                                    settings_dirty = true;
                                }
                            }

                            // --- Card 5: Extended Technical Analysis, Print & Checksum ---
                            if state.settings.inspector.show_analysis {
                                let raw_bytes = u64::from(img.original_width)
                                    .saturating_mul(u64::from(img.original_height))
                                    .saturating_mul(4);
                                let print_cm =
                                    format_print_cm_300dpi(img.original_width, img.original_height);
                                let mut open = state.settings.inspector.open_analysis;
                                inspector_collapsible_card(
                                    ui,
                                    "insp_card_analysis",
                                    s.sec_analysis(),
                                    &print_cm,
                                    &mut open,
                                    compact,
                                    &pal,
                                    |ui| {
                                        let print_in = format_print_in_300dpi(
                                            img.original_width,
                                            img.original_height,
                                        );
                                        inspector_row_h(
                                            ui,
                                            s.row_print_300dpi(),
                                            &print_cm,
                                            Some(&format!("{print_cm} ({print_in}) @ 300 DPI")),
                                            row_h,
                                            &pal,
                                        );
                                        inspector_row_h(
                                            ui,
                                            s.row_raw_memory(),
                                            &format_bytes(raw_bytes),
                                            None,
                                            row_h,
                                            &pal,
                                        );
                                        let px_total = (u64::from(img.original_width)
                                            * u64::from(img.original_height))
                                        .max(1);
                                        let bpp = (img.file_size as f64 * 8.0) / px_total as f64;
                                        let comp_val = if img.file_size > 0 && raw_bytes > 0 {
                                            let ratio = raw_bytes as f64 / img.file_size as f64;
                                            format!("{ratio:.1}× · {bpp:.2} bpp")
                                        } else {
                                            format!("{bpp:.2} bpp")
                                        };
                                        inspector_row_h(
                                            ui,
                                            s.row_compression(),
                                            &comp_val,
                                            None,
                                            row_h,
                                            &pal,
                                        );
                                        if img.has_alpha {
                                            inspector_row_h(
                                                ui,
                                                s.row_alpha_pct(),
                                                &format!(
                                                    "{:.1}%",
                                                    img.histogram.transparent_pct * 100.0
                                                ),
                                                None,
                                                row_h,
                                                &pal,
                                            );
                                        }
                                        if let Some(sha) = &img.sha256_hex {
                                            let short_sha = if sha.len() >= 14 {
                                                format!("{}…{}", &sha[..6], &sha[sha.len() - 6..])
                                            } else {
                                                sha.clone()
                                            };
                                            if inspector_row_clickable(
                                                ui,
                                                "SHA-256",
                                                &short_sha,
                                                Some(&format!("{sha}\n{}", s.tip_click_copy())),
                                                row_h,
                                                &pal,
                                            ) {
                                                copy_action = Some((
                                                    sha.clone(),
                                                    s.toast_sha256_copied().to_owned(),
                                                ));
                                            }
                                        }
                                    },
                                );
                                if open != state.settings.inspector.open_analysis {
                                    state.settings.inspector.open_analysis = open;
                                    settings_dirty = true;
                                }
                            }

                            // --- Card 6: Camera & Extended EXIF Metadata ---
                            if state.settings.inspector.show_exif {
                                let exif_summary = img
                                    .exif
                                    .camera_display()
                                    .unwrap_or_else(|| "—".to_owned());
                                let mut open = state.settings.inspector.open_exif;
                                inspector_collapsible_card(
                                    ui,
                                    "insp_card_exif",
                                    s.sec_exif(),
                                    &exif_summary,
                                    &mut open,
                                    compact,
                                    &pal,
                                    |ui| {
                                        let mut any_exif = false;
                                        if let Some(cam) = img.exif.camera_display() {
                                            inspector_row_h(
                                                ui,
                                                s.row_camera(),
                                                &cam,
                                                Some(&cam),
                                                row_h,
                                                &pal,
                                            );
                                            any_exif = true;
                                        }
                                        if let Some(lens) = &img.exif.lens_model {
                                            inspector_row_h(
                                                ui,
                                                s.row_lens(),
                                                lens,
                                                Some(lens),
                                                row_h,
                                                &pal,
                                            );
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
                                            inspector_row_h(
                                                ui,
                                                s.row_exposure(),
                                                &exposure_summary,
                                                Some(&exposure_summary),
                                                row_h,
                                                &pal,
                                            );
                                            any_exif = true;
                                        }
                                        if let Some(eq) = &img.exif.focal_length_35mm {
                                            inspector_row_h(
                                                ui,
                                                s.row_focal_35mm(),
                                                eq,
                                                None,
                                                row_h,
                                                &pal,
                                            );
                                            any_exif = true;
                                        }
                                        if let Some(ev) = &img.exif.exposure_bias {
                                            inspector_row_h(
                                                ui,
                                                s.row_exp_bias(),
                                                ev,
                                                None,
                                                row_h,
                                                &pal,
                                            );
                                            any_exif = true;
                                        }
                                        if let Some(m) = &img.exif.metering_mode {
                                            inspector_row_h(
                                                ui,
                                                s.row_metering(),
                                                m,
                                                None,
                                                row_h,
                                                &pal,
                                            );
                                            any_exif = true;
                                        }
                                        if let Some(fl) = &img.exif.flash {
                                            inspector_row_h(
                                                ui,
                                                s.row_flash(),
                                                fl,
                                                None,
                                                row_h,
                                                &pal,
                                            );
                                            any_exif = true;
                                        }
                                        if let Some(wb) = &img.exif.white_balance {
                                            inspector_row_h(
                                                ui,
                                                s.row_white_balance(),
                                                wb,
                                                None,
                                                row_h,
                                                &pal,
                                            );
                                            any_exif = true;
                                        }
                                        if let Some(dt) = &img.exif.date_taken {
                                            inspector_row_h(
                                                ui,
                                                s.row_date(),
                                                dt,
                                                None,
                                                row_h,
                                                &pal,
                                            );
                                            any_exif = true;
                                        }
                                        if img.exif.orientation
                                            != viewer_core::ExifOrientation::Normal
                                        {
                                            inspector_row_h(
                                                ui,
                                                s.row_orientation(),
                                                img.exif.orientation.label(),
                                                None,
                                                row_h,
                                                &pal,
                                            );
                                            any_exif = true;
                                        }
                                        if let Some(sw) = &img.exif.software {
                                            inspector_row_h(
                                                ui,
                                                s.row_software(),
                                                sw,
                                                Some(sw),
                                                row_h,
                                                &pal,
                                            );
                                            any_exif = true;
                                        }
                                        if let Some(artist) = &img.exif.artist {
                                            inspector_row_h(
                                                ui,
                                                s.row_artist(),
                                                artist,
                                                Some(artist),
                                                row_h,
                                                &pal,
                                            );
                                            any_exif = true;
                                        }
                                        if let Some(copy) = &img.exif.copyright {
                                            inspector_row_h(
                                                ui,
                                                s.row_copyright(),
                                                copy,
                                                Some(copy),
                                                row_h,
                                                &pal,
                                            );
                                            any_exif = true;
                                        }
                                        if let Some(gps) = img.exif.gps_display() {
                                            if inspector_row_clickable(
                                                ui,
                                                s.row_gps(),
                                                &gps,
                                                Some(&format!("{gps} · {}", s.tip_click_copy())),
                                                row_h,
                                                &pal,
                                            ) {
                                                copy_action = Some((
                                                    gps,
                                                    s.toast_gps_copied().to_owned(),
                                                ));
                                            }
                                            any_exif = true;
                                        }
                                        if !any_exif {
                                            ui.label(
                                                RichText::new(s.no_exif())
                                                    .color(pal.text_muted)
                                                    .size(11.5),
                                            );
                                        }
                                    },
                                );
                                if open != state.settings.inspector.open_exif {
                                    state.settings.inspector.open_exif = open;
                                    settings_dirty = true;
                                }
                            }
                        }

                        // --- Card 7: Graphics Engine & Performance ---
                        if state.settings.inspector.show_engine {
                            let engine_display =
                                format!("wgpu · {}", friendly_backend_name(renderer.backend_name()));
                            let mut open = state.settings.inspector.open_engine;
                            inspector_collapsible_card(
                                ui,
                                "insp_card_engine",
                                s.sec_engine(),
                                &engine_display,
                                &mut open,
                                compact,
                                &pal,
                                |ui| {
                                    let l2 = state.engine.l2_stats();
                                    inspector_row_h(
                                        ui,
                                        s.row_engine(),
                                        &engine_display,
                                        Some(&engine_display),
                                        row_h,
                                        &pal,
                                    );
                                    let full_gpu = renderer.adapter_name();
                                    let short_gpu = full_gpu
                                        .replace("NVIDIA GeForce ", "")
                                        .replace("AMD Radeon ", "")
                                        .replace("Intel(R) ", "Intel ");
                                    inspector_row_h(
                                        ui,
                                        s.row_gpu(),
                                        &short_gpu,
                                        Some(full_gpu),
                                        row_h,
                                        &pal,
                                    );
                                    inspector_row_h(
                                        ui,
                                        s.row_filter(),
                                        s.filter_label(state.settings.sampling_filter),
                                        None,
                                        row_h,
                                        &pal,
                                    );
                                    inspector_row_h(
                                        ui,
                                        s.row_cache(),
                                        &format!(
                                            "{} MB VRAM · {} MB RAM",
                                            renderer.l1_vram_bytes() / (1024 * 1024),
                                            l2.used_bytes / (1024 * 1024)
                                        ),
                                        None,
                                        row_h,
                                        &pal,
                                    );
                                },
                            );
                            if open != state.settings.inspector.open_engine {
                                state.settings.inspector.open_engine = open;
                                settings_dirty = true;
                            }
                        }

                        // --- Card 8: Quick File & Metadata Actions ---
                        if state.settings.inspector.show_actions {
                            ui.add_space(2.0);
                            if state.active_is_clipboard() {
                                let actions = [
                                    (s.menu_save_as(), true),
                                    (s.btn_copy_palette(), false),
                                    (s.btn_copy_all_info(), false),
                                    (s.menu_remove_clipboard(), false),
                                ];
                                if let Some(clicked) = glass_pill_wrap(ui, &actions, &pal) {
                                    match clicked {
                                        0 => save_clip_req = true,
                                        1 => copy_palette_req = true,
                                        2 => copy_all_req = true,
                                        _ => dismiss_clip_req = true,
                                    }
                                }
                            } else {
                                let actions = [
                                    (s.btn_copy_path(), false),
                                    (s.btn_explorer(), false),
                                    (s.btn_rename(), false),
                                    (s.btn_copy_palette(), false),
                                    (s.btn_copy_all_info(), false),
                                ];
                                if let Some(clicked) = glass_pill_wrap(ui, &actions, &pal) {
                                    match clicked {
                                        0 => state.action_copy_path(),
                                        1 => state.action_reveal_in_explorer(),
                                        2 => state.action_open_rename(),
                                        3 => copy_palette_req = true,
                                        _ => copy_all_req = true,
                                    }
                                }
                            }
                        }
                    });
            });
        });

    // --- Interactive Left-Edge Drag-to-Resize Handle ---
    if anim > 0.85 {
        let grip_rect = Rect::from_min_max(
            Pos2::new((rect.min.x - 5.0).round(), rect.min.y + 12.0),
            Pos2::new((rect.min.x + 5.0).round(), rect.max.y - 12.0),
        );
        Area::new(Id::new("neo_glass_inspector_resize_handle"))
            .order(Order::Foreground)
            .fixed_pos(grip_rect.min)
            .show(ctx, |ui| {
                let (r, resp) = ui.allocate_exact_size(grip_rect.size(), Sense::click_and_drag());
                let active = resp.hovered() || resp.dragged();
                if active {
                    hovered = true;
                    ctx.set_cursor_icon(CursorIcon::ResizeHorizontal);
                }
                if resp.dragged() {
                    if let Some(ptr) = ctx.pointer_interact_pos() {
                        let max_w = (screen.width() * 0.52).clamp(240.0, 540.0);
                        let new_w = (screen.max.x - 14.0 - ptr.x).clamp(240.0, max_w).round();
                        state.settings.inspector.width = new_w;
                        state.inspector_resizing = true;
                        state.notify_interaction();
                    }
                } else if resp.drag_stopped() {
                    state.inspector_resizing = false;
                    settings_dirty = true;
                }
                if resp.double_clicked() {
                    state.settings.inspector.width = 316.0;
                    settings_dirty = true;
                }

                // Subtle Neo Glass vertical resize grip indicator (glows softly on hover/drag)
                let t = ctx.animate_bool_responsive(
                    Id::new("insp_resize_grip_vis"),
                    active,
                );
                if t > 0.02 {
                    let pill_h = if resp.dragged() { 58.0 } else { 42.0 };
                    let pill = Rect::from_center_size(r.center(), Vec2::new(3.5, pill_h));
                    let col = if resp.dragged() {
                        pal.accent
                    } else {
                        Color32::from_rgba_unmultiplied(
                            pal.text_secondary.r(),
                            pal.text_secondary.g(),
                            pal.text_secondary.b(),
                            (150.0 * t).round() as u8,
                        )
                    };
                    ui.painter().rect_filled(pill, CornerRadius::same(2), col);
                }

                resp.on_hover_text(s.tip_inspector_resize());
            });
    } else {
        state.inspector_resizing = false;
    }

    if settings_dirty {
        state.save_settings();
    }
    if let Some(rgb) = clicked_hex {
        state.action_copy_hex(rgb);
    }
    if let Some((text, toast)) = copy_action {
        state.action_copy_text_with_toast(&text, toast);
    }
    if copy_palette_req {
        state.action_copy_palette();
    }
    if copy_all_req {
        state.action_copy_all_metadata(renderer);
    }
    if save_clip_req {
        state.action_save_graded_copy();
    }
    if dismiss_clip_req {
        state.dismiss_clipboard_image(renderer);
    }

    hovered
}


/// Floating on-canvas 9×9 pixel magnifier loupe and subtle instruction pill shown while
/// Eyedropper ("Пипетка") mode is active.
fn draw_eyedropper_canvas_loupe(
    ctx: &egui::Context,
    state: &ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
) {
    let s = state.strings();

    // Bottom subtle status bar so user always knows how to pin/exit
    let hint = s.eyedropper_canvas_hint();
    let hint_font = FontId::new(11.5, FontFamily::Proportional);
    let hint_w = ctx
        .fonts(|f| f.layout_no_wrap(hint.to_owned(), hint_font.clone(), pal.text_primary).size().x)
        + 38.0;
    let bar_h = 30.0_f32;
    let bottom_y = screen.max.y - (16.0 + 70.0 * state.filmstrip_anim) - bar_h;
    let bar_rect = Rect::from_min_size(
        Pos2::new((screen.center().x - hint_w * 0.5).round(), bottom_y.round()),
        Vec2::new(hint_w.round(), bar_h),
    );
    Area::new(Id::new("neo_glass_eyedropper_hint"))
        .order(Order::Tooltip)
        .interactable(false)
        .fixed_pos(bar_rect.min)
        .show(ctx, |ui| {
            let p = ui.painter();
            paint_glass_surface(p, bar_rect, 10.0, pal, true);
            paint_icon(
                p,
                Rect::from_center_size(
                    Pos2::new(bar_rect.min.x + 15.0, bar_rect.center().y),
                    Vec2::splat(13.0),
                ),
                Icon::Eyedropper,
                pal.accent,
            );
            p.text(
                Pos2::new((bar_rect.min.x + 28.0).round(), bar_rect.center().y),
                Align2::LEFT_CENTER,
                hint,
                hint_font,
                pal.text_primary,
            );
        });

    // Floating 9×9 magnified pixel grid loupe next to cursor
    let Some((cursor, patch)) = state.loupe_patch else {
        return;
    };
    let cell = 12.0_f32;
    let grid_px = cell * 9.0; // 108px
    let pad = 8.0_f32;
    let footer_h = 38.0_f32;
    let loupe_w = grid_px + pad * 2.0; // 124px
    let loupe_h = grid_px + pad * 2.0 + footer_h;

    let offset = Vec2::new(22.0, 22.0);
    let mut origin = cursor + offset;
    if origin.x + loupe_w > screen.max.x - 14.0 {
        origin.x = cursor.x - loupe_w - 22.0;
    }
    if origin.y + loupe_h > screen.max.y - 14.0 {
        origin.y = cursor.y - loupe_h - 22.0;
    }
    origin.x = origin.x.clamp(screen.min.x + 8.0, screen.max.x - loupe_w - 8.0);
    origin.y = origin.y.clamp(screen.min.y + 8.0, screen.max.y - loupe_h - 8.0);
    let rect = Rect::from_min_size(
        Pos2::new(origin.x.round(), origin.y.round()),
        Vec2::new(loupe_w, loupe_h),
    );

    Area::new(Id::new("neo_glass_eyedropper_loupe"))
        .order(Order::Tooltip)
        .interactable(false)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            let p = ui.painter();
            paint_glass_surface(p, rect, 12.0, pal, true);

            let grid_origin = Pos2::new(rect.min.x + pad, rect.min.y + pad);
            let grid_rect = Rect::from_min_size(grid_origin, Vec2::splat(grid_px));
            p.rect_filled(grid_rect, CornerRadius::same(6), pal.card_fill);

            for (gy, row) in patch.grid.iter().enumerate() {
                for (gx, &[r, g, b, a]) in row.iter().enumerate() {
                    let cr = Rect::from_min_size(
                        Pos2::new(grid_origin.x + gx as f32 * cell, grid_origin.y + gy as f32 * cell),
                        Vec2::splat(cell),
                    );
                    if a < 250 {
                        let c_bg = if (gx + gy) % 2 == 0 {
                            Color32::from_rgb(56, 62, 74)
                        } else {
                            Color32::from_rgb(38, 42, 52)
                        };
                        p.rect_filled(cr, CornerRadius::ZERO, c_bg);
                    }
                    p.rect_filled(
                        cr,
                        CornerRadius::ZERO,
                        Color32::from_rgba_unmultiplied(r, g, b, a),
                    );
                }
            }

            // Subtle pixel grid lines
            let grid_line = Color32::from_rgba_unmultiplied(255, 255, 255, 22);
            for k in 1..9 {
                let off = k as f32 * cell;
                p.line_segment(
                    [
                        Pos2::new(grid_origin.x + off, grid_origin.y),
                        Pos2::new(grid_origin.x + off, grid_origin.y + grid_px),
                    ],
                    Stroke::new(0.6_f32, grid_line),
                );
                p.line_segment(
                    [
                        Pos2::new(grid_origin.x, grid_origin.y + off),
                        Pos2::new(grid_origin.x + grid_px, grid_origin.y + off),
                    ],
                    Stroke::new(0.6_f32, grid_line),
                );
            }

            // Highlighted center sample reticle (1×1, 3×3, or 5×5 box)
            let half = state.sample_radius.half_extent() as f32;
            let span = (half * 2.0 + 1.0) * cell;
            let center_box = Rect::from_center_size(grid_rect.center(), Vec2::splat(span));
            p.rect_stroke(
                center_box.expand(1.0),
                CornerRadius::same(2),
                Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 190)),
                StrokeKind::Outside,
            );
            p.rect_stroke(
                center_box,
                CornerRadius::same(2),
                Stroke::new(1.5_f32, Color32::WHITE),
                StrokeKind::Inside,
            );

            p.rect_stroke(
                grid_rect,
                CornerRadius::same(6),
                Stroke::new(1.0_f32, pal.border_subtle),
                StrokeKind::Inside,
            );

            // Two-row footer so #HEX and (X, Y) coordinates NEVER collide even on 10k+ images:
            // Row 1: Color swatch dot + #RRGGBB (left) + sample area 1×1/3×3/5×5 (right)
            // Row 2: Clean X, Y coordinates on their own dedicated line
            let [r, g, b, a] = patch.center.rgba;
            let hex = format!("#{r:02X}{g:02X}{b:02X}");
            let row1_y = (grid_rect.max.y + 13.0).round();
            let row2_y = (grid_rect.max.y + 29.0).round();

            let dot_c = Pos2::new(rect.min.x + pad + 5.5, row1_y);
            p.circle_filled(dot_c, 5.0, Color32::from_rgba_unmultiplied(r, g, b, a));
            p.circle_stroke(dot_c, 5.0, Stroke::new(1.0_f32, pal.border_hover));
            p.text(
                Pos2::new(rect.min.x + pad + 15.0, row1_y),
                Align2::LEFT_CENTER,
                hex,
                FontId::new(11.0, FontFamily::Monospace),
                pal.text_primary,
            );
            p.text(
                Pos2::new(rect.max.x - pad, row1_y),
                Align2::RIGHT_CENTER,
                state.sample_radius.label(),
                FontId::new(9.5, FontFamily::Proportional),
                pal.text_muted,
            );

            p.text(
                Pos2::new(rect.min.x + pad, row2_y),
                Align2::LEFT_CENTER,
                format!("X: {}  Y: {}", patch.center.x, patch.center.y),
                FontId::new(10.0, FontFamily::Monospace),
                pal.text_muted,
            );
        });
}

#[allow(clippy::too_many_arguments)]
fn draw_histogram_widget(
    ui: &mut Ui,
    hist: &HistogramData,
    channel: HistogramChannel,
    height: f32,
    log_scale: bool,
    expanded: bool,
    selected_range: &mut Option<(u8, u8)>,
    drag_anchor: &mut Option<u8>,
    pal: &NeoGlassPalette,
) -> Option<u8> {
    let ramp_h = 6.0_f32;
    let tick_h = if expanded { 14.0_f32 } else { 0.0_f32 };
    let desired = Vec2::new(ui.available_width(), height + ramp_h + tick_h + 4.0);
    let (outer, resp) = ui.allocate_exact_size(desired, Sense::click_and_drag());
    let p = ui.painter();

    let box_rect = Rect::from_min_max(
        outer.min,
        Pos2::new(outer.max.x, outer.max.y - tick_h),
    );
    p.rect_filled(box_rect, CornerRadius::same(8), pal.card_fill);
    p.rect_stroke(
        box_rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, pal.border_subtle),
        StrokeKind::Inside,
    );

    let plot = Rect::from_min_max(
        Pos2::new(box_rect.min.x + 5.0, box_rect.min.y + 5.0),
        Pos2::new(box_rect.max.x - 5.0, box_rect.max.y - ramp_h - 4.0),
    );
    let ramp_rect = Rect::from_min_max(
        Pos2::new(plot.min.x, box_rect.max.y - ramp_h - 2.0),
        Pos2::new(plot.max.x, box_rect.max.y - 2.0),
    );

    // 5-zone studio vertical gridlines (0 / 64 / 128 / 192 / 255) & horizontal guides
    for q in 1..4 {
        let x = plot.min.x + plot.width() * (q as f32 / 4.0);
        p.line_segment(
            [Pos2::new(x, plot.min.y), Pos2::new(x, plot.max.y)],
            Stroke::new(0.6_f32, pal.divider),
        );
    }
    if expanded {
        for q in 1..4 {
            let y = plot.min.y + plot.height() * (q as f32 / 4.0);
            p.line_segment(
                [Pos2::new(plot.min.x, y), Pos2::new(plot.max.x, y)],
                Stroke::new(0.5_f32, pal.divider),
            );
        }
    }

    // Helper: map screen X inside plot -> tonal bin 0..=255
    let x_to_bin = |x: f32| -> u8 {
        let t = ((x - plot.min.x) / plot.width().max(1.0)).clamp(0.0, 1.0);
        (t * 255.0).round() as u8
    };
    let bin_to_x = |b: u8| -> f32 { plot.min.x + (f32::from(b) / 255.0) * plot.width() };

    // Handle interactive tonal range drag-selection + click-to-clear
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
    }
    if resp.drag_started()
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let b = x_to_bin(pos.x);
        *drag_anchor = Some(b);
        *selected_range = Some((b, b));
    } else if resp.dragged()
        && let (Some(anchor), Some(pos)) = (*drag_anchor, resp.interact_pointer_pos())
    {
        let cur = x_to_bin(pos.x);
        *selected_range = Some((anchor.min(cur), anchor.max(cur)));
    } else if resp.drag_stopped() {
        if let Some((a, b)) = *selected_range
            && b.saturating_sub(a) < 2
        {
            *selected_range = None;
        }
        *drag_anchor = None;
    } else if resp.clicked() {
        *selected_range = None;
        *drag_anchor = None;
    }

    // Highlight selected tonal range band if active
    if let Some((lo, hi)) = *selected_range {
        let x0 = bin_to_x(lo);
        let x1 = bin_to_x(hi).max(x0 + 2.0);
        let band = Rect::from_min_max(Pos2::new(x0, plot.min.y), Pos2::new(x1, plot.max.y));
        p.rect_filled(band, CornerRadius::same(2), pal.accent_soft);
        p.line_segment(
            [Pos2::new(x0, plot.min.y), Pos2::new(x0, plot.max.y)],
            Stroke::new(1.0_f32, pal.accent),
        );
        p.line_segment(
            [Pos2::new(x1, plot.min.y), Pos2::new(x1, plot.max.y)],
            Stroke::new(1.0_f32, pal.accent),
        );
    }

    let map_val = |raw: f32| -> f32 {
        let v = raw.clamp(0.0, 1.0);
        if log_scale {
            (1.0 + 28.0 * v).ln() / 29.0_f32.ln()
        } else {
            v
        }
    };

    let draw_curve = |bins: &[f32; 256], stroke_col: Color32, fill_col: Color32| {
        let step = if expanded { 1usize } else { 2usize };
        let mut line_pts = Vec::with_capacity(256 / step + 2);
        for i in (0..256).step_by(step) {
            let t = i as f32 / 255.0;
            let v = map_val(bins[i]);
            let x = plot.min.x + t * plot.width();
            let y = plot.max.y - v * plot.height();
            line_pts.push(Pos2::new(x, y));
        }
        let bar_w = if expanded { 1.3_f32 } else { 2.0_f32 };
        for pt in &line_pts {
            p.line_segment(
                [Pos2::new(pt.x, plot.max.y), *pt],
                Stroke::new(bar_w, fill_col),
            );
        }
        p.add(Shape::line(line_pts, Stroke::new(1.35_f32, stroke_col)));
    };

    match channel {
        HistogramChannel::RgbAndLuma => {
            draw_curve(
                &hist.red,
                Color32::from_rgba_unmultiplied(248, 113, 113, 210),
                Color32::from_rgba_unmultiplied(248, 113, 113, 38),
            );
            draw_curve(
                &hist.green,
                Color32::from_rgba_unmultiplied(74, 222, 128, 210),
                Color32::from_rgba_unmultiplied(74, 222, 128, 38),
            );
            draw_curve(
                &hist.blue,
                Color32::from_rgba_unmultiplied(96, 165, 250, 220),
                Color32::from_rgba_unmultiplied(96, 165, 250, 44),
            );
            let luma_stroke = if pal.is_light {
                Color32::from_rgba_unmultiplied(54, 62, 78, 140)
            } else {
                Color32::from_rgba_unmultiplied(240, 245, 255, 170)
            };
            let luma_fill = if pal.is_light {
                Color32::from_rgba_unmultiplied(54, 62, 78, 20)
            } else {
                Color32::from_rgba_unmultiplied(240, 245, 255, 20)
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
                    50,
                ),
            );
        }
        HistogramChannel::Red => {
            draw_curve(
                &hist.red,
                Color32::from_rgb(248, 113, 113),
                Color32::from_rgba_unmultiplied(248, 113, 113, 75),
            );
        }
        HistogramChannel::Green => {
            draw_curve(
                &hist.green,
                Color32::from_rgb(74, 222, 128),
                Color32::from_rgba_unmultiplied(74, 222, 128, 75),
            );
        }
        HistogramChannel::Blue => {
            draw_curve(
                &hist.blue,
                Color32::from_rgb(96, 165, 250),
                Color32::from_rgba_unmultiplied(96, 165, 250, 75),
            );
        }
    }

    // Bottom 0..255 tonal gradient ramp (black -> white)
    let ramp_steps = 32usize;
    let seg_w = ramp_rect.width() / ramp_steps as f32;
    for i in 0..ramp_steps {
        let g = ((i as f32 / (ramp_steps - 1) as f32) * 255.0).round() as u8;
        let seg = Rect::from_min_size(
            Pos2::new(ramp_rect.min.x + i as f32 * seg_w, ramp_rect.min.y),
            Vec2::new(seg_w + 0.6, ramp_rect.height()),
        );
        p.rect_filled(seg, CornerRadius::ZERO, Color32::from_gray(g));
    }
    p.rect_stroke(
        ramp_rect,
        CornerRadius::same(2),
        Stroke::new(0.6_f32, pal.border_subtle),
        StrokeKind::Inside,
    );

    // Numeric zone ticks (0 · 64 · 128 · 192 · 255) when Expanded
    if expanded {
        let tick_y = box_rect.max.y + 3.0;
        let tf = FontId::new(9.0, FontFamily::Monospace);
        for &(val, align) in &[
            (0u8, Align2::LEFT_TOP),
            (64u8, Align2::CENTER_TOP),
            (128u8, Align2::CENTER_TOP),
            (192u8, Align2::CENTER_TOP),
            (255u8, Align2::RIGHT_TOP),
        ] {
            p.text(
                Pos2::new(bin_to_x(val), tick_y),
                align,
                format!("{val}"),
                tf.clone(),
                pal.text_muted,
            );
        }
    }

    // Interactive hover vertical scrubber + curve data dots
    let hovered_bin = if resp.hovered() {
        resp.hover_pos().map(|pos| x_to_bin(pos.x))
    } else {
        None
    };

    if let Some(bin) = hovered_bin {
        let hx = bin_to_x(bin);
        p.line_segment(
            [Pos2::new(hx, plot.min.y), Pos2::new(hx, plot.max.y)],
            Stroke::new(1.0_f32, pal.accent),
        );
        let bi = usize::from(bin);
        let dot = |bins: &[f32; 256], col: Color32| {
            let y = plot.max.y - map_val(bins[bi]) * plot.height();
            p.circle_filled(Pos2::new(hx, y), 2.8, col);
        };
        match channel {
            HistogramChannel::RgbAndLuma => {
                dot(&hist.red, Color32::from_rgb(248, 113, 113));
                dot(&hist.green, Color32::from_rgb(74, 222, 128));
                dot(&hist.blue, Color32::from_rgb(96, 165, 250));
            }
            HistogramChannel::LumaOnly => dot(&hist.luma, pal.accent),
            HistogramChannel::Red => dot(&hist.red, Color32::from_rgb(248, 113, 113)),
            HistogramChannel::Green => dot(&hist.green, Color32::from_rgb(74, 222, 128)),
            HistogramChannel::Blue => dot(&hist.blue, Color32::from_rgb(96, 165, 250)),
        }
    }

    hovered_bin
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
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }

                // Subtle tactile upward lift on hover (clamped cleanly inside the filmstrip pad)
                let lift_y = (-2.2 * hov_t).round();
                let draw_rect = rect.translate(Vec2::new(0.0, lift_y));

                let p = ui.painter();
                let cr = CornerRadius::same(7);
                p.rect_filled(draw_rect, cr, pal.card_fill);

                if let Some(tex) = state.thumb_textures.get(&entry.path) {
                    let uv = aspect_cover_uv(tex.size_vec2(), draw_rect.size());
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
                    let img_rect = draw_rect.shrink(1.0);
                    let img_cr = CornerRadius::same(6);
                    p.add(RectShape::filled(img_rect, img_cr, tint).with_texture(tex.id(), uv));
                } else {
                    p.text(
                        draw_rect.center(),
                        Align2::CENTER_CENTER,
                        entry.format.display_badge(),
                        FontId::new(10.0, FontFamily::Monospace),
                        pal.text_muted,
                    );
                }

                if is_active {
                    p.rect_stroke(
                        draw_rect,
                        cr,
                        Stroke::new(1.6_f32, pal.accent),
                        StrokeKind::Inside,
                    );
                    // Luminous accent pill indicator cleanly anchored beneath active thumbnail
                    let bar_r = Rect::from_center_size(
                        Pos2::new(rect.center().x, rect.max.y + 4.0),
                        Vec2::new(22.0, 2.5),
                    );
                    p.rect_filled(bar_r, CornerRadius::same(2), pal.accent);
                } else if hov_t > 0.02 {
                    p.rect_stroke(
                        draw_rect,
                        cr,
                        Stroke::new(
                            1.0_f32,
                            Color32::from_rgba_unmultiplied(
                                pal.border_hover.r(),
                                pal.border_hover.g(),
                                pal.border_hover.b(),
                                (hov_t * 220.0).round() as u8,
                            ),
                        ),
                        StrokeKind::Inside,
                    );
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

            // Fixed clean search bar directly under the header (always accessible while scrolling)
            let search_rect = Rect::from_min_size(
                Pos2::new(rect.min.x + 20.0, rect.min.y + header_h + 6.0),
                Vec2::new(rect.width() - 40.0, 32.0),
            );
            {
                let p = ui.painter();
                let cr = CornerRadius::same(9);
                p.rect_filled(search_rect, cr, pal.pill_fill);
                p.rect_stroke(
                    search_rect,
                    cr,
                    Stroke::new(1.0_f32, pal.border_subtle),
                    StrokeKind::Inside,
                );
                // Crisp vector magnifying glass icon on left
                let mg_c = Pos2::new(search_rect.min.x + 15.0, search_rect.center().y - 1.0);
                let mg_st = Stroke::new(1.3_f32, pal.text_muted);
                p.circle_stroke(mg_c, 4.5, mg_st);
                p.line_segment(
                    [
                        Pos2::new(mg_c.x + 3.2, mg_c.y + 3.2),
                        Pos2::new(mg_c.x + 6.6, mg_c.y + 6.6),
                    ],
                    mg_st,
                );

                let has_query = !state.settings_search.is_empty();
                let edit_rect = Rect::from_min_max(
                    Pos2::new(search_rect.min.x + 28.0, search_rect.min.y + 4.0),
                    Pos2::new(
                        search_rect.max.x - if has_query { 28.0 } else { 10.0 },
                        search_rect.max.y - 4.0,
                    ),
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(edit_rect), |ui| {
                    ui.add_sized(
                        edit_rect.size(),
                        egui::TextEdit::singleline(&mut state.settings_search)
                            .frame(false)
                            .hint_text(
                                RichText::new(s.settings_search_placeholder())
                                    .color(pal.text_muted)
                                    .size(12.0),
                            ),
                    );
                });

                if has_query {
                    let clr_rect = Rect::from_center_size(
                        Pos2::new(search_rect.max.x - 15.0, search_rect.center().y),
                        Vec2::splat(20.0),
                    );
                    let clr_resp =
                        ui.interact(clr_rect, ui.make_persistent_id("set_search_clr"), Sense::click());
                    if clr_resp.hovered() {
                        ctx.set_cursor_icon(CursorIcon::PointingHand);
                        ui.painter()
                            .rect_filled(clr_rect, CornerRadius::same(5), pal.pill_hover);
                    }
                    let c = clr_rect.center();
                    let d = 3.5_f32;
                    let st = Stroke::new(
                        1.3_f32,
                        if clr_resp.hovered() {
                            pal.text_primary
                        } else {
                            pal.text_muted
                        },
                    );
                    ui.painter()
                        .line_segment([Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)], st);
                    ui.painter()
                        .line_segment([Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)], st);
                    if clr_resp.clicked() {
                        state.settings_search.clear();
                    }
                }
            }

            // Crisp hairline divider separating header+search from scrollable body
            let div_y = (search_rect.max.y + 10.0).round();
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

            let query = state.settings_search.trim().to_lowercase();
            let searching = !query.is_empty();
            let matches_query = |parts: &[&str]| -> bool {
                if query.is_empty() {
                    return true;
                }
                query.split_whitespace().all(|token| {
                    parts
                        .iter()
                        .any(|p| p.to_lowercase().contains(token))
                })
            };

            let match_interface = matches_query(&[
                s.topic_interface(),
                s.sec_language(),
                s.sec_appearance(),
                "language theme dark light auto русский english deutsch español français язык тема тёмное светлый интерфейс",
            ]);
            let match_nav = matches_query(&[
                s.sec_navigation(),
                s.slider_zoom_sens(),
                "wheel zoom navigate scroll mouse колесо зум масштаб навигация чувствительность листать",
            ]);
            let match_image = matches_query(&[
                s.topic_image_quality(),
                s.sec_quality(),
                s.desc_quality(),
                s.sec_transparency(),
                s.desc_transparency(),
                s.slider_checker_size(),
                s.chk_transparent_bounds(),
                "nearest bilinear bicubic lanczos pixel fast smooth sharp png svg webp transparent grid checker alpha пиксельный быстрый плавный чёткий прозрачный сетка клетка рамка сглаживание",
            ]);
            let match_glass = matches_query(&[
                s.sec_glass(),
                s.slider_glass_opacity(),
                s.slider_ambient(),
                s.slider_grain(),
                s.slider_autohide(),
                s.slider_ram(),
                s.chk_backdrop(),
                "glass opacity ambient glow grain autohide hud cache ram memory acrylic mica backdrop стекло плотность свечение зерно автоскрытие кэш память производительность",
            ]);
            let match_system = matches_query(&[
                s.topic_updates_system(),
                s.sec_updates(),
                s.desc_updates(),
                s.chk_auto_updates(),
                s.sec_windows(),
                s.desc_windows_assoc(),
                "update updates check version github sha256 windows associations open with register обновления версия автообновление ассоциации открыть с помощью",
            ]);

            ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(content_w);
                        ui.spacing_mut().item_spacing.y = 8.0;

                        let mut any_shown = false;

                        // Topic 1: Interface & Appearance
                        if match_interface {
                            any_shown = true;
                            let summary = format!(
                                "{} · {}",
                                state.settings.language.native_label(),
                                s.theme_label(state.settings.theme)
                            );
                            glass_collapsible_card(
                                ui,
                                "sec_iface",
                                s.topic_interface(),
                                &summary,
                                false,
                                &mut state.settings_open_sections[0],
                                searching,
                                pal,
                                |ui| {
                                    ui.label(
                                        RichText::new(s.sec_language())
                                            .color(pal.text_secondary)
                                            .strong()
                                            .size(11.5),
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
                                            .size(11.5),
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
                                },
                            );
                        }

                        // Topic 2: Navigation & Zoom
                        if match_nav {
                            any_shown = true;
                            let step_pct = (8.0 * state.settings.zoom_sensitivity).round() as i32;
                            let summary = format!(
                                "{} · ~{step_pct}%",
                                s.wheel_label(state.settings.wheel_behavior)
                            );
                            glass_collapsible_card(
                                ui,
                                "sec_nav",
                                s.sec_navigation(),
                                &summary,
                                false,
                                &mut state.settings_open_sections[1],
                                searching,
                                pal,
                                |ui| {
                                    let wheels = [WheelBehavior::Zoom, WheelBehavior::Navigate];
                                    let wheel_items: Vec<(&str, bool)> = wheels
                                        .iter()
                                        .map(|&w| {
                                            (s.wheel_label(w), state.settings.wheel_behavior == w)
                                        })
                                        .collect();
                                    if let Some(i) = glass_pill_wrap(ui, &wheel_items, pal) {
                                        state.settings.wheel_behavior = wheels[i];
                                        changed = true;
                                    }

                                    ui.add_space(8.0);
                                    changed |= glass_slider_f32(
                                        ui,
                                        "set_zoom_sens",
                                        s.slider_zoom_sens(),
                                        &s.slider_zoom_value(step_pct),
                                        &mut state.settings.zoom_sensitivity,
                                        0.25..=2.5,
                                        pal,
                                    );
                                },
                            );
                        }

                        // Topic 3: Image Scaling Quality & Transparent PNG/SVG Backdrop
                        if match_image {
                            any_shown = true;
                            let summary = format!(
                                "{} · {}",
                                s.filter_label(state.settings.sampling_filter),
                                s.transparency_label(state.settings.transparency_backdrop)
                            );
                            glass_collapsible_card(
                                ui,
                                "sec_img",
                                s.topic_image_quality(),
                                &summary,
                                false,
                                &mut state.settings_open_sections[2],
                                searching,
                                pal,
                                |ui| {
                                    ui.label(
                                        RichText::new(s.sec_quality())
                                            .color(pal.text_secondary)
                                            .strong()
                                            .size(11.5),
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
                                        .map(|&f| {
                                            (s.filter_label(f), state.settings.sampling_filter == f)
                                        })
                                        .collect();
                                    if let Some(i) = glass_pill_wrap(ui, &filter_items, pal) {
                                        state.settings.sampling_filter = filters[i];
                                        changed = true;
                                    }

                                    ui.add_space(10.0);
                                    menu_divider(ui, pal);
                                    ui.add_space(4.0);

                                    ui.label(
                                        RichText::new(s.sec_transparency())
                                            .color(pal.text_secondary)
                                            .strong()
                                            .size(11.5),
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
                                        let cell_txt = format!(
                                            "{} px",
                                            state.settings.checker_cell_size.round() as i32
                                        );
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
                                },
                            );
                        }

                        // Topic 4: Glass & Performance
                        if match_glass {
                            any_shown = true;
                            let op_pct = (state.settings.glass_opacity * 100.0).round() as i32;
                            let summary =
                                format!("{op_pct}% · {} MB", state.settings.ram_cache_limit_mb);
                            glass_collapsible_card(
                                ui,
                                "sec_glass",
                                s.sec_glass(),
                                &summary,
                                false,
                                &mut state.settings_open_sections[3],
                                searching,
                                pal,
                                |ui| {
                                    let op_txt = format!("{op_pct}%");
                                    changed |= glass_slider_f32(
                                        ui,
                                        "set_opacity",
                                        s.slider_glass_opacity(),
                                        &op_txt,
                                        &mut state.settings.glass_opacity,
                                        0.45..=0.96,
                                        pal,
                                    );
                                    let amb_txt = format!(
                                        "{}%",
                                        (state.settings.ambient_glow * 100.0).round() as i32
                                    );
                                    changed |= glass_slider_f32(
                                        ui,
                                        "set_ambient",
                                        s.slider_ambient(),
                                        &amb_txt,
                                        &mut state.settings.ambient_glow,
                                        0.0..=1.0,
                                        pal,
                                    );
                                    let gr_txt = format!(
                                        "{}%",
                                        (state.settings.film_grain * 100.0).round() as i32
                                    );
                                    changed |= glass_slider_f32(
                                        ui,
                                        "set_grain",
                                        s.slider_grain(),
                                        &gr_txt,
                                        &mut state.settings.film_grain,
                                        0.0..=1.0,
                                        pal,
                                    );
                                    let ah_txt =
                                        s.slider_autohide_value(state.settings.hud_autohide_secs);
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
                                        .checkbox(
                                            &mut state.settings.use_windows_backdrop,
                                            s.chk_backdrop(),
                                        )
                                        .changed();
                                },
                            );
                        }

                        // Topic 5: Updates & Windows Integration
                        if match_system {
                            any_shown = true;
                            let status_snap = state.update_status.clone();
                            let update_active = matches!(
                                status_snap,
                                UpdateStatus::Available(_)
                                    | UpdateStatus::Downloading { .. }
                                    | UpdateStatus::Installing
                            );
                            let summary = match &status_snap {
                                UpdateStatus::Available(info) => info.tag_name.clone(),
                                UpdateStatus::Downloading { downloaded, total, .. } => {
                                    let pct = if *total > 0 {
                                        ((*downloaded as f32 / *total as f32) * 100.0).round()
                                            as u32
                                    } else {
                                        0
                                    };
                                    format!("{pct}%")
                                }
                                _ => format!("v{CURRENT_VERSION}"),
                            };
                            let mut trigger_check = false;
                            let mut trigger_install = false;
                            let mut trigger_assoc = false;

                            glass_collapsible_card(
                                ui,
                                "sec_sys",
                                s.topic_updates_system(),
                                &summary,
                                update_active,
                                &mut state.settings_open_sections[4],
                                searching || update_active,
                                pal,
                                |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(s.sec_updates())
                                                .color(pal.text_secondary)
                                                .strong()
                                                .size(11.5),
                                        );
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            glass_badge(
                                                ui,
                                                &format!("v{CURRENT_VERSION}"),
                                                false,
                                                pal,
                                            );
                                        });
                                    });
                                    ui.add_space(2.0);
                                    ui.label(
                                        RichText::new(s.desc_updates())
                                            .color(pal.text_muted)
                                            .size(11.0),
                                    );
                                    ui.add_space(6.0);
                                    changed |= ui
                                        .checkbox(
                                            &mut state.settings.auto_check_updates,
                                            s.chk_auto_updates(),
                                        )
                                        .changed();
                                    ui.add_space(6.0);

                                    match &status_snap {
                                        UpdateStatus::Idle => {
                                            ui.label(
                                                RichText::new(
                                                    s.update_current_ver(CURRENT_VERSION),
                                                )
                                                .color(pal.text_muted)
                                                .size(11.5),
                                            );
                                            ui.add_space(4.0);
                                            if glass_pill_wrap(
                                                ui,
                                                &[(s.btn_check_updates(), false)],
                                                pal,
                                            )
                                            .is_some()
                                            {
                                                trigger_check = true;
                                            }
                                        }
                                        UpdateStatus::Checking => {
                                            ui.label(
                                                RichText::new(s.update_checking())
                                                    .color(pal.text_secondary)
                                                    .size(11.5),
                                            );
                                        }
                                        UpdateStatus::UpToDate { latest_tag } => {
                                            ui.label(
                                                RichText::new(s.update_up_to_date(latest_tag))
                                                    .color(pal.accent)
                                                    .size(11.5),
                                            );
                                            ui.add_space(4.0);
                                            if glass_pill_wrap(
                                                ui,
                                                &[(s.btn_check_updates(), false)],
                                                pal,
                                            )
                                            .is_some()
                                            {
                                                trigger_check = true;
                                            }
                                        }
                                        UpdateStatus::Available(info) => {
                                            let size_str = if info.asset_size > 0 {
                                                format!(" · {}", format_bytes(info.asset_size))
                                            } else {
                                                String::new()
                                            };
                                            ui.label(
                                                RichText::new(format!(
                                                    "{}{size_str}",
                                                    s.update_available_short(&info.tag_name)
                                                ))
                                                .color(pal.accent)
                                                .strong()
                                                .size(12.0),
                                            );
                                            if !info.notes.is_empty() {
                                                ui.add_space(2.0);
                                                ui.label(
                                                    RichText::new(&info.notes)
                                                        .color(pal.text_muted)
                                                        .size(11.0),
                                                );
                                            }
                                            ui.add_space(6.0);
                                            if let Some(clicked) = glass_pill_wrap(
                                                ui,
                                                &[
                                                    (s.btn_update_restart(), true),
                                                    (s.btn_check_updates(), false),
                                                ],
                                                pal,
                                            ) {
                                                if clicked == 0 {
                                                    trigger_install = true;
                                                } else {
                                                    trigger_check = true;
                                                }
                                            }
                                        }
                                        UpdateStatus::Downloading { downloaded, total } => {
                                            let frac = if *total > 0 {
                                                (*downloaded as f32 / *total as f32).clamp(0.0, 1.0)
                                            } else {
                                                0.0
                                            };
                                            let pct = (frac * 100.0).round() as u32;
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} ({} / {})",
                                                    s.update_downloading(pct),
                                                    format_bytes(*downloaded),
                                                    format_bytes((*total).max(*downloaded)),
                                                ))
                                                .color(pal.text_primary)
                                                .size(11.5),
                                            );
                                            ui.add_space(4.0);
                                            paint_progress_bar(ui, frac, pal);
                                        }
                                        UpdateStatus::Installing => {
                                            ui.label(
                                                RichText::new(s.update_installing())
                                                    .color(pal.accent)
                                                    .size(11.5),
                                            );
                                            ui.add_space(4.0);
                                            paint_progress_bar(ui, 1.0, pal);
                                        }
                                        UpdateStatus::Error(err) => {
                                            ui.label(
                                                RichText::new(err).color(pal.danger).size(11.5),
                                            );
                                            ui.add_space(4.0);
                                            if glass_pill_wrap(
                                                ui,
                                                &[(s.btn_check_updates(), false)],
                                                pal,
                                            )
                                            .is_some()
                                            {
                                                trigger_check = true;
                                            }
                                        }
                                    }

                                    ui.add_space(10.0);
                                    menu_divider(ui, pal);
                                    ui.add_space(4.0);

                                    ui.label(
                                        RichText::new(s.sec_windows())
                                            .color(pal.text_secondary)
                                            .strong()
                                            .size(11.5),
                                    );
                                    ui.add_space(2.0);
                                    ui.label(
                                        RichText::new(s.desc_windows_assoc())
                                            .color(pal.text_muted)
                                            .size(11.0),
                                    );
                                    ui.add_space(6.0);
                                    if glass_pill_wrap(ui, &[(s.btn_register_assoc(), false)], pal)
                                        .is_some()
                                    {
                                        trigger_assoc = true;
                                    }
                                },
                            );

                            if trigger_check {
                                state.action_check_updates(false);
                            }
                            if trigger_install {
                                state.action_install_update();
                            }
                            if trigger_assoc && let Ok(exe) = std::env::current_exe() {
                                match viewer_win32::register_file_associations(&exe) {
                                    Ok(()) => state.show_toast(
                                        "Windows file associations registered",
                                        false,
                                        None,
                                    ),
                                    Err(e) => state.show_toast(format!("{e}"), true, None),
                                }
                            }
                        }

                        if !any_shown {
                            glass_section_card(ui, pal, |ui| {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(10.0);
                                    ui.label(
                                        RichText::new(s.settings_search_empty())
                                            .color(pal.text_muted)
                                            .size(12.5),
                                    );
                                    ui.add_space(8.0);
                                    if glass_button(ui, s.settings_search_clear(), false, "", pal)
                                        .clicked()
                                    {
                                        state.settings_search.clear();
                                    }
                                    ui.add_space(8.0);
                                });
                            });
                        }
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
    renderer: &mut GpuRenderer,
    screen: Rect,
    pal: &NeoGlassPalette,
) -> (bool, Pos2) {
    let s = state.strings();
    let mut hovered = false;

    // Minimal top-right glass utility pill (Fullscreen + More)
    let pill_w = 84.0;
    let pill_h = 44.0;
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
                Vec2::splat(34.0),
            );
            let r2 = Rect::from_min_size(
                Pos2::new((top_rect.min.x + 44.0).round(), (top_rect.min.y + 5.0).round()),
                Vec2::splat(34.0),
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

    let recent_existing: Vec<std::path::PathBuf> = state
        .settings
        .recent_files
        .iter()
        .map(std::path::PathBuf::from)
        .filter(|p| p.exists())
        .take(5)
        .collect();
    let extra_h = if recent_existing.is_empty() {
        44.0
    } else {
        86.0 + (recent_existing.len().min(3) as f32) * 24.0
    };

    // Centered branded Neo Glass Welcome Card with smooth entrance float
    let enter = state.home_enter_anim.clamp(0.0, 1.0);
    let home_pal = NeoGlassPalette::resolve(
        state.is_light_theme(),
        state.settings.glass_opacity,
        enter.max(0.02),
    );
    let enter_y = ((1.0 - enter) * 12.0).round();
    let card_w = 456.0_f32.min((screen.width() - 32.0).max(280.0));
    let card_h = (276.0_f32 + extra_h).min((screen.height() - 60.0).max(240.0));
    let card_rect = Rect::from_center_size(
        Pos2::new(screen.center().x, screen.center().y + enter_y),
        Vec2::new(card_w, card_h),
    );
    let mut open_recent: Option<std::path::PathBuf> = None;
    let mut paste_req = false;

    Area::new(Id::new("neo_glass_welcome_card"))
        .order(Order::Foreground)
        .fixed_pos(card_rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(card_rect.size());
            ui.set_max_size(card_rect.size());
            let p = ui.painter();
            paint_glass_surface(p, card_rect, 20.0, &home_pal, false);
            if ui.rect_contains_pointer(card_rect) {
                hovered = true;
            }

            let inner = card_rect.shrink2(Vec2::new(28.0, 26.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.vertical_centered(|ui| {
                    // Custom App Logo Tile with true feathered Gaussian accent glow (zero stepped rings)
                    if let Some(logo) = &state.logo_texture {
                        let (lr, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                        let glow_a = (if home_pal.is_light { 42.0 } else { 58.0 } * enter)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                        let glow = egui::Shadow {
                            offset: [0, 4],
                            blur: 28,
                            spread: 2,
                            color: Color32::from_rgba_unmultiplied(
                                home_pal.accent.r(),
                                home_pal.accent.g(),
                                home_pal.accent.b(),
                                glow_a,
                            ),
                        };
                        ui.painter().add(glow.as_shape(lr, CornerRadius::same(16)));
                        paint_logo_tile(ui.painter(), lr, logo, 15.0, &home_pal);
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

                    ui.add_space(10.0);
                    if glass_button(ui, s.home_paste_btn(), false, "Ctrl+V", pal).clicked() {
                        paste_req = true;
                    }

                    if !recent_existing.is_empty() {
                        ui.add_space(14.0);
                        ui.label(
                            RichText::new(s.home_recent_title())
                                .color(pal.text_muted)
                                .size(11.0),
                        );
                        ui.add_space(4.0);
                        for rec in &recent_existing {
                            let fname = rec
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("image");
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(truncate_middle(fname, 36))
                                            .size(11.5)
                                            .color(pal.text_secondary),
                                    )
                                    .fill(pal.pill_fill)
                                    .corner_radius(CornerRadius::same(7)),
                                )
                                .on_hover_text(rec.display().to_string())
                                .clicked()
                            {
                                open_recent = Some(rec.clone());
                            }
                        }
                    }

                    ui.add_space(14.0);
                    ui.label(
                        RichText::new("PNG · JPEG · WebP · GIF · SVG · RAW · TIFF · BMP · TGA · HDR")
                            .color(pal.text_muted)
                            .size(10.5),
                    );
                });
            });
        });

    if paste_req {
        state.action_paste_from_clipboard(renderer);
    }
    if let Some(p) = open_recent {
        state.open_path(&p);
    }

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
/// Sleek rounded Neo Glass download progress bar.
fn paint_progress_bar(ui: &mut Ui, fraction: f32, pal: &NeoGlassPalette) {
    let avail_w = ui.available_width().max(80.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 6.0), Sense::hover());
    let p = ui.painter();
    let cr = CornerRadius::same(3);
    p.rect_filled(rect, cr, pal.pill_fill);
    let fill_w = (rect.width() * fraction.clamp(0.0, 1.0)).max(6.0);
    let fill_rect = Rect::from_min_size(rect.min, Vec2::new(fill_w.min(rect.width()), rect.height()));
    p.rect_filled(fill_rect, cr, pal.accent);
}

/// Non-intrusive floating Neo Glass update pill shown at bottom-right only when a newer
/// GitHub release is available or actively downloading/installing.
fn draw_update_banner(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
) -> bool {
    if state.update_banner_dismissed {
        return false;
    }

    let status_snap = state.update_status.clone();
    let is_relevant = matches!(
        status_snap,
        UpdateStatus::Available(_)
            | UpdateStatus::Downloading { .. }
            | UpdateStatus::Installing
    );
    if !is_relevant {
        return false;
    }

    let s = state.strings();
    let drawer_w = (screen.width() * 0.34).clamp(284.0, 316.0);
    let right_limit = if state.has_image() {
        screen.max.x - 16.0 - (drawer_w + 14.0) * state.inspector_anim
    } else {
        screen.max.x - 16.0
    };
    let bottom_limit = if state.has_image() {
        screen.max.y - (16.0 + 70.0 * state.filmstrip_anim)
    } else {
        screen.max.y - 16.0
    };

    let mut hovered = false;
    let mut trigger_install = false;
    let mut dismiss = false;

    match status_snap {
        UpdateStatus::Available(info) => {
            let label = s.update_available_short(&info.tag_name);
            let btn_lbl = s.btn_update_now();
            let font_lbl = FontId::new(12.0, FontFamily::Proportional);
            let font_btn = FontId::new(12.0, FontFamily::Proportional);
            let lbl_w = ctx
                .fonts(|f| f.layout_no_wrap(label.clone(), font_lbl.clone(), pal.text_primary).size().x);
            let btn_w = ctx
                .fonts(|f| f.layout_no_wrap(btn_lbl.to_owned(), font_btn.clone(), Color32::WHITE).size().x)
                + 22.0;

            let pill_w = (14.0 + 8.0 + 8.0 + lbl_w + 12.0 + btn_w + 8.0 + 24.0 + 10.0)
                .min((right_limit - screen.min.x - 24.0).max(220.0))
                .round();
            let pill_h = 40.0;
            let rect = Rect::from_min_size(
                Pos2::new((right_limit - pill_w).round(), (bottom_limit - pill_h).round()),
                Vec2::new(pill_w, pill_h),
            );

            Area::new(Id::new("neo_glass_update_banner"))
                .order(Order::Foreground)
                .fixed_pos(rect.min)
                .show(ctx, |ui| {
                    ui.set_min_size(rect.size());
                    ui.set_max_size(rect.size());
                    paint_glass_surface(ui.painter(), rect, 12.0, pal, true);
                    if ui.rect_contains_pointer(rect) {
                        hovered = true;
                    }

                    let cy = rect.center().y;
                    let p = ui.painter();

                    // Soft teal pulse indicator dot
                    p.circle_filled(Pos2::new(rect.min.x + 16.0, cy), 4.0, pal.accent);

                    // Release label
                    let galley = p.layout_no_wrap(label, font_lbl, pal.text_primary);
                    let text_clip = Rect::from_min_max(
                        Pos2::new(rect.min.x + 28.0, rect.min.y),
                        Pos2::new(rect.max.x - btn_w - 42.0, rect.max.y),
                    );
                    p.with_clip_rect(text_clip).galley(
                        Pos2::new(
                            (rect.min.x + 28.0).round(),
                            (cy - galley.size().y * 0.5).round(),
                        ),
                        galley,
                        pal.text_primary,
                    );

                    // Prominent teal Update pill button
                    let close_sz = 24.0_f32;
                    let close_rect = Rect::from_center_size(
                        Pos2::new((rect.max.x - 10.0 - close_sz * 0.5).round(), cy.round()),
                        Vec2::splat(close_sz),
                    );
                    let upd_rect = Rect::from_center_size(
                        Pos2::new((close_rect.min.x - 8.0 - btn_w * 0.5).round(), cy.round()),
                        Vec2::new(btn_w.round(), 26.0),
                    );

                    let upd_resp =
                        ui.interact(upd_rect, ui.make_persistent_id("upd_banner_go"), Sense::click());
                    if upd_resp.hovered() {
                        hovered = true;
                        ctx.set_cursor_icon(CursorIcon::PointingHand);
                    }
                    let upd_fill = if upd_resp.hovered() {
                        pal.accent
                    } else {
                        Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 225)
                    };
                    let p = ui.painter();
                    p.rect_filled(upd_rect, CornerRadius::same(7), upd_fill);
                    let bgal = p.layout_no_wrap(btn_lbl.to_owned(), font_btn, Color32::WHITE);
                    p.galley(
                        Pos2::new(
                            (upd_rect.center().x - bgal.size().x * 0.5).round(),
                            (upd_rect.center().y - bgal.size().y * 0.5).round(),
                        ),
                        bgal,
                        Color32::WHITE,
                    );
                    if upd_resp.clicked() {
                        trigger_install = true;
                    }

                    // Dismiss X button
                    let cls_resp =
                        ui.interact(close_rect, ui.make_persistent_id("upd_banner_x"), Sense::click());
                    if cls_resp.hovered() {
                        hovered = true;
                        ctx.set_cursor_icon(CursorIcon::PointingHand);
                        ui.painter()
                            .rect_filled(close_rect, CornerRadius::same(6), pal.pill_hover);
                    }
                    let x_col = if cls_resp.hovered() {
                        pal.text_primary
                    } else {
                        pal.text_muted
                    };
                    let c = close_rect.center();
                    let d = 3.8_f32;
                    let st = Stroke::new(1.3_f32, x_col);
                    ui.painter()
                        .line_segment([Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)], st);
                    ui.painter()
                        .line_segment([Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)], st);
                    if cls_resp.clicked() {
                        dismiss = true;
                    }
                });
        }
        UpdateStatus::Downloading {
            downloaded, total, ..
        } => {
            let frac = if total > 0 {
                (downloaded as f32 / total as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let pct = (frac * 100.0).round() as u32;
            let pill_w = 248.0_f32.min((right_limit - screen.min.x - 24.0).max(180.0));
            let pill_h = 46.0;
            let rect = Rect::from_min_size(
                Pos2::new((right_limit - pill_w).round(), (bottom_limit - pill_h).round()),
                Vec2::new(pill_w, pill_h),
            );
            Area::new(Id::new("neo_glass_update_banner"))
                .order(Order::Foreground)
                .fixed_pos(rect.min)
                .show(ctx, |ui| {
                    ui.set_min_size(rect.size());
                    ui.set_max_size(rect.size());
                    paint_glass_surface(ui.painter(), rect, 12.0, pal, true);
                    if ui.rect_contains_pointer(rect) {
                        hovered = true;
                    }
                    let inner = rect.shrink2(Vec2::new(12.0, 8.0));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                        ui.label(
                            RichText::new(s.update_downloading(pct))
                                .color(pal.text_primary)
                                .size(11.5),
                        );
                        ui.add_space(5.0);
                        paint_progress_bar(ui, frac, pal);
                    });
                });
        }
        UpdateStatus::Installing => {
            let pill_w = 248.0_f32.min((right_limit - screen.min.x - 24.0).max(180.0));
            let pill_h = 46.0;
            let rect = Rect::from_min_size(
                Pos2::new((right_limit - pill_w).round(), (bottom_limit - pill_h).round()),
                Vec2::new(pill_w, pill_h),
            );
            Area::new(Id::new("neo_glass_update_banner"))
                .order(Order::Foreground)
                .fixed_pos(rect.min)
                .show(ctx, |ui| {
                    ui.set_min_size(rect.size());
                    ui.set_max_size(rect.size());
                    paint_glass_surface(ui.painter(), rect, 12.0, pal, true);
                    if ui.rect_contains_pointer(rect) {
                        hovered = true;
                    }
                    let inner = rect.shrink2(Vec2::new(12.0, 8.0));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                        ui.label(
                            RichText::new(s.update_installing())
                                .color(pal.accent)
                                .size(11.5),
                        );
                        ui.add_space(5.0);
                        paint_progress_bar(ui, 1.0, pal);
                    });
                });
        }
        _ => {}
    }

    if trigger_install {
        state.action_install_update();
    }
    if dismiss {
        state.update_banner_dismissed = true;
    }

    hovered
}

/// Transient floating glass zoom pill that glides in briefly during zoom gestures
/// and fades cleanly away so the canvas remains unobstructed.
fn draw_zoom_hud_pill(ctx: &egui::Context, state: &ViewerState, screen: Rect) {
    let Some(since) = state.zoom_hud_since else {
        return;
    };
    if !state.has_image() || state.crop_session.active || state.annotate.active || state.grid_view_open {
        return;
    }
    let elapsed = since.elapsed().as_secs_f32();
    let total = 0.90_f32;
    let alpha = if state.reduced_motion {
        if elapsed < total { 1.0 } else { 0.0 }
    } else {
        let fade_in = (elapsed / 0.12).clamp(0.0, 1.0);
        let fade_out = ((total - elapsed) / 0.28).clamp(0.0, 1.0);
        // Smoothstep ease
        let ease = |t: f32| t * t * (3.0 - 2.0 * t);
        ease(fade_in).min(ease(fade_out))
    };
    if alpha <= 0.01 {
        return;
    }

    let pal = NeoGlassPalette::resolve(state.is_light_theme(), state.settings.glass_opacity, alpha);
    let pct = (state.zoom_scale * 100.0).round() as i32;
    let label = match state.zoom_mode {
        ZoomMode::ActualPixels => format!("{pct}% · 1:1"),
        ZoomMode::Fit => format!("{pct}% · {}", state.strings().zoom_mode_fit()),
        ZoomMode::Fill => format!("{pct}% · {}", state.strings().zoom_mode_fill()),
        ZoomMode::Custom => format!("{pct}%"),
    };
    let font = FontId::new(12.0, FontFamily::Monospace);
    let text_w = ctx.fonts(|f| f.layout_no_wrap(label.clone(), font.clone(), pal.text_primary).size().x);
    let pill_w = (text_w + 38.0).clamp(76.0, 200.0);
    let pill_h = 30.0_f32;
    let slide_y = ((1.0 - alpha) * 6.0).round();
    let bottom_clearance = 20.0 + 70.0 * state.filmstrip_anim + if state.compare.active { 54.0 } else { 0.0 };
    let rect = Rect::from_min_size(
        Pos2::new(
            (screen.center().x - pill_w * 0.5).round(),
            (screen.max.y - bottom_clearance - pill_h + slide_y).round(),
        ),
        Vec2::new(pill_w.round(), pill_h),
    );

    Area::new(Id::new("neo_glass_zoom_hud_pill"))
        .order(Order::Tooltip)
        .interactable(false)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            let p = ui.painter();
            paint_glass_surface(p, rect, 11.0, &pal, true);
            paint_icon(
                p,
                Rect::from_center_size(
                    Pos2::new(rect.min.x + 15.0, rect.center().y),
                    Vec2::splat(13.0),
                ),
                Icon::ZoomIn,
                pal.accent,
            );
            p.text(
                Pos2::new((rect.min.x + 27.0).round(), rect.center().y),
                Align2::LEFT_CENTER,
                label,
                font,
                pal.text_primary,
            );
        });
}

fn draw_toast(ctx: &egui::Context, state: &ViewerState, screen: Rect) {
    let Some(toast) = &state.toast else {
        return;
    };
    let elapsed = toast.created_at.elapsed().as_secs_f32();
    let total = toast.duration.as_secs_f32().max(0.5);
    let fade_in = (elapsed / 0.16).clamp(0.0, 1.0);
    let fade_out = ((total - elapsed) / 0.25).clamp(0.0, 1.0);
    let ease_in = 1.0 - (1.0 - fade_in).powi(3);
    let alpha = if state.reduced_motion {
        1.0
    } else {
        ease_in.min(fade_out)
    };
    if alpha <= 0.01 {
        return;
    }

    let pal = NeoGlassPalette::resolve(state.is_light_theme(), state.settings.glass_opacity, alpha);
    let slide_y = ((1.0 - ease_in) * -10.0).round();
    let remaining = (1.0 - (elapsed / total)).clamp(0.0, 1.0);

    let h = if toast.undo_hint.is_some() { 52.0 } else { 36.0 };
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
    let w = (text_w + 54.0).clamp(180.0, (screen.width() - 32.0).max(180.0));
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
            let p = ui.painter();
            paint_glass_surface(p, rect, 12.0, &pal, true);

            // Subtle colored status dot on the left
            let dot_col = if toast.is_error { pal.danger } else { pal.accent };
            p.circle_filled(
                Pos2::new(rect.min.x + 15.0, rect.min.y + 18.0),
                3.5,
                dot_col,
            );

            // Whisper-thin animated duration hairline at bottom of toast
            if remaining > 0.02 {
                let prog_pad = 12.0_f32;
                let max_pw = (rect.width() - prog_pad * 2.0).max(0.0);
                let py = (rect.max.y - 2.0).round();
                p.line_segment(
                    [
                        Pos2::new(rect.min.x + prog_pad, py),
                        Pos2::new(rect.min.x + prog_pad + max_pw * remaining, py),
                    ],
                    Stroke::new(
                        1.5_f32,
                        Color32::from_rgba_unmultiplied(
                            dot_col.r(),
                            dot_col.g(),
                            dot_col.b(),
                            (150.0 * alpha).round() as u8,
                        ),
                    ),
                );
            }

            let inner = Rect::from_min_max(
                Pos2::new(rect.min.x + 26.0, rect.min.y + 6.0),
                Pos2::new(rect.max.x - 14.0, rect.max.y - 6.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.vertical(|ui| {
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
            } else if state.annotate.active {
                state.annotate.active = false;
                state.annotate.draft = None;
            } else if state.grid_view_open {
                state.grid_view_open = false;
            } else if state.eyedropper_active {
                state.eyedropper_active = false;
                state.loupe_patch = None;
            } else if state.compare.active {
                state.compare.active = false;
            } else if state.show_adjust_panel {
                state.show_adjust_panel = false;
            } else if state.slideshow_active {
                state.slideshow_active = false;
            } else if state.show_settings
                || state.show_hotkeys
                || state.show_more_menu
                || state.context_menu_pos.is_some()
                || state.rename_dialog.open
                || state.resize_dialog.open
            {
                state.show_settings = false;
                state.show_hotkeys = false;
                state.show_more_menu = false;
                state.context_menu_pos = None;
                state.rename_dialog.open = false;
                state.resize_dialog.open = false;
            } else if state.fullscreen {
                state.pending_fullscreen_toggle = true;
            } else if state.active_is_clipboard() {
                state.dismiss_clipboard_image(renderer);
            }
            return;
        }

        if state.annotate.active {
            if (i.key_pressed(egui::Key::Z) && i.modifiers.ctrl && i.modifiers.shift)
                || (i.key_pressed(egui::Key::Y) && i.modifiers.ctrl)
            {
                state.action_redo();
            } else if i.key_pressed(egui::Key::Z) && i.modifiers.ctrl {
                state.action_undo();
            } else if i.key_pressed(egui::Key::C) && i.modifiers.ctrl {
                state.action_copy_annotated();
            }
            return;
        }

        if state.has_image()
            && ((i.key_pressed(egui::Key::Z) && i.modifiers.ctrl && i.modifiers.shift)
                || (i.key_pressed(egui::Key::Y) && i.modifiers.ctrl))
        {
            state.action_redo();
            return;
        }
        if state.has_image() && i.key_pressed(egui::Key::Z) && i.modifiers.ctrl {
            state.action_undo();
            return;
        }

        if i.key_pressed(egui::Key::V) && i.modifiers.ctrl {
            state.action_paste_from_clipboard(renderer);
            return;
        }
        if i.key_pressed(egui::Key::T) && i.modifiers.ctrl {
            state.action_toggle_always_on_top();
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
        } else if i.key_pressed(egui::Key::K) && !i.modifiers.ctrl {
            state.toggle_eyedropper();
        } else if i.key_pressed(egui::Key::G) && !i.modifiers.ctrl && state.has_image() {
            state.grid_view_open = !state.grid_view_open;
            state.notify_interaction();
        } else if i.key_pressed(egui::Key::M) && !i.modifiers.ctrl && state.has_image() {
            state.action_toggle_compare();
        } else if i.key_pressed(egui::Key::A) && !i.modifiers.ctrl && state.has_image() {
            state.show_adjust_panel = !state.show_adjust_panel;
            state.notify_interaction();
        } else if i.key_pressed(egui::Key::D) && !i.modifiers.ctrl && state.has_image() {
            state.action_enter_annotate_mode(stage_size);
        } else if i.key_pressed(egui::Key::P) && !i.modifiers.ctrl && state.has_image() {
            state.action_toggle_favorite();
        } else if i.key_pressed(egui::Key::F5) && state.has_image() {
            state.action_toggle_slideshow();
        } else if i.key_pressed(egui::Key::S) && i.modifiers.ctrl && i.modifiers.shift && state.has_image() {
            state.action_open_resize_dialog();
        } else if i.key_pressed(egui::Key::S) && i.modifiers.ctrl && !i.modifiers.shift && state.has_image() {
            state.action_save_graded_copy();
        } else if i.key_pressed(egui::Key::W) && i.modifiers.ctrl && state.has_image() {
            state.action_close_image(renderer);
        } else if i.key_pressed(egui::Key::Comma)
            && state.active_image.as_ref().is_some_and(|img| img.is_animated())
        {
            state.action_step_anim_frame(-1, renderer);
        } else if i.key_pressed(egui::Key::Period)
            && state.active_image.as_ref().is_some_and(|img| img.is_animated())
        {
            state.action_step_anim_frame(1, renderer);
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

/// Clean Neo Glass labeled toggle switch row (e.g. Compact Mode inside Inspector customization).
fn glass_toggle_row(
    ui: &mut Ui,
    id_salt: &str,
    label: &str,
    on: bool,
    pal: &NeoGlassPalette,
) -> bool {
    let avail_w = ui.available_width().max(120.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, 24.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let t = ui
        .ctx()
        .animate_bool_responsive(ui.make_persistent_id(id_salt), on);
    let p = ui.painter();

    let galley = p.layout_no_wrap(
        label.to_owned(),
        FontId::new(11.5, FontFamily::Proportional),
        if resp.hovered() || on {
            pal.text_primary
        } else {
            pal.text_secondary
        },
    );
    p.galley(
        Pos2::new(rect.min.x, (rect.center().y - galley.size().y * 0.5).round()),
        galley,
        pal.text_secondary,
    );

    let track_w = 32.0_f32;
    let track_h = 18.0_f32;
    let track = Rect::from_min_size(
        Pos2::new((rect.max.x - track_w).round(), (rect.center().y - track_h * 0.5).round()),
        Vec2::new(track_w, track_h),
    );
    let track_fill = if on { pal.accent_soft } else { pal.pill_fill };
    let track_stroke = if on {
        pal.accent
    } else if resp.hovered() {
        pal.border_hover
    } else {
        pal.border_subtle
    };
    p.rect_filled(track, CornerRadius::same(9), track_fill);
    p.rect_stroke(
        track,
        CornerRadius::same(9),
        Stroke::new(1.0_f32, track_stroke),
        StrokeKind::Inside,
    );

    let knob_r = 6.0_f32;
    let knob_x = track.min.x + 9.0 + t * (track_w - 18.0);
    let knob_col = if on { pal.accent } else { pal.text_muted };
    p.circle_filled(Pos2::new(knob_x, track.center().y), knob_r, knob_col);

    resp.clicked()
}

/// Compact collapsible Neo Glass card used for each module inside the Inspector drawer.
#[allow(clippy::too_many_arguments)]
fn inspector_collapsible_card(
    ui: &mut Ui,
    id_salt: &str,
    title: &str,
    summary: &str,
    open: &mut bool,
    compact: bool,
    pal: &NeoGlassPalette,
    add_contents: impl FnOnce(&mut Ui),
) {
    let margin = if compact {
        egui::Margin::symmetric(11, 8)
    } else {
        egui::Margin::symmetric(13, 10)
    };
    egui::Frame::new()
        .fill(pal.card_fill)
        .stroke(Stroke::new(1.0_f32, pal.border_subtle))
        .corner_radius(CornerRadius::same(11))
        .inner_margin(margin)
        .show(ui, |ui| {
            let avail_w = ui.available_width().max(120.0);
            ui.set_width(avail_w);

            let header_h = if compact { 20.0 } else { 22.0 };
            let (hdr_rect, hdr_resp) =
                ui.allocate_exact_size(Vec2::new(avail_w, header_h), Sense::click());
            if hdr_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if hdr_resp.clicked() {
                *open = !*open;
            }

            let open_t = ui
                .ctx()
                .animate_bool_responsive(ui.make_persistent_id((id_salt, "open")), *open);
            let p = ui.painter();

            // Animated rotating chevron
            let chev_c = Pos2::new(hdr_rect.min.x + 5.0, hdr_rect.center().y);
            let angle = open_t * std::f32::consts::FRAC_PI_2;
            let cos_a = angle.cos();
            let sin_a = angle.sin();
            let rot = |dx: f32, dy: f32| -> Pos2 {
                Pos2::new(
                    chev_c.x + dx * cos_a - dy * sin_a,
                    chev_c.y + dx * sin_a + dy * cos_a,
                )
            };
            let chev_col = if hdr_resp.hovered() {
                pal.text_primary
            } else {
                pal.text_muted
            };
            p.add(Shape::line(
                vec![rot(-1.8, -3.4), rot(2.2, 0.0), rot(-1.8, 3.4)],
                Stroke::new(1.4_f32, chev_col),
            ));

            let title_col = if hdr_resp.hovered() {
                pal.text_primary
            } else {
                pal.text_secondary
            };
            let title_galley = p.layout_no_wrap(
                title.to_owned(),
                FontId::new(11.5, FontFamily::Proportional),
                title_col,
            );
            let title_x = hdr_rect.min.x + 15.0;
            p.galley(
                Pos2::new(
                    title_x.round(),
                    (hdr_rect.center().y - title_galley.size().y * 0.5).round(),
                ),
                title_galley.clone(),
                title_col,
            );

            // Show compact right-aligned summary when collapsed
            if !*open && !summary.is_empty() {
                let sum_clip = Rect::from_min_max(
                    Pos2::new((title_x + title_galley.size().x + 8.0).min(hdr_rect.max.x), hdr_rect.min.y),
                    hdr_rect.max,
                );
                if sum_clip.width() > 24.0 {
                    let sum_galley = p.layout_no_wrap(
                        summary.to_owned(),
                        FontId::new(10.5, FontFamily::Proportional),
                        pal.text_muted,
                    );
                    let sx = (hdr_rect.max.x - sum_galley.size().x).max(sum_clip.min.x);
                    p.with_clip_rect(sum_clip).galley(
                        Pos2::new(
                            sx.round(),
                            (hdr_rect.center().y - sum_galley.size().y * 0.5).round(),
                        ),
                        sum_galley,
                        pal.text_muted,
                    );
                }
            }

            if *open {
                ui.add_space(if compact { 4.0 } else { 6.0 });
                add_contents(ui);
            }
        });
}

/// Sleek 3-segment visual tone distribution bar (Shadows · Midtones · Highlights).
fn draw_tone_balance_bar(
    ui: &mut Ui,
    hist: &HistogramData,
    s: &crate::i18n::Strings,
    pal: &NeoGlassPalette,
) {
    let avail_w = ui.available_width().max(120.0);
    let (bar_rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, 6.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(bar_rect, CornerRadius::same(3), pal.pill_fill);

    let sh = hist.shadows_pct.clamp(0.0, 1.0);
    let mid = hist.midtones_pct.clamp(0.0, 1.0);
    let hi = hist.highlights_pct.clamp(0.0, 1.0);
    let total = (sh + mid + hi).max(0.0001);
    let w_sh = bar_rect.width() * (sh / total);
    let w_mid = bar_rect.width() * (mid / total);

    let col_sh = if pal.is_light {
        Color32::from_rgb(71, 85, 105)
    } else {
        Color32::from_rgb(56, 68, 92)
    };
    let col_mid = if pal.is_light {
        Color32::from_rgb(132, 148, 170)
    } else {
        Color32::from_rgb(122, 138, 164)
    };
    let col_hi = pal.accent;

    let mut x = bar_rect.min.x;
    if w_sh > 0.5 {
        p.rect_filled(
            Rect::from_min_size(Pos2::new(x, bar_rect.min.y), Vec2::new(w_sh, bar_rect.height())),
            CornerRadius::same(3),
            col_sh,
        );
        x += w_sh;
    }
    if w_mid > 0.5 {
        p.rect_filled(
            Rect::from_min_size(Pos2::new(x, bar_rect.min.y), Vec2::new(w_mid, bar_rect.height())),
            CornerRadius::ZERO,
            col_mid,
        );
        x += w_mid;
    }
    let w_hi = (bar_rect.max.x - x).max(0.0);
    if w_hi > 0.5 {
        p.rect_filled(
            Rect::from_min_size(Pos2::new(x, bar_rect.min.y), Vec2::new(w_hi, bar_rect.height())),
            CornerRadius::same(3),
            col_hi,
        );
    }

    let sh_i = (sh * 100.0).round() as i32;
    let mid_i = (mid * 100.0).round() as i32;
    let hi_i = (hi * 100.0).round() as i32;
    let label_str = format!(
        "{} {sh_i}% · {} {mid_i}% · {} {hi_i}%",
        s.tone_shadows(),
        s.tone_midtones(),
        s.tone_highlights()
    );
    resp.on_hover_text(&label_str);

    ui.add_space(2.0);
    ui.label(
        RichText::new(label_str)
            .color(pal.text_muted)
            .size(10.0),
    );
}

fn inspector_row_h(
    ui: &mut Ui,
    key: &str,
    value: &str,
    tooltip: Option<&str>,
    row_h: f32,
    pal: &NeoGlassPalette,
) {
    let _ = inspector_row_inner(ui, key, value, tooltip, row_h, false, pal);
}

fn inspector_row_clickable(
    ui: &mut Ui,
    key: &str,
    value: &str,
    tooltip: Option<&str>,
    row_h: f32,
    pal: &NeoGlassPalette,
) -> bool {
    inspector_row_inner(ui, key, value, tooltip, row_h, true, pal)
}

fn inspector_row_inner(
    ui: &mut Ui,
    key: &str,
    value: &str,
    tooltip: Option<&str>,
    row_h: f32,
    clickable: bool,
    pal: &NeoGlassPalette,
) -> bool {
    let avail_w = ui.available_width().max(120.0);
    let sense = if clickable {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, row_h), sense);
    if clickable && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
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
    let max_chars = ((val_clip.width() / 6.2).floor() as usize).clamp(10, 64);
    let display = truncate_middle(value, max_chars);
    let val_col = if clickable && resp.hovered() {
        pal.accent
    } else {
        pal.text_primary
    };
    let val_galley = p.layout_no_wrap(display.clone(), font, val_col);
    let val_x = (rect.max.x - val_galley.size().x).max(val_clip.min.x).round();
    p.with_clip_rect(val_clip).galley(
        Pos2::new(val_x, (rect.center().y - val_galley.size().y * 0.5).round()),
        val_galley,
        val_col,
    );

    let clicked = clickable && resp.clicked();
    if let Some(tip) = tooltip {
        if !tip.is_empty() && (clickable || display != value || tip != value) {
            resp.on_hover_text(tip);
        }
    } else if display != value {
        resp.on_hover_text(value);
    }
    clicked
}

/// Interactive dominant color palette swatches inside the Inspector.
/// In wide layout (`>= 364px`), displays crisp `#HEX` and coverage `%` under each swatch.
fn draw_color_palette_swatches(
    ui: &mut Ui,
    colors: &[DominantColor],
    hint: &str,
    wide_layout: bool,
    pal: &NeoGlassPalette,
) -> Option<[u8; 3]> {
    let avail_w = ui.available_width().max(120.0);
    let count = colors.len().min(6);
    if count == 0 {
        return None;
    }
    let gap = 6.0_f32;
    let swatch_h = if wide_layout { 24.0_f32 } else { 22.0_f32 };
    let total_h = if wide_layout { swatch_h + 15.0 } else { swatch_h };
    let swatch_w = ((avail_w - gap * (count as f32 - 1.0)) / count as f32).max(24.0);
    let (group_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, total_h), Sense::hover());

    let mut clicked = None;
    for (i, dc) in colors.iter().take(count).enumerate() {
        let rgb = dc.rgb;
        let x = group_rect.min.x + (i as f32) * (swatch_w + gap);
        let cell_rect = Rect::from_min_size(
            Pos2::new(x.round(), group_rect.min.y),
            Vec2::new(swatch_w.floor(), total_h),
        );
        let sw_rect = Rect::from_min_size(
            Pos2::new(x.round(), group_rect.min.y),
            Vec2::new(swatch_w.floor(), swatch_h),
        );
        let resp = ui.interact(cell_rect, ui.make_persistent_id(("pal_sw", i)), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        let cr = CornerRadius::same(6);
        let p = ui.painter();
        p.rect_filled(sw_rect, cr, col);
        p.rect_stroke(
            sw_rect,
            cr,
            Stroke::new(
                if resp.hovered() { 1.4_f32 } else { 1.0_f32 },
                if resp.hovered() { pal.accent } else { pal.border_subtle },
            ),
            StrokeKind::Inside,
        );

        let hex = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
        if wide_layout {
            let lbl = if swatch_w >= 56.0 {
                hex.clone()
            } else {
                format!("{:.0}%", dc.share_pct)
            };
            p.with_clip_rect(cell_rect).text(
                Pos2::new(sw_rect.center().x, sw_rect.max.y + 3.0),
                Align2::CENTER_TOP,
                lbl,
                FontId::new(9.5, FontFamily::Monospace),
                if resp.hovered() {
                    pal.text_primary
                } else {
                    pal.text_muted
                },
            );
        }

        let (h, sat, l) = rgb_to_hsl(rgb[0], rgb[1], rgb[2]);
        if resp.clicked() {
            clicked = Some(rgb);
        }
        resp.on_hover_text(format!(
            "{hex} ({:.0}%)\nRGB({}, {}, {}) · HSL({h}°, {sat}%, {l}%)\n{hint}",
            dc.share_pct, rgb[0], rgb[1], rgb[2]
        ));
    }
    clicked
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (u16, u8, u8) {
    let rf = f32::from(r) / 255.0;
    let gf = f32::from(g) / 255.0;
    let bf = f32::from(b) / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let l = (max + min) * 0.5;
    let d = max - min;
    if d < 1e-5 {
        return (0, 0, (l * 100.0).round() as u8);
    }
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if (max - rf).abs() < 1e-5 {
        ((gf - bf) / d + if gf < bf { 6.0 } else { 0.0 }) * 60.0
    } else if (max - gf).abs() < 1e-5 {
        ((bf - rf) / d + 2.0) * 60.0
    } else {
        ((rf - gf) / d + 4.0) * 60.0
    };
    (
        (h.round() as u16) % 360,
        (s * 100.0).round() as u8,
        (l * 100.0).round() as u8,
    )
}

fn rgb_to_cmyk(r: u8, g: u8, b: u8) -> (u8, u8, u8, u8) {
    let rf = f32::from(r) / 255.0;
    let gf = f32::from(g) / 255.0;
    let bf = f32::from(b) / 255.0;
    let k = 1.0 - rf.max(gf).max(bf);
    if k >= 0.9999 {
        return (0, 0, 0, 100);
    }
    let inv = 1.0 - k;
    let c = ((1.0 - rf - k) / inv * 100.0).round() as u8;
    let m = ((1.0 - gf - k) / inv * 100.0).round() as u8;
    let y = ((1.0 - bf - k) / inv * 100.0).round() as u8;
    let kp = (k * 100.0).round() as u8;
    (c, m, y, kp)
}

fn format_print_cm_300dpi(w: u32, h: u32) -> String {
    let cm_w = (f64::from(w) / 300.0) * 2.54;
    let cm_h = (f64::from(h) / 300.0) * 2.54;
    format!("{cm_w:.1} × {cm_h:.1} cm")
}

fn format_print_in_300dpi(w: u32, h: u32) -> String {
    let in_w = f64::from(w) / 300.0;
    let in_h = f64::from(h) / 300.0;
    format!("{in_w:.1} × {in_h:.1} in")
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
