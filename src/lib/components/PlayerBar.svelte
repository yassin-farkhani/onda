<script lang="ts">
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import Slider from "./Slider.svelte";
  import { formatTime } from "#lib/format.ts";
  import { nowPlaying } from "#lib/placeholder.ts";

  // Local placeholder state until the audio engine drives it (step 7).
  let playing = $state(true);
  let position = $state(nowPlaying.position);
  let volume = $state(Math.round(nowPlaying.volume * 100));
  let shuffle = $state(false);
  let repeat = $state(false);
  let liked = $state(false);
</script>

<footer class="player" aria-label="Player">
  <div class="track">
    <a class="cover" href="/album/{nowPlaying.albumId}" aria-label="Open album {nowPlaying.title}">
      <Cover art={nowPlaying.art} />
    </a>
    <div class="text">
      <p class="title">{nowPlaying.title}</p>
      <p class="artist">{nowPlaying.artist}</p>
    </div>
    <button
      type="button"
      class="onda-btn onda-btn--icon like"
      aria-label="Like"
      aria-pressed={liked}
      onclick={() => (liked = !liked)}
    >
      <Icon name="heart" />
    </button>
  </div>

  <div class="transport">
    <div class="controls">
      <button type="button" class="onda-btn onda-btn--icon" aria-label="Shuffle" aria-pressed={shuffle} onclick={() => (shuffle = !shuffle)}>
        <Icon name="shuffle" />
      </button>
      <button type="button" class="onda-btn onda-btn--icon" aria-label="Previous">
        <Icon name="previous" />
      </button>
      <button type="button" class="onda-play" aria-label={playing ? "Pause" : "Play"} onclick={() => (playing = !playing)}>
        <span class="unslant"><Icon name={playing ? "pause" : "play"} size={26} /></span>
      </button>
      <button type="button" class="onda-btn onda-btn--icon" aria-label="Next">
        <Icon name="next" />
      </button>
      <button type="button" class="onda-btn onda-btn--icon" aria-label="Repeat" aria-pressed={repeat} onclick={() => (repeat = !repeat)}>
        <Icon name="repeat" />
      </button>
    </div>
    <div class="seek">
      <span class="onda-time">{formatTime(position)}</span>
      <Slider
        bind:value={position}
        max={nowPlaying.duration}
        label="Seek"
        valueText="{formatTime(position)} of {formatTime(nowPlaying.duration)}"
      />
      <span class="onda-time">{formatTime(nowPlaying.duration)}</span>
    </div>
  </div>

  <div class="extras">
    <span class="onda-chip">{nowPlaying.format}</span>
    <a class="onda-btn onda-btn--icon" href="/queue" aria-label="Queue"><Icon name="queue" /></a>
    <button type="button" class="onda-btn onda-btn--icon" aria-label="Mute"><Icon name="volume" /></button>
    <div class="volume">
      <Slider bind:value={volume} label="Volume" valueText="{volume}%" knob="hover" />
    </div>
  </div>
</footer>

<style>
  .player {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(320px, 2fr) minmax(0, 1fr);
    align-items: center;
    gap: var(--space-5);
    height: 104px;
    padding: 0 var(--space-5);
    background: var(--surface);
    border-top: var(--stroke-2) solid var(--ink);
  }

  .track {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-width: 0;
  }
  .cover {
    flex: none;
    width: 64px;
    height: 64px;
    overflow: hidden;
    border: var(--stroke-2) solid var(--ink);
    border-radius: var(--radius-1);
    box-shadow: var(--shadow-1);
  }
  .text {
    min-width: 0;
  }
  .title {
    font: 700 15px/20px var(--font-ui);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .artist {
    font: 400 13px/18px var(--font-ui);
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* A liked track shows a solid heart, not only a recoloured outline. */
  .like[aria-pressed="true"] :global(path) {
    fill: currentColor;
  }

  .transport {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
  }
  .controls {
    display: flex;
    align-items: center;
    gap: var(--space-4);
  }
  .onda-play {
    width: 50px;
    height: 50px;
  }
  .unslant {
    display: grid;
    transform: skewX(calc(var(--slant) * -1));
  }
  .seek {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    width: 100%;
    max-width: 560px;
  }

  .extras {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2);
    min-width: 0;
  }
  .extras .onda-chip {
    margin-right: var(--space-2);
    white-space: nowrap;
  }
  .volume {
    width: 96px;
    flex: none;
  }

  @container shell (max-width: 1100px) {
    .extras .onda-chip {
      display: none;
    }
  }
</style>
