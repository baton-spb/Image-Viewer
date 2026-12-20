//! Modular Neo Glass overlays for Image-Viewer's advanced studio tools:
//! - Folder Grid Gallery (sorting, search, favorites, batch favorites export)
//! - Split "Before / After" Compare curtain
//! - Real-time GPU Color Grading drawer
//! - Direct-manipulation Screenshot Annotations & Privacy Blur
//! - Resize & Compress modal with live exact file-size estimation
//! - Floating Slideshow status & interval pill

use egui::{
    Align, Align2, Area, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Id, Layout, Order,
    Pos2, Rect, RichText, ScrollArea, Sense, Shape, Stroke, StrokeKind, Vec2, epaint::RectShape,
};
use viewer_core::{AnnotationItem, AnnotationTool, ExportFormat, SortOrder};

use crate::icons::{Icon, paint_icon};
use crate::state::{CompareMode, ViewerState};
use crate::theme::{
    NeoGlassPalette, glass_badge, glass_button, glass_pill_wrap, glass_section_card,
    glass_slider_f32, paint_glass_surface,
};

/// Responsive Neo Glass Folder Grid Gallery overlay (`G` hotkey).
pub fn draw_grid_gallery_overlay(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
) {
    let s = state.strings();
    let pad = 20.0_f32;
    let rect = screen.shrink(pad);

    let mut select_idx: Option<usize> = None;
    let mut toggle_fav_path: Option<std::path::PathBuf> = None;
    let mut sort_req: Option<SortOrder> = None;
    let mut export_fav_req = false;
    let mut close_req = false;
    let mut visible_indices = Vec::new();

    Area::new(Id::new("neo_glass_grid_gallery"))
        .order(Order::Tooltip)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            paint_glass_surface(ui.painter(), rect, 16.0, pal, true);

            // Header bar
            let hdr_h = 52.0;
            let hdr_rect = Rect::from_min_size(
                Pos2::new(rect.min.x + 18.0, rect.min.y + 8.0),
                Vec2::new(rect.width() - 36.0, hdr_h - 8.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(hdr_rect), |ui| {
                ui.horizontal_centered(|ui| {
                    let (gr_ic, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    paint_icon(ui.painter(), gr_ic, Icon::Grid, pal.accent);
                    ui.label(
                        RichText::new(s.grid_title())
                            .color(pal.text_primary)
                            .strong()
                            .size(16.0),
                    );
                    glass_badge(ui, &format!("{}", state.entries.len()), true, pal);

                    // Search box
                    ui.add_space(8.0);
                    let search_w = (rect.width() * 0.22).clamp(130.0, 220.0);
                    ui.add_sized(
                        Vec2::new(search_w, 26.0),
                        egui::TextEdit::singleline(&mut state.grid_search)
                            .hint_text(s.grid_search_placeholder()),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if glass_button(ui, s.btn_done(), false, "Esc", pal).clicked() {
                            close_req = true;
                        }
                        let fav_count = state
                            .entries
                            .iter()
                            .filter(|e| state.settings.is_favorite(&e.path))
                            .count();
                        if fav_count > 0
                            && glass_button(
                                ui,
                                &format!("{} ({fav_count})", s.grid_export_favorites()),
                                false,
                                s.tip_grid_export_favs(),
                                pal,
                            )
                            .clicked()
                        {
                            export_fav_req = true;
                        }
                    });
                });
            });

            // Filter & Sort strip
            let bar_y = (rect.min.y + hdr_h + 2.0).round();
            let bar_h = 34.0;
            let bar_rect = Rect::from_min_size(
                Pos2::new(rect.min.x + 18.0, bar_y),
                Vec2::new(rect.width() - 36.0, bar_h),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(bar_rect), |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if glass_button(
                        ui,
                        s.grid_all(),
                        !state.grid_filter_favorites,
                        s.tip_grid_all(),
                        pal,
                    )
                    .clicked()
                    {
                        state.grid_filter_favorites = false;
                    }
                    if glass_button(
                        ui,
                        s.grid_favorites(),
                        state.grid_filter_favorites,
                        s.tip_grid_favorites(),
                        pal,
                    )
                    .clicked()
                    {
                        state.grid_filter_favorites = true;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let cur_sort = state.settings.sort_order;
                        if glass_button(
                            ui,
                            s.sort_size(),
                            cur_sort == SortOrder::SizeDesc,
                            s.tip_sort_size(),
                            pal,
                        )
                        .clicked()
                        {
                            sort_req = Some(SortOrder::SizeDesc);
                        }
                        if glass_button(
                            ui,
                            s.sort_date(),
                            cur_sort == SortOrder::ModifiedDesc,
                            s.tip_sort_date(),
                            pal,
                        )
                        .clicked()
                        {
                            sort_req = Some(SortOrder::ModifiedDesc);
                        }
                        if glass_button(
                            ui,
                            s.sort_name_asc(),
                            cur_sort == SortOrder::NameAsc,
                            s.tip_sort_name(),
                            pal,
                        )
                        .clicked()
                        {
                            sort_req = Some(SortOrder::NameAsc);
                        }
                    });
                });
            });

            let div_y = (bar_y + bar_h + 4.0).round();
            ui.painter().line_segment(
                [
                    Pos2::new(rect.min.x + 1.0, div_y),
                    Pos2::new(rect.max.x - 1.0, div_y),
                ],
                Stroke::new(1.0_f32, pal.divider),
            );

            // Responsive thumbnail grid body
            let body_rect = Rect::from_min_max(
                Pos2::new(rect.min.x + 16.0, div_y + 10.0),
                Pos2::new(rect.max.x - 10.0, rect.max.y - 14.0),
            );
            let query = state.grid_search.trim().to_lowercase();
            let filtered: Vec<usize> = state
                .entries
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    if state.grid_filter_favorites && !state.settings.is_favorite(&e.path) {
                        return false;
                    }
                    if !query.is_empty() && !e.file_name.to_lowercase().contains(&query) {
                        return false;
                    }
                    true
                })
                .map(|(i, _)| i)
                .collect();

            ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let avail_w = (ui.available_width() - 10.0).max(200.0);
                        let gap = 10.0_f32;
                        let cols = ((avail_w + gap) / 168.0).floor().max(2.0) as usize;
                        let card_w = ((avail_w - gap * (cols as f32 - 1.0)) / cols as f32).floor();
                        let thumb_h = (card_w * 0.66).clamp(84.0, 140.0).round();
                        let card_h = thumb_h + 28.0;

                        for row_chunk in filtered.chunks(cols) {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                for &idx in row_chunk {
                                    let entry = &state.entries[idx];
                                    let is_active = idx == state.active_index;
                                    let is_fav = state.settings.is_favorite(&entry.path);
                                    let (card_r, resp) = ui.allocate_exact_size(
                                        Vec2::new(card_w, card_h),
                                        Sense::click(),
                                    );
                                    if ui.is_rect_visible(card_r.expand(card_h * 2.0)) {
                                        visible_indices.push(idx);
                                    }
                                    if resp.hovered() {
                                        ctx.set_cursor_icon(CursorIcon::PointingHand);
                                    }
                                    let p = ui.painter();
                                    let cr = CornerRadius::same(10);
                                    p.rect_filled(card_r, cr, pal.card_fill);

                                    let img_r = Rect::from_min_size(
                                        Pos2::new(card_r.min.x + 4.0, card_r.min.y + 4.0),
                                        Vec2::new(card_w - 8.0, thumb_h - 4.0),
                                    );
                                    if let Some(tex) = state.thumb_textures.get(&entry.path) {
                                        let uv = aspect_cover_uv(tex.size_vec2(), img_r.size());
                                        p.add(
                                            RectShape::filled(
                                                img_r,
                                                CornerRadius::same(7),
                                                Color32::WHITE,
                                            )
                                            .with_texture(tex.id(), uv),
                                        );
                                    } else {
                                        p.rect_filled(img_r, CornerRadius::same(7), pal.pill_fill);
                                        p.text(
                                            img_r.center(),
                                            Align2::CENTER_CENTER,
                                            entry.format.display_badge(),
                                            FontId::new(11.0, FontFamily::Monospace),
                                            pal.text_muted,
                                        );
                                    }

                                    // Star favorite button in top-right of tile
                                    let star_r = Rect::from_min_size(
                                        Pos2::new(img_r.max.x - 24.0, img_r.min.y + 4.0),
                                        Vec2::splat(20.0),
                                    );
                                    let star_resp = ui.interact(
                                        star_r,
                                        ui.make_persistent_id(("grid_fav", idx)),
                                        Sense::click(),
                                    );
                                    if is_fav || resp.hovered() || star_resp.hovered() {
                                        p.rect_filled(
                                            star_r,
                                            CornerRadius::same(6),
                                            Color32::from_rgba_unmultiplied(15, 20, 30, 155),
                                        );
                                        paint_icon(
                                            p,
                                            Rect::from_center_size(
                                                star_r.center(),
                                                Vec2::splat(12.0),
                                            ),
                                            if is_fav {
                                                Icon::StarFilled
                                            } else {
                                                Icon::Star
                                            },
                                            if is_fav {
                                                Color32::from_rgb(245, 190, 65)
                                            } else {
                                                Color32::WHITE
                                            },
                                        );
                                    }
                                    if star_resp.clicked() {
                                        toggle_fav_path = Some(entry.path.clone());
                                    } else if resp.clicked() {
                                        select_idx = Some(idx);
                                    }

                                    // Filename label clipped cleanly
                                    let lbl_clip = Rect::from_min_max(
                                        Pos2::new(card_r.min.x + 8.0, img_r.max.y + 4.0),
                                        Pos2::new(card_r.max.x - 8.0, card_r.max.y - 3.0),
                                    );
                                    p.with_clip_rect(lbl_clip).text(
                                        Pos2::new(lbl_clip.min.x, lbl_clip.center().y),
                                        Align2::LEFT_CENTER,
                                        &entry.file_name,
                                        FontId::new(11.0, FontFamily::Proportional),
                                        if is_active {
                                            pal.accent
                                        } else {
                                            pal.text_primary
                                        },
                                    );

                                    let border = if is_active {
                                        Stroke::new(1.6_f32, pal.accent)
                                    } else if resp.hovered() {
                                        Stroke::new(1.1_f32, pal.border_hover)
                                    } else {
                                        Stroke::new(0.8_f32, pal.border_subtle)
                                    };
                                    p.rect_stroke(card_r, cr, border, StrokeKind::Inside);
                                }
                            });
                            ui.add_space(gap);
                        }
                    });
            });
        });

    if !visible_indices.is_empty() {
        state.visible_thumb_indices = visible_indices;
    }
    if let Some(p) = toggle_fav_path {
        state.settings.toggle_favorite(&p);
        state.save_settings();
    }
    if let Some(order) = sort_req {
        state.action_set_sort_order(order);
    }
    if export_fav_req {
        state.action_export_favorites();
    }
    if let Some(idx) = select_idx {
        state.select_index(idx);
        state.grid_view_open = false;
    }
    if close_req {
        state.grid_view_open = false;
    }
}

