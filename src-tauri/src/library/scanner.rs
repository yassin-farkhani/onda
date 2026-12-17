//! Walks library folders, reads new or changed files and keeps the database in step.
//!
//! Scans run one folder at a time on a background thread with their own SQLite
//! connection (WAL lets the UI keep reading meanwhile). Progress goes to the UI
//! as `library://scan-progress` events.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

use rusqlite::Connection;
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use super::{covers, tags};
use crate::db::{self, library, settings};
use crate::error::{Error, Result};

pub const EVENT_PROGRESS: &str = "library://scan-progress";
pub const EVENT_CHANGED: &str = "library://changed";
pub const SETTING_PREFER_FLAC: &str = "preferFlac";

/// Files are read and written in batches of this size, one transaction each.
const BATCH: usize = 100;
const EMIT_EVERY: Duration = Duration::from_millis(150);

/// An audio file found on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundFile {
    pub path: String,
    pub size: u64,
    pub mtime: i64,
}

/// A file the scanner could not add, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Skipped {
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Listing,
    Reading,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub folder_id: i64,
    pub path: String,
    pub phase: Phase,
    /// Files read so far, out of `total` new or changed files.
    pub processed: u32,
    pub total: u32,
    pub albums_found: u32,
    pub skipped: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanStatus {
    pub current: Option<ScanProgress>,
    pub queued: Vec<i64>,
    pub skipped: Vec<Skipped>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ScanReport {
    pub added: usize,
    pub updated: usize,
    pub removed: usize,
    pub skipped: Vec<Skipped>,
}

// --- Pure parts ---------------------------------------------------------------

/// What a walk found under one or more paths.
#[derive(Debug, Default)]
pub struct Listing {
    pub files: Vec<FoundFile>,
    pub skipped: Vec<Skipped>,
    /// Folders that could not be opened. Their stored tracks are kept, not removed.
    pub unreadable: Vec<PathBuf>,
}

/// Lists FLAC and MP3 files under `root`. Symlinks are not followed, so loops are impossible.
pub fn walk(root: &Path) -> Listing {
    let mut listing = Listing::default();
    walk_into(root, &mut listing);
    listing.files.sort_by(|a, b| a.path.cmp(&b.path));
    listing
}

fn walk_into(root: &Path, listing: &mut Listing) {
    let Listing {
        files,
        skipped,
        unreadable,
    } = listing;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) => {
                skipped.push(Skipped {
                    path: dir.display().to_string(),
                    reason: format!("cannot open folder: {e}"),
                });
                unreadable.push(dir);
                continue;
            }
        };
        for entry in entries.filter_map(|e| e.ok()) {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() {
                stack.push(path);
            } else if kind.is_file() && tags::format_from_path(&path).is_some() {
                match found_file(&path) {
                    Ok(f) => files.push(f),
                    Err(reason) => skipped.push(Skipped {
                        path: path.display().to_string(),
                        reason,
                    }),
                }
            }
        }
    }
}

/// Lists the audio files at the given paths, which may be folders, files or
/// paths that no longer exist. Paths inside another listed path are skipped.
pub fn walk_paths(paths: &[PathBuf]) -> Listing {
    let mut listing = Listing::default();
    for path in outermost(paths) {
        if path.is_dir() {
            walk_into(path, &mut listing);
        } else if path.is_file() && tags::format_from_path(path).is_some() {
            match found_file(path) {
                Ok(f) => listing.files.push(f),
                Err(reason) => listing.skipped.push(Skipped {
                    path: path.display().to_string(),
                    reason,
                }),
            }
        }
    }
    listing.files.sort_by(|a, b| a.path.cmp(&b.path));
    listing
}

/// The paths not inside another one of `paths`, without duplicates.
pub fn outermost(paths: &[PathBuf]) -> Vec<&Path> {
    let mut sorted: Vec<&Path> = paths.iter().map(PathBuf::as_path).collect();
    // Sorting by component count puts parents before their children.
    sorted.sort_by_key(|p| p.components().count());
    let mut kept: Vec<&Path> = Vec::new();
    for p in sorted {
        if !kept.iter().any(|k| p.starts_with(k)) {
            kept.push(p);
        }
    }
    kept
}

