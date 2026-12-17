<!--
  Draws the menu opened through the menu store. Mounted once, in the layout.
  Keyboard: arrows, Home and End move, Enter runs, Escape and Tab close.
-->
<script lang="ts">
  import Icon from "./Icon.svelte";
  import { menu, type MenuItem } from "#lib/stores/menu.svelte.ts";

  let panel: HTMLElement | undefined = $state();
  let left = $state(0);
  let top = $state(0);

  // Place it at the pointer, flipped or shifted so it stays inside the window.
  $effect(() => {
    const open = menu.current;
    if (!open || !panel) return;
    const { width, height } = panel.getBoundingClientRect();
    left = open.x + width > innerWidth ? Math.max(0, open.x - width) : open.x;
    top = open.y + height > innerHeight ? Math.max(0, innerHeight - height - 8) : open.y;
    items()[0]?.focus();
  });

  const items = () => [...(panel?.querySelectorAll<HTMLButtonElement>("button:not(:disabled)") ?? [])];

  function run(item: MenuItem) {
    menu.close();
    item.action();
  }

  function keydown(e: KeyboardEvent) {
    const list = items();
    const at = list.indexOf(document.activeElement as HTMLButtonElement);
    const go = (i: number) => {
      e.preventDefault();
      list[(i + list.length) % list.length]?.focus();
    };
    if (e.key === "ArrowDown") go(at + 1);
    else if (e.key === "ArrowUp") go(at - 1);
    else if (e.key === "Home") go(0);
    else if (e.key === "End") go(list.length - 1);
    else if (e.key === "Escape") {
      e.preventDefault();
      menu.close();
    } else if (e.key === "Tab") menu.close(false);
  }

  function outside(e: PointerEvent) {
    if (menu.current && panel && !panel.contains(e.target as Node)) menu.close(false);
  }
</script>

<svelte:window
  onpointerdown={outside}
  onblur={() => menu.close(false)}
  onresize={() => menu.close(false)}
/>
<svelte:document onscrollcapture={() => menu.current && menu.close(false)} />

{#if menu.current}
  <!-- svelte-ignore a11y_interactive_supports_focus -->
  <div
    bind:this={panel}
    class="onda-menu"
    role="menu"
    style:left="{left}px"
    style:top="{top}px"
    onkeydown={keydown}
    oncontextmenu={(e) => e.preventDefault()}
  >
    {#each menu.current.items as item (item.label)}
      <button type="button" class="onda-menu__item" role="menuitem" disabled={item.disabled} onclick={() => run(item)}>
        {#if item.icon}<Icon name={item.icon} size={20} />{/if}
        {item.label}
      </button>
    {/each}
  </div>
{/if}
