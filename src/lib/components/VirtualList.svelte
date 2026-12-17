<!--
  Renders only the rows of a long list that are in view, so libraries of any
  size scroll smoothly. Rows have a fixed height. The list scrolls with its
  nearest scrollable ancestor (the main content area), not on its own.
-->
<script lang="ts" generics="T">
  import { onMount, type Snippet } from "svelte";

  let {
    items,
    rowHeight,
    gap = 0,
    overscan = 4,
    label,
    class: className = "",
    row,
  }: {
    items: T[];
    /** Height of one row in px, without the gap. */
    rowHeight: number;
    /** Space between rows in px. */
    gap?: number;
    /** Extra rows rendered above and below the visible ones. */
    overscan?: number;
    label?: string;
    class?: string;
    row: Snippet<[T, number]>;
  } = $props();

  let list: HTMLElement | undefined = $state();
  let scroller: HTMLElement | null = null;
  // The visible window, in px from the top of the list.
  let viewTop = $state(0);
  let viewHeight = $state(0);

  const stride = $derived(rowHeight + gap);
  const total = $derived(items.length === 0 ? 0 : items.length * stride - gap);
  const first = $derived(Math.max(0, Math.floor(viewTop / stride) - overscan));
  const last = $derived(Math.min(items.length, Math.ceil((viewTop + viewHeight) / stride) + overscan));
  const visible = $derived(items.slice(first, last));

  function scrollParent(el: HTMLElement): HTMLElement | null {
    for (let p = el.parentElement; p; p = p.parentElement) {
      const overflow = getComputedStyle(p).overflowY;
      if (overflow === "auto" || overflow === "scroll") return p;
    }
    return null;
  }

  // Offset of the list's top inside the scroller's scrolled content.
  function listOffset(): number {
    if (!list || !scroller) return 0;
    return list.getBoundingClientRect().top - scroller.getBoundingClientRect().top + scroller.scrollTop;
  }

  function measure() {
    if (!scroller) return;
    viewTop = scroller.scrollTop - listOffset();
    viewHeight = scroller.clientHeight;
  }

  /** Scrolls the containing scroller so row `index` sits at the top. */
  export function scrollToIndex(index: number) {
    if (!scroller) return;
    scroller.scrollTo({ top: listOffset() + index * stride });
  }

  onMount(() => {
    if (!list) return;
    scroller = scrollParent(list);
    if (!scroller) return;
    const target = scroller;
    measure();
    target.addEventListener("scroll", measure, { passive: true });
    const resize = new ResizeObserver(measure);
    resize.observe(target);
    resize.observe(list);
    return () => {
      target.removeEventListener("scroll", measure);
      resize.disconnect();
    };
  });
</script>

<div
  bind:this={list}
  role={label ? "list" : undefined}
  class="virtual {className}"
  aria-label={label}
  style:height="{total}px"
  style:--row-height="{rowHeight}px"
>
  {#each visible as item, i (first + i)}
    <div class="row" role={label ? "listitem" : undefined} style:transform="translateY({(first + i) * stride}px)">
      {@render row(item, first + i)}
    </div>
  {/each}
</div>

<style>
  .virtual {
    position: relative;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .row {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: var(--row-height);
  }
</style>
