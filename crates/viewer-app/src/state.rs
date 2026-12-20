use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender, unbounded};
use egui::TextureHandle;
use viewer_core::{
    AmbientPalette, AnnotationItem, AnnotationTool, AppSettings, CURRENT_VERSION, ColorGrade,
    CoreEvent, CropRectNorm, DecodedImage, ExportFormat, FolderWatcher, GITHUB_LATEST_RELEASE_URL,
    ImageEngine, ImageEntry, ImageFormatKind, Language, ReleaseInfo, SortOrder, ThemeMode,
    TransformSpec, apply_in_place_binary_update, decoded_image_from_rgba, encode_rgba_to_bytes,
    export_frame_png, export_transformed_copy, extract_transformed_rgba, parse_github_release_json,
    parse_sha256_for_asset, rasterize_annotations_rgba, resize_rgba_high_quality,
    sanitize_filename, save_rgba_to_file, scan_target, sort_entries, staging_path_for,
    suggest_export_path, verify_file_sha256,
};
use viewer_render::GpuRenderer;

use crate::i18n::{ActiveLang, Strings};

#[derive(Debug, Clone)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate {
        latest_tag: String,
    },
    Available(ReleaseInfo),
    Downloading {
        downloaded: u64,
        total: u64,
    },
    Installing,
    Error(String),
}

