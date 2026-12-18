<script lang="ts">
  import Icon from "#lib/components/Icon.svelte";
  import Cover from "#lib/components/Cover.svelte";
  import PageTitle from "#lib/components/PageTitle.svelte";
  import AlbumCard from "#lib/components/AlbumCard.svelte";
  import VirtualList from "#lib/components/VirtualList.svelte";
  import TrackTable, { type TrackRowData } from "#lib/components/TrackTable.svelte";
  import { useTopbarActions } from "#lib/stores/topbar.svelte.ts";
  import { library } from "#lib/stores/library.svelte.ts";
  import { libraryView as view, type LibraryTab } from "#lib/stores/libraryView.svelte.ts";
  import { player } from "#lib/stores/player.svelte.ts";
  import { openAlbumMenu, openTrackMenu } from "#lib/menus.ts";
  import { trackDrag } from "#lib/stores/trackDrag.svelte.ts";
  import { rescan, type AlbumSort, type AlbumSummary, type Track } from "#lib/api/library.ts";
  import { albumLabel, artSeed, formatBytes, formatName, formatShort, formatTime, isNew, plural, railLetter } from "#lib/format.ts";

  const tabs: { id: LibraryTab; label: string }[] = [
    { id: "albums", label: "Albums" },
    { id: "artists", label: "Artists" },
    { id: "tracks", label: "Tracks" },
    { id: "unassigned", label: "Unassigned" },
    { id: "folder", label: "Folder" },
  ];
  const sorts: { id: AlbumSort; label: string }[] = [
    { id: "recentlyAdded", label: "Recently added" },
    { id: "title", label: "Title" },
    { id: "artist", label: "Artist" },
    { id: "year", label: "Year" },
  ];
  const letters = "#ABCDEFGHIJKLMNOPQRSTUVWXYZ".split("");

  // Grid metrics, matching AlbumCard and design/components/AlbumCard.md.
  const CARD_MIN = 150;
  const GAP_X = 24; // --space-5
  const GAP_Y = 32; // --space-6
  const CARD_TEXT = 64; // 10px gap + title, artist and meta lines
  const ROW = 64;

  useTopbarActions(actions);

  $effect(() => {
    // Re-runs when the tab, sort, filter or library version changes.
    void view.tab;
    void view.sort;
    void view.artist;
    void library.version;
    void view.load();
  });

  let gridWidth = $state(0);
  const columns = $derived(Math.max(1, Math.floor((gridWidth + GAP_X) / (CARD_MIN + GAP_X))));
  const cardWidth = $derived(gridWidth > 0 ? (gridWidth - GAP_X * (columns - 1)) / columns : CARD_MIN);
  const albumRows = $derived.by(() => {
    const rows: AlbumSummary[][] = [];
    for (let i = 0; i < view.albums.length; i += columns) rows.push(view.albums.slice(i, i + columns));
    return rows;
  });

  const toRow = (t: Track): TrackRowData => ({
    id: t.id,
    n: t.trackNumber ?? "",
    title: t.title,
    artist: t.artist,
    album: albumLabel(t),
    format: formatShort(t),
    seconds: t.durationMs / 1000,
    art: artSeed(t),
    cover: library.coverSrc(t.coverHash),
  });
  const trackRows = $derived(view.tracks.map(toRow));
  const unassignedRows = $derived(view.unassigned.map(toRow));

  // The A–Z rail: the text each item is filed under, or null when the order is not alphabetical.
  const railKeys = $derived.by((): string[] | null => {
    if (view.tab === "artists") return view.artists.map((a) => a.name);
    const alphabetical = view.sort === "title" || view.sort === "artist";
    if (!alphabetical) return null;
    if (view.tab === "albums") return view.albums.map((a) => (view.sort === "title" ? a.title : a.artist));
    if (view.tab === "tracks") return view.tracks.map((t) => (view.sort === "title" ? t.title : t.albumArtist));
    return null;
  });
  const firstIndex = $derived.by(() => {
    const first = new Map<string, number>();
    railKeys?.forEach((key, i) => {
      const letter = railLetter(key);
      if (!first.has(letter)) first.set(letter, i);
    });
    return first;
  });

  let list: { scrollToIndex(index: number): void } | undefined = $state();
  function jumpTo(letter: string) {
    const index = firstIndex.get(letter);
    if (index === undefined) return;
    const grid = view.tab === "albums" && view.layout === "grid";
    list?.scrollToIndex(grid ? Math.floor(index / columns) : index);
  }

  const meta = $derived(
    `${plural(library.stats.albums, "album")} · ${plural(library.stats.tracks, "track")} · ${formatBytes(library.stats.bytes)}`,
  );
</script>

