//! Core image decoding, caching, EXIF/ICC color management, and task scheduling engine.
//!
//! Intentionally has zero dependencies on any UI, windowing, or GPU crate so it can be
//! tested, profiled, and reused headlessly.

pub mod annotations;
pub mod cache;
pub mod color;
pub mod decoder;
pub mod error;
pub mod exif;
pub mod export;
pub mod raw_preview;
pub mod samples;
pub mod scanner;
pub mod scheduler;
pub mod security;
pub mod settings;
pub mod updater;
pub mod watcher;

pub use annotations::{
    AnnotationItem, AnnotationTool, apply_privacy_pixelate, rasterize_annotations_rgba,
};
pub use cache::{CacheStats, LruByteCache};
pub use color::ColorProfileInfo;
pub use decoder::{
    AmbientPalette, DecodedFrame, DecodedImage, DominantColor, HistogramData, ThumbnailImage,
    build_branded_icon_rgba, decoded_image_from_rgba, encode_svg_to_ico, rasterize_svg_icon_rgba,
};
pub use error::{CoreError, CoreResult};
pub use exif::{ExifMetadata, ExifOrientation};
pub use export::{
    ColorGrade, CropRectNorm, ExportFormat, TransformSpec, encode_rgba_to_bytes, export_frame_png,
    export_transformed_copy, extract_transformed_rgba, resize_rgba_high_quality,
    save_rgba_to_file, suggest_export_path,
};
pub use samples::sample_entries;
pub use scanner::{
    FolderScan, ImageEntry, ImageFormatKind, SortOrder, natural_cmp, scan_target, sort_entries,
};
pub use scheduler::{CoreEvent, DecodePriority, ImageEngine};
pub use security::{sanitize_filename, validate_rgba_dimensions};
pub use settings::{
    AppSettings, InspectorConfig, Language, SamplingFilter, ThemeMode, TransparencyBackdrop,
    WheelBehavior,
};
pub use updater::{
    CURRENT_VERSION, GITHUB_LATEST_RELEASE_URL, GITHUB_REPO, ReleaseInfo, SemVer,
    apply_in_place_binary_update, cleanup_previous_update_backup, parse_github_release_json,
    parse_sha256_for_asset, staging_path_for, verify_file_sha256,
};
pub use watcher::FolderWatcher;
