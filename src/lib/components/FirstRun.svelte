<!-- Empty-library screen (design/screens/first-run.png): choose the music folder and watch the first scan. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import Icon from "./Icon.svelte";
  import PageTitle from "./PageTitle.svelte";
  import Panel from "./Panel.svelte";
  import { library } from "#lib/stores/library.svelte.ts";

  let dragging = $state(false);
  let showSkipped = $state(false);

  const nf = new Intl.NumberFormat("en-US");

  onMount(() => {
    // Tauri reports drops with real paths; HTML drag events would not.
    const unlisten = getCurrentWebview().onDragDropEvent((event) => {
      const { type } = event.payload;
      if (type === "enter" || type === "over") dragging = true;
      else if (type === "leave") dragging = false;
      else if (type === "drop") {
        dragging = false;
        const { paths } = event.payload;
        if (paths.length === 1) void library.setFolder(paths[0]);
        else library.error = "Drop one folder: Onda reads your music from a single folder.";
      }
    });
    return () => void unlisten.then((fn) => fn());
  });

  function folderState(id: number) {
    const current = library.scan.current;
    if (current && current.folderId === id && current.phase !== "done") return { kind: "scanning" as const, p: current };
    if (library.scan.queued.includes(id)) return { kind: "queued" as const };
    return { kind: "idle" as const };
  }

  const percent = (processed: number, total: number) => (total > 0 ? Math.floor((processed / total) * 100) : 0);

  const skipped = $derived(library.scan.skipped);
  const skippedSummary = $derived.by(() => {
    if (skipped.length === 0) return "";
    const kinds = new Set(skipped.map((s) => s.reason.split(":")[0]));
    const files = skipped.length === 1 ? "1 file skipped" : `${nf.format(skipped.length)} files skipped`;
    return kinds.size === 1 ? `${files}: ${[...kinds][0]}` : files;
  });
</script>

