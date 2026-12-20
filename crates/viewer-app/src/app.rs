use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Result;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use viewer_core::{
    AppSettings, Language, ReleaseInfo, SemVer, ThemeMode, TransparencyBackdrop,
    cleanup_previous_update_backup,
};
use viewer_render::{GpuRenderer, SceneRenderParams};
use viewer_win32::{BackdropStyle, apply_window_backdrop, place_window_behind_no_activate};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Fullscreen, Window, WindowAttributes, WindowId};

use crate::state::{RedrawSchedule, ViewerState};
use crate::ui::build_ui;

#[derive(Debug, Clone, Copy)]
enum AppUserEvent {
    WorkerWake,
}

/// Embedded vector SVG application logo (rasterized directly at native DPI via `resvg`).
const EMBEDDED_LOGO_SVG: &[u8] = include_bytes!("../assets/logo.svg");

/// Number of frames rendered before saving a `--screenshot <file.png>` capture so that
/// async workers, GPU mipmaps, thumbnails, and UI layout settle completely.
const SCREENSHOT_SETTLE_FRAMES: u32 = 120;

/// Builds a crisp 64x64 Windows taskbar/titlebar icon directly from the vector SVG logo
/// inside a rounded frosted light tile backing so it stays sharp on dark Windows taskbars.
fn build_window_icon() -> Option<winit::window::Icon> {
    let size = 64u32;
    let canvas = viewer_core::build_branded_icon_rgba(EMBEDDED_LOGO_SVG, size)?;
    winit::window::Icon::from_rgba(canvas, size, size).ok()
}

fn load_logo_egui_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let size = 256u32;
    let rgba = viewer_core::rasterize_svg_icon_rgba(EMBEDDED_LOGO_SVG, size)?;
    let color_img = egui::ColorImage::from_rgba_unmultiplied([size as usize, size as usize], &rgba);
    Some(ctx.load_texture("app_custom_logo", color_img, egui::TextureOptions::LINEAR))
}

/// Installs native OS UI fonts (full Latin + Cyrillic + European glyph coverage)
/// as the primary proportional font across Windows, macOS, and Linux.
fn install_system_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let candidates: &[&str] = &[
        // Windows
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        // macOS
        "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        // Linux
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(
                "win_ui".to_owned(),
                egui::FontData::from_owned(bytes).into(),
            );
            if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                family.insert(0, "win_ui".to_owned());
            }
            if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                family.push("win_ui".to_owned());
            }
            break;
        }
    }
    ctx.set_fonts(fonts);
}

pub struct LaunchConfig {
    pub initial_path: Option<PathBuf>,
    pub screenshot_path: Option<PathBuf>,
    pub theme_override: Option<ThemeMode>,
    pub lang_override: Option<Language>,
    pub start_fullscreen: bool,
    pub open_settings_on_start: bool,
    pub open_menu_on_start: bool,
    pub open_inspector_on_start: bool,
    pub open_inspector_customize: bool,
    pub inspector_width_override: Option<f32>,
    pub preview_tools: bool,
    pub preview_feature: Option<String>,
    pub preview_update: bool,
    pub settings_search_init: Option<String>,
    pub backdrop_override: Option<TransparencyBackdrop>,
}

struct ActiveRuntime {
    window: Arc<Window>,
    renderer: GpuRenderer,
    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    egui_renderer: egui_wgpu::Renderer,
    frame_count: u32,
    screenshot_saved: bool,
    egui_repaint_after: Duration,
    pending_deadline: Option<Instant>,
}

pub struct ViewerApp {
    config: LaunchConfig,
    state: ViewerState,
    runtime: Option<ActiveRuntime>,
    last_error: Option<String>,
}

