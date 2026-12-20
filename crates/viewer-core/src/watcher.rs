//! Lightweight cross-platform folder watcher that detects externally added, deleted, or
//! modified image files in the currently browsed directory without leaking OS handles.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, unbounded};

use crate::scanner::ImageFormatKind;

pub struct FolderWatcher {
    stop: Arc<AtomicBool>,
    events_rx: Receiver<PathBuf>,
    handle: Option<JoinHandle<()>>,
    watched_folder: PathBuf,
}

impl FolderWatcher {
    /// Starts watching `folder` on a low-priority background thread, firing `on_change`
    /// whenever the set of supported image files or their sizes changes.
    pub fn start(
        folder: PathBuf,
        wake_cb: Option<Arc<dyn Fn() + Send + Sync>>,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);
        let (tx, rx): (Sender<PathBuf>, Receiver<PathBuf>) = unbounded();
        let dir_bg = folder.clone();

        let handle = thread::Builder::new()
            .name("viewer-folder-watch".to_owned())
            .spawn(move || {
                let mut last_sig = snapshot_folder_signature(&dir_bg);
                while !stop_bg.load(Ordering::Relaxed) {
                    // Sleep in short slices so shutdown/folder switches exit promptly
                    for _ in 0..9 {
                        if stop_bg.load(Ordering::Relaxed) {
                            return;
                        }
                        thread::sleep(Duration::from_millis(200));
                    }
                    let next_sig = snapshot_folder_signature(&dir_bg);
                    if next_sig != last_sig {
                        last_sig = next_sig;
                        let _ = tx.send(dir_bg.clone());
                        if let Some(cb) = &wake_cb {
                            cb();
                        }
                    }
                }
            })
            .ok();

        Self {
            stop,
            events_rx: rx,
            handle,
            watched_folder: folder,
        }
    }

    pub fn watched_folder(&self) -> &Path {
        &self.watched_folder
    }

    /// Returns `true` if at least one folder change was detected since the last poll.
    pub fn poll_changed(&self) -> bool {
        let mut changed = false;
        while self.events_rx.try_recv().is_ok() {
            changed = true;
        }
        changed
    }
}

impl Drop for FolderWatcher {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

/// Fast directory fingerprint of supported image filenames and lengths.
pub fn snapshot_folder_signature(folder: &Path) -> Vec<(String, u64)> {
    let mut items = Vec::new();
    let Ok(rd) = fs::read_dir(folder) else {
        return items;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        let Some(fmt) = ImageFormatKind::from_path(&path) else {
            continue;
        };
        if !fmt.is_supported_in_build() {
            continue;
        }
        let len = entry.metadata().map(|m| m.len()).unwrap_or(0);
        items.push((entry.file_name().to_string_lossy().into_owned(), len));
    }
    items.sort_unstable();
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_signature_detects_added_and_removed_images() {
        let dir = std::env::temp_dir().join("image_viewer_watch_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");

        let sig0 = snapshot_folder_signature(&dir);
        assert!(sig0.is_empty());

        let img_path = dir.join("sample.png");
        fs::write(&img_path, [137u8, 80, 78, 71]).expect("write file");
        let sig1 = snapshot_folder_signature(&dir);
        assert_eq!(sig1.len(), 1);
        assert_ne!(sig0, sig1);

        let _ = fs::remove_file(&img_path);
        let sig2 = snapshot_folder_signature(&dir);
        assert!(sig2.is_empty());

        let _ = fs::remove_dir_all(&dir);
    }
}
