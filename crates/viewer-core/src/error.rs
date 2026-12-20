use std::path::PathBuf;
use thiserror::Error;

/// Domain errors produced by `viewer-core`.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("I/O error on '{path}': {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Image decoding failed for '{path}': {message}")]
    Decode { path: PathBuf, message: String },

    #[error("Unsupported image format for '{path}'")]
    UnsupportedFormat { path: PathBuf },

    #[error("SVG rasterization failed for '{path}': {message}")]
    Svg { path: PathBuf, message: String },

    #[error("Image dimensions {width}x{height} are invalid or exceed safety limit")]
    InvalidDimensions { width: u32, height: u32 },

    #[error("Export failed for '{path}': {message}")]
    Export { path: PathBuf, message: String },

    #[error("Settings persistence error: {0}")]
    Settings(String),

    #[error("Task cancelled because navigation moved to a newer item")]
    Cancelled,
}

pub type CoreResult<T> = Result<T, CoreError>;