impl ViewerApp {
    pub fn run(config: LaunchConfig) -> Result<()> {
        // Silently remove any `.old` / `.new` staging files left over from a previous in-place update.
        cleanup_previous_update_backup();

        let screenshot_mode = config.screenshot_path.is_some();
        let settings = if screenshot_mode {
            AppSettings::default()
        } else {
            AppSettings::load_or_default()
        };
        let mut state = ViewerState::new(
            settings,
            config.initial_path.clone(),
            screenshot_mode,
            config.theme_override,
            config.lang_override,
        );
        if config.start_fullscreen && !screenshot_mode {
            state.pending_fullscreen_toggle = true;
        }
        if config.open_settings_on_start {
            state.show_settings = true;
            state.modal_anim = 1.0;
        }
        if config.open_menu_on_start {
            state.show_more_menu = true;
        }
        if config.open_inspector_on_start {
            state.settings.show_inspector = true;
            state.inspector_anim = 1.0;
        }
        if config.open_inspector_customize {
            state.settings.show_inspector = true;
            state.inspector_anim = 1.0;
            state.inspector_customize_open = true;
        }
        if let Some(w) = config.inspector_width_override {
            state.settings.inspector.width = w.clamp(240.0, 540.0);
        }
        if config.preview_tools {
            state.settings.show_inspector = true;
            state.inspector_anim = 1.0;
            state.settings.inspector.open_histogram = false;
            state.settings.inspector.open_palette = false;
            state.settings.inspector.open_pixel_loupe = true;
            state.eyedropper_active = true;
            let sample_pins = [
                crate::state::HoveredPixel {
                    x: 1824,
                    y: 1450,
                    rgba: [255, 134, 96, 255],
                },
                crate::state::HoveredPixel {
                    x: 240,
                    y: 120,
                    rgba: [108, 199, 232, 255],
                },
                crate::state::HoveredPixel {
                    x: 520,
                    y: 680,
                    rgba: [19, 179, 152, 255],
                },
                crate::state::HoveredPixel {
                    x: 610,
                    y: 440,
                    rgba: [240, 244, 248, 255],
                },
            ];
            state.pinned_pixel = Some(sample_pins[0]);
            state.picked_history = sample_pins.to_vec();
            let mut grid = [[[108u8, 199, 232, 255]; 9]; 9];
            for (y, row) in grid.iter_mut().enumerate() {
                for (x, cell) in row.iter_mut().enumerate() {
                    if y >= 3 {
                        *cell = [255, 134, 96, 255];
                    }
                    if y == 5 && (2..=6).contains(&x) {
                        *cell = [20, 22, 26, 255];
                    }
                }
            }
            state.loupe_patch = Some((
                egui::Pos2::new(480.0, 290.0),
                crate::state::LoupePatch {
                    grid,
                    center: sample_pins[0],
                },
            ));
        }
        if let Some(feat) = config.preview_feature.as_deref() {
            match feat {
                "grid" => {
                    state.grid_view_open = true;
                    state.modal_anim = 1.0;
                }
                "compare" => {
                    state.push_undo_snapshot();
                    state.color_grade.exposure = 0.65;
                    state.color_grade.contrast = 0.45;
                    state.color_grade.saturation = 0.60;
                    state.color_grade.temperature = 0.50;
                    state.action_toggle_compare();
                    state.show_adjust_panel = true;
                }
                "grade" => {
                    state.show_adjust_panel = true;
                    state.color_grade.exposure = 0.25;
                    state.color_grade.contrast = 0.18;
                    state.color_grade.saturation = 0.22;
                }
                "annotate" => {
                    state.annotate.active = true;
                    state.annotate.items.push(viewer_core::AnnotationItem {
                        tool: viewer_core::AnnotationTool::Arrow,
                        start_uv: [0.22, 0.26],
                        end_uv: [0.46, 0.34],
                        points_uv: Vec::new(),
                        color: [239, 68, 68, 255],
                        thickness_norm: 0.008,
                    });
                    state.annotate.items.push(viewer_core::AnnotationItem {
                        tool: viewer_core::AnnotationTool::PrivacyBlur,
                        start_uv: [0.35, 0.65],
                        end_uv: [0.65, 0.78],
                        points_uv: Vec::new(),
                        color: [255, 255, 255, 255],
                        thickness_norm: 0.008,
                    });
                }
                "resize" => {
                    state.resize_dialog.open = true;
                    state.resize_dialog.width = 1280;
                    state.resize_dialog.height = 693;
                    state.resize_dialog.estimated_bytes = Some(148_400);
                    state.modal_anim = 1.0;
                }
                _ => {}
            }
        }
        if let Some(bg) = config.backdrop_override {
            state.settings.transparency_backdrop = bg;
        }
        if let Some(q) = &config.settings_search_init {
            state.settings_search = q.clone();
        }
        if config.preview_update {
            state.update_status = crate::state::UpdateStatus::Available(ReleaseInfo {
                version: SemVer {
                    major: 1,
                    minor: 1,
                    patch: 0,
                },
                tag_name: "v1.1.0".to_owned(),
                notes: "In-app auto-updater & performance improvements".to_owned(),
                html_url: "https://github.com/baton-spb/Image-Viewer/releases/tag/v1.1.0".to_owned(),
                asset_name: "Image-Viewer-v1.1.0-windows-x64.exe".to_owned(),
                download_url: String::new(),
                asset_size: 9_850_000,
                checksums_url: None,
            });
        }

        let event_loop = EventLoop::<AppUserEvent>::with_user_event().build()?;
        let proxy = event_loop.create_proxy();
        state.set_wake_callback(Arc::new(move || {
            let _ = proxy.send_event(AppUserEvent::WorkerWake);
        }));

        // Automatic background update check on startup (never runs during `--screenshot` checks)
        if !screenshot_mode && !config.preview_update && state.settings.auto_check_updates {
            state.action_check_updates(true);
        }

        if screenshot_mode {
            event_loop.set_control_flow(ControlFlow::Poll);
        } else {
            event_loop.set_control_flow(ControlFlow::Wait);
        }

        let mut app = Self {
            config,
            state,
            runtime: None,
            last_error: None,
        };
        event_loop.run_app(&mut app)?;

        if let Some(err) = app.last_error {
            anyhow::bail!(err);
        }
        Ok(())
    }

