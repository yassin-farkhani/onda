// The context menus shared by several screens.

import { album as loadAlbum } from "#lib/api/library.ts";
import { menu } from "#lib/stores/menu.svelte.ts";
import { player } from "#lib/stores/player.svelte.ts";
import { playlistPicker } from "#lib/stores/playlistPicker.svelte.ts";
import type { MenuItem } from "#lib/stores/menu.svelte.ts";

/** Right-click on one or more tracks. `extra` items go last (such as "Remove from playlist"). */
export function openTrackMenu(e: MouseEvent, ids: number[], extra: MenuItem[] = []): void {
  menu.open(e, [
    { label: "Play next", icon: "next", action: () => player.playNext(ids) },
    { label: "Add to queue", icon: "queue", action: () => player.addToQueue(ids) },
    { label: "Add to playlist…", icon: "plus", action: () => playlistPicker.open(ids) },
    ...extra,
  ]);
}

/** Right-click on an album: its tracks are fetched when an item is picked. */
export function openAlbumMenu(e: MouseEvent, albumId: number): void {
  const withTracks = (f: (ids: number[], title: string) => void) => () => {
    loadAlbum(albumId)
      .then((d) => f(d.tracks.map((t) => t.id), d.album.title))
      .catch(player.fail);
  };
  menu.open(e, [
    { label: "Play", icon: "play", action: withTracks((ids, title) => player.play(ids, { context: title })) },
    { label: "Play next", icon: "next", action: withTracks((ids) => player.playNext(ids)) },
    { label: "Add to queue", icon: "queue", action: withTracks((ids) => player.addToQueue(ids)) },
    { label: "Add to playlist…", icon: "plus", action: withTracks((ids) => playlistPicker.open(ids)) },
  ]);
}
