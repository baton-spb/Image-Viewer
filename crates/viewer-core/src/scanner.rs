use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Sorting mode for folder gallery & navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SortOrder {
    #[default]
    NameAsc,
    NameDesc,
    ModifiedDesc,
    SizeDesc,
}

/// Supported image formats recognized by the scanner and decoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImageFormatKind {
    Png,
    Jpeg,
    WebP,
    Gif,
    Bmp,
    Tiff,
    Ico,
    Svg,
    Tga,
    Hdr,
    Pnm,
    Raw,
    Avif,
    Heif,
}

impl ImageFormatKind {
    /// Detect format from file extension (case-insensitive, zero heap allocations).
    pub fn from_extension(ext: &str) -> Option<Self> {
        if ext.eq_ignore_ascii_case("png") {
            Some(Self::Png)
        } else if ext.eq_ignore_ascii_case("jpg")
            || ext.eq_ignore_ascii_case("jpeg")
            || ext.eq_ignore_ascii_case("jpe")
            || ext.eq_ignore_ascii_case("jfif")
        {
            Some(Self::Jpeg)
        } else if ext.eq_ignore_ascii_case("webp") {
            Some(Self::WebP)
        } else if ext.eq_ignore_ascii_case("gif") {
            Some(Self::Gif)
        } else if ext.eq_ignore_ascii_case("bmp") || ext.eq_ignore_ascii_case("dib") {
            Some(Self::Bmp)
        } else if ext.eq_ignore_ascii_case("tif") || ext.eq_ignore_ascii_case("tiff") {
            Some(Self::Tiff)
        } else if ext.eq_ignore_ascii_case("ico") || ext.eq_ignore_ascii_case("cur") {
            Some(Self::Ico)
        } else if ext.eq_ignore_ascii_case("svg") || ext.eq_ignore_ascii_case("svgz") {
            Some(Self::Svg)
        } else if ext.eq_ignore_ascii_case("tga") {
            Some(Self::Tga)
        } else if ext.eq_ignore_ascii_case("hdr") {
            Some(Self::Hdr)
        } else if ext.eq_ignore_ascii_case("ppm")
            || ext.eq_ignore_ascii_case("pgm")
            || ext.eq_ignore_ascii_case("pbm")
            || ext.eq_ignore_ascii_case("pnm")
        {
            Some(Self::Pnm)
        } else if ext.eq_ignore_ascii_case("dng")
            || ext.eq_ignore_ascii_case("cr2")
            || ext.eq_ignore_ascii_case("nef")
            || ext.eq_ignore_ascii_case("arw")
            || ext.eq_ignore_ascii_case("raf")
            || ext.eq_ignore_ascii_case("orf")
            || ext.eq_ignore_ascii_case("rw2")
            || ext.eq_ignore_ascii_case("pef")
        {
            Some(Self::Raw)
        } else if ext.eq_ignore_ascii_case("avif") {
            Some(Self::Avif)
        } else if ext.eq_ignore_ascii_case("heif") || ext.eq_ignore_ascii_case("heic") {
            Some(Self::Heif)
        } else {
            None
        }
    }

    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?;
        Self::from_extension(ext)
    }

    pub fn display_badge(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpeg => "JPEG",
            Self::WebP => "WebP",
            Self::Gif => "GIF",
            Self::Bmp => "BMP",
            Self::Tiff => "TIFF",
            Self::Ico => "ICO",
            Self::Svg => "SVG",
            Self::Tga => "TGA",
            Self::Hdr => "HDR",
            Self::Pnm => "PNM",
            Self::Raw => "RAW",
            Self::Avif => "AVIF",
            Self::Heif => "HEIF",
        }
    }

    /// Whether decoding (full or embedded camera preview) is compiled into the current build.
    pub fn is_supported_in_build(self) -> bool {
        match self {
            Self::Png
            | Self::Jpeg
            | Self::WebP
            | Self::Gif
            | Self::Bmp
            | Self::Tiff
            | Self::Ico
            | Self::Svg
            | Self::Tga
            | Self::Hdr
            | Self::Pnm
            | Self::Raw => true,
            Self::Avif => cfg!(feature = "avif"),
            Self::Heif => false,
        }
    }
}

/// Lightweight entry in a scanned folder (never loads pixel data).
#[derive(Debug, Clone)]
pub struct ImageEntry {
    pub path: PathBuf,
    pub file_name: String,
    pub format: ImageFormatKind,
    pub file_size: u64,
    pub modified_unix_secs: Option<u64>,
    /// Optional synthetic sample index when running in built-in sample gallery mode.
    pub sample_id: Option<usize>,
}