/// Interactive Split "Before / After" (current image edits vs original) AND "Two Files"
/// Compare Curtain overlay (`M` hotkey).
pub fn draw_compare_overlay(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
) -> bool {
    let s = state.strings();
    let split_x = (screen.min.x + screen.width() * state.compare.split_t.clamp(0.05, 0.95)).round();
    let mut hovered = false;

    let bar_h = 40.0_f32;
    let bar_bottom_margin = 16.0 + 70.0 * state.filmstrip_anim;
    let bar_top_y = (screen.max.y - bar_h - bar_bottom_margin).round();
    let curtain_top_y = (screen.min.y + 62.0).round();
    // Stop curtain cleanly ABOVE the bottom compare bar so it never slices through controls!
    let curtain_bottom_y = (bar_top_y - 10.0).max(curtain_top_y + 80.0).round();

    // Interactive curtain handle
    let handle_rect = Rect::from_min_max(
        Pos2::new(split_x - 12.0, curtain_top_y),
        Pos2::new(split_x + 12.0, curtain_bottom_y),
    );
    Area::new(Id::new("neo_glass_compare_curtain"))
        .order(Order::Middle)
        .fixed_pos(handle_rect.min)
        .show(ctx, |ui| {
            let (r, resp) = ui.allocate_exact_size(handle_rect.size(), Sense::drag());
            let active = resp.hovered() || resp.dragged();
            if active {
                hovered = true;
                ctx.set_cursor_icon(CursorIcon::ResizeHorizontal);
            }
            if resp.dragged()
                && let Some(ptr) = ctx.pointer_interact_pos()
            {
                state.compare.split_t =
                    ((ptr.x - screen.min.x) / screen.width().max(1.0)).clamp(0.05, 0.95);
                state.compare.dragging = true;
                state.notify_interaction();
            } else if resp.drag_stopped() {
                state.compare.dragging = false;
            }

            let p = ui.painter();
            let line_col = if active { pal.accent } else { Color32::WHITE };
            p.line_segment(
                [Pos2::new(split_x, r.min.y), Pos2::new(split_x, r.max.y)],
                Stroke::new(2.0_f32, line_col),
            );
            let knob = Rect::from_center_size(Pos2::new(split_x, r.center().y), Vec2::splat(28.0));
            paint_glass_surface(p, knob, 14.0, pal, active);
            p.text(
                knob.center(),
                Align2::CENTER_CENTER,
                "<>",
                FontId::new(10.5, FontFamily::Monospace),
                line_col,
            );
            resp.on_hover_text(s.compare_hint());
        });

    // Subtle floating left/right side badges ("После" / "Оригинал" or "A" / "B") right next to divider
    let (left_lbl, right_lbl) = match state.compare.mode {
        CompareMode::BeforeAfter => (s.compare_badge_after(), s.compare_badge_before()),
        CompareMode::TwoFiles => ("A", "B"),
    };
    let tag_y = curtain_top_y + 10.0;
    if split_x - 86.0 > screen.min.x + 16.0 {
        let lr = Rect::from_min_size(Pos2::new(split_x - 84.0, tag_y), Vec2::new(72.0, 24.0));
        Area::new(Id::new("neo_glass_cmp_tag_l"))
            .order(Order::Foreground)
            .interactable(false)
            .fixed_pos(lr.min)
            .show(ctx, |ui| {
                paint_glass_surface(ui.painter(), lr, 8.0, pal, true);
                ui.painter().text(
                    lr.center(),
                    Align2::CENTER_CENTER,
                    left_lbl,
                    FontId::new(11.0, FontFamily::Proportional),
                    pal.accent,
                );
            });
    }
    if split_x + 86.0 < screen.max.x - 16.0 {
        let rr = Rect::from_min_size(Pos2::new(split_x + 12.0, tag_y), Vec2::new(72.0, 24.0));
        Area::new(Id::new("neo_glass_cmp_tag_r"))
            .order(Order::Foreground)
            .interactable(false)
            .fixed_pos(rr.min)
            .show(ctx, |ui| {
                paint_glass_surface(ui.painter(), rr, 8.0, pal, true);
                ui.painter().text(
                    rr.center(),
                    Align2::CENTER_CENTER,
                    right_lbl,
                    FontId::new(11.0, FontFamily::Proportional),
                    pal.text_primary,
                );
            });
    }

    // Bottom floating Compare control pill (Mode toggle: Before/After vs Two Files + Done)
    let has_two = state.entries.len() >= 2;
    let is_two_files = state.compare.mode == CompareMode::TwoFiles && has_two;
    let b_idx = state
        .compare
        .second_index
        .min(state.entries.len().saturating_sub(1));
    let name_b = state
        .entries
        .get(b_idx)
        .map(|e| e.file_name.clone())
        .unwrap_or_else(|| "B".to_owned());

    let bar_w = (if is_two_files {
        530.0_f32
    } else if has_two {
        340.0_f32
    } else {
        244.0_f32
    })
    .min(screen.width() - 32.0);
    let bar_rect = Rect::from_min_size(
        Pos2::new((screen.center().x - bar_w * 0.5).round(), bar_top_y),
        Vec2::new(bar_w, bar_h),
    );
    Area::new(Id::new("neo_glass_compare_bar"))
        .order(Order::Foreground)
        .fixed_pos(bar_rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(bar_rect.size());
            ui.set_max_size(bar_rect.size());
            paint_glass_surface(ui.painter(), bar_rect, 11.0, pal, true);
            if ui.rect_contains_pointer(bar_rect) {
                hovered = true;
            }
            let inner = bar_rect.shrink2(Vec2::new(10.0, 5.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let (cmp_ic, _) = ui.allocate_exact_size(Vec2::splat(15.0), Sense::hover());
                    paint_icon(ui.painter(), cmp_ic, Icon::SplitCompare, pal.accent);

                    if glass_button(
                        ui,
                        s.compare_mode_before_after(),
                        state.compare.mode == CompareMode::BeforeAfter,
                        s.tip_compare_before_after(),
                        pal,
                    )
                    .clicked()
                    {
                        state.compare.mode = CompareMode::BeforeAfter;
                    }

                    if has_two
                        && glass_button(
                            ui,
                            s.compare_mode_two_files(),
                            is_two_files,
                            s.tip_compare_two_files(),
                            pal,
                        )
                        .clicked()
                    {
                        state.compare.mode = CompareMode::TwoFiles;
                        if state.compare.second_index == state.active_index {
                            state.compare.second_index =
                                (state.active_index + 1) % state.entries.len();
                        }
                    }

                    if is_two_files {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("<").size(10.5).color(pal.text_primary),
                                )
                                .fill(pal.pill_fill)
                                .corner_radius(CornerRadius::same(5)),
                            )
                            .on_hover_text(s.tip_prev())
                            .clicked()
                        {
                            let len = state.entries.len();
                            state.compare.second_index = (b_idx + len - 1) % len;
                        }
                        ui.label(
                            RichText::new(truncate_short(&name_b, 14))
                                .color(pal.text_primary)
                                .size(11.5),
                        );
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(">").size(10.5).color(pal.text_primary),
                                )
                                .fill(pal.pill_fill)
                                .corner_radius(CornerRadius::same(5)),
                            )
                            .on_hover_text(s.tip_next())
                            .clicked()
                        {
                            state.compare.second_index = (b_idx + 1) % state.entries.len();
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if glass_button(ui, s.btn_done(), false, s.compare_hint(), pal).clicked() {
                            state.compare.active = false;
                        }
                    });
                });
            });
        });

    hovered
}

