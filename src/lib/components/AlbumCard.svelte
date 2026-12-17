<script lang="ts">
  import Cover from "./Cover.svelte";

  let {
    href,
    title,
    artist,
    year,
    format,
    art,
    src = null,
    isNew = false,
    isPlaying = false,
    oncontextmenu,
  }: {
    href: string;
    title: string;
    artist: string;
    year: number | null;
    format: string;
    art: number;
    src?: string | null;
    isNew?: boolean;
    isPlaying?: boolean;
    oncontextmenu?: (e: MouseEvent) => void;
  } = $props();
</script>

<a class="onda-album" {href} {oncontextmenu}>
  <div class="onda-album__cover">
    <Cover {art} {src} />
    {#if isPlaying}<span class="onda-tag playing">Now playing</span>{/if}
  </div>
  {#if isNew}<span class="onda-sticker sticker">New</span>{/if}
  <div class="text">
    <p class="onda-album__title">{title}</p>
    <p class="onda-album__artist">{artist}</p>
    <p class="onda-album__meta">{year ? `${year} · ${format}` : format}</p>
  </div>
</a>

<style>
  .text {
    min-width: 0;
  }
  .text p {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .playing {
    position: absolute;
    left: 10px;
    bottom: 10px;
    z-index: 1;
  }
  .sticker {
    position: absolute;
    top: -10px;
    right: -10px;
    z-index: 1;
    transform: rotate(4deg);
  }
</style>
