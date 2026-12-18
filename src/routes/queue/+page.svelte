<script lang="ts">
  import { tick } from "svelte";
  import Icon from "#lib/components/Icon.svelte";
  import Cover from "#lib/components/Cover.svelte";
  import PageTitle from "#lib/components/PageTitle.svelte";
  import VirtualList from "#lib/components/VirtualList.svelte";
  import NameDialog from "#lib/components/NameDialog.svelte";
  import type { QueueEntry } from "#lib/api/player.ts";
  import { albumLabel, artSeed, formatDate, formatTime, plural } from "#lib/format.ts";
  import { player } from "#lib/stores/player.svelte.ts";
  import { library } from "#lib/stores/library.svelte.ts";
  import { menu } from "#lib/stores/menu.svelte.ts";

  const ROW = 64;
  const GAP = 4;
  const STRIDE = ROW + GAP;

  const current = $derived(player.track);
  const upcoming = $derived(player.upcoming);
  /** Position of the first upcoming entry in the whole queue. */
  const base = $derived(player.queue.index === null ? 0 : player.queue.index + 1);
  const durationS = $derived(current ? Math.floor(current.durationMs / 1000) : 0);
  const positionS = $derived(Math.min(Math.floor(player.positionMs / 1000), durationS));
  const leftMs = $derived(
    upcoming.reduce((sum, e) => sum + e.track.durationMs, 0) + (current ? current.durationMs - player.positionMs : 0),
  );
  const count = $derived(upcoming.length + (current ? 1 : 0));

  // Spoken after a keyboard move or a save, for screen readers.
  let announcement = $state("");
  let saveOpen = $state(false);
  let saved = $state<string | null>(null);

  // Drag to reorder, with pointer events: the webview keeps native drag and
  // drop for files, so HTML drag events are not available.
  let list: HTMLElement | undefined = $state();
  let drag = $state<{ entryId: number; from: number; to: number; dy: number } | null>(null);
  let grabY = 0;
  let startTop = 0;

  function listTop(): number {
    return list?.getBoundingClientRect().top ?? 0;
  }

  function startDrag(e: PointerEvent, entry: QueueEntry, index: number) {
    if (e.button !== 0) return;
    e.preventDefault();
    startTop = listTop() + index * STRIDE;
    grabY = e.clientY - startTop;
    drag = { entryId: entry.id, from: index, to: index, dy: 0 };
    addEventListener("pointermove", moveDrag);
    addEventListener("pointerup", endDrag, { once: true });
    addEventListener("pointercancel", cancelDrag, { once: true });
  }

  function moveDrag(e: PointerEvent) {
    if (!drag) return;
    // Scroll when the pointer nears the top or bottom of the content area.
    const scroller = list?.closest(".content");
    if (scroller) {
      const r = scroller.getBoundingClientRect();
      if (e.clientY < r.top + 48) scroller.scrollBy(0, -16);
      else if (e.clientY > r.bottom - 48) scroller.scrollBy(0, 16);
    }
    const top = e.clientY - grabY - listTop();
    const to = Math.max(0, Math.min(upcoming.length - 1, Math.round(top / STRIDE)));
    drag = { ...drag, to, dy: top - drag.from * STRIDE };
  }

  function endDrag() {
    const d = drag;
    cancelDrag();
    if (d && d.to !== d.from) player.move(d.entryId, base + d.to);
  }

  function cancelDrag() {
    drag = null;
    removeEventListener("pointermove", moveDrag);
  }

  /** Where row `index` is drawn while another row is dragged over it. */
  function shift(index: number): number {
    if (!drag || index === drag.from) return drag?.dy ?? 0;
    if (drag.from < index && index <= drag.to) return -STRIDE;
    if (drag.to <= index && index < drag.from) return STRIDE;
    return 0;
  }

  async function handleKey(e: KeyboardEvent, entry: QueueEntry, index: number) {
    const to = e.key === "ArrowUp" ? index - 1 : e.key === "ArrowDown" ? index + 1 : null;
    if (to === null || to < 0 || to >= upcoming.length) return;
    e.preventDefault();
    player.move(entry.id, base + to);
    announcement = `${entry.track.title} moved to position ${to + 1} of ${upcoming.length}`;
    await tick();
    list?.querySelector<HTMLElement>(`[data-entry="${entry.id}"] .handle`)?.focus();
  }

  function rowMenu(e: MouseEvent, entry: QueueEntry) {
    menu.open(e, [
      { label: "Play", icon: "play", action: () => player.jump(entry.id) },
      { label: "Remove from queue", icon: "close", action: () => player.remove(entry.id) },
    ]);
  }

  async function save(name: string) {
    const playlist = await player.saveQueueAsPlaylist(name);
    saved = playlist.name;
    announcement = `Saved as playlist ${playlist.name}`;
  }
</script>

