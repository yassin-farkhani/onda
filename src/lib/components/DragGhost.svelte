<!-- The label that follows the pointer while tracks are dragged. -->
<script lang="ts">
  import { trackDrag } from "#lib/stores/trackDrag.svelte.ts";
</script>

{#if trackDrag.active}
  <div class="onda-chip ghost" style:left="{trackDrag.active.x + 14}px" style:top="{trackDrag.active.y + 14}px" aria-hidden="true">
    {trackDrag.active.label}
  </div>
{/if}

<style>
  .ghost {
    position: fixed;
    z-index: 100;
    max-width: 280px;
    padding: 6px 10px;
    font-size: 12px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    box-shadow: var(--shadow-1);
    pointer-events: none;
  }
  :global(html.is-dragging),
  :global(html.is-dragging *) {
    cursor: grabbing !important;
    user-select: none;
  }
</style>
