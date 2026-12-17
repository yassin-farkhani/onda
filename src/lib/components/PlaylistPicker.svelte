<!--
  "Add to playlist" dialog: pick a playlist, or name a new one. Opened through
  the playlistPicker store; mounted once, in the layout. See design/components/Dialog.md.
-->
<script lang="ts">
  import Icon from "./Icon.svelte";
  import { addToPlaylist, createPlaylist } from "#lib/api/playlists.ts";
  import { playlists } from "#lib/stores/playlists.svelte.ts";
  import { playlistPicker } from "#lib/stores/playlistPicker.svelte.ts";
  import { plural } from "#lib/format.ts";

  let dialog: HTMLDialogElement | undefined = $state();
  let name = $state("");
  let error = $state<string | null>(null);
  let busy = $state(false);

  $effect(() => {
    if (!dialog) return;
    if (playlistPicker.ids && !dialog.open) {
      name = "";
      error = null;
      dialog.showModal();
    } else if (!playlistPicker.ids && dialog.open) {
      dialog.close();
    }
  });

  async function run(f: (ids: number[]) => Promise<unknown>) {
    const ids = playlistPicker.ids;
    if (!ids || busy) return;
    busy = true;
    try {
      await f(ids);
      playlistPicker.close();
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  function create(e: SubmitEvent) {
    e.preventDefault();
    if (!name.trim()) {
      error = "Enter a name for the new playlist.";
      return;
    }
    void run((ids) => createPlaylist(name.trim(), ids));
  }
</script>

<dialog bind:this={dialog} class="onda-dialog" aria-labelledby="picker-title" onclose={() => playlistPicker.close()}>
  <h2 id="picker-title" class="onda-dialog__title">Add to playlist</h2>
  {#if playlistPicker.ids}
    <p class="what">{plural(playlistPicker.ids.length, "track")}</p>
  {/if}
  {#if playlists.list.length > 0}
    <ul class="list">
      {#each playlists.list as p (p.id)}
        <li>
          <button type="button" class="onda-menu__item" disabled={busy} onclick={() => run((ids) => addToPlaylist(p.id, ids))}>
            <span class="name">{p.name}</span>
            <span class="count">{p.trackCount}</span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
  <form class="new" onsubmit={create}>
    <label class="onda-label" for="picker-new">New playlist</label>
    <div class="row">
      <input id="picker-new" class="onda-input" type="text" autocomplete="off" spellcheck="false" bind:value={name} />
      <button type="submit" class="onda-btn" disabled={busy}><Icon name="plus" size={20} />Create</button>
    </div>
  </form>
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <div class="onda-dialog__actions">
    <button type="button" class="onda-btn" onclick={() => playlistPicker.close()}>Cancel</button>
  </div>
</dialog>

<style>
  .what {
    margin: calc(var(--space-2) * -1) 0 var(--space-3);
    font: 400 12px/16px var(--font-mono);
    color: var(--text-muted);
  }
  .list {
    max-height: 280px;
    overflow-y: auto;
    margin: 0 0 var(--space-4);
    padding: 0;
    list-style: none;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .count {
    font: 400 12px/16px var(--font-mono);
    color: var(--text-muted);
  }
  .row {
    display: flex;
    gap: var(--space-3);
  }
  .row .onda-input {
    flex: 1;
  }
  .error {
    margin-top: var(--space-2);
    font: 400 13px/18px var(--font-ui);
    color: var(--danger);
  }
</style>