<div class="first-run">
  <header class="intro">
    <PageTitle>Welcome to Onda</PageTitle>
    <p>
      Choose the folder where you keep your music. Each folder inside it becomes an album, and files right in
      it are listed as unassigned. Onda reads FLAC and MP3, keeps watching for new files and never changes the
      originals.
    </p>
  </header>

  {#if library.error}
    <p class="error" role="alert">{library.error}</p>
  {/if}

  <div class="columns">
    <Panel title="Your music folder">
      {#if library.folders.length === 0}
        <p class="empty">No folder yet.</p>
      {:else}
        <ul class="folders">
          {#each library.folders as folder (folder.id)}
            {@const st = folderState(folder.id)}
            <li class="folder">
              <div class="folder__row">
                <Icon name="folder" />
                <span class="folder__path">{folder.path}</span>
                {#if st.kind === "scanning"}
                  <span class="folder__pct">{st.p.phase === "listing" ? "…" : `${percent(st.p.processed, st.p.total)}%`}</span>
                {:else if st.kind === "queued"}
                  <span class="folder__note">Queued</span>
                {:else}
                  <span class="folder__note">{nf.format(folder.albums)} albums</span>
                {/if}
                <button
                  type="button"
                  class="onda-btn onda-btn--icon"
                  aria-label="Remove {folder.path}"
                  onclick={() => library.remove(folder.id)}
                >
                  <Icon name="trash" size={20} />
                </button>
              </div>
              {#if st.kind === "scanning"}
                <div
                  class="bar"
                  role="progressbar"
                  aria-label="Scanning {folder.path}"
                  aria-valuemin={0}
                  aria-valuemax={100}
                  aria-valuenow={percent(st.p.processed, st.p.total)}
                >
                  <div class="bar__fill" style:width="{percent(st.p.processed, st.p.total)}%"></div>
                </div>
                <p class="folder__status" aria-live="polite">
                  {#if st.p.phase === "listing"}
                    Listing files
                  {:else}
                    Scanning · {nf.format(st.p.processed)} of {nf.format(st.p.total)} files · {nf.format(st.p.albumsFound)} albums found
                  {/if}
                </p>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}

      {#if skipped.length > 0}
        <div class="skipped">
          <span class="skipped__dot" aria-hidden="true"></span>
          <span class="skipped__text">{skippedSummary}</span>
          <button type="button" class="link" aria-expanded={showSkipped} onclick={() => (showSkipped = !showSkipped)}>
            {showSkipped ? "Hide" : "Show"}
          </button>
        </div>
        {#if showSkipped}
          <ul class="skipped__list">
            {#each skipped as s (s.path)}
              <li><span class="skipped__path">{s.path}</span><span class="skipped__reason">{s.reason}</span></li>
            {/each}
          </ul>
        {/if}
      {/if}

      <div class="facts">
        <span class="onda-chip">FLAC · MP3</span>
        <span class="onda-chip">One folder per album</span>
        <span class="onda-chip">Covers from tags or folder.jpg</span>
        <span class="onda-chip">Read-only</span>
      </div>
    </Panel>

    <section class="drop" class:is-dragging={dragging} aria-label="Choose your music folder">
      <span class="drop__icon" aria-hidden="true"><span><Icon name="folder-plus" size={32} /></span></span>
      <h2 class="drop__title">Drop your music folder here</h2>
      <p class="drop__hint">or pick it from disk</p>
      <button type="button" class="onda-btn onda-btn--primary" onclick={() => library.pickFolder()}>
        <span><Icon name="folder" size={20} />Choose folder</span>
      </button>
    </section>
  </div>
</div>

<style>
  /* The window controls float in the top-right corner on this screen. */
  .intro {
    padding-right: var(--window-controls-width);
  }
  .intro p {
    max-width: 720px;
    margin-top: var(--space-4);
    font: 400 17px/26px var(--font-ui);
    color: var(--text-muted);
  }
  .error {
    margin-top: var(--space-4);
    padding: var(--space-3) var(--space-4);
    font: 500 14px/20px var(--font-ui);
    color: var(--danger);
    background: var(--surface);
    border: var(--stroke-2) solid var(--ink);
    border-radius: var(--radius-1);
  }

  .columns {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    align-items: stretch;
    gap: var(--space-6);
    margin-top: var(--space-6);
  }

  .empty {
    color: var(--text-muted);
  }
  .folders {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .folder {
    padding: var(--space-2) var(--space-2) var(--space-2) var(--space-4);
    background: var(--bg);
    border: var(--stroke-2) solid var(--ink);
    border-radius: var(--radius-1);
  }
  .folder__row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  .folder__path {
    flex: 1;
    min-width: 0;
    font: 600 14px/20px var(--font-mono);
    overflow-wrap: anywhere;
  }
  .folder__pct {
    font: 600 13px/16px var(--font-mono);
    color: var(--accent);
  }
  .folder__note {
    font: 400 12px/16px var(--font-mono);
    color: var(--text-muted);
  }
  .bar {
    height: 12px;
    margin: var(--space-2) var(--space-3) 0 0;
    background: var(--surface);
    border: var(--stroke-1) solid var(--ink);
    border-radius: var(--radius-1);
    overflow: hidden;
  }
  .bar__fill {
    height: 100%;
    background: var(--accent);
    transition: width 150ms ease;
  }
  .folder__status {
    margin: var(--space-2) 0 var(--space-1);
    font: 400 12px/16px var(--font-mono);
    color: var(--text-muted);
  }

  .skipped {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin-top: var(--space-4);
    font: 400 12px/16px var(--font-mono);
    color: var(--text-muted);
  }
  .skipped__dot {
    width: 12px;
    height: 12px;
    flex: none;
    background: var(--sticker);
    border: var(--stroke-1) solid var(--ink);
  }
  .skipped__text {
    flex: 1;
  }
  .link {
    min-height: 44px;
    padding: 0 var(--space-2);
    background: none;
    border: 0;
    font: 700 14px/18px var(--font-ui);
    color: var(--text);
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .skipped__list {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    max-height: 200px;
    overflow-y: auto;
    margin-top: var(--space-2);
    padding: var(--space-3);
    background: var(--bg);
    border: var(--stroke-1) solid var(--ink);
    font: 400 12px/16px var(--font-mono);
  }
  .skipped__list li {
    display: flex;
    flex-direction: column;
  }
  .skipped__path {
    overflow-wrap: anywhere;
  }
  .skipped__reason {
    color: var(--text-muted);
  }

  .facts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    margin-top: var(--space-4);
    padding-top: var(--space-4);
    border-top: var(--stroke-2) solid var(--ink);
  }

  .drop {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-3);
    min-height: 320px;
    padding: var(--space-6);
    text-align: center;
    border: var(--stroke-2) dashed var(--text-muted);
    border-radius: var(--radius-1);
    background: var(--surface);
  }
  .drop.is-dragging {
    border-color: var(--lime);
    background: var(--surface-2);
  }
  .drop__icon {
    display: grid;
    place-items: center;
    width: 76px;
    height: 76px;
    margin-bottom: var(--space-3);
    background: var(--lime);
    color: var(--on-lime);
    border: var(--stroke-2) solid var(--ink);
    border-radius: var(--radius-1);
    box-shadow: var(--shadow-2);
    transform: skewX(var(--slant));
  }
  .drop__icon > span {
    display: grid;
    transform: skewX(calc(var(--slant) * -1));
  }
  .drop__title {
    font: 900 32px/1 var(--font-display);
    font-stretch: 75%;
    text-transform: uppercase;
  }
  .drop__hint {
    margin-bottom: var(--space-3);
    color: var(--text-muted);
  }

  @container main (max-width: 900px) {
    .columns {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
