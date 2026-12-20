use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::TextureHandle;
use viewer_core::{
    AmbientPalette, AppSettings, CoreEvent, CropRectNorm, DecodedImage, ExportFormat, ImageEngine,
    ImageEntry, Language, ThemeMode, TransformSpec, export_transformed_copy,
    extract_transformed_rgba, scan_target, suggest_export_path,
};
use viewer_render::GpuRenderer;

use crate::i18n::{ActiveLang, Strings};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoomMode {
    Fit,
    ActualPixels,
    Fill,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistogramChannel {
    RgbAndLuma,
    LumaOnly,
    Red,
    Green,
    Blue,
}

#[derive(Debug, Clone)]
pub struct ToastMessage {
    pub text: String,
    pub is_error: bool,
    pub created_at: Instant,
    pub duration: Duration,
    pub undo_hint: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CropAspect {
    #[default]
    Free,
    Square1x1,
    Wide16x9,
    Classic4x3,
    Photo3x2,
}

impl CropAspect {
    pub fn ratio(self) -> Option<f32> {
        match self {
            Self::Free => None,
            Self::Square1x1 => Some(1.0),
            Self::Wide16x9 => Some(16.0 / 9.0),
            Self::Classic4x3 => Some(4.0 / 3.0),
            Self::Photo3x2 => Some(3.0 / 2.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CropDragMode {
    Move,
    DrawNew,
    ResizeN,
    ResizeS,
    ResizeE,
    ResizeW,
    ResizeNw,
    ResizeNe,
    ResizeSw,
    ResizeSe,
}

#[derive(Debug, Clone)]
pub struct CropSessionState {
    pub active: bool,
    pub rect: CropRectNorm,
    pub aspect: CropAspect,
    pub format: ExportFormat,
    pub drag_mode: Option<CropDragMode>,
    pub drag_start_uv: [f32; 2],
    pub drag_start_rect: CropRectNorm,
}

impl Default for CropSessionState {
    fn default() -> Self {
        Self {
            active: false,
            rect: CropRectNorm {
                x: 0.10,
                y: 0.10,
                w: 0.80,
                h: 0.80,
            },
            aspect: CropAspect::Free,
            format: ExportFormat::Png,
            drag_mode: None,
            drag_start_uv: [0.0, 0.0],
            drag_start_rect: CropRectNorm::default(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct RenameDialogState {
    pub open: bool,
    pub new_name: String,
}

/// Complete viewer application state decoupled from the `winit` event loop plumbing.
pub struct ViewerState {
    pub settings: AppSettings,
    pub engine: ImageEngine,
    pub entries: Vec<ImageEntry>,
    pub active_index: usize,

    pub active_image: Option<Arc<DecodedImage>>,
    pub active_error: Option<String>,
    pub loading_active: bool,

    // Animation playback (GIF / Animated WebP)
    pub anim_frame_index: usize,
    pub anim_last_step: Instant,
    pub anim_paused: bool,

    // Camera / Viewport Transform (spring-eased)
    pub zoom_mode: ZoomMode,
    pub zoom_scale: f32,
    pub target_zoom_scale: f32,
    pub pan_px: [f32; 2],
    pub target_pan_px: [f32; 2],
    pub quarter_turns_cw: u8,
    pub flip_horizontal: bool,
    pub flip_vertical: bool,
    pub image_fade: f32,

    // Smooth ambient background palette interpolation
    pub current_palette: AmbientPalette,
    pub target_palette: AmbientPalette,

    // Auto-hide HUD & modals
    pub last_interaction: Instant,
    pub hud_alpha: f32,
    pub hud_hovered: bool,
    pub show_more_menu: bool,
    pub context_menu_pos: Option<egui::Pos2>,
    pub is_file_hovered: bool,
    pub show_settings: bool,
    pub show_hotkeys: bool,
    pub histogram_channel: HistogramChannel,
    pub rename_dialog: RenameDialogState,
    pub crop_session: CropSessionState,
    pub toast: Option<ToastMessage>,

    // Branded logo texture
    pub logo_texture: Option<TextureHandle>,
    pub last_window_title: String,

    // OS / runtime flags & smooth UI animation channels
    pub windows_light_theme: bool,
    pub system_language: Language,
    pub reduced_motion: bool,
    pub fullscreen: bool,
    pub screenshot_mode: bool,
    pub start_time: Instant,
    pub last_frame_time: Instant,
    pub inspector_anim: f32,
    pub filmstrip_anim: f32,
    pub more_menu_anim: f32,
    pub modal_anim: f32,

    // L3 UI Thumbnail textures registered in egui (bounded to prevent VRAM growth on huge folders)
    pub thumb_textures: HashMap<PathBuf, TextureHandle>,
    pub visible_thumb_indices: Vec<usize>,
    pub last_style_key: Option<(bool, u16, u8)>,
    pub rng_state: u64,
    pub wheel_nav_accum: f32,

    // Deferred window commands handled by the winit runner
    pub pending_fullscreen_toggle: bool,
    pub pending_theme_sync: bool,
    pub pending_exit: bool,
}

/// Demand-driven frame scheduling state for zero-idle-CPU event loop execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RedrawSchedule {
    /// Actively animating or settling — render at monitor refresh rate.
    Immediate,
    /// Static right now, but a timer (GIF frame, toast, or HUD auto-hide) fires at `Instant`.
    WaitUntil(Instant),
    /// Completely idle — sleep with 0% CPU/GPU until the next OS input or worker wakeup.
    Idle,
}

const MAX_FILMSTRIP_TEXTURES: usize = 256;

impl ViewerState {
    pub fn new(
        mut settings: AppSettings,
        initial_target: Option<PathBuf>,
        screenshot_mode: bool,
        theme_override: Option<ThemeMode>,
        lang_override: Option<Language>,
    ) -> Self {
        if let Some(t) = theme_override {
            settings.theme = t;
        }
        if let Some(l) = lang_override {
            settings.language = l;
        }
        let windows_light_theme = viewer_win32::is_windows_light_theme();
        let system_language =
            Language::from_windows_primary_lang_id(viewer_win32::windows_primary_language_id());
        let reduced_motion = viewer_win32::is_reduced_motion_enabled();
        let engine = ImageEngine::new(settings.ram_cache_limit_mb, settings.thumb_cache_limit_mb);
        let init_inspector = if settings.show_inspector { 1.0 } else { 0.0 };
        let init_filmstrip = if settings.show_filmstrip { 1.0 } else { 0.0 };

        let now = Instant::now();
        let mut state = Self {
            settings,
            engine,
            entries: Vec::new(),
            active_index: 0,
            active_image: None,
            active_error: None,
            loading_active: false,
            anim_frame_index: 0,
            anim_last_step: now,
            anim_paused: false,
            zoom_mode: ZoomMode::Fit,
            zoom_scale: 1.0,
            target_zoom_scale: 1.0,
            pan_px: [0.0, 0.0],
            target_pan_px: [0.0, 0.0],
            quarter_turns_cw: 0,
            flip_horizontal: false,
            flip_vertical: false,
            image_fade: 0.0,
            current_palette: AmbientPalette::default(),
            target_palette: AmbientPalette::default(),
            last_interaction: now,
            hud_alpha: 1.0,
            hud_hovered: false,
            show_more_menu: false,
            context_menu_pos: None,
            is_file_hovered: false,
            show_settings: false,
            show_hotkeys: false,
            histogram_channel: HistogramChannel::RgbAndLuma,
            rename_dialog: RenameDialogState::default(),
            crop_session: CropSessionState::default(),
            toast: None,
            logo_texture: None,
            last_window_title: String::new(),
            windows_light_theme,
            system_language,
            reduced_motion,
            fullscreen: false,
            screenshot_mode,
            start_time: now,
            last_frame_time: now,
            inspector_anim: init_inspector,
            filmstrip_anim: init_filmstrip,
            more_menu_anim: 0.0,
            modal_anim: 0.0,
            thumb_textures: HashMap::new(),
            visible_thumb_indices: Vec::new(),
            last_style_key: None,
            rng_state: 0x9E37_79B9_7F4A_7C15,
            wheel_nav_accum: 0.0,
            pending_fullscreen_toggle: false,
            pending_theme_sync: true,
            pending_exit: false,
        };

        if let Some(target) = initial_target {
            state.open_path(&target);
        }

        state
    }

    pub fn has_image(&self) -> bool {
        !self.entries.is_empty()
    }

    pub fn is_light_theme(&self) -> bool {
        match self.settings.theme {
            ThemeMode::NeoDarkGlass => false,
            ThemeMode::NeoLightFrosted => true,
            ThemeMode::Auto => self.windows_light_theme,
        }
    }

    pub fn active_lang(&self) -> ActiveLang {
        ActiveLang::resolve(self.settings.language, self.system_language)
    }

    pub fn strings(&self) -> Strings {
        Strings::new(self.active_lang())
    }

    pub fn active_entry(&self) -> Option<&ImageEntry> {
        self.entries.get(self.active_index)
    }

    pub fn notify_interaction(&mut self) {
        self.last_interaction = Instant::now();
    }

    pub fn show_toast(&mut self, text: impl Into<String>, is_error: bool, undo_hint: Option<String>) {
        self.toast = Some(ToastMessage {
            text: text.into(),
            is_error,
            created_at: Instant::now(),
            duration: Duration::from_secs(if undo_hint.is_some() { 5 } else { 3 }),
            undo_hint,
        });
    }

    pub fn open_path(&mut self, target: &Path) {
        let scan = scan_target(target);
        if scan.entries.is_empty() {
            self.show_toast(
                format!("No supported images found in '{}'", scan.folder.display()),
                true,
                None,
            );
            return;
        }
        self.entries = scan.entries;
        self.crop_session.active = false;
        self.thumb_textures.clear();
        self.engine.clear_all_caches();
        self.select_index(scan.initial_index);
    }

    pub fn select_index(&mut self, idx: usize) {
        if self.entries.is_empty() {
            return;
        }
        let clamped = idx.min(self.entries.len() - 1);
        self.active_index = clamped;
        self.active_error = None;
        self.anim_frame_index = 0;
        self.anim_last_step = Instant::now();
        self.quarter_turns_cw = 0;
        self.flip_horizontal = false;
        self.flip_vertical = false;
        self.zoom_mode = ZoomMode::Fit;
        self.pan_px = [0.0, 0.0];
        self.target_pan_px = [0.0, 0.0];
        self.image_fade = if self.reduced_motion || self.screenshot_mode {
            1.0
        } else {
            0.25
        };
        self.notify_interaction();

        let entry = self.entries[clamped].clone();
        if let Some(hit) = self.engine.request_active(clamped, &entry, None) {
            self.loading_active = false;
            self.target_palette = hit.ambient;
            if self.screenshot_mode {
                self.current_palette = hit.ambient;
            }
            self.active_image = Some(hit);
            self.engine.prefetch_neighbors(&self.entries, clamped, None);
        } else {
            self.loading_active = true;
        }
    }

    pub fn navigate_delta(&mut self, delta: isize) {
        if self.entries.is_empty() {
            return;
        }
        let len = self.entries.len() as isize;
        let next = (self.active_index as isize + delta).rem_euclid(len) as usize;
        self.select_index(next);
    }

    pub fn navigate_random(&mut self) {
        if self.entries.len() <= 1 {
            return;
        }
        // Fast xorshift64* PRNG without external dependency
        self.rng_state ^= self.rng_state >> 12;
        self.rng_state ^= self.rng_state << 25;
        self.rng_state ^= self.rng_state >> 27;
        let r = self.rng_state.wrapping_mul(0x2545_F491_4F6C_DD1D);
        let mut next = (r as usize) % self.entries.len();
        if next == self.active_index {
            next = (next + 1) % self.entries.len();
        }
        self.select_index(next);
    }

    pub fn rotate_cw(&mut self) {
        self.quarter_turns_cw = (self.quarter_turns_cw + 1) % 4;
        self.notify_interaction();
    }

    pub fn rotate_ccw(&mut self) {
        self.quarter_turns_cw = (self.quarter_turns_cw + 3) % 4;
        self.notify_interaction();
    }

    pub fn toggle_flip_h(&mut self) {
        self.flip_horizontal = !self.flip_horizontal;
        self.notify_interaction();
    }

    pub fn toggle_flip_v(&mut self) {
        self.flip_vertical = !self.flip_vertical;
        self.notify_interaction();
    }

    pub fn set_zoom_mode(&mut self, mode: ZoomMode, stage_size: [f32; 2]) {
        self.zoom_mode = mode;
        self.target_pan_px = [0.0, 0.0];
        if let Some(scale) = self.compute_mode_scale(mode, stage_size) {
            self.target_zoom_scale = scale;
            if self.reduced_motion || self.screenshot_mode {
                self.zoom_scale = scale;
                self.pan_px = [0.0, 0.0];
            }
        }
        self.notify_interaction();
    }

    /// Smoothly zooms toward a specific cursor position (in physical pixels relative to stage center).
    pub fn zoom_toward(&mut self, factor: f32, cursor_from_stage_center: [f32; 2]) {
        let old_scale = self.target_zoom_scale.max(0.02);
        let new_scale = (old_scale * factor).clamp(0.04, 32.0);
        let ratio = new_scale / old_scale;
        self.zoom_mode = ZoomMode::Custom;
        self.target_pan_px[0] =
            cursor_from_stage_center[0] - (cursor_from_stage_center[0] - self.target_pan_px[0]) * ratio;
        self.target_pan_px[1] =
            cursor_from_stage_center[1] - (cursor_from_stage_center[1] - self.target_pan_px[1]) * ratio;
        self.target_zoom_scale = new_scale;
        if self.reduced_motion {
            self.zoom_scale = new_scale;
            self.pan_px = self.target_pan_px;
        }
        self.notify_interaction();
    }

    pub fn compute_mode_scale(&self, mode: ZoomMode, stage_size: [f32; 2]) -> Option<f32> {
        let img = self.active_image.as_ref()?;
        let (iw, ih) = if self.quarter_turns_cw % 2 == 1 {
            (img.height as f32, img.width as f32)
        } else {
            (img.width as f32, img.height as f32)
        };
        let sw = (stage_size[0] - 28.0).max(64.0);
        let sh = (stage_size[1] - 24.0).max(64.0);

        match mode {
            // Auto-fit scales large photos down to fit comfortably while keeping small
            // icons/GIFs crisp at 100% (matching ImageGlass's Auto Zoom behavior).
            ZoomMode::Fit => Some((sw / iw.max(1.0)).min(sh / ih.max(1.0)).min(1.0)),
            ZoomMode::Fill => Some((stage_size[0] / iw.max(1.0)).max(stage_size[1] / ih.max(1.0))),
            ZoomMode::ActualPixels => Some(1.0),
            ZoomMode::Custom => Some(self.target_zoom_scale),
        }
    }

    /// Computes the open canvas stage rectangle (in physical pixels) accounting for visible HUD panels
    /// so the image enjoys maximum edge-to-edge breathing room (ImageGlass 9 feel).
    pub fn stage_offset_and_size(&self, viewport_w: u32, viewport_h: u32, ppp: f32) -> ([f32; 2], [f32; 2]) {
        let vw = viewport_w as f32;
        let vh = viewport_h as f32;
        let top_pad = if self.crop_session.active {
            62.0 * ppp
        } else {
            58.0 * ppp * self.hud_alpha
        };
        let bottom_pad = if self.crop_session.active {
            86.0 * ppp
        } else {
            (16.0 + 70.0 * self.filmstrip_anim * self.hud_alpha) * ppp
        };
        let drawer_w = ((vw / ppp.max(0.5)) * 0.34).clamp(284.0, 316.0);
        let base_side = if self.crop_session.active {
            42.0
        } else {
            52.0 * self.hud_alpha
        };
        let right_pad = if self.crop_session.active {
            base_side * ppp
        } else {
            (base_side + (drawer_w + 20.0 - base_side) * self.inspector_anim * self.hud_alpha) * ppp
        };
        let left_pad = base_side * ppp;

        let stage_w = (vw - left_pad - right_pad).max(160.0);
        let stage_h = (vh - top_pad - bottom_pad).max(120.0);
        let stage_center_x = left_pad + stage_w * 0.5;
        let stage_center_y = top_pad + stage_h * 0.5;

        let offset_x = stage_center_x - vw * 0.5;
        let offset_y = stage_center_y - vh * 0.5;
        ([offset_x, offset_y], [stage_w, stage_h])
    }

    /// Polls background decode/thumbnail events, advances animated GIF/WebP frames,
    /// updates spring animations & HUD auto-hide, and uploads newly decoded textures to GPU L1 cache.
    pub fn tick(
        &mut self,
        egui_ctx: &egui::Context,
        renderer: &mut GpuRenderer,
        viewport_w: u32,
        viewport_h: u32,
        ppp: f32,
    ) {
        let now = Instant::now();
        let dt = now
            .duration_since(self.last_frame_time)
            .as_secs_f32()
            .clamp(0.0001, 0.05);
        self.last_frame_time = now;

        // 1. Drain completed worker events without blocking
        let events = self.engine.poll_events();
        let current_gen = self.engine.current_generation();
        for ev in events {
            match ev {
                CoreEvent::ImagePreviewReady {
                    index,
                    path,
                    generation,
                    image,
                } => {
                    if generation == current_gen && index == self.active_index {
                        self.target_palette = image.ambient;
                        if self.screenshot_mode {
                            self.current_palette = image.ambient;
                        }
                        renderer.upload_image(&path, &image, 0);
                        self.active_image = Some(image);
                    }
                }
                CoreEvent::ImageReady {
                    index,
                    path,
                    generation,
                    image,
                    ..
                } => {
                    // Always upload to L1 GPU cache (active + prev/next neighbors)
                    renderer.upload_image(&path, &image, 0);
                    if index == self.active_index && generation == current_gen {
                        self.loading_active = false;
                        self.active_error = None;
                        self.target_palette = image.ambient;
                        if self.screenshot_mode {
                            self.current_palette = image.ambient;
                        }
                        self.active_image = Some(image);
                        self.engine
                            .prefetch_neighbors(&self.entries, self.active_index, None);
                    }
                }
                CoreEvent::ImageFailed {
                    index,
                    generation,
                    message,
                    ..
                } => {
                    if index == self.active_index && generation == current_gen {
                        self.loading_active = false;
                        self.active_error = Some(message);
                    }
                }
                CoreEvent::ThumbnailReady { path, thumb, .. } => {
                    let color_img = egui::ColorImage::from_rgba_unmultiplied(
                        [thumb.width as usize, thumb.height as usize],
                        &thumb.pixels,
                    );
                    let handle = egui_ctx.load_texture(
                        format!("thumb:{}", path.display()),
                        color_img,
                        egui::TextureOptions::LINEAR,
                    );
                    self.thumb_textures.insert(path, handle);
                    self.evict_excess_thumb_textures();
                }
            }
        }

        // Ensure active image is uploaded to L1 GPU cache (e.g. after L2 hit)
        if let (Some(entry), Some(img)) = (self.active_entry(), self.active_image.as_ref())
            && !renderer.has_full_texture(&entry.path) && !img.is_preview {
                renderer.upload_image(&entry.path, img, self.anim_frame_index);
            }

        // Request visible filmstrip thumbnails ONLY when at least one visible slot is missing
        if self.settings.show_filmstrip
            && !self.visible_thumb_indices.is_empty()
            && self.visible_thumb_indices.iter().any(|&idx| {
                self.entries
                    .get(idx)
                    .is_some_and(|e| !self.thumb_textures.contains_key(&e.path))
            })
        {
            let mut missing = Vec::new();
            let indices = self.visible_thumb_indices.clone();
            for &idx in &indices {
                if let Some(entry) = self.entries.get(idx)
                    && !self.thumb_textures.contains_key(&entry.path)
                {
                    if let Some(thumb) = self.engine.get_cached_thumbnail(&entry.path) {
                        let color_img = egui::ColorImage::from_rgba_unmultiplied(
                            [thumb.width as usize, thumb.height as usize],
                            &thumb.pixels,
                        );
                        let handle = egui_ctx.load_texture(
                            format!("thumb:{}", entry.path.display()),
                            color_img,
                            egui::TextureOptions::LINEAR,
                        );
                        self.thumb_textures.insert(entry.path.clone(), handle);
                    } else {
                        missing.push(idx);
                    }
                }
            }
            if !missing.is_empty() {
                self.engine
                    .request_visible_thumbnails(&self.entries, &missing, None);
            }
            self.evict_excess_thumb_textures();
        }

        // 2. Advance animated GIF / WebP frames
        if !self.anim_paused
            && let (Some(entry_path), Some(img)) = (
                self.active_entry().map(|e| e.path.clone()),
                self.active_image.as_ref(),
            )
                && img.is_animated() {
                    let delay = img
                        .frames
                        .get(self.anim_frame_index)
                        .map(|f| f.delay)
                        .unwrap_or(Duration::from_millis(80))
                        .max(Duration::from_millis(16));
                    if now.duration_since(self.anim_last_step) >= delay {
                        self.anim_frame_index = (self.anim_frame_index + 1) % img.frames.len();
                        self.anim_last_step = now;
                        renderer.upload_image(&entry_path, img, self.anim_frame_index);
                    }
                }

        // 3. HUD auto-hide fade
        let modal_open = self.show_settings
            || self.show_hotkeys
            || self.show_more_menu
            || self.context_menu_pos.is_some()
            || self.is_file_hovered
            || self.rename_dialog.open
            || self.crop_session.active
            || !self.has_image();
        let keep_hud_visible = self.screenshot_mode
            || self.hud_hovered
            || modal_open
            || self.settings.hud_autohide_secs <= 0.05
            || now.duration_since(self.last_interaction).as_secs_f32()
                < self.settings.hud_autohide_secs;

        let target_hud = if keep_hud_visible { 1.0 } else { 0.0 };
        let target_insp = if self.settings.show_inspector && self.has_image() && !self.crop_session.active {
            1.0
        } else {
            0.0
        };
        let target_film = if self.settings.show_filmstrip && self.has_image() && !self.crop_session.active {
            1.0
        } else {
            0.0
        };
        let target_more = if self.show_more_menu { 1.0 } else { 0.0 };
        let any_modal = self.show_settings || self.show_hotkeys || self.rename_dialog.open;
        let target_modal = if any_modal { 1.0 } else { 0.0 };

        if self.reduced_motion || self.screenshot_mode {
            self.hud_alpha = target_hud;
            self.inspector_anim = target_insp;
            self.filmstrip_anim = target_film;
            self.more_menu_anim = target_more;
            self.modal_anim = target_modal;
        } else {
            let hud_speed = if target_hud > self.hud_alpha { 12.0 } else { 4.5 };
            smooth_approach(&mut self.hud_alpha, target_hud, hud_speed, dt);
            smooth_approach(&mut self.inspector_anim, target_insp, 14.0, dt);
            smooth_approach(&mut self.filmstrip_anim, target_film, 14.0, dt);
            smooth_approach(&mut self.more_menu_anim, target_more, 20.0, dt);
            smooth_approach(&mut self.modal_anim, target_modal, 18.0, dt);
        }

        // 4. Recompute Fit/Fill target zoom against current stage dimensions
        let (_, stage_size) = self.stage_offset_and_size(viewport_w, viewport_h, ppp);
        if matches!(self.zoom_mode, ZoomMode::Fit | ZoomMode::Fill | ZoomMode::ActualPixels)
            && let Some(target_s) = self.compute_mode_scale(self.zoom_mode, stage_size) {
                self.target_zoom_scale = target_s;
            }

        // Spring-smooth zoom, pan, image fade-in, and ambient palette (snap cleanly once converged
        // so the event loop can drop to 0% idle CPU/GPU when nothing is moving).
        if self.reduced_motion || self.screenshot_mode {
            self.zoom_scale = self.target_zoom_scale;
            self.pan_px = self.target_pan_px;
            self.image_fade = 1.0;
            self.current_palette = self.target_palette;
        } else {
            let cam_k = 1.0 - (-22.0 * dt).exp();
            if (self.target_zoom_scale - self.zoom_scale).abs() < 0.0005 {
                self.zoom_scale = self.target_zoom_scale;
            } else {
                self.zoom_scale += (self.target_zoom_scale - self.zoom_scale) * cam_k;
            }
            if (self.target_pan_px[0] - self.pan_px[0]).abs() < 0.15 {
                self.pan_px[0] = self.target_pan_px[0];
            } else {
                self.pan_px[0] += (self.target_pan_px[0] - self.pan_px[0]) * cam_k;
            }
            if (self.target_pan_px[1] - self.pan_px[1]).abs() < 0.15 {
                self.pan_px[1] = self.target_pan_px[1];
            } else {
                self.pan_px[1] += (self.target_pan_px[1] - self.pan_px[1]) * cam_k;
            }

            let fade_k = 1.0 - (-10.0 * dt).exp();
            if (1.0 - self.image_fade).abs() < 0.004 {
                self.image_fade = 1.0;
            } else {
                self.image_fade += (1.0 - self.image_fade) * fade_k;
            }

            let pal_k = 1.0 - (-4.5 * dt).exp();
            lerp_rgb_snap(&mut self.current_palette.primary, self.target_palette.primary, pal_k);
            lerp_rgb_snap(&mut self.current_palette.secondary, self.target_palette.secondary, pal_k);
            lerp_rgb_snap(&mut self.current_palette.accent, self.target_palette.accent, pal_k);
        }

        // Expire old toast notifications
        if let Some(toast) = &self.toast
            && now.duration_since(toast.created_at) >= toast.duration {
                self.toast = None;
            }
    }

    /// Evicts distant filmstrip GPU textures when scrolling through folders of thousands of images.
    fn evict_excess_thumb_textures(&mut self) {
        if self.thumb_textures.len() <= MAX_FILMSTRIP_TEXTURES {
            return;
        }
        let target_len = MAX_FILMSTRIP_TEXTURES - 32;
        let active = self.active_index;
        let mut indexed: Vec<(usize, PathBuf)> = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| self.thumb_textures.contains_key(&e.path))
            .map(|(i, e)| (i.abs_diff(active), e.path.clone()))
            .collect();
        indexed.sort_unstable_by_key(|a| std::cmp::Reverse(a.0));
        for (_, path) in indexed {
            if self.thumb_textures.len() <= target_len {
                break;
            }
            self.thumb_textures.remove(&path);
        }
    }

    /// Computes whether the event loop should render immediately, sleep until an upcoming timer
    /// (GIF frame / toast expiry / HUD auto-hide), or enter 0% CPU idle wait.
    pub fn redraw_schedule(&self) -> RedrawSchedule {
        if self.screenshot_mode || self.pending_fullscreen_toggle || self.pending_theme_sync {
            return RedrawSchedule::Immediate;
        }

        let now = Instant::now();
        let modal_open = self.show_settings
            || self.show_hotkeys
            || self.show_more_menu
            || self.context_menu_pos.is_some()
            || self.is_file_hovered
            || self.rename_dialog.open
            || self.crop_session.active
            || !self.has_image();
        let keep_hud = self.hud_hovered
            || modal_open
            || self.settings.hud_autohide_secs <= 0.05
            || now.duration_since(self.last_interaction).as_secs_f32()
                < self.settings.hud_autohide_secs;

        let target_hud = if keep_hud { 1.0 } else { 0.0 };
        let target_insp = if self.settings.show_inspector && self.has_image() && !self.crop_session.active {
            1.0
        } else {
            0.0
        };
        let target_film = if self.settings.show_filmstrip && self.has_image() && !self.crop_session.active {
            1.0
        } else {
            0.0
        };
        let target_more = if self.show_more_menu { 1.0 } else { 0.0 };
        let target_modal = if self.show_settings || self.show_hotkeys || self.rename_dialog.open {
            1.0
        } else {
            0.0
        };

        let animating = (self.hud_alpha - target_hud).abs() > 0.002
            || (self.inspector_anim - target_insp).abs() > 0.002
            || (self.filmstrip_anim - target_film).abs() > 0.002
            || (self.more_menu_anim - target_more).abs() > 0.002
            || (self.modal_anim - target_modal).abs() > 0.002
            || (self.zoom_scale - self.target_zoom_scale).abs() > 0.0005
            || (self.pan_px[0] - self.target_pan_px[0]).abs() > 0.15
            || (self.pan_px[1] - self.target_pan_px[1]).abs() > 0.15
            || (self.image_fade - 1.0).abs() > 0.004
            || !rgb_close(self.current_palette.primary, self.target_palette.primary)
            || !rgb_close(self.current_palette.secondary, self.target_palette.secondary)
            || !rgb_close(self.current_palette.accent, self.target_palette.accent);

        if animating {
            return RedrawSchedule::Immediate;
        }

        let mut next_deadline: Option<Instant> = None;
        let mut push_deadline = |t: Instant| {
            next_deadline = Some(match next_deadline {
                Some(cur) => cur.min(t),
                None => t,
            });
        };

        // Animated GIF / WebP next frame exact timestamp
        if !self.anim_paused
            && let Some(img) = self.active_image.as_ref()
            && img.is_animated()
        {
            let delay = img
                .frames
                .get(self.anim_frame_index)
                .map(|f| f.delay)
                .unwrap_or(Duration::from_millis(80))
                .max(Duration::from_millis(16));
            push_deadline(self.anim_last_step + delay);
        }

        // Toast fade-out / expiration timer
        if let Some(toast) = &self.toast {
            let fade_start = toast.created_at + toast.duration.saturating_sub(Duration::from_millis(320));
            if now >= fade_start {
                return RedrawSchedule::Immediate;
            }
            push_deadline(fade_start);
        }

        // HUD auto-hide countdown deadline
        if self.has_image()
            && !self.hud_hovered
            && !modal_open
            && self.settings.hud_autohide_secs > 0.05
            && self.hud_alpha > 0.01
        {
            let hide_at = self.last_interaction
                + Duration::from_secs_f32(self.settings.hud_autohide_secs);
            if hide_at <= now {
                return RedrawSchedule::Immediate;
            }
            push_deadline(hide_at);
        }

        match next_deadline {
            Some(t) => RedrawSchedule::WaitUntil(t),
            None => RedrawSchedule::Idle,
        }
    }

    // --- Quick User Actions ---

    pub fn action_open_file_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Open Image — Image-Viewer")
            .add_filter(
                "Images",
                &[
                    "png", "jpg", "jpeg", "webp", "gif", "bmp", "tif", "tiff", "ico", "svg",
                    "avif",
                ],
            )
            .pick_file()
        {
            self.open_path(&path);
        }
    }

    pub fn action_open_folder_dialog(&mut self) {
        if let Some(folder) = rfd::FileDialog::new()
            .set_title("Open Folder — Image-Viewer")
            .pick_folder()
        {
            self.open_path(&folder);
        }
    }

    pub fn action_copy_image(&mut self) {
        let Some(img) = &self.active_image else {
            return;
        };
        let Some(frame) = img
            .frames
            .get(self.anim_frame_index)
            .or_else(|| img.primary_frame())
        else {
            return;
        };
        match viewer_win32::copy_image_rgba_to_clipboard(
            frame.width as usize,
            frame.height as usize,
            &frame.pixels,
        ) {
            Ok(()) => self.show_toast("Image copied to clipboard", false, None),
            Err(e) => self.show_toast(format!("Copy failed: {e}"), true, None),
        }
    }

    pub fn action_copy_path(&mut self) {
        let Some(entry) = self.active_entry() else {
            return;
        };
        let text = entry.path.display().to_string();
        match viewer_win32::copy_text_to_clipboard(&text) {
            Ok(()) => self.show_toast("File path copied to clipboard", false, None),
            Err(e) => self.show_toast(format!("Copy path failed: {e}"), true, None),
        }
    }

    pub fn action_copy_hex(&mut self, rgb: [u8; 3]) {
        let hex = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
        match viewer_win32::copy_text_to_clipboard(&hex) {
            Ok(()) => {
                let msg = self.strings().toast_hex_copied(&hex);
                self.show_toast(msg, false, None);
            }
            Err(e) => self.show_toast(format!("{e}"), true, None),
        }
    }

    pub fn action_reveal_in_explorer(&mut self) {
        let Some(entry) = self.active_entry() else {
            return;
        };
        if entry.sample_id.is_some() {
            self.show_toast("Sample gallery items exist only in memory", false, None);
            return;
        }
        match viewer_win32::reveal_in_explorer(&entry.path) {
            Ok(()) => self.show_toast("Revealed in Windows Explorer", false, None),
            Err(e) => self.show_toast(format!("{e}"), true, None),
        }
    }

    pub fn action_open_rename(&mut self) {
        let Some(entry) = self.active_entry() else {
            return;
        };
        if entry.sample_id.is_some() {
            self.show_toast("Open a local file to rename it on disk", false, None);
            return;
        }
        self.rename_dialog = RenameDialogState {
            open: true,
            new_name: entry.file_name.clone(),
        };
    }

    pub fn action_commit_rename(&mut self, renderer: &mut GpuRenderer) {
        let Some(entry) = self.active_entry().cloned() else {
            return;
        };
        let trimmed = self.rename_dialog.new_name.trim().to_owned();
        if trimmed.is_empty() || trimmed == entry.file_name {
            self.rename_dialog.open = false;
            return;
        }
        let Some(parent) = entry.path.parent() else {
            return;
        };
        let new_path = parent.join(&trimmed);
        if new_path.exists() {
            self.show_toast("A file with that name already exists", true, None);
            return;
        }
        match std::fs::rename(&entry.path, &new_path) {
            Ok(()) => {
                self.engine.invalidate_path(&entry.path);
                renderer.evict_path(&entry.path);
                self.thumb_textures.remove(&entry.path);
                self.entries[self.active_index].path = new_path.clone();
                self.entries[self.active_index].file_name = trimmed.clone();
                self.rename_dialog.open = false;
                self.select_index(self.active_index);
                self.show_toast(format!("Renamed to {trimmed}"), false, None);
            }
            Err(e) => {
                self.show_toast(format!("Rename failed: {e}"), true, None);
            }
        }
    }

    pub fn action_delete_to_recycle_bin(&mut self, renderer: &mut GpuRenderer) {
        let Some(entry) = self.active_entry().cloned() else {
            return;
        };
        if entry.sample_id.is_some() {
            self.show_toast("Built-in sample images cannot be deleted", false, None);
            return;
        }
        match viewer_win32::move_to_recycle_bin(&entry.path) {
            Ok(()) => {
                self.engine.invalidate_path(&entry.path);
                renderer.evict_path(&entry.path);
                self.thumb_textures.remove(&entry.path);
                self.entries.remove(self.active_index);
                if self.entries.is_empty() {
                    self.active_image = None;
                    self.active_error = None;
                    self.loading_active = false;
                    self.crop_session.active = false;
                } else {
                    let next = self.active_index.min(self.entries.len() - 1);
                    self.select_index(next);
                }
                self.show_toast(
                    format!("Moved '{}' to Recycle Bin", entry.file_name),
                    false,
                    Some("Restore anytime from Windows Recycle Bin (Ctrl+Z in Explorer)".to_owned()),
                );
            }
            Err(e) => self.show_toast(format!("Delete failed: {e}"), true, None),
        }
    }

    pub fn action_enter_crop_mode(&mut self, stage_size: [f32; 2]) {
        if self.active_image.is_none() {
            return;
        }
        self.show_more_menu = false;
        self.context_menu_pos = None;
        self.crop_session = CropSessionState {
            active: true,
            rect: CropRectNorm {
                x: 0.10,
                y: 0.10,
                w: 0.80,
                h: 0.80,
            },
            aspect: CropAspect::Free,
            format: ExportFormat::Png,
            drag_mode: None,
            drag_start_uv: [0.0, 0.0],
            drag_start_rect: CropRectNorm::default(),
        };
        self.set_zoom_mode(ZoomMode::Fit, stage_size);
        self.notify_interaction();
    }

    pub fn action_exit_crop_mode(&mut self) {
        self.crop_session.active = false;
        self.crop_session.drag_mode = None;
        self.notify_interaction();
    }

    /// Snaps the current crop box to a centered rectangle matching `aspect`.
    pub fn apply_crop_aspect(&mut self, aspect: CropAspect) {
        self.crop_session.aspect = aspect;
        let Some(target_ratio) = aspect.ratio() else {
            return;
        };
        let Some(img) = self.active_image.as_ref() else {
            return;
        };
        let (iw, ih) = if self.quarter_turns_cw % 2 == 1 {
            (img.height as f32, img.width as f32)
        } else {
            (img.width as f32, img.height as f32)
        };
        let img_ratio = iw / ih.max(1.0);
        // Normalized crop ratio: (w * iw) / (h * ih) == target_ratio => w / h = target_ratio / img_ratio
        let norm_ratio = target_ratio / img_ratio.max(0.01);
        let (w, h) = if norm_ratio >= 1.0 {
            let w = 0.82_f32;
            let h = (w / norm_ratio).clamp(0.08, 0.86);
            ((h * norm_ratio).min(0.92), h)
        } else {
            let h = 0.82_f32;
            let w = (h * norm_ratio).clamp(0.08, 0.86);
            (w, (w / norm_ratio).min(0.92))
        };
        self.crop_session.rect = CropRectNorm {
            x: (1.0 - w) * 0.5,
            y: (1.0 - h) * 0.5,
            w,
            h,
        };
    }

    pub fn action_copy_cropped(&mut self) {
        let Some(img) = &self.active_image else {
            return;
        };
        let Some(frame) = img
            .frames
            .get(self.anim_frame_index)
            .or_else(|| img.primary_frame())
        else {
            return;
        };
        let spec = TransformSpec {
            quarter_turns_cw: self.quarter_turns_cw,
            flip_horizontal: self.flip_horizontal,
            flip_vertical: self.flip_vertical,
            crop: self.crop_session.rect,
        };
        let msg_ok = self.strings().toast_cropped_copied().to_owned();
        match extract_transformed_rgba(frame, spec) {
            Ok(cropped) => {
                let (w, h) = cropped.dimensions();
                match viewer_win32::copy_image_rgba_to_clipboard(
                    w as usize,
                    h as usize,
                    cropped.as_raw(),
                ) {
                    Ok(()) => {
                        self.crop_session.active = false;
                        self.show_toast(msg_ok, false, None);
                    }
                    Err(e) => self.show_toast(format!("{e}"), true, None),
                }
            }
            Err(e) => self.show_toast(format!("{e}"), true, None),
        }
    }

    pub fn action_save_cropped_dialog(&mut self) {
        let Some(entry) = self.active_entry().cloned() else {
            return;
        };
        let Some(img) = self.active_image.clone() else {
            return;
        };
        let Some(frame) = img
            .frames
            .get(self.anim_frame_index)
            .or_else(|| img.primary_frame())
        else {
            return;
        };

        let fmt = self.crop_session.format;
        let suggested = suggest_export_path(&entry.path, fmt);
        let default_name = suggested
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("cropped.png");
        let mut dialog = rfd::FileDialog::new()
            .set_title(self.strings().crop_save_as())
            .set_file_name(default_name)
            .add_filter(fmt.label(), &[fmt.extension()]);
        if let Some(parent) = suggested.parent()
            && parent.exists()
        {
            dialog = dialog.set_directory(parent);
        }

        let Some(dest) = dialog.save_file() else {
            return;
        };

        let spec = TransformSpec {
            quarter_turns_cw: self.quarter_turns_cw,
            flip_horizontal: self.flip_horizontal,
            flip_vertical: self.flip_vertical,
            crop: self.crop_session.rect,
        };
        let ok_prefix = self.strings().toast_saved_copy().to_owned();
        match export_transformed_copy(frame, spec, &dest, fmt) {
            Ok(saved) => {
                self.crop_session.active = false;
                let file_lbl = saved
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("copy");
                self.show_toast(format!("{ok_prefix}: {file_lbl}"), false, None);
            }
            Err(e) => self.show_toast(format!("{e}"), true, None),
        }
    }

    pub fn save_settings(&mut self) {
        self.engine.update_cache_limits(
            self.settings.ram_cache_limit_mb,
            self.settings.thumb_cache_limit_mb,
        );
        self.pending_theme_sync = true;
        if let Err(e) = self.settings.save() {
            self.show_toast(format!("Could not save settings: {e}"), true, None);
        }
    }
}

fn lerp_rgb_snap(cur: &mut [f32; 3], target: [f32; 3], k: f32) {
    for i in 0..3 {
        cur[i] += (target[i] - cur[i]) * k;
        if (target[i] - cur[i]).abs() < 0.002 {
            cur[i] = target[i];
        }
    }
}

fn rgb_close(a: [f32; 3], b: [f32; 3]) -> bool {
    (a[0] - b[0]).abs() <= 0.002
        && (a[1] - b[1]).abs() <= 0.002
        && (a[2] - b[2]).abs() <= 0.002
}

fn smooth_approach(cur: &mut f32, target: f32, speed: f32, dt: f32) {
    *cur += (target - *cur) * (1.0 - (-speed * dt).exp());
    if (target - *cur).abs() < 0.004 {
        *cur = target;
    }
}
