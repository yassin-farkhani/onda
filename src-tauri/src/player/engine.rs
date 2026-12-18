//! The audio engine. One thread owns the output device, the rodio player and
//! the queue, and takes commands over a channel, so the UI never waits on
//! audio. It publishes `player://state` about four times a second while
//! playing, and `queue://changed` when the queue changes. The queue and the
//! position are saved, so a restart picks up where playback left off.

use std::collections::HashMap;
use std::fs::File;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player};
use rusqlite::Connection;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use super::queue::{Back, Queue, QueueSnapshot, Repeat, SavedQueue};
use crate::db::library::{self, Track};
use crate::db::{Db, settings};

pub const EVENT_STATE: &str = "player://state";
pub const EVENT_QUEUE: &str = "queue://changed";
pub const SETTING_VOLUME: &str = "volume";
pub const DEFAULT_VOLUME: f32 = 0.7;
const SETTING_QUEUE: &str = "queue";
const SETTING_POSITION: &str = "queuePosition";

const TICK: Duration = Duration::from_millis(250);
/// How often the position is saved while playing.
const SAVE_POSITION_EVERY: Duration = Duration::from_secs(5);

#[derive(Debug)]
pub enum Command {
    /// Plays `tracks` as the new queue, starting at `start`.
    Load {
        tracks: Vec<Track>,
        start: Option<usize>,
        context: Option<String>,
        shuffle: bool,
    },
    PlayNext(Vec<Track>),
    /// Newer copies of queued tracks, after their details were edited.
    Refresh(Vec<Track>),
    Add(Vec<Track>),
    Remove(u64),
    Move {
        entry_id: u64,
        to: usize,
    },
    Clear,
    Jump(u64),
    SetShuffle(bool),
    SetRepeat(Repeat),
    Toggle,
    Seek {
        position_ms: u64,
    },
    Next,
    Previous,
    /// 0.0 to 1.0, as the volume slider shows it.
    SetVolume(f32),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerState {
    pub track: Option<Track>,
    pub playing: bool,
    pub position_ms: u64,
    pub volume: f32,
    /// Position of `track` in the queue.
    pub index: Option<usize>,
    pub length: usize,
    pub shuffle: bool,
    pub repeat: Repeat,
    /// Why the last track could not be played, if it could not.
    pub error: Option<String>,
}

/// The queue saved by the last run, ready to hand to [`Engine::start`].
pub struct Restored {
    queue: Queue,
    position_ms: u64,
}

/// Reads the saved queue. A queue that cannot be read starts empty rather
/// than stopping Onda from starting.
pub fn restore(conn: &Connection) -> Restored {
    let saved: SavedQueue = settings::get(conn, SETTING_QUEUE)
        .ok()
        .flatten()
        .unwrap_or_default();
    let position_ms = settings::get_or(conn, SETTING_POSITION, 0u64).unwrap_or(0);
    let tracks: HashMap<i64, Track> = library::tracks_by_ids(conn, &saved.tracks)
        .unwrap_or_default()
        .into_iter()
        .map(|t| (t.id, t))
        .collect();
    let mut queue = Queue::default();
    let same_track = queue.restore(saved, &tracks);
    Restored {
        queue,
        position_ms: if same_track { position_ms } else { 0 },
    }
}

/// Handle kept in Tauri state; the engine thread does the work.
pub struct Engine {
    tx: Sender<Command>,
    state: Arc<Mutex<PlayerState>>,
    queue: Arc<Mutex<QueueSnapshot>>,
}

impl Engine {
    pub fn start(app: AppHandle, volume: f32, restored: Restored) -> Self {
        let (tx, rx) = mpsc::channel();
        let state = Arc::new(Mutex::new(PlayerState::default()));
        let queue = Arc::new(Mutex::new(QueueSnapshot::default()));
        let resume = restored
            .queue
            .current()
            .filter(|_| restored.position_ms > 0)
            .map(|t| (t.id, restored.position_ms));
        let worker = Worker {
            app,
            rx,
            shared: state.clone(),
            shared_queue: queue.clone(),
            queue: restored.queue,
            audio: None,
            loaded: false,
            playing: false,
            volume: volume.clamp(0.0, 1.0),
            error: None,
            resume,
            position_saved: Instant::now(),
        };
        // Fill the shared state before the first command can ask for it.
        worker.publish();
        *lock(&worker.shared_queue) = worker.queue.snapshot();
        let spawned = std::thread::Builder::new()
            .name("onda-audio".into())
            .spawn(move || worker.run());
        if let Err(e) = spawned {
            eprintln!("could not start the audio engine: {e}");
        }
        Self { tx, state, queue }
    }

