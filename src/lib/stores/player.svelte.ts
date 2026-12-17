// Player state mirrored from the audio engine, which sends it about four times
// a second while playing. Commands go straight to Rust; the UI follows the events.

import * as api from "#lib/api/player.ts";

class PlayerStore {
  state = $state<api.PlayerState>({
    track: null,
    playing: false,
    positionMs: 0,
    volume: 0.7,
    index: null,
    length: 0,
    error: null,
  });

  track = $derived(this.state.track);
  playing = $derived(this.state.playing);
  hasNext = $derived(this.state.index !== null && this.state.index + 1 < this.state.length);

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
    try {
      this.state = await api.playerState();
    } catch (e) {
      this.state = { ...this.state, error: String(e) };
    }
  }

  /** Plays a list (album, playlist, all tracks) from `start`. */
  play(ids: number[], start: number): void {
    void api.play(ids, start).catch(this.fail);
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

  private fail = (e: unknown) => {
    this.state = { ...this.state, error: String(e) };
  };
}

export const player = new PlayerStore();
