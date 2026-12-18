//! The play queue: what plays, in what order, and where we are in it.
//!
//! Every entry has its own id, so the same track can be queued twice and the
//! UI can move or remove one copy. Pure logic, no audio or I/O.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::db::library::Track;

/// Going back within this many milliseconds of a track's start goes to the
/// previous track; later, it restarts the current one.
pub const RESTART_THRESHOLD_MS: u64 = 3_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Repeat {
    #[default]
    Off,
    All,
    One,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: u64,
    pub track: Track,
}

/// The queue as the UI sees it (`queue://changed`).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueSnapshot {
    pub entries: Vec<Entry>,
    pub index: Option<usize>,
    /// Where the queue came from ("The Score"), for "Next from …".
    pub context: Option<String>,
    pub shuffle: bool,
    pub repeat: Repeat,
}

/// The queue as stored between runs: track ids rather than whole tracks.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SavedQueue {
    pub tracks: Vec<i64>,
    pub index: Option<usize>,
    pub context: Option<String>,
    pub repeat: Repeat,
    /// Positions in `tracks` in their order before shuffling; `None` when not shuffled.
    pub unshuffled: Option<Vec<usize>>,
}

/// What "previous" should do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Back {
    Restart,
    Moved,
}

#[derive(Debug, Clone)]
pub struct Queue {
    entries: Vec<Entry>,
    index: Option<usize>,
    context: Option<String>,
    repeat: Repeat,
    /// Entry ids in their order before shuffling; `Some` while shuffle is on.
    unshuffled: Option<Vec<u64>>,
    next_id: u64,
    rng: u64,
}

impl Default for Queue {
    fn default() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9e37_79b9_7f4a_7c15);
        Self::with_seed(seed)
    }
}

impl Queue {
    pub fn with_seed(seed: u64) -> Self {
        Self {
            entries: Vec::new(),
            index: None,
            context: None,
            repeat: Repeat::Off,
            unshuffled: None,
            next_id: 1,
            rng: seed | 1,
        }
    }

    fn entries_for(&mut self, tracks: Vec<Track>) -> Vec<Entry> {
        tracks
            .into_iter()
            .map(|track| {
                let id = self.next_id;
                self.next_id += 1;
                Entry { id, track }
            })
            .collect()
    }

