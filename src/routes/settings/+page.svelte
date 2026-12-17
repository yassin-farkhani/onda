<script lang="ts">
  import Icon from "#lib/components/Icon.svelte";
  import PageTitle from "#lib/components/PageTitle.svelte";
  import Panel from "#lib/components/Panel.svelte";
  import Toggle from "#lib/components/Toggle.svelte";
  import Slider from "#lib/components/Slider.svelte";
  import { folders } from "#lib/placeholder.ts";

  let watch = $state(true);
  let preferFlac = $state(true);
  let crossfade = $state(4);
</script>

{#snippet choices(label: string, options: string[], selected: string)}
  <div class="choices" role="radiogroup" aria-label={label}>
    {#each options as option (option)}
      <button type="button" class="choice" role="radio" aria-checked={option === selected}>
        <span>{option}</span>
      </button>
    {/each}
  </div>
{/snippet}

<header class="head">
  <PageTitle>Settings</PageTitle>
  <p class="meta">Onda 0.1.0 · settings save automatically</p>
</header>

<div class="columns">
  <div class="column">
    <Panel title="Library">
      <ul class="folders">
        {#each folders as folder (folder.path)}
          <li class="folder">
            <Icon name="folder" />
            <span class="folder__text">
              <span class="folder__path">{folder.path}</span>
              <span class="folder__meta">{folder.albums} albums · watching</span>
            </span>
            <button type="button" class="onda-btn onda-btn--icon" aria-label="Remove {folder.path}">
              <Icon name="trash" size={20} />
            </button>
          </li>
        {/each}
      </ul>
      <div class="buttons">
        <button type="button" class="onda-btn onda-btn--primary"><span><Icon name="plus" size={20} />Add folder</span></button>
        <button type="button" class="onda-btn">Rescan now</button>
      </div>
      <div class="rows">
        <div class="row">
          <div class="row__text">
            <p class="row__label">Watch folders</p>
            <p class="row__hint">Add new files as soon as they appear</p>
          </div>
          <Toggle bind:checked={watch} label="Watch folders" />
        </div>
        <div class="row">
          <div class="row__text">
            <p class="row__label">Prefer FLAC over MP3</p>
            <p class="row__hint">When both exist for the same release</p>
          </div>
          <Toggle bind:checked={preferFlac} label="Prefer FLAC over MP3" />
        </div>
      </div>
    </Panel>

    <Panel title="Playback" note="Coming in phase 3">
      <fieldset class="rows" disabled>
        <legend class="visually-hidden">Playback, coming in phase 3</legend>
        <div class="row row--stack">
          <div class="row__head">
            <p class="row__label">Crossfade</p>
            <span class="meta">{crossfade} s</span>
          </div>
          <Slider bind:value={crossfade} max={12} label="Crossfade" valueText="{crossfade} seconds" disabled />
        </div>
        <div class="row">
          <div class="row__text">
            <p class="row__label">Equalizer</p>
            <p class="row__hint">10 bands · preset: Flat</p>
          </div>
          <button type="button" class="onda-btn">Open</button>
        </div>
        <div class="row">
          <div class="row__text">
            <p class="row__label">Output device</p>
            <p class="row__hint">Exclusive mode off</p>
          </div>
          <button type="button" class="onda-btn">System default <Icon name="chevron-down" size={20} /></button>
        </div>
      </fieldset>
    </Panel>
  </div>

  <div class="column">
    <Panel title="Appearance" note="Coming in phase 2">
      <fieldset class="rows" disabled>
        <legend class="visually-hidden">Appearance, coming in phase 2</legend>
        <div class="row">
          <p class="row__label">Theme</p>
          {@render choices("Theme", ["Dark", "Light"], "Dark")}
        </div>
        <div class="row">
          <p class="row__label">Style intensity</p>
          {@render choices("Style intensity", ["Clean", "Mid", "Loud"], "Mid")}
        </div>
        <div class="row">
          <div class="row__text">
            <p class="row__label">Cel-shade album covers</p>
            <p class="row__hint">Posterize covers to the theme palette</p>
          </div>
          <Toggle checked label="Cel-shade album covers" disabled />
        </div>
        <div class="row">
          <p class="row__label">Animations</p>
          {@render choices("Animations", ["Follow Windows", "Always on", "Off"], "Follow Windows")}
        </div>
      </fieldset>
    </Panel>

    <Panel title="iPhone sync" note="Coming in phase 4">
      <fieldset class="rows" disabled>
        <legend class="visually-hidden">iPhone sync, coming in phase 4</legend>
        <p class="row__hint">Subsonic-compatible server for Amperfy. Reachable only through your Tailscale network.</p>
        <div class="buttons">
          <button type="button" class="onda-btn">Show login for Amperfy</button>
          <button type="button" class="onda-btn">Start server</button>
        </div>
      </fieldset>
    </Panel>

    <Panel title="Services" note="Coming in phase 5">
      <fieldset class="rows" disabled>
        <legend class="visually-hidden">Services, coming in phase 5</legend>
        <div class="row">
          <div class="row__text">
            <p class="row__label">Spotify</p>
            <p class="row__hint">Import playlists and control the Spotify app</p>
          </div>
          <button type="button" class="onda-btn">Connect</button>
        </div>
        <div class="row">
          <div class="row__text">
            <p class="row__label">SoundCloud</p>
            <p class="row__hint">Play tracks in the official embedded player</p>
          </div>
          <button type="button" class="onda-btn">Set up</button>
        </div>
        <div class="row">
          <div class="row__text">
            <p class="row__label">YouTube</p>
            <p class="row__hint">Play videos in the official embedded player</p>
          </div>
          <button type="button" class="onda-btn">Set up</button>
        </div>
      </fieldset>
    </Panel>
  </div>
</div>

<style>
  .head {
    margin-bottom: var(--space-6);
  }
  .head .meta {
    margin-top: var(--space-3);
  }

  .columns {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    align-items: start;
    gap: var(--space-6);
  }
  .column {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  .folders {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .folder {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-2) var(--space-2) var(--space-4);
    background: var(--bg);
    border: var(--stroke-2) solid var(--ink);
    border-radius: var(--radius-1);
  }
  .folder__text {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }
  .folder__path {
    font: 600 14px/20px var(--font-mono);
    overflow-wrap: anywhere;
  }
  .folder__meta {
    font: 400 12px/16px var(--font-mono);
    color: var(--text-muted);
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    margin: var(--space-4) 0;
  }

  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
    min-width: 0;
  }
  fieldset:disabled > :not(legend) {
    opacity: 0.55;
  }
  .rows {
    display: flex;
    flex-direction: column;
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    padding: var(--space-4) 0;
    border-top: var(--stroke-1) solid var(--ink);
  }
  .rows > .row:first-of-type {
    border-top: 0;
    padding-top: 0;
  }
  .buttons + .rows > .row:first-of-type {
    border-top: var(--stroke-1) solid var(--ink);
    padding-top: var(--space-4);
  }
  .row--stack {
    flex-direction: column;
    align-items: stretch;
    gap: var(--space-3);
  }
  .row__head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }
  .row__text {
    min-width: 0;
  }
  .row__label {
    font: 700 15px/20px var(--font-ui);
  }
  .row__hint {
    font: 400 13px/18px var(--font-ui);
    color: var(--text-muted);
  }

  .choices {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
  }
  .choice {
    min-height: 44px;
    padding: 0 16px;
    font: 600 14px/18px var(--font-ui);
    color: var(--text);
    background: var(--surface);
    border: var(--stroke-2) solid var(--ink);
    border-radius: var(--radius-1);
    transform: skewX(var(--slant));
  }
  .choice > span {
    display: block;
    transform: skewX(calc(var(--slant) * -1));
  }
  .choice[aria-checked="true"] {
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 700;
    box-shadow: var(--shadow-1);
  }

  @container main (max-width: 900px) {
    .columns {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
