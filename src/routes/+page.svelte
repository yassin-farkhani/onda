<script lang="ts">
  import FirstRun from "#lib/components/FirstRun.svelte";
  import LibraryView from "#lib/components/LibraryView.svelte";
  import { library } from "#lib/stores/library.svelte.ts";
</script>

{#if library.loaded}
  {#if library.stats.tracks === 0}
    <FirstRun />
  {:else}
    <LibraryView />
  {/if}
{/if}
