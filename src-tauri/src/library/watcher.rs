//! Watches the library folders and queues scans of whatever changed in them.
//!
//! Events are debounced, mapped to their library folder and handed to the
//! scanner as a scoped scan, so only the changed files and folders are read.
//! When the OS drops events (buffer overflow), the folder is scanned in full.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use notify_debouncer_full::notify::{EventKind, RecommendedWatcher, RecursiveMode};
use notify_debouncer_full::{DebounceEventResult, Debouncer, RecommendedCache, new_debouncer};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::scanner::Scanner;
use super::{covers, tags};
use crate::db::library::Folder;

pub const SETTING_WATCH: &str = "watchFolders";

/// Long enough for a file copy to settle into one event, short enough to feel live.
const DEBOUNCE: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchStatus {
    pub enabled: bool,
    /// Folders being watched. A folder that is not available (an unplugged
    /// drive) is missing here until the next rescan.
    pub folders: Vec<i64>,
}

type Roots = Arc<Mutex<Vec<(i64, PathBuf)>>>;

pub struct FolderWatcher {
    debouncer: Mutex<Option<Debouncer<RecommendedWatcher, RecommendedCache>>>,
    roots: Roots,
    enabled: Mutex<bool>,
}

impl FolderWatcher {
    /// Creates the watcher, watching nothing yet. Failing to create it only
    /// disables watching; scans still work.
    pub fn new(app: AppHandle) -> Self {
        let roots = Roots::default();
        let handler_roots = roots.clone();
        let debouncer = new_debouncer(DEBOUNCE, None, move |result| {
            handle(&app, &handler_roots, result)
        })
        .map_err(|e| eprintln!("folder watching is off: {e}"))
        .ok();
        Self {
            debouncer: Mutex::new(debouncer),
            roots,
            enabled: Mutex::new(false),
        }
    }

    /// Watches exactly `folders` (or nothing when `enabled` is false).
    pub fn sync(&self, folders: &[Folder], enabled: bool) {
        *lock(&self.enabled) = enabled;
        let mut debouncer = lock(&self.debouncer);
        let Some(debouncer) = debouncer.as_mut() else {
            return;
        };
        let wanted: Vec<(i64, PathBuf)> = if enabled {
            folders
                .iter()
                .map(|f| (f.id, PathBuf::from(&f.path)))
                .collect()
        } else {
            Vec::new()
        };
        // The debouncer may call `handle` while holding its own lock, and
        // `handle` takes `roots`: never hold `roots` across watch/unwatch.
        let current = lock(&self.roots).clone();
        let mut next = Vec::new();
        for root in current {
            if wanted.contains(&root) {
                next.push(root);
            } else {
                let _ = debouncer.unwatch(&root.1);
            }
        }
        for root in wanted {
            if next.contains(&root) {
                continue;
            }
            match debouncer.watch(&root.1, RecursiveMode::Recursive) {
                Ok(()) => next.push(root),
                Err(e) => eprintln!("cannot watch {}: {e}", root.1.display()),
            }
        }
        *lock(&self.roots) = next;
    }

