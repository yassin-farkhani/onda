<script lang="ts">
  import "#lib/styles/fonts.css";
  import "#lib/styles/tokens.css";
  import "#lib/styles/components.css";
  import "#lib/styles/app.css";

  import { onMount, type Snippet } from "svelte";
  import { page } from "$app/state";
  import Sidebar from "#lib/components/Sidebar.svelte";
  import PlayerBar from "#lib/components/PlayerBar.svelte";
  import SearchField from "#lib/components/SearchField.svelte";
  import { topbar } from "#lib/stores/topbar.svelte.ts";
  import { library } from "#lib/stores/library.svelte.ts";

  let { children }: { children: Snippet } = $props();

  onMount(() => {
    void library.start();
  });

  // The first-run screen has no search box and no player bar (first-run.png).
  const firstRun = $derived(page.url.pathname === "/" && library.loaded && library.stats.tracks === 0);
</script>

<div class="onda-root shell" class:no-player={firstRun}>
  <Sidebar />

  <main class="main onda-halftone">
    {#if !firstRun}
      <div class="topbar">
        <div class="search"><SearchField /></div>
        {#if topbar.actions}
          <div class="actions">{@render topbar.actions()}</div>
        {/if}
      </div>
    {/if}
    {@render children()}
  </main>

  {#if !firstRun}
    <PlayerBar />
  {/if}
</div>

<style>
  .shell {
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
    min-width: 0;
    overflow-y: auto;
    padding: var(--space-6) var(--space-6) var(--space-7) 40px;
    container: main / inline-size;
  }
  .topbar {
    display: flex;
    align-items: center;
    gap: var(--space-5);
    margin-bottom: var(--space-6);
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
</style>