    fn sync_window_backdrop(&self, window: &Window) {
        let Ok(handle) = window.window_handle() else {
            return;
        };
        if let RawWindowHandle::Win32(win32) = handle.as_raw() {
            let style = if self.state.settings.use_windows_backdrop {
                BackdropStyle::Acrylic
            } else {
                BackdropStyle::None
            };
            apply_window_backdrop(win32.hwnd.get(), !self.state.is_light_theme(), style);
            if self.config.screenshot_path.is_some() {
                place_window_behind_no_activate(win32.hwnd.get());
            }
        }
    }

    fn render_frame(&mut self, event_loop: &ActiveEventLoop) {
        let Some(rt) = self.runtime.as_mut() else {
            return;
        };

        if self.state.pending_fullscreen_toggle {
            self.state.pending_fullscreen_toggle = false;
            self.state.fullscreen = !self.state.fullscreen;
            let fs = if self.state.fullscreen {
                Some(Fullscreen::Borderless(None))
            } else {
                None
            };
            rt.window.set_fullscreen(fs);
        }

        if self.state.pending_always_on_top_sync {
            self.state.pending_always_on_top_sync = false;
            if !self.state.screenshot_mode {
                let lvl = if self.state.always_on_top {
                    winit::window::WindowLevel::AlwaysOnTop
                } else {
                    winit::window::WindowLevel::Normal
                };
                rt.window.set_window_level(lvl);
            }
        }

        let size = rt.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }
        if rt.renderer.surface_size() != (size.width, size.height) {
            rt.renderer.resize(size.width, size.height);
        }

        let ppp = rt.window.scale_factor() as f32;
        self.state
            .tick(&rt.egui_ctx, &mut rt.renderer, size.width, size.height, ppp);

        // Keep native Windows titlebar synchronized with the active file name
        let desired_title = self
            .state
            .active_entry()
            .map(|e| format!("{} — Image-Viewer", e.file_name))
            .unwrap_or_else(|| "Image-Viewer".to_owned());
        if desired_title != self.state.last_window_title {
            rt.window.set_title(&desired_title);
            self.state.last_window_title = desired_title;
        }

        if self.state.pending_theme_sync {
            self.state.pending_theme_sync = false;
            let window_ref = Arc::clone(&rt.window);
            let _ = rt;
            self.sync_window_backdrop(&window_ref);
        }

        let Some(rt) = self.runtime.as_mut() else {
            return;
        };

        // Build Neo Glass HUD via egui
        let raw_input = rt.egui_state.take_egui_input(&rt.window);
        let full_output = rt.egui_ctx.run(raw_input, |ctx| {
            build_ui(ctx, &mut self.state, &mut rt.renderer, size.width, size.height);
        });
        rt.egui_state
            .handle_platform_output(&rt.window, full_output.platform_output);
        rt.egui_repaint_after = full_output
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map(|v| v.repaint_delay)
            .unwrap_or(Duration::MAX);

