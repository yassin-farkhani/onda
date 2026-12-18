// The playlist list for the sidebar and pickers, reloaded on playlists://changed
// and on library://changed (tracks leaving the library leave their playlists too).

import * as api from "#lib/api/playlists.ts";
import { onLibraryChanged } from "#lib/api/library.ts";

class PlaylistsStore {
  list = $state<api.Playlist[]>([]);
  /** Goes up on every change, so an open playlist page knows to reload. */
  version = $state(0);
  error = $state<string | null>(null);
  private started = false;

  async start(): Promise<void> {
    if (this.started) return;
    this.started = true;
    const changed = () => {
      this.version += 1;
      void this.refresh();
    };
    await api.onPlaylistsChanged(changed);
    await onLibraryChanged(changed);
    await this.refresh();
  }

  async refresh(): Promise<void> {
    try {
      this.list = await api.listPlaylists();
      this.error = null;
    } catch (e) {
      this.error = String(e);
    }
  }

  find(id: number): api.Playlist | undefined {
    return this.list.find((p) => p.id === id);
  }
}

export const playlists = new PlaylistsStore();
