//! Library commands: folders, scans and stats.

use std::path::{Component, Path};

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_dialog::DialogExt;

use crate::AppPaths;
use crate::db::{Db, library, settings};
use crate::error::{Error, Result};
use crate::library::scanner::{self, ScanStatus, Scanner};
use crate::library::watcher::{self, FolderWatcher, WatchStatus};

/// Opens the system folder picker. `None` if the user cancels.
#[tauri::command]
pub async fn pick_folder(app: AppHandle) -> Result<Option<String>> {
    // Async command, so this blocking call runs off the main thread.
    let picked = app
        .dialog()
        .file()
        .set_title("Add a music folder")
        .blocking_pick_folder();
    Ok(picked
        .and_then(|p| p.into_path().ok())
        .and_then(|p| p.to_str().map(str::to_string)))
}

/// Adds a folder to the library and starts scanning it.
#[tauri::command]
pub fn add_folder(
    app: AppHandle,
    db: State<'_, Db>,
    scanner: State<'_, Scanner>,
    watcher: State<'_, FolderWatcher>,
    path: String,
) -> Result<library::Folder> {
    let folder = {
        let conn = db.lock();
        let existing: Vec<String> = library::list_folders(&conn)?
            .into_iter()
            .map(|f| f.path)
            .collect();
        let path = validate_new_folder(&path, &existing)?;
        if !Path::new(&path).is_dir() {
            return Err(Error::Invalid(format!("{path} is not a folder")));
        }
        library::add_folder(&conn, &path)?
    };
    scanner.enqueue(&app, &[folder.id]);
    sync_watcher(&db, &watcher)?;
    let _ = app.emit(scanner::EVENT_CHANGED, ());
    Ok(folder)
}

#[tauri::command]
pub fn list_folders(db: State<'_, Db>) -> Result<Vec<library::FolderSummary>> {
    library::folder_summaries(&db.lock())
}

/// Removes a folder and everything Onda knows about it. The files on disk are untouched.
#[tauri::command]
pub fn remove_folder(
    app: AppHandle,
    db: State<'_, Db>,
    paths: State<'_, AppPaths>,
    scanner: State<'_, Scanner>,
    watcher: State<'_, FolderWatcher>,
    id: i64,
) -> Result<()> {
    scanner.forget(id);
    {
        let mut conn = db.lock();
        library::remove_folder(&mut conn, id)?;
        scanner::clean_cover_cache(&conn, &paths.covers)?;
    }
    sync_watcher(&db, &watcher)?;
    let _ = app.emit(scanner::EVENT_CHANGED, ());
    Ok(())
}

/// Rescans one folder, or all of them when `id` is `None`. Also retries
/// watching folders that were not available before.
#[tauri::command]
pub fn rescan(
    app: AppHandle,
    db: State<'_, Db>,
    scanner: State<'_, Scanner>,
    watcher: State<'_, FolderWatcher>,
    id: Option<i64>,
) -> Result<()> {
    sync_watcher(&db, &watcher)?;
    let ids = match id {
        Some(id) => vec![id],
        None => library::list_folders(&db.lock())?
            .into_iter()
            .map(|f| f.id)
            .collect(),
    };
    scanner.enqueue(&app, &ids);
    Ok(())
}

#[tauri::command]
pub fn scan_status(scanner: State<'_, Scanner>) -> ScanStatus {
    scanner.status()
}

#[tauri::command]
pub fn library_stats(db: State<'_, Db>) -> Result<library::LibraryStats> {
    library::library_stats(&db.lock())
}