impl ImageEntry {
    /// Returns `true` when this entry was pasted directly from the system clipboard in memory.
    pub fn is_clipboard(&self) -> bool {
        self.path
            .to_str()
            .is_some_and(|s| s.starts_with("clipboard://"))
    }
}

/// Sorts folder entries in-place according to `order`.
pub fn sort_entries(entries: &mut [ImageEntry], order: SortOrder) {
    match order {
        SortOrder::NameAsc => {
            entries.sort_unstable_by(|a, b| natural_cmp(&a.file_name, &b.file_name));
        }
        SortOrder::NameDesc => {
            entries.sort_unstable_by(|a, b| natural_cmp(&b.file_name, &a.file_name));
        }
        SortOrder::ModifiedDesc => {
            entries.sort_unstable_by(|a, b| {
                b.modified_unix_secs
                    .unwrap_or(0)
                    .cmp(&a.modified_unix_secs.unwrap_or(0))
                    .then_with(|| natural_cmp(&a.file_name, &b.file_name))
            });
        }
        SortOrder::SizeDesc => {
            entries.sort_unstable_by(|a, b| {
                b.file_size
                    .cmp(&a.file_size)
                    .then_with(|| natural_cmp(&a.file_name, &b.file_name))
            });
        }
    }
}

/// Result of scanning a folder or single file target.
#[derive(Debug, Clone)]
pub struct FolderScan {
    pub folder: PathBuf,
    pub entries: Vec<ImageEntry>,
    pub initial_index: usize,
}

/// Scans the folder containing `target` (or `target` itself if it is a directory)
/// using natural Windows-Explorer-like alphanumeric ordering.
pub fn scan_target(target: &Path) -> FolderScan {
    let canonical_target = fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
    let (folder, requested_file) = if canonical_target.is_dir() {
        (canonical_target, None)
    } else {
        let parent = canonical_target
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        (parent, Some(canonical_target))
    };

    let mut entries = Vec::new();
    if let Ok(read_dir) = fs::read_dir(&folder) {
        for dir_entry in read_dir.flatten() {
            let file_name_os = dir_entry.file_name();
            let path = dir_entry.path();
            // Fast path: check supported extension BEFORE calling `metadata()` syscall!
            let Some(format) = ImageFormatKind::from_path(&path) else {
                continue;
            };
            if !format.is_supported_in_build() {
                continue;
            }
            let Ok(meta) = dir_entry.metadata() else {
                continue;
            };
            if !meta.is_file() {
                continue;
            }
            let file_name = file_name_os.to_string_lossy().into_owned();
            let modified_unix_secs = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs());
            entries.push(ImageEntry {
                path,
                file_name,
                format,
                file_size: meta.len(),
                modified_unix_secs,
                sample_id: None,
            });
        }
    }

    entries.sort_unstable_by(|a, b| natural_cmp(&a.file_name, &b.file_name));

    // O(N) pure in-memory filename match (zero per-file `fs::canonicalize` syscalls!)
    let requested_name = requested_file
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy());
    let initial_index = requested_name
        .as_deref()
        .and_then(|req_name| {
            entries
                .iter()
                .position(|entry| entry.file_name.eq_ignore_ascii_case(req_name))
        })
        .unwrap_or(0);

    FolderScan {
        folder,
        entries,
        initial_index,
    }
}