/// Real-time GPU Color Grading drawer (`A` hotkey) floating on the left side with smooth slide-in.
pub fn draw_color_grade_drawer(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    base_pal: &NeoGlassPalette,
) -> bool {
    let anim = state.adjust_anim.clamp(0.0, 1.0);
    if anim <= 0.01 {
        return false;
    }
    let pal = &NeoGlassPalette::resolve(
        base_pal.is_light,
        state.settings.glass_opacity,
        state.hud_alpha * anim,
    );
    let s = state.strings();
    let drawer_w = 286.0_f32.min(screen.width() - 32.0);
    let drawer_h = 374.0_f32.min(screen.height() - 120.0);
    let slide_x = ((1.0 - anim) * -18.0).round();
    let rect = Rect::from_min_size(
        Pos2::new(
            (screen.min.x + 14.0 + slide_x).round(),
            (screen.min.y + 62.0).round(),
        ),
        Vec2::new(drawer_w, drawer_h),
    );
    let mut hovered = false;
    let mut save_req = false;

    Area::new(Id::new("neo_glass_color_grade_drawer"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            paint_glass_surface(ui.painter(), rect, 14.0, pal, true);
            if ui.rect_contains_pointer(rect) {
                hovered = true;
            }

            let inner = rect.shrink2(Vec2::new(14.0, 12.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(s.grade_title())
                            .color(pal.text_primary)
                            .strong()
                            .size(13.5),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("×").size(12.0).color(pal.text_muted),
                                )
                                .fill(Color32::TRANSPARENT),
                            )
                            .on_hover_text("Esc")
                            .clicked()
                        {
                            state.show_adjust_panel = false;
                        }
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
                            .on_hover_text(s.insp_reset())
                            .clicked()
                        {
                            state.action_reset_color_grade();
                        }
                        if state.can_redo() {
                            let (rr, rresp) =
                                ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                            if rresp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            ui.painter().rect_filled(
                                rr,
                                CornerRadius::same(6),
                                if rresp.hovered() {
                                    pal.pill_hover
                                } else {
                                    pal.pill_fill
                                },
                            );
                            paint_icon(
                                ui.painter(),
                                Rect::from_center_size(rr.center(), Vec2::splat(13.0)),
                                Icon::Redo,
                                pal.text_primary,
                            );
                            if rresp.clicked() {
                                state.action_redo();
                            }
                            rresp.on_hover_text(s.tip_redo());
                        }
                        if state.can_undo() {
                            let (ur, uresp) =
                                ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                            if uresp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            ui.painter().rect_filled(
                                ur,
                                CornerRadius::same(6),
                                if uresp.hovered() {
                                    pal.pill_hover
                                } else {
                                    pal.pill_fill
                                },
                            );
                            paint_icon(
                                ui.painter(),
                                Rect::from_center_size(ur.center(), Vec2::splat(13.0)),
                                Icon::Undo,
                                pal.text_primary,
                            );
                            if uresp.clicked() {
                                state.action_undo();
                            }
                            uresp.on_hover_text(s.tip_undo());
                        }
                    });
                });

                ui.add_space(6.0);
                let before_sliders = state.current_edit_snapshot();
                let exp_txt = format!("{:+.2} EV", state.color_grade.exposure);
                let mut changed = glass_slider_f32(
                    ui,
                    "grade_exp",
                    s.grade_exposure(),
                    &exp_txt,
                    &mut state.color_grade.exposure,
                    -2.0..=2.0,
                    pal,
                );
                let con_txt = format!("{:+.0}%", state.color_grade.contrast * 100.0);
                changed |= glass_slider_f32(
                    ui,
                    "grade_con",
                    s.grade_contrast(),
                    &con_txt,
                    &mut state.color_grade.contrast,
                    -1.0..=1.0,
                    pal,
                );
                let sat_txt = format!("{:+.0}%", state.color_grade.saturation * 100.0);
                changed |= glass_slider_f32(
                    ui,
                    "grade_sat",
                    s.grade_saturation(),
                    &sat_txt,
                    &mut state.color_grade.saturation,
                    -1.0..=1.0,
                    pal,
                );
                let tmp_txt = format!("{:+.0}", state.color_grade.temperature * 100.0);
                changed |= glass_slider_f32(
                    ui,
                    "grade_tmp",
                    s.grade_temperature(),
                    &tmp_txt,
                    &mut state.color_grade.temperature,
                    -1.0..=1.0,
                    pal,
                );
                let shp_txt = format!("{:.0}%", state.color_grade.sharpness * 100.0);
                changed |= glass_slider_f32(
                    ui,
                    "grade_shp",
                    s.grade_sharpness(),
                    &shp_txt,
                    &mut state.color_grade.sharpness,
                    0.0..=1.0,
                    pal,
                );
                if changed && state.grade_drag_origin.is_none() {
                    state.grade_drag_origin = Some(before_sliders);
                }
                if !ctx.input(|i| i.pointer.any_down()) {
                    state.flush_grade_drag_history();
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let hold_resp = glass_button(
                        ui,
                        s.grade_before_after(),
                        state.adjust_hold_original,
                        s.tip_grade_hold_original(),
                        pal,
                    );
                    state.adjust_hold_original = hold_resp.is_pointer_button_down_on();
                    let split_active =
                        state.compare.active && state.compare.mode == CompareMode::BeforeAfter;
                    if glass_button(
                        ui,
                        s.compare_mode_before_after(),
                        split_active,
                        s.tip_grade_split(),
                        pal,
                    )
                    .clicked()
                    {
                        if split_active {
                            state.compare.active = false;
                        } else {
                            state.compare.active = true;
                            state.compare.mode = CompareMode::BeforeAfter;
                            state.compare.split_t = 0.5;
                        }
                    }
                });
                ui.add_space(6.0);
                if glass_button(ui, s.grade_save_copy(), true, s.tip_grade_save(), pal).clicked() {
                    save_req = true;
                }
            });
        });

    if save_req {
        state.action_save_graded_copy();
    }
    hovered
}