enum UpdateEvent {
    CheckDone {
        silent: bool,
        result: Result<ReleaseInfo, String>,
    },
    DownloadProgress {
        downloaded: u64,
        total: u64,
    },
    InstallStage,
    InstallDone {
        result: Result<PathBuf, String>,
        launch_dmg: bool,
    },
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HoveredPixel {
    pub x: u32,
    pub y: u32,
    pub rgba: [u8; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SampleRadius {
    #[default]
    Px1,
    Px3,
    Px5,
}

impl SampleRadius {
    pub fn half_extent(self) -> i32 {
        match self {
            Self::Px1 => 0,
            Self::Px3 => 1,
            Self::Px5 => 2,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Px1 => "1×1",
            Self::Px3 => "3×3",
            Self::Px5 => "5×5",
        }
    }
}

/// Real-time 9×9 pixel neighborhood sampled for the on-canvas Eyedropper Magnifier Loupe.
#[derive(Debug, Clone, Copy)]
pub struct LoupePatch {
    pub grid: [[[u8; 4]; 9]; 9],
    pub center: HoveredPixel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CompareMode {
    /// Compares the current image's live edits (left) against its untouched original (right).
    #[default]
    BeforeAfter,
    /// Compares the current image (A, left) against another image from the folder (B, right).
    TwoFiles,
}

#[derive(Debug, Clone)]
pub struct CompareSessionState {
    pub active: bool,
    pub mode: CompareMode,
    pub second_index: usize,
    /// Normalized horizontal split curtain position (`0.05..=0.95`).
    pub split_t: f32,
    pub dragging: bool,
}

impl Default for CompareSessionState {
    fn default() -> Self {
        Self {
            active: false,
            mode: CompareMode::BeforeAfter,
            second_index: 0,
            split_t: 0.5,
            dragging: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ResizeExportState {
    pub open: bool,
    pub width: u32,
    pub height: u32,
    pub lock_aspect: bool,
    pub format: ExportFormat,
    pub jpeg_quality: u8,
    pub estimated_bytes: Option<usize>,
    pub estimate_dirty: bool,
}

impl Default for ResizeExportState {
    fn default() -> Self {
        Self {
            open: false,
            width: 1920,
            height: 1080,
            lock_aspect: true,
            format: ExportFormat::WebP,
            jpeg_quality: 88,
            estimated_bytes: None,
            estimate_dirty: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AnnotationSessionState {
    pub active: bool,
    pub tool: AnnotationTool,
    pub color: [u8; 4],
    pub thickness_norm: f32,
    pub items: Vec<AnnotationItem>,
    pub draft: Option<AnnotationItem>,
}

impl Default for AnnotationSessionState {
    fn default() -> Self {
        Self {
            active: false,
            tool: AnnotationTool::Arrow,
            color: [239, 68, 68, 255],
            thickness_norm: 0.007,
            items: Vec::new(),
            draft: None,
        }
    }
}

/// Complete viewer application state decoupled from the `winit` event loop plumbing.
/// Snapshot of non-destructive per-image edits enabling full multi-step Undo / Redo (`Ctrl+Z` / `Ctrl+Y`).
#[derive(Debug, Clone, PartialEq)]
pub struct ImageEditSnapshot {
    pub quarter_turns_cw: u8,
    pub flip_horizontal: bool,
    pub flip_vertical: bool,
    pub color_grade: ColorGrade,
    pub annotations: Vec<AnnotationItem>,
}

const MAX_UNDO_STEPS: usize = 50;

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
    pub anim_speed: f32,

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
    pub settings_search: String,
    pub settings_open_sections: [bool; 5],
    pub show_hotkeys: bool,
    pub histogram_channel: HistogramChannel,
    pub histogram_range: Option<(u8, u8)>,
    pub histogram_drag_anchor: Option<u8>,
    pub inspector_customize_open: bool,
    pub inspector_resizing: bool,
    pub eyedropper_active: bool,
    pub sample_radius: SampleRadius,
    pub hovered_pixel: Option<HoveredPixel>,
    pub pinned_pixel: Option<HoveredPixel>,
    pub picked_history: Vec<HoveredPixel>,
    pub loupe_patch: Option<(egui::Pos2, LoupePatch)>,
    pub rename_dialog: RenameDialogState,
    pub crop_session: CropSessionState,
    pub compare: CompareSessionState,
    pub color_grade: ColorGrade,
    pub show_adjust_panel: bool,
    pub adjust_hold_original: bool,
    pub resize_dialog: ResizeExportState,
    pub annotate: AnnotationSessionState,
    pub undo_stack: Vec<ImageEditSnapshot>,
    pub redo_stack: Vec<ImageEditSnapshot>,
    pub grade_drag_origin: Option<ImageEditSnapshot>,
    pub grid_view_open: bool,
    pub grid_filter_favorites: bool,
    pub grid_search: String,
    pub slideshow_active: bool,
    pub slideshow_last_step: Instant,
    pub always_on_top: bool,
    pub pending_always_on_top_sync: bool,
    pub current_folder: Option<PathBuf>,
    pub folder_watcher: Option<FolderWatcher>,
    pub clipboard_counter: u32,
    /// Remembers the disk image that was open right before a `Ctrl+V` clipboard paste so
    /// dismissing/canceling the pasted image smoothly restores where the user left off.
    pub pre_clipboard_path: Option<PathBuf>,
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
    pub adjust_anim: f32,
    pub home_enter_anim: f32,
    pub zoom_hud_since: Option<Instant>,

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

    // In-app async auto-updater state & channel
    pub update_status: UpdateStatus,
    pub update_banner_dismissed: bool,
    update_tx: Sender<UpdateEvent>,
    update_rx: Receiver<UpdateEvent>,
    update_wake: Option<Arc<dyn Fn() + Send + Sync>>,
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
        let (update_tx, update_rx) = unbounded();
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
            anim_speed: 1.0,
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
            settings_search: String::new(),
            settings_open_sections: [true, false, false, false, false],
            show_hotkeys: false,
            histogram_channel: HistogramChannel::RgbAndLuma,
            histogram_range: None,
            histogram_drag_anchor: None,
            inspector_customize_open: false,
            inspector_resizing: false,
            eyedropper_active: false,
            sample_radius: SampleRadius::Px1,
            hovered_pixel: None,
            pinned_pixel: None,
            picked_history: Vec::new(),
            loupe_patch: None,
            rename_dialog: RenameDialogState::default(),
            crop_session: CropSessionState::default(),
            compare: CompareSessionState::default(),
            color_grade: ColorGrade::default(),
            show_adjust_panel: false,
            adjust_hold_original: false,
            resize_dialog: ResizeExportState::default(),
            annotate: AnnotationSessionState::default(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            grade_drag_origin: None,
            grid_view_open: false,
            grid_filter_favorites: false,
            grid_search: String::new(),
            slideshow_active: false,
            slideshow_last_step: now,
            always_on_top: false,
            pending_always_on_top_sync: false,
            current_folder: None,
            folder_watcher: None,
            clipboard_counter: 0,
            pre_clipboard_path: None,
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
            adjust_anim: 0.0,
            home_enter_anim: if reduced_motion || screenshot_mode {
                1.0
            } else {
                0.0
            },
            zoom_hud_since: None,
            thumb_textures: HashMap::new(),
            visible_thumb_indices: Vec::new(),
            last_style_key: None,
            rng_state: 0x9E37_79B9_7F4A_7C15,
            wheel_nav_accum: 0.0,
            pending_fullscreen_toggle: false,
            pending_theme_sync: true,
            pending_exit: false,
            update_status: UpdateStatus::Idle,
            update_banner_dismissed: false,
            update_tx,
            update_rx,
            update_wake: None,
        };

        if let Some(target) = initial_target {
            state.open_path(&target);
        }

        state
    }

    pub fn has_image(&self) -> bool {
        !self.entries.is_empty()
    }

    pub fn active_is_clipboard(&self) -> bool {
        self.active_entry().is_some_and(ImageEntry::is_clipboard)
    }

    pub fn set_wake_callback(&mut self, wake: Arc<dyn Fn() + Send + Sync>) {
        self.engine.set_wake_callback(Arc::clone(&wake));
        self.update_wake = Some(wake);
    }

    /// Starts an asynchronous GitHub Releases update check on a background thread.
    /// When `silent == true` (automatic startup check), offline/up-to-date results stay quiet.
    pub fn action_check_updates(&mut self, silent: bool) {
        if matches!(
            self.update_status,
            UpdateStatus::Checking
                | UpdateStatus::Downloading { .. }
                | UpdateStatus::Installing
        ) {
            return;
        }
        self.update_status = UpdateStatus::Checking;
        let tx = self.update_tx.clone();
        let wake = self.update_wake.clone();

        std::thread::Builder::new()
            .name("update-checker".to_owned())
            .spawn(move || {
                let result = viewer_win32::http_get_bytes(GITHUB_LATEST_RELEASE_URL)
                    .map_err(|e| e.to_string())
                    .and_then(|bytes| parse_github_release_json(&bytes));
                let _ = tx.send(UpdateEvent::CheckDone { silent, result });
                if let Some(w) = wake {
                    w();
                }
            })
            .ok();
    }

    /// Downloads the verified release binary in the background, verifies SHA-256 against
    /// `SHA256SUMS.txt`, atomically swaps the installed executable in-place, and relaunches.
    pub fn action_install_update(&mut self) {
        let info = match &self.update_status {
            UpdateStatus::Available(info) => info.clone(),
            _ => return,
        };
        let total_hint = info.asset_size;
        self.update_status = UpdateStatus::Downloading {
            downloaded: 0,
            total: total_hint,
        };
        self.update_banner_dismissed = false;

        let tx = self.update_tx.clone();
        let wake = self.update_wake.clone();

        std::thread::Builder::new()
            .name("update-installer".to_owned())
            .spawn(move || {
                let is_macos_dmg = cfg!(target_os = "macos")
                    && info.asset_name.to_ascii_lowercase().ends_with(".dmg");

                let outcome: Result<PathBuf, String> = (|| {
                    let current_exe = std::env::current_exe()
                        .map_err(|e| format!("Cannot locate running executable: {e}"))?;

                    let staged_path = if is_macos_dmg {
                        std::env::temp_dir().join(&info.asset_name)
                    } else {
                        staging_path_for(&current_exe)
                    };

                    let mut last_reported = 0u64;
                    let mut on_progress = |dl: u64, total_opt: Option<u64>| {
                        let total = total_opt.unwrap_or(total_hint).max(dl);
                        if dl == 0 || dl.saturating_sub(last_reported) >= 64 * 1024 || dl == total {
                            last_reported = dl;
                            let _ = tx.send(UpdateEvent::DownloadProgress {
                                downloaded: dl,
                                total,
                            });
                            if let Some(w) = &wake {
                                w();
                            }
                        }
                    };

                    viewer_win32::http_download_to_file(
                        &info.download_url,
                        &staged_path,
                        &mut on_progress,
                    )
                    .map_err(|e| {
                        let _ = std::fs::remove_file(&staged_path);
                        e.to_string()
                    })?;

                    let _ = tx.send(UpdateEvent::InstallStage);
                    if let Some(w) = &wake {
                        w();
                    }

                    // Verify SHA-256 against published SHA256SUMS.txt before swapping binary
                    if let Some(sums_url) = &info.checksums_url {
                        let sums_bytes = viewer_win32::http_get_bytes(sums_url).map_err(|e| {
                            let _ = std::fs::remove_file(&staged_path);
                            format!("Failed to download SHA256SUMS.txt: {e}")
                        })?;
                        let sums_text = String::from_utf8_lossy(&sums_bytes);
                        if let Some(expected_hash) =
                            parse_sha256_for_asset(&sums_text, &info.asset_name)
                        {
                            let valid = verify_file_sha256(&staged_path, &expected_hash)?;
                            if !valid {
                                let _ = std::fs::remove_file(&staged_path);
                                return Err(
                                    "SHA-256 checksum mismatch — update aborted for safety"
                                        .to_owned(),
                                );
                            }
                        }
                    }

                    if is_macos_dmg {
                        Ok(staged_path)
                    } else {
                        apply_in_place_binary_update(&staged_path, &current_exe)?;
                        Ok(current_exe)
                    }
                })();

                let _ = tx.send(UpdateEvent::InstallDone {
                    result: outcome,
                    launch_dmg: is_macos_dmg,
                });
                if let Some(w) = wake {
                    w();
                }
            })
            .ok();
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
        let mut scan = scan_target(target);
        if scan.entries.is_empty() {
            self.show_toast(
                format!("No supported images found in '{}'", scan.folder.display()),
                true,
                None,
            );
            return;
        }
        let requested_path = scan
            .entries
            .get(scan.initial_index)
            .map(|e| e.path.clone());
        sort_entries(&mut scan.entries, self.settings.sort_order);
        let initial_index = requested_path
            .as_ref()
            .and_then(|rp| scan.entries.iter().position(|e| e.path == *rp))
            .unwrap_or(0);

        self.entries = scan.entries;
        self.crop_session.active = false;
        self.annotate.active = false;
        self.annotate.items.clear();
        self.compare.active = false;
        self.grid_view_open = false;
        self.thumb_textures.clear();
        self.engine.clear_all_caches();
        self.current_folder = Some(scan.folder.clone());
        if !self.screenshot_mode {
            self.folder_watcher = Some(FolderWatcher::start(
                scan.folder,
                self.update_wake.clone(),
            ));
        }
        self.select_index(initial_index);
        if let Some(entry) = self.active_entry().cloned() {
            self.settings.record_recent_file(&entry.path);
            if !self.screenshot_mode {
                self.save_settings();
            }
        }
    }

    /// Refreshes the active folder listing after an external file addition/removal while
    /// preserving the currently viewed image when it still exists.
    pub fn refresh_current_folder(&mut self, renderer: &mut GpuRenderer) {
        let Some(folder) = self.current_folder.clone() else {
            return;
        };
        let active_path = self.active_entry().map(|e| e.path.clone());
        let mut scan = scan_target(&folder);
        sort_entries(&mut scan.entries, self.settings.sort_order);

        if scan.entries.is_empty() {
            self.entries.clear();
            self.active_image = None;
            self.compare.active = false;
            return;
        }

        // Remove GPU textures for deleted files
        self.thumb_textures
            .retain(|p, _| scan.entries.iter().any(|e| e.path == *p));

        let new_idx = active_path
            .as_ref()
            .and_then(|ap| scan.entries.iter().position(|e| e.path == *ap))
            .unwrap_or_else(|| self.active_index.min(scan.entries.len() - 1));
        let same_active = active_path.as_ref() == scan.entries.get(new_idx).map(|e| &e.path);

        self.entries = scan.entries;
        self.active_index = new_idx;
        if !same_active {
            if let Some(old) = active_path {
                renderer.evict_path(&old);
            }
            self.select_index(new_idx);
        }
    }

    pub fn select_index(&mut self, idx: usize) {
        if self.entries.is_empty() {
            return;
        }
        let clamped = idx.min(self.entries.len() - 1);
        self.active_index = clamped;
        self.active_error = None;
        self.hovered_pixel = None;
        self.pinned_pixel = None;
        self.loupe_patch = None;
        self.histogram_range = None;
        self.histogram_drag_anchor = None;
        self.color_grade = ColorGrade::default();
        self.annotate.items.clear();
        self.annotate.draft = None;
        self.clear_edit_history();
        self.anim_frame_index = 0;
        self.anim_last_step = Instant::now();
        self.quarter_turns_cw = 0;
        self.flip_horizontal = false;
        self.flip_vertical = false;
        self.zoom_mode = ZoomMode::Fit;
        self.pan_px = [0.0, 0.0];
        self.target_pan_px = [0.0, 0.0];
        self.zoom_hud_since = None;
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

    pub fn current_edit_snapshot(&self) -> ImageEditSnapshot {
        ImageEditSnapshot {
            quarter_turns_cw: self.quarter_turns_cw,
            flip_horizontal: self.flip_horizontal,
            flip_vertical: self.flip_vertical,
            color_grade: self.color_grade,
            annotations: self.annotate.items.clone(),
        }
    }

    pub fn clear_edit_history(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.grade_drag_origin = None;
    }

    /// Saves the current edit state onto the Undo stack before mutating the image.
    pub fn push_undo_snapshot(&mut self) {
        self.flush_grade_drag_history();
        let snap = self.current_edit_snapshot();
        if self.undo_stack.last() != Some(&snap) {
            if self.undo_stack.len() >= MAX_UNDO_STEPS {
                self.undo_stack.remove(0);
            }
            self.undo_stack.push(snap);
        }
        self.redo_stack.clear();
    }

    /// Saves a previously captured edit snapshot if the current state differs from it.
    pub fn push_undo_state(&mut self, prev: ImageEditSnapshot) {
        if prev == self.current_edit_snapshot() {
            return;
        }
        if self.undo_stack.last() != Some(&prev) {
            if self.undo_stack.len() >= MAX_UNDO_STEPS {
                self.undo_stack.remove(0);
            }
            self.undo_stack.push(prev);
        }
        self.redo_stack.clear();
    }

    /// Commits a coalesced Color Grading slider drag as a single Undo step.
    pub fn flush_grade_drag_history(&mut self) {
        if let Some(origin) = self.grade_drag_origin.take() {
            self.push_undo_state(origin);
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty() || self.grade_drag_origin.is_some()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    fn apply_edit_snapshot(&mut self, snap: ImageEditSnapshot) {
        self.quarter_turns_cw = snap.quarter_turns_cw % 4;
        self.flip_horizontal = snap.flip_horizontal;
        self.flip_vertical = snap.flip_vertical;
        self.color_grade = snap.color_grade;
        self.annotate.items = snap.annotations;
        self.annotate.draft = None;
    }

    pub fn action_undo(&mut self) -> bool {
        self.flush_grade_drag_history();
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        let cur = self.current_edit_snapshot();
        if self.redo_stack.len() >= MAX_UNDO_STEPS {
            self.redo_stack.remove(0);
        }
        self.redo_stack.push(cur);
        self.apply_edit_snapshot(prev);
        let msg = self.strings().toast_undone().to_owned();
        self.show_toast(msg, false, None);
        self.notify_interaction();
        true
    }

    pub fn action_redo(&mut self) -> bool {
        self.flush_grade_drag_history();
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        let cur = self.current_edit_snapshot();
        if self.undo_stack.len() >= MAX_UNDO_STEPS {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(cur);
        self.apply_edit_snapshot(next);
        let msg = self.strings().toast_redone().to_owned();
        self.show_toast(msg, false, None);
        self.notify_interaction();
        true
    }

    pub fn action_reset_color_grade(&mut self) {
        if self.color_grade.is_neutral() {
            return;
        }
        self.push_undo_snapshot();
        self.color_grade = ColorGrade::default();
        self.notify_interaction();
    }

    pub fn rotate_cw(&mut self) {
        self.push_undo_snapshot();
        self.quarter_turns_cw = (self.quarter_turns_cw + 1) % 4;
        self.notify_interaction();
    }

    pub fn rotate_ccw(&mut self) {
        self.push_undo_snapshot();
        self.quarter_turns_cw = (self.quarter_turns_cw + 3) % 4;
        self.notify_interaction();
    }

    pub fn toggle_flip_h(&mut self) {
        self.push_undo_snapshot();
        self.flip_horizontal = !self.flip_horizontal;
        self.notify_interaction();
    }

    pub fn toggle_flip_v(&mut self) {
        self.push_undo_snapshot();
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
        if !self.screenshot_mode && self.has_image() && !self.crop_session.active && !self.annotate.active {
            self.zoom_hud_since = Some(Instant::now());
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
        if !self.screenshot_mode && self.has_image() {
            self.zoom_hud_since = Some(Instant::now());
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

    /// Computes the clamped logical width of the right-side Inspector drawer for a given viewport.
    pub fn effective_inspector_width(&self, screen_w: f32) -> f32 {
        let max_w = (screen_w * 0.52).clamp(240.0, 540.0);
        self.settings.inspector.width.clamp(240.0, max_w).round()
    }

    /// Toggles interactive Eyedropper ("Пипетка") mode with on-canvas 9×9 pixel loupe.
    pub fn toggle_eyedropper(&mut self) {
        if !self.has_image() {
            return;
        }
        self.eyedropper_active = !self.eyedropper_active;
        if self.eyedropper_active {
            self.settings.show_inspector = true;
            self.settings.inspector.show_pixel_loupe = true;
            self.settings.inspector.open_pixel_loupe = true;
            self.show_more_menu = false;
            self.context_menu_pos = None;
        } else {
            self.loupe_patch = None;
        }
        self.notify_interaction();
    }

    /// Pins/locks a sampled pixel color in the Inspector and records it in recent history.
    pub fn pin_pixel(&mut self, px: HoveredPixel, copy_hex: bool) {
        self.pinned_pixel = Some(px);
        // Deduplicate by exact RGBA so repeated picks move the swatch to the front cleanly.
        self.picked_history.retain(|old| old.rgba != px.rgba);
        self.picked_history.insert(0, px);
        if self.picked_history.len() > 6 {
            self.picked_history.truncate(6);
        }
        if copy_hex {
            self.action_copy_hex([px.rgba[0], px.rgba[1], px.rgba[2]]);
        }
        self.notify_interaction();
    }

    /// Samples the exact image pixel (with optional 3×3 or 5×5 neighborhood averaging) under
    /// the logical pointer coordinate in O(1) time without any GPU readback.
    /// When `eyedropper_active` is enabled, also captures a 9×9 pixel patch for the live canvas loupe.
    pub fn update_hovered_pixel(
        &mut self,
        pointer_logical: Option<egui::Pos2>,
        viewport_w: u32,
        viewport_h: u32,
        ppp: f32,
    ) {
        if !self.eyedropper_active
            && (!self.settings.show_inspector || !self.settings.inspector.show_pixel_loupe)
        {
            self.loupe_patch = None;
            return;
        }
        let Some(pos) = pointer_logical else {
            self.loupe_patch = None;
            return;
        };
        let Some(img) = self.active_image.as_ref() else {
            self.hovered_pixel = None;
            self.loupe_patch = None;
            return;
        };
        let Some(frame) = img
            .frames
            .get(self.anim_frame_index)
            .or_else(|| img.primary_frame())
        else {
            self.loupe_patch = None;
            return;
        };
        if frame.width == 0 || frame.height == 0 || self.zoom_scale <= 0.0001 {
            self.loupe_patch = None;
            return;
        }

        let (stage_off, _) = self.stage_offset_and_size(viewport_w, viewport_h, ppp);
        let center_x = viewport_w as f32 * 0.5 + stage_off[0] + self.pan_px[0];
        let center_y = viewport_h as f32 * 0.5 + stage_off[1] + self.pan_px[1];

        let (disp_w, disp_h) = if self.quarter_turns_cw % 2 == 1 {
            (frame.height as f32 * self.zoom_scale, frame.width as f32 * self.zoom_scale)
        } else {
            (frame.width as f32 * self.zoom_scale, frame.height as f32 * self.zoom_scale)
        };

        let dx = pos.x * ppp - center_x;
        let dy = pos.y * ppp - center_y;
        let u = dx / disp_w.max(1.0) + 0.5;
        let v = dy / disp_h.max(1.0) + 0.5;
        if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
            self.loupe_patch = None;
            return;
        }

        // Inverse of shader UV mapping (mirror flips, then CW rotation).
        let mut sx = u - 0.5;
        let mut sy = v - 0.5;
        if self.flip_horizontal {
            sx = -sx;
        }
        if self.flip_vertical {
            sy = -sy;
        }
        let (rx, ry) = match self.quarter_turns_cw % 4 {
            1 => (sy, -sx),
            2 => (-sx, -sy),
            3 => (-sy, sx),
            _ => (sx, sy),
        };
        let src_u = (rx + 0.5).clamp(0.0, 0.999_999);
        let src_v = (ry + 0.5).clamp(0.0, 0.999_999);

        let fw = frame.width as i32;
        let fh = frame.height as i32;
        let px = ((src_u * frame.width as f32) as i32).clamp(0, fw - 1);
        let py = ((src_v * frame.height as f32) as i32).clamp(0, fh - 1);

        let read_rgba = |ix: i32, iy: i32| -> [u8; 4] {
            let cx = ix.clamp(0, fw - 1) as usize;
            let cy = iy.clamp(0, fh - 1) as usize;
            let idx = (cy * (frame.width as usize) + cx) * 4;
            if idx + 3 < frame.pixels.len() {
                [
                    frame.pixels[idx],
                    frame.pixels[idx + 1],
                    frame.pixels[idx + 2],
                    frame.pixels[idx + 3],
                ]
            } else {
                [0, 0, 0, 0]
            }
        };

        let half = self.sample_radius.half_extent();
        let sampled_rgba = if half == 0 {
            read_rgba(px, py)
        } else {
            let mut sum = [0u32; 4];
            let mut cnt = 0u32;
            for oy in -half..=half {
                for ox in -half..=half {
                    let c = read_rgba(px + ox, py + oy);
                    sum[0] += u32::from(c[0]);
                    sum[1] += u32::from(c[1]);
                    sum[2] += u32::from(c[2]);
                    sum[3] += u32::from(c[3]);
                    cnt += 1;
                }
            }
            let d = cnt.max(1);
            [
                ((sum[0] + d / 2) / d) as u8,
                ((sum[1] + d / 2) / d) as u8,
                ((sum[2] + d / 2) / d) as u8,
                ((sum[3] + d / 2) / d) as u8,
            ]
        };

        let orig_x = if frame.width != img.original_width && frame.width > 0 {
            ((px as u64 * img.original_width as u64) / frame.width as u64) as u32
        } else {
            px as u32
        };
        let orig_y = if frame.height != img.original_height && frame.height > 0 {
            ((py as u64 * img.original_height as u64) / frame.height as u64) as u32
        } else {
            py as u32
        };
        let hp = HoveredPixel {
            x: orig_x,
            y: orig_y,
            rgba: sampled_rgba,
        };
        self.hovered_pixel = Some(hp);

        if self.eyedropper_active {
            let mut grid = [[[0u8; 4]; 9]; 9];
            for (gy, row) in grid.iter_mut().enumerate() {
                for (gx, cell) in row.iter_mut().enumerate() {
                    let ox = gx as i32 - 4;
                    let oy = gy as i32 - 4;
                    *cell = read_rgba(px + ox, py + oy);
                }
            }
            self.loupe_patch = Some((pos, LoupePatch { grid, center: hp }));
        } else {
            self.loupe_patch = None;
        }
    }

    /// Computes the open canvas stage rectangle (in physical pixels) accounting for visible HUD panels
    /// so the image enjoys maximum edge-to-edge breathing room (ImageGlass 9 feel).
    pub fn stage_offset_and_size(&self, viewport_w: u32, viewport_h: u32, ppp: f32) -> ([f32; 2], [f32; 2]) {
        let vw = viewport_w as f32;
        let vh = viewport_h as f32;
        let edit_overlay = self.crop_session.active || self.annotate.active;
        let top_pad = if edit_overlay {
            66.0 * ppp
        } else {
            58.0 * ppp * self.hud_alpha
        };
        let bottom_pad = if edit_overlay {
            80.0 * ppp
        } else {
            (16.0 + 70.0 * self.filmstrip_anim * self.hud_alpha) * ppp
        };
        let drawer_w = self.effective_inspector_width(vw / ppp.max(0.5));
        let base_side = if edit_overlay {
            42.0
        } else {
            52.0 * self.hud_alpha
        };
        let right_pad = if edit_overlay {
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

        // 0. Drain background auto-updater events without blocking
        while let Ok(uev) = self.update_rx.try_recv() {
            match uev {
                UpdateEvent::CheckDone { silent, result } => match result {
                    Ok(info) => {
                        if info.is_newer_than_current() {
                            self.update_status = UpdateStatus::Available(info);
                            self.update_banner_dismissed = false;
                        } else {
                            let tag = format!("v{CURRENT_VERSION}");
                            self.update_status = UpdateStatus::UpToDate {
                                latest_tag: tag.clone(),
                            };
                            if !silent {
                                let msg = self.strings().update_up_to_date(&tag);
                                self.show_toast(msg, false, None);
                            }
                        }
                    }
                    Err(err) => {
                        if silent {
                            self.update_status = UpdateStatus::Idle;
                        } else {
                            self.update_status = UpdateStatus::Error(err.clone());
                            self.show_toast(err, true, None);
                        }
                    }
                },
                UpdateEvent::DownloadProgress { downloaded, total } => {
                    if let UpdateStatus::Downloading {
                        downloaded: dl,
                        total: tot,
                        ..
                    } = &mut self.update_status
                    {
                        *dl = downloaded;
                        *tot = total;
                    }
                }
                UpdateEvent::InstallStage => {
                    if matches!(self.update_status, UpdateStatus::Downloading { .. }) {
                        self.update_status = UpdateStatus::Installing;
                    }
                }
                UpdateEvent::InstallDone { result, launch_dmg } => match result {
                    Ok(path) => {
                        if launch_dmg {
                            let _ = std::process::Command::new("open").arg(&path).spawn();
                            self.update_status = UpdateStatus::Idle;
                        } else {
                            // Relaunch updated executable in-place, preserving currently opened image!
                            let mut cmd = std::process::Command::new(&path);
                            if let Some(entry) = self.active_entry()
                                && entry.sample_id.is_none()
                            {
                                cmd.arg(&entry.path);
                            }
                            match cmd.spawn() {
                                Ok(_) => {
                                    self.pending_exit = true;
                                }
                                Err(e) => {
                                    let msg = format!("Updated, please restart manually: {e}");
                                    self.update_status = UpdateStatus::Error(msg.clone());
                                    self.show_toast(msg, true, None);
                                }
                            }
                        }
                    }
                    Err(err) => {
                        self.update_status = UpdateStatus::Error(err.clone());
                        self.show_toast(err, true, None);
                    }
                },
            }
        }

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

        // Ensure compare image (B) is decoded & uploaded to GPU L1 cache in Two-Files Compare mode
        if self.compare.active
            && self.compare.mode == CompareMode::TwoFiles
            && self.entries.len() > 1
        {
            let b_idx = self.compare.second_index.min(self.entries.len() - 1);
            if let Some(b_entry) = self.entries.get(b_idx).cloned()
                && !renderer.has_full_texture(&b_entry.path)
            {
                if let Some(hit) = self.engine.get_cached_image(&b_entry.path) {
                    renderer.upload_image(&b_entry.path, &hit, 0);
                } else {
                    self.engine.request_prefetch_entry(b_idx, &b_entry);
                }
            }
        }

        // Poll lightweight background folder watcher for external additions/removals
        if let Some(watcher) = &self.folder_watcher
            && watcher.poll_changed()
        {
            self.refresh_current_folder(renderer);
        }

        // Advance slideshow automatically when enabled
        if self.slideshow_active && self.entries.len() > 1 && !self.crop_session.active && !self.annotate.active {
            let interval = Duration::from_secs_f32(self.settings.slideshow_interval_secs.clamp(1.0, 30.0));
            if now.duration_since(self.slideshow_last_step) >= interval {
                self.slideshow_last_step = now;
                self.navigate_delta(1);
            }
        }

        // 2. Advance animated GIF / WebP frames
        if !self.anim_paused
            && let (Some(entry_path), Some(img)) = (
                self.active_entry().map(|e| e.path.clone()),
                self.active_image.as_ref(),
            )
                && img.is_animated() {
                    let base_delay = img
                        .frames
                        .get(self.anim_frame_index)
                        .map(|f| f.delay)
                        .unwrap_or(Duration::from_millis(80));
                    let scaled_ms = (base_delay.as_secs_f32() * 1000.0 / self.anim_speed.clamp(0.25, 4.0))
                        .round()
                        .max(16.0) as u64;
                    let delay = Duration::from_millis(scaled_ms);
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
            || self.resize_dialog.open
            || self.grid_view_open
            || self.crop_session.active
            || self.annotate.active
            || self.show_adjust_panel
            || self.compare.active
            || self.inspector_resizing
            || self.inspector_customize_open
            || self.eyedropper_active
            || !self.has_image();
        let keep_hud_visible = self.screenshot_mode
            || self.hud_hovered
            || modal_open
            || self.settings.hud_autohide_secs <= 0.05
            || now.duration_since(self.last_interaction).as_secs_f32()
                < self.settings.hud_autohide_secs;

        let target_hud = if keep_hud_visible { 1.0 } else { 0.0 };
        let target_insp = if self.settings.show_inspector && self.has_image() && !self.crop_session.active && !self.annotate.active {
            1.0
        } else {
            0.0
        };
        let target_film = if self.settings.show_filmstrip && self.has_image() && !self.crop_session.active && !self.annotate.active {
            1.0
        } else {
            0.0
        };
        let target_more = if self.show_more_menu { 1.0 } else { 0.0 };
        let any_modal = self.show_settings
            || self.show_hotkeys
            || self.rename_dialog.open
            || self.resize_dialog.open
            || self.grid_view_open;
        let target_modal = if any_modal { 1.0 } else { 0.0 };
        let target_adjust = if self.show_adjust_panel
            && self.has_image()
            && !self.crop_session.active
            && !self.annotate.active
        {
            1.0
        } else {
            0.0
        };
        let target_home = if !self.has_image() { 1.0 } else { 0.0 };

        if self.reduced_motion || self.screenshot_mode {
            self.hud_alpha = target_hud;
            self.inspector_anim = target_insp;
            self.filmstrip_anim = target_film;
            self.more_menu_anim = target_more;
            self.modal_anim = target_modal;
            self.adjust_anim = target_adjust;
            self.home_enter_anim = target_home;
        } else {
            let hud_speed = if target_hud > self.hud_alpha { 12.0 } else { 4.5 };
            smooth_approach(&mut self.hud_alpha, target_hud, hud_speed, dt);
            smooth_approach(&mut self.inspector_anim, target_insp, 14.0, dt);
            smooth_approach(&mut self.filmstrip_anim, target_film, 14.0, dt);
            smooth_approach(&mut self.more_menu_anim, target_more, 20.0, dt);
            smooth_approach(&mut self.modal_anim, target_modal, 18.0, dt);
            smooth_approach(&mut self.adjust_anim, target_adjust, 16.0, dt);
            smooth_approach(&mut self.home_enter_anim, target_home, 11.0, dt);
        }

        // Expire transient floating zoom readout pill after 0.9s
        if let Some(since) = self.zoom_hud_since
            && now.duration_since(since) >= Duration::from_millis(900)
        {
            self.zoom_hud_since = None;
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
            || self.resize_dialog.open
            || self.grid_view_open
            || self.crop_session.active
            || self.annotate.active
            || self.show_adjust_panel
            || self.compare.active
            || self.inspector_resizing
            || self.inspector_customize_open
            || self.eyedropper_active
            || !self.has_image();
        let keep_hud = self.hud_hovered
            || modal_open
            || self.settings.hud_autohide_secs <= 0.05
            || now.duration_since(self.last_interaction).as_secs_f32()
                < self.settings.hud_autohide_secs;

        let target_hud = if keep_hud { 1.0 } else { 0.0 };
        let target_insp = if self.settings.show_inspector && self.has_image() && !self.crop_session.active && !self.annotate.active {
            1.0
        } else {
            0.0
        };
        let target_film = if self.settings.show_filmstrip && self.has_image() && !self.crop_session.active && !self.annotate.active {
            1.0
        } else {
            0.0
        };
        let target_more = if self.show_more_menu { 1.0 } else { 0.0 };
        let target_modal = if self.show_settings
            || self.show_hotkeys
            || self.rename_dialog.open
            || self.resize_dialog.open
            || self.grid_view_open
        {
            1.0
        } else {
            0.0
        };

        let target_adjust = if self.show_adjust_panel
            && self.has_image()
            && !self.crop_session.active
            && !self.annotate.active
        {
            1.0
        } else {
            0.0
        };
        let target_home = if !self.has_image() { 1.0 } else { 0.0 };

        let animating = (self.hud_alpha - target_hud).abs() > 0.002
            || (self.inspector_anim - target_insp).abs() > 0.002
            || (self.filmstrip_anim - target_film).abs() > 0.002
            || (self.more_menu_anim - target_more).abs() > 0.002
            || (self.modal_anim - target_modal).abs() > 0.002
            || (self.adjust_anim - target_adjust).abs() > 0.002
            || (self.home_enter_anim - target_home).abs() > 0.002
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

        // Transient floating zoom readout pill animates fade-in / fade-out cleanly
        if let Some(since) = self.zoom_hud_since {
            let elapsed = now.duration_since(since);
            if elapsed < Duration::from_millis(140) || elapsed >= Duration::from_millis(620) {
                return RedrawSchedule::Immediate;
            }
        }

        let mut next_deadline: Option<Instant> = None;
        let mut push_deadline = |t: Instant| {
            next_deadline = Some(match next_deadline {
                Some(cur) => cur.min(t),
                None => t,
            });
        };

        // Slideshow next slide deadline
        if self.slideshow_active && self.entries.len() > 1 {
            let interval = Duration::from_secs_f32(self.settings.slideshow_interval_secs.clamp(1.0, 30.0));
            push_deadline(self.slideshow_last_step + interval);
        }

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

        // Transient floating zoom readout pill fade-out schedule
        if let Some(since) = self.zoom_hud_since {
            push_deadline(since + Duration::from_millis(620));
        }

        // Toast smooth entrance, progress hairline, and fade-out
        if let Some(toast) = &self.toast {
            if !self.reduced_motion {
                return RedrawSchedule::Immediate;
            }
            push_deadline(toast.created_at + toast.duration);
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
        if entry.is_clipboard() {
            let msg = self.strings().toast_clipboard_not_on_disk().to_owned();
            self.show_toast(msg, false, None);
            return;
        }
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

    pub fn action_copy_text_with_toast(&mut self, text: &str, toast: String) {
        match viewer_win32::copy_text_to_clipboard(text) {
            Ok(()) => self.show_toast(toast, false, None),
            Err(e) => self.show_toast(format!("{e}"), true, None),
        }
    }

    pub fn action_copy_palette(&mut self) {
        let Some(img) = &self.active_image else {
            return;
        };
        if img.dominant_colors.is_empty() {
            return;
        }
        let hex_list = img
            .dominant_colors
            .iter()
            .map(|c| format!("#{:02X}{:02X}{:02X}", c.rgb[0], c.rgb[1], c.rgb[2]))
            .collect::<Vec<_>>()
            .join(", ");
        let toast = self.strings().toast_palette_copied().to_owned();
        self.action_copy_text_with_toast(&hex_list, toast);
    }

    pub fn action_copy_all_metadata(&mut self, renderer: &GpuRenderer) {
        let Some(img) = &self.active_image else {
            return;
        };
        let mut lines = Vec::new();
        if let Some(entry) = self.active_entry() {
            lines.push(format!("File: {}", entry.file_name));
            lines.push(format!("Path: {}", entry.path.display()));
        }
        let mp = (f64::from(img.original_width) * f64::from(img.original_height)) / 1_000_000.0;
        lines.push(format!(
            "Dimensions: {} x {} ({mp:.2} MP)",
            img.original_width, img.original_height
        ));
        lines.push(format!("Format: {} ({})", img.format.display_badge(), img.pixel_format));
        lines.push(format!("File Size: {} bytes", img.file_size));
        lines.push(format!("Color Profile: {}", img.color_profile.label));
        lines.push(format!(
            "Tone: Brightness {:.0}% | Contrast {:.0}% | Saturation {:.0}%",
            img.histogram.mean_luma * 100.0,
            img.histogram.contrast_rms * 100.0,
            img.histogram.mean_saturation * 100.0
        ));
        if img.has_alpha {
            lines.push(format!(
                "Transparency: {:.1}% transparent pixels",
                img.histogram.transparent_pct * 100.0
            ));
        }
        if !img.dominant_colors.is_empty() {
            let pal_str = img
                .dominant_colors
                .iter()
                .map(|c| format!("#{:02X}{:02X}{:02X}", c.rgb[0], c.rgb[1], c.rgb[2]))
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(format!("Palette: {pal_str}"));
        }
        if let Some(cam) = img.exif.camera_display() {
            lines.push(format!("Camera: {cam}"));
        }
        if let Some(lens) = &img.exif.lens_model {
            lines.push(format!("Lens: {lens}"));
        }
        if let Some(gps) = img.exif.gps_display() {
            lines.push(format!("GPS: {gps}"));
        }
        if let Some(sha) = &img.sha256_hex {
            lines.push(format!("SHA-256: {sha}"));
        }
        lines.push(format!(
            "Renderer: wgpu {} ({})",
            renderer.backend_name(),
            renderer.adapter_name()
        ));
        let summary = lines.join("\n");
        let toast = self.strings().toast_info_copied().to_owned();
        self.action_copy_text_with_toast(&summary, toast);
    }

    pub fn action_reveal_in_explorer(&mut self) {
        let Some(entry) = self.active_entry() else {
            return;
        };
        if entry.is_clipboard() {
            let msg = self.strings().toast_clipboard_not_on_disk().to_owned();
            self.show_toast(msg, false, None);
            return;
        }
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
        if entry.is_clipboard() {
            let msg = self.strings().toast_clipboard_not_on_disk().to_owned();
            self.show_toast(msg, false, None);
            return;
        }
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
        let trimmed = match sanitize_filename(&self.rename_dialog.new_name) {
            Ok(clean) => clean,
            Err(err) => {
                self.show_toast(format!("{err}"), true, None);
                return;
            }
        };
        if trimmed == entry.file_name {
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

    // --- New High-Productivity Tools & Modes ---

    /// Closes the current image/folder (or pasted clipboard image) and returns cleanly to the
    /// Welcome Home Screen, releasing GPU textures and background watchers.
    pub fn action_close_image(&mut self, renderer: &mut GpuRenderer) {
        self.entries.clear();
        self.active_index = 0;
        self.active_image = None;
        self.active_error = None;
        self.loading_active = false;
        self.crop_session.active = false;
        self.annotate.active = false;
        self.annotate.items.clear();
        self.annotate.draft = None;
        self.compare.active = false;
        self.slideshow_active = false;
        self.eyedropper_active = false;
        self.loupe_patch = None;
        self.hovered_pixel = None;
        self.pinned_pixel = None;
        self.show_adjust_panel = false;
        self.grid_view_open = false;
        self.resize_dialog.open = false;
        self.rename_dialog.open = false;
        self.color_grade = ColorGrade::default();
        self.folder_watcher = None;
        self.current_folder = None;
        self.pre_clipboard_path = None;
        self.thumb_textures.clear();
        self.engine.clear_all_caches();
        renderer.clear_l1_cache();
        self.notify_interaction();
    }

    /// Dismisses/removes an in-memory pasted clipboard image, restoring the previously open
    /// disk image if there was one, or returning cleanly to the Welcome Home Screen.
    pub fn dismiss_clipboard_image(&mut self, renderer: &mut GpuRenderer) {
        let restore = self.pre_clipboard_path.take();
        if let Some(entry) = self.active_entry() {
            renderer.evict_path(&entry.path);
        }
        let msg = self.strings().toast_clipboard_removed().to_owned();
        if let Some(prev_path) = restore.filter(|p| p.exists()) {
            self.open_path(&prev_path);
        } else {
            self.action_close_image(renderer);
        }
        self.show_toast(msg, false, None);
    }

    /// Pastes an image directly from the clipboard (`Ctrl+V`) without saving to disk,
    /// or opens a local file path if plain text pointing to an existing image was copied.
    pub fn action_paste_from_clipboard(&mut self, renderer: &mut GpuRenderer) {
        match viewer_win32::paste_image_rgba_from_clipboard() {
            Ok((w, h, rgba)) => {
                match decoded_image_from_rgba(w, h, rgba, ImageFormatKind::Png, "sRGB (Clipboard)")
                {
                    Ok(decoded) => {
                        // Remember current disk image so Delete/Esc cleanly cancels back to it.
                        if let Some(cur) = self.active_entry()
                            && !cur.is_clipboard()
                            && cur.sample_id.is_none()
                        {
                            self.pre_clipboard_path = Some(cur.path.clone());
                        }
                        self.clipboard_counter = self.clipboard_counter.saturating_add(1);
                        let name = format!("Clipboard_{}.png", self.clipboard_counter);
                        let path = PathBuf::from(format!("clipboard://{name}"));
                        let arc = Arc::new(decoded);
                        renderer.upload_image(&path, &arc, 0);
                        let entry = ImageEntry {
                            path,
                            file_name: name,
                            format: ImageFormatKind::Png,
                            file_size: arc.file_size,
                            modified_unix_secs: None,
                            sample_id: Some(usize::MAX),
                        };
                        self.entries = vec![entry];
                        self.active_index = 0;
                        self.active_error = None;
                        self.loading_active = false;
                        self.compare.active = false;
                        self.grid_view_open = false;
                        self.crop_session.active = false;
                        self.annotate.active = false;
                        self.folder_watcher = None;
                        self.current_folder = None;
                        self.target_palette = arc.ambient;
                        self.active_image = Some(arc);
                        self.zoom_mode = ZoomMode::Fit;
                        self.pan_px = [0.0, 0.0];
                        self.target_pan_px = [0.0, 0.0];
                        self.quarter_turns_cw = 0;
                        self.flip_horizontal = false;
                        self.flip_vertical = false;
                        self.color_grade = ColorGrade::default();
                        self.annotate.items.clear();
                        self.clear_edit_history();
                        self.show_toast(format!("Pasted {w} × {h} from clipboard"), false, None);
                        self.notify_interaction();
                    }
                    Err(e) => self.show_toast(format!("{e}"), true, None),
                }
            }
            Err(_) => {
                // Fallback: if the clipboard holds a valid local image path string, open it!
                if let Ok(txt) = viewer_win32::paste_text_from_clipboard() {
                    let trimmed = txt.trim().trim_matches('"');
                    let candidate = PathBuf::from(trimmed);
                    if candidate.exists() {
                        self.open_path(&candidate);
                        return;
                    }
                }
                self.show_toast("Clipboard does not contain an image", true, None);
            }
        }
    }

    pub fn action_toggle_always_on_top(&mut self) {
        self.always_on_top = !self.always_on_top;
        self.pending_always_on_top_sync = true;
        let msg = if self.always_on_top {
            "Always on Top: ON"
        } else {
            "Always on Top: OFF"
        };
        self.show_toast(msg, false, None);
        self.notify_interaction();
    }

    pub fn action_toggle_favorite(&mut self) {
        let Some(entry) = self.active_entry().cloned() else {
            return;
        };
        if entry.sample_id.is_some() {
            return;
        }
        let now_fav = self.settings.toggle_favorite(&entry.path);
        self.save_settings();
        let msg = if now_fav {
            format!("★ {}", entry.file_name)
        } else {
            format!("☆ {}", entry.file_name)
        };
        self.show_toast(msg, false, None);
    }

    pub fn action_export_favorites(&mut self) {
        let fav_entries: Vec<ImageEntry> = self
            .entries
            .iter()
            .filter(|e| e.sample_id.is_none() && self.settings.is_favorite(&e.path))
            .cloned()
            .collect();
        if fav_entries.is_empty() {
            self.show_toast("No favorited images in this folder", true, None);
            return;
        }
        let Some(dest_dir) = rfd::FileDialog::new()
            .set_title("Export Favorited Images To Folder")
            .pick_folder()
        else {
            return;
        };
        let mut copied = 0usize;
        for entry in &fav_entries {
            let dst = dest_dir.join(&entry.file_name);
            if std::fs::copy(&entry.path, &dst).is_ok() {
                copied += 1;
            }
        }
        self.show_toast(
            format!("Exported {copied}/{} favorites", fav_entries.len()),
            false,
            None,
        );
    }

    pub fn action_set_sort_order(&mut self, order: SortOrder) {
        if self.settings.sort_order == order {
            return;
        }
        self.settings.sort_order = order;
        self.save_settings();
        let active_path = self.active_entry().map(|e| e.path.clone());
        sort_entries(&mut self.entries, order);
        if let Some(ap) = active_path
            && let Some(pos) = self.entries.iter().position(|e| e.path == ap)
        {
            self.active_index = pos;
        }
        self.notify_interaction();
    }

    pub fn action_toggle_compare(&mut self) {
        if !self.has_image() {
            return;
        }
        self.compare.active = !self.compare.active;
        if self.compare.active {
            // Always default to Before / After of the CURRENT image so edits compare cleanly!
            self.compare.mode = CompareMode::BeforeAfter;
            if self.entries.len() > 1 {
                self.compare.second_index = (self.active_index + 1) % self.entries.len();
            }
            self.compare.split_t = 0.5;
            self.grid_view_open = false;
            self.crop_session.active = false;
            self.annotate.active = false;
            // If no color adjustments have been dialed in yet, open the Color Grading panel
            // so the user can immediately slide adjustments and watch Before / After live!
            if self.color_grade.is_neutral() {
                self.show_adjust_panel = true;
            }
        }
        self.notify_interaction();
    }

    pub fn action_toggle_slideshow(&mut self) {
        if self.entries.len() < 2 {
            return;
        }
        self.slideshow_active = !self.slideshow_active;
        self.slideshow_last_step = Instant::now();
        self.notify_interaction();
    }

    pub fn action_step_anim_frame(&mut self, delta: isize, renderer: &mut GpuRenderer) {
        let Some(img) = &self.active_image else {
            return;
        };
        if !img.is_animated() {
            return;
        }
        self.anim_paused = true;
        let len = img.frames.len() as isize;
        self.anim_frame_index = (self.anim_frame_index as isize + delta).rem_euclid(len) as usize;
        if let Some(entry) = self.active_entry() {
            renderer.upload_image(&entry.path, img, self.anim_frame_index);
        }
        self.notify_interaction();
    }

    pub fn action_export_anim_frame(&mut self) {
        let Some(img) = self.active_image.clone() else {
            return;
        };
        let Some(frame) = img.frames.get(self.anim_frame_index) else {
            return;
        };
        let stem = self
            .active_entry()
            .and_then(|e| e.path.file_stem())
            .and_then(|s| s.to_str())
            .unwrap_or("frame");
        let default_name = format!("{stem}_frame_{:03}.png", self.anim_frame_index + 1);
        let Some(dest) = rfd::FileDialog::new()
            .set_title("Save Frame as PNG")
            .set_file_name(&default_name)
            .add_filter("PNG", &["png"])
            .save_file()
        else {
            return;
        };
        match export_frame_png(frame, &dest) {
            Ok(saved) => self.show_toast(
                format!(
                    "Saved frame {}",
                    saved.file_name().and_then(|n| n.to_str()).unwrap_or("")
                ),
                false,
                None,
            ),
            Err(e) => self.show_toast(format!("{e}"), true, None),
        }
    }

    pub fn action_open_resize_dialog(&mut self) {
        let Some(img) = &self.active_image else {
            return;
        };
        let (w, h) = if self.quarter_turns_cw % 2 == 1 {
            (img.original_height, img.original_width)
        } else {
            (img.original_width, img.original_height)
        };
        self.resize_dialog = ResizeExportState {
            open: true,
            width: w.max(1),
            height: h.max(1),
            lock_aspect: true,
            format: ExportFormat::WebP,
            jpeg_quality: 88,
            estimated_bytes: None,
            estimate_dirty: true,
        };
        self.recompute_resize_estimate();
        self.notify_interaction();
    }

    pub fn recompute_resize_estimate(&mut self) {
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
            crop: CropRectNorm::default(),
        };
        if let Ok(mut rgba) = extract_transformed_rgba(frame, spec) {
            self.color_grade.apply_to_rgba_in_place(&mut rgba);
            let resized =
                resize_rgba_high_quality(&rgba, self.resize_dialog.width, self.resize_dialog.height);
            if let Ok(bytes) = encode_rgba_to_bytes(
                &resized,
                self.resize_dialog.format,
                self.resize_dialog.jpeg_quality,
            ) {
                self.resize_dialog.estimated_bytes = Some(bytes.len());
            }
        }
        self.resize_dialog.estimate_dirty = false;
    }

    pub fn action_save_resized_export(&mut self) {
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
        let suggested = suggest_export_path(&entry.path, self.resize_dialog.format);
        let default_name = suggested
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("resized.webp");
        let mut dialog = rfd::FileDialog::new()
            .set_title("Save Resized & Compressed Copy")
            .set_file_name(default_name);
        if let Some(dir) = suggested.parent() {
            dialog = dialog.set_directory(dir);
        }
        let Some(dest) = dialog.save_file() else {
            return;
        };
        let spec = TransformSpec {
            quarter_turns_cw: self.quarter_turns_cw,
            flip_horizontal: self.flip_horizontal,
            flip_vertical: self.flip_vertical,
            crop: CropRectNorm::default(),
        };
        match extract_transformed_rgba(frame, spec) {
            Ok(mut rgba) => {
                self.color_grade.apply_to_rgba_in_place(&mut rgba);
                let resized = resize_rgba_high_quality(
                    &rgba,
                    self.resize_dialog.width,
                    self.resize_dialog.height,
                );
                match save_rgba_to_file(
                    &resized,
                    &dest,
                    self.resize_dialog.format,
                    self.resize_dialog.jpeg_quality,
                ) {
                    Ok(saved) => {
                        self.resize_dialog.open = false;
                        self.show_toast(
                            format!(
                                "Saved {}",
                                saved.file_name().and_then(|n| n.to_str()).unwrap_or("")
                            ),
                            false,
                            None,
                        );
                    }
                    Err(e) => self.show_toast(format!("{e}"), true, None),
                }
            }
            Err(e) => self.show_toast(format!("{e}"), true, None),
        }
    }

    pub fn action_save_graded_copy(&mut self) {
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
        let suggested = suggest_export_path(&entry.path, ExportFormat::Png);
        let default_name = suggested
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("graded.png");
        let Some(dest) = rfd::FileDialog::new()
            .set_title("Save Color-Graded Copy")
            .set_file_name(default_name)
            .add_filter("PNG", &["png"])
            .add_filter("JPEG", &["jpg", "jpeg"])
            .add_filter("WebP", &["webp"])
            .save_file()
        else {
            return;
        };
        let fmt = match dest
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("jpg" | "jpeg") => ExportFormat::Jpeg,
            Some("webp") => ExportFormat::WebP,
            _ => ExportFormat::Png,
        };
        let spec = TransformSpec {
            quarter_turns_cw: self.quarter_turns_cw,
            flip_horizontal: self.flip_horizontal,
            flip_vertical: self.flip_vertical,
            crop: CropRectNorm::default(),
        };
        match extract_transformed_rgba(frame, spec) {
            Ok(mut rgba) => {
                self.color_grade.apply_to_rgba_in_place(&mut rgba);
                match save_rgba_to_file(&rgba, &dest, fmt, 94) {
                    Ok(saved) => self.show_toast(
                        format!(
                            "Saved {}",
                            saved.file_name().and_then(|n| n.to_str()).unwrap_or("")
                        ),
                        false,
                        None,
                    ),
                    Err(e) => self.show_toast(format!("{e}"), true, None),
                }
            }
            Err(e) => self.show_toast(format!("{e}"), true, None),
        }
    }

    pub fn action_enter_annotate_mode(&mut self, stage_size: [f32; 2]) {
        if self.active_image.is_none() {
            return;
        }
        self.crop_session.active = false;
        self.compare.active = false;
        self.eyedropper_active = false;
        self.grid_view_open = false;
        self.annotate.active = true;
        self.annotate.draft = None;
        self.set_zoom_mode(ZoomMode::Fit, stage_size);
        self.notify_interaction();
    }

    pub fn action_copy_annotated(&mut self) {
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
            crop: CropRectNorm::default(),
        };
        match extract_transformed_rgba(frame, spec) {
            Ok(mut rgba) => {
                self.color_grade.apply_to_rgba_in_place(&mut rgba);
                rasterize_annotations_rgba(&mut rgba, &self.annotate.items);
                let (w, h) = rgba.dimensions();
                match viewer_win32::copy_image_rgba_to_clipboard(
                    w as usize,
                    h as usize,
                    rgba.as_raw(),
                ) {
                    Ok(()) => self.show_toast("Annotated image copied to clipboard", false, None),
                    Err(e) => self.show_toast(format!("{e}"), true, None),
                }
            }
            Err(e) => self.show_toast(format!("{e}"), true, None),
        }
    }

    pub fn action_save_annotated_copy(&mut self) {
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
        let suggested = suggest_export_path(&entry.path, ExportFormat::Png);
        let default_name = suggested
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("annotated.png");
        let Some(dest) = rfd::FileDialog::new()
            .set_title("Save Annotated Copy")
            .set_file_name(default_name)
            .add_filter("PNG", &["png"])
            .add_filter("JPEG", &["jpg", "jpeg"])
            .add_filter("WebP", &["webp"])
            .save_file()
        else {
            return;
        };
        let spec = TransformSpec {
            quarter_turns_cw: self.quarter_turns_cw,
            flip_horizontal: self.flip_horizontal,
            flip_vertical: self.flip_vertical,
            crop: CropRectNorm::default(),
        };
        match extract_transformed_rgba(frame, spec) {
            Ok(mut rgba) => {
                self.color_grade.apply_to_rgba_in_place(&mut rgba);
                rasterize_annotations_rgba(&mut rgba, &self.annotate.items);
                match save_rgba_to_file(&rgba, &dest, ExportFormat::Png, 94) {
                    Ok(saved) => {
                        self.annotate.active = false;
                        self.show_toast(
                            format!(
                                "Saved {}",
                                saved.file_name().and_then(|n| n.to_str()).unwrap_or("")
                            ),
                            false,
                            None,
                        );
                    }
                    Err(e) => self.show_toast(format!("{e}"), true, None),
                }
            }
            Err(e) => self.show_toast(format!("{e}"), true, None),
        }
    }

    pub fn action_delete_to_recycle_bin(&mut self, renderer: &mut GpuRenderer) {
        let Some(entry) = self.active_entry().cloned() else {
            return;
        };
        if entry.is_clipboard() {
            self.dismiss_clipboard_image(renderer);
            return;
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_and_redo_restore_rotations_flips_grading_and_annotations() {
        let mut st = ViewerState::new(AppSettings::default(), None, true, None, None);
        assert!(!st.can_undo());
        assert!(!st.can_redo());

        // 1. Rotate CW & Flip H
        st.rotate_cw();
        st.toggle_flip_h();
        assert_eq!(st.quarter_turns_cw, 1);
        assert!(st.flip_horizontal);
        assert!(st.can_undo());

        // 2. Color grade adjustment via coalesced drag
        let before_grade = st.current_edit_snapshot();
        st.color_grade.exposure = 1.25;
        st.grade_drag_origin = Some(before_grade);
        st.flush_grade_drag_history();
        assert_eq!(st.undo_stack.len(), 3);

        // 3. Undo grade -> Undo flip -> Undo rotate
        assert!(st.action_undo());
        assert!(st.color_grade.is_neutral());
        assert!(st.flip_horizontal);
        assert!(st.can_redo());

        assert!(st.action_undo());
        assert!(!st.flip_horizontal);
        assert_eq!(st.quarter_turns_cw, 1);

        assert!(st.action_undo());
        assert_eq!(st.quarter_turns_cw, 0);
        assert!(!st.can_undo());

        // 4. Redo back to rotated + flipped + graded
        assert!(st.action_redo());
        assert_eq!(st.quarter_turns_cw, 1);
        assert!(st.action_redo());
        assert!(st.flip_horizontal);
        assert!(st.action_redo());
        assert!((st.color_grade.exposure - 1.25).abs() < 1e-5);
        assert!(!st.can_redo());

        // 5. Undo once then apply a brand-new edit -> redo stack clears cleanly
        assert!(st.action_undo());
        assert!(st.can_redo());
        st.toggle_flip_v();
        assert!(st.flip_vertical);
        assert!(!st.can_redo());
    }
}