    /// xorshift64: plenty for shuffling a playlist, and no extra dependency.
    fn random_below(&mut self, n: usize) -> usize {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng % n as u64) as usize
    }

    /// Replaces the queue with `tracks`, positioned at `start` (clamped). With
    /// `shuffle`, `start` plays first and the rest follow in random order; no
    /// `start` means the first track, or a random one when shuffling.
    pub fn set(
        &mut self,
        tracks: Vec<Track>,
        start: Option<usize>,
        context: Option<String>,
        shuffle: bool,
    ) {
        self.entries = self.entries_for(tracks);
        let len = self.entries.len();
        let start = match start {
            Some(start) => start,
            None if shuffle && len > 0 => self.random_below(len),
            None => 0,
        };
        self.index = (len > 0).then(|| start.min(len - 1));
        self.context = context;
        self.unshuffled = None;
        if shuffle {
            self.set_shuffle(true);
        }
    }

    pub fn current(&self) -> Option<&Track> {
        self.index
            .and_then(|i| self.entries.get(i))
            .map(|e| &e.track)
    }

    pub fn index(&self) -> Option<usize> {
        self.index
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn repeat(&self) -> Repeat {
        self.repeat
    }

    pub fn set_repeat(&mut self, repeat: Repeat) {
        self.repeat = repeat;
    }

    pub fn shuffle(&self) -> bool {
        self.unshuffled.is_some()
    }

    /// Shuffle on: the current track moves to the top and everything else
    /// follows in random order. Off: the order from before comes back, with
    /// the same track still current.
    pub fn set_shuffle(&mut self, on: bool) {
        if on == self.shuffle() {
            return;
        }
        let current_id = self.index.map(|i| self.entries[i].id);
        if on {
            self.unshuffled = Some(self.entries.iter().map(|e| e.id).collect());
            let current = self.index.map(|i| self.entries.remove(i));
            for i in (1..self.entries.len()).rev() {
                let j = self.random_below(i + 1);
                self.entries.swap(i, j);
            }
            if let Some(current) = current {
                self.entries.insert(0, current);
                self.index = Some(0);
            }
        } else if let Some(order) = self.unshuffled.take() {
            let rank: HashMap<u64, usize> =
                order.iter().enumerate().map(|(i, id)| (*id, i)).collect();
            // Entries queued while shuffled have no rank; they go last, in their current order.
            self.entries
                .sort_by_key(|e| rank.get(&e.id).copied().unwrap_or(usize::MAX));
            self.index = current_id.and_then(|id| self.position(id));
        }
    }

    fn position(&self, entry_id: u64) -> Option<usize> {
        self.entries.iter().position(|e| e.id == entry_id)
    }

    /// Queues `tracks` right after the current one. On an empty queue they
    /// become the queue, with the first one current (but not playing).
    pub fn play_next(&mut self, tracks: Vec<Track>) {
        let at = self.index.map_or(self.entries.len(), |i| i + 1);
        let new = self.entries_for(tracks);
        if let (Some(order), Some(i)) = (&mut self.unshuffled, self.index) {
            let current_id = self.entries[i].id;
            let after = order
                .iter()
                .position(|id| *id == current_id)
                .map_or(order.len(), |p| p + 1);
            order.splice(after..after, new.iter().map(|e| e.id));
        }
        self.entries.splice(at..at, new);
        if self.index.is_none() && !self.entries.is_empty() {
            self.index = Some(0);
        }
    }

    /// Queues `tracks` at the end.
    pub fn add(&mut self, tracks: Vec<Track>) {
        let start = self.entries.len();
        let new = self.entries_for(tracks);
        if let Some(order) = &mut self.unshuffled {
            order.extend(new.iter().map(|e| e.id));
        }
        self.entries.extend(new);
        if self.index.is_none() && self.entries.len() > start {
            self.index = Some(start);
        }
    }

    /// Removes an entry. Returns true when it was the current one: the entry
    /// that took its place (the next, or else the previous) is now current.
    pub fn remove(&mut self, entry_id: u64) -> bool {
        let Some(at) = self.position(entry_id) else {
            return false;
        };
        self.entries.remove(at);
        if let Some(order) = &mut self.unshuffled {
            order.retain(|id| *id != entry_id);
        }
        match self.index {
            Some(i) if at < i => {
                self.index = Some(i - 1);
                false
            }
            Some(i) if at == i => {
                self.index = if self.entries.is_empty() {
                    None
                } else {
                    Some(i.min(self.entries.len() - 1))
                };
                true
            }
            _ => false,
        }
    }

    /// Moves an entry so it ends up at position `to` (clamped). The current
    /// track stays current.
    pub fn move_entry(&mut self, entry_id: u64, to: usize) {
        let Some(from) = self.position(entry_id) else {
            return;
        };
        let current_id = self.index.map(|i| self.entries[i].id);
        let entry = self.entries.remove(from);
        let to = to.min(self.entries.len());
        self.entries.insert(to, entry);
        self.index = current_id.and_then(|id| self.position(id));
    }

    /// Leaves only the current track.
    pub fn clear(&mut self) {
        match self.index {
            Some(i) => {
                let current = self.entries.swap_remove(i);
                self.entries = vec![current];
                self.index = Some(0);
            }
            None => self.entries.clear(),
        }
        if self.unshuffled.is_some() {
            self.unshuffled = Some(self.entries.iter().map(|e| e.id).collect());
        }
    }

    /// Makes an entry current. False if there is no such entry.
    pub fn jump(&mut self, entry_id: u64) -> bool {
        match self.position(entry_id) {
            Some(i) => {
                self.index = Some(i);
                true
            }
            None => false,
        }
    }

    /// Moves on. `finished` is true when the track played to its end, which is
    /// when repeat-one replays it; Next always moves. False when nothing follows.
    pub fn advance(&mut self, finished: bool) -> bool {
        let Some(i) = self.index else {
            return false;
        };
        if finished && self.repeat == Repeat::One {
            return true;
        }
        if i + 1 < self.entries.len() {
            self.index = Some(i + 1);
            true
        } else if self.repeat != Repeat::Off {
            self.index = Some(0);
            true
        } else {
            false
        }
    }

    /// Decides what "previous" does at `position_ms` into the current track, and moves there.
    pub fn back(&mut self, position_ms: u64) -> Back {
        match self.index {
            Some(i) if position_ms < RESTART_THRESHOLD_MS => {
                if i > 0 {
                    self.index = Some(i - 1);
                    Back::Moved
                } else if self.repeat != Repeat::Off && self.entries.len() > 1 {
                    self.index = Some(self.entries.len() - 1);
                    Back::Moved
                } else {
                    Back::Restart
                }
            }
            _ => Back::Restart,
        }
    }

    pub fn snapshot(&self) -> QueueSnapshot {
        QueueSnapshot {
            entries: self.entries.clone(),
            index: self.index,
            context: self.context.clone(),
            shuffle: self.shuffle(),
            repeat: self.repeat,
        }
    }

    /// Replaces the queued copies of these tracks (after their details were
    /// edited). The order and the current entry stay as they are.
    pub fn refresh(&mut self, tracks: &[Track]) {
        let by_id: HashMap<i64, &Track> = tracks.iter().map(|t| (t.id, t)).collect();
        for entry in &mut self.entries {
            // SQLite may give the id of a track that left the library to a new
            // one, so the path has to match too.
            if let Some(track) = by_id.get(&entry.track.id)
                && track.path == entry.track.path
            {
                entry.track = (*track).clone();
            }
        }
    }

    /// Track ids in queue order, for saving the queue as a playlist.
    pub fn track_ids(&self) -> Vec<i64> {
        self.entries.iter().map(|e| e.track.id).collect()
    }

    pub fn saved(&self) -> SavedQueue {
        let unshuffled = self
            .unshuffled
            .as_ref()
            .map(|order| order.iter().filter_map(|id| self.position(*id)).collect());
        SavedQueue {
            tracks: self.track_ids(),
            index: self.index,
            context: self.context.clone(),
            repeat: self.repeat,
            unshuffled,
        }
    }

    /// Rebuilds a saved queue. `tracks` holds the tracks still in the library;
    /// the rest are dropped. Returns whether the current track survived.
    pub fn restore(&mut self, saved: SavedQueue, tracks: &HashMap<i64, Track>) -> bool {
        let mut kept = Vec::new();
        // Old position -> new position, for the tracks that are still there.
        let mut moved: HashMap<usize, usize> = HashMap::new();
        for (old, id) in saved.tracks.iter().enumerate() {
            if let Some(track) = tracks.get(id) {
                moved.insert(old, kept.len());
                kept.push(track.clone());
            }
        }
        self.entries = self.entries_for(kept);
        self.context = saved.context;
        self.repeat = saved.repeat;
        let current = saved.index.and_then(|i| moved.get(&i).copied());
        let len = self.entries.len();
        self.index = current.or_else(|| {
            // The current track is gone: continue with the next one that is still there.
            let after = saved.index.map_or(0, |i| i + 1);
            (after..saved.tracks.len())
                .find_map(|i| moved.get(&i).copied())
                .or_else(|| (len > 0).then_some(0))
        });
        self.unshuffled = saved.unshuffled.map(|order| {
            order
                .iter()
                .filter_map(|old| moved.get(old))
                .map(|new| self.entries[*new].id)
                .collect()
        });
        current.is_some()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::db::library::Format;

    pub(crate) fn track(id: i64) -> Track {
        Track {
            id,
            path: format!(r"D:\Music\{id}.flac"),
            title: format!("Track {id}"),
            artist: "Artist".into(),
            album_id: Some(1),
            album: Some("Album".into()),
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

    fn tracks(ids: &[i64]) -> Vec<Track> {
        ids.iter().map(|id| track(*id)).collect()
    }

    fn queue(ids: &[i64], start: usize) -> Queue {
        let mut q = Queue::with_seed(42);
        q.set(tracks(ids), Some(start), Some("Album".into()), false);
        q
    }

    fn order(q: &Queue) -> Vec<i64> {
        q.track_ids()
    }

    fn current(q: &Queue) -> Option<i64> {
        q.current().map(|t| t.id)
    }

    fn entry_id(q: &Queue, track_id: i64) -> u64 {
        q.entries
            .iter()
            .find(|e| e.track.id == track_id)
            .unwrap()
            .id
    }

    #[test]
    fn set_clamps_the_start_and_handles_empty() {
        let mut q = queue(&[1, 2], 7);
        assert_eq!(current(&q), Some(2));
        q.set(Vec::new(), None, None, false);
        assert_eq!((q.current().is_none(), q.index(), q.len()), (true, None, 0));
        assert!(!q.advance(false));
    }

    #[test]
    fn advances_until_the_end_unless_repeating() {
        let mut q = queue(&[1, 2], 0);
        assert!(q.advance(true));
        assert_eq!(current(&q), Some(2));
        assert!(!q.advance(true));
        assert_eq!(q.index(), Some(1));

        q.set_repeat(Repeat::All);
        assert!(q.advance(true));
        assert_eq!(current(&q), Some(1));

        q.set_repeat(Repeat::One);
        assert!(q.advance(true));
        assert_eq!(current(&q), Some(1), "a finished track replays");
        assert!(q.advance(false));
        assert_eq!(current(&q), Some(2), "Next still moves on");
    }

    #[test]
    fn back_restarts_late_in_a_track_or_on_the_first() {
        let mut q = queue(&[1, 2], 1);
        assert_eq!(q.back(RESTART_THRESHOLD_MS), Back::Restart);
        assert_eq!(q.index(), Some(1));
        assert_eq!(q.back(500), Back::Moved);
        assert_eq!(q.back(500), Back::Restart);
        assert_eq!(q.index(), Some(0));
        q.set_repeat(Repeat::All);
        assert_eq!(q.back(500), Back::Moved);
        assert_eq!(current(&q), Some(2), "repeat-all wraps backwards too");
    }

    #[test]
    fn play_next_and_add() {
        let mut q = queue(&[1, 2, 3], 0);
        q.play_next(tracks(&[8, 9]));
        q.add(tracks(&[7]));
        assert_eq!(order(&q), [1, 8, 9, 2, 3, 7]);
        assert_eq!(current(&q), Some(1));

        // The same track can be queued twice, as separate entries.
        q.add(tracks(&[1]));
        assert_eq!(q.len(), 7);
        assert_ne!(q.entries[0].id, q.entries[6].id);

        let mut empty = Queue::with_seed(1);
        empty.add(tracks(&[5]));
        assert_eq!(current(&empty), Some(5));
        let mut empty = Queue::with_seed(1);
        empty.play_next(tracks(&[6]));
        assert_eq!(current(&empty), Some(6));
    }

    #[test]
    fn remove_keeps_or_replaces_the_current_track() {
        let mut q = queue(&[1, 2, 3, 4], 2);
        assert!(!q.remove(entry_id(&q, 1)));
        assert_eq!((order(&q), current(&q)), (vec![2, 3, 4], Some(3)));
        assert!(
            q.remove(entry_id(&q, 3)),
            "removing the current track is reported"
        );
        assert_eq!(current(&q), Some(4), "the next one takes its place");
        assert!(q.remove(entry_id(&q, 4)));
        assert_eq!(current(&q), Some(2), "at the end, the previous one does");
        assert!(q.remove(entry_id(&q, 2)));
        assert_eq!((q.index(), q.len()), (None, 0));
        assert!(!q.remove(999));
    }

    #[test]
    fn move_entry_keeps_the_current_track() {
        let mut q = queue(&[1, 2, 3, 4], 1);
        q.move_entry(entry_id(&q, 4), 0);
        assert_eq!(order(&q), [4, 1, 2, 3]);
        assert_eq!(current(&q), Some(2));
        q.move_entry(entry_id(&q, 2), 99);
        assert_eq!(order(&q), [4, 1, 3, 2]);
        assert_eq!(q.index(), Some(3));
    }

    #[test]
    fn refresh_replaces_queued_copies_only() {
        let mut q = queue(&[1, 2, 1], 1);
        let mut edited = track(1);
        edited.title = "Edited".into();
        // Track 2's id now belongs to another file.
        let mut reused = track(2);
        reused.path = r"D:\Music\other.flac".into();
        reused.title = "Other".into();
        q.refresh(&[edited, reused, track(9)]);
        let titles: Vec<_> = q
            .snapshot()
            .entries
            .into_iter()
            .map(|e| e.track.title)
            .collect();
        assert_eq!(titles, ["Edited", "Track 2", "Edited"]);
        assert_eq!((current(&q), q.len()), (Some(2), 3));
    }

    #[test]
    fn clear_and_jump() {
        let mut q = queue(&[1, 2, 3], 1);
        assert!(q.jump(entry_id(&q, 3)));
        assert_eq!(current(&q), Some(3));
        assert!(!q.jump(999));
        q.clear();
        assert_eq!((order(&q), q.index()), (vec![3], Some(0)));
    }

    #[test]
    fn shuffle_puts_the_current_track_first_and_restores_the_order() {
        let ids: Vec<i64> = (1..=20).collect();
        let mut q = queue(&ids, 4);
        q.set_shuffle(true);
        assert!(q.shuffle());
        assert_eq!((q.index(), current(&q)), (Some(0), Some(5)));
        let mut sorted = order(&q);
        sorted.sort();
        assert_eq!(sorted, ids, "same tracks, each once");
        assert_ne!(order(&q)[1..], ids[..19], "the rest is mixed");

        // Queued while shuffled: Play next follows the current track in both orders.
        q.play_next(tracks(&[99]));
        q.advance(false);
        assert_eq!(current(&q), Some(99));
        q.set_shuffle(false);
        assert_eq!(current(&q), Some(99), "the same track stays current");
        let mut expected: Vec<i64> = (1..=5).collect();
        expected.push(99);
        expected.extend(6..=20);
        assert_eq!(order(&q), expected);
    }

    #[test]
    fn shuffled_play_starts_with_the_chosen_track() {
        let mut q = Queue::with_seed(7);
        q.set(tracks(&[1, 2, 3, 4]), Some(2), None, true);
        assert_eq!((q.index(), current(&q)), (Some(0), Some(3)));
        q.set(tracks(&[1, 2, 3, 4]), None, None, true);
        assert_eq!(q.index(), Some(0));
        assert_eq!(q.len(), 4);
    }

    #[test]
    fn saved_queue_round_trips_and_drops_missing_tracks() {
        let mut q = queue(&[1, 2, 3, 4], 1);
        q.set_repeat(Repeat::All);
        q.set_shuffle(true);
        let saved = q.saved();
        let json = serde_json::to_string(&saved).unwrap();
        let saved: SavedQueue = serde_json::from_str(&json).unwrap();

        let library: HashMap<i64, Track> = tracks(&[1, 2, 3, 4])
            .into_iter()
            .map(|t| (t.id, t))
            .collect();
        let mut back = Queue::with_seed(1);
        assert!(back.restore(saved.clone(), &library));
        assert_eq!((order(&back), back.index()), (order(&q), q.index()));
        assert_eq!((back.repeat(), back.shuffle()), (Repeat::All, true));
        back.set_shuffle(false);
        assert_eq!(order(&back), [1, 2, 3, 4]);

        // Track 2 (current) was deleted from disk: the next surviving one is current.
        let mut library = library;
        library.remove(&2);
        let mut back = Queue::with_seed(1);
        assert!(!back.restore(saved, &library));
        assert_eq!(back.len(), 3);
        assert!(back.current().is_some());
        back.set_shuffle(false);
        assert_eq!(order(&back), [1, 3, 4]);

        // Old or broken settings fall back to an empty queue.
        let empty: SavedQueue = serde_json::from_str("{}").unwrap();
        assert_eq!(empty, SavedQueue::default());
    }
}