        let clipped_primitives = rt
            .egui_ctx
            .tessellate(full_output.shapes, full_output.pixels_per_point);

        let (surf_w, surf_h) = rt.renderer.surface_size();
        let screen_desc = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [surf_w, surf_h],
            pixels_per_point: full_output.pixels_per_point,
        };

        for (id, delta) in &full_output.textures_delta.set {
            rt.egui_renderer
                .update_texture(rt.renderer.device(), rt.renderer.queue(), *id, delta);
        }

        let (stage_off, _) = self.state.stage_offset_and_size(surf_w, surf_h, ppp);
        let active_path = self.state.active_entry().map(|e| e.path.clone());
        let time_sec = if self.state.reduced_motion || self.state.screenshot_mode {
            1.4
        } else {
            self.state.start_time.elapsed().as_secs_f32()
        };

        let effective_grade = if self.state.adjust_hold_original {
            viewer_core::ColorGrade::default()
        } else {
            self.state.color_grade
        };
        let compare_path = if self.state.compare.active {
            match self.state.compare.mode {
                crate::state::CompareMode::BeforeAfter => active_path.clone(),
                crate::state::CompareMode::TwoFiles if self.state.entries.len() > 1 => {
                    let b_idx = self
                        .state
                        .compare
                        .second_index
                        .min(self.state.entries.len() - 1);
                    self.state.entries.get(b_idx).map(|e| e.path.clone())
                }
                crate::state::CompareMode::TwoFiles => active_path.clone(),
            }
        } else {
            None
        };
        let compare_split_x_px = compare_path.as_ref().map(|_| {
            ((surf_w as f32) * self.state.compare.split_t.clamp(0.05, 0.95)).round() as u32
        });

        let scene_params = SceneRenderParams {
            active_path: active_path.as_deref(),
            viewport_width: surf_w,
            viewport_height: surf_h,
            pan_px: [
                self.state.pan_px[0] + stage_off[0],
                self.state.pan_px[1] + stage_off[1],
            ],
            zoom_scale: self.state.zoom_scale,
            quarter_turns_cw: self.state.quarter_turns_cw,
            flip_horizontal: self.state.flip_horizontal,
            flip_vertical: self.state.flip_vertical,
            filter: self.state.settings.sampling_filter,
            image_opacity: self.state.image_fade,
            palette: self.state.current_palette,
            ambient_strength: self.state.settings.ambient_glow,
            grain_strength: self.state.settings.film_grain,
            glass_opacity: self.state.settings.glass_opacity,
            is_light_theme: self.state.is_light_theme(),
            time_sec,
            transparency_backdrop: self.state.settings.transparency_backdrop,
            checker_cell_size: self.state.settings.checker_cell_size,
            show_transparent_bounds: self.state.settings.show_transparent_bounds,
            color_grade: effective_grade,
            compare_path: compare_path.as_deref(),
            compare_split_x_px,
        };

        // Decide whether this frame should also be captured to PNG for `--screenshot`
        let should_capture = self.config.screenshot_path.is_some()
            && !rt.screenshot_saved
            && rt.frame_count >= SCREENSHOT_SETTLE_FRAMES;

        if should_capture {
            let (cap_tex, cap_view) = rt.renderer.create_capture_target(surf_w, surf_h);
            let mut encoder =
                rt.renderer
                    .device()
                    .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                        label: Some("screenshot-frame-encoder"),
                    });

            rt.renderer.encode_scene(&mut encoder, &cap_view, &scene_params);

            let extra_cmds = rt.egui_renderer.update_buffers(
                rt.renderer.device(),
                rt.renderer.queue(),
                &mut encoder,
                &clipped_primitives,
                &screen_desc,
            );

            {
                let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("egui-screenshot-pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &cap_view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    occlusion_query_set: None,
                    timestamp_writes: None,
                });
                let mut pass_static = pass.forget_lifetime();
                rt.egui_renderer
                    .render(&mut pass_static, &clipped_primitives, &screen_desc);
            }

            let mut submissions = Vec::with_capacity(extra_cmds.len() + 1);
            submissions.extend(extra_cmds);
            submissions.push(encoder.finish());
            rt.renderer.queue().submit(submissions);

            if let Some(out_path) = &self.config.screenshot_path {
                if let Err(e) = rt.renderer.save_texture_to_png(&cap_tex, surf_w, surf_h, out_path) {
                    self.last_error = Some(e.to_string());
                } else {
                    log::info!("Saved Neo Glass screenshot to '{}'", out_path.display());
                }
            }
            rt.screenshot_saved = true;
            for id in &full_output.textures_delta.free {
                rt.egui_renderer.free_texture(id);
            }
            event_loop.exit();
            return;
        }

        // Standard interactive presentation to the swapchain surface
        let frame = match rt.renderer.surface().get_current_texture() {
            Ok(f) => f,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                rt.renderer.resize(size.width, size.height);
                return;
            }
            Err(wgpu::SurfaceError::Timeout) => return,
            Err(wgpu::SurfaceError::OutOfMemory) => {
                self.last_error = Some("GPU OutOfMemory while acquiring swapchain frame".to_owned());
                event_loop.exit();
                return;
            }
            Err(wgpu::SurfaceError::Other) => return,
        };

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder =
            rt.renderer
                .device()
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("main-frame-encoder"),
                });

        rt.renderer.encode_scene(&mut encoder, &view, &scene_params);

        let extra_cmds = rt.egui_renderer.update_buffers(
            rt.renderer.device(),
            rt.renderer.queue(),
            &mut encoder,
            &clipped_primitives,
            &screen_desc,
        );

        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui-hud-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            let mut pass_static = pass.forget_lifetime();
            rt.egui_renderer
                .render(&mut pass_static, &clipped_primitives, &screen_desc);
        }

        let mut submissions = Vec::with_capacity(extra_cmds.len() + 1);
        submissions.extend(extra_cmds);
        submissions.push(encoder.finish());
        rt.renderer.queue().submit(submissions);
        frame.present();

        for id in &full_output.textures_delta.free {
            rt.egui_renderer.free_texture(id);
        }

        rt.frame_count = rt.frame_count.saturating_add(1);
    }
}

