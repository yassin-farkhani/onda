// Typed wrappers for editing track and album details. Mirrors the Rust DTOs in
// src-tauri/src/db/edits.rs and src-tauri/src/db/library.rs (TagValues).
// Edits live in Onda's database only; the music files are never written.

import { invoke } from "@tauri-apps/api/core";

/** What a file's tags say. */
export interface TagValues {
  title: string;
  artist: string;
  album: string | null;
  albumArtist: string | null;
  trackNumber: number | null;
  discNumber: number | null;
  year: number | null;
}

/**
 * Edited fields. A missing field is not edited (or, in changes, left alone);
 * `null` clears a number on purpose.
 */
export interface TrackEdit {
  title?: string;
  artist?: string;
  trackNumber?: number | null;
  discNumber?: number | null;
  year?: number | null;
}

export interface TrackEditor {
  id: number;
  path: string;
  tags: TagValues;
  edit: TrackEdit;
}

export interface AlbumDetails {
  title: string;
  artist: string;
  year: number | null;
}

export interface AlbumEdit {
  title?: string;
  artist?: string;
  year?: number | null;
  /** Hash of a cover picked in Onda. Read only here: set it with setAlbumCover. */
  cover?: string;
}

export interface AlbumEditor {
  id: number;
  dir: string;
  /** What the tracks say, before edits. */
  original: AlbumDetails;
  edit: AlbumEdit;
  foundCoverHash: string | null;
}

export const trackEditors = (ids: number[]) => invoke<TrackEditor[]>("track_editors", { ids });
/** Applies the same changes to every track in `ids`. */
export const editTracks = (ids: number[], changes: TrackEdit) => invoke<void>("edit_tracks", { ids, changes });
export const albumEditor = (id: number) => invoke<AlbumEditor>("album_editor", { id });
export const editAlbum = (id: number, changes: Omit<AlbumEdit, "cover">) =>
  invoke<void>("edit_album", { id, changes });
export const pickImage = () => invoke<string | null>("pick_image");
/** Shows the picture at `path` as the cover, or the one found on disk again with null. */
export const setAlbumCover = (id: number, path: string | null) => invoke<void>("set_album_cover", { id, path });
