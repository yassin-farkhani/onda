//! Playback and queue commands. They hand work to the audio engine and return
//! at once; the engine reports back through `player://state` and `queue://changed`.

use tauri::{AppHandle, State};

use crate::db::library::Track;
use crate::db::playlists::{self, Playlist};
use crate::db::{Db, library, settings};
use crate::error::{Error, Result};
use crate::player::engine::{Command, Engine, PlayerState, SETTING_VOLUME};
use crate::player::queue::{QueueSnapshot, Repeat};

fn load_tracks(db: &Db, ids: &[i64]) -> Result<Vec<Track>> {
    let tracks = library::tracks_by_ids(&db.lock(), ids)?;
    if tracks.is_empty() {
        return Err(Error::NotFound("track"));
    }
    Ok(tracks)
}

/// Plays `ids` as the queue: the album, playlist or list the tracks were picked
/// from. `start` is a position in `ids`; without it, playback starts at the
/// first track, or a random one when shuffling. `context` names the list
/// ("The Score") for the queue screen.
#[tauri::command]
pub fn play(
    db: State<'_, Db>,
    engine: State<'_, Engine>,
    ids: Vec<i64>,
    start: Option<usize>,
    context: Option<String>,
    shuffle: Option<bool>,
) -> Result<()> {
    let wanted = match start {
        Some(start) => Some(
            *ids.get(start)
                .ok_or_else(|| Error::Invalid("start is outside the list".into()))?,
        ),
        None => None,
    };
    let tracks = load_tracks(&db, &ids)?;
    // Tracks removed since the UI loaded the list are dropped, so find the start again.
    let start = match wanted {
        Some(id) => Some(
            tracks
                .iter()
                .position(|t| t.id == id)
                .ok_or(Error::NotFound("track"))?,
        ),
        None => None,
    };
    engine.send(Command::Load {
        tracks,
        start,
        context,
        shuffle: shuffle.unwrap_or(false),
    });
    Ok(())
}

/// Queues tracks right after the current one.
#[tauri::command]
pub fn play_next(db: State<'_, Db>, engine: State<'_, Engine>, ids: Vec<i64>) -> Result<()> {
    engine.send(Command::PlayNext(load_tracks(&db, &ids)?));
    Ok(())
}

/// Queues tracks at the end.
#[tauri::command]
pub fn add_to_queue(db: State<'_, Db>, engine: State<'_, Engine>, ids: Vec<i64>) -> Result<()> {
    engine.send(Command::Add(load_tracks(&db, &ids)?));
    Ok(())
}

#[tauri::command]
pub fn remove_from_queue(engine: State<'_, Engine>, entry_id: u64) {
    engine.send(Command::Remove(entry_id));
}

/// Moves a queue entry to position `to` in the whole queue.
#[tauri::command]
pub fn move_in_queue(engine: State<'_, Engine>, entry_id: u64, to: usize) {
    engine.send(Command::Move { entry_id, to });
}

/// Empties the queue except for the current track.
#[tauri::command]
pub fn clear_queue(engine: State<'_, Engine>) {
    engine.send(Command::Clear);
}

/// Plays a queue entry.
#[tauri::command]
pub fn jump_to(engine: State<'_, Engine>, entry_id: u64) {
    engine.send(Command::Jump(entry_id));
}

#[tauri::command]
pub fn set_shuffle(engine: State<'_, Engine>, on: bool) {
    engine.send(Command::SetShuffle(on));
}

#[tauri::command]
pub fn set_repeat(engine: State<'_, Engine>, repeat: Repeat) {
    engine.send(Command::SetRepeat(repeat));
}

#[tauri::command]
pub fn queue_state(engine: State<'_, Engine>) -> QueueSnapshot {
    engine.queue()
}

/// Saves the whole queue, in order, as a new playlist.
#[tauri::command]
pub fn save_queue_as_playlist(
    app: AppHandle,
    db: State<'_, Db>,
    engine: State<'_, Engine>,
    name: String,
) -> Result<Playlist> {
    let ids: Vec<i64> = engine.queue().entries.iter().map(|e| e.track.id).collect();
    if ids.is_empty() {
        return Err(Error::Invalid("the queue is empty".into()));
    }
    let playlist = {
        let mut conn = db.lock();
        let playlist = playlists::create(&conn, &name)?;
        playlists::add_tracks(&mut conn, playlist.id, &ids, None)?;
        playlists::get(&conn, playlist.id)?
    };
    super::playlists::changed(&app);
    Ok(playlist)
}

#[tauri::command]
pub fn toggle_playback(engine: State<'_, Engine>) {
    engine.send(Command::Toggle);
}

#[tauri::command]
pub fn seek(engine: State<'_, Engine>, position_ms: u64) {
    engine.send(Command::Seek { position_ms });
}

#[tauri::command]
pub fn next_track(engine: State<'_, Engine>) {
    engine.send(Command::Next);
}

#[tauri::command]
pub fn previous_track(engine: State<'_, Engine>) {
    engine.send(Command::Previous);
}

/// Sets and remembers the volume, 0.0 to 1.0.
#[tauri::command]
pub fn set_volume(db: State<'_, Db>, engine: State<'_, Engine>, volume: f32) -> Result<()> {
    if !volume.is_finite() {
        return Err(Error::Invalid("volume must be a number".into()));
    }
    let volume = volume.clamp(0.0, 1.0);
    engine.send(Command::SetVolume(volume));
    settings::set(&db.lock(), SETTING_VOLUME, &volume)
}

#[tauri::command]
pub fn player_state(engine: State<'_, Engine>) -> PlayerState {
    engine.state()
}
