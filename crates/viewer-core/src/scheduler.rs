use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crossbeam_channel::{Receiver, Sender, bounded};

use crate::cache::{CacheStats, LruByteCache};
use crate::decoder::{
    DecodedImage, ThumbnailImage, decode_image_file, decode_thumbnail_file, thumbnail_from_frame,
};
use crate::error::CoreError;
use crate::samples::{generate_sample_image, generate_sample_thumbnail};
use crate::scanner::ImageEntry;

/// Priority classification for decode jobs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodePriority {
    Active,
    Prefetch,
}

/// Completed work emitted by worker threads back to the UI thread (non-blocking poll).
#[derive(Debug)]
pub enum CoreEvent {
    ImagePreviewReady {
        index: usize,
        path: PathBuf,
        generation: u64,
        image: Arc<DecodedImage>,
    },
    ImageReady {
        index: usize,
        path: PathBuf,
        generation: u64,
        priority: DecodePriority,
        image: Arc<DecodedImage>,
    },
    ImageFailed {
        index: usize,
        path: PathBuf,
        generation: u64,
        message: String,
    },
    ThumbnailReady {
        index: usize,
        path: PathBuf,
        thumb: Arc<ThumbnailImage>,
    },
}

/// Asynchronous multi-threaded image scheduler combining:
/// - `rayon` worker pool (never blocks UI/render loop)
/// - Bounded channels for backpressure
/// - Atomic generation counters that cancel stale full-res & thumbnail tasks immediately
/// - L2 Decoded RAM cache and L3 Thumbnail cache
pub struct ImageEngine {
    pool: rayon::ThreadPool,
    event_tx: Sender<CoreEvent>,
    event_rx: Receiver<CoreEvent>,
    nav_generation: Arc<AtomicU64>,
    thumb_generation: Arc<AtomicU64>,
    l2_cache: LruByteCache<PathBuf, Arc<DecodedImage>>,
    l3_cache: LruByteCache<PathBuf, Arc<ThumbnailImage>>,
    inflight_images: HashSet<PathBuf>,
    inflight_thumbs: HashSet<PathBuf>,
    wake_ui: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl ImageEngine {
    pub fn new(ram_cache_limit_mb: usize, thumb_cache_limit_mb: usize) -> Self {
        let threads = std::thread::available_parallelism()
            .map(|n| n.get().saturating_sub(1).clamp(2, 8))
            .unwrap_or(4);

        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .thread_name(|idx| format!("viewer-worker-{idx}"))
            .build()
            .unwrap_or_else(|_| {
                rayon::ThreadPoolBuilder::new()
                    .build()
                    .expect("fallback rayon pool")
            });

        let (event_tx, event_rx) = bounded(128);

        Self {
            pool,
            event_tx,
            event_rx,
            nav_generation: Arc::new(AtomicU64::new(1)),
            thumb_generation: Arc::new(AtomicU64::new(1)),
            l2_cache: LruByteCache::new(ram_cache_limit_mb.saturating_mul(1024 * 1024)),
            l3_cache: LruByteCache::new(thumb_cache_limit_mb.saturating_mul(1024 * 1024)),
            inflight_images: HashSet::new(),
            inflight_thumbs: HashSet::new(),
            wake_ui: None,
        }
    }

    /// Installs a thread-safe wake callback invoked whenever a background decode or thumbnail
    /// finishes so an event-driven UI loop (`ControlFlow::Wait`) wakes in microseconds.
    pub fn set_wake_callback(&mut self, wake: Arc<dyn Fn() + Send + Sync>) {
        self.wake_ui = Some(wake);
    }

    pub fn update_cache_limits(&mut self, ram_mb: usize, thumb_mb: usize) {
        self.l2_cache
            .set_max_bytes(ram_mb.saturating_mul(1024 * 1024));
        self.l3_cache
            .set_max_bytes(thumb_mb.saturating_mul(1024 * 1024));
    }

    pub fn current_generation(&self) -> u64 {
        self.nav_generation.load(Ordering::Acquire)
    }

    pub fn l2_stats(&self) -> CacheStats {
        self.l2_cache.stats()
    }

    pub fn l3_stats(&self) -> CacheStats {
        self.l3_cache.stats()
    }

    pub fn get_cached_image(&mut self, path: &PathBuf) -> Option<Arc<DecodedImage>> {
        self.l2_cache.get(path).cloned()
    }

    pub fn get_cached_thumbnail(&mut self, path: &PathBuf) -> Option<Arc<ThumbnailImage>> {
        self.l3_cache.get(path).cloned()
    }

    pub fn invalidate_path(&mut self, path: &PathBuf) {
        self.l2_cache.remove(path);
        self.l3_cache.remove(path);
        self.inflight_images.remove(path);
        self.inflight_thumbs.remove(path);
    }

    pub fn clear_all_caches(&mut self) {
        self.nav_generation.fetch_add(1, Ordering::AcqRel);
        self.thumb_generation.fetch_add(1, Ordering::AcqRel);
        self.l2_cache.clear();
        self.l3_cache.clear();
        self.inflight_images.clear();
        self.inflight_thumbs.clear();
    }

    /// Requests decoding of a specific secondary entry (e.g. Split Compare image B) into L2/L1.
    pub fn request_prefetch_entry(&mut self, index: usize, entry: &ImageEntry) {
        if self.l2_cache.contains(&entry.path) || self.inflight_images.contains(&entry.path) {
            return;
        }
        let generation = self.current_generation();
        let wake = self.wake_ui.clone();
        self.spawn_decode(index, entry.clone(), generation, DecodePriority::Prefetch, wake);
    }

    /// Requests the active image for immediate display. Bumps the navigation generation so
    /// any stale full-res decode tasks from rapid `←/→` scrubbing cancel cleanly.
    /// Returns `Some(Arc<DecodedImage>)` synchronously on L2 cache hit.
    pub fn request_active(
        &mut self,
        index: usize,
        entry: &ImageEntry,
        wake_ui: Option<Arc<dyn Fn() + Send + Sync>>,
    ) -> Option<Arc<DecodedImage>> {
        let generation = self.nav_generation.fetch_add(1, Ordering::AcqRel) + 1;

        if let Some(hit) = self.l2_cache.get(&entry.path).cloned() {
            return Some(hit);
        }

        let wake = wake_ui.or_else(|| self.wake_ui.clone());
        self.spawn_decode(index, entry.clone(), generation, DecodePriority::Active, wake);
        None
    }

    /// Schedules predictive prefetch for neighboring entries (`next`, `prev`) into L2 cache.
    pub fn prefetch_neighbors(
        &mut self,
        entries: &[ImageEntry],
        active_index: usize,
        wake_ui: Option<Arc<dyn Fn() + Send + Sync>>,
    ) {
        if entries.len() <= 1 {
            return;
        }
        let generation = self.current_generation();
        let mut candidates = Vec::with_capacity(2);
        if active_index + 1 < entries.len() {
            candidates.push(active_index + 1);
        }
        if active_index > 0 {
            candidates.push(active_index - 1);
        }

        let wake = wake_ui.or_else(|| self.wake_ui.clone());
        for idx in candidates {
            let entry = &entries[idx];
            if self.l2_cache.contains(&entry.path) || self.inflight_images.contains(&entry.path) {
                continue;
            }
            self.spawn_decode(
                idx,
                entry.clone(),
                generation,
                DecodePriority::Prefetch,
                wake.clone(),
            );
        }
    }

    /// Requests thumbnails for the currently visible filmstrip viewport slice.
    pub fn request_visible_thumbnails(
        &mut self,
        entries: &[ImageEntry],
        visible_indices: &[usize],
        wake_ui: Option<Arc<dyn Fn() + Send + Sync>>,
    ) {
        let thumb_gen = self.thumb_generation.load(Ordering::Acquire);
        let wake_default = wake_ui.or_else(|| self.wake_ui.clone());

        for &idx in visible_indices {
            let Some(entry) = entries.get(idx) else {
                continue;
            };
            if self.l3_cache.contains(&entry.path) || self.inflight_thumbs.contains(&entry.path) {
                continue;
            }

            // Fast path: if full image is already in L2, derive thumbnail on worker pool
            // without disk I/O AND without blocking the UI thread.
            if let Some(decoded) = self.l2_cache.get(&entry.path).cloned() {
                self.inflight_thumbs.insert(entry.path.clone());
                let path = entry.path.clone();
                let tx = self.event_tx.clone();
                let wake = wake_default.clone();
                self.pool.spawn(move || {
                    if let Some(frame) = decoded.primary_frame()
                        && let Some(thumb) = thumbnail_from_frame(frame)
                    {
                        let _ = tx.try_send(CoreEvent::ThumbnailReady {
                            index: idx,
                            path,
                            thumb: Arc::new(thumb),
                        });
                        if let Some(w) = wake {
                            w();
                        }
                    }
                });
                continue;
            }

            self.inflight_thumbs.insert(entry.path.clone());
            let entry_owned = entry.clone();
            let tx = self.event_tx.clone();
            let gen_ref = self.thumb_generation.clone();
            let wake = wake_default.clone();

            self.pool.spawn(move || {
                let is_cancelled = || gen_ref.load(Ordering::Acquire) != thumb_gen;
                if is_cancelled() {
                    return;
                }
                let result = if let Some(sample_id) = entry_owned.sample_id {
                    Ok(generate_sample_thumbnail(sample_id))
                } else {
                    decode_thumbnail_file(&entry_owned.path, entry_owned.format, &is_cancelled)
                };
                if let Ok(thumb) = result {
                    let _ = tx.try_send(CoreEvent::ThumbnailReady {
                        index: idx,
                        path: entry_owned.path,
                        thumb: Arc::new(thumb),
                    });
                    if let Some(w) = wake {
                        w();
                    }
                }
            });
        }
    }

    /// Drains completed background events on the UI thread without blocking and updates L2/L3 caches.
    /// Zero pixel resizing occurs on the UI thread — thumbnails are derived on worker threads.
    pub fn poll_events(&mut self) -> Vec<CoreEvent> {
        let mut drained = Vec::new();
        while let Ok(ev) = self.event_rx.try_recv() {
            match &ev {
                CoreEvent::ImageReady { path, image, .. } => {
                    self.inflight_images.remove(path);
                    let bytes = image.total_bytes();
                    self.l2_cache.insert(path.clone(), Arc::clone(image), bytes);
                }
                CoreEvent::ImageFailed { path, .. } => {
                    self.inflight_images.remove(path);
                }
                CoreEvent::ThumbnailReady { path, thumb, .. } => {
                    self.inflight_thumbs.remove(path);
                    let bytes = thumb.byte_len();
                    self.l3_cache.insert(path.clone(), Arc::clone(thumb), bytes);
                }
                CoreEvent::ImagePreviewReady { .. } => {}
            }
            drained.push(ev);
        }
        drained
    }

    fn spawn_decode(
        &mut self,
        index: usize,
        entry: ImageEntry,
        generation: u64,
        priority: DecodePriority,
        wake_ui: Option<Arc<dyn Fn() + Send + Sync>>,
    ) {
        self.inflight_images.insert(entry.path.clone());
        let tx = self.event_tx.clone();
        let gen_ref = self.nav_generation.clone();

        self.pool.spawn(move || {
            let is_cancelled = || gen_ref.load(Ordering::Acquire) != generation;
            if is_cancelled() {
                return;
            }

            let decoded = if let Some(sample_id) = entry.sample_id {
                Ok(generate_sample_image(sample_id))
            } else {
                let preview_tx = tx.clone();
                let preview_path = entry.path.clone();
                let preview_wake = wake_ui.clone();
                let preview_cb = if priority == DecodePriority::Active {
                    Some(move |preview_img: DecodedImage| {
                        let _ = preview_tx.try_send(CoreEvent::ImagePreviewReady {
                            index,
                            path: preview_path.clone(),
                            generation,
                            image: Arc::new(preview_img),
                        });
                        if let Some(w) = &preview_wake {
                            w();
                        }
                    })
                } else {
                    None
                };
                decode_image_file(&entry.path, entry.format, &is_cancelled, preview_cb)
            };

            match decoded {
                Ok(image) => {
                    if !is_cancelled() || priority == DecodePriority::Prefetch {
                        let image_arc = Arc::new(image);
                        // Derive thumbnail right here on the worker thread so the UI thread
                        // NEVER allocates or resizes full-resolution image buffers.
                        let derived_thumb = image_arc
                            .primary_frame()
                            .and_then(thumbnail_from_frame)
                            .map(Arc::new);
                        let thumb_path = entry.path.clone();

                        let _ = tx.try_send(CoreEvent::ImageReady {
                            index,
                            path: entry.path,
                            generation,
                            priority,
                            image: image_arc,
                        });
                        if let Some(thumb) = derived_thumb {
                            let _ = tx.try_send(CoreEvent::ThumbnailReady {
                                index,
                                path: thumb_path,
                                thumb,
                            });
                        }
                        if let Some(w) = wake_ui {
                            w();
                        }
                    }
                }
                Err(CoreError::Cancelled) => {}
                Err(err) => {
                    let _ = tx.try_send(CoreEvent::ImageFailed {
                        index,
                        path: entry.path,
                        generation,
                        message: err.to_string(),
                    });
                    if let Some(w) = wake_ui {
                        w();
                    }
                }
            }
        });
    }
}
