<!--
  Edits an album's title, artist, year and cover. Opened through the editor
  store; mounted once, in the layout. Edits are kept in Onda's database: the
  music files are never changed. A new cover applies at once (it has to be
  cached before it can be shown); the text fields apply on Save.
-->
<script lang="ts">
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";
  import { albumEditor, editAlbum, pickImage, setAlbumCover, type AlbumEdit, type AlbumEditor } from "#lib/api/edits.ts";
  import { editor } from "#lib/stores/editor.svelte.ts";
  import { library } from "#lib/stores/library.svelte.ts";

  type Key = "title" | "artist" | "year";
  const keys: Key[] = ["title", "artist", "year"];
  const labels: Record<Key, string> = { title: "Title", artist: "Album artist", year: "Year" };

  let dialog: HTMLDialogElement | undefined = $state();
  let current = $state<AlbumEditor | null>(null);
  let values = $state<Record<Key, string>>({ title: "", artist: "", year: "" });
  let dirty = $state<Partial<Record<Key, boolean>>>({});
  let error = $state<string | null>(null);
  let busy = $state(false);

  const text = (v: string | number | null | undefined) => (v === null || v === undefined ? "" : String(v));
  const coverHash = $derived(current ? (current.edit.cover ?? current.foundCoverHash) : null);

  async function load(id: number, reset: boolean) {
    const loaded = await albumEditor(id);
    if (editor.album !== id) return;
    current = loaded;
    if (reset) {
      for (const key of keys) {
        values[key] = text(key in loaded.edit ? loaded.edit[key] : loaded.original[key]);
      }
      dirty = {};
    }
  }

  $effect(() => {
    if (!dialog) return;
    const id = editor.album;
    if (id !== null && !dialog.open) {
      error = null;
      current = null;
      load(id, true)
        .then(() => dialog?.showModal())
        .catch((e) => {
          editor.close();
          console.error(e);
        });
    } else if (id === null && dialog.open) {
      dialog.close();
    }
  });

  function restore(key: Key) {
    if (!current) return;
    values[key] = text(current.original[key]);
    dirty[key] = true;
  }

  async function cover(change: () => Promise<string | null | undefined>) {
    if (!current || busy) return;
    const id = current.id;
    busy = true;
    error = null;
    try {
      const path = await change();
      if (path === undefined) return;
      await setAlbumCover(id, path);
      await load(id, false);
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
  // undefined: the user cancelled the picker, so nothing changes.
  const pickCover = () => cover(async () => (await pickImage()) ?? undefined);
  const restoreCover = () => cover(async () => null);

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (!current) return;
    const changes: Omit<AlbumEdit, "cover"> = {};
    for (const key of keys) {
      if (!dirty[key]) continue;
      const raw = values[key].trim();
      if (key === "year") {
        if (raw && !/^\d{4}$/.test(raw)) {
          error = "Year must have four digits.";
          return;
        }
        changes.year = raw ? Number(raw) : null;
      } else if (!raw) {
        error = `Enter ${key === "title" ? "a title" : "an artist"}.`;
        return;
      } else {
        changes[key] = raw;
      }
    }
    if (Object.keys(changes).length === 0) {
      editor.close();
      return;
    }
    busy = true;
    try {
      await editAlbum(current.id, changes);
      editor.close();
    } catch (err) {
      error = String(err);
    } finally {
      busy = false;
    }
  }
</script>

<dialog bind:this={dialog} class="onda-dialog" aria-labelledby="album-edit-title" onclose={() => editor.close()}>
  <form onsubmit={submit}>
    <h2 id="album-edit-title" class="onda-dialog__title">Edit album</h2>
    {#if current}
      <p class="note">
        <span class="file">{current.dir}</span>
        Changes stay in Onda. The files are not modified.
      </p>

      <div class="cover-row">
        <span class="cover"><Cover art={current.id} src={library.coverSrc(coverHash)} /></span>
        <div class="cover-actions">
          <button type="button" class="onda-btn" disabled={busy} onclick={pickCover}>
            <Icon name="edit" size={20} />Change cover
          </button>
          {#if current.edit.cover}
            <button type="button" class="link" disabled={busy} onclick={restoreCover}>
              {current.foundCoverHash ? "Use the cover from the files" : "Remove the picked cover"}
            </button>
          {/if}
        </div>
      </div>

      {#each keys as key (key)}
        {@const edited = key in current.edit && !dirty[key]}
        <div class="field" class:field--year={key === "year"}>
          <label class="onda-label" for="album-field-{key}">{labels[key]}</label>
          <input
            id="album-field-{key}"
            class="onda-input"
            type="text"
            inputmode={key === "year" ? "numeric" : undefined}
            autocomplete="off"
            spellcheck="false"
            bind:value={values[key]}
            oninput={() => (dirty[key] = true)}
          />
          {#if edited}
            {@const original = text(current.original[key])}
            <p class="hint">
              From the tracks: {original ? `“${original}”` : "none"}.
              <button type="button" class="link" onclick={() => restore(key)}>Restore</button>
            </p>
          {/if}
        </div>
      {/each}
    {/if}
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <div class="onda-dialog__actions">
      <button type="button" class="onda-btn" onclick={() => editor.close()}>Cancel</button>
      <button type="submit" class="onda-btn onda-btn--primary" disabled={busy}><span>Save</span></button>
    </div>
  </form>
</dialog>

<style>
  .note {
    margin: calc(var(--space-2) * -1) 0 var(--space-4);
    font: 400 13px/18px var(--font-ui);
    color: var(--text-muted);
  }
  .file {
    display: block;
    margin-bottom: var(--space-1);
    font: 400 12px/16px var(--font-mono);
    color: var(--text);
    overflow-wrap: anywhere;
  }
  .cover-row {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    margin-bottom: var(--space-4);
  }
  .cover {
    flex: none;
    width: 96px;
    height: 96px;
    overflow: hidden;
    border: var(--stroke-2) solid var(--ink);
    border-radius: var(--radius-1);
  }
  .cover-actions {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
  }
  .field + .field {
    margin-top: var(--space-4);
  }
  .field--year .onda-input {
    max-width: 120px;
  }
  .hint {
    margin: var(--space-1) 0 0;
    font: 400 12px/16px var(--font-ui);
    color: var(--text-muted);
  }
  .link {
    min-height: 0;
    padding: 0;
    font: 700 12px/16px var(--font-ui);
    color: var(--text);
    background: none;
    border: 0;
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .cover-actions .link {
    font-size: 13px;
    min-height: 44px;
  }
  .link:focus-visible {
    outline: 3px solid var(--focus);
    outline-offset: 2px;
  }
  .error {
    margin-top: var(--space-3);
    font: 400 13px/18px var(--font-ui);
    color: var(--danger);
  }
</style>