/// Samples an averaged opaque color from `frame` over a normalized displayed-image UV box,
/// accounting for non-destructive rotation and mirror flips so live Privacy Blur matches export 1:1.
#[allow(clippy::too_many_arguments)]
fn sample_display_uv_block(
    frame: &viewer_core::DecodedFrame,
    u0: f32,
    v0: f32,
    u1: f32,
    v1: f32,
    quarter_turns_cw: u8,
    flip_h: bool,
    flip_v: bool,
) -> Color32 {
    if frame.width == 0 || frame.height == 0 || frame.pixels.len() < 4 {
        return Color32::from_rgb(128, 128, 128);
    }
    let fw = frame.width as usize;
    let fh = frame.height as usize;
    let mut sum = [0u32; 3];
    let mut cnt = 0u32;

    // 3x3 stratified sample inside each mosaic block for accurate, ultra-fast (< 0.1 ms) averaging
    for sy_i in 0..3 {
        let v = v0 + (v1 - v0) * ((sy_i as f32 + 0.5) / 3.0);
        for sx_i in 0..3 {
            let u = u0 + (u1 - u0) * ((sx_i as f32 + 0.5) / 3.0);
            let mut sx = u - 0.5;
            let mut sy = v - 0.5;
            if flip_h {
                sx = -sx;
            }
            if flip_v {
                sy = -sy;
            }
            let (rx, ry) = match quarter_turns_cw % 4 {
                1 => (sy, -sx),
                2 => (-sx, -sy),
                3 => (-sy, sx),
                _ => (sx, sy),
            };
            let su = (rx + 0.5).clamp(0.0, 0.999_999);
            let sv = (ry + 0.5).clamp(0.0, 0.999_999);
            let px = ((su * fw as f32) as usize).min(fw - 1);
            let py = ((sv * fh as f32) as usize).min(fh - 1);
            let idx = (py * fw + px) * 4;
            if idx + 2 < frame.pixels.len() {
                sum[0] += u32::from(frame.pixels[idx]);
                sum[1] += u32::from(frame.pixels[idx + 1]);
                sum[2] += u32::from(frame.pixels[idx + 2]);
                cnt += 1;
            }
        }
    }
    let d = cnt.max(1);
    Color32::from_rgb((sum[0] / d) as u8, (sum[1] / d) as u8, (sum[2] / d) as u8)
}