/// Zero-allocation natural case-insensitive alphanumeric comparison (matches Windows Explorer
/// sorting, e.g. `photo_2.jpg` < `photo_10.jpg`) without any heap allocations during sorting.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let mut i = 0usize;
    let mut j = 0usize;

    while i < ab.len() && j < bb.len() {
        let ca = ab[i];
        let cb = bb[j];

        if ca.is_ascii_digit() && cb.is_ascii_digit() {
            let a_start = i;
            while i < ab.len() && ab[i].is_ascii_digit() {
                i += 1;
            }
            let b_start = j;
            while j < bb.len() && bb[j].is_ascii_digit() {
                j += 1;
            }

            let a_run = &ab[a_start..i];
            let b_run = &bb[b_start..j];

            let a_trim_idx = a_run
                .iter()
                .position(|&c| c != b'0')
                .unwrap_or(a_run.len());
            let b_trim_idx = b_run
                .iter()
                .position(|&c| c != b'0')
                .unwrap_or(b_run.len());
            let a_sig = &a_run[a_trim_idx..];
            let b_sig = &b_run[b_trim_idx..];

            let ord = a_sig
                .len()
                .cmp(&b_sig.len())
                .then_with(|| a_sig.cmp(b_sig))
                .then_with(|| a_run.len().cmp(&b_run.len()));
            if ord != Ordering::Equal {
                return ord;
            }
        } else if ca.is_ascii() && cb.is_ascii() {
            let ord = ca.to_ascii_lowercase().cmp(&cb.to_ascii_lowercase());
            if ord != Ordering::Equal {
                return ord;
            }
            i += 1;
            j += 1;
        } else {
            // Non-ASCII UTF-8 char fallback (still zero allocation)
            let Some(ac) = a[i..].chars().next() else {
                break;
            };
            let Some(bc) = b[j..].chars().next() else {
                break;
            };
            let ord = ac.to_lowercase().cmp(bc.to_lowercase());
            if ord != Ordering::Equal {
                return ord;
            }
            i += ac.len_utf8();
            j += bc.len_utf8();
        }
    }

    (ab.len() - i).cmp(&(bb.len() - j)).then_with(|| a.cmp(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_sorting_orders_numbers_humanly() {
        let mut names = vec!["img10.png", "img2.png", "img1.png", "IMG20.png", "img02.png"];
        names.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(
            names,
            vec!["img1.png", "img2.png", "img02.png", "img10.png", "IMG20.png"]
        );
    }

    #[test]
    fn extension_detection_covers_required_formats() {
        assert_eq!(ImageFormatKind::from_extension("PNG"), Some(ImageFormatKind::Png));
        assert_eq!(ImageFormatKind::from_extension("jpg"), Some(ImageFormatKind::Jpeg));
        assert_eq!(ImageFormatKind::from_extension("webp"), Some(ImageFormatKind::WebP));
        assert_eq!(ImageFormatKind::from_extension("gif"), Some(ImageFormatKind::Gif));
        assert_eq!(ImageFormatKind::from_extension("bmp"), Some(ImageFormatKind::Bmp));
        assert_eq!(ImageFormatKind::from_extension("tiff"), Some(ImageFormatKind::Tiff));
        assert_eq!(ImageFormatKind::from_extension("ico"), Some(ImageFormatKind::Ico));
        assert_eq!(ImageFormatKind::from_extension("svg"), Some(ImageFormatKind::Svg));
        assert_eq!(ImageFormatKind::from_extension("tga"), Some(ImageFormatKind::Tga));
        assert_eq!(ImageFormatKind::from_extension("hdr"), Some(ImageFormatKind::Hdr));
        assert_eq!(ImageFormatKind::from_extension("ppm"), Some(ImageFormatKind::Pnm));
        assert_eq!(ImageFormatKind::from_extension("DNG"), Some(ImageFormatKind::Raw));
        assert_eq!(ImageFormatKind::from_extension("cr2"), Some(ImageFormatKind::Raw));
        assert_eq!(ImageFormatKind::from_extension("nef"), Some(ImageFormatKind::Raw));
        assert_eq!(ImageFormatKind::from_extension("arw"), Some(ImageFormatKind::Raw));
        assert_eq!(ImageFormatKind::from_extension("txt"), None);
    }

    #[test]
    fn sort_entries_orders_by_name_date_and_size() {
        let mut entries = vec![
            ImageEntry {
                path: PathBuf::from("b.png"),
                file_name: "b.png".to_owned(),
                format: ImageFormatKind::Png,
                file_size: 100,
                modified_unix_secs: Some(300),
                sample_id: None,
            },
            ImageEntry {
                path: PathBuf::from("a.png"),
                file_name: "a.png".to_owned(),
                format: ImageFormatKind::Png,
                file_size: 900,
                modified_unix_secs: Some(100),
                sample_id: None,
            },
            ImageEntry {
                path: PathBuf::from("c.png"),
                file_name: "c.png".to_owned(),
                format: ImageFormatKind::Png,
                file_size: 500,
                modified_unix_secs: Some(200),
                sample_id: None,
            },
        ];
        sort_entries(&mut entries, SortOrder::NameAsc);
        assert_eq!(entries[0].file_name, "a.png");
        sort_entries(&mut entries, SortOrder::NameDesc);
        assert_eq!(entries[0].file_name, "c.png");
        sort_entries(&mut entries, SortOrder::ModifiedDesc);
        assert_eq!(entries[0].file_name, "b.png");
        sort_entries(&mut entries, SortOrder::SizeDesc);
        assert_eq!(entries[0].file_name, "a.png");
    }
}