<header class="head">
  <div>
    <PageTitle>Queue</PageTitle>
    <p class="meta">
      {#if count > 0}{plural(count, "track")} · {Math.round(leftMs / 60000)} min left{:else}Empty{/if}
      {#if saved}<span class="saved"> · Saved as playlist “{saved}”</span>{/if}
    </p>
  </div>
  <div class="buttons">
    <button type="button" class="onda-btn" disabled={count === 0} onclick={() => (saveOpen = true)}>Save as playlist</button>
    <button type="button" class="onda-btn" disabled={upcoming.length === 0} onclick={() => player.clearQueue()}>Clear</button>
  </div>
</header>

{#if count === 0}
  <p class="empty">
    Nothing queued. Double-click a track to play it, or right-click a track or an album to add it to the queue.
  </p>
{:else}
  {#if current}
    <section class="block" aria-labelledby="now-label">
      <h2 id="now-label" class="section-label">Now playing</h2>
      <div class="row current">
        <span class="thumb"><Cover art={artSeed(current)} src={library.coverSrc(current.coverHash)} /></span>
        <span class="main">
          <span class="title">{current.title}</span>
          <span class="artist">{current.artist}</span>
        </span>
        <span class="album">{albumLabel(current)}</span>
        <span class="time">{formatTime(positionS)} / {formatTime(durationS)}</span>
      </div>
    </section>
  {/if}

  <section class="block" aria-labelledby="next-label">
    <div class="next-head">
      <h2 id="next-label" class="section-label">
        {player.queue.context ? `Next from ${player.queue.context}` : "Next up"}
      </h2>
      {#if upcoming.length > 1}<span class="hint" id="reorder-hint">drag to reorder</span>{/if}
    </div>
    {#if upcoming.length === 0}
      <p class="empty">Nothing after this track.</p>
    {:else}
      <div bind:this={list} class:dragging={drag !== null}>
        <VirtualList items={upcoming} rowHeight={ROW} gap={GAP} label="Up next">
          {#snippet row(entry, index)}
            <div
              class="row"
              class:lifted={drag?.from === index}
              data-entry={entry.id}
              style:transform={drag ? `translateY(${shift(index)}px)` : undefined}
            >
              <!-- Double-click or Enter plays; covers the row under its buttons. -->
              <button
                type="button"
                class="hit"
                aria-label="Play {entry.track.title}"
                ondblclick={() => player.jump(entry.id)}
                onkeydown={(e) => e.key === "Enter" && (e.preventDefault(), player.jump(entry.id))}
                oncontextmenu={(e) => rowMenu(e, entry)}
              ></button>
              <button
                type="button"
                class="handle"
                aria-label="Move {entry.track.title}"
                aria-describedby="reorder-keys"
                onpointerdown={(e) => startDrag(e, entry, index)}
                onkeydown={(e) => handleKey(e, entry, index)}
              >
                <Icon name="drag" size={20} />
              </button>
              <span class="thumb"><Cover art={artSeed(entry.track)} src={library.coverSrc(entry.track.coverHash)} /></span>
              <span class="main">
                <span class="title">{entry.track.title}</span>
                <span class="artist">{entry.track.artist}</span>
              </span>
              <span class="album">{albumLabel(entry.track)}</span>
              <span class="time">{formatTime(entry.track.durationMs / 1000)}</span>
              <button
                type="button"
                class="onda-btn onda-btn--icon remove"
                aria-label="Remove {entry.track.title} from queue"
                onclick={() => player.remove(entry.id)}
              >
                <Icon name="close" size={20} />
              </button>
            </div>
          {/snippet}
        </VirtualList>
      </div>
    {/if}
  </section>
{/if}

<p id="reorder-keys" class="visually-hidden">Use the up and down arrow keys to move the track.</p>
<p class="visually-hidden" aria-live="polite">{announcement}</p>

<NameDialog
  bind:open={saveOpen}
  title="Save as playlist"
  value="Queue, {formatDate(Date.now() / 1000)}"
  confirm="Save"
  onconfirm={save}
/>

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
  .saved {
    color: var(--accent);
  }
  .buttons {
    display: flex;
    gap: var(--space-3);
  }
  .empty {
    font: 400 15px/22px var(--font-ui);
    color: var(--text-muted);
    padding: var(--space-4) 0;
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
    margin-bottom: var(--space-2);
    border-bottom: var(--stroke-1) solid var(--ink);
  }
  .hint {
    font: 400 12px/16px var(--font-mono);
    color: var(--text-muted);
  }

  .row {
    position: relative;
    display: grid;
    grid-template-columns: 44px 48px minmax(0, 3fr) minmax(0, 2fr) 72px 44px;
    align-items: center;
    gap: var(--space-4);
    height: 64px;
    box-sizing: border-box;
    padding: 0 var(--space-3) 0 0;
    background: transparent;
    border: var(--stroke-2) solid transparent;
    border-radius: var(--radius-1);
  }
  .row:hover {
    background: var(--surface-2);
  }
  .dragging .row {
    transition: transform 120ms ease;
  }
  .dragging .row.lifted {
    z-index: 1;
    transition: none;
    background: var(--surface);
    border-color: var(--ink);
    box-shadow: var(--shadow-2);
  }
  .row.current {
    grid-template-columns: 48px minmax(0, 3fr) minmax(0, 2fr) 120px;
    padding: 0 var(--space-3);
    background: var(--surface);
    border-color: var(--ink);
    box-shadow: var(--shadow-1);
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
  /* Above the row's play button. */
  .handle,
  .remove {
    position: relative;
    z-index: 1;
  }
  .handle {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    padding: 0;
    color: var(--text-muted);
    background: transparent;
    border: 0;
    cursor: grab;
    touch-action: none;
  }
  .dragging,
  .dragging .handle {
    cursor: grabbing;
    user-select: none;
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

  :global(html[data-motion="off"]) .dragging .row {
    transition: none;
  }
  @media (prefers-reduced-motion: reduce) {
    :global(html:not([data-motion="on"])) .dragging .row {
      transition: none;
    }
  }

  @container main (max-width: 720px) {
    .row {
      grid-template-columns: 44px 48px minmax(0, 1fr) 56px 44px;
    }
    .row.current {
      grid-template-columns: 48px minmax(0, 1fr) 110px;
    }
    .album {
      display: none;
    }
  }
</style>
