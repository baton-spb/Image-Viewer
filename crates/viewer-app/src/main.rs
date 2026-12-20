#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod hotkeys;
mod i18n;
mod icons;
mod state;
mod theme;
mod tools_ui;
mod ui;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, ValueEnum};
use viewer_core::{Language, ThemeMode, TransparencyBackdrop};

use crate::app::{LaunchConfig, ViewerApp};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliTheme {
    Dark,
    Light,
    Auto,
}

impl From<CliTheme> for ThemeMode {
    fn from(val: CliTheme) -> Self {
        match val {
            CliTheme::Dark => Self::NeoDarkGlass,
            CliTheme::Light => Self::NeoLightFrosted,
            CliTheme::Auto => Self::Auto,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliLang {
    Auto,
    En,
    Ru,
    De,
    Es,
    Fr,
}

impl From<CliLang> for Language {
    fn from(val: CliLang) -> Self {
        match val {
            CliLang::Auto => Self::Auto,
            CliLang::En => Self::English,
            CliLang::Ru => Self::Russian,
            CliLang::De => Self::German,
            CliLang::Es => Self::Spanish,
            CliLang::Fr => Self::French,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliBackdrop {
    None,
    Checker,
    Light,
    Dark,
    Gray,
}

impl From<CliBackdrop> for TransparencyBackdrop {
    fn from(val: CliBackdrop) -> Self {
        match val {
            CliBackdrop::None => Self::None,
            CliBackdrop::Checker => Self::SubtleChecker,
            CliBackdrop::Light => Self::Light,
            CliBackdrop::Dark => Self::Dark,
            CliBackdrop::Gray => Self::NeutralGray,
        }
    }
}

/// Image-Viewer — High-Performance Native Windows Image Viewer in Rust + wgpu.
#[derive(Debug, Parser)]
#[command(name = "Image-Viewer", version, about)]
struct Cli {
    /// Optional image file or directory path to open immediately.
    path: Option<PathBuf>,

    /// Render ~120 frames without stealing focus, save window output to PNG, and exit.
    #[arg(long, value_name = "FILE.PNG")]
    screenshot: Option<PathBuf>,

    /// Override appearance theme for this session.
    #[arg(long, value_enum)]
    theme: Option<CliTheme>,

    /// Override interface language for this session.
    #[arg(long, value_enum)]
    lang: Option<CliLang>,

    /// Launch directly in borderless fullscreen mode.
    #[arg(long)]
    fullscreen: bool,

    /// Register per-user Windows file associations (HKCU) and exit.
    #[arg(long)]
    register_assoc: bool,

    /// Unregister per-user Windows file associations and exit.
    #[arg(long)]
    unregister_assoc: bool,

    /// Print a portable Windows .reg script for file associations and exit.
    #[arg(long)]
    print_reg_script: bool,

    /// Check GitHub Releases for a newer version and print status to stdout.
    #[arg(long)]
    check_update: bool,

    /// Internal QA flag to open Settings on startup for screenshot verification.
    #[arg(long, hide = true)]
    open_settings: bool,

    /// Internal QA flag to open the More popover menu on startup for screenshot verification.
    #[arg(long, hide = true)]
    open_menu: bool,

    /// Internal QA flag to open the Inspector drawer on startup for screenshot verification.
    #[arg(long, hide = true)]
    open_inspector: bool,

    /// Internal QA flag to open the Inspector inline customization panel on startup.
    #[arg(long, hide = true)]
    open_inspector_customize: bool,

    /// Internal QA flag to override Inspector logical width on startup.
    #[arg(long, hide = true)]
    inspector_width: Option<f32>,

    /// Internal QA flag to preview Expanded Histogram + Pinned Eyedropper & History.
    #[arg(long, hide = true)]
    preview_tools: bool,

    /// Internal QA flag to preview a specific new studio mode (`grid`, `compare`, `grade`, `annotate`, `resize`).
    #[arg(long, hide = true)]
    preview_feature: Option<String>,

    /// Internal QA flag to preview an available update banner & Settings card.
    #[arg(long, hide = true)]
    preview_update: bool,

    /// Internal QA flag to pre-fill the Settings search bar for screenshot verification.
    #[arg(long, hide = true)]
    settings_search: Option<String>,

    /// Internal QA flag to override transparent PNG backdrop mode for screenshot verification.
    #[arg(long, value_enum, hide = true)]
    backdrop: Option<CliBackdrop>,
}

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let cli = Cli::parse();

    if cli.register_assoc {
        let exe = std::env::current_exe()?;
        viewer_win32::register_file_associations(&exe)?;
        println!("Registered Windows file associations for '{}'", exe.display());
        return Ok(());
    }

    if cli.unregister_assoc {
        viewer_win32::unregister_file_associations()?;
        println!("Removed Image-Viewer file associations.");
        return Ok(());
    }

    if cli.print_reg_script {
        let exe = std::env::current_exe()?;
        print!("{}", viewer_win32::generate_registration_reg_script(&exe));
        return Ok(());
    }

    if cli.check_update {
        let bytes = viewer_win32::http_get_bytes(viewer_core::GITHUB_LATEST_RELEASE_URL)?;
        let info = viewer_core::parse_github_release_json(&bytes)
            .map_err(|e| anyhow::anyhow!(e))?;
        if info.is_newer_than_current() {
            println!(
                "Update available: {} (current v{}) -> {}",
                info.tag_name,
                viewer_core::CURRENT_VERSION,
                info.asset_name
            );
        } else {
            println!(
                "Up to date: v{} (latest on GitHub: {})",
                viewer_core::CURRENT_VERSION,
                info.tag_name
            );
        }
        return Ok(());
    }

    ViewerApp::run(LaunchConfig {
        initial_path: cli.path,
        screenshot_path: cli.screenshot,
        theme_override: cli.theme.map(Into::into),
        lang_override: cli.lang.map(Into::into),
        start_fullscreen: cli.fullscreen,
        open_settings_on_start: cli.open_settings,
        open_menu_on_start: cli.open_menu,
        open_inspector_on_start: cli.open_inspector,
        open_inspector_customize: cli.open_inspector_customize,
        inspector_width_override: cli.inspector_width,
        preview_tools: cli.preview_tools,
        preview_feature: cli.preview_feature,
        preview_update: cli.preview_update,
        settings_search_init: cli.settings_search,
        backdrop_override: cli.backdrop.map(Into::into),
    })
}
