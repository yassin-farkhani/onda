// The one context menu of the app. Screens open it with their items; the
// ContextMenu component in the layout draws it.

import type { IconName } from "#lib/components/Icon.svelte";

export interface MenuItem {
  label: string;
  icon?: IconName;
  disabled?: boolean;
  action: () => void;
}

interface OpenMenu {
  x: number;
  y: number;
  items: MenuItem[];
  /** Gets focus back when the menu closes. */
  opener: HTMLElement | null;
}

class MenuStore {
  current = $state<OpenMenu | null>(null);

  /**
   * Opens at the pointer for a right-click. From the keyboard (menu key or
   * Shift+F10) there is no pointer position, so it opens at the focused element.
   */
  open(e: MouseEvent, items: MenuItem[]): void {
    e.preventDefault();
    const opener = e.currentTarget instanceof HTMLElement ? e.currentTarget : null;
    let { clientX: x, clientY: y } = e;
    if (x === 0 && y === 0 && opener) {
      const r = opener.getBoundingClientRect();
      x = r.left + 24;
      y = r.top + r.height / 2;
    }
    this.current = { x, y, items, opener };
  }

  close(restoreFocus = true): void {
    const opener = this.current?.opener;
    this.current = null;
    if (restoreFocus) opener?.focus();
  }
}

export const menu = new MenuStore();
