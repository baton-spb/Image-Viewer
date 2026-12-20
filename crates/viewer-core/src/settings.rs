use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};
use crate::scanner::SortOrder;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Language {
    #[default]
    Auto,
    English,
    Russian,
    German,
    Spanish,
    French,
}

impl Language {
    pub fn native_label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::English => "English",
            Self::Russian => "Русский",
            Self::German => "Deutsch",
            Self::Spanish => "Español",
            Self::French => "Français",
        }
    }

    pub fn from_windows_primary_lang_id(primary_id: u16) -> Self {
        match primary_id {
            0x19 => Self::Russian, // LANG_RUSSIAN
            0x07 => Self::German,  // LANG_GERMAN
            0x0A => Self::Spanish, // LANG_SPANISH
            0x0C => Self::French,  // LANG_FRENCH
            _ => Self::English,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    NeoDarkGlass,
    NeoLightFrosted,
    Auto,
}

impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::NeoDarkGlass => "Neo Dark Glass",
            Self::NeoLightFrosted => "Neo Light Frosted",
            Self::Auto => "Auto (Windows)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WheelBehavior {
    #[default]
    Zoom,
    Navigate,
}

impl WheelBehavior {
    pub fn label(self) -> &'static str {
        match self {
            Self::Zoom => "Zoom to cursor",
            Self::Navigate => "Previous / Next image",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SamplingFilter {
    Nearest,
    Bilinear,
    #[default]
    Bicubic,
    Lanczos3,
}

impl SamplingFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::Nearest => "Nearest (Pixel)",
            Self::Bilinear => "Bilinear (Fast)",
            Self::Bicubic => "Bicubic (Catmull-Rom)",
            Self::Lanczos3 => "Lanczos3 (Ultra Sharp)",
        }
    }

    pub fn shader_mode(self) -> u32 {
        match self {
            Self::Nearest => 0,
            Self::Bilinear => 1,
            Self::Bicubic => 2,
            Self::Lanczos3 => 3,
        }
    }
}

/// Backdrop style drawn behind transparent pixels of PNG / WebP / SVG / GIF / ICO images.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TransparencyBackdrop {
    /// No box or grid: transparent artwork floats cleanly on the Neo Glass ambient canvas.
    #[default]
    None,
    /// Modern low-contrast micro-checkerboard for inspecting alpha edges.
    SubtleChecker,
    /// Clean studio light matte — ideal for dark logos and icons without background.
    Light,
    /// Deep studio dark matte — ideal for white logos, icons, and light cutouts.
    Dark,
    /// Neutral 50% studio gray — lets you inspect dark and light details together.
    NeutralGray,
}

impl TransparencyBackdrop {
    pub fn shader_mode(self) -> u32 {
        match self {
            Self::None => 0,
            Self::SubtleChecker => 1,
            Self::Light => 2,
            Self::Dark => 3,
            Self::NeutralGray => 4,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::None => Self::SubtleChecker,
            Self::SubtleChecker => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::NeutralGray,
            Self::NeutralGray => Self::None,
        }
    }
}

/// Persistent customization for the right-side Inspector ("Сведения") drawer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InspectorConfig {
    /// Logical width of the Inspector drawer in points (240..=540).
    pub width: f32,
    /// Compact row density for showing more fields at once.
    pub compact: bool,
    /// Module visibility toggles.
    pub show_histogram: bool,
    pub show_palette: bool,
    pub show_pixel_loupe: bool,
    pub show_image_info: bool,
    pub show_analysis: bool,
    pub show_exif: bool,
    pub show_engine: bool,
    pub show_actions: bool,
    /// Per-card expanded states (`true` = expanded, `false` = collapsed).
    pub open_histogram: bool,
    pub open_palette: bool,
    pub open_pixel_loupe: bool,
    pub open_image_info: bool,
    pub open_analysis: bool,
    pub open_exif: bool,
    pub open_engine: bool,
    /// Interactive Histogram display preferences.
    pub histogram_log_scale: bool,
    pub histogram_expanded: bool,
}

impl Default for InspectorConfig {
    fn default() -> Self {
        Self {
            width: 316.0,
            compact: false,
            show_histogram: true,
            show_palette: true,
            show_pixel_loupe: true,
            show_image_info: true,
            show_analysis: true,
            show_exif: true,
            show_engine: true,
            show_actions: true,
            open_histogram: true,
            open_palette: true,
            open_pixel_loupe: true,
            open_image_info: true,
            open_analysis: true,
            open_exif: true,
            open_engine: true,
            histogram_log_scale: false,
            histogram_expanded: false,
        }
    }
}

