//! Playback commands. They hand work to the audio engine and return at once.

use tauri::State;

use crate::db::{Db, library, settings};
use crate::error::{Error, Result};
use crate::player::engine::{Command, Engine, PlayerState, SETTING_VOLUME};

/// Plays `ids` as the queue, starting at `ids[start]`: the album, playlist or
/// list the track was picked from.
#[tauri::command]
pub fn play(
    db: State<'_, Db>,
    engine: State<'_, Engine>,
    ids: Vec<i64>,
    start: usize,
) -> Result<()> {
    let wanted = *ids
        .get(start)
        .ok_or_else(|| Error::Invalid("start is outside the list".into()))?;
    let tracks = library::tracks_by_ids(&db.lock(), &ids)?;
    // Tracks removed since the UI loaded the list are dropped, so find the start again.
    let start = tracks
        .iter()
        .position(|t| t.id == wanted)
        .ok_or(Error::NotFound("track"))?;
    engine.send(Command::Load { tracks, start });
    Ok(())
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