{#snippet actions()}
  {#if view.tab === "albums"}
    <div class="onda-segmented" role="group" aria-label="Layout">
      <button type="button" aria-label="Grid" aria-pressed={view.layout === "grid"} onclick={() => (view.layout = "grid")}>
        <Icon name="grid" />
      </button>
      <button type="button" aria-label="List" aria-pressed={view.layout === "list"} onclick={() => (view.layout = "list")}>
        <Icon name="list" />
      </button>
    </div>
  {/if}
  {#if view.tab === "albums" || view.tab === "tracks"}
    <label class="sort">
      <span class="visually-hidden">Sort by</span>
      <select class="onda-btn" bind:value={view.sort}>
        {#each sorts as s (s.id)}
          <option value={s.id}>{s.label}</option>
        {/each}
      </select>
      <Icon name="chevron-down" size={20} />
    </label>
  {/if}
{/snippet}

<header class="head">
  <div>
    <PageTitle>Library</PageTitle>
    <p class="meta">{meta}</p>
  </div>
  <div class="onda-tabs" role="tablist" aria-label="Library view">
    {#each tabs as t (t.id)}
      <button type="button" class="onda-tab" role="tab" aria-selected={view.tab === t.id} onclick={() => (view.tab = t.id)}>
        <span>{t.label}</span>
      </button>
    {/each}
  </div>
</header>

{#if view.error}
  <p class="error" role="alert">{view.error}</p>
{/if}

{#if view.tab === "albums" && view.artist}
  <div class="filter">
    <p>Albums by <strong>{view.artist.name}</strong></p>
    <button type="button" class="onda-btn" onclick={() => (view.artist = null)}>
      <Icon name="close" size={20} />Show all albums
    </button>
  </div>
{/if}

<div class="body">
  <div class="list" bind:clientWidth={gridWidth}>
    {#if view.tab === "albums" && view.layout === "grid"}
      <VirtualList
        bind:this={list}
        items={albumRows}
        rowHeight={cardWidth + CARD_TEXT}
        gap={GAP_Y}
        label="Albums"
      >
        {#snippet row(albums)}
          <div class="grid-row" style:--columns={columns}>
            {#each albums as album (album.id)}
              <AlbumCard
                href="/album/{album.id}"
                oncontextmenu={(e) => openAlbumMenu(e, album.id)}
                title={album.title}
                artist={album.artist}
                year={album.year}
                format={formatName(album.format)}
                art={album.id}
                src={library.coverSrc(album.coverHash)}
                isNew={isNew(album.addedAt)}
                isPlaying={player.track?.albumId === album.id}
              />
            {/each}
          </div>
        {/snippet}
      </VirtualList>
    {:else if view.tab === "albums"}
      <VirtualList bind:this={list} items={view.albums} rowHeight={ROW} label="Albums">
        {#snippet row(album)}
          <a class="item album-item" href="/album/{album.id}" oncontextmenu={(e) => openAlbumMenu(e, album.id)}>
            <span class="thumb"><Cover art={album.id} src={library.coverSrc(album.coverHash)} /></span>
            <span class="names">
              <span class="name">{album.title}</span>
              <span class="sub">{album.artist}</span>
            </span>
            <span class="mono">{album.year ?? ""}</span>
            <span class="mono">{formatName(album.format)}</span>
            <span class="mono">{plural(album.trackCount, "track")}</span>
            <span class="mono end">{formatTime(album.durationMs / 1000)}</span>
          </a>
        {/snippet}
      </VirtualList>
    {:else if view.tab === "artists"}
      <VirtualList bind:this={list} items={view.artists} rowHeight={ROW} label="Artists">
        {#snippet row(artist)}
          <button type="button" class="item artist-item" onclick={() => view.showArtist(artist.id, artist.name)}>
            <span class="thumb"><Cover art={artist.id} src={library.coverSrc(artist.coverHash)} /></span>
            <span class="names">
              <span class="name">{artist.name}</span>
              <span class="sub">{plural(artist.albumCount, "album")} · {plural(artist.trackCount, "track")}</span>
            </span>
          </button>
        {/snippet}
      </VirtualList>
    {:else if view.tab === "tracks"}
      <TrackTable
        bind:this={list}
        tracks={trackRows}
        showCover
        virtual
        playingId={player.track?.id}
        onplay={(i) => player.play(view.tracks.map((t) => t.id), { start: i, context: "All tracks" })}
        oncontext={(i, e) => openTrackMenu(e, [view.tracks[i].id])}
        ondragstart={(i, e) => trackDrag.begin(e, [view.tracks[i].id], view.tracks[i].title)}
        label="All tracks"
      />
    {:else if view.tab === "unassigned"}
      {#if view.unassigned.length === 0}
        <p class="empty">
          Nothing here. Files right in your music folder, outside any album folder, show up here.
        </p>
      {:else}
        <TrackTable
          tracks={unassignedRows}
          showCover
          showAlbum={false}
          virtual
          playingId={player.track?.id}
          onplay={(i) => player.play(view.unassigned.map((t) => t.id), { start: i, context: "Unassigned" })}
          oncontext={(i, e) => openTrackMenu(e, [view.unassigned[i].id])}
          ondragstart={(i, e) => trackDrag.begin(e, [view.unassigned[i].id], view.unassigned[i].title)}
          label="Unassigned tracks"
        />
      {/if}
    {:else}
      {#if library.error}<p class="error" role="alert">{library.error}</p>{/if}
      <ul class="folders" aria-label="Music folder">
        {#each library.folders as folder (folder.id)}
          {@const watched = library.watch.folders.includes(folder.id)}
          <li class="folder">
            <Icon name="folder" />
            <span class="names">
              <span class="path">{folder.path}</span>
              <span class="sub">
                {plural(folder.albums, "album")} · {plural(folder.tracks, "track")}{watched ? " · Watching" : ""}
              </span>
            </span>
            <button type="button" class="onda-btn" onclick={() => void rescan(folder.id)}>Rescan</button>
          </li>
        {/each}
      </ul>
      <p class="rule">
        Each folder inside your music folder is one album, and files right in it are unassigned. Folders
        deeper than that are not read.
      </p>
      <button type="button" class="onda-btn onda-btn--primary add" onclick={() => void library.pickFolder()}>
        <span><Icon name="folder" size={20} />Change folder</span>
      </button>
    {/if}
  </div>

  {#if railKeys}
    <nav class="rail" aria-label="Jump to letter">
      {#each letters as letter (letter)}
        {@const enabled = firstIndex.has(letter)}
        <button
          type="button"
          aria-label="Jump to {letter === '#' ? 'numbers and symbols' : letter}"
          disabled={!enabled}
          onclick={() => jumpTo(letter)}>{letter}</button
        >
      {/each}
    </nav>
  {/if}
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
  .error {
    margin-bottom: var(--space-4);
    color: var(--danger);
  }
  .filter {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    margin-bottom: var(--space-5);
    font: 500 15px/22px var(--font-ui);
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
  .list {
    flex: 1;
    min-width: 0;
  }
  .grid-row {
    display: grid;
    grid-template-columns: repeat(var(--columns), minmax(0, 1fr));
    column-gap: var(--space-5);
    height: 100%;
  }

  /* Album list rows, artist rows and folder rows. */
  .item {
    display: grid;
    align-items: center;
    gap: var(--space-3);
    height: 100%;
    width: 100%;
    padding: 0 var(--space-3);
    box-sizing: border-box;
    background: none;
    border: var(--stroke-2) solid transparent;
    border-radius: var(--radius-1);
    color: inherit;
    text-align: left;
    text-decoration: none;
    font: inherit;
    cursor: pointer;
  }
  .item:hover {
    background: var(--surface-2);
  }
  .album-item {
    grid-template-columns: 48px minmax(0, 3fr) 48px 48px 80px 56px;
  }
  .artist-item {
    grid-template-columns: 48px minmax(0, 1fr);
  }
  .thumb {
    width: 44px;
    height: 44px;
    overflow: hidden;
    border: var(--stroke-1) solid var(--ink);
  }
  .names {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .name,
  .path {
    font: 700 15px/20px var(--font-ui);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .path {
    font: 400 13px/18px var(--font-mono);
    overflow-wrap: anywhere;
    white-space: normal;
  }
  .sub {
    font: 400 13px/18px var(--font-ui);
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .mono {
    font: 400 12px/16px var(--font-mono);
    color: var(--text-muted);
  }
  .end {
    text-align: right;
  }

  .empty,
  .rule {
    max-width: 60ch;
    font: 400 15px/22px var(--font-ui);
    color: var(--text-muted);
  }
  .rule {
    margin-bottom: var(--space-5);
  }
  .folders {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    margin-bottom: var(--space-5);
  }
  .folder {
    display: grid;
    grid-template-columns: 24px minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-3) var(--space-4);
    background: var(--surface);
    border: var(--stroke-2) solid var(--ink);
    border-radius: var(--radius-1);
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
    cursor: pointer;
  }
  .rail button:hover:enabled {
    color: var(--text);
  }
  .rail button:disabled {
    opacity: 0.35;
    cursor: default;
  }

  @container main (max-width: 720px) {
    .album-item {
      grid-template-columns: 48px minmax(0, 1fr) 56px;
    }
    .album-item .mono:not(.end) {
      display: none;
    }
  }
</style>