fn found_file(path: &Path) -> std::result::Result<FoundFile, String> {
    let path_str = path
        .to_str()
        .ok_or("file name is not valid Unicode")?
        .to_string();
    let meta = fs::metadata(path).map_err(|e| format!("cannot read file: {e}"))?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs() as i64);
    Ok(FoundFile {
        path: path_str,
        size: meta.len(),
        mtime,
    })
}

/// What changed between the database and the disk for one folder.
#[derive(Debug, PartialEq, Eq)]
pub struct Diff<'a> {
    /// New files and files whose size or mtime changed.
    pub to_read: Vec<&'a FoundFile>,
    pub new_paths: HashSet<&'a str>,
    /// Stored paths no longer on disk.
    pub removed: Vec<&'a str>,
}

pub fn diff<'a>(stored: &'a [library::TrackStamp], found: &'a [FoundFile]) -> Diff<'a> {
    let stored_by_path: HashMap<&str, &library::TrackStamp> =
        stored.iter().map(|s| (s.path.as_str(), s)).collect();
    let found_paths: HashSet<&str> = found.iter().map(|f| f.path.as_str()).collect();

    let mut to_read = Vec::new();
    let mut new_paths = HashSet::new();
    for f in found {
        match stored_by_path.get(f.path.as_str()) {
            None => {
                new_paths.insert(f.path.as_str());
                to_read.push(f);
            }
            Some(s) if s.size != f.size || s.mtime != f.mtime => to_read.push(f),
            Some(_) => {}
        }
    }
    let removed = stored
        .iter()
        .map(|s| s.path.as_str())
        .filter(|p| !found_paths.contains(p))
        .collect();
    Diff {
        to_read,
        new_paths,
        removed,
    }
}

// --- Scanning one folder ------------------------------------------------------