/// Persistent user configuration saved in `%APPDATA%\Image-Viewer\settings.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub ui_version: u32,
    pub language: Language,
    pub theme: ThemeMode,
    pub ram_cache_limit_mb: usize,
    pub thumb_cache_limit_mb: usize,
    pub wheel_behavior: WheelBehavior,
    pub sampling_filter: SamplingFilter,
    /// Glass panel opacity multiplier (0.45..=0.96).
    pub glass_opacity: f32,
    /// Ambient background glow strength (0.0..=1.0).
    pub ambient_glow: f32,
    /// Subtle procedural grain strength to avoid gradient banding (0.0..=1.0).
    pub film_grain: f32,
    /// Mouse wheel zoom sensitivity multiplier (0.25..=2.5, 1.0 ≈ 9% per notch).
    pub zoom_sensitivity: f32,
    /// Seconds before HUD fades out when idle (0.0 disables auto-hide).
    pub hud_autohide_secs: f32,
    pub show_filmstrip: bool,
    pub show_inspector: bool,
    pub use_windows_backdrop: bool,
    /// Backdrop style behind transparent PNG / SVG / WebP / GIF images.
    pub transparency_backdrop: TransparencyBackdrop,
    /// Cell size in physical pixels when `TransparencyBackdrop::SubtleChecker` is active.
    pub checker_cell_size: f32,
    /// Draw a whisper-thin 1px frame showing exact image canvas bounds for transparent files.
    pub show_transparent_bounds: bool,
    /// Automatically check GitHub Releases for newer versions on startup (silent when up-to-date).
    pub auto_check_updates: bool,
    /// Width, density, visible widgets, and collapsed state of the Inspector ("Сведения") drawer.
    pub inspector: InspectorConfig,
    /// Up to 6 most recently opened image files shown on the Welcome Home screen.
    pub recent_files: Vec<String>,
    /// User-flagged favorite image paths (for quick filtering & batch export).
    pub favorites: Vec<String>,
    /// Slideshow advance interval in seconds (1.0..=30.0).
    pub slideshow_interval_secs: f32,
    /// Active folder sort order.
    pub sort_order: SortOrder,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            ui_version: 2,
            language: Language::Auto,
            theme: ThemeMode::NeoDarkGlass,
            ram_cache_limit_mb: 512,
            thumb_cache_limit_mb: 64,
            wheel_behavior: WheelBehavior::Zoom,
            sampling_filter: SamplingFilter::Bicubic,
            glass_opacity: 0.72,
            ambient_glow: 0.38,
            film_grain: 0.28,
            zoom_sensitivity: 1.0,
            hud_autohide_secs: 3.5,
            show_filmstrip: true,
            show_inspector: false,
            use_windows_backdrop: true,
            transparency_backdrop: TransparencyBackdrop::None,
            checker_cell_size: 12.0,
            show_transparent_bounds: false,
            auto_check_updates: true,
            inspector: InspectorConfig::default(),
            recent_files: Vec::new(),
            favorites: Vec::new(),
            slideshow_interval_secs: 4.0,
            sort_order: SortOrder::NameAsc,
        }
    }
}

impl AppSettings {
    /// Records a successfully opened disk image path at the top of the recent files list (max 6).
    pub fn record_recent_file(&mut self, path: &std::path::Path) {
        let s = path.display().to_string();
        if s.is_empty() || s.starts_with("sample://") || s.starts_with("clipboard://") {
            return;
        }
        self.recent_files.retain(|existing| !existing.eq_ignore_ascii_case(&s));
        self.recent_files.insert(0, s);
        if self.recent_files.len() > 6 {
            self.recent_files.truncate(6);
        }
    }

    pub fn is_favorite(&self, path: &std::path::Path) -> bool {
        let s = path.display().to_string();
        self.favorites.iter().any(|f| f.eq_ignore_ascii_case(&s))
    }

    pub fn toggle_favorite(&mut self, path: &std::path::Path) -> bool {
        let s = path.display().to_string();
        if let Some(pos) = self
            .favorites
            .iter()
            .position(|f| f.eq_ignore_ascii_case(&s))
        {
            self.favorites.remove(pos);
            false
        } else {
            self.favorites.push(s);
            true
        }
    }
}

