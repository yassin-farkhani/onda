<!-- Display title for a screen. The only text that stays slanted (design/README.md, principle 4). -->
<script lang="ts">
  import type { Snippet } from "svelte";

  let { size = "xl", children }: { size?: "xl" | "lg"; children: Snippet } = $props();
</script>

<h1 class="page-title" class:lg={size === "lg"}>{@render children()}</h1>

<style>
  .page-title {
    display: inline-block;
    font-family: var(--font-display);
    font-size: 72px;
    line-height: 0.9;
    font-weight: 900;
    font-stretch: 75%;
    text-transform: uppercase;
    letter-spacing: -0.01em;
    color: var(--text);
    text-shadow: 4px 4px 0 var(--title-pop);
    transform: skewX(var(--slant));
    transform-origin: bottom left;
    overflow-wrap: anywhere;
  }
  .lg {
    font-size: 56px;
  }
</style>