/// Albums in the given order, optionally only those of one album artist.
#[tauri::command]
pub fn list_albums(
    db: State<'_, Db>,
    sort: library::AlbumSort,
    artist_id: Option<i64>,
) -> Result<Vec<library::AlbumSummary>> {
    let conn = db.lock();
    match artist_id {
        Some(id) => library::artist_albums(&conn, id, sort),
        None => library::list_albums(&conn, sort),
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlbumDetail {
    pub album: library::AlbumSummary,
    pub tracks: Vec<library::Track>,
}

#[tauri::command]
pub fn album(db: State<'_, Db>, id: i64) -> Result<AlbumDetail> {
    let conn = db.lock();
    Ok(AlbumDetail {
        album: library::get_album(&conn, id)?,
        tracks: library::album_tracks(&conn, id)?,
    })
}

#[tauri::command]
pub fn list_artists(db: State<'_, Db>) -> Result<Vec<library::ArtistSummary>> {
    library::list_artists(&db.lock())
}

#[tauri::command]
pub fn list_tracks(db: State<'_, Db>, sort: library::AlbumSort) -> Result<Vec<library::Track>> {
    library::list_tracks(&db.lock(), sort)
}

/// Folder of the cached cover thumbnails, served through the asset protocol.
#[tauri::command]
pub fn cover_dir(paths: State<'_, AppPaths>) -> Result<String> {
    paths
        .covers
        .to_str()
        .map(str::to_string)
        .ok_or_else(|| Error::Invalid("the cache folder path is not valid Unicode".into()))
}

#[tauri::command]
pub fn watch_status(watcher: State<'_, FolderWatcher>) -> WatchStatus {
    watcher.status()
}

/// Makes the watcher follow the folders and the "watch folders" setting.
fn sync_watcher(db: &Db, watcher: &FolderWatcher) -> Result<()> {
    let (folders, enabled) = {
        let conn = db.lock();
        (
            library::list_folders(&conn)?,
            settings::get_or(&conn, watcher::SETTING_WATCH, true)?,
        )
    };
    watcher.sync(&folders, enabled);
    Ok(())
}

/// Checks a folder path before adding it: absolute, and neither inside nor
/// containing a folder that is already in the library (a file must belong to
/// exactly one folder). Returns the path without a trailing separator.
fn validate_new_folder(path: &str, existing: &[String]) -> Result<String> {
    let trimmed = path.trim();
    let root_len = Path::new(trimmed)
        .components()
        .take_while(|c| matches!(c, Component::Prefix(_) | Component::RootDir))
        .map(|c| c.as_os_str().len())
        .sum::<usize>();
    let cleaned = if trimmed.len() > root_len {
        trimmed.trim_end_matches(['\\', '/'])
    } else {
        trimmed
    };
    let candidate = Path::new(cleaned);
    if cleaned.is_empty() || !candidate.is_absolute() {
        return Err(Error::Invalid("choose a full folder path".into()));
    }

    // Windows paths are case-insensitive.
    let lower = |p: &str| Path::new(&p.to_lowercase()).to_path_buf();
    let new = lower(cleaned);
    for other in existing {
        let old = lower(other);
        if new == old {
            return Err(Error::Invalid(format!("{other} is already in the library")));
        }
        if new.starts_with(&old) {
            return Err(Error::Invalid(format!(
                "{cleaned} is inside {other}, which is already in the library"
            )));
        }
        if old.starts_with(&new) {
            return Err(Error::Invalid(format!(
                "{cleaned} contains {other}, which is already in the library"
            )));
        }
    }
    Ok(cleaned.to_string())
}

#[cfg(test)]
mod tests {
    use super::validate_new_folder;

    fn existing() -> Vec<String> {
        vec![r"D:\Music\Bandcamp".into()]
    }

    #[test]
    fn accepts_new_absolute_folders_and_trims_separators() {
        assert_eq!(
            validate_new_folder(r"D:\Music\CD rips\", &existing()).unwrap(),
            r"D:\Music\CD rips"
        );
        assert_eq!(validate_new_folder(r"E:\", &existing()).unwrap(), r"E:\");
        // A sibling whose name starts the same is not nested.
        assert!(validate_new_folder(r"D:\Music\Bandcamp 2", &existing()).is_ok());
    }

    #[test]
    fn rejects_relative_duplicate_and_nested_folders() {
        assert!(validate_new_folder("Music", &existing()).is_err());
        assert!(validate_new_folder("  ", &existing()).is_err());
        assert!(validate_new_folder(r"d:\music\BANDCAMP", &existing()).is_err());
        assert!(validate_new_folder(r"D:\Music\Bandcamp\Artist", &existing()).is_err());
        assert!(validate_new_folder(r"D:\Music", &existing()).is_err());
    }
}