impl AppSettings {
    pub fn config_path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("Image-Viewer").join("settings.toml")
    }

    pub fn load_or_default() -> Self {
        let path = Self::config_path();
        let contents = match fs::read_to_string(&path) {
            Ok(c) => c,
            Err(_) => {
                let legacy = dirs::config_dir()
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join("NeoGlassViewer")
                    .join("settings.toml");
                match fs::read_to_string(&legacy) {
                    Ok(c) => c,
                    Err(_) => return Self::default(),
                }
            }
        };
        let mut loaded: Self = toml::from_str(&contents).unwrap_or_default();
        // Migrate v1 configs to the cleaner ImageGlass/Snow Shot minimalist defaults.
        if loaded.ui_version < 2 {
            let defaults = Self::default();
            loaded.ui_version = defaults.ui_version;
            loaded.show_inspector = defaults.show_inspector;
            loaded.glass_opacity = defaults.glass_opacity;
            loaded.ambient_glow = defaults.ambient_glow;
            loaded.zoom_sensitivity = defaults.zoom_sensitivity;
            let _ = loaded.save();
        }
        loaded
    }

    pub fn save(&self) -> CoreResult<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| CoreError::Settings(format!("Cannot create config dir: {e}")))?;
        }
        let encoded = toml::to_string_pretty(self)
            .map_err(|e| CoreError::Settings(format!("TOML serialize failed: {e}")))?;
        fs::write(&path, encoded)
            .map_err(|e| CoreError::Settings(format!("Write '{}' failed: {e}", path.display())))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_toml_round_trip() {
        let s = AppSettings {
            theme: ThemeMode::NeoLightFrosted,
            sampling_filter: SamplingFilter::Lanczos3,
            ram_cache_limit_mb: 1024,
            transparency_backdrop: TransparencyBackdrop::Light,
            checker_cell_size: 16.0,
            show_transparent_bounds: true,
            inspector: InspectorConfig {
                width: 420.0,
                compact: true,
                show_exif: false,
                open_engine: false,
                ..Default::default()
            },
            ..Default::default()
        };
        let encoded = toml::to_string_pretty(&s).expect("serialize settings");
        let decoded: AppSettings = toml::from_str(&encoded).expect("deserialize settings");
        assert_eq!(decoded.theme, ThemeMode::NeoLightFrosted);
        assert_eq!(decoded.sampling_filter, SamplingFilter::Lanczos3);
        assert_eq!(decoded.ram_cache_limit_mb, 1024);
        assert_eq!(decoded.transparency_backdrop, TransparencyBackdrop::Light);
        assert!((decoded.checker_cell_size - 16.0).abs() < 1e-4);
        assert!(decoded.show_transparent_bounds);
        assert!((decoded.inspector.width - 420.0).abs() < 1e-4);
        assert!(decoded.inspector.compact);
        assert!(!decoded.inspector.show_exif);
        assert!(!decoded.inspector.open_engine);
    }

    #[test]
    fn recent_files_deduplicates_bounds_and_ignores_synthetic_uris() {
        let mut s = AppSettings::default();
        s.record_recent_file(std::path::Path::new("sample://demo.png"));
        s.record_recent_file(std::path::Path::new("clipboard://Clipboard_1.png"));
        assert!(s.recent_files.is_empty());

        for i in 0..10 {
            s.record_recent_file(std::path::Path::new(&format!("C:/photos/img_{i}.png")));
        }
        assert_eq!(s.recent_files.len(), 6);
        assert_eq!(s.recent_files[0], "C:/photos/img_9.png");
        s.record_recent_file(std::path::Path::new("C:/photos/img_5.png"));
        assert_eq!(s.recent_files.len(), 6);
        assert_eq!(s.recent_files[0], "C:/photos/img_5.png");
    }

    #[test]
    fn favorites_toggle_and_corrupt_toml_falls_back_safely() {
        let mut s = AppSettings::default();
        let p = std::path::Path::new("C:/photos/best.jpg");
        assert!(!s.is_favorite(p));
        assert!(s.toggle_favorite(p));
        assert!(s.is_favorite(p));
        assert!(!s.toggle_favorite(p));
        assert!(!s.is_favorite(p));

        let fallback: AppSettings = toml::from_str("not valid [[[ toml").unwrap_or_default();
        assert_eq!(fallback.ui_version, 2);
    }
}
