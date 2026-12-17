<script lang="ts">
  import { page } from "$app/state";
  import Icon from "#lib/components/Icon.svelte";
  import Cover from "#lib/components/Cover.svelte";
  import PageTitle from "#lib/components/PageTitle.svelte";
  import TrackTable from "#lib/components/TrackTable.svelte";
  import { playlists, playlistTracks, nowPlaying } from "#lib/placeholder.ts";

  const playlist = $derived(playlists.find((p) => p.id === page.params.id) ?? playlists[0]);
  // The mosaic uses the covers of the first four distinct albums.
  const mosaic = [1, 3, 8, 5];
</script>

<header class="hero">
  <div class="mosaic">
    {#each mosaic as art (art)}
      <div class="tile"><Cover {art} /></div>
    {/each}
  </div>
  <div class="info">
    <p class="section-label">Playlist</p>
    <PageTitle size="lg">{playlist.name}</PageTitle>
    <p class="meta">{playlist.count} tracks · 2 h 41 min · edited today</p>
    <div class="buttons">
      <button type="button" class="onda-btn onda-btn--primary"><span><Icon name="play" size={20} />Play</span></button>
      <button type="button" class="onda-btn"><Icon name="shuffle" size={20} />Shuffle</button>
      <button type="button" class="onda-btn onda-btn--icon" aria-label="More actions"><Icon name="more" /></button>
    </div>
  </div>
</header>

<TrackTable tracks={playlistTracks} playingId={nowPlaying.trackId} showCover label="Tracks in {playlist.name}" />

<style>
  .hero {
    display: flex;
    align-items: flex-start;
    gap: var(--space-6);
    margin-bottom: var(--space-6);
  }
  .mosaic {
    flex: none;
    display: grid;
    grid-template-columns: 1fr 1fr;
    width: 200px;
    height: 200px;
    overflow: hidden;
    border: var(--stroke-2) solid var(--ink);
    border-radius: var(--radius-1);
    box-shadow: var(--shadow-3);
    background: var(--ink);
    gap: var(--stroke-1);
  }
  .tile {
    overflow: hidden;
  }
  .info {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    min-width: 0;
    padding-top: var(--space-2);
  }
  .info :global(.page-title) {
    margin: var(--space-1) 0 var(--space-2);
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    margin-top: var(--space-3);
  }

  @container main (max-width: 640px) {
    .hero {
      flex-direction: column;
    }
  }
</style>
