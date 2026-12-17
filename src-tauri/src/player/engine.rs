//! The audio engine. One thread owns the output device and the rodio player and
//! takes commands over a channel, so the UI never waits on audio. It publishes
//! its state as `player://state`, about four times a second while playing.

use std::fs::File;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use super::queue::{Back, Queue};
use crate::db::library::Track;

pub const EVENT_STATE: &str = "player://state";
pub const SETTING_VOLUME: &str = "volume";
pub const DEFAULT_VOLUME: f32 = 0.7;

const TICK: Duration = Duration::from_millis(250);

#[derive(Debug)]
pub enum Command {
    /// Plays `tracks` as the new queue, starting at `start`.
    Load {
        tracks: Vec<Track>,
        start: usize,
    },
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
    /// Why the last track could not be played, if it could not.
    pub error: Option<String>,
}

/// Handle kept in Tauri state; the engine thread does the work.
pub struct Engine {
    tx: Sender<Command>,
    state: Arc<Mutex<PlayerState>>,
}

impl Engine {
    pub fn start(app: AppHandle, volume: f32) -> Self {
        let (tx, rx) = mpsc::channel();
        let state = Arc::new(Mutex::new(PlayerState {
            volume,
            ..PlayerState::default()
        }));
        let worker = Worker {
            app,
            rx,
            shared: state.clone(),
            queue: Queue::default(),
            audio: None,
            loaded: false,
            playing: false,
            volume: volume.clamp(0.0, 1.0),
            error: None,
        };
        let spawned = std::thread::Builder::new()
            .name("onda-audio".into())
            .spawn(move || worker.run());
        if let Err(e) = spawned {
            eprintln!("could not start the audio engine: {e}");
        }
        Self { tx, state }
    }

    pub fn send(&self, command: Command) {
        let _ = self.tx.send(command);
    }

    pub fn state(&self) -> PlayerState {
        lock(&self.state).clone()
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
    queue: Queue,
    /// Opened on first play, so Onda holds no audio device until it plays something.
    audio: Option<Audio>,
    /// Whether the current track's file is in the player.
    loaded: bool,
    playing: bool,
    volume: f32,
    error: Option<String>,
}

impl Worker {
    fn run(mut self) {
        let mut last_publish = Instant::now();
        loop {
            match self.rx.recv_timeout(TICK) {
                Ok(command) => {
                    self.handle(command);
                    self.publish();
                    last_publish = Instant::now();
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            if self.playing && self.audio.as_ref().is_some_and(|a| a.player.empty()) {
                self.on_track_end();
                self.publish();
                last_publish = Instant::now();
            }
            if self.playing && last_publish.elapsed() >= TICK {
                self.publish();
                last_publish = Instant::now();
            }
        }
    }

    fn handle(&mut self, command: Command) {
        match command {
            Command::Load { tracks, start } => {
                self.queue.set(tracks, start);
                self.load_current(true);
            }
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
                }
            }
            Command::Seek { position_ms } => self.seek(position_ms),
            Command::Next => {
                if self.queue.advance() {
                    self.load_current(self.playing);
                }
            }
            Command::Previous => match self.queue.back(self.position_ms()) {
                Back::Restart => self.seek(0),
                Back::Track(_) => self.load_current(self.playing),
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
            return;
        }
        if let Some(audio) = &self.audio
            && let Err(e) = audio.player.try_seek(Duration::from_millis(position_ms))
        {
            self.error = Some(format!("cannot seek: {e}"));
        }
    }

    fn on_track_end(&mut self) {
        if self.queue.advance() {
            self.load_current(true);
        } else {
            // End of the queue: stay on the last track, stopped, ready to play again.
            self.playing = false;
            self.loaded = false;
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
            let path = track.path.clone();
            let title = track.title.clone();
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
                    if play {
                        audio.player.play();
                    }
                    self.loaded = true;
                    self.playing = play;
                    return;
                }
                Err(e) => {
                    self.error = Some(format!("cannot play {title}: {e}"));
                    if !self.queue.advance() {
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
            _ => 0,
        }
    }

    fn publish(&self) {
        let state = PlayerState {
            track: self.queue.current().cloned(),
            playing: self.playing,
            position_ms: self.position_ms(),
            volume: self.volume,
            index: self.queue.index(),
            length: self.queue.len(),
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