/// Brings one folder up to date: all of it when `scope` is `None`, or only the
/// given paths inside it (from the watcher). `progress` is called as work advances.
pub fn scan_folder(
    conn: &mut Connection,
    folder: &library::Folder,
    scope: Option<&[PathBuf]>,
    cover_dir: &Path,
    progress: &mut dyn FnMut(&ScanProgress),
) -> Result<ScanReport> {
    // A missing root usually means an unplugged drive, not deleted music: keep its tracks.
    if !Path::new(&folder.path).is_dir() {
        return Err(Error::Invalid(format!("{} is not available", folder.path)));
    }

    let mut state = ScanProgress {
        folder_id: folder.id,
        path: folder.path.clone(),
        phase: Phase::Listing,
        processed: 0,
        total: 0,
        albums_found: 0,
        skipped: 0,
    };
    progress(&state);

    let (listing, stored) = match scope {
        None => (
            walk(Path::new(&folder.path)),
            library::track_stamps(conn, folder.id)?,
        ),
        Some(paths) => {
            let mut stored = Vec::new();
            for path in outermost(paths) {
                if let Some(path) = path.to_str() {
                    stored.extend(library::track_stamps_under(conn, folder.id, path)?);
                }
            }
            (walk_paths(paths), stored)
        }
    };
    let Listing {
        files: found,
        mut skipped,
        unreadable,
    } = listing;
    let mut diff = diff(&stored, &found);
    diff.removed
        .retain(|p| !unreadable.iter().any(|dir| Path::new(p).starts_with(dir)));

    state.phase = Phase::Reading;
    state.total = diff.to_read.len() as u32;
    state.skipped = skipped.len() as u32;
    progress(&state);

    let mut report = ScanReport::default();
    let mut albums_seen = HashSet::new();
    let mut albums_with_cover = HashSet::new();
    let mut folder_cover_checked = HashSet::new();

    for chunk in diff.to_read.chunks(BATCH) {
        // Read tags before opening the transaction, so the write lock is held briefly.
        let read: Vec<_> = chunk
            .iter()
            .map(|f| (*f, tags::read(Path::new(&f.path))))
            .collect();

        let tx = conn.transaction()?;
        for (file, result) in read {
            state.processed += 1;
            let read = match result {
                Ok(read) => read,
                Err(reason) => {
                    skipped.push(Skipped {
                        path: file.path.clone(),
                        reason,
                    });
                    continue;
                }
            };
            let t = read.tags;
            let track_id = library::upsert_track(
                &tx,
                &library::NewTrack {
                    path: file.path.clone(),
                    folder_id: folder.id,
                    title: t.title,
                    artist: t.artist,
                    album_artist: t.album_artist,
                    album: t.album,
                    track_number: t.track_number,
                    disc_number: t.disc_number,
                    year: t.year,
                    duration_ms: t.duration_ms,
                    format: t.format,
                    sample_rate: t.sample_rate,
                    bit_depth: t.bit_depth,
                    bitrate: t.bitrate,
                    size: file.size,
                    mtime: file.mtime,
                },
            )?;
            if diff.new_paths.contains(file.path.as_str()) {
                report.added += 1;
            } else {
                report.updated += 1;
            }

            let album_id = library::track_album_id(&tx, track_id)?;
            albums_seen.insert(album_id);
            if !albums_with_cover.contains(&album_id)
                && (library::album_has_cover(&tx, album_id)?
                    || attach_cover(
                        &tx,
                        album_id,
                        read.cover.as_deref(),
                        Path::new(&file.path).parent(),
                        cover_dir,
                        &mut folder_cover_checked,
                    )?)
            {
                albums_with_cover.insert(album_id);
            }
        }
        tx.commit()?;

        state.albums_found = albums_seen.len() as u32;
        state.skipped = skipped.len() as u32;
        progress(&state);
    }

    // Albums still without a cover look for a cover file again: one may have
    // been added to the album folder after its tracks were read.
    let under: Vec<Option<String>> = match scope {
        None => vec![None],
        Some(paths) => outermost(paths)
            .into_iter()
            .filter_map(|p| {
                let p = if covers::is_cover_file(p) {
                    p.parent()?
                } else {
                    p
                };
                p.to_str().map(|s| Some(s.to_string()))
            })
            .collect(),
    };
    let tx = conn.transaction()?;
    for prefix in &under {
        for (album_id, track_path) in
            library::albums_missing_cover(&tx, folder.id, prefix.as_deref())?
        {
            attach_cover(
                &tx,
                album_id,
                None,
                Path::new(&track_path).parent(),
                cover_dir,
                &mut folder_cover_checked,
            )?;
        }
    }
    report.removed = library::delete_tracks(&tx, &diff.removed)?;
    library::prune_orphans(&tx)?;
    let prefer_flac = settings::get_or(&tx, SETTING_PREFER_FLAC, true)?;
    library::apply_prefer_flac(&tx, prefer_flac)?;
    tx.commit()?;

    state.phase = Phase::Done;
    state.skipped = skipped.len() as u32;
    progress(&state);

    report.skipped = skipped;
    Ok(report)
}

/// Gives an album its cover: the embedded picture first, then a cover file in
/// the track's folder. Returns whether a cover was attached.
fn attach_cover(
    conn: &Connection,
    album_id: i64,
    embedded: Option<&[u8]>,
    dir: Option<&Path>,
    cover_dir: &Path,
    folder_checked: &mut HashSet<PathBuf>,
) -> Result<bool> {
    let mut candidates: Vec<(library::CoverSource, Vec<u8>)> = Vec::new();
    if let Some(bytes) = embedded {
        candidates.push((library::CoverSource::Embedded, bytes.to_vec()));
    }
    // Each album folder is looked at once per scan.
    if let Some(dir) = dir
        && folder_checked.insert(dir.to_path_buf())
        && let Some(file) = covers::find_folder_cover(dir)
        && let Ok(bytes) = fs::read(file)
    {
        candidates.push((library::CoverSource::File, bytes));
    }
    for (source, bytes) in candidates {
        // An unreadable picture is not fatal: fall through to the next candidate.
        if let Ok(stored) = covers::store(&bytes, cover_dir) {
            let cover_id = library::upsert_cover(
                conn,
                &stored.hash,
                source,
                Some(stored.width),
                Some(stored.height),
            )?;
            library::set_album_cover(conn, album_id, Some(cover_id))?;
            return Ok(true);
        }
    }
    Ok(false)
}

