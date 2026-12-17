<!-- Raised, outlined box with a display heading: Details, Your folders, Settings sections. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  let { title, note, children }: { title: string; note?: string; children: Snippet } = $props();
</script>

<section class="panel" aria-label={title}>
  <header>
    <h2>{title}</h2>
    {#if note}<span class="onda-chip">{note}</span>{/if}
  </header>
  {@render children()}
</section>

<style>
  .panel {
    padding: var(--space-5);
    background: var(--surface);
    border: var(--stroke-2) solid var(--ink);
    border-radius: var(--radius-1);
    box-shadow: var(--shadow-2);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-bottom: var(--space-4);
  }
  h2 {
    font-family: var(--font-display);
    font-size: 26px;
    line-height: 1;
    font-weight: 900;
    font-stretch: 80%;
    text-transform: uppercase;
  }
</style>
