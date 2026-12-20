<p align="center">
  <img src="crates/viewer-app/assets/logo.svg" alt="Image-Viewer Logo" width="112" height="112" />
</p>

<h1 align="center">Image-Viewer</h1>

<p align="center">
  <strong>Fast, minimalistic native Windows 10/11 Image Viewer written in Rust with DirectX 12 / Vulkan GPU rendering and Neo Glass UI.</strong>
</p>

<p align="center">
  <a href="https://github.com/baton-spb/Image-Viewer/releases"><img src="https://img.shields.io/github/v/release/baton-spb/Image-Viewer?style=flat-square&color=318E97" alt="Latest Release" /></a>
  <a href="https://github.com/baton-spb/Image-Viewer/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/baton-spb/Image-Viewer/ci.yml?style=flat-square&label=CI" alt="CI Status" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="MIT License" /></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078D6?style=flat-square" alt="Windows 10 / 11" />
</p>

---

## Highlights

- **Native GPU Performance (`wgpu` / DirectX 12 -> Vulkan):**
  - Native DX12 Flip-Model (`Mailbox` triple-buffered, 1-frame latency) for silky-smooth window dragging and full monitor refresh rate (60–240+ Hz) panning and zooming.
  - Demand-driven event loop drops idle CPU and GPU usage to ~0% when viewing static images.
  - Custom WGSL resampling shaders: **Pixel (Nearest)**, **Fast (Bilinear)**, **Smooth (Catmull-Rom Bicubic)**, and **Sharp (Separable Lanczos3)** with automatic GPU mipmaps and tiled uploads for ultra-high-resolution files.
- **Instant Multi-Threaded Pipeline:**
  - Zero UI-thread blocking: folder scanning, decoding, progressive previews (>12 MP), EXIF rotation, ICC-to-sRGB color conversion (`qcms`), and thumbnail generation all run in parallel on a `rayon` worker pool with instant cancellation on fast `←/→` scrubbing.
  - Three-tier cache architecture: **L1** VRAM-budgeted GPU textures, **L2** byte-budgeted decoded RAM cache, and **L3** async filmstrip thumbnails.
- **Minimalistic Neo Glass UI:**
  - **Dark Glass**, **Light Frosted**, and **Auto (Windows System Theme)** themes with smooth auto-hiding HUD and Reduced Motion respect.
  - **5 built-in languages** (Auto-detect, Русский, English, Deutsch, Español, Français).
  - **Transparent PNG / SVG / WebP Studio:** clean floating canvas by default (no harsh checkerboard), plus one-click bottom-left backdrop swatches (Clean, Subtle Grid, Light, Dark, Neutral Gray) and optional thin canvas outline (`T`).
  - **Interactive On-Canvas Crop Tool (`E`):** drag corners/edges or draw directly with the mouse, lock aspect ratios (`Free`, `1:1`, `4:3`, `16:9`, `3:2`), copy cropped selection to clipboard, or save a non-destructive copy (`PNG / JPG / WebP`).
  - **Inspector & Live Histogram (`I`):** file metadata, EXIF (camera, lens, ISO, shutter, aperture), color profile, and RGB / Luminance histogram.
- **Native Windows Integration:**
  - CLI file/folder opening and drag-and-drop.
  - Safe Recycle Bin deletion (`SHFileOperationW`), Reveal in Explorer, Rename (`F2`), and Clipboard image/path copy.
  - Per-user Windows **Open with** registration (no Administrator rights required).

## Supported Formats

`PNG` · `JPEG` · `WebP` (static & animated) · `GIF` (animated) · `SVG` (vector rasterization) · `BMP` · `TIFF` · `ICO` · `AVIF` (optional `--features avif`)

## Download

Download the latest build for your platform from [**GitHub Releases**](https://github.com/baton-spb/Image-Viewer/releases):

| Platform | Available Packages |
| :--- | :--- |
| **Windows (x64)** | Installer (`setup.exe`) · Enterprise MSI (`.msi`) · Portable Archive (`portable.zip`) · Standalone `.exe` |
| **macOS (Apple Silicon & Intel)** | Native Disk Image (`.dmg`) · Portable Archive (`portable.tar.gz`) |
| **Linux (x64)** | Debian/Ubuntu Package (`.deb`) · Portable `.AppImage` · Portable Archive (`portable.tar.gz`) |

All release files include verified `SHA256SUMS.txt` checksums.

## Keyboard Shortcuts

| Keys | Action |
| :--- | :--- |
| `←` / `→` | Previous / next image in folder |
| `Home` / `End` / `R` | First / last / random image |
| `Wheel` / `+` / `-` | Smooth zoom toward cursor (configurable sensitivity) |
| `0` / `Double-Click` | Fit to window |
| `1` / `2` | Actual pixels (`1:1`) / Fill viewport |
| `[` / `]` | Rotate 90° CCW / CW (non-destructive) |
| `H` / `V` | Flip horizontal / vertical |
| `E` | Interactive on-canvas crop & export |
| `T` | Cycle transparent PNG/SVG backdrop |
| `I` / `B` | Toggle Inspector & Histogram / Filmstrip |
| `Ctrl+C` / `Ctrl+Shift+C` | Copy image / copy full path |
| `Ctrl+E` / `F2` / `Del` | Reveal in Explorer / Rename / Move to Recycle Bin |
| `S` / `,` | Open Settings |
| `F` / `F11` | Fullscreen mode |
| `Space` | Play / pause GIF or WebP animation |
| `?` / `F1` | Show shortcuts overlay |

## Windows File Associations

Register `Image-Viewer` in Windows **Open with** (per-user `HKCU`, no admin rights needed) either directly inside **Settings** or from the terminal:

```powershell
# Register per-user Open-With associations:
.\Image-Viewer.exe --register-assoc

# Remove associations:
.\Image-Viewer.exe --unregister-assoc

# Export a portable .reg file:
.\Image-Viewer.exe --print-reg-script > image-viewer-assoc.reg
```

## Build from Source

Requires [Rust](https://rustup.rs/) (edition 2024 / stable toolchain) on Windows 10 or 11.

```powershell
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release

# Optional AVIF format support:
cargo build --release --features avif
```

## Architecture

```text
app/
├── crates/
│   ├── viewer-core/    # Headless engine: zero-alloc scanner, decoders, EXIF, ICC (qcms), L2/L3 LRU caches, rayon scheduler, export, TOML settings
│   ├── viewer-render/  # Pure wgpu renderer: DX12/Vulkan, WGSL ambient & resampling shaders, mipmaps, tiled upload, VRAM-bounded L1 cache
│   ├── viewer-win32/   # Native Windows APIs: DWM theming, Recycle Bin, Explorer reveal, Clipboard, locale/theme detection, HKCU associations
│   └── viewer-app/     # winit + egui-wgpu shell: Neo Glass HUD, interactive crop, transparency switcher, inspector, filmstrip, 5-lang i18n
└── docs/
    └── ADR.md          # Architecture Decision Records
```

## License

Released under the [MIT License](LICENSE).