/// Deletes cached thumbnails of covers that are no longer in the database.
pub fn clean_cover_cache(conn: &Connection, cover_dir: &Path) -> Result<usize> {
    let keep: HashSet<String> = library::cover_hashes(conn)?.into_iter().collect();
    Ok(covers::clean_cache(cover_dir, &keep))
}

// --- Background queue -------------------------------------------------------------

/// A queued scan: the whole folder, or only some paths inside it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Job {
    folder_id: i64,
    /// `None` scans the whole folder.
    scope: Option<Vec<PathBuf>>,
}

#[derive(Default)]
struct QueueState {
    queue: VecDeque<Job>,
    running: bool,
    current: Option<ScanProgress>,
    skipped: HashMap<i64, Vec<Skipped>>,
}

impl QueueState {
    /// Queues a full scan. A folder being scanned right now is not queued again.
    fn push_full(&mut self, folder_id: i64) {
        let running_now = self
            .current
            .as_ref()
            .is_some_and(|c| c.folder_id == folder_id);
        if let Some(job) = self.queue.iter_mut().find(|j| j.folder_id == folder_id) {
            job.scope = None;
        } else if !running_now {
            self.queue.push_back(Job {
                folder_id,
                scope: None,
            });
        }
    }

    /// Queues a scan of some paths, merged into a job already waiting for the
    /// folder. Always queued, even while the folder is being scanned, because
    /// the change may have happened after that scan listed the files.
    fn push_paths(&mut self, folder_id: i64, paths: Vec<PathBuf>) {
        if let Some(job) = self.queue.iter_mut().find(|j| j.folder_id == folder_id) {
            if let Some(scope) = &mut job.scope {
                for p in paths {
                    if !scope.contains(&p) {
                        scope.push(p);
                    }
                }
            }
        } else {
            self.queue.push_back(Job {
                folder_id,
                scope: Some(paths),
            });
        }
    }

    /// Records the files a scan skipped. A scoped scan only replaces entries inside its scope.
    fn record_skipped(&mut self, folder_id: i64, scope: Option<&[PathBuf]>, new: Vec<Skipped>) {
        let entry = self.skipped.entry(folder_id).or_default();
        match scope {
            None => *entry = new,
            Some(scope) => {
                entry.retain(|s| !scope.iter().any(|p| Path::new(&s.path).starts_with(p)));
                entry.extend(new);
            }
        }
    }
}

/// Runs scans one folder at a time on a background thread.
pub struct Scanner {
    db_path: PathBuf,
    cover_dir: PathBuf,
    state: Arc<Mutex<QueueState>>,
}

impl Scanner {
    pub fn new(db_path: PathBuf, cover_dir: PathBuf) -> Self {
        Self {
            db_path,
            cover_dir,
            state: Arc::default(),
        }
    }

    pub fn status(&self) -> ScanStatus {
        let s = lock(&self.state);
        let mut queued: Vec<i64> = Vec::new();
        for job in &s.queue {
            if !queued.contains(&job.folder_id) {
                queued.push(job.folder_id);
            }
        }
        ScanStatus {
            current: s.current.clone(),
            queued,
            skipped: s.skipped.values().flatten().cloned().collect(),
        }
    }

    /// Forgets the skipped files of a folder that was removed.
    pub fn forget(&self, folder_id: i64) {
        let mut s = lock(&self.state);
        s.skipped.remove(&folder_id);
        s.queue.retain(|j| j.folder_id != folder_id);
    }