    pub fn send(&self, command: Command) {
        let _ = self.tx.send(command);
    }

    pub fn state(&self) -> PlayerState {
        lock(&self.state).clone()
    }

    pub fn queue(&self) -> QueueSnapshot {
        lock(&self.queue).clone()
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// Slider position to amplitude. Loudness is roughly logarithmic, so a squared
/// curve makes the slider feel even across its range.
fn amplitude(volume: f32) -> f32 {
    volume * volume
}

struct Audio {
    // Playback stops when the device sink is dropped, so it lives as long as the player.
    _sink: MixerDeviceSink,
    player: Player,
}

struct Worker {
    app: AppHandle,
    rx: Receiver<Command>,
    shared: Arc<Mutex<PlayerState>>,
    shared_queue: Arc<Mutex<QueueSnapshot>>,
    queue: Queue,
    /// Opened on first play, so Onda holds no audio device until it plays something.
    audio: Option<Audio>,
    /// Whether the current track's file is in the player.
    loaded: bool,
    playing: bool,
    volume: f32,
    error: Option<String>,
    /// Where to start a track that is not loaded yet: the restored position,
    /// or a seek made before pressing play. Keyed by track id.
    resume: Option<(i64, u64)>,
    position_saved: Instant,
}

impl Worker {
    fn run(mut self) {
        let mut last_publish = Instant::now();
        loop {
            match self.rx.recv_timeout(TICK) {
                Ok(command) => {
                    self.handle(command);
                    self.sync_queue();
                    self.publish();
                    last_publish = Instant::now();
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            if self.playing && self.audio.as_ref().is_some_and(|a| a.player.empty()) {
                self.on_track_end();
                self.sync_queue();
                self.publish();
                last_publish = Instant::now();
            }
            if self.playing && last_publish.elapsed() >= TICK {
                self.publish();
                last_publish = Instant::now();
            }
            if self.playing && self.position_saved.elapsed() >= SAVE_POSITION_EVERY {
                self.save_position();
            }
        }
    }

    fn handle(&mut self, command: Command) {
        match command {
            Command::Load {
                tracks,
                start,
                context,
                shuffle,
            } => {
                self.queue.set(tracks, start, context, shuffle);
                self.load_current(true);
            }
            Command::PlayNext(tracks) => self.queue.play_next(tracks),
            Command::Refresh(tracks) => self.queue.refresh(&tracks),
            Command::Add(tracks) => self.queue.add(tracks),
            Command::Remove(entry_id) => {
                if self.queue.remove(entry_id) {
                    if self.loaded {
                        self.load_current(self.playing);
                    } else {
                        self.stop();
                    }
                }
            }
            Command::Move { entry_id, to } => self.queue.move_entry(entry_id, to),
            Command::Clear => self.queue.clear(),
            Command::Jump(entry_id) => {
                if self.queue.jump(entry_id) {
                    self.load_current(true);
                }
            }
            Command::SetShuffle(on) => self.queue.set_shuffle(on),
            Command::SetRepeat(repeat) => self.queue.set_repeat(repeat),
            Command::Toggle => {
                if !self.loaded {
                    if self.queue.current().is_some() {
                        self.load_current(true);
                    }
                } else if let Some(audio) = &self.audio {
                    if self.playing {
                        audio.player.pause();
                    } else {
                        audio.player.play();
                    }
                    self.playing = !self.playing;
                    self.save_position();
                }
            }
            Command::Seek { position_ms } => self.seek(position_ms),
            Command::Next => {
                if self.queue.advance(false) {
                    self.load_current(self.playing);
                }
            }
            Command::Previous => match self.queue.back(self.position_ms()) {
                Back::Restart => self.seek(0),
                Back::Moved => self.load_current(self.playing),
            },
            Command::SetVolume(volume) => {
                self.volume = volume.clamp(0.0, 1.0);
                if let Some(audio) = &self.audio {
                    audio.player.set_volume(amplitude(self.volume));
                }
            }
        }
    }

    fn seek(&mut self, position_ms: u64) {
        if !self.loaded {
            // Not playing yet: start from there when play is pressed.
            self.resume = self.queue.current().map(|t| (t.id, position_ms));
        } else if let Some(audio) = &self.audio
            && let Err(e) = audio.player.try_seek(Duration::from_millis(position_ms))
        {
            self.error = Some(format!("cannot seek: {e}"));
        }
        self.save_position();
    }

    fn on_track_end(&mut self) {
        if self.queue.advance(true) {
            self.load_current(true);
        } else {
            // End of the queue: stay on the last track, stopped, ready to play again.
            self.playing = false;
            self.loaded = false;
            self.resume = None;
            self.save_position();
        }
    }

    /// Puts the queue's current track in the player. A file that cannot be
    /// decoded is skipped, moving on through the queue.
    fn load_current(&mut self, play: bool) {
        // A file skipped below keeps its error on show while the next one plays.
        self.error = None;
        loop {
            let Some(track) = self.queue.current() else {
                self.stop();
                return;
            };
            let id = track.id;
            let path = track.path.clone();
            let title = track.title.clone();
            let resume = self
                .resume
                .take()
                .filter(|(t, _)| *t == id)
                .map(|(_, ms)| ms);
            let audio = match self.audio() {
                Ok(audio) => audio,
                Err(e) => {
                    self.error = Some(e);
                    self.stop();
                    return;
                }
            };
            audio.player.clear(); // also pauses
            let decoded = File::open(&path)
                .map_err(|e| e.to_string())
                .and_then(|f| Decoder::try_from(f).map_err(|e| e.to_string()));
            match decoded {
                Ok(source) => {
                    audio.player.append(source);
                    if let Some(ms) = resume {
                        let _ = audio.player.try_seek(Duration::from_millis(ms));
                    }
                    if play {
                        audio.player.play();
                    }
                    self.loaded = true;
                    self.playing = play;
                    return;
                }
                Err(e) => {
                    self.error = Some(format!("cannot play {title}: {e}"));
                    if !self.queue.advance(false) {
                        self.stop();
                        return;
                    }
                }
            }
        }
    }

    fn stop(&mut self) {
        if let Some(audio) = &self.audio {
            audio.player.clear();
        }
        self.loaded = false;
        self.playing = false;
    }

    fn audio(&mut self) -> Result<&Audio, String> {
        if self.audio.is_none() {
            let mut sink = DeviceSinkBuilder::open_default_sink()
                .map_err(|e| format!("no audio output: {e}"))?;
            sink.log_on_drop(false);
            let player = Player::connect_new(sink.mixer());
            player.set_volume(amplitude(self.volume));
            self.audio = Some(Audio {
                _sink: sink,
                player,
            });
        }
        self.audio.as_ref().ok_or_else(|| "no audio output".into())
    }

    fn position_ms(&self) -> u64 {
        match &self.audio {
            Some(audio) if self.loaded => audio.player.get_pos().as_millis() as u64,
            _ => self.resume.map_or(0, |(_, ms)| ms),
        }
    }

    /// Runs `f` on the database, if it is available yet. Saving is best effort:
    /// a failed save must not stop playback.
    fn with_db(&self, f: impl FnOnce(&Connection) -> crate::error::Result<()>) {
        if let Some(db) = self.app.try_state::<Db>()
            && let Err(e) = f(&db.lock())
        {
            eprintln!("could not save the queue: {e}");
        }
    }

    fn save_position(&mut self) {
        let position = self.position_ms();
        self.with_db(|conn| settings::set(conn, SETTING_POSITION, &position));
        self.position_saved = Instant::now();
    }

    /// Tells the UI about a changed queue and saves it.
    fn sync_queue(&mut self) {
        let snapshot = self.queue.snapshot();
        {
            let mut shared = lock(&self.shared_queue);
            if *shared == snapshot {
                return;
            }
            *shared = snapshot.clone();
        }
        let _ = self.app.emit(EVENT_QUEUE, snapshot);
        let saved = self.queue.saved();
        self.with_db(|conn| settings::set(conn, SETTING_QUEUE, &saved));
        self.save_position();
    }

    fn publish(&self) {
        let state = PlayerState {
            track: self.queue.current().cloned(),
            playing: self.playing,
            position_ms: self.position_ms(),
            volume: self.volume,
            index: self.queue.index(),
            length: self.queue.len(),
            shuffle: self.queue.shuffle(),
            repeat: self.queue.repeat(),
            error: self.error.clone(),
        };
        let changed = {
            let mut shared = lock(&self.shared);
            let changed = *shared != state;
            *shared = state.clone();
            changed
        };
        if changed {
            let _ = self.app.emit(EVENT_STATE, state);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::tags::fixtures::{flac_bytes, mp3_bytes, temp_dir};

    /// The STREAMINFO-only fixture plus one silent 4096-sample frame, so a decoder has audio to read.
    fn playable_flac() -> Vec<u8> {
        fn crc8(data: &[u8]) -> u8 {
            data.iter().fold(0u8, |mut crc, &b| {
                crc ^= b;
                for _ in 0..8 {
                    crc = if crc & 0x80 != 0 {
                        (crc << 1) ^ 0x07
                    } else {
                        crc << 1
                    };
                }
                crc
            })
        }
        fn crc16(data: &[u8]) -> u16 {
            data.iter().fold(0u16, |mut crc, &b| {
                crc ^= u16::from(b) << 8;
                for _ in 0..8 {
                    crc = if crc & 0x8000 != 0 {
                        (crc << 1) ^ 0x8005
                    } else {
                        crc << 1
                    };
                }
                crc
            })
        }
        // Sync + fixed blocking, 4096 samples at 44.1 kHz, mono 16-bit, frame 0.
        let mut frame = vec![0xFF, 0xF8, 0xC9, 0x08, 0x00];
        frame.push(crc8(&frame));
        // One CONSTANT subframe with the value 0.
        frame.extend_from_slice(&[0x00, 0x00, 0x00]);
        frame.extend_from_slice(&crc16(&frame).to_be_bytes());
        let mut out = flac_bytes();
        out.extend_from_slice(&frame);
        out
    }

    fn opens(name: &str, bytes: &[u8]) -> bool {
        let path = temp_dir("decode").join(name);
        std::fs::write(&path, bytes).unwrap();
        let file = File::open(&path).unwrap();
        Decoder::try_from(file).is_ok()
    }

    #[test]
    fn decodes_flac_and_mp3_only() {
        assert!(opens("a.flac", &playable_flac()));
        assert!(opens("a.mp3", &mp3_bytes()));
        assert!(!opens("a.wav", b"RIFF\0\0\0\0WAVEnot really"));
    }

    #[test]
    fn volume_curve_is_monotonic_and_bounded() {
        assert_eq!(amplitude(0.0), 0.0);
        assert_eq!(amplitude(1.0), 1.0);
        assert!(amplitude(0.5) < 0.5 && amplitude(0.5) < amplitude(0.6));
    }
}
