//! Core image decoding, caching, EXIF/ICC color management, and task scheduling engine.
//!
//! Intentionally has zero dependencies on any UI, windowing, or GPU crate so it can be
//! tested, profiled, and reused headlessly.

pub mod cache;
pub mod color;
pub mod decoder;
pub mod error;
pub mod exif;
pub mod export;
pub mod samples;
pub mod scanner;
pub mod scheduler;
pub mod settings;

pub use cache::{CacheStats, LruByteCache};
pub use color::ColorProfileInfo;
pub use decoder::{
    AmbientPalette, DecodedFrame, DecodedImage, HistogramData, ThumbnailImage,
    build_branded_icon_rgba, encode_svg_to_ico, rasterize_svg_icon_rgba,
};
pub use error::{CoreError, CoreResult};
pub use exif::{ExifMetadata, ExifOrientation};
pub use export::{
    CropRectNorm, ExportFormat, TransformSpec, export_transformed_copy, extract_transformed_rgba,
    suggest_export_path,
};
pub use samples::sample_entries;
pub use scanner::{FolderScan, ImageEntry, ImageFormatKind, natural_cmp, scan_target};
pub use scheduler::{CoreEvent, DecodePriority, ImageEngine};
pub use settings::{
    AppSettings, Language, SamplingFilter, ThemeMode, TransparencyBackdrop, WheelBehavior,
};