/// Interactive on-canvas Screenshot Annotations & Real-Time Opaque Privacy Blur (`D` hotkey).
pub fn draw_annotation_overlay(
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
        return;
    };
    let active_frame = img
        .frames
        .get(state.anim_frame_index)
        .or_else(|| img.primary_frame());

    let (stage_off, _) = state.stage_offset_and_size(viewport_w, viewport_h, ppp);
    let center_x = (viewport_w as f32 * 0.5 + stage_off[0] + state.pan_px[0]) / ppp;
    let center_y = (viewport_h as f32 * 0.5 + stage_off[1] + state.pan_px[1]) / ppp;
    let (iw, ih) = if state.quarter_turns_cw % 2 == 1 {
        (img.height as f32, img.width as f32)
    } else {
        (img.width as f32, img.height as f32)
    };
    let disp_w = (iw * state.zoom_scale) / ppp;
    let disp_h = (ih * state.zoom_scale) / ppp;
    let img_rect = Rect::from_center_size(Pos2::new(center_x, center_y), Vec2::new(disp_w, disp_h));

    // Precompute top & bottom dock rects so pointer drags on the bars NEVER draw on the canvas!
    let top_w = 668.0_f32.min(screen.width() - 28.0);
    let top_h = 44.0_f32;
    let top_rect = Rect::from_min_size(
        Pos2::new(
            (screen.center().x - top_w * 0.5).round(),
            (screen.min.y + 12.0).round(),
        ),
        Vec2::new(top_w, top_h),
    );
    let has_items = !state.annotate.items.is_empty();
    let can_undo_ann = state.can_undo();
    let can_redo_ann = state.can_redo();
    let extra_w = (if can_undo_ann { 84.0_f32 } else { 0.0 })
        + (if can_redo_ann { 90.0_f32 } else { 0.0 })
        + (if has_items { 86.0_f32 } else { 0.0 });
    let dock_w = (348.0_f32 + extra_w).min(screen.width() - 28.0);
    let dock_h = 44.0_f32;
    let dock_rect = Rect::from_min_size(
        Pos2::new(
            (screen.center().x - dock_w * 0.5).round(),
            (screen.max.y - dock_h - 14.0).round(),
        ),
        Vec2::new(dock_w, dock_h),
    );

    let pos_to_uv = |p: Pos2| -> [f32; 2] {
        [
            ((p.x - img_rect.min.x) / img_rect.width().max(1.0)).clamp(0.0, 1.0),
            ((p.y - img_rect.min.y) / img_rect.height().max(1.0)).clamp(0.0, 1.0),
        ]
    };
    let uv_to_pos = |uv: [f32; 2]| -> Pos2 {
        Pos2::new(
            img_rect.min.x + uv[0] * img_rect.width(),
            img_rect.min.y + uv[1] * img_rect.height(),
        )
    };

    let rot = state.quarter_turns_cw;
    let flip_h = state.flip_horizontal;
    let flip_v = state.flip_vertical;

    // Canvas drawing layer
    Area::new(Id::new("neo_glass_annotate_canvas"))
        .order(Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let resp = ui.allocate_rect(screen, Sense::drag());
            if let Some(hpos) = ctx.pointer_hover_pos()
                && img_rect.contains(hpos)
                && !top_rect.expand(4.0).contains(hpos)
                && !dock_rect.expand(4.0).contains(hpos)
            {
                ctx.set_cursor_icon(CursorIcon::Crosshair);
            }
            if resp.drag_started()
                && let Some(pos) = resp.interact_pointer_pos()
                && img_rect.expand(12.0).contains(pos)
                && !top_rect.expand(4.0).contains(pos)
                && !dock_rect.expand(4.0).contains(pos)
            {
                let uv = pos_to_uv(pos);
                state.annotate.draft = Some(AnnotationItem {
                    tool: state.annotate.tool,
                    start_uv: uv,
                    end_uv: uv,
                    points_uv: vec![uv],
                    color: state.annotate.color,
                    thickness_norm: state.annotate.thickness_norm,
                });
            } else if resp.dragged()
                && let Some(pos) = resp.interact_pointer_pos()
                && let Some(draft) = state.annotate.draft.as_mut()
            {
                let uv = pos_to_uv(pos);
                draft.end_uv = uv;
                if draft.tool == AnnotationTool::Freehand {
                    let should_push = draft.points_uv.last().is_none_or(|last| {
                        let a = uv_to_pos(*last);
                        let b = uv_to_pos(uv);
                        (b - a).length() >= 2.5
                    });
                    if should_push {
                        draft.points_uv.push(uv);
                    }
                }
            } else if resp.drag_stopped()
                && let Some(done) = state.annotate.draft.take()
            {
                // Ignore accidental tiny clicks (< 3px drag) so stray specks are never added
                let a = uv_to_pos(done.start_uv);
                let b = uv_to_pos(done.end_uv);
                let big_enough = (b - a).length() >= 3.0 || done.points_uv.len() >= 3;
                if big_enough {
                    state.push_undo_snapshot();
                    state.annotate.items.push(done);
                }
            }

            let p = ui.painter().with_clip_rect(img_rect);
            let min_side = img_rect.width().min(img_rect.height()).max(1.0);
            let draw_item = |item: &AnnotationItem, is_draft: bool| {
                let col = Color32::from_rgba_unmultiplied(
                    item.color[0],
                    item.color[1],
                    item.color[2],
                    item.color[3],
                );
                let sw = (item.thickness_norm * min_side).clamp(2.0, 28.0);
                let a = uv_to_pos(item.start_uv);
                let b = uv_to_pos(item.end_uv);
                match item.tool {
                    AnnotationTool::Rectangle => {
                        let r = Rect::from_two_pos(a, b);
                        p.rect_stroke(
                            r,
                            CornerRadius::same(3),
                            Stroke::new(sw, col),
                            StrokeKind::Middle,
                        );
                    }
                    AnnotationTool::Highlight => {
                        let r = Rect::from_two_pos(a, b);
                        p.rect_filled(
                            r,
                            CornerRadius::same(3),
                            Color32::from_rgba_unmultiplied(
                                item.color[0],
                                item.color[1],
                                item.color[2],
                                92,
                            ),
                        );
                    }
                    AnnotationTool::PrivacyBlur => {
                        let r = Rect::from_two_pos(a, b);
                        if r.width() >= 2.0 && r.height() >= 2.0 {
                            let cell = (min_side * 0.022).clamp(8.0, 22.0);
                            let cols = ((r.width() / cell).ceil() as usize).clamp(1, 48);
                            let rows = ((r.height() / cell).ceil() as usize).clamp(1, 48);
                            let step_x = r.width() / cols as f32;
                            let step_y = r.height() / rows as f32;
                            let u_min = item.start_uv[0].min(item.end_uv[0]);
                            let u_max = item.start_uv[0].max(item.end_uv[0]);
                            let v_min = item.start_uv[1].min(item.end_uv[1]);
                            let v_max = item.start_uv[1].max(item.end_uv[1]);
                            let du = (u_max - u_min) / cols as f32;
                            let dv = (v_max - v_min) / rows as f32;

                            for ry in 0..rows {
                                let tv0 = v_min + ry as f32 * dv;
                                let tv1 = tv0 + dv;
                                for rx in 0..cols {
                                    let tu0 = u_min + rx as f32 * du;
                                    let tu1 = tu0 + du;
                                    let tile = Rect::from_min_size(
                                        Pos2::new(
                                            r.min.x + rx as f32 * step_x,
                                            r.min.y + ry as f32 * step_y,
                                        ),
                                        Vec2::new(step_x + 0.5, step_y + 0.5),
                                    )
                                    .intersect(r);
                                    let block_col = if let Some(fr) = active_frame {
                                        sample_display_uv_block(
                                            fr, tu0, tv0, tu1, tv1, rot, flip_h, flip_v,
                                        )
                                    } else {
                                        Color32::from_rgb(120, 126, 136)
                                    };
                                    p.rect_filled(tile, CornerRadius::ZERO, block_col);
                                }
                            }
                            if is_draft {
                                p.rect_stroke(
                                    r,
                                    CornerRadius::same(2),
                                    Stroke::new(1.2_f32, pal.accent),
                                    StrokeKind::Inside,
                                );
                            }
                        }
                    }
                    AnnotationTool::Arrow => {
                        p.line_segment([a, b], Stroke::new(sw, col));
                        let dv = b - a;
                        let len = dv.length();
                        if len > 4.0 {
                            let u = dv / len;
                            let hlen = (sw * 4.0).min(len * 0.45).max(10.0);
                            let (sa, ca) = 0.46_f32.sin_cos();
                            let l = Pos2::new(
                                b.x - hlen * (u.x * ca - u.y * sa),
                                b.y - hlen * (u.y * ca + u.x * sa),
                            );
                            let r = Pos2::new(
                                b.x - hlen * (u.x * ca + u.y * sa),
                                b.y - hlen * (u.y * ca - u.x * sa),
                            );
                            p.line_segment([b, l], Stroke::new(sw, col));
                            p.line_segment([b, r], Stroke::new(sw, col));
                        }
                    }
                    AnnotationTool::Freehand => {
                        if item.points_uv.len() >= 2 {
                            let pts: Vec<Pos2> =
                                item.points_uv.iter().copied().map(uv_to_pos).collect();
                            p.add(Shape::line(pts, Stroke::new(sw, col)));
                        }
                    }
                }
            };

            for item in &state.annotate.items {
                draw_item(item, false);
            }
            if let Some(draft) = &state.annotate.draft {
                draw_item(draft, true);
            }
        });

    // Top floating Neo Glass Tool + Thickness + Color Swatch Bar
    Area::new(Id::new("neo_glass_annotate_tools_bar"))
        .order(Order::Foreground)
        .fixed_pos(top_rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(top_rect.size());
            ui.set_max_size(top_rect.size());
            paint_glass_surface(ui.painter(), top_rect, 13.0, pal, true);

            let inner = top_rect.shrink2(Vec2::new(12.0, 5.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let (ann_ic, _) = ui.allocate_exact_size(Vec2::splat(15.0), Sense::hover());
                    paint_icon(ui.painter(), ann_ic, Icon::Annotate, pal.accent);
                    let tools = [
                        (s.ann_arrow(), AnnotationTool::Arrow, s.tip_ann_arrow()),
                        (s.ann_rect(), AnnotationTool::Rectangle, s.tip_ann_rect()),
                        (
                            s.ann_highlight(),
                            AnnotationTool::Highlight,
                            s.tip_ann_highlight(),
                        ),
                        (s.ann_blur(), AnnotationTool::PrivacyBlur, s.tip_ann_blur()),
                        (
                            s.ann_freehand(),
                            AnnotationTool::Freehand,
                            s.tip_ann_freehand(),
                        ),
                    ];
                    for (lbl, t, tip) in tools {
                        if glass_button(ui, lbl, state.annotate.tool == t, tip, pal).clicked() {
                            state.annotate.tool = t;
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        let palette = [
                            ([18, 20, 26, 255], "#12141A"),
                            ([255, 255, 255, 255], "#FFFFFF"),
                            ([245, 158, 11, 255], "#F59E0B"),
                            ([20, 184, 166, 255], "#14B8A6"),
                            ([239, 68, 68, 255], "#EF4444"),
                        ];
                        for (c, hex_tip) in palette {
                            let (r, resp) =
                                ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
                            if resp.hovered() {
                                ctx.set_cursor_icon(CursorIcon::PointingHand);
                            }
                            let active = state.annotate.color == c;
                            ui.painter().circle_filled(
                                r.center(),
                                7.0,
                                Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]),
                            );
                            // Crisp visible rim even on dark black swatch in Dark mode
                            let rim = if active {
                                pal.accent
                            } else {
                                Color32::from_rgba_unmultiplied(200, 210, 226, 130)
                            };
                            ui.painter().circle_stroke(
                                r.center(),
                                if active { 8.5 } else { 7.0 },
                                Stroke::new(if active { 1.6_f32 } else { 1.0_f32 }, rim),
                            );
                            if resp.clicked() {
                                state.annotate.color = c;
                            }
                            resp.on_hover_text(hex_tip);
                        }

                        // Stroke thickness selector (S / M / L)
                        ui.add_space(4.0);
                        for (lbl, norm) in [("L", 0.012_f32), ("M", 0.007_f32), ("S", 0.0035_f32)] {
                            let sel = (state.annotate.thickness_norm - norm).abs() < 0.0015;
                            let btn = ui.add(
                                egui::Button::new(
                                    RichText::new(lbl).size(10.0).color(if sel {
                                        pal.accent
                                    } else {
                                        pal.text_muted
                                    }),
                                )
                                .fill(if sel {
                                    pal.accent_soft
                                } else {
                                    pal.pill_fill
                                })
                                .corner_radius(CornerRadius::same(5)),
                            );
                            if btn.clicked() {
                                state.annotate.thickness_norm = norm;
                            }
                        }
                    });
                });
            });
        });

    // Bottom floating Neo Glass Annotation Action Bar (Undo / Clear / Copy / Save / Done)
    let mut copy_req = false;
    let mut save_req = false;

    Area::new(Id::new("neo_glass_annotate_dock"))
        .order(Order::Foreground)
        .fixed_pos(dock_rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(dock_rect.size());
            ui.set_max_size(dock_rect.size());
            paint_glass_surface(ui.painter(), dock_rect, 13.0, pal, true);

            let inner = dock_rect.shrink2(Vec2::new(12.0, 5.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if can_undo_ann
                        && glass_button(ui, s.btn_undo(), false, s.tip_undo(), pal).clicked()
                    {
                        state.action_undo();
                    }
                    if can_redo_ann
                        && glass_button(ui, s.btn_redo(), false, s.tip_redo(), pal).clicked()
                    {
                        state.action_redo();
                    }
                    if has_items
                        && glass_button(ui, s.btn_clear_short(), false, s.tip_ann_clear(), pal)
                            .clicked()
                    {
                        state.push_undo_snapshot();
                        state.annotate.items.clear();
                    }
                    if glass_button(ui, s.crop_copy(), false, s.tip_ann_copy(), pal).clicked() {
                        copy_req = true;
                    }
                    if glass_button(ui, s.grade_save_copy(), true, s.tip_ann_save(), pal).clicked()
                    {
                        save_req = true;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if glass_button(ui, s.btn_done(), false, "Esc", pal).clicked() {
                            state.annotate.active = false;
                        }
                    });
                });
            });
        });

    if copy_req {
        state.action_copy_annotated();
    }
    if save_req {
        state.action_save_annotated_copy();
    }
}

