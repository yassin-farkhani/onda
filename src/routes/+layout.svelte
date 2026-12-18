<script lang="ts">
  import "#lib/styles/fonts.css";
  import "#lib/styles/tokens.css";
  import "#lib/styles/components.css";
  import "#lib/styles/app.css";

  import { onMount, type Snippet } from "svelte";
  import { page } from "$app/state";
  import { afterNavigate, beforeNavigate } from "$app/navigation";
  import Sidebar from "#lib/components/Sidebar.svelte";
  import PlayerBar from "#lib/components/PlayerBar.svelte";
  import SearchField from "#lib/components/SearchField.svelte";
  import WindowControls from "#lib/components/WindowControls.svelte";
  import ContextMenu from "#lib/components/ContextMenu.svelte";
  import DragGhost from "#lib/components/DragGhost.svelte";
  import PlaylistPicker from "#lib/components/PlaylistPicker.svelte";
  import TrackEditDialog from "#lib/components/TrackEditDialog.svelte";
  import AlbumEditDialog from "#lib/components/AlbumEditDialog.svelte";
  import { topbar } from "#lib/stores/topbar.svelte.ts";
  import { library } from "#lib/stores/library.svelte.ts";
  import { player } from "#lib/stores/player.svelte.ts";
  import { playlists } from "#lib/stores/playlists.svelte.ts";

  let { children }: { children: Snippet } = $props();

  onMount(() => {
    void library.start();
    void player.start();
    void playlists.start();
  });

  // Pages scroll inside .content, not the window, so SvelteKit does not manage
  // their scroll position: start each page at the top, and restore the old
  // position on back/forward.
  let content: HTMLElement | undefined = $state();
  const scrollPositions = new Map<string, number>();
  beforeNavigate(({ from }) => {
    if (from && content) scrollPositions.set(from.url.href, content.scrollTop);
  });
  afterNavigate(({ to, type }) => {
    const saved = type === "popstate" && to ? scrollPositions.get(to.url.href) : undefined;
    // After a frame, so the page (and its virtual lists) has its full height.
    requestAnimationFrame(() => content?.scrollTo({ top: saved ?? 0 }));
  });

  // The first-run screen has no search box and no player bar (first-run.png).
  const firstRun = $derived(page.url.pathname === "/" && library.loaded && library.stats.tracks === 0);
</script>

<div class="onda-root shell" class:no-player={firstRun}>
  <Sidebar />

  <main class="main onda-halftone">
    <!-- The top row doubles as the title bar: its empty space drags the window
         (only direct clicks on elements marked data-tauri-drag-region). -->
    {#if !firstRun}
      <div class="topbar" data-tauri-drag-region>
        <div class="search"><SearchField /></div>
        {#if topbar.actions}
          <div class="actions" data-tauri-drag-region>{@render topbar.actions()}</div>
        {/if}
      </div>
    {/if}
    <!-- Flush with the window corner, like native controls, so a flick of the
         pointer to the top-right corner lands on Close. -->
    <div class="window-corner"><WindowControls /></div>
    <div class="content" bind:this={content}>
      {@render children()}
    </div>
  </main>

  {#if !firstRun}
    <PlayerBar />
  {/if}
  <ContextMenu />
  <DragGhost />
  <PlaylistPicker />
  <TrackEditDialog />
  <AlbumEditDialog />
</div>

<style>
  .shell {
    --window-control-width: 46px;
    --window-controls-width: calc(3 * var(--window-control-width));
    display: grid;
    grid-template-columns: 240px minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr) auto;
    height: 100vh;
    container: shell / inline-size;
  }
  .shell.no-player {
    grid-template-rows: minmax(0, 1fr);
  }
  .shell > :global(.player) {
    grid-column: 1 / -1;
  }
  .main {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  /* Pinned above the scrolling content, so the window controls and the drag
     area stay reachable. Its padding is part of the drag area. */
  .topbar {
    flex: none;
    display: flex;
    align-items: center;
    gap: var(--space-5);
    /* The right padding keeps the screen actions clear of the window controls. */
    padding: var(--space-6) calc(var(--window-controls-width) + var(--space-4)) var(--space-6) 40px;
  }
  .search {
    flex: 1;
    max-width: 560px;
  }
  .actions {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    margin-left: auto;
  }
  .window-corner {
    position: absolute;
    top: 0;
    right: 0;
    z-index: 2;
  }
  .content {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 0 var(--space-6) var(--space-7) 40px;
    container: main / inline-size;
  }
  /* First run has no search row. */
  .main > .window-corner:first-child + .content {
    padding-top: var(--space-6);
  }
</style>
