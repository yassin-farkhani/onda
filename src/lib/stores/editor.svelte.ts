// Which details dialog is open: tracks (one, or several edited together) or
// an album. The dialogs are mounted once, in the layout.

class EditorStore {
  tracks = $state<number[] | null>(null);
  album = $state<number | null>(null);

  editTracks(ids: number[]): void {
    if (ids.length > 0) this.tracks = ids;
  }

  editAlbum(id: number): void {
    this.album = id;
  }

  close(): void {
    this.tracks = null;
    this.album = null;
  }
}

export const editor = new EditorStore();
