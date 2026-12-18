<script lang="ts">
  import { page } from "$app/state";
  import Icon from "#lib/components/Icon.svelte";
  import Cover from "#lib/components/Cover.svelte";
  import PageTitle from "#lib/components/PageTitle.svelte";
  import Panel from "#lib/components/Panel.svelte";
  import TrackTable, { type TrackRowData } from "#lib/components/TrackTable.svelte";
  import { album as loadAlbum, type AlbumDetail } from "#lib/api/library.ts";
  import { library } from "#lib/stores/library.svelte.ts";
  import { libraryView } from "#lib/stores/libraryView.svelte.ts";
  import { player } from "#lib/stores/player.svelte.ts";
  import { openTrackMenu } from "#lib/menus.ts";
  import { playlistPicker } from "#lib/stores/playlistPicker.svelte.ts";
  import { editor } from "#lib/stores/editor.svelte.ts";
  import { trackDrag } from "#lib/stores/trackDrag.svelte.ts";
  import { commonFolder, formatBytes, formatDate, formatQuality, plural } from "#lib/format.ts";

  const id = $derived(Number(page.params.id));
  let detail = $state<AlbumDetail | null>(null);
  let error = $state<string | null>(null);

  $effect(() => {
    // Read from the URL, not `id`: leaving the page changes the URL just before the page closes.
    const albumId = Number(page.params.id);
    if (!Number.isFinite(albumId)) return;
    void library.version;
    // Set when the id changes or the page closes, so a late answer is dropped.
    let stale = false;
    loadAlbum(albumId)
      .then((d) => {
        if (stale) return;
        detail = d;
        error = null;
      })
      .catch((e) => {
        if (stale) return;
        detail = null;
        error = String(e);
      });
    return () => {
      stale = true;
    };
  });

  const album = $derived(detail?.album ?? null);
  const tracks = $derived(detail?.tracks ?? []);
  const multiDisc = $derived(new Set(tracks.map((t) => t.discNumber ?? 1)).size > 1);
  const rows = $derived<TrackRowData[]>(
    tracks.map((t, i) => {
      const n = t.trackNumber ?? i + 1;
      return {
        id: t.id,
        n: multiDisc ? `${t.discNumber ?? 1}-${n}` : n,
        title: t.title,
        artist: t.artist,
        album: t.album ?? "",
        format: "",
        seconds: t.durationMs / 1000,
      };
    }),
  );
  // Shows the track artist only when it differs from the album artist (compilations, features).
  const showArtist = $derived(tracks.some((t) => t.artist !== t.albumArtist));
  const minutes = $derived(Math.round((album?.durationMs ?? 0) / 60000));
  const qualities = $derived([...new Set(tracks.map(formatQuality))].join(", "));
  const bytes = $derived(tracks.reduce((sum, t) => sum + t.size, 0));
  const folder = $derived(commonFolder(tracks.map((t) => t.path)));
  const ids = $derived(tracks.map((t) => t.id));
  const playAt = (index: number) => player.play(ids, { start: index, context: album?.title });
</script>

{#if album}
  <header class="hero">
    <div class="cover"><Cover art={album.id} src={library.coverSrc(album.coverHash, 600)} /></div>
    <div class="info">
      <p class="section-label">Album</p>
      <PageTitle size="lg">{album.title}</PageTitle>
      <a class="artist" href="/" onclick={() => album && libraryView.showArtist(album.artistId, album.artist)}>{album.artist}</a>
      <p class="meta">
        {album.year ? `${album.year} · ` : ""}{plural(album.trackCount, "track")} · {minutes} min
      </p>
      <div class="buttons">
        <button type="button" class="onda-btn onda-btn--primary" disabled={tracks.length === 0} onclick={() => playAt(0)}><span><Icon name="play" size={20} />Play</span></button>
        <button
          type="button"
          class="onda-btn"
          disabled={tracks.length === 0}
          onclick={() => player.play(ids, { shuffle: true, context: album?.title })}
        >
          <Icon name="shuffle" size={20} />Shuffle
        </button>
        <button type="button" class="onda-btn" disabled={tracks.length === 0} onclick={() => playlistPicker.open(ids)}>
          <Icon name="plus" size={20} />Add to playlist
        </button>
        <button type="button" class="onda-btn" onclick={() => album && editor.editAlbum(album.id)}>
          <Icon name="edit" size={20} />Edit
        </button>
      </div>
    </div>
  </header>

  <div class="body">
    <TrackTable
      tracks={rows}
      {showArtist}
      showAlbum={false}
      showFormat={false}
      playingId={player.track?.id}
      onplay={playAt}
      oncontext={(i, e) => openTrackMenu(e, [ids[i]])}
      ondragstart={(i, e) => trackDrag.begin(e, [ids[i]], tracks[i].title)}
      label="Tracks on {album.title}"
    />

    <aside class="details">
      <Panel title="Details">
        <dl>
          <div><dt>Format</dt><dd>{qualities}</dd></div>
          <div><dt>Size</dt><dd>{formatBytes(bytes)}</dd></div>
          <div><dt>Added</dt><dd>{formatDate(album.addedAt)}</dd></div>
          {#if folder}<div><dt>Folder</dt><dd>{folder}</dd></div>{/if}
        </dl>
      </Panel>
    </aside>
  </div>
{:else if error}
  <p class="section-label">Album</p>
  <PageTitle size="lg">Not found</PageTitle>
  <p class="meta missing">This album is no longer in the library. <a href="/">Back to the library</a></p>
{/if}

<style>
  .hero {
    display: flex;
    align-items: flex-start;
    gap: var(--space-6);
    margin-bottom: var(--space-6);
  }
  .cover {
    flex: none;
    width: 200px;
    height: 200px;
    overflow: hidden;
    border: var(--stroke-2) solid var(--ink);
    border-radius: var(--radius-1);
    box-shadow: var(--shadow-3);
  }
  .info {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    min-width: 0;
  }
  .info :global(.page-title) {
    margin: var(--space-1) 0 var(--space-2);
  }
  .artist {
    font: 700 18px/24px var(--font-ui);
    text-underline-offset: 4px;
    text-decoration-thickness: 2px;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    margin-top: var(--space-3);
  }
  .missing {
    margin-top: var(--space-4);
  }

  .body {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 300px;
    align-items: start;
    gap: var(--space-6);
  }
  dl {
    margin: 0;
    display: flex;
    flex-direction: column;
  }
  dl > div {
    padding: var(--space-3) 0;
    border-top: var(--stroke-1) solid var(--ink);
  }
  dt {
    font: 500 13px/18px var(--font-ui);
    color: var(--text-muted);
  }
  dd {
    margin: 2px 0 0;
    font: 400 13px/18px var(--font-mono);
    overflow-wrap: anywhere;
  }

  @container main (max-width: 900px) {
    .body {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @container main (max-width: 640px) {
    .hero {
      flex-direction: column;
    }
  }
</style>
