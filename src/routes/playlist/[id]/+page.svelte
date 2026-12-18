<script lang="ts">
  import { tick } from "svelte";
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import Icon from "#lib/components/Icon.svelte";
  import Cover from "#lib/components/Cover.svelte";
  import PageTitle from "#lib/components/PageTitle.svelte";
  import NameDialog from "#lib/components/NameDialog.svelte";
  import TrackTable, { type TrackRowData } from "#lib/components/TrackTable.svelte";
  import * as api from "#lib/api/playlists.ts";
  import { albumLabel, artSeed, formatDuration, formatEdited, formatShort, plural } from "#lib/format.ts";
  import { library } from "#lib/stores/library.svelte.ts";
  import { player } from "#lib/stores/player.svelte.ts";
  import { playlists } from "#lib/stores/playlists.svelte.ts";
  import { menu } from "#lib/stores/menu.svelte.ts";
  import { trackDrag } from "#lib/stores/trackDrag.svelte.ts";
  import { openTrackMenu } from "#lib/menus.ts";

  const id = $derived(Number(page.params.id));
  let detail = $state<api.PlaylistDetail | null>(null);
  let error = $state<string | null>(null);

  $effect(() => {
    // Read from the URL, not `id`: leaving the page changes the URL just before the page closes.
    const playlistId = Number(page.params.id);
    if (!Number.isFinite(playlistId)) return;
    void playlists.version;
    // Set when the id changes or the page closes, so a late answer is dropped.
    let stale = false;
    api
      .playlist(playlistId)
      .then((d) => {
        if (stale) return;
        detail = d;
        error = null;
      })
      .catch((e) => {
        if (stale) return;
        detail = null;
        error = String(e);
      });
    return () => {
      stale = true;
    };
  });

  const info = $derived(detail?.playlist ?? null);
  const entries = $derived(detail?.entries ?? []);
  const trackIds = $derived(entries.map((e) => e.track.id));
  const rows = $derived<TrackRowData[]>(
    entries.map((e, i) => ({
      id: e.entryId,
      trackId: e.track.id,
      n: i + 1,
      title: e.track.title,
      artist: e.track.artist,
      album: albumLabel(e.track),
      format: formatShort(e.track),
      seconds: e.track.durationMs / 1000,
      art: artSeed(e.track),
      cover: library.coverSrc(e.track.coverHash),
    })),
  );
  // Four covers make a 2 × 2 mosaic; fewer, the first one fills the square.
  const covers = $derived(detail?.covers ?? []);
  const tiles = $derived(covers.length >= 4 ? covers.slice(0, 4) : covers.slice(0, 1));

  let table: { gapAt(y: number): number } | undefined = $state();
  let tableBox: HTMLElement | undefined = $state();
  let dropIndex = $state<number | null>(null);
  let announcement = $state("");
  let renameOpen = $state(false);
  let deleteDialog: HTMLDialogElement | undefined = $state();

  const play = (options: { start?: number; shuffle?: boolean } = {}) =>
    player.play(trackIds, { ...options, context: info?.name });

  /** Moves an entry from `from` to `to`, showing the new order before the database answers. */
  async function move(from: number, to: number) {
    if (!detail || from === to || to < 0 || to >= entries.length) return;
    const list = [...entries];
    const [entry] = list.splice(from, 1);
    list.splice(to, 0, entry);
    detail = { ...detail, entries: list };
    await api.moveInPlaylist(id, entry.entryId, to).catch(player.fail);
    return entry;
  }

  async function moveByKey(index: number, delta: -1 | 1) {
    const entry = await move(index, index + delta);
    if (!entry) return;
    announcement = `${entry.track.title} moved to position ${index + delta + 1} of ${entries.length}`;
    await tick();
    tableBox?.querySelector<HTMLElement>(`[data-row="${index + delta}"]`)?.focus();
  }

  function startDrag(index: number, e: PointerEvent) {
    const entry = entries[index];
    trackDrag.begin(e, [entry.track.id], entry.track.title, {
      move(ev) {
        const r = tableBox?.getBoundingClientRect();
        const inside = r && ev.clientY >= r.top && ev.clientY <= r.bottom && ev.clientX >= r.left && ev.clientX <= r.right;
        dropIndex = inside && table ? table.gapAt(ev.clientY) : null;
      },
      drop() {
        if (dropIndex === null) return;
        // The gap after the dragged row is where it already is.
        const to = dropIndex > index ? dropIndex - 1 : dropIndex;
        void move(index, to);
      },
      end() {
        dropIndex = null;
      },
    });
  }

  function rowMenu(index: number, e: MouseEvent) {
    const entry = entries[index];
    openTrackMenu(e, [entry.track.id], [
      {
        label: "Remove from playlist",
        icon: "close",
        action: () => void api.removeFromPlaylist(id, [entry.entryId]).catch(player.fail),
      },
    ]);
  }

  function moreMenu(e: MouseEvent) {
    menu.open(e, [
      { label: "Rename", icon: "list", action: () => (renameOpen = true) },
      { label: "Add to queue", icon: "queue", disabled: trackIds.length === 0, action: () => player.addToQueue(trackIds) },
      { label: "Delete playlist", icon: "trash", action: () => deleteDialog?.showModal() },
    ]);
  }

  async function remove() {
    const playlistId = id;
    deleteDialog?.close();
    // Leave first, so the page does not flash "Not found" when the list changes.
    await goto("/");
    await api.deletePlaylist(playlistId).catch(player.fail);
  }
