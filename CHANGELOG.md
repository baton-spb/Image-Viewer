# Changelog

All notable changes to **Image-Viewer** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.2] - 2026-12-20

### Added & Improved
- **Redesigned & Expanded Inspector (`I`):**
  - Reorganized into clean, minimalistic Neo Glass section cards with a fixed header and format badge.
  - Added explicit **Engine** row (`wgpu · DirectX 12` / `Vulkan` / `Metal`) alongside full GPU tooltip, scaling mode, and VRAM/RAM cache usage.
  - Added interactive **Dominant Color Palette** swatches (click any swatch to copy its `#HEX` color code), average brightness percentage, aspect ratio, color depth/bit depth, transparency indicator, file name & parent folder, last modified timestamp, animation frame stats, EXIF orientation, and EXIF software metadata.
- **Zero-Warning CI/Release Workflows:**
  - Replaced deprecated Node.js 20 release action with native `gh release` CLI.
  - Aligned Linux AppImage AppStream metadata path (`io.github.baton_spb.ImageViewer.appdata.xml`) cleanly.

## [1.0.1] - 2026-12-20

### Fixed
- Embedded multi-resolution Windows `.ico` (16–256 px, rasterized from the vector SVG logo) and PE VersionInfo directly into `Image-Viewer.exe`, Inno Setup installer, and WiX MSI installer so Explorer, desktop shortcuts, Start Menu, and Add/Remove Programs display the custom app icon.
- Eliminated the white/black startup screen flash on Windows by replacing the default Win32 white window brush with a matching Neo Glass tone and keeping the window hidden until the initial GPU frame is rendered and presented.

## [1.0.0] - 2026-12-20

### Added
- **Native Windows GPU Renderer (`wgpu` / DirectX 12 with Vulkan fallback):**
  - Triple-buffered `Mailbox` low-latency presentation (`desired_maximum_frame_latency = 1`) for smooth window dragging and full monitor refresh rate interaction.
  - WGSL resampling filters: Pixel (Nearest), Fast (Bilinear), Smooth (Catmull-Rom Bicubic), and Sharp (Separable Lanczos3) with automatic GPU mipmaps and tiled uploads.
  - Demand-driven event loop with microsecond worker wakeups and ~0% idle CPU/GPU usage.
- **High-Speed Multi-Threaded Core (`viewer-core`):**
  - Zero-allocation natural folder scanner and multi-format decoder (`PNG`, `JPEG`, `WebP`, animated `GIF`/`WebP`, `SVG`, `BMP`, `TIFF`, `ICO`, optional `AVIF`).
  - Parallel EXIF orientation (`1..=8`), parallel ICC-to-sRGB color conversion (`qcms`), zero-clone parallel downsampling for progressive previews and thumbnails, and three-tier L1/L2/L3 caching with strict RAM/VRAM limits.
- **Minimalistic Neo Glass UI (`viewer-app`):**
  - Clean Welcome Home screen with vector SVG logo and adaptive Dark Glass / Light Frosted / Auto Windows themes.
  - 5-language localization: Auto, Русский, English, Deutsch, Español, Français.
  - Interactive on-canvas mouse Crop & Export tool (`E`) with aspect-ratio presets, live pixel readout, Copy Cropped, and Save As (`PNG`/`JPG`/`WebP`).
  - Transparent PNG/SVG/WebP backdrop studio: floating clean canvas default, quick bottom-left swatch bar (Clean, Subtle Grid, Light, Dark, Gray), configurable grid size, and subtle canvas outline toggle (`T`).
  - Toggleable Inspector with EXIF metadata and live RGB/Luminance histogram (`I`), smooth auto-hide filmstrip (`B`), Settings modal (`S`), and Hotkeys overlay (`?`/`F1`).
- **Windows Integration (`viewer-win32`):**
  - Drag-and-drop, CLI arguments, safe Recycle Bin deletion, Reveal in Explorer, Rename, Clipboard copy, and per-user HKCU file associations (`--register-assoc` / `--unregister-assoc` / `--print-reg-script`).
