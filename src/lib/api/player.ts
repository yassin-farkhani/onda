// Typed wrappers for the playback and queue commands and their events. Mirrors
// src-tauri/src/player/engine.rs, src-tauri/src/player/queue.rs and
// src-tauri/src/commands/player.rs.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Track } from "./library.ts";

export type Repeat = "off" | "all" | "one";

export interface QueueEntry {
  /** Unique within the queue; the same track can be queued twice. */
  id: number;
  track: Track;
}

export interface QueueState {
  entries: QueueEntry[];
  index: number | null;
  /** Where the queue came from ("The Score"). */
  context: string | null;
  shuffle: boolean;
  repeat: Repeat;
}

export interface Playlist {
  id: number;
  name: string;
  trackCount: number;
  durationMs: number;
  createdAt: number;
  updatedAt: number;
}

export interface PlayerState {
  track: Track | null;
  playing: boolean;
  positionMs: number;
  /** 0 to 1, as the volume slider shows it. */
  volume: number;
  /** Position of `track` in the queue. */
  index: number | null;
  length: number;
  shuffle: boolean;
  repeat: Repeat;
  /** Why the last track could not be played, if it could not. */
  error: string | null;
}

export interface PlayOptions {
  /** Position in `ids` to start at. Default: the first track, or a random one when shuffling. */
  start?: number;
  /** Name of the list, for "Next from …" on the queue screen. */
  context?: string;
  shuffle?: boolean;
}

/** Plays `ids` as the new queue. */
export const play = (ids: number[], { start, context, shuffle }: PlayOptions = {}) =>
  invoke<void>("play", { ids, start: start ?? null, context: context ?? null, shuffle: shuffle ?? false });
export const playNext = (ids: number[]) => invoke<void>("play_next", { ids });
export const addToQueue = (ids: number[]) => invoke<void>("add_to_queue", { ids });
export const removeFromQueue = (entryId: number) => invoke<void>("remove_from_queue", { entryId });
/** Moves an entry to position `to` in the whole queue. */
export const moveInQueue = (entryId: number, to: number) => invoke<void>("move_in_queue", { entryId, to });
/** Empties the queue except for the current track. */
export const clearQueue = () => invoke<void>("clear_queue");
export const jumpTo = (entryId: number) => invoke<void>("jump_to", { entryId });
export const setShuffle = (on: boolean) => invoke<void>("set_shuffle", { on });
export const setRepeat = (repeat: Repeat) => invoke<void>("set_repeat", { repeat });
export const queueState = () => invoke<QueueState>("queue_state");
export const saveQueueAsPlaylist = (name: string) => invoke<Playlist>("save_queue_as_playlist", { name });
export const togglePlayback = () => invoke<void>("toggle_playback");
export const seek = (positionMs: number) => invoke<void>("seek", { positionMs: Math.round(positionMs) });
export const nextTrack = () => invoke<void>("next_track");
export const previousTrack = () => invoke<void>("previous_track");
export const setVolume = (volume: number) => invoke<void>("set_volume", { volume });
export const playerState = () => invoke<PlayerState>("player_state");

export const onQueueChanged = (handler: (q: QueueState) => void): Promise<UnlistenFn> =>
  listen<QueueState>("queue://changed", (e) => handler(e.payload));

export const onPlayerState = (handler: (s: PlayerState) => void): Promise<UnlistenFn> =>
  listen<PlayerState>("player://state", (e) => handler(e.payload));
