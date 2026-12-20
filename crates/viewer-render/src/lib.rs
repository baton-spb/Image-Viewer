//! GPU rendering engine built directly on `wgpu`.
//!
//! Responsibilities:
//! - Ambient Neo Glass backdrop shader with palette adaptation and anti-banding grain
//! - High-precision image resampling shaders (Nearest, Bilinear, Bicubic Catmull-Rom, Lanczos3)
//! - GPU mipmap generation and multi-tile support for ultra-high-resolution images
//! - L1 GPU texture cache with explicit VRAM eviction
//! - Offscreen GPU readback for deterministic `--screenshot` verification

pub mod renderer;
pub mod texture_cache;

pub use renderer::{GpuRenderer, RenderError, SceneRenderParams};
pub use texture_cache::GpuTextureCache;
