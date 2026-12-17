<script lang="ts">
  import Icon from "#lib/components/Icon.svelte";
  import PageTitle from "#lib/components/PageTitle.svelte";
  import AlbumCard from "#lib/components/AlbumCard.svelte";
  import { albums, nowPlaying } from "#lib/placeholder.ts";
  import { useTopbarActions } from "#lib/stores/topbar.svelte.ts";

  const tabs = ["Albums", "Artists", "Tracks", "Folders"] as const;
  const letters = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".split("");

  let tab = $state<(typeof tabs)[number]>("Albums");
  let view = $state<"grid" | "list">("grid");
  let sort = $state("recent");

  useTopbarActions(actions);
</script>

{#snippet actions()}
  <div class="onda-segmented" role="group" aria-label="Layout">
    <button type="button" aria-label="Grid" aria-pressed={view === "grid"} onclick={() => (view = "grid")}>
      <Icon name="grid" />
    </button>
    <button type="button" aria-label="List" aria-pressed={view === "list"} onclick={() => (view = "list")}>
      <Icon name="list" />
    </button>
  </div>
  <label class="sort">
    <span class="visually-hidden">Sort by</span>
    <select class="onda-btn" bind:value={sort}>
      <option value="recent">Recently added</option>
      <option value="title">Title</option>
      <option value="artist">Artist</option>
      <option value="year">Year</option>
    </select>
    <Icon name="chevron-down" size={20} />
  </label>
{/snippet}

<header class="head">
  <div>
    <PageTitle>Library</PageTitle>
    <p class="meta">12 albums · 148 tracks · 4.1 GB</p>
  </div>
  <div class="onda-tabs" role="tablist" aria-label="Library view">
    {#each tabs as t (t)}
      <button type="button" class="onda-tab" role="tab" aria-selected={tab === t} onclick={() => (tab = t)}>
        <span>{t}</span>
      </button>
    {/each}
  </div>
</header>

<div class="body">
  <ul class="grid" aria-label="Albums">
    {#each albums as album (album.id)}
      <li>
        <AlbumCard
          href="/album/{album.id}"
          title={album.title}
          artist={album.artist}
          year={album.year}
          format={album.format}
          art={album.art}
          isNew={album.isNew}
          isPlaying={album.id === nowPlaying.albumId}
        />
      </li>
    {/each}
  </ul>

  <nav class="rail" aria-label="Jump to letter">
    {#each letters as letter (letter)}
      <button type="button" aria-label="Jump to {letter}">{letter}</button>
    {/each}
  </nav>
</div>

<style>
  .head {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-4);
    margin-bottom: var(--space-6);
  }
  .head .meta {
    margin-top: var(--space-3);
  }

  .sort {
    position: relative;
    display: block;
  }
  .sort select {
    appearance: none;
    padding-right: 44px;
  }
  .sort :global(svg) {
    position: absolute;
    right: 14px;
    top: 50%;
    transform: translateY(-50%);
    pointer-events: none;
  }

  .body {
    display: flex;
    gap: var(--space-4);
  }
  .grid {
    flex: 1;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: var(--space-6) var(--space-5);
    align-content: start;
  }

  .rail {
    position: sticky;
    top: 0;
    display: flex;
    flex-direction: column;
    align-self: flex-start;
  }
  .rail button {
    width: 24px;
    height: 19px;
    padding: 0;
    background: none;
    border: 0;
    font: 400 11px/1 var(--font-mono);
    color: var(--text-muted);
  }
  .rail button:hover {
    color: var(--text);
  }
</style>