/// Resize & Format Compression modal with live exact file-size preview (`Ctrl+Shift+S`).
pub fn draw_resize_export_modal(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
    slide_y: f32,
) {
    let s = state.strings();
    let Some(img) = state.active_image.clone() else {
        return;
    };
    let (orig_w, orig_h) = if state.quarter_turns_cw % 2 == 1 {
        (img.original_height.max(1), img.original_width.max(1))
    } else {
        (img.original_width.max(1), img.original_height.max(1))
    };

    let modal_w = 430.0_f32.min(screen.width() - 32.0);
    let modal_h = 372.0_f32.min(screen.height() - 40.0);
    let rect = Rect::from_center_size(
        Pos2::new(screen.center().x, screen.center().y + slide_y),
        Vec2::new(modal_w, modal_h),
    );
    let mut save_req = false;
    let mut recalc = false;

    Area::new(Id::new("neo_glass_resize_modal"))
        .order(Order::Tooltip)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            paint_glass_surface(ui.painter(), rect, 16.0, pal, true);

            let inner = rect.shrink2(Vec2::new(18.0, 16.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(s.resize_title())
                            .color(pal.text_primary)
                            .strong()
                            .size(16.0),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        glass_badge(ui, &format!("{orig_w}×{orig_h}"), false, pal);
                    });
                });

                ui.add_space(10.0);
                glass_section_card(ui, pal, |ui| {
                    // Quick percentage scale presets
                    let presets = [
                        ("25%", false),
                        ("50%", false),
                        ("75%", false),
                        ("100%", state.resize_dialog.width == orig_w && state.resize_dialog.height == orig_h),
                    ];
                    if let Some(pi) = glass_pill_wrap(ui, &presets, pal) {
                        let f = match pi {
                            0 => 0.25,
                            1 => 0.50,
                            2 => 0.75,
                            _ => 1.0,
                        };
                        state.resize_dialog.width = ((orig_w as f32 * f).round() as u32).max(1);
                        state.resize_dialog.height = ((orig_h as f32 * f).round() as u32).max(1);
                        recalc = true;
                    }

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(s.resize_width()).color(pal.text_secondary).size(12.0));
                        let mut w = state.resize_dialog.width;
                        if ui
                            .add(egui::DragValue::new(&mut w).range(1..=16384).speed(4.0))
                            .changed()
                        {
                            state.resize_dialog.width = w;
                            if state.resize_dialog.lock_aspect {
                                state.resize_dialog.height =
                                    ((f64::from(w) * f64::from(orig_h) / f64::from(orig_w)).round()
                                        as u32)
                                        .max(1);
                            }
                            recalc = true;
                        }
                        ui.add_space(10.0);
                        ui.label(RichText::new(s.resize_height()).color(pal.text_secondary).size(12.0));
                        let mut h = state.resize_dialog.height;
                        if ui
                            .add(egui::DragValue::new(&mut h).range(1..=16384).speed(4.0))
                            .changed()
                        {
                            state.resize_dialog.height = h;
                            if state.resize_dialog.lock_aspect {
                                state.resize_dialog.width =
                                    ((f64::from(h) * f64::from(orig_w) / f64::from(orig_h)).round()
                                        as u32)
                                        .max(1);
                            }
                            recalc = true;
                        }
                    });

                    ui.add_space(4.0);
                    ui.checkbox(
                        &mut state.resize_dialog.lock_aspect,
                        RichText::new(s.resize_lock_aspect())
                            .color(pal.text_secondary)
                            .size(11.5),
                    );
                });

                ui.add_space(8.0);
                glass_section_card(ui, pal, |ui| {
                    let fmts = [
                        ("WebP", state.resize_dialog.format == ExportFormat::WebP),
                        ("JPEG", state.resize_dialog.format == ExportFormat::Jpeg),
                        ("PNG", state.resize_dialog.format == ExportFormat::Png),
                    ];
                    if let Some(fi) = glass_pill_wrap(ui, &fmts, pal) {
                        state.resize_dialog.format = match fi {
                            0 => ExportFormat::WebP,
                            1 => ExportFormat::Jpeg,
                            _ => ExportFormat::Png,
                        };
                        recalc = true;
                    }

                    if state.resize_dialog.format == ExportFormat::Jpeg {
                        ui.add_space(6.0);
                        let mut q_f = f32::from(state.resize_dialog.jpeg_quality);
                        let q_txt = format!("{}%", q_f.round() as u8);
                        if glass_slider_f32(
                            ui,
                            "resize_jpg_q",
                            s.resize_quality(),
                            &q_txt,
                            &mut q_f,
                            15.0..=100.0,
                            pal,
                        ) {
                            state.resize_dialog.jpeg_quality = q_f.round() as u8;
                            recalc = true;
                        }
                    }

                    ui.add_space(6.0);
                    let est_str = state
                        .resize_dialog
                        .estimated_bytes
                        .map(|b| format_size_short(b as u64))
                        .unwrap_or_else(|| "…".to_owned());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(s.resize_estimated_size())
                                .color(pal.text_muted)
                                .size(12.0),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            glass_badge(ui, &est_str, true, pal);
                        });
                    });
                });

                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if glass_button(ui, s.grade_save_copy(), true, s.tip_resize_save(), pal)
                        .clicked()
                    {
                        save_req = true;
                    }
                    if glass_button(ui, s.btn_cancel(), false, "Esc", pal).clicked() {
                        state.resize_dialog.open = false;
                    }
                });
            });
        });

    if recalc {
        state.recompute_resize_estimate();
    }
    if save_req {
        state.action_save_resized_export();
    }
}

