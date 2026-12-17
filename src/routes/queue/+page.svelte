<script lang="ts">
  import Icon from "#lib/components/Icon.svelte";
  import Cover from "#lib/components/Cover.svelte";
  import PageTitle from "#lib/components/PageTitle.svelte";
  import { formatTime } from "#lib/format.ts";
  import { nowPlaying, queueNext } from "#lib/placeholder.ts";
</script>

<header class="head">
  <div>
    <PageTitle>Queue</PageTitle>
    <p class="meta">14 tracks · 58 min left</p>
  </div>
  <div class="buttons">
    <button type="button" class="onda-btn">Save as playlist</button>
    <button type="button" class="onda-btn">Clear</button>
  </div>
</header>

<section class="block" aria-labelledby="now-label">
  <h2 id="now-label" class="section-label">Now playing</h2>
  <div class="row current">
    <span class="thumb"><Cover art={nowPlaying.art} /></span>
    <span class="main">
      <span class="title">{nowPlaying.title}</span>
      <span class="artist">{nowPlaying.artist}</span>
    </span>
    <span class="album">Overpass Hymn</span>
    <span class="time">{formatTime(nowPlaying.position)} / {formatTime(nowPlaying.duration)}</span>
  </div>
</section>

<section class="block" aria-labelledby="next-label">
  <div class="next-head">
    <h2 id="next-label" class="section-label">Next from Late night drive</h2>
    <span class="hint">drag to reorder</span>
  </div>
  <ol class="list" aria-labelledby="next-label">
    {#each queueNext as track (track.id)}
      <li class="row">
        <span class="handle" aria-hidden="true"><Icon name="drag" size={20} /></span>
        <span class="thumb"><Cover art={track.art} /></span>
        <span class="main">
          <span class="title">{track.title}</span>
          <span class="artist">{track.artist}</span>
        </span>
        <span class="album">{track.album}</span>
        <span class="time">{formatTime(track.seconds)}</span>
        <button type="button" class="onda-btn onda-btn--icon" aria-label="Remove {track.title} from queue">
          <Icon name="close" size={20} />
        </button>
      </li>
    {/each}
  </ol>
</section>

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
  .buttons {
    display: flex;
    gap: var(--space-3);
  }

  .block + .block {
    margin-top: var(--space-6);
  }
  .block > .section-label {
    margin-bottom: var(--space-3);
  }
  .next-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    padding-bottom: var(--space-2);
    border-bottom: var(--stroke-1) solid var(--ink);
  }
  .hint {
    font: 400 12px/16px var(--font-mono);
    color: var(--text-muted);
  }

  .row {
    display: grid;
    grid-template-columns: 24px 48px minmax(0, 3fr) minmax(0, 2fr) 72px 44px;
    align-items: center;
    gap: var(--space-4);
    min-height: 64px;
    padding: var(--space-2) var(--space-3);
    border: var(--stroke-2) solid transparent;
    border-radius: var(--radius-1);
  }
  .list .row:hover {
    background: var(--surface-2);
  }
  .row.current {
    grid-template-columns: 48px minmax(0, 3fr) minmax(0, 2fr) 120px;
    background: var(--surface);
    border-color: var(--ink);
    box-shadow: var(--shadow-1);
  }
  .handle {
    color: var(--text-muted);
    cursor: grab;
  }
  .thumb {
    width: 48px;
    height: 48px;
    overflow: hidden;
    border: var(--stroke-1) solid var(--ink);
  }
  .main {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .title {
    font: 700 15px/20px var(--font-ui);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .current .title {
    color: var(--accent);
  }
  .artist,
  .album {
    font: 400 13px/18px var(--font-ui);
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .time {
    font: 400 12px/16px var(--font-mono);
    color: var(--text-muted);
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  @container main (max-width: 720px) {
    .row {
      grid-template-columns: 24px 48px minmax(0, 1fr) 56px 44px;
    }
    .row.current {
      grid-template-columns: 48px minmax(0, 1fr) 110px;
    }
    .album {
      display: none;
    }
  }
</style>
