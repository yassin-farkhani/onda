// Typed wrappers for the library commands and events. Mirrors the Rust DTOs
// in src-tauri/src/db/library.rs, src-tauri/src/library/scanner.rs,
// src-tauri/src/library/watcher.rs and src-tauri/src/commands/library.rs.

import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Format = "flac" | "mp3";

export interface Folder {
  id: number;
  path: string;
  addedAt: number;
}

export interface FolderSummary extends Folder {
  albums: number;
  tracks: number;
}

export interface LibraryStats {
  albums: number;
  tracks: number;
  bytes: number;
}

export type ScanPhase = "listing" | "reading" | "done";

export interface ScanProgress {
  folderId: number;
  path: string;
  phase: ScanPhase;
  processed: number;
  total: number;
  albumsFound: number;
  skipped: number;
}

export interface Skipped {
  path: string;
  reason: string;
}

export interface ScanStatus {
  current: ScanProgress | null;
  queued: number[];
  skipped: Skipped[];
}

export interface WatchStatus {
  enabled: boolean;
  /** Folders being watched. One that is not available (an unplugged drive) is missing. */
  folders: number[];
}

export const pickFolder = () => invoke<string | null>("pick_folder");
/** Makes `path` the library folder, replacing the previous one. */
export const setLibraryFolder = (path: string) => invoke<Folder>("set_library_folder", { path });
export const listFolders = () => invoke<FolderSummary[]>("list_folders");
export const removeFolder = (id: number) => invoke<void>("remove_folder", { id });
export const rescan = (id?: number) => invoke<void>("rescan", { id: id ?? null });
export const scanStatus = () => invoke<ScanStatus>("scan_status");
export const libraryStats = () => invoke<LibraryStats>("library_stats");
export const watchStatus = () => invoke<WatchStatus>("watch_status");

export type AlbumSort = "recentlyAdded" | "title" | "artist" | "year";

export interface AlbumSummary {
  id: number;
  title: string;
  artist: string;
  artistId: number;
  year: number | null;
  /** FLAC if any track of the album is FLAC. */
  format: Format;
  trackCount: number;
  durationMs: number;
  coverHash: string | null;
  /** Unix seconds. */
  addedAt: number;
}

export interface Track {
  id: number;
  path: string;
  title: string;
  artist: string;
  /** null for an unassigned track (right in the library folder). */
  albumId: number | null;
  album: string | null;
  albumArtist: string;
  trackNumber: number | null;
  discNumber: number | null;
  year: number | null;
  durationMs: number;
  format: Format;
  sampleRate: number | null;
  bitDepth: number | null;
  /** kbps */
  bitrate: number | null;
  size: number;
  addedAt: number;
  coverHash: string | null;
}

export interface AlbumDetail {
  album: AlbumSummary;
  tracks: Track[];
}

export interface ArtistSummary {
  id: number;
  name: string;
  albumCount: number;
  trackCount: number;
  coverHash: string | null;
}

export const listAlbums = (sort: AlbumSort, artistId?: number) =>
  invoke<AlbumSummary[]>("list_albums", { sort, artistId: artistId ?? null });
export const album = (id: number) => invoke<AlbumDetail>("album", { id });
export const listArtists = () => invoke<ArtistSummary[]>("list_artists");
export const listTracks = (sort: AlbumSort) => invoke<Track[]>("list_tracks", { sort });
export const unassignedTracks = () => invoke<Track[]>("unassigned_tracks");
export const coverDir = () => invoke<string>("cover_dir");

export const onScanProgress = (handler: (p: ScanProgress) => void): Promise<UnlistenFn> =>
  listen<ScanProgress>("library://scan-progress", (e) => handler(e.payload));

export const onLibraryChanged = (handler: () => void): Promise<UnlistenFn> =>
  listen("library://changed", () => handler());

/** Asset-protocol URL of a cached cover thumbnail (see covers.rs for the file names). */
export const coverUrl = (dir: string, hash: string, size: 300 | 600) =>
  convertFileSrc(`${dir}\\${hash}-${size}.jpg`);