    /// Queues full scans of folders and starts the worker if it is idle.
    pub fn enqueue(&self, app: &AppHandle, folder_ids: &[i64]) {
        let mut s = lock(&self.state);
        for &id in folder_ids {
            s.push_full(id);
        }
        self.start_if_idle(app, s);
    }

    /// Queues a scan of changed paths inside one folder.
    pub fn enqueue_paths(&self, app: &AppHandle, folder_id: i64, paths: Vec<PathBuf>) {
        let mut s = lock(&self.state);
        s.push_paths(folder_id, paths);
        self.start_if_idle(app, s);
    }

    fn start_if_idle(&self, app: &AppHandle, mut s: std::sync::MutexGuard<'_, QueueState>) {
        if s.running || s.queue.is_empty() {
            return;
        }
        s.running = true;
        drop(s);
        let worker = Worker {
            app: app.clone(),
            db_path: self.db_path.clone(),
            cover_dir: self.cover_dir.clone(),
            state: self.state.clone(),
        };
        let spawned = std::thread::Builder::new()
            .name("onda-scanner".into())
            .spawn(move || worker.run());
        if let Err(e) = spawned {
            eprintln!("could not start the scanner: {e}");
            lock(&self.state).running = false;
        }
    }
}

fn lock(state: &Mutex<QueueState>) -> std::sync::MutexGuard<'_, QueueState> {
    state.lock().unwrap_or_else(|p| p.into_inner())
}

struct Worker {
    app: AppHandle,
    db_path: PathBuf,
    cover_dir: PathBuf,
    state: Arc<Mutex<QueueState>>,
}

impl Worker {
    fn run(self) {
        let mut conn = match db::open(&self.db_path) {
            Ok(conn) => conn,
            Err(e) => {
                eprintln!("scanner could not open the database: {e}");
                let mut s = lock(&self.state);
                s.running = false;
                s.queue.clear();
                return;
            }
        };
        loop {
            let next = {
                let mut s = lock(&self.state);
                match s.queue.pop_front() {
                    Some(job) => job,
                    None => {
                        // Decided under the lock, so a concurrent enqueue either sees
                        // `running == false` and starts a worker, or is picked up here.
                        s.running = false;
                        s.current = None;
                        return;
                    }
                }
            };
            self.scan_one(&mut conn, next);
            let _ = self.app.emit(EVENT_CHANGED, ());
        }
    }