impl ApplicationHandler<AppUserEvent> for ViewerApp {
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, _event: AppUserEvent) {
        if let Some(rt) = self.runtime.as_ref() {
            rt.window.request_redraw();
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.runtime.is_some() {
            return;
        }

        let screenshot_mode = self.config.screenshot_path.is_some();
        // Create window hidden first so DWM dark titlebar, background brush, DX12 pipelines,
        // and the very first Neo Glass frame are completely painted BEFORE the window appears
        // (eliminates the blinding white/black Win32 startup flash completely).
        let mut attrs = WindowAttributes::default()
            .with_title("Image-Viewer")
            .with_inner_size(LogicalSize::new(1360.0, 860.0))
            .with_min_inner_size(LogicalSize::new(720.0, 480.0))
            .with_visible(false)
            .with_window_icon(build_window_icon());

        if screenshot_mode {
            // Open without taking focus and behind other windows on Windows so checks never interrupt the user.
            attrs = attrs.with_active(false);
            #[cfg(windows)]
            {
                attrs = attrs.with_window_level(winit::window::WindowLevel::AlwaysOnBottom);
            }
        }

        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                self.last_error = Some(format!("Failed to create native window: {e}"));
                event_loop.exit();
                return;
            }
        };

        self.sync_window_backdrop(&window);

        let size = window.inner_size();
        let renderer = match GpuRenderer::new(Arc::clone(&window), size.width, size.height) {
            Ok(r) => r,
            Err(e) => {
                self.last_error = Some(format!("Failed to initialize wgpu renderer: {e}"));
                event_loop.exit();
                return;
            }
        };

        let egui_ctx = egui::Context::default();
        install_system_fonts(&egui_ctx);
        self.state.logo_texture = load_logo_egui_texture(&egui_ctx);
        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None,
            None,
        );
        let egui_renderer =
            egui_wgpu::Renderer::new(renderer.device(), renderer.surface_format(), None, 1, false);

        self.runtime = Some(ActiveRuntime {
            window: Arc::clone(&window),
            renderer,
            egui_ctx,
            egui_state,
            egui_renderer,
            frame_count: 0,
            screenshot_saved: false,
            egui_repaint_after: Duration::ZERO,
            pending_deadline: None,
        });

        // Warm up egui font atlas & present the initial Neo Glass frame into the swapchain
        // BEFORE showing the window, so the user NEVER sees a white/black uninitialized frame.
        self.render_frame(event_loop);
        self.render_frame(event_loop);

        window.set_visible(true);
        if screenshot_mode {
            self.sync_window_backdrop(&window);
        } else {
            window.focus_window();
        }
        window.request_redraw();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if let Some(rt) = self.runtime.as_mut() {
            let response = rt.egui_state.on_window_event(&rt.window, &event);
            if response.repaint {
                rt.window.request_redraw();
            }
        }

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                if let Some(rt) = self.runtime.as_mut() {
                    rt.renderer.resize(new_size.width, new_size.height);
                    rt.window.request_redraw();
                }
            }
            WindowEvent::CursorMoved { .. }
            | WindowEvent::MouseWheel { .. }
            | WindowEvent::MouseInput { .. }
            | WindowEvent::KeyboardInput { .. } => {
                self.state.notify_interaction();
                if let Some(rt) = self.runtime.as_ref() {
                    rt.window.request_redraw();
                }
            }
            WindowEvent::Focused(_) | WindowEvent::ScaleFactorChanged { .. } => {
                if let Some(rt) = self.runtime.as_ref() {
                    rt.window.request_redraw();
                }
            }
            WindowEvent::HoveredFile(_) => {
                self.state.is_file_hovered = true;
                self.state.notify_interaction();
                if let Some(rt) = self.runtime.as_ref() {
                    rt.window.request_redraw();
                }
            }
            WindowEvent::HoveredFileCancelled => {
                self.state.is_file_hovered = false;
                if let Some(rt) = self.runtime.as_ref() {
                    rt.window.request_redraw();
                }
            }
            WindowEvent::DroppedFile(path) => {
                self.state.is_file_hovered = false;
                self.state.open_path(&path);
                if let Some(rt) = self.runtime.as_ref() {
                    rt.window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                self.render_frame(event_loop);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.pending_exit {
            event_loop.exit();
            return;
        }
        let Some(rt) = self.runtime.as_mut() else {
            return;
        };

        let now = Instant::now();

        // If we just woke up from a scheduled WaitUntil deadline, draw that frame now.
        if let Some(prev) = rt.pending_deadline
            && now >= prev
        {
            rt.pending_deadline = None;
            rt.window.request_redraw();
            return;
        }

        // Combine our viewer animation/timer schedule with egui's own repaint request
        // so active interactions run at full monitor Hz while idle drops to ~0% CPU/GPU.
        let mut schedule = if rt.frame_count < 5 {
            RedrawSchedule::Immediate
        } else {
            self.state.redraw_schedule()
        };
        if rt.egui_repaint_after == Duration::ZERO {
            schedule = RedrawSchedule::Immediate;
        } else if rt.egui_repaint_after < Duration::from_secs(3600) {
            let egui_at = now + rt.egui_repaint_after;
            schedule = match schedule {
                RedrawSchedule::Immediate => RedrawSchedule::Immediate,
                RedrawSchedule::WaitUntil(t) => RedrawSchedule::WaitUntil(t.min(egui_at)),
                RedrawSchedule::Idle => RedrawSchedule::WaitUntil(egui_at),
            };
        }

        match schedule {
            RedrawSchedule::Immediate => {
                // Never use `WaitUntil(4ms)` here: Windows' default 15.6ms kernel timer tick
                // quantizes short sleeps to 32-64 FPS! Use `Poll` while actively animating so
                // motion stays silky-smooth at full monitor refresh rate, then drop to `Wait`
                // (0% CPU/GPU) the instant animations settle.
                rt.pending_deadline = None;
                event_loop.set_control_flow(ControlFlow::Poll);
                rt.window.request_redraw();
            }
            RedrawSchedule::WaitUntil(deadline) => {
                rt.pending_deadline = Some(deadline);
                event_loop.set_control_flow(ControlFlow::WaitUntil(deadline));
            }
            RedrawSchedule::Idle => {
                rt.pending_deadline = None;
                event_loop.set_control_flow(ControlFlow::Wait);
            }
        }
    }
}
