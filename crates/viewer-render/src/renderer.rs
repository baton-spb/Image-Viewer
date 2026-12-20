use std::path::Path;
use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use thiserror::Error;
use viewer_core::{AmbientPalette, ColorGrade, DecodedImage, SamplingFilter, TransparencyBackdrop};

use crate::texture_cache::{GpuTextureCache, MipmapGenerator};

#[derive(Debug, Error)]
pub enum RenderError {
    #[error("Failed to create GPU surface: {0}")]
    Surface(String),
    #[error("No suitable GPU adapter found (Vulkan/DX12/Fallback)")]
    NoAdapter,
    #[error("Failed to request GPU device: {0}")]
    Device(String),
    #[error("Screenshot capture failed: {0}")]
    Capture(String),
}

/// Parameters controlling the GPU canvas & active image draw for a single frame.
#[derive(Debug, Clone)]
pub struct SceneRenderParams<'a> {
    pub active_path: Option<&'a Path>,
    pub viewport_width: u32,
    pub viewport_height: u32,
    /// Pan offset in physical pixels from canvas center.
    pub pan_px: [f32; 2],
    /// Effective display scale (physical pixels per source image pixel).
    pub zoom_scale: f32,
    /// Visual clockwise 90-degree increments (0..4).
    pub quarter_turns_cw: u8,
    pub flip_horizontal: bool,
    pub flip_vertical: bool,
    pub filter: SamplingFilter,
    pub image_opacity: f32,
    pub palette: AmbientPalette,
    pub ambient_strength: f32,
    pub grain_strength: f32,
    pub glass_opacity: f32,
    pub is_light_theme: bool,
    pub time_sec: f32,
    pub transparency_backdrop: TransparencyBackdrop,
    pub checker_cell_size: f32,
    pub show_transparent_bounds: bool,
    pub color_grade: ColorGrade,
    /// Optional second image rendered on the right side of the Split Compare curtain.
    pub compare_path: Option<&'a Path>,
    /// Physical pixel X coordinate of the Split Compare vertical divider (when `compare_path` is `Some`).
    pub compare_split_x_px: Option<u32>,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct AmbientUniforms {
    viewport: [f32; 2],
    time_sec: f32,
    is_light: f32,
    primary: [f32; 4],
    secondary: [f32; 4],
    accent: [f32; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct ImageUniforms {
    center_ndc: [f32; 2],
    half_size_ndc: [f32; 2],
    tex_size: [f32; 2],
    inv_tex_size: [f32; 2],
    screen_scale: f32,
    filter_mode: u32,
    rotation_steps: u32,
    flip_flags: u32,
    opacity: f32,
    is_light: f32,
    transparency_mode: u32,
    checker_cell_px: f32,
    grade_a: [f32; 4],
    grade_b: [f32; 4],
}

/// Maximum independent image/tile draw calls per frame backed by dynamic uniform offsets.
const MAX_IMAGE_DRAWS_PER_FRAME: u32 = 64;

/// Computes the byte stride between dynamic uniform slots respecting `min_alignment`.
#[inline]
fn aligned_uniform_stride(item_size: u64, min_alignment: u32) -> u64 {
    let align = u64::from(min_alignment.max(256));
    item_size.div_ceil(align) * align
}

pub struct GpuRenderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface_config: wgpu::SurfaceConfiguration,
    adapter_name: String,
    backend_name: String,

    ambient_pipeline: wgpu::RenderPipeline,
    ambient_uniform_buf: wgpu::Buffer,
    ambient_bind_group: wgpu::BindGroup,

    image_pipeline: wgpu::RenderPipeline,
    image_uniform_buf: wgpu::Buffer,
    image_uniform_stride: u64,
    image_uniform_bg: wgpu::BindGroup,
    image_tex_bgl: wgpu::BindGroupLayout,
    linear_sampler: wgpu::Sampler,
    nearest_sampler: wgpu::Sampler,
    mipmap_gen: MipmapGenerator,

    l1_cache: GpuTextureCache,
}

impl GpuRenderer {
    /// Initializes `wgpu` preferring native DX12 on Windows (for zero-stutter DXGI Flip-Model
    /// DWM compositing during window drag & smooth high-Hz rendering), with Vulkan and fallback.
    pub fn new<W>(window: Arc<W>, width: u32, height: u32) -> Result<Self, RenderError>
    where
        W: wgpu::WindowHandle + 'static,
    {
        // On Windows, prefer DX12 first so presentation uses native DXGI Flip-Model directly
        // with DWM (eliminates NVIDIA Vulkan-DWM 30fps window-drag judder and overlay hooks).
        #[cfg(windows)]
        let backend_order = [
            wgpu::Backends::DX12,
            wgpu::Backends::VULKAN,
            wgpu::Backends::all(),
        ];
        #[cfg(not(windows))]
        let backend_order = [
            wgpu::Backends::VULKAN,
            wgpu::Backends::METAL,
            wgpu::Backends::all(),
        ];

        let mut chosen = None;
        for backends in backend_order {
            let inst = wgpu::Instance::new(&wgpu::InstanceDescriptor {
                backends,
                ..Default::default()
            });
            let Ok(surf) = inst.create_surface(window.clone()) else {
                continue;
            };
            let adapter = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surf),
                force_fallback_adapter: false,
            }))
            .or_else(|| {
                pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::LowPower,
                    compatible_surface: Some(&surf),
                    force_fallback_adapter: true,
                }))
            });
            if let Some(a) = adapter {
                chosen = Some((surf, a));
                break;
            }
        }

        let (surface, adapter) = chosen.ok_or(RenderError::NoAdapter)?;

        let adapter_info = adapter.get_info();
        let adapter_name = adapter_info.name;
        let backend_name = format!("{:?}", adapter_info.backend);
        log::info!("wgpu initialized on '{adapter_name}' ({backend_name})");

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("neo-glass-viewer-device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::downlevel_defaults()
                    .using_resolution(adapter.limits()),
                memory_hints: wgpu::MemoryHints::Performance,
            },
            None,
        ))
        .map_err(|e| RenderError::Device(e.to_string()))?;

        let caps = surface.get_capabilities(&adapter);
        // Prefer non-sRGB UNORM surface format (`Bgra8Unorm` / `Rgba8Unorm`) so `egui-wgpu`
        // blends translucent Neo Glass UI with exact sRGB alpha curves while our WGSL image
        // shader performs exact linear -> sRGB OETF conversion on output.
        let surface_format = caps
            .formats
            .iter()
            .copied()
            .find(|f| matches!(f, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm))
            .or_else(|| caps.formats.first().copied())
            .unwrap_or(wgpu::TextureFormat::Bgra8Unorm);

        // Prefer non-blocking low-latency presentation (`Mailbox` or `Immediate` — tear-free
        // in windowed Windows DWM!) so the UI thread NEVER stalls on half-vblank 30fps VSync
        // locks or blocks Win32 window dragging.
        let present_mode = if caps.present_modes.contains(&wgpu::PresentMode::Mailbox) {
            wgpu::PresentMode::Mailbox
        } else if caps.present_modes.contains(&wgpu::PresentMode::Immediate) {
            wgpu::PresentMode::Immediate
        } else if caps.present_modes.contains(&wgpu::PresentMode::FifoRelaxed) {
            wgpu::PresentMode::FifoRelaxed
        } else {
            wgpu::PresentMode::Fifo
        };
        log::info!(
            "Swapchain configured: {:?}, present_mode={:?} (supported={:?})",
            surface_format,
            present_mode,
            caps.present_modes
        );

        let alpha_mode = caps
            .alpha_modes
            .iter()
            .copied()
            .find(|m| *m == wgpu::CompositeAlphaMode::Opaque)
            .or_else(|| caps.alpha_modes.first().copied())
            .unwrap_or(wgpu::CompositeAlphaMode::Auto);

        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: width.max(1),
            height: height.max(1),
            present_mode,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 1,
        };
        surface.configure(&device, &surface_config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("neo-glass-shaders"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders.wgsl").into()),
        });

        // --- Ambient Backdrop Pipeline ---
        let ambient_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ambient-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let ambient_uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ambient-uniforms"),
            size: std::mem::size_of::<AmbientUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let ambient_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ambient-bg"),
            layout: &ambient_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ambient_uniform_buf.as_entire_binding(),
            }],
        });

        let ambient_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ambient-pl"),
            bind_group_layouts: &[&ambient_bgl],
            push_constant_ranges: &[],
        });

        let ambient_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ambient-pipeline"),
            layout: Some(&ambient_pl),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_fullscreen"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_ambient"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // --- Image Resampling Pipeline ---
        let image_uniform_size = std::mem::size_of::<ImageUniforms>() as u64;
        let image_uniform_stride = aligned_uniform_stride(
            image_uniform_size,
            device.limits().min_uniform_buffer_offset_alignment,
        );

        let image_uniform_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("image-uniform-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(image_uniform_size),
                },
                count: None,
            }],
        });

        let image_tex_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("image-tex-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let image_uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("image-uniforms-dynamic"),
            size: image_uniform_stride * u64::from(MAX_IMAGE_DRAWS_PER_FRAME),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let image_uniform_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("image-uniform-bg"),
            layout: &image_uniform_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &image_uniform_buf,
                    offset: 0,
                    size: wgpu::BufferSize::new(image_uniform_size),
                }),
            }],
        });

        let image_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("image-pl"),
            bind_group_layouts: &[&image_uniform_bgl, &image_tex_bgl],
            push_constant_ranges: &[],
        });

        let image_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("image-pipeline"),
            layout: Some(&image_pl),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_image"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_image"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let linear_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("image-linear-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let nearest_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("image-nearest-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let mipmap_gen = MipmapGenerator::new(&device, &shader);

        Ok(Self {
            surface,
            device,
            queue,
            surface_config,
            adapter_name,
            backend_name,
            ambient_pipeline,
            ambient_uniform_buf,
            ambient_bind_group,
            image_pipeline,
            image_uniform_buf,
            image_uniform_stride,
            image_uniform_bg,
            image_tex_bgl,
            linear_sampler,
            nearest_sampler,
            mipmap_gen,
            l1_cache: GpuTextureCache::new(5),
        })
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    pub fn surface(&self) -> &wgpu::Surface<'static> {
        &self.surface
    }

    pub fn surface_format(&self) -> wgpu::TextureFormat {
        self.surface_config.format
    }

    pub fn present_mode(&self) -> wgpu::PresentMode {
        self.surface_config.present_mode
    }

    pub fn surface_size(&self) -> (u32, u32) {
        (self.surface_config.width, self.surface_config.height)
    }

    pub fn adapter_name(&self) -> &str {
        &self.adapter_name
    }

    pub fn backend_name(&self) -> &str {
        &self.backend_name
    }

    pub fn l1_vram_bytes(&self) -> usize {
        self.l1_cache.vram_bytes()
    }

    pub fn l1_entry_count(&self) -> usize {
        self.l1_cache.entry_count()
    }

    pub fn has_full_texture(&self, path: &Path) -> bool {
        self.l1_cache.contains_full(path)
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.surface_config.width = width;
        self.surface_config.height = height;
        self.surface.configure(&self.device, &self.surface_config);
    }

    pub fn upload_image(&mut self, path: &Path, decoded: &DecodedImage, frame_index: usize) {
        self.l1_cache.upload_image(
            &self.device,
            &self.queue,
            &self.image_tex_bgl,
            &self.linear_sampler,
            &self.nearest_sampler,
            &self.mipmap_gen,
            path.to_path_buf(),
            decoded,
            frame_index,
        );
    }

    pub fn evict_path(&mut self, path: &Path) {
        self.l1_cache.remove(path);
    }

    pub fn clear_l1_cache(&mut self) {
        self.l1_cache.clear();
    }

    /// Encodes the Neo Glass ambient canvas and GPU-resampled image into `target_view`.
    pub fn encode_scene(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        params: &SceneRenderParams<'_>,
    ) {
        let vw = params.viewport_width.max(1) as f32;
        let vh = params.viewport_height.max(1) as f32;

        let ambient_u = AmbientUniforms {
            viewport: [vw, vh],
            time_sec: params.time_sec,
            is_light: if params.is_light_theme { 1.0 } else { 0.0 },
            primary: [
                params.palette.primary[0],
                params.palette.primary[1],
                params.palette.primary[2],
                params.ambient_strength,
            ],
            secondary: [
                params.palette.secondary[0],
                params.palette.secondary[1],
                params.palette.secondary[2],
                params.grain_strength,
            ],
            accent: [
                params.palette.accent[0],
                params.palette.accent[1],
                params.palette.accent[2],
                params.glass_opacity,
            ],
        };
        self.queue
            .write_buffer(&self.ambient_uniform_buf, 0, bytemuck::bytes_of(&ambient_u));

        // Pass 1: Ambient Neo Glass backdrop
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ambient-backdrop-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.ambient_pipeline);
            pass.set_bind_group(0, &self.ambient_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        // Pass 2: Active GPU image (supports single texture, tiled ultra-high-res, and Split Compare!)
        let Some(active_path) = params.active_path else {
            return;
        };

        let vw_u = params.viewport_width.max(1);
        let vh_u = params.viewport_height.max(1);
        let mut uniform_slot: u32 = 0;

        if let (Some(cmp_path), Some(split_x)) = (params.compare_path, params.compare_split_x_px) {
            let sx = split_x.min(vw_u);
            if sx > 0 {
                self.draw_cached_image_clipped(
                    encoder,
                    target_view,
                    active_path,
                    params,
                    params.color_grade,
                    [0, 0, sx, vh_u],
                    None,
                    &mut uniform_slot,
                );
            }
            let right_w = vw_u.saturating_sub(sx);
            if right_w > 0 {
                // Match Image B's visual footprint to Image A when dimensions differ
                let fit_ref_size = self
                    .l1_cache
                    .get(active_path)
                    .map(|e| (e.width as f32, e.height as f32));
                self.draw_cached_image_clipped(
                    encoder,
                    target_view,
                    cmp_path,
                    params,
                    ColorGrade::default(),
                    [sx, 0, right_w, vh_u],
                    fit_ref_size,
                    &mut uniform_slot,
                );
            }
        } else {
            self.draw_cached_image_clipped(
                encoder,
                target_view,
                active_path,
                params,
                params.color_grade,
                [0, 0, vw_u, vh_u],
                None,
                &mut uniform_slot,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_cached_image_clipped(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        image_path: &Path,
        params: &SceneRenderParams<'_>,
        grade: ColorGrade,
        scissor: [u32; 4],
        reference_dims: Option<(f32, f32)>,
        uniform_slot: &mut u32,
    ) {
        let Some(gpu_entry) = self.l1_cache.get(image_path) else {
            return;
        };

        let vw = params.viewport_width.max(1) as f32;
        let vh = params.viewport_height.max(1) as f32;
        let rot = params.quarter_turns_cw % 4;
        let flip_flags = u32::from(params.flip_horizontal)
            | (u32::from(params.flip_vertical) << 1)
            | (u32::from(params.show_transparent_bounds) << 2);
        let full_w = gpu_entry.width as f32;
        let full_h = gpu_entry.height as f32;

        // When comparing two images of different pixel dimensions, scale Image B smoothly
        // to match Image A's bounding footprint so the split curtain aligns visually!
        let scale_adjust = if let Some((ref_w, ref_h)) = reference_dims {
            if full_w > 0.0 && full_h > 0.0 {
                (ref_w / full_w).min(ref_h / full_h)
            } else {
                1.0
            }
        } else {
            1.0
        };
        let eff_zoom = params.zoom_scale * scale_adjust;

        let (disp_full_w, disp_full_h) = if rot % 2 == 1 {
            (full_h, full_w)
        } else {
            (full_w, full_h)
        };

        for tile in &gpu_entry.tiles {
            let (tile_disp_w, tile_disp_h, tile_offset_px) = if gpu_entry.tiles.len() == 1 {
                (
                    disp_full_w * eff_zoom,
                    disp_full_h * eff_zoom,
                    [0.0f32, 0.0f32],
                )
            } else {
                let cx = tile.origin_x as f32 + tile.width as f32 * 0.5 - full_w * 0.5;
                let cy = tile.origin_y as f32 + tile.height as f32 * 0.5 - full_h * 0.5;
                let (rx, ry) = match rot {
                    1 => (-cy, cx),
                    2 => (-cx, -cy),
                    3 => (cy, -cx),
                    _ => (cx, cy),
                };
                let fx = if params.flip_horizontal { -rx } else { rx };
                let fy = if params.flip_vertical { -ry } else { ry };
                let (tw, th) = if rot % 2 == 1 {
                    (tile.height as f32, tile.width as f32)
                } else {
                    (tile.width as f32, tile.height as f32)
                };
                (
                    tw * eff_zoom,
                    th * eff_zoom,
                    [fx * eff_zoom, fy * eff_zoom],
                )
            };

            let center_x_px = params.pan_px[0] + tile_offset_px[0];
            let center_y_px = params.pan_px[1] + tile_offset_px[1];

            let center_ndc = [(center_x_px / (vw * 0.5)), -(center_y_px / (vh * 0.5))];
            let half_size_ndc = [tile_disp_w / vw, tile_disp_h / vh];

            let img_u = ImageUniforms {
                center_ndc,
                half_size_ndc,
                tex_size: [tile.width as f32, tile.height as f32],
                inv_tex_size: [
                    1.0 / tile.width.max(1) as f32,
                    1.0 / tile.height.max(1) as f32,
                ],
                screen_scale: eff_zoom,
                filter_mode: params.filter.shader_mode(),
                rotation_steps: u32::from(rot),
                flip_flags,
                opacity: params.image_opacity.clamp(0.0, 1.0),
                is_light: if params.is_light_theme { 1.0 } else { 0.0 },
                transparency_mode: params.transparency_backdrop.shader_mode(),
                checker_cell_px: params.checker_cell_size.clamp(6.0, 36.0),
                grade_a: [
                    grade.exposure,
                    grade.contrast,
                    grade.saturation,
                    grade.temperature,
                ],
                grade_b: [grade.sharpness, 0.0, 0.0, 0.0],
            };
            let slot = (*uniform_slot).min(MAX_IMAGE_DRAWS_PER_FRAME - 1);
            *uniform_slot = uniform_slot.saturating_add(1);
            let byte_offset = u64::from(slot) * self.image_uniform_stride;
            let dynamic_offset = byte_offset as u32;

            self.queue.write_buffer(
                &self.image_uniform_buf,
                byte_offset,
                bytemuck::bytes_of(&img_u),
            );

            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("image-tile-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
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
            pass.set_scissor_rect(scissor[0], scissor[1], scissor[2], scissor[3]);
            pass.set_pipeline(&self.image_pipeline);
            pass.set_bind_group(0, &self.image_uniform_bg, &[dynamic_offset]);
            pass.set_bind_group(1, &tile.bind_group, &[]);
            pass.draw(0..6, 0..1);
        }
    }

    /// Creates an offscreen render target matching the surface format for reliable
    /// `--screenshot` capture (works even when the window is unfocused or behind others).
    pub fn create_capture_target(&self, width: u32, height: u32) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("screenshot-capture-target"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.surface_config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }

    /// Reads back a rendered texture from the GPU and writes it to `output_path` as PNG.
    pub fn save_texture_to_png(
        &self,
        texture: &wgpu::Texture,
        width: u32,
        height: u32,
        output_path: &Path,
    ) -> Result<(), RenderError> {
        let bytes_per_pixel = 4u32;
        let unpadded_bytes_per_row = width * bytes_per_pixel;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_bytes_per_row = unpadded_bytes_per_row.div_ceil(align) * align;
        let buffer_size = u64::from(padded_bytes_per_row) * u64::from(height);

        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("screenshot-readback-buffer"),
            size: buffer_size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("screenshot-copy-encoder"),
            });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(Some(encoder.finish()));

        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        self.device.poll(wgpu::Maintain::Wait);
        rx.recv()
            .map_err(|e| RenderError::Capture(e.to_string()))?
            .map_err(|e| RenderError::Capture(format!("Buffer map failed: {e:?}")))?;

        let mapped = slice.get_mapped_range();
        let is_bgra = matches!(
            self.surface_config.format,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );

        let mut rgba = vec![0u8; (width as usize) * (height as usize) * 4];
        for row in 0..height as usize {
            let src_off = row * padded_bytes_per_row as usize;
            let dst_off = row * unpadded_bytes_per_row as usize;
            let src_row = &mapped[src_off..src_off + unpadded_bytes_per_row as usize];
            let dst_row = &mut rgba[dst_off..dst_off + unpadded_bytes_per_row as usize];
            if is_bgra {
                for (s, d) in src_row
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(dst_row.as_chunks_mut::<4>().0.iter_mut())
                {
                    d[0] = s[2];
                    d[1] = s[1];
                    d[2] = s[0];
                    d[3] = 255;
                }
            } else {
                dst_row.copy_from_slice(src_row);
                for d in dst_row.as_chunks_mut::<4>().0 {
                    d[3] = 255;
                }
            }
        }
        drop(mapped);
        staging.unmap();

        if let Some(parent) = output_path.parent()
            && !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| RenderError::Capture(e.to_string()))?;
            }

        let img = image::RgbaImage::from_raw(width, height, rgba)
            .ok_or_else(|| RenderError::Capture("Invalid RGBA capture dimensions".to_owned()))?;
        img.save_with_format(output_path, image::ImageFormat::Png)
            .map_err(|e| RenderError::Capture(e.to_string()))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dynamic_uniform_stride_respects_gpu_alignment_and_size() {
        let sz = std::mem::size_of::<ImageUniforms>() as u64;
        assert!(sz <= 256);
        assert_eq!(aligned_uniform_stride(sz, 256), 256);
        assert_eq!(aligned_uniform_stride(sz, 64), 256);
        assert_eq!(aligned_uniform_stride(sz, 512), 512);
        assert_eq!(aligned_uniform_stride(300, 256), 512);
    }
}
