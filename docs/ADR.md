# Architecture Decision Records (ADR) — Image-Viewer

## ADR-001: Four-Crate Workspace Separation (`viewer-core`, `viewer-render`, `viewer-win32`, `viewer-app`)
- **Decision:** Separate image decoding/caching/color/EXIF (`viewer-core`), GPU `wgpu` rendering (`viewer-render`), Windows OS integration (`viewer-win32`), and UI/event loop (`viewer-app`).
- **Rationale:** `viewer-core` compiles and runs unit tests completely headlessly without touching GPU drivers or Win32 handles. `viewer-render` owns all WGSL pipelines and explicit `wgpu::Texture::destroy()` lifecycle without depending on `egui`.
- **Trade-off:** Slightly more boilerplate across crate boundaries, in exchange for deterministic testing, parallel compilation, and clean separation of concerns.

## ADR-002: Native `winit` + Custom `wgpu` DX12/Vulkan Renderer + `egui-wgpu` Neo Glass HUD
- **Decision:** Use `winit` (with `raw-window-handle` for native HWND access) driving our own `wgpu` render pipelines (Ambient Backdrop + Nearest/Bilinear/Separable Bicubic & Lanczos3 Image Resampling + GPU Mipmap Blitter), preferring **DirectX 12** first on Windows (with Vulkan fallback), `PresentMode::Mailbox`, `desired_maximum_frame_latency = 1`, and a demand-driven `ControlFlow::Wait` / `WaitUntil` event loop.
- **Rationale:** Native DX12 Flip-Model (`DXGI_SWAP_EFFECT_FLIP_DISCARD`) avoids Windows 10/11 NVIDIA Vulkan-DWM window-drag stalls and overlay hooks while delivering full monitor refresh rate responsiveness and ~0% idle CPU/GPU.
- **Trade-off:** Requires managing `egui-winit` / `egui-wgpu` wiring explicitly instead of `eframe`, in exchange for direct HWND DWM control and zero-copy GPU image rendering.

## ADR-003: Windows DWM Theming (Windows 10 & 11 Clean Border Policy)
- **Decision:** Apply official `DWMWA_USE_IMMERSIVE_DARK_MODE`, `DWMWA_WINDOW_CORNER_PREFERENCE`, `DWMWA_BORDER_COLOR`, `DWMWA_CAPTION_COLOR`, and `DWMWA_SYSTEMBACKDROP_TYPE` via `windows-sys`. Deliberately omit the undocumented Windows 10 `SetWindowCompositionAttribute` (`ACCENT_ENABLE_ACRYLICBLURBEHIND`) hack on decorated windows.
- **Rationale:** On Windows 10 decorated windows, `SetWindowCompositionAttribute` paints over the invisible 7px `SM_CXSIZEFRAME` resize margins outside the visible 1px window border and degrades window dragging. Official DWM attributes keep borders razor-clean on Windows 10 and enable native Mica/Acrylic + rounded corners on Windows 11.
- **Trade-off:** Windows 10 relies on our GPU Neo Glass ambient backdrop shader rather than OS acrylic behind the opaque client area, guaranteeing zero border artifacts and 100% smooth dragging.

## ADR-004: Multi-Tier Caching (L1 GPU / L2 RAM / L3 Thumbnail) + Generation Cancellation
- **Decision:**
  - **L1 (GPU VRAM):** 5-slot / 512 MB VRAM-budgeted texture cache holding `current`, `prev`, `next` + GPU mipmap chains, calling `Texture::destroy()` explicitly on eviction.
  - **L2 (Decoded RAM):** Byte-budgeted `LruByteCache` (default 512 MB, configurable 128–2048 MB).
  - **L3 (Thumbnails):** Byte-budgeted `LruByteCache` (default 64 MB) derived off-thread via zero-clone parallel area downsampling (`rayon`), paired with a 256-slot bounded `egui` texture cache.
  - **Cancellation:** Monotonic `AtomicU64` generation counter checked across decode stages so rapid `←/→` scrubbing never stalls on stale files.
- **Trade-off:** Oversized single images (> L2 budget) are temporarily kept as the sole entry so 100 MP images still open cleanly without thrashing.

## ADR-005: Image Formats & Optional AVIF Feature Flag
- **Decision:** Default build supports PNG, JPEG, WebP (static & animated), GIF (animated), BMP, TIFF, ICO, and SVG (via pure-Rust `resvg`). AVIF is exposed behind `--features avif` (`image/avif` pure-Rust `rav1d`).
- **Rationale:** Keeps default compile time fast and binary compact while letting users opt into AVIF with a single Cargo flag (`cargo build --release --features avif`) without requiring native C/C++ `libheif` SDKs on Windows.

## ADR-006: Color Management via Pure-Rust `qcms`
- **Decision:** Extract embedded ICC profiles from decoders and apply perceptual `ICC -> sRGB` conversion via `qcms` (Firefox's pure-Rust CMS) prior to uploading to `Rgba8UnormSrgb` GPU textures.
- **Rationale:** Zero C build dependencies on Windows/ARM64, accurate Display P3 and Adobe RGB rendering without washed-out or oversaturated colors.
