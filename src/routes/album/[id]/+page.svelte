<script lang="ts">
  import { page } from "$app/state";
  import Icon from "#lib/components/Icon.svelte";
  import Cover from "#lib/components/Cover.svelte";
  import PageTitle from "#lib/components/PageTitle.svelte";
  import Panel from "#lib/components/Panel.svelte";
  import TrackTable from "#lib/components/TrackTable.svelte";
  import { albums, albumTracks, albumDetails, nowPlaying } from "#lib/placeholder.ts";

  const album = $derived(albums.find((a) => a.id === page.params.id) ?? albums[3]);
  const totalMinutes = Math.round(albumTracks.reduce((sum, t) => sum + t.seconds, 0) / 60);
</script>

<header class="hero">
  <div class="cover"><Cover art={album.art} /></div>
  <div class="info">
    <p class="section-label">Album</p>
    <PageTitle size="lg">{album.title}</PageTitle>
    <a class="artist" href="/search">{album.artist}</a>
    <p class="meta">{album.year} · {albumTracks.length} tracks · {totalMinutes} min</p>
    <div class="buttons">
      <button type="button" class="onda-btn onda-btn--primary"><span><Icon name="play" size={20} />Play</span></button>
      <button type="button" class="onda-btn"><Icon name="shuffle" size={20} />Shuffle</button>
      <button type="button" class="onda-btn"><Icon name="plus" size={20} />Add to playlist</button>
    </div>
  </div>
</header>

<div class="body">
  <TrackTable
    tracks={albumTracks}
    playingId={nowPlaying.trackId}
    showArtist={false}
    showAlbum={false}
    showFormat={false}
    label="Tracks on {album.title}"
  />

  <aside class="details">
    <Panel title="Details">
      <dl>
        <div><dt>Format</dt><dd>{albumDetails.format}</dd></div>
        <div><dt>Source</dt><dd>{albumDetails.source}</dd></div>
        <div><dt>Size</dt><dd>{albumDetails.size}</dd></div>
        <div><dt>Added</dt><dd>{albumDetails.added}</dd></div>
        <div><dt>Folder</dt><dd>{albumDetails.folder}</dd></div>
      </dl>
    </Panel>
  </aside>
</div>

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
