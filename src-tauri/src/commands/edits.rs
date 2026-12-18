//! Commands that edit track and album details inside Onda. Edits live in the
//! database only: the music files are never written.

use std::fs;
use std::path::Path;

use rusqlite::Connection;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_dialog::DialogExt;

use crate::AppPaths;
use crate::db::edits::{self, AlbumEdit, AlbumEditor, TrackEdit, TrackEditor};
use crate::db::{Db, library, settings};
use crate::error::{Error, Result};
use crate::library::{covers, scanner};
use crate::player::engine::{Command, Engine};

/// Larger pictures are refused before they are read into memory.
const MAX_COVER_BYTES: u64 = 50 * 1024 * 1024;

#[tauri::command]
pub fn track_editors(db: State<'_, Db>, ids: Vec<i64>) -> Result<Vec<TrackEditor>> {
    edits::track_editors(&db.lock(), &ids)
}

/// Applies the same changes to every track in `ids`.
#[tauri::command]
pub fn edit_tracks(
    app: AppHandle,
    db: State<'_, Db>,
    engine: State<'_, Engine>,
    ids: Vec<i64>,
    changes: TrackEdit,
) -> Result<()> {
    let changes = changes.validated()?;
    in_transaction(&db, |conn| edits::edit_tracks(conn, &ids, &changes))?;
    changed(&app, &db, &engine)
}

#[tauri::command]
pub fn album_editor(db: State<'_, Db>, id: i64) -> Result<AlbumEditor> {
    edits::album_editor(&db.lock(), id)
}

#[tauri::command]
pub fn edit_album(
    app: AppHandle,
    db: State<'_, Db>,
    engine: State<'_, Engine>,
    id: i64,
    changes: AlbumEdit,
) -> Result<()> {
    let changes = changes.validated()?;
    in_transaction(&db, |conn| edits::edit_album(conn, id, &changes))?;
    changed(&app, &db, &engine)
}

/// Opens the system file picker for a cover picture. `None` if the user cancels.
#[tauri::command]
pub async fn pick_image(app: AppHandle) -> Result<Option<String>> {
    // Async command, so this blocking call runs off the main thread.
    let picked = app
        .dialog()
        .file()
        .set_title("Choose a cover")
        .add_filter("Pictures", &["jpg", "jpeg", "png", "webp"])
        .blocking_pick_file();
    Ok(picked
        .and_then(|p| p.into_path().ok())
        .and_then(|p| p.to_str().map(str::to_string)))
}

/// Shows the picture at `path` as the album's cover, or the cover found on
/// disk again when `path` is `None`. The picture is copied into the cover
/// cache as thumbnails; the original file is only read.
#[tauri::command]
pub async fn set_album_cover(
    app: AppHandle,
    db: State<'_, Db>,
    paths: State<'_, AppPaths>,
    engine: State<'_, Engine>,
    id: i64,
    path: Option<String>,
) -> Result<()> {
    let hash = match path {
        Some(path) => Some(store_picture(Path::new(&path), &paths.covers)?),
        None => None,
    };
    {
        let mut conn = db.lock();
        let tx = conn.transaction()?;
        edits::set_custom_cover(&tx, id, hash)?;
        library::prune_orphans(&tx)?;
        tx.commit()?;
        scanner::clean_cover_cache(&conn, &paths.covers)?;
    }
    changed(&app, &db, &engine)
}

fn store_picture(path: &Path, cover_dir: &Path) -> Result<String> {
    let size = fs::metadata(path)?.len();
    if size > MAX_COVER_BYTES {
        return Err(Error::Invalid(
            "the picture is too large (over 50 MB)".into(),
        ));
    }
    let bytes = fs::read(path)?;
    let stored = covers::store(&bytes, cover_dir)
        .map_err(|_| Error::Invalid("the file is not a picture Onda can read".into()))?;
    Ok(stored.hash)
}

/// Runs an edit, then tidies up what it may have changed: artists left without
/// tracks, and which MP3s a FLAC hides (titles and numbers decide that).
fn in_transaction(db: &Db, edit: impl FnOnce(&Connection) -> Result<()>) -> Result<()> {
    let mut conn = db.lock();
    let tx = conn.transaction()?;
    edit(&tx)?;
    library::prune_orphans(&tx)?;
    let prefer_flac = settings::get_or(&tx, scanner::SETTING_PREFER_FLAC, true)?;
    library::apply_prefer_flac(&tx, prefer_flac)?;
    tx.commit()?;
    Ok(())
}

/// Tells the views to reload and gives the queue the edited details.
fn changed(app: &AppHandle, db: &Db, engine: &Engine) -> Result<()> {
    let ids = engine
        .queue()
        .entries
        .iter()
        .map(|e| e.track.id)
        .collect::<Vec<_>>();
    if !ids.is_empty() {
        let tracks = library::tracks_by_ids(&db.lock(), &ids)?;
        engine.send(Command::Refresh(tracks));
    }
    let _ = app.emit(scanner::EVENT_CHANGED, ());
    Ok(())
}
