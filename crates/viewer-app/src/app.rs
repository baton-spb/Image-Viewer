use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Result;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use viewer_core::{AppSettings, Language, ThemeMode, TransparencyBackdrop};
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
    let icon_rgba = viewer_core::rasterize_svg_icon_rgba(EMBEDDED_LOGO_SVG, 52)?;

    let size = 64u32;
    let mut canvas = vec![0u8; (size * size * 4) as usize];
    let radius = 14.0_f32;
    let half = size as f32 * 0.5;

    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5 - half;
            let py = y as f32 + 0.5 - half;
            let qx = px.abs() - (half - radius - 1.0);
            let qy = py.abs() - (half - radius - 1.0);
            let dist = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - radius;
            let cov = (0.5 - dist).clamp(0.0, 1.0);
            if cov <= 0.0 {
                continue;
            }
            let mut r = 246.0_f32;
            let mut g = 249.0_f32;
            let mut b = 252.0_f32;

            if (6..58).contains(&x) && (6..58).contains(&y) {
                let src_idx = (((y - 6) * 52 + (x - 6)) * 4) as usize;
                let a = f32::from(icon_rgba[src_idx + 3]) / 255.0;
                r = r * (1.0 - a) + f32::from(icon_rgba[src_idx]) * a;
                g = g * (1.0 - a) + f32::from(icon_rgba[src_idx + 1]) * a;
                b = b * (1.0 - a) + f32::from(icon_rgba[src_idx + 2]) * a;
            }
            let idx = ((y * size + x) * 4) as usize;
            canvas[idx] = r.round() as u8;
            canvas[idx + 1] = g.round() as u8;
            canvas[idx + 2] = b.round() as u8;
            canvas[idx + 3] = (cov * 255.0).round() as u8;
        }
    }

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
        if let Some(bg) = config.backdrop_override {
            state.settings.transparency_backdrop = bg;
        }

        let event_loop = EventLoop::<AppUserEvent>::with_user_event().build()?;
        let proxy = event_loop.create_proxy();
        state.engine.set_wake_callback(Arc::new(move || {
            let _ = proxy.send_event(AppUserEvent::WorkerWake);
        }));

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
        let mut attrs = WindowAttributes::default()
            .with_title("Image-Viewer")
            .with_inner_size(LogicalSize::new(1360.0, 860.0))
            .with_min_inner_size(LogicalSize::new(720.0, 480.0))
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

        window.request_redraw();

        self.runtime = Some(ActiveRuntime {
            window,
            renderer,
            egui_ctx,
            egui_state,
            egui_renderer,
            frame_count: 0,
            screenshot_saved: false,
            egui_repaint_after: Duration::ZERO,
            pending_deadline: None,
        });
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
        let mut schedule = self.state.redraw_schedule();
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
