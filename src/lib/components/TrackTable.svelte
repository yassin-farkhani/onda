<script lang="ts" module>
  /** What a row shows. Placeholder tracks and real ones both map to this. */
  export interface TrackRowData {
    id: string | number;
    /** The track, when `id` is something else (a playlist entry). Marks the playing row. */
    trackId?: number;
    /** Track number, or the position in the list. */
    n: number | string;
    title: string;
    artist: string;
    album: string;
    format: string;
    seconds: number;
    /** Placeholder art when there is no cover. */
    art?: number;
    cover?: string | null;
  }
</script>

<script lang="ts">
  import Cover from "./Cover.svelte";
  import VirtualList from "./VirtualList.svelte";
  import { formatTime } from "#lib/format.ts";

  let {
    tracks,
    playingId,
    showCover = false,
    showArtist = true,
    showAlbum = true,
    showFormat = true,
    virtual = false,
    label,
    onplay,
    oncontext,
    ondragstart,
    onmove,
    dropIndex = null,
  }: {
    tracks: TrackRowData[];
    playingId?: string | number;
    showCover?: boolean;
    showArtist?: boolean;
    showAlbum?: boolean;
    showFormat?: boolean;
    /** Render only the rows in view (for long lists). */
    virtual?: boolean;
    label: string;
    /** Double-click or Enter on row `index`. */
    onplay?: (index: number) => void;
    /** Right-click or the menu key on row `index`. */
    oncontext?: (index: number, e: MouseEvent) => void;
    /** Pointer pressed on row `index`: may start dragging it. */
    ondragstart?: (index: number, e: PointerEvent) => void;
    /** Alt+Up or Alt+Down on row `index`, for lists that can be reordered. */
    onmove?: (index: number, delta: -1 | 1) => void;
    /** Where a dragged row would land, drawn as a line before that row. */
    dropIndex?: number | null;
  } = $props();

  // Fixed so the virtual list can place rows without measuring them.
  const ROW_HEIGHT = 64;

  let list: { scrollToIndex(index: number): void } | undefined = $state();
  let rows: HTMLElement | undefined = $state();

  /** The gap between rows nearest to `clientY`, from 0 (before the first) to the row count. */
  export function gapAt(clientY: number): number {
    const top = rows?.getBoundingClientRect().top ?? 0;
    return Math.max(0, Math.min(tracks.length, Math.round((clientY - top) / ROW_HEIGHT)));
  }

  /** In a virtual table, scrolls row `index` to the top. */
  export function scrollToIndex(index: number) {
    list?.scrollToIndex(index);
  }

  // Enter plays; a single click only focuses, as in most players (double-click plays).
  function keydown(e: KeyboardEvent, index: number) {
    if (e.key === "Enter" && onplay) {
      e.preventDefault();
      onplay(index);
    } else if (e.altKey && onmove && (e.key === "ArrowUp" || e.key === "ArrowDown")) {
      e.preventDefault();
      onmove(index, e.key === "ArrowUp" ? -1 : 1);
    }
  }

  const isPlaying = (track: TrackRowData) => playingId !== undefined && (track.trackId ?? track.id) === playingId;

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

{#snippet rowContent(track: TrackRowData, index: number)}
  {@const playing = isPlaying(track)}
  <span class="onda-track__n">{track.n}</span>
  {#if showCover}<span class="thumb"><Cover art={track.art ?? 0} src={track.cover} /></span>{/if}
  <span class="main">
    <span class="onda-track__title">{track.title}</span>
    {#if showArtist}<span class="onda-track__artist">{track.artist}</span>{/if}
  </span>
  {#if showAlbum}<span class="onda-track__album album">{track.album}</span>{/if}
  {#if showFormat}<span class="onda-track__format format">{track.format}</span>{/if}
  <span class="onda-track__time">{formatTime(track.seconds)}</span>
  {#if playing}<span class="visually-hidden">(playing)</span>{/if}
  {#if onplay}
    <!-- A native button over the whole row: focusable, and named for screen readers. -->
    <button
      type="button"
      class="hit"
      aria-label="Play {track.title}"
      data-row={index}
      ondblclick={() => onplay(index)}
      onkeydown={(e) => keydown(e, index)}
      oncontextmenu={(e) => oncontext?.(index, e)}
      onpointerdown={(e) => ondragstart?.(index, e)}
    ></button>
  {/if}
{/snippet}

<div class="table" class:has-album={showAlbum} class:has-format={showFormat} style:--columns={columns}>
  <div class="onda-tracks__head" aria-hidden="true">
    <span class="n">#</span>
    {#if showCover}<span></span>{/if}
    <span>Title</span>
    {#if showAlbum}<span class="album">Album</span>{/if}
    {#if showFormat}<span class="format">Format</span>{/if}
    <span class="time">Time</span>
  </div>
  <div class="rows" bind:this={rows}>
    {#if dropIndex !== null}
      <div class="drop-line" style:top="{dropIndex * ROW_HEIGHT}px" aria-hidden="true"></div>
    {/if}
    {#if virtual}
      <VirtualList bind:this={list} items={tracks} rowHeight={ROW_HEIGHT} {label}>
        {#snippet row(track, index)}
          <div class="onda-track fixed" class:is-playing={isPlaying(track)}>
            {@render rowContent(track, index)}
          </div>
        {/snippet}
      </VirtualList>
    {:else}
      <ol class="onda-tracks" aria-label={label}>
        {#each tracks as track, index (track.id)}
          {@const playing = isPlaying(track)}
          <li class="onda-track" class:is-playing={playing} aria-current={playing ? "true" : undefined}>
            {@render rowContent(track, index)}
          </li>
        {/each}
      </ol>
    {/if}
  </div>
</div>

<style>
  .table .onda-tracks__head,
  .table :global(.onda-track) {
    grid-template-columns: var(--columns);
  }
  .onda-tracks__head {
    margin-bottom: var(--space-2);
  }
  .rows {
    position: relative;
  }
  .drop-line {
    position: absolute;
    left: 0;
    right: 0;
    z-index: 1;
    height: 4px;
    margin-top: -2px;
    background: var(--accent);
    border: var(--stroke-1) solid var(--ink);
    pointer-events: none;
  }
  .onda-tracks__head .n {
    text-align: center;
  }
  .onda-tracks__head .time {
    text-align: right;
  }
  .onda-track {
    min-height: 64px;
    height: 64px;
    box-sizing: border-box;
  }
  .table :global(.onda-track) {
    position: relative;
  }
  .hit {
    position: absolute;
    inset: 0;
    margin: 0;
    padding: 0;
    background: transparent;
    border: 0;
    border-radius: inherit;
    cursor: default;
  }
  .onda-track.fixed {
    height: 100%;
    box-sizing: border-box;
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
    .table.has-album :global(.onda-track),
    .table.has-format .onda-tracks__head,
    .table.has-format :global(.onda-track) {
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
