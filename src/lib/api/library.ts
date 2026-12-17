// Typed wrappers for the library commands and events. Mirrors the Rust DTOs
// in src-tauri/src/db/library.rs, src-tauri/src/library/scanner.rs and
// src-tauri/src/library/watcher.rs.

import { invoke } from "@tauri-apps/api/core";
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
export const addFolder = (path: string) => invoke<Folder>("add_folder", { path });
export const listFolders = () => invoke<FolderSummary[]>("list_folders");
export const removeFolder = (id: number) => invoke<void>("remove_folder", { id });
export const rescan = (id?: number) => invoke<void>("rescan", { id: id ?? null });
export const scanStatus = () => invoke<ScanStatus>("scan_status");
export const libraryStats = () => invoke<LibraryStats>("library_stats");
export const watchStatus = () => invoke<WatchStatus>("watch_status");

export const onScanProgress = (handler: (p: ScanProgress) => void): Promise<UnlistenFn> =>
  listen<ScanProgress>("library://scan-progress", (e) => handler(e.payload));

export const onLibraryChanged = (handler: () => void): Promise<UnlistenFn> =>
  listen("library://changed", () => handler());
