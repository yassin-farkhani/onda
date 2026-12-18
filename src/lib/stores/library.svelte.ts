// Library state shared by the shell and the screens. Rust owns the data; this
// module mirrors it and refreshes on library events.

import * as api from "#lib/api/library.ts";

class LibraryStore {
  loaded = $state(false);
  folders = $state<api.FolderSummary[]>([]);
  stats = $state<api.LibraryStats>({ albums: 0, tracks: 0, bytes: 0 });
  scan = $state<api.ScanStatus>({ current: null, queued: [], skipped: [] });
  watch = $state<api.WatchStatus>({ enabled: false, folders: [] });
  error = $state<string | null>(null);
  /** Folder of the cached cover thumbnails; null until loaded. */
  coverDir = $state<string | null>(null);
  /** Goes up whenever the library changes, so views know to reload their data. */
  version = $state(0);

  /** True while a folder is being scanned or waits in the queue. */
  scanning = $derived(
    (this.scan.current !== null && this.scan.current.phase !== "done") || this.scan.queued.length > 0,
  );

  private started = false;

  /** Loads everything and subscribes to library events. Safe to call more than once. */
  async start(): Promise<void> {
    if (this.started) return;
    this.started = true;
    await api.onScanProgress((p) => {
      // The worker takes a folder off the queue before scanning it.
      this.scan = { ...this.scan, current: p, queued: this.scan.queued.filter((id) => id !== p.folderId) };
    });
    await api.onLibraryChanged(() => {
      this.version += 1;
      void this.refresh();
    });
    try {
      this.coverDir = await api.coverDir();
    } catch (e) {
      this.error = String(e);
    }
    await this.refresh();
    this.loaded = true;
  }

  /** Cover thumbnail URL, or null when there is no cover (or the cache dir is not known yet). */
  coverSrc(hash: string | null, size: 300 | 600 = 300): string | null {
    return hash && this.coverDir ? api.coverUrl(this.coverDir, hash, size) : null;
  }

  async refresh(): Promise<void> {
    try {
      const [folders, stats, scan, watch] = await Promise.all([
        api.listFolders(),
        api.libraryStats(),
        api.scanStatus(),
        api.watchStatus(),
      ]);
      this.folders = folders;
      this.stats = stats;
      this.scan = scan;
      this.watch = watch;
    } catch (e) {
      this.error = String(e);
    }
  }

  /** Asks for the library folder with the system picker. */
  async pickFolder(): Promise<void> {
    try {
      const path = await api.pickFolder();
      if (path) await this.setFolder(path);
    } catch (e) {
      this.error = String(e);
    }
  }

  /** Makes `path` the library folder (from the picker or a drop), replacing the previous one. */
  async setFolder(path: string): Promise<void> {
    this.error = null;
    try {
      await api.setLibraryFolder(path);
    } catch (e) {
      this.error = String(e);
    }
    await this.refresh();
  }

  async remove(id: number): Promise<void> {
    this.error = null;
    try {
      await api.removeFolder(id);
    } catch (e) {
      this.error = String(e);
    }
    await this.refresh();
  }
}

export const library = new LibraryStore();