    pub fn status(&self) -> WatchStatus {
        WatchStatus {
            enabled: *lock(&self.enabled),
            folders: lock(&self.roots).iter().map(|(id, _)| *id).collect(),
        }
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// Runs on the debouncer's thread.
fn handle(app: &AppHandle, roots: &Roots, result: DebounceEventResult) {
    let Some(scanner) = app.try_state::<Scanner>() else {
        return;
    };
    let roots = lock(roots).clone();
    let all = || roots.iter().map(|(id, _)| *id).collect::<Vec<_>>();
    match result {
        Ok(events) => {
            if events.iter().any(|e| e.need_rescan()) {
                scanner.enqueue(app, &all());
                return;
            }
            let paths = events
                .iter()
                .filter(|e| !matches!(e.kind, EventKind::Access(_)))
                .flat_map(|e| e.paths.iter())
                .filter(|p| worth_scanning(p));
            for (id, paths) in route(&roots, paths) {
                scanner.enqueue_paths(app, id, paths);
            }
        }
        Err(errors) => {
            for e in &errors {
                eprintln!("folder watcher: {e}");
            }
            let mut affected: Vec<i64> = route(&roots, errors.iter().flat_map(|e| e.paths.iter()))
                .into_keys()
                .collect();
            if affected.is_empty() {
                affected = all();
            }
            scanner.enqueue(app, &affected);
        }
    }
}

/// Audio files, cover files, folders, and paths that are gone (they may have
/// been folders holding tracks). Playlists, text files and the like are ignored.
fn worth_scanning(path: &Path) -> bool {
    match std::fs::metadata(path) {
        Ok(meta) => {
            meta.is_dir() || tags::format_from_path(path).is_some() || covers::is_cover_file(path)
        }
        Err(_) => true,
    }
}

/// Groups paths by the library folder they are in. Paths outside every folder,
/// the folder roots themselves (a root change is not a track change) and paths
/// deeper than an album folder's files (never read) are dropped.
pub fn route<'a>(
    roots: &[(i64, PathBuf)],
    paths: impl IntoIterator<Item = &'a PathBuf>,
) -> HashMap<i64, Vec<PathBuf>> {
    // Windows paths are case-insensitive.
    let lower = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
    let roots: Vec<(i64, PathBuf)> = roots.iter().map(|(id, p)| (*id, lower(p))).collect();
    let mut routed: HashMap<i64, Vec<PathBuf>> = HashMap::new();
    for path in paths {
        let l = lower(path);
        let Some((id, _)) = roots
            .iter()
            .find(|(_, root)| matches!(super::scanner::depth(root, &l), Some(1 | 2)))
        else {
            continue;
        };
        let list = routed.entry(*id).or_default();
        if !list.contains(path) {
            list.push(path.clone());
        }
    }
    routed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_paths_to_their_folder() {
        let roots = vec![
            (1, PathBuf::from(r"D:\Music\Bandcamp")),
            (2, PathBuf::from(r"E:\Rips")),
        ];
        let paths: Vec<PathBuf> = [
            r"D:\Music\Bandcamp\A\01.flac",
            r"d:\music\BANDCAMP\B",
            r"D:\Music\Bandcamp\A\01.flac",
            r"E:\Rips\C\02.mp3",
            r"D:\Music\Bandcamp 2\x.flac",
            r"D:\Music\Bandcamp",
            r"D:\Music\Bandcamp\A\Disc 2\01.flac",
            r"C:\Other\y.flac",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        let routed = route(&roots, &paths);
        assert_eq!(routed.len(), 2);
        assert_eq!(
            routed[&1],
            [
                PathBuf::from(r"D:\Music\Bandcamp\A\01.flac"),
                PathBuf::from(r"d:\music\BANDCAMP\B"),
            ]
        );
        assert_eq!(routed[&2], [PathBuf::from(r"E:\Rips\C\02.mp3")]);
    }

    #[test]
    fn ignores_files_that_are_not_audio_or_covers() {
        let dir = crate::library::tags::fixtures::temp_dir("worth");
        std::fs::write(dir.join("Folder.JPG"), b"x").unwrap();
        std::fs::write(dir.join("booklet.jpg"), b"x").unwrap();
        std::fs::write(dir.join("notes.txt"), b"x").unwrap();
        std::fs::write(dir.join("01.FLAC"), b"x").unwrap();
        assert!(worth_scanning(&dir.join("Folder.JPG")));
        assert!(!worth_scanning(&dir.join("booklet.jpg")));
        assert!(!worth_scanning(&dir.join("notes.txt")));
        assert!(worth_scanning(&dir.join("01.FLAC")));
        assert!(worth_scanning(&dir));
        assert!(worth_scanning(&dir.join("deleted folder")));
        let _ = std::fs::remove_dir_all(dir);
    }
}
