<script lang="ts">
  import Cover from "./Cover.svelte";
  import { formatTime } from "#lib/format.ts";
  import type { SampleTrack } from "#lib/placeholder.ts";

  let {
    tracks,
    playingId,
    showCover = false,
    showArtist = true,
    showAlbum = true,
    showFormat = true,
    label,
  }: {
    tracks: SampleTrack[];
    playingId?: string;
    showCover?: boolean;
    showArtist?: boolean;
    showAlbum?: boolean;
    showFormat?: boolean;
    label: string;
  } = $props();

  const columns = $derived(
    [
      "40px",
      showCover ? "48px" : null,
      "minmax(0, 3fr)",
      showAlbum ? "minmax(0, 2fr)" : null,
      showFormat ? "72px" : null,
      "56px",
    ]
      .filter(Boolean)
      .join(" "),
  );
</script>

<div class="table" class:has-album={showAlbum} class:has-format={showFormat} style:--columns={columns}>
  <div class="onda-tracks__head" aria-hidden="true">
    <span class="n">#</span>
    {#if showCover}<span></span>{/if}
    <span>Title</span>
    {#if showAlbum}<span class="album">Album</span>{/if}
    {#if showFormat}<span class="format">Format</span>{/if}
    <span class="time">Time</span>
  </div>
  <ol class="onda-tracks" aria-label={label}>
    {#each tracks as track (track.id)}
      {@const playing = track.id === playingId}
      <li class="onda-track" class:is-playing={playing} aria-current={playing ? "true" : undefined}>
        <span class="onda-track__n">{track.n}</span>
        {#if showCover}<span class="thumb"><Cover art={track.art} /></span>{/if}
        <span class="main">
          <span class="onda-track__title">{track.title}</span>
          {#if showArtist}<span class="onda-track__artist">{track.artist}</span>{/if}
        </span>
        {#if showAlbum}<span class="onda-track__album album">{track.album}</span>{/if}
        {#if showFormat}<span class="onda-track__format format">{track.format}</span>{/if}
        <span class="onda-track__time">{formatTime(track.seconds)}</span>
      </li>
    {/each}
  </ol>
</div>

<style>
  .table .onda-tracks__head,
  .table .onda-track {
    grid-template-columns: var(--columns);
  }
  .onda-tracks__head {
    margin-bottom: var(--space-2);
  }
  .onda-tracks__head .n {
    text-align: center;
  }
  .onda-tracks__head .time {
    text-align: right;
  }
  .onda-track {
    min-height: 64px;
  }
  .main {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .thumb {
    width: 44px;
    height: 44px;
    overflow: hidden;
    border: var(--stroke-1) solid var(--ink);
  }

  @container main (max-width: 720px) {
    .table.has-album .onda-tracks__head,
    .table.has-album .onda-track,
    .table.has-format .onda-tracks__head,
    .table.has-format .onda-track {
      grid-template-columns: 40px minmax(0, 1fr) 56px;
    }
    .album,
    .format,
    .thumb,
    .onda-tracks__head > span:empty {
      display: none;
    }
  }
</style>
