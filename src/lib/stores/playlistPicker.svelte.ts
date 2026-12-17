// "Add to playlist…": which tracks the picker dialog is adding.

class PlaylistPickerStore {
  ids = $state<number[] | null>(null);

  open(ids: number[]): void {
    if (ids.length > 0) this.ids = ids;
  }

  close(): void {
    this.ids = null;
  }
}

export const playlistPicker = new PlaylistPickerStore();
