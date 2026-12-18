<!--
  Edits a track's details, or several tracks' at once. Opened through the
  editor store; mounted once, in the layout. Edits are kept in Onda's
  database: the file itself is never changed. See design/components/Dialog.md.
-->
<script lang="ts">
  import { editTracks, trackEditors, type TrackEdit, type TrackEditor } from "#lib/api/edits.ts";
  import { editor } from "#lib/stores/editor.svelte.ts";

  type TextKey = "title" | "artist";
  type NumberKey = "trackNumber" | "discNumber" | "year";
  type Key = TextKey | NumberKey;

  const labels: Record<Key, string> = {
    title: "Title",
    artist: "Artist",
    trackNumber: "Track",
    discNumber: "Disc",
    year: "Year",
  };

  let dialog: HTMLDialogElement | undefined = $state();
  let editors = $state<TrackEditor[]>([]);
  let values = $state<Record<Key, string>>({ title: "", artist: "", trackNumber: "", discNumber: "", year: "" });
  let mixed = $state<Partial<Record<Key, boolean>>>({});
  let dirty = $state<Partial<Record<Key, boolean>>>({});
  let error = $state<string | null>(null);
  let busy = $state(false);

  const single = $derived(editors.length === 1);
  // Titles and track numbers differ per track, so they are only edited one track at a time.
  const keys = $derived<Key[]>(single ? ["title", "artist", "trackNumber", "discNumber", "year"] : ["artist", "discNumber", "year"]);
  const fileName = $derived(single ? (editors[0].path.split(/[\\/]/).pop() ?? "") : "");

  const tagValue = (e: TrackEditor, key: Key) => e.tags[key];
  const shown = (e: TrackEditor, key: Key) => (key in e.edit ? e.edit[key] : e.tags[key]);
  const text = (v: string | number | null | undefined) => (v === null || v === undefined ? "" : String(v));

  $effect(() => {
    if (!dialog) return;
    const ids = editor.tracks;
    if (ids && !dialog.open) {
      error = null;
      editors = [];
      dirty = {};
      trackEditors(ids)
        .then((loaded) => {
          if (editor.tracks !== ids) return;
          editors = loaded;
          const next = { ...values };
          const nextMixed: Partial<Record<Key, boolean>> = {};
          for (const key of Object.keys(labels) as Key[]) {
            const all = new Set(loaded.map((e) => text(shown(e, key))));
            nextMixed[key] = all.size > 1;
            next[key] = all.size === 1 ? [...all][0] : "";
          }
          values = next;
          mixed = nextMixed;
          dialog?.showModal();
        })
        .catch((e) => {
          editor.close();
          console.error(e);
        });
    } else if (!ids && dialog.open) {
      dialog.close();
    }
  });

  function restore(key: Key) {
    values[key] = text(tagValue(editors[0], key));
    dirty[key] = true;
  }

  /** The changes to send, or a message when a value cannot be used. */
  function changes(): TrackEdit | string {
    const out: TrackEdit = {};
    for (const key of keys) {
      if (!dirty[key]) continue;
      const raw = values[key].trim();
      if (key === "title" || key === "artist") {
        if (!raw) return `Enter ${key === "title" ? "a title" : "an artist"}.`;
        out[key] = raw;
      } else if (!raw) {
        out[key] = null;
      } else if (!/^\d+$/.test(raw)) {
        return `${labels[key]} must be a number.`;
      } else {
        out[key] = Number(raw);
      }
    }
    return out;
  }

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    const result = changes();
    if (typeof result === "string") {
      error = result;
      return;
    }
    if (Object.keys(result).length === 0) {
      editor.close();
      return;
    }
    busy = true;
    try {
      await editTracks(
        editors.map((t) => t.id),
        result,
      );
      editor.close();
    } catch (err) {
      error = String(err);
    } finally {
      busy = false;
    }
  }
</script>

{#snippet field(key: Key)}
  {@const edited = single && key in editors[0].edit && !dirty[key]}
  <div class="field" class:field--number={key !== "title" && key !== "artist"}>
    <label class="onda-label" for="track-field-{key}">{labels[key]}</label>
    <input
      id="track-field-{key}"
      class="onda-input"
      type="text"
      inputmode={key === "title" || key === "artist" ? undefined : "numeric"}
      autocomplete="off"
      spellcheck="false"
      placeholder={mixed[key] && !dirty[key] ? "Mixed" : ""}
      bind:value={values[key]}
      oninput={() => (dirty[key] = true)}
    />
    {#if edited}
      {@const original = text(tagValue(editors[0], key))}
      <p class="hint">
        Tags: {original ? `“${original}”` : "none"}.
        <button type="button" class="link" onclick={() => restore(key)}>Restore</button>
      </p>
    {/if}
  </div>
{/snippet}

<dialog bind:this={dialog} class="onda-dialog" aria-labelledby="track-edit-title" onclose={() => editor.close()}>
  <form onsubmit={submit}>
    <h2 id="track-edit-title" class="onda-dialog__title">
      {single ? "Edit details" : `Edit ${editors.length} tracks`}
    </h2>
    <p class="note">
      {#if single}<span class="file">{fileName}</span>{/if}
      Changes stay in Onda. The {single ? "file is" : "files are"} not modified.
    </p>
    {#if editors.length > 0}
      {#each keys.filter((k) => k === "title" || k === "artist") as key (key)}
        {@render field(key)}
      {/each}
      <div class="numbers">
        {#each keys.filter((k) => k !== "title" && k !== "artist") as key (key)}
          {@render field(key)}
        {/each}
      </div>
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
  .field + .field,
  .numbers {
    margin-top: var(--space-4);
  }
  .numbers {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(0, 1fr));
    gap: var(--space-3);
  }
  .numbers .field {
    margin-top: 0;
  }
  .hint {
    margin: var(--space-1) 0 0;
    font: 400 12px/16px var(--font-ui);
    color: var(--text-muted);
  }
  .link {
    min-height: 0;
    padding: 0;
    font: inherit;
    font-weight: 700;
    color: var(--text);
    background: none;
    border: 0;
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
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
