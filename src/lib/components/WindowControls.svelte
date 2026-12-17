<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
  import * as win from "#lib/api/window.ts";

  let maximized = $state(false);

  onMount(() => {
    let unlisten: (() => void) | undefined;
    let destroyed = false;
    void win.isMaximized().then((m) => (maximized = m));
    void win.onMaximizedChange((m) => (maximized = m)).then((fn) => {
      if (destroyed) fn();
      else unlisten = fn;
    });
    return () => {
      destroyed = true;
      unlisten?.();
    };
  });
</script>

<div class="window-controls">
  <button type="button" class="control" aria-label="Minimize" onclick={() => void win.minimize()}>
    <Icon name="minimize" />
  </button>
  <button
    type="button"
    class="control"
    aria-label={maximized ? "Restore" : "Maximize"}
    onclick={() => void win.toggleMaximize()}
  >
    <Icon name={maximized ? "restore" : "maximize"} />
  </button>
  <button type="button" class="control close" aria-label="Close" onclick={() => void win.close()}>
    <Icon name="close" />
  </button>
</div>

<style>
  .window-controls {
    display: flex;
    flex: none;
  }
  .control {
    display: grid;
    place-items: center;
    width: var(--window-control-width);
    height: 44px;
    padding: 0;
    background: transparent;
    color: var(--text);
    border: 0;
    /* Square, so the hover fills right into the window corner. */
    border-radius: 0;
    cursor: pointer;
  }
  .control:hover {
    background: var(--surface-2);
  }
  /* on-accent on danger: 6.8:1 in dark, 5.4:1 in light. */
  .close:hover {
    background: var(--danger);
    color: var(--on-accent);
  }
</style>
