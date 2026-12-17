// Player and queue state mirrored from the audio engine, which sends the
// player state about four times a second while playing and the queue when it
// changes. Commands go straight to Rust; the UI follows the events.

import * as api from "#lib/api/player.ts";
import type { Playlist } from "#lib/api/playlists.ts";

const REPEAT_ORDER: api.Repeat[] = ["off", "all", "one"];

class PlayerStore {
  state = $state<api.PlayerState>({
    track: null,
    playing: false,
    positionMs: 0,
    volume: 0.7,
    index: null,
    length: 0,
    shuffle: false,
    repeat: "off",
    error: null,
  });
  queue = $state<api.QueueState>({ entries: [], index: null, context: null, shuffle: false, repeat: "off" });

  track = $derived(this.state.track);
  playing = $derived(this.state.playing);
  hasNext = $derived(
    this.state.index !== null && (this.state.index + 1 < this.state.length || this.state.repeat !== "off"),
  );
  /** Entries after the current one. */
  upcoming = $derived(this.queue.index === null ? this.queue.entries : this.queue.entries.slice(this.queue.index + 1));

  /** While the seek bar is dragged, the knob follows the pointer, not the engine. */
  seeking = $state<number | null>(null);
  positionMs = $derived(this.seeking ?? this.state.positionMs);

  /** Volume before muting, to restore on unmute. */
  private unmuted = 0.7;
  private started = false;

  async start(): Promise<void> {
    if (this.started) return;
    this.started = true;
    await api.onPlayerState((s) => {
      this.state = s;
    });
    await api.onQueueChanged((q) => {
      this.queue = q;
    });
    try {
      [this.state, this.queue] = await Promise.all([api.playerState(), api.queueState()]);
    } catch (e) {
      this.fail(e);
    }
  }

  /** Plays a list (album, playlist, all tracks) as the new queue. */
  play(ids: number[], options: api.PlayOptions = {}): void {
    void api.play(ids, options).catch(this.fail);
  }

  playNext(ids: number[]): void {
    void api.playNext(ids).catch(this.fail);
  }

  addToQueue(ids: number[]): void {
    void api.addToQueue(ids).catch(this.fail);
  }

  remove(entryId: number): void {
    void api.removeFromQueue(entryId).catch(this.fail);
  }

  /** Moves an entry to position `to` in the whole queue, showing the new order at once. */
  move(entryId: number, to: number): void {
    const entries = [...this.queue.entries];
    const from = entries.findIndex((e) => e.id === entryId);
    if (from < 0) return;
    const current = this.queue.index === null ? null : entries[this.queue.index].id;
    const [entry] = entries.splice(from, 1);
    entries.splice(Math.min(to, entries.length), 0, entry);
    const index = current === null ? null : entries.findIndex((e) => e.id === current);
    this.queue = { ...this.queue, entries, index };
    void api.moveInQueue(entryId, to).catch(this.fail);
  }

  clearQueue(): void {
    void api.clearQueue().catch(this.fail);
  }

  jump(entryId: number): void {
    void api.jumpTo(entryId).catch(this.fail);
  }

  toggleShuffle(): void {
    void api.setShuffle(!this.state.shuffle).catch(this.fail);
  }

  /** Off, then all, then one. */
  cycleRepeat(): void {
    const next = REPEAT_ORDER[(REPEAT_ORDER.indexOf(this.state.repeat) + 1) % REPEAT_ORDER.length];
    void api.setRepeat(next).catch(this.fail);
  }

  saveQueueAsPlaylist(name: string): Promise<Playlist> {
    return api.saveQueueAsPlaylist(name);
  }

  toggle(): void {
    void api.togglePlayback().catch(this.fail);
  }

  next(): void {
    void api.nextTrack().catch(this.fail);
  }

  previous(): void {
    void api.previousTrack().catch(this.fail);
  }

  /** Drag in progress: move the knob only. */
  scrub(positionMs: number): void {
    this.seeking = positionMs;
  }

  /** Drag released (or a keyboard step): seek there. */
  commitSeek(positionMs: number): void {
    // Keep showing the target until the engine reports the new position.
    this.state = { ...this.state, positionMs };
    this.seeking = null;
    void api.seek(positionMs).catch(this.fail);
  }

  setVolume(volume: number): void {
    this.state = { ...this.state, volume };
    void api.setVolume(volume).catch(this.fail);
  }

  toggleMute(): void {
    if (this.state.volume > 0) {
      this.unmuted = this.state.volume;
      this.setVolume(0);
    } else {
      this.setVolume(this.unmuted || 0.7);
    }
  }

  /** Shows an error in the player bar. */
  fail = (e: unknown) => {
    this.state = { ...this.state, error: String(e) };
  };
}

export const player = new PlayerStore();
