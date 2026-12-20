use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};

use viewer_core::DecodedImage;

/// A single GPU texture tile covering a rectangular subregion of an image.
/// Standard images fit in a single tile; ultra-large images exceeding GPU
/// `max_texture_dimension_2d` are automatically split across multiple tiles.
pub struct GpuTile {
    pub origin_x: u32,
    pub origin_y: u32,
    pub width: u32,
    pub height: u32,
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub bind_group: wgpu::BindGroup,
}

impl Drop for GpuTile {
    fn drop(&mut self) {
        // Explicit VRAM release on eviction so GPU memory never leaks.
        self.texture.destroy();
    }
}

/// Cached GPU asset (L1 cache entry) with full mipmap chain and explicit VRAM tracking.
pub struct GpuImageEntry {
    pub width: u32,
    pub height: u32,
    pub is_preview: bool,
    pub vram_bytes: usize,
    pub tiles: Vec<GpuTile>,
}

/// Helper pipeline for generating GPU mipmap chains on upload.
pub struct MipmapGenerator {
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
}

impl MipmapGenerator {
    pub fn new(device: &wgpu::Device, shader: &wgpu::ShaderModule) -> Self {
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("mipmap-bgl"),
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
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("mipmap-pl"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("mipmap-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_fullscreen"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some("fs_mip_blit"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba8UnormSrgb,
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

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("mipmap-linear-sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        Self {
            pipeline,
            bind_group_layout,
            sampler,
        }
    }

    pub fn generate(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        texture: &wgpu::Texture,
        mip_count: u32,
    ) {
        if mip_count <= 1 {
            return;
        }
        let views: Vec<wgpu::TextureView> = (0..mip_count)
            .map(|mip| {
                texture.create_view(&wgpu::TextureViewDescriptor {
                    label: Some("mip-level-view"),
                    base_mip_level: mip,
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();

        for level in 1..mip_count as usize {
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("mipmap-bg"),
                layout: &self.bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&views[level - 1]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            });

            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("mipmap-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &views[level],
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

/// Default L1 GPU VRAM budget (512 MB) — always retains at least the active image.
const MAX_L1_VRAM_BYTES: usize = 512 * 1024 * 1024;

/// L1 GPU Texture Cache holding current + neighboring textures (`prev`, `next`) with
/// strict entry count AND VRAM byte budget eviction.
pub struct GpuTextureCache {
    max_entries: usize,
    max_vram_bytes: usize,
    entries: HashMap<PathBuf, GpuImageEntry>,
    order: VecDeque<PathBuf>,
    total_vram_bytes: usize,
}

impl GpuTextureCache {
    pub fn new(max_entries: usize) -> Self {
        Self {
            max_entries: max_entries.max(3),
            max_vram_bytes: MAX_L1_VRAM_BYTES,
            entries: HashMap::new(),
            order: VecDeque::new(),
            total_vram_bytes: 0,
        }
    }

    pub fn vram_bytes(&self) -> usize {
        self.total_vram_bytes
    }

    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    pub fn get(&mut self, path: &Path) -> Option<&GpuImageEntry> {
        if self.entries.contains_key(path) {
            self.touch(path);
            self.entries.get(path)
        } else {
            None
        }
    }

    pub fn contains_full(&self, path: &Path) -> bool {
        self.entries
            .get(path)
            .is_some_and(|entry| !entry.is_preview)
    }

    pub fn remove(&mut self, path: &Path) {
        if let Some(removed) = self.entries.remove(path) {
            self.total_vram_bytes = self.total_vram_bytes.saturating_sub(removed.vram_bytes);
        }
        if let Some(pos) = self.order.iter().position(|p| p == path) {
            self.order.remove(pos);
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
        self.total_vram_bytes = 0;
    }

    /// Uploads (or replaces) an image into the L1 GPU cache, generating full mipmaps
    /// and splitting into multiple tiles if larger than GPU `max_texture_dimension_2d`.
    #[allow(clippy::too_many_arguments)]
    pub fn upload_image(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        image_bgl: &wgpu::BindGroupLayout,
        linear_sampler: &wgpu::Sampler,
        nearest_sampler: &wgpu::Sampler,
        mipmap_gen: &MipmapGenerator,
        path: PathBuf,
        decoded: &DecodedImage,
        frame_index: usize,
    ) {
        let Some(frame) = decoded
            .frames
            .get(frame_index)
            .or_else(|| decoded.frames.first())
        else {
            return;
        };

        // Fast path: if single-tile animated frame of same size is already uploaded, update in-place.
        if let Some(existing) = self.entries.get(&path)
            && existing.width == frame.width
                && existing.height == frame.height
                && existing.is_preview == decoded.is_preview
                && existing.tiles.len() == 1
            {
                let tile = &existing.tiles[0];
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &tile.texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    &frame.pixels,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(frame.width * 4),
                        rows_per_image: Some(frame.height),
                    },
                    wgpu::Extent3d {
                        width: frame.width,
                        height: frame.height,
                        depth_or_array_layers: 1,
                    },
                );
                let mip_count = calc_mip_count(frame.width, frame.height);
                let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("anim-mip-encoder"),
                });
                mipmap_gen.generate(device, &mut encoder, &tile.texture, mip_count);
                queue.submit(Some(encoder.finish()));
                self.touch(&path);
                return;
            }

        // Remove stale or preview entry first so VRAM drops cleanly.
        self.remove(&path);

        let max_dim = device.limits().max_texture_dimension_2d.min(8192);
        let mut tiles = Vec::new();
        let mut vram_bytes = 0usize;

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("upload-mip-encoder"),
        });

        let mut y = 0u32;
        while y < frame.height {
            let tile_h = (frame.height - y).min(max_dim);
            let mut x = 0u32;
            while x < frame.width {
                let tile_w = (frame.width - x).min(max_dim);
                let mip_count = calc_mip_count(tile_w, tile_h);

                let texture = device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("l1-image-tile"),
                    size: wgpu::Extent3d {
                        width: tile_w,
                        height: tile_h,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: mip_count,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8UnormSrgb,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING
                        | wgpu::TextureUsages::COPY_DST
                        | wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                });

                let tile_pixels = if x == 0 && y == 0 && tile_w == frame.width && tile_h == frame.height {
                    None
                } else {
                    Some(extract_tile_rgba(
                        &frame.pixels,
                        frame.width,
                        x,
                        y,
                        tile_w,
                        tile_h,
                    ))
                };
                let slice: &[u8] = match &tile_pixels {
                    Some(buf) => buf.as_slice(),
                    None => frame.pixels.as_slice(),
                };

                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    slice,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(tile_w * 4),
                        rows_per_image: Some(tile_h),
                    },
                    wgpu::Extent3d {
                        width: tile_w,
                        height: tile_h,
                        depth_or_array_layers: 1,
                    },
                );

                mipmap_gen.generate(device, &mut encoder, &texture, mip_count);

                let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
                let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("l1-tile-bg"),
                    layout: image_bgl,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(&view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(linear_sampler),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::Sampler(nearest_sampler),
                        },
                    ],
                });

                // Account for ~1.33x mipmap chain overhead.
                vram_bytes = vram_bytes.saturating_add((tile_w as usize * tile_h as usize * 4 * 4) / 3);
                tiles.push(GpuTile {
                    origin_x: x,
                    origin_y: y,
                    width: tile_w,
                    height: tile_h,
                    texture,
                    view,
                    bind_group,
                });

                x += tile_w;
            }
            y += tile_h;
        }

        queue.submit(Some(encoder.finish()));

        self.total_vram_bytes = self.total_vram_bytes.saturating_add(vram_bytes);
        self.entries.insert(
            path.clone(),
            GpuImageEntry {
                width: frame.width,
                height: frame.height,
                is_preview: decoded.is_preview,
                vram_bytes,
                tiles,
            },
        );
        self.order.push_back(path.clone());
        self.evict_excess(&path);
    }

    fn touch(&mut self, path: &Path) {
        if let Some(pos) = self.order.iter().position(|p| p == path)
            && let Some(key) = self.order.remove(pos) {
                self.order.push_back(key);
            }
    }

    fn evict_excess(&mut self, protected: &Path) {
        while (self.entries.len() > self.max_entries
            || (self.total_vram_bytes > self.max_vram_bytes && self.entries.len() > 1))
            && !self.order.is_empty()
        {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            if oldest == protected {
                self.order.push_back(oldest);
                if self.entries.len() <= 1 {
                    break;
                }
                continue;
            }
            if let Some(removed) = self.entries.remove(&oldest) {
                self.total_vram_bytes = self.total_vram_bytes.saturating_sub(removed.vram_bytes);
            }
        }
    }
}

fn calc_mip_count(width: u32, height: u32) -> u32 {
    let max_dim = width.max(height).max(1);
    (32 - max_dim.leading_zeros()).min(10)
}

fn extract_tile_rgba(
    src: &[u8],
    src_w: u32,
    ox: u32,
    oy: u32,
    tw: u32,
    th: u32,
) -> Vec<u8> {
    let mut out = vec![0u8; (tw as usize) * (th as usize) * 4];
    let src_stride = (src_w as usize) * 4;
    let dst_stride = (tw as usize) * 4;
    for row in 0..th as usize {
        let src_start = ((oy as usize + row) * src_stride) + (ox as usize) * 4;
        let dst_start = row * dst_stride;
        out[dst_start..dst_start + dst_stride]
            .copy_from_slice(&src[src_start..src_start + dst_stride]);
    }
    out
}
