//! The play queue: the tracks of the context being played and where we are in it.

use crate::db::library::Track;

/// Going back within this many milliseconds of a track's start goes to the
/// previous track; later, it restarts the current one.
pub const RESTART_THRESHOLD_MS: u64 = 3_000;

#[derive(Debug, Clone, Default)]
pub struct Queue {
    tracks: Vec<Track>,
    index: Option<usize>,
}

/// What "previous" should do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Back {
    Restart,
    Track(usize),
}

impl Queue {
    /// Replaces the queue with `tracks`, positioned at `start` (clamped).
    pub fn set(&mut self, tracks: Vec<Track>, start: usize) {
        self.index = if tracks.is_empty() {
            None
        } else {
            Some(start.min(tracks.len() - 1))
        };
        self.tracks = tracks;
    }

    pub fn current(&self) -> Option<&Track> {
        self.index.and_then(|i| self.tracks.get(i))
    }

    pub fn index(&self) -> Option<usize> {
        self.index
    }

    pub fn len(&self) -> usize {
        self.tracks.len()
    }

    /// Moves to the next track. Returns false at the end of the queue.
    pub fn advance(&mut self) -> bool {
        match self.index {
            Some(i) if i + 1 < self.tracks.len() => {
                self.index = Some(i + 1);
                true
            }
            _ => false,
        }
    }

    /// Decides what "previous" does at `position_ms` into the current track, and moves there.
    pub fn back(&mut self, position_ms: u64) -> Back {
        match self.index {
            Some(i) if i > 0 && position_ms < RESTART_THRESHOLD_MS => {
                self.index = Some(i - 1);
                Back::Track(i - 1)
            }
            _ => Back::Restart,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::library::Format;

    pub(crate) fn track(id: i64) -> Track {
        Track {
            id,
            path: format!(r"D:\Music\{id}.flac"),
            title: format!("Track {id}"),
            artist: "Artist".into(),
            album_id: 1,
            album: "Album".into(),
            album_artist: "Artist".into(),
            track_number: Some(id as u32),
            disc_number: None,
            year: None,
            duration_ms: 1_000,
            format: Format::Flac,
            sample_rate: None,
            bit_depth: None,
            bitrate: None,
            size: 1,
            added_at: 0,
            cover_hash: None,
        }
    }

    #[test]
    fn set_clamps_the_start_and_handles_empty() {
        let mut q = Queue::default();
        q.set(vec![track(1), track(2)], 7);
        assert_eq!(q.current().map(|t| t.id), Some(2));
        q.set(Vec::new(), 0);
        assert_eq!((q.current().is_none(), q.index(), q.len()), (true, None, 0));
        assert!(!q.advance());
    }

    #[test]
    fn advances_until_the_end() {
        let mut q = Queue::default();
        q.set(vec![track(1), track(2)], 0);
        assert!(q.advance());
        assert_eq!(q.current().map(|t| t.id), Some(2));
        assert!(!q.advance());
        assert_eq!(q.index(), Some(1));
    }

    #[test]
    fn back_restarts_late_in_a_track_or_on_the_first() {
        let mut q = Queue::default();
        q.set(vec![track(1), track(2)], 1);
        assert_eq!(q.back(RESTART_THRESHOLD_MS), Back::Restart);
        assert_eq!(q.index(), Some(1));
        assert_eq!(q.back(500), Back::Track(0));
        assert_eq!(q.back(500), Back::Restart);
        assert_eq!(q.index(), Some(0));
    }
}