</script>

{#if info}
  <header class="hero">
    <div class="mosaic" class:single={tiles.length < 4}>
      {#each tiles as hash (hash)}
        <div class="tile"><Cover src={library.coverSrc(hash)} /></div>
      {:else}
        <div class="tile"><Cover art={info.id} /></div>
      {/each}
    </div>
    <div class="info">
      <p class="section-label">Playlist</p>
      <PageTitle size="lg">{info.name}</PageTitle>
      <p class="meta">
        {plural(info.trackCount, "track")} · {formatDuration(info.durationMs)} · edited {formatEdited(info.updatedAt)}
      </p>
      <div class="buttons">
        <button type="button" class="onda-btn onda-btn--primary" disabled={entries.length === 0} onclick={() => play()}>
          <span><Icon name="play" size={20} />Play</span>
        </button>
        <button type="button" class="onda-btn" disabled={entries.length === 0} onclick={() => play({ shuffle: true })}>
          <Icon name="shuffle" size={20} />Shuffle
        </button>
        <button type="button" class="onda-btn onda-btn--icon" aria-label="More actions" onclick={moreMenu}>
          <Icon name="more" />
        </button>
      </div>
    </div>
  </header>

  {#if entries.length === 0}
    <p class="empty">
      This playlist is empty. Right-click tracks or albums and choose “Add to playlist”, or drag tracks onto the
      playlist in the sidebar.
    </p>
  {:else}
    <div bind:this={tableBox}>
      <TrackTable
        bind:this={table}
        tracks={rows}
        showCover
        virtual
        playingId={player.track?.id}
        {dropIndex}
        onplay={(i) => play({ start: i })}
        oncontext={rowMenu}
        ondragstart={startDrag}
        onmove={moveByKey}
        label="Tracks in {info.name}"
      />
    </div>
    <p class="hint">Drag rows or press Alt+Up and Alt+Down to reorder.</p>
  {/if}

  <p class="visually-hidden" aria-live="polite">{announcement}</p>

  <NameDialog
    bind:open={renameOpen}
    title="Rename playlist"
    value={info.name}
    confirm="Rename"
    onconfirm={(name) => api.renamePlaylist(id, name)}
  />

  <dialog bind:this={deleteDialog} class="onda-dialog" aria-labelledby="delete-title">
    <h2 id="delete-title" class="onda-dialog__title">Delete playlist</h2>
    <p class="question">Delete “{info.name}”? Its tracks stay in your library.</p>
    <div class="onda-dialog__actions">
      <button type="button" class="onda-btn" onclick={() => deleteDialog?.close()}>Cancel</button>
      <button type="button" class="onda-btn onda-btn--danger" onclick={remove}>
        <Icon name="trash" size={20} />Delete
      </button>
    </div>
  </dialog>
{:else if error}
  <p class="section-label">Playlist</p>
  <PageTitle size="lg">Not found</PageTitle>
  <p class="meta missing">This playlist no longer exists. <a href="/">Back to the library</a></p>
{/if}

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
  .mosaic.single {
    grid-template-columns: 1fr;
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
  .empty,
  .question {
    font: 400 15px/22px var(--font-ui);
    color: var(--text-muted);
  }
  .question {
    color: var(--text);
  }
  .hint {
    margin-top: var(--space-4);
    font: 400 12px/16px var(--font-mono);
    color: var(--text-muted);
  }
  .missing a {
    color: var(--accent);
  }

  @container main (max-width: 640px) {
    .hero {
      flex-direction: column;
    }
  }
</style>
