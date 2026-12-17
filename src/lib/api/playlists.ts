// Typed wrappers for the playlist commands and event. Mirrors
// src-tauri/src/db/playlists.rs and src-tauri/src/commands/playlists.rs.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Track } from "./library.ts";

export interface Playlist {
  id: number;
  name: string;
  trackCount: number;
  durationMs: number;
  createdAt: number;
  updatedAt: number;
}

export interface PlaylistEntry {
  /** Unique within the playlist; the same track can be in it twice. */
  entryId: number;
  position: number;
  track: Track;
}

export interface PlaylistDetail {
  playlist: Playlist;
  entries: PlaylistEntry[];
  /** Covers of the first albums, for the mosaic (up to four). */
  covers: string[];
}

export const listPlaylists = () => invoke<Playlist[]>("list_playlists");
export const playlist = (id: number) => invoke<PlaylistDetail>("playlist", { id });
/** Creates a playlist, with `ids` as its first tracks. */
export const createPlaylist = (name: string, ids: number[] = []) => invoke<Playlist>("create_playlist", { name, ids });
export const renamePlaylist = (id: number, name: string) => invoke<void>("rename_playlist", { id, name });
export const deletePlaylist = (id: number) => invoke<void>("delete_playlist", { id });
/** Appends tracks, or inserts them at position `at`. */
export const addToPlaylist = (id: number, ids: number[], at?: number) =>
  invoke<void>("add_to_playlist", { id, ids, at: at ?? null });
export const removeFromPlaylist = (id: number, entryIds: number[]) =>
  invoke<void>("remove_from_playlist", { id, entryIds });
/** Moves an entry so it ends up at position `to`. */
export const moveInPlaylist = (id: number, entryId: number, to: number) =>
  invoke<void>("move_in_playlist", { id, entryId, to });

export const onPlaylistsChanged = (handler: () => void): Promise<UnlistenFn> =>
  listen("playlists://changed", () => handler());
