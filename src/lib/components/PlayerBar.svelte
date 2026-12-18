<script lang="ts">
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import Slider from "./Slider.svelte";
  import { formatChip, formatTime } from "#lib/format.ts";
  import { player } from "#lib/stores/player.svelte.ts";
  import { library } from "#lib/stores/library.svelte.ts";
  import { libraryView } from "#lib/stores/libraryView.svelte.ts";

  const track = $derived(player.track);
  const duration = $derived(track ? Math.floor(track.durationMs / 1000) : 0);
  const position = $derived(Math.min(Math.floor(player.positionMs / 1000), duration));
  const volume = $derived(Math.round(player.state.volume * 100));
</script>

<footer class="player" aria-label="Player">
  <div class="track">
    {#if track}
      {@const albumId = track.albumId}
      <a
        class="cover"
        href={albumId === null ? "/" : `/album/${albumId}`}
        aria-label={track.album === null ? "Show unassigned tracks" : `Open album ${track.album}`}
        onclick={() => {
          if (albumId === null) libraryView.tab = "unassigned";
        }}
      >
        <Cover src={library.coverSrc(track.coverHash)} />
      </a>
      <div class="text">
        <p class="title">{track.title}</p>
        {#if player.state.error}
          <p class="artist error" role="status" title={player.state.error}>{player.state.error}</p>
        {:else}
          <p class="artist">{track.artist}</p>
        {/if}
      </div>
    {:else}
      <span class="cover"><Cover /></span>
      <div class="text">
        <p class="title idle">Nothing playing</p>
        <p class="artist">Double-click a track to play it</p>
      </div>
    {/if}
  </div>

  <div class="transport">
    <div class="controls">
      <button
        type="button"
        class="onda-btn onda-btn--icon toggle"
        aria-label="Shuffle"
        aria-pressed={player.state.shuffle}
        onclick={() => player.toggleShuffle()}
      >
        <Icon name="shuffle" />
      </button>
      <button type="button" class="onda-btn onda-btn--icon" aria-label="Previous" disabled={!track} onclick={() => player.previous()}>
        <Icon name="previous" />
      </button>
      <button
        type="button"
        class="onda-play"
        aria-label={player.playing ? "Pause" : "Play"}
        disabled={!track}
        onclick={() => player.toggle()}
      >
        <span class="unslant"><Icon name={player.playing ? "pause" : "play"} size={26} /></span>
      </button>
      <button type="button" class="onda-btn onda-btn--icon" aria-label="Next" disabled={!player.hasNext} onclick={() => player.next()}>
        <Icon name="next" />
      </button>
      <button
        type="button"
        class="onda-btn onda-btn--icon toggle"
        aria-label="Repeat {player.state.repeat}"
        aria-pressed={player.state.repeat !== "off"}
        title="Repeat {player.state.repeat}"
        onclick={() => player.cycleRepeat()}
      >
        <Icon name={player.state.repeat === "one" ? "repeat-one" : "repeat"} />
      </button>
    </div>
    <div class="seek">
      <span class="onda-time">{formatTime(position)}</span>
      <Slider
        value={position}
        max={duration}
        label="Seek"
        valueText="{formatTime(position)} of {formatTime(duration)}"
        disabled={!track}
        oninput={(s) => player.scrub(s * 1000)}
        onchange={(s) => player.commitSeek(s * 1000)}
      />
      <span class="onda-time">{formatTime(duration)}</span>
    </div>
  </div>

  <div class="extras">
    {#if track}<span class="onda-chip">{formatChip(track)}</span>{/if}
    <a class="onda-btn onda-btn--icon" href="/queue" aria-label="Queue"><Icon name="queue" /></a>
    <button
      type="button"
      class="onda-btn onda-btn--icon"
      aria-label={volume === 0 ? "Unmute" : "Mute"}
      onclick={() => player.toggleMute()}
    >
      <Icon name={volume === 0 ? "volume-off" : "volume"} />
    </button>
    <div class="volume">
      <Slider value={volume} label="Volume" valueText="{volume}%" knob="hover" oninput={(v) => player.setVolume(v / 100)} />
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

  .title.idle {
    color: var(--text-muted);
  }
  .artist.error {
    color: var(--danger);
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
  /* On is shown by a dot as well as the accent colour. */
  .toggle {
    position: relative;
  }
  .toggle[aria-pressed="true"]::after {
    content: "";
    position: absolute;
    bottom: 4px;
    left: 50%;
    width: 4px;
    height: 4px;
    background: currentColor;
    transform: translateX(-50%);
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
