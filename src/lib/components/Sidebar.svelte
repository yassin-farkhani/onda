<script lang="ts">
  import { page } from "$app/state";
  import Icon from "./Icon.svelte";
  import logo from "#lib/assets/onda-logo.svg";
  import { goto } from "$app/navigation";
  import NameDialog from "./NameDialog.svelte";
  import { createPlaylist } from "#lib/api/playlists.ts";
  import { playlists } from "#lib/stores/playlists.svelte.ts";
  import { trackDrag } from "#lib/stores/trackDrag.svelte.ts";

  import { library } from "#lib/stores/library.svelte.ts";
  import { player } from "#lib/stores/player.svelte.ts";

  // Tracks still to play: the current one and those after it.
  const queueCount = $derived(player.upcoming.length + (player.track ? 1 : 0));

  const path = $derived(page.url.pathname);
  const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? "" : "s"}`;
  const watching = $derived(library.watch.folders.length);
  const status = $derived.by(() => {
    if (library.scanning) {
      // Folders are scanned one at a time; queued ones show as "Queued" on the first-run screen.
      return `Scanning ${plural(1, "folder")}`;
    }
    if (watching > 0) return `Watching ${plural(watching, "folder")}`;
    return library.folders.length === 0 ? "No folders" : plural(library.folders.length, "folder");
  });
  // The dot is lime only while Onda is live on the folders: scanning or watching.
  const live = $derived(library.scanning || watching > 0);

  let newOpen = $state(false);
  async function create(name: string) {
    const created = await createPlaylist(name);
    await goto(`/playlist/${created.id}`);
  }
</script>

<aside class="sidebar">
  <!-- Title bar area: the space around the logo link drags the window. -->
  <div class="brand-row" data-tauri-drag-region>
    <a class="brand" href="/" aria-label="Onda, go to library">
      <img class="logo" src={logo} alt="" width="48" height="48" />
      <span class="type-wordmark">ONDA</span>
    </a>
  </div>

  <nav aria-label="Main">
    <ul class="nav">
      <li>
        <a class="onda-nav-item" class:is-active={path === "/"} aria-current={path === "/" ? "page" : undefined} href="/">
          <span class="onda-unslant"><Icon name="library" />Library</span>
        </a>
      </li>
      <li>
        <a class="onda-nav-item" class:is-active={path === "/queue"} aria-current={path === "/queue" ? "page" : undefined} href="/queue">
          <span class="onda-unslant"><Icon name="queue" />Queue{#if queueCount > 0}<span class="onda-count">{queueCount}</span>{/if}</span>
        </a>
      </li>
    </ul>
  </nav>

  <section class="playlists" aria-labelledby="playlists-label">
    <header>
      <h2 id="playlists-label" class="section-label">Playlists</h2>
      <button type="button" class="new-playlist" aria-label="New playlist" onclick={() => (newOpen = true)}>
        <span class="new-playlist__box"><Icon name="plus" size={20} /></span>
      </button>
    </header>
    <ul class="nav">
      {#each playlists.list as playlist (playlist.id)}
        {@const href = `/playlist/${playlist.id}`}
        <li>
          <!-- Also a drop target: tracks dragged here are added to the playlist. -->
          <a
            class="onda-nav-item playlist"
            class:is-active={path === href}
            class:is-drop={trackDrag.active?.target === playlist.id}
            aria-current={path === href ? "page" : undefined}
            data-drop-playlist={playlist.id}
            {href}
          >
            <span class="onda-unslant">{playlist.name}<span class="onda-count">{playlist.trackCount}</span></span>
          </a>
        </li>
      {:else}
        <li class="empty">No playlists yet</li>
      {/each}
    </ul>
  </section>

  <footer>
    <p class="onda-status" class:is-off={!live} aria-live="polite">{status}</p>
    <a class="onda-nav-item" class:is-active={path === "/settings"} aria-current={path === "/settings" ? "page" : undefined} href="/settings">
      <span class="onda-unslant"><Icon name="settings" />Settings</span>
    </a>
  </footer>
</aside>

<NameDialog bind:open={newOpen} title="New playlist" confirm="Create" onconfirm={create} />

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    min-height: 0;
    padding: 0 var(--space-4) var(--space-4);
    background: var(--surface);
    border-right: var(--stroke-2) solid var(--ink);
    overflow: hidden;
  }

  /* Spans the sidebar's full width and its top padding, so all of it is drag area. */
  .brand-row {
    display: flex;
    margin: 0 calc(var(--space-4) * -1);
    padding: var(--space-5) var(--space-4) 0;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding-left: var(--space-1);
    text-decoration: none;
  }
  .logo {
    display: block;
    flex: none;
    width: 48px;
    height: 48px;
  }

  .nav {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .onda-nav-item > .onda-unslant {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    min-width: 0;
  }
  .onda-nav-item {
    min-height: 44px;
  }
  .playlist {
    font-size: 14px;
    font-weight: 500;
  }
  .playlist.is-active {
    font-weight: 700;
  }
  /* A playlist under dragged tracks: outlined, so it reads even when active. */
  .playlist.is-drop {
    border-color: var(--accent);
    border-style: dashed;
    background: var(--surface-2);
  }
  .empty {
    padding: 10px 14px;
    font: 400 13px/18px var(--font-ui);
    color: var(--text-muted);
  }

  /* Only the playlist list scrolls, so the folder status and Settings stay visible. */
  .playlists {
    flex: 1 1 auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-height: 0;
  }
  .playlists .nav {
    min-height: 0;
    overflow-y: auto;
    /* Room for the active item's slant and shadow inside the scroll box. */
    padding: 0 var(--space-2) var(--space-2) 0;
  }
  .playlists header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-left: 14px;
  }
  .new-playlist {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    padding: 0;
    background: transparent;
    border: 0;
    color: var(--text);
  }
  .new-playlist__box {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border: var(--stroke-1) solid var(--ink);
    border-radius: var(--radius-1);
    background: var(--surface);
  }
  .new-playlist:hover .new-playlist__box {
    background: var(--surface-2);
  }

  footer {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  footer .onda-status {
    padding-left: 14px;
  }
</style>
