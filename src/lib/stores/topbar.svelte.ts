import type { Snippet } from "svelte";

// Controls a screen can place in the top bar, next to the global search box
// (for example the view switch and sort menu on Library).
export const topbar = $state<{ actions: Snippet | null }>({ actions: null });

/** Shows `actions` in the top bar while the calling component is mounted. */
export function useTopbarActions(actions: Snippet): void {
  $effect(() => {
    topbar.actions = actions;
    return () => {
      if (topbar.actions === actions) topbar.actions = null;
    };
  });
}