    fn scan_one(&self, conn: &mut Connection, job: Job) {
        let folder = match library::list_folders(conn) {
            Ok(folders) => folders.into_iter().find(|f| f.id == job.folder_id),
            Err(e) => {
                eprintln!("scanner: {e}");
                None
            }
        };
        // The folder may have been removed while queued.
        let Some(folder) = folder else { return };

        let mut last_emit = Instant::now() - EMIT_EVERY;
        let mut on_progress = |p: &ScanProgress| {
            lock(&self.state).current = Some(p.clone());
            if p.phase != Phase::Reading || last_emit.elapsed() >= EMIT_EVERY {
                last_emit = Instant::now();
                let _ = self.app.emit(EVENT_PROGRESS, p);
            }
        };
        let scope = job.scope.as_deref();
        let skipped = match scan_folder(conn, &folder, scope, &self.cover_dir, &mut on_progress) {
            Ok(report) => report.skipped,
            Err(e) => {
                eprintln!("scan of {} failed: {e}", folder.path);
                vec![Skipped {
                    path: folder.path.clone(),
                    reason: format!("scan failed: {e}"),
                }]
            }
        };
        {
            let mut s = lock(&self.state);
            s.record_skipped(job.folder_id, scope, skipped);
            // A failed scan never reaches Done; clear it so the UI does not show it as running.
            if s.current.as_ref().is_some_and(|c| c.phase != Phase::Done) {
                s.current = None;
            }
        }
        let _ = clean_cover_cache(conn, &self.cover_dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::covers::tests::png_bytes;
    use crate::library::tags::fixtures::{Meta, temp_dir, write};

    fn stamp(id: i64, path: &str, size: u64, mtime: i64) -> library::TrackStamp {
        library::TrackStamp {
            id,
            path: path.into(),
            size,
            mtime,
        }
    }

    fn found(path: &str, size: u64, mtime: i64) -> FoundFile {
        FoundFile {
            path: path.into(),
            size,
            mtime,
        }
    }

    #[test]
    fn diff_finds_new_changed_and_removed() {
        let stored = [
            stamp(1, "a.flac", 10, 100),
            stamp(2, "b.flac", 10, 100),
            stamp(3, "c.flac", 10, 100),
            stamp(4, "gone.mp3", 10, 100),
        ];
        let on_disk = [
            found("a.flac", 10, 100), // unchanged
            found("b.flac", 11, 100), // size changed
            found("c.flac", 10, 200), // retagged (mtime)
            found("new.mp3", 5, 300), // new
        ];
        let d = diff(&stored, &on_disk);
        let to_read: Vec<_> = d.to_read.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(to_read, ["b.flac", "c.flac", "new.mp3"]);
        assert_eq!(d.new_paths, HashSet::from(["new.mp3"]));
        assert_eq!(d.removed, ["gone.mp3"]);

        let empty = diff(&[], &[]);
        assert!(empty.to_read.is_empty() && empty.removed.is_empty());
    }

    #[test]
    fn walk_lists_only_audio_files() {
        let root = temp_dir("walk");
        let album = root.join("Artist").join("Album");
        fs::create_dir_all(&album).unwrap();
        write(&album.join("01.flac"), &Meta::default());
        write(&root.join("loose.MP3"), &Meta::default());
        fs::write(album.join("cover.jpg"), b"x").unwrap();
        fs::write(album.join("notes.txt"), b"x").unwrap();
        let Listing { files, skipped, .. } = walk(&root);
        let names: Vec<_> = files
            .iter()
            .map(|f| {
                Path::new(&f.path)
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(names.len(), 2);
        assert!(names.contains(&"01.flac".to_string()) && names.contains(&"loose.MP3".to_string()));
        assert!(skipped.is_empty());
        assert!(files.iter().all(|f| f.size > 0 && f.mtime > 0));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn scans_detects_changes_and_attaches_covers() {
        let root = temp_dir("scan");
        let cache = root.join("cache");
        let music = root.join("music");
        let album = music.join("The Drain Choir - Overpass Hymn");
        fs::create_dir_all(&album).unwrap();
        let meta = |title, n| Meta {
            title: Some(title),
            artist: Some("The Drain Choir"),
            album: Some("Overpass Hymn"),
            track: Some(n),
            year: Some("2022"),
            ..Meta::default()
        };
        write(&album.join("01.flac"), &meta("Underpass Choir", 1));
        write(&album.join("02.flac"), &meta("Overpass Hymn", 2));
        write(&album.join("02.mp3"), &meta("Overpass Hymn", 2));
        fs::write(album.join("cover.jpg"), png_bytes(700, 700)).unwrap();
        fs::write(album.join("03.flac"), b"broken").unwrap();

        let mut conn = db::open_in_memory().unwrap();
        let folder = library::add_folder(&conn, music.to_str().unwrap()).unwrap();
        let mut events = Vec::new();
        let report = scan_folder(&mut conn, &folder, None, &cache, &mut |p| {
            events.push(p.clone())
        })
        .unwrap();

        assert_eq!((report.added, report.updated, report.removed), (3, 0, 0));
        assert_eq!(report.skipped.len(), 1);
        assert!(report.skipped[0].path.ends_with("03.flac"));
        assert_eq!(events.first().unwrap().phase, Phase::Listing);
        let last = events.last().unwrap();
        assert_eq!(
            (last.phase, last.processed, last.total, last.albums_found),
            (Phase::Done, 4, 4, 1)
        );

        // Prefer FLAC is on by default: the MP3 copy of track 2 is hidden.
        let albums = library::list_albums(&conn, library::AlbumSort::Title).unwrap();
        assert_eq!(albums.len(), 1);
        assert_eq!(albums[0].track_count, 2);
        let hash = albums[0].cover_hash.clone().expect("cover attached");
        assert!(covers::thumbnail_path(&cache, &hash, 300).exists());

        // Unchanged files are not read again.
        let again = scan_folder(&mut conn, &folder, None, &cache, &mut |_| {}).unwrap();
        assert_eq!((again.added, again.updated, again.removed), (0, 0, 0));

        // A retagged file is updated, a deleted one removed.
        std::thread::sleep(Duration::from_millis(1100));
        write(
            &album.join("01.flac"),
            &meta("Underpass Choir (2024 mix)", 1),
        );
        fs::remove_file(album.join("02.mp3")).unwrap();
        let third = scan_folder(&mut conn, &folder, None, &cache, &mut |_| {}).unwrap();
        assert_eq!((third.added, third.updated, third.removed), (0, 1, 1));
        let tracks = library::album_tracks(&conn, albums[0].id).unwrap();
        assert_eq!(tracks[0].title, "Underpass Choir (2024 mix)");

        // Removing everything empties the library and the cover cache.
        fs::remove_dir_all(&album).unwrap();
        let last = scan_folder(&mut conn, &folder, None, &cache, &mut |_| {}).unwrap();
        assert_eq!(last.removed, 2);
        assert!(
            library::list_albums(&conn, library::AlbumSort::Title)
                .unwrap()
                .is_empty()
        );
        assert_eq!(clean_cover_cache(&conn, &cache).unwrap(), 2);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn outermost_drops_nested_and_duplicate_paths() {
        let paths: Vec<PathBuf> = [
            r"D:\M\A\B",
            r"D:\M\A",
            r"D:\M\A 2",
            r"D:\M\A",
            r"D:\M\A\x.flac",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        let kept = outermost(&paths);
        assert_eq!(kept, [Path::new(r"D:\M\A"), Path::new(r"D:\M\A 2")]);
    }

    #[test]
    fn scoped_scans_touch_only_their_paths() {
        let root = temp_dir("scoped");
        let cache = root.join("cache");
        let music = root.join("music");
        let a = music.join("A");
        let b = music.join("B");
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(&b).unwrap();
        let meta = |album| Meta {
            title: Some("Song"),
            artist: Some("Artist"),
            album: Some(album),
            track: Some(1),
            ..Meta::default()
        };
        write(&a.join("01.flac"), &meta("A"));
        write(&b.join("01.flac"), &meta("B"));

        let mut conn = db::open_in_memory().unwrap();
        let folder = library::add_folder(&conn, music.to_str().unwrap()).unwrap();
        let first = scan_folder(&mut conn, &folder, None, &cache, &mut |_| {}).unwrap();
        assert_eq!(first.added, 2);

        // A new file is added by a scope that names only it.
        write(&a.join("02.flac"), &meta("A"));
        let scope = [a.join("02.flac")];
        let r = scan_folder(&mut conn, &folder, Some(&scope), &cache, &mut |_| {}).unwrap();
        assert_eq!((r.added, r.updated, r.removed), (1, 0, 0));

        // Deleting B outside the scope leaves its tracks alone...
        fs::remove_dir_all(&b).unwrap();
        let scope = [a.clone()];
        let r = scan_folder(&mut conn, &folder, Some(&scope), &cache, &mut |_| {}).unwrap();
        assert_eq!((r.added, r.updated, r.removed), (0, 0, 0));
        // ...until the watcher reports the deleted folder itself.
        let scope = [b.clone()];
        let r = scan_folder(&mut conn, &folder, Some(&scope), &cache, &mut |_| {}).unwrap();
        assert_eq!(r.removed, 1);

        // A renamed folder arrives as its old and new paths.
        let renamed = music.join("A (2024)");
        fs::rename(&a, &renamed).unwrap();
        let scope = [a.clone(), renamed.clone()];
        let r = scan_folder(&mut conn, &folder, Some(&scope), &cache, &mut |_| {}).unwrap();
        assert_eq!((r.added, r.removed), (2, 2));
        let stamps = library::track_stamps(&conn, folder.id).unwrap();
        assert!(
            stamps
                .iter()
                .all(|s| Path::new(&s.path).starts_with(&renamed))
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn missing_folder_keeps_its_tracks() {
        let root = temp_dir("missing");
        let music = root.join("music");
        fs::create_dir_all(&music).unwrap();
        write(&music.join("01.flac"), &Meta::default());
        let mut conn = db::open_in_memory().unwrap();
        let folder = library::add_folder(&conn, music.to_str().unwrap()).unwrap();
        scan_folder(&mut conn, &folder, None, &root, &mut |_| {}).unwrap();

        // Like an unplugged drive.
        fs::remove_dir_all(&music).unwrap();
        assert!(scan_folder(&mut conn, &folder, None, &root, &mut |_| {}).is_err());
        assert_eq!(library::track_stamps(&conn, folder.id).unwrap().len(), 1);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn queue_merges_jobs_per_folder() {
        let p = |s: &str| PathBuf::from(s);
        let mut q = QueueState::default();
        q.push_paths(1, vec![p("a")]);
        q.push_paths(1, vec![p("b"), p("a")]);
        q.push_paths(2, vec![p("c")]);
        assert_eq!(q.queue.len(), 2);
        assert_eq!(q.queue[0].scope, Some(vec![p("a"), p("b")]));

        // A full scan absorbs pending paths, and later paths add nothing to it.
        q.push_full(1);
        q.push_paths(1, vec![p("d")]);
        assert_eq!(q.queue[0].scope, None);

        // While folder 3 is being scanned, a full rescan is not queued but changes are.
        q.current = Some(ScanProgress {
            folder_id: 3,
            path: "x".into(),
            phase: Phase::Reading,
            processed: 0,
            total: 1,
            albums_found: 0,
            skipped: 0,
        });
        q.push_full(3);
        assert_eq!(q.queue.len(), 2);
        q.push_paths(3, vec![p("e")]);
        assert_eq!(q.queue.len(), 3);
    }

    #[test]
    fn scoped_scans_replace_only_their_skipped_files() {
        let skip = |path: &str| Skipped {
            path: path.into(),
            reason: "bad".into(),
        };
        let mut q = QueueState::default();
        q.record_skipped(
            1,
            None,
            vec![skip(r"D:\M\A\1.flac"), skip(r"D:\M\B\1.flac")],
        );
        let scope = [PathBuf::from(r"D:\M\A")];
        q.record_skipped(1, Some(&scope), vec![skip(r"D:\M\A\2.flac")]);
        let paths: Vec<_> = q.skipped[&1].iter().map(|s| s.path.as_str()).collect();
        assert_eq!(paths, [r"D:\M\B\1.flac", r"D:\M\A\2.flac"]);
    }

    #[test]
    fn cover_added_later_is_picked_up() {
        let root = temp_dir("late-cover");
        let cache = root.join("cache");
        let album = root.join("music").join("Album");
        fs::create_dir_all(&album).unwrap();
        write(&album.join("01.flac"), &Meta::default());
        let mut conn = db::open_in_memory().unwrap();
        let folder = library::add_folder(&conn, root.join("music").to_str().unwrap()).unwrap();
        scan_folder(&mut conn, &folder, None, &cache, &mut |_| {}).unwrap();
        let cover = |conn: &Connection| {
            library::list_albums(conn, library::AlbumSort::Title).unwrap()[0]
                .cover_hash
                .clone()
        };
        assert_eq!(cover(&conn), None);

        // The watcher reports only the new cover file.
        fs::write(album.join("cover.jpg"), png_bytes(400, 400)).unwrap();
        let scope = [album.join("cover.jpg")];
        scan_folder(&mut conn, &folder, Some(&scope), &cache, &mut |_| {}).unwrap();
        assert!(cover(&conn).is_some());
        let _ = fs::remove_dir_all(root);
    }
}
