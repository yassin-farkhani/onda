// Typed wrappers for the playback commands and the player event. Mirrors
// src-tauri/src/player/engine.rs and src-tauri/src/commands/player.rs.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Track } from "./library.ts";

export interface PlayerState {
  track: Track | null;
  playing: boolean;
  positionMs: number;
  /** 0 to 1, as the volume slider shows it. */
  volume: number;
  /** Position of `track` in the queue. */
  index: number | null;
  length: number;
  /** Why the last track could not be played, if it could not. */
  error: string | null;
}

/** Plays `ids` as the queue, starting at `ids[start]`. */
export const play = (ids: number[], start: number) => invoke<void>("play", { ids, start });
export const togglePlayback = () => invoke<void>("toggle_playback");
export const seek = (positionMs: number) => invoke<void>("seek", { positionMs: Math.round(positionMs) });
export const nextTrack = () => invoke<void>("next_track");
export const previousTrack = () => invoke<void>("previous_track");
export const setVolume = (volume: number) => invoke<void>("set_volume", { volume });
export const playerState = () => invoke<PlayerState>("player_state");

export const onPlayerState = (handler: (s: PlayerState) => void): Promise<UnlistenFn> =>
  listen<PlayerState>("player://state", (e) => handler(e.payload));
