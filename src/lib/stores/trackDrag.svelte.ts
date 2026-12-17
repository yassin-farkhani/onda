// Dragging tracks: onto a playlist in the sidebar to add them, or within a
// playlist to reorder. Pointer events, because the webview keeps native drag
// and drop for files. A drag starts once the pointer has moved a few pixels,
// so clicks and double-clicks still work.

import { addToPlaylist } from "#lib/api/playlists.ts";
import { player } from "#lib/stores/player.svelte.ts";

const THRESHOLD = 6;

/** What the screen a drag starts on does with it, besides the sidebar drop. */
export interface DragSource {
  move?(e: PointerEvent): void;
  /** Dropped outside a playlist target. */
  drop?(e: PointerEvent): void;
  end?(): void;
}

interface ActiveDrag {
  label: string;
  x: number;
  y: number;
  /** Playlist under the pointer, if any. */
  target: number | null;
}

class TrackDragStore {
  active = $state<ActiveDrag | null>(null);
  private ids: number[] = [];
  private label = "";
  private source: DragSource | undefined;
  private startX = 0;
  private startY = 0;

  /** Call on pointerdown on something that can be dragged. */
  begin(e: PointerEvent, ids: number[], label: string, source?: DragSource): void {
    if (e.button !== 0 || ids.length === 0) return;
    this.ids = ids;
    this.label = label;
    this.source = source;
    this.startX = e.clientX;
    this.startY = e.clientY;
    addEventListener("pointermove", this.move);
    addEventListener("pointerup", this.up);
    addEventListener("pointercancel", this.cancel);
    addEventListener("keydown", this.escape);
  }

  private move = (e: PointerEvent) => {
    if (!this.active) {
      if (Math.hypot(e.clientX - this.startX, e.clientY - this.startY) < THRESHOLD) return;
      document.documentElement.classList.add("is-dragging");
    }
    const el = document.elementFromPoint(e.clientX, e.clientY)?.closest<HTMLElement>("[data-drop-playlist]");
    const target = el ? Number(el.dataset.dropPlaylist) : null;
    this.active = { label: this.label, x: e.clientX, y: e.clientY, target };
    this.source?.move?.(e);
  };

  private up = (e: PointerEvent) => {
    const active = this.active;
    if (active?.target != null) void addToPlaylist(active.target, this.ids).catch(player.fail);
    else if (active) this.source?.drop?.(e);
    // After the drop, so the source still knows where it would land.
    this.finish();
  };

  private cancel = () => this.finish();

  private escape = (e: KeyboardEvent) => {
    if (e.key === "Escape") this.finish();
  };

  private finish() {
    removeEventListener("pointermove", this.move);
    removeEventListener("pointerup", this.up);
    removeEventListener("pointercancel", this.cancel);
    removeEventListener("keydown", this.escape);
    document.documentElement.classList.remove("is-dragging");
    this.source?.end?.();
    this.source = undefined;
    this.active = null;
  }
}

export const trackDrag = new TrackDragStore();
