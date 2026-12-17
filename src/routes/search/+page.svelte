<script lang="ts">
  import Cover from "#lib/components/Cover.svelte";
  import { formatTime } from "#lib/format.ts";
  import { albums, searchSongs, searchArtists } from "#lib/placeholder.ts";

  const filters = ["All", "Songs", "Albums", "Artists", "Playlists"] as const;
  let filter = $state<(typeof filters)[number]>("All");

  const query = "night";
  const top = albums[1];
</script>

<div class="bar">
  <div class="onda-tabs" role="tablist" aria-label="Filter results">
    {#each filters as f (f)}
      <button type="button" class="onda-tab" role="tab" aria-selected={filter === f} onclick={() => (filter = f)}>
        <span>{f}</span>
      </button>
    {/each}
  </div>
  <p class="meta" aria-live="polite">9 results for “{query}”</p>
</div>

<div class="results">
  <section aria-labelledby="top-label">
    <h2 id="top-label" class="section-label">Top result</h2>
    <a class="top" href="/album/{top.id}">
      <span class="top__cover"><Cover art={top.art} /></span>
      <span class="top__info">
        <span class="onda-tag">Album</span>
        <span class="top__title"><mark>Night</mark> Bus Theory</span>
        <span class="top__artist">{top.artist}</span>
        <span class="meta">{top.year} · 10 tracks · {top.format}</span>
      </span>
    </a>
  </section>

  <section aria-labelledby="songs-label">
    <h2 id="songs-label" class="section-label">Songs</h2>
    <ol class="songs">
      {#each searchSongs as song (song.id)}
        <li class="song">
          <span class="thumb"><Cover art={song.art} /></span>
          <span class="song__main">
            <span class="song__title">{song.titleParts[0]}<mark>{song.titleParts[1]}</mark>{song.titleParts[2]}</span>
            <span class="song__sub">{song.artist} · {song.album}</span>
          </span>
          <span class="onda-time">{formatTime(song.seconds)}</span>
        </li>
      {/each}
    </ol>
  </section>

  <section aria-labelledby="artists-label">
    <h2 id="artists-label" class="section-label">Artists</h2>
    <ul class="cards">
      {#each searchArtists as artist (artist.name)}
        <li class="card">
          <span class="avatar" class:yellow={artist.tone === "yellow"} aria-hidden="true">{artist.initials}</span>
          <span class="card__main">
            <span class="card__title">
              {#if "match" in artist}<mark>{artist.match}</mark>{artist.name.slice(artist.match.length)}{:else}{artist.name}{/if}
            </span>
            <span class="meta">{artist.meta}</span>
          </span>
        </li>
      {/each}
    </ul>
  </section>

  <section aria-labelledby="playlists-label">
    <h2 id="playlists-label" class="section-label">Playlists</h2>
    <ul class="cards">
      <li>
        <a class="card" href="/playlist/late-night-drive">
          <span class="mini-mosaic" aria-hidden="true">
            {#each [1, 3, 8, 5] as art (art)}<span><Cover {art} /></span>{/each}
          </span>
          <span class="card__main">
            <span class="card__title">Late <mark>night</mark> drive</span>
            <span class="meta">38 tracks</span>
          </span>
        </a>
      </li>
    </ul>
  </section>
</div>

<style>
  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-4);
    margin-bottom: var(--space-6);
  }

  .results {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-6) var(--space-6);
  }
  section > .section-label {
    margin-bottom: var(--space-4);
  }

  mark {
    padding: 0 2px;
    background: var(--lime);
    color: var(--on-lime);
  }

  .top {
    display: flex;
    align-items: center;
    gap: var(--space-5);
    padding: var(--space-5);
    text-decoration: none;
    background: var(--surface);
    border: var(--stroke-2) solid var(--ink);
    border-radius: var(--radius-1);
    box-shadow: var(--shadow-2);
  }
  .top__cover {
    flex: none;
    width: 140px;
    height: 140px;
    overflow: hidden;
    border: var(--stroke-2) solid var(--ink);
  }
  .top__info {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    min-width: 0;
  }
  .top__title {
    font: 900 34px/1 var(--font-display);
    font-stretch: 80%;
    text-transform: uppercase;
  }
  .top__artist {
    font: 700 15px/20px var(--font-ui);
  }

  .songs {
    border-top: var(--stroke-1) solid var(--ink);
  }
  .song {
    display: grid;
    grid-template-columns: 44px minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border-bottom: var(--stroke-1) solid var(--ink);
  }
  .song:hover {
    background: var(--surface-2);
  }
  .thumb {
    width: 44px;
    height: 44px;
    overflow: hidden;
    border: var(--stroke-1) solid var(--ink);
  }
  .song__main {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .song__title {
    font: 700 15px/20px var(--font-ui);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .song__sub {
    font: 400 13px/18px var(--font-ui);
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .cards {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-4);
  }
  .card {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-width: 220px;
    padding: var(--space-3) var(--space-4) var(--space-3) var(--space-3);
    text-decoration: none;
    background: var(--surface);
    border: var(--stroke-2) solid var(--ink);
    border-radius: var(--radius-1);
  }
  .avatar {
    display: grid;
    place-items: center;
    width: 52px;
    height: 52px;
    border-radius: 50%;
    border: var(--stroke-2) solid var(--ink);
    background: var(--art-1);
    color: var(--on-lime);
    font: 900 18px/1 var(--font-display);
  }
  .avatar.yellow {
    background: var(--art-3);
  }
  .card__main {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .card__title {
    font: 700 15px/20px var(--font-ui);
  }
  .mini-mosaic {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--stroke-1);
    width: 52px;
    height: 52px;
    overflow: hidden;
    border: var(--stroke-2) solid var(--ink);
    background: var(--ink);
  }
  .mini-mosaic > span {
    overflow: hidden;
  }

  @container main (max-width: 900px) {
    .results {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
