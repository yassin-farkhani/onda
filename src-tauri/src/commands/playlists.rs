//! Playlist commands. Every change emits `playlists://changed`, so the sidebar
//! and an open playlist page reload.

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::db::Db;
use crate::db::playlists::{self, Playlist, PlaylistEntry};
use crate::error::Result;

pub const EVENT_CHANGED: &str = "playlists://changed";

/// Tiles in a playlist's cover mosaic.
const MOSAIC_TILES: usize = 4;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistDetail {
    pub playlist: Playlist,
    pub entries: Vec<PlaylistEntry>,
    /// Covers of the first albums in the playlist, for the mosaic.
    pub covers: Vec<String>,
}

pub fn changed(app: &AppHandle) {
    let _ = app.emit(EVENT_CHANGED, ());
}

#[tauri::command]
pub fn list_playlists(db: State<'_, Db>) -> Result<Vec<Playlist>> {
    playlists::list(&db.lock())
}

#[tauri::command]
pub fn playlist(db: State<'_, Db>, id: i64) -> Result<PlaylistDetail> {
    let conn = db.lock();
    Ok(PlaylistDetail {
        playlist: playlists::get(&conn, id)?,
        entries: playlists::entries(&conn, id)?,
        covers: playlists::cover_hashes(&conn, id, MOSAIC_TILES)?,
    })
}

/// Creates a playlist, with `ids` as its first tracks.
#[tauri::command]
pub fn create_playlist(
    app: AppHandle,
    db: State<'_, Db>,
    name: String,
    ids: Option<Vec<i64>>,
) -> Result<Playlist> {
    let playlist = {
        let mut conn = db.lock();
        let playlist = playlists::create(&conn, &name)?;
        if let Some(ids) = ids.filter(|ids| !ids.is_empty()) {
            playlists::add_tracks(&mut conn, playlist.id, &ids, None)?;
        }
        playlists::get(&conn, playlist.id)?
    };
    changed(&app);
    Ok(playlist)
}

#[tauri::command]
pub fn rename_playlist(app: AppHandle, db: State<'_, Db>, id: i64, name: String) -> Result<()> {
    playlists::rename(&db.lock(), id, &name)?;
    changed(&app);
    Ok(())
}

/// Deletes the playlist only; its tracks stay in the library.
#[tauri::command]
pub fn delete_playlist(app: AppHandle, db: State<'_, Db>, id: i64) -> Result<()> {
    playlists::delete(&db.lock(), id)?;
    changed(&app);
    Ok(())
}

/// Appends tracks, or inserts them at `at`.
#[tauri::command]
pub fn add_to_playlist(
    app: AppHandle,
    db: State<'_, Db>,
    id: i64,
    ids: Vec<i64>,
    at: Option<u32>,
) -> Result<()> {
    playlists::add_tracks(&mut db.lock(), id, &ids, at)?;
    changed(&app);
    Ok(())
}

#[tauri::command]
pub fn remove_from_playlist(
    app: AppHandle,
    db: State<'_, Db>,
    id: i64,
    entry_ids: Vec<i64>,
) -> Result<()> {
    playlists::remove_entries(&mut db.lock(), id, &entry_ids)?;
    changed(&app);
    Ok(())
}

/// Moves an entry so it ends up at position `to`.
#[tauri::command]
pub fn move_in_playlist(
    app: AppHandle,
    db: State<'_, Db>,
    id: i64,
    entry_id: i64,
    to: u32,
) -> Result<()> {
    playlists::move_entry(&mut db.lock(), id, entry_id, to)?;
    changed(&app);
    Ok(())
}