/// Minimal floating Slideshow status & interval pill (`F5`).
pub fn draw_slideshow_pill(
    ctx: &egui::Context,
    state: &mut ViewerState,
    screen: Rect,
    pal: &NeoGlassPalette,
) -> bool {
    let s = state.strings();
    let pill_w = 210.0_f32;
    let pill_h = 34.0_f32;
    let rect = Rect::from_min_size(
        Pos2::new((screen.max.x - pill_w - 16.0).round(), (screen.min.y + 15.0).round()),
        Vec2::new(pill_w, pill_h),
    );
    let mut hovered = false;

    Area::new(Id::new("neo_glass_slideshow_pill"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            paint_glass_surface(ui.painter(), rect, 10.0, pal, true);
            if ui.rect_contains_pointer(rect) {
                hovered = true;
            }
            let inner = rect.shrink2(Vec2::new(10.0, 4.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(
                        RichText::new(s.slideshow_label(state.settings.slideshow_interval_secs))
                            .color(pal.accent)
                            .size(11.5),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(RichText::new("×").size(11.0).color(pal.text_muted))
                                    .fill(Color32::TRANSPARENT),
                            )
                            .clicked()
                        {
                            state.slideshow_active = false;
                        }
                        if ui
                            .add(
                                egui::Button::new(RichText::new("+").size(10.5).color(pal.text_primary))
                                    .fill(pal.pill_fill)
                                    .corner_radius(CornerRadius::same(4)),
                            )
                            .clicked()
                        {
                            state.settings.slideshow_interval_secs =
                                (state.settings.slideshow_interval_secs + 1.0).min(30.0);
                            state.save_settings();
                        }
                        if ui
                            .add(
                                egui::Button::new(RichText::new("-").size(10.5).color(pal.text_primary))
                                    .fill(pal.pill_fill)
                                    .corner_radius(CornerRadius::same(4)),
                            )
                            .clicked()
                        {
                            state.settings.slideshow_interval_secs =
                                (state.settings.slideshow_interval_secs - 1.0).max(1.0);
                            state.save_settings();
                        }
                    });
                });
            });
        });

    hovered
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

fn format_size_short(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    let b = bytes as f64;
    if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

fn truncate_short(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars || max_chars < 5 {
        return s.to_owned();
    }
    let keep = (max_chars - 1) / 2;
    let head: String = chars[..keep].iter().collect();
    let tail: String = chars[chars.len() - (max_chars - 1 - keep)..].iter().collect();
    format!("{head}…{tail}")
}
