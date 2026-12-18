// What the Library screen shows: tab, layout, sort and artist filter, plus the
// data last loaded for them. Kept outside the component so coming back from an
// album page shows the same view at once, then refreshes it.

import * as api from "#lib/api/library.ts";
import { library } from "./library.svelte.ts";

export type LibraryTab = "albums" | "artists" | "tracks" | "unassigned" | "folder";

class LibraryViewStore {
  tab = $state<LibraryTab>("albums");
  layout = $state<"grid" | "list">("grid");
  sort = $state<api.AlbumSort>("recentlyAdded");
  /** Shows only one album artist's albums. */
  artist = $state<{ id: number; name: string } | null>(null);

  albums = $state<api.AlbumSummary[]>([]);
  artists = $state<api.ArtistSummary[]>([]);
  tracks = $state<api.Track[]>([]);
  /** Tracks right in the library folder, which belong to no album. */
  unassigned = $state<api.Track[]>([]);
  error = $state<string | null>(null);

  // What each list was loaded for; reloaded when it no longer matches.
  private loadedFor = { albums: "", artists: "", tracks: "", unassigned: "" };

  showArtist(id: number, name: string) {
    this.artist = { id, name };
    this.tab = "albums";
  }

  /** Loads the data of the current tab if the view or the library changed since. */
  async load(): Promise<void> {
    const tab = this.tab;
    if (tab === "folder") return;
    const key = `${library.version}|${this.sort}|${this.artist?.id ?? ""}`;
    if (this.loadedFor[tab] === key) return;
    this.loadedFor[tab] = key;
    // A slower, older request must not overwrite a newer one.
    const current = () => this.loadedFor[tab] === key;
    try {
      if (tab === "albums") {
        const albums = await api.listAlbums(this.sort, this.artist?.id);
        if (current()) this.albums = albums;
      } else if (tab === "artists") {
        const artists = await api.listArtists();
        if (current()) this.artists = artists;
      } else if (tab === "unassigned") {
        const tracks = await api.unassignedTracks();
        if (current()) this.unassigned = tracks;
      } else {
        const tracks = await api.listTracks(this.sort);
        if (current()) this.tracks = tracks;
      }
      this.error = null;
    } catch (e) {
      if (current()) this.loadedFor[tab] = "";
      this.error = String(e);
    }
  }
}

export const libraryView = new LibraryViewStore();
