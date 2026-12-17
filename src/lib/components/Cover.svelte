<!--
  An album cover: the cached thumbnail when there is one, otherwise flat
  placeholder art drawn from the art-1…art-6 tokens (`art` picks the design).
-->
<script lang="ts">
  let { art = 0, src = null }: { art?: number; src?: string | null } = $props();
  const design = $derived(((art % 12) + 12) % 12);
  let failed = $state(false);
  $effect(() => {
    void src;
    failed = false;
  });
</script>

{#if src && !failed}
  <img class="cover" {src} alt="" loading="lazy" decoding="async" draggable="false" onerror={() => (failed = true)} />
{:else}
<svg class="cover" viewBox="0 0 100 100" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
  {#if design === 0}
    <rect class="a1" width="100" height="100" />
    <path class="a5" d="M0 75 100 40V100H0z" />
    <circle class="a3" cx="66" cy="34" r="20" />
  {:else if design === 1}
    <rect class="a2" width="34" height="100" />
    <rect class="a6" x="34" width="33" height="100" />
    <rect class="a4" x="67" width="33" height="100" />
  {:else if design === 2}
    <rect class="a5" width="100" height="100" />
    <path class="a4" d="M2 100a48 50 0 0 1 96 0z" />
  {:else if design === 3}
    <rect class="a4" width="100" height="100" />
    <path class="a3" d="M0 40 100 82V100H0z" />
    <circle class="a5" cx="33" cy="40" r="21" />
    <circle class="a6" cx="33" cy="40" r="15" />
  {:else if design === 4}
    <rect class="a1" width="100" height="100" />
    {#each [-80, -50, -20, 10, 40, 70, 100] as x (x)}
      <path class="a2" d="M{x} 100 {x + 100} 0h14L{x + 14} 100z" />
    {/each}
  {:else if design === 5}
    <rect class="a2" width="100" height="38" />
    <rect class="a1" y="38" width="100" height="31" />
    <rect class="a5" y="69" width="100" height="31" />
  {:else if design === 6}
    <rect class="a5" width="100" height="100" />
    <path class="a3" d="M0 0 50 50 0 100z M100 0 50 50 100 100z" />
  {:else if design === 7}
    <rect class="a6" width="100" height="100" />
    <circle class="a2" cx="30" cy="30" r="26" />
    <circle class="a1" cx="70" cy="70" r="30" />
  {:else if design === 8}
    <rect class="a5" width="100" height="100" />
    <path class="a1" d="M70 0H100V100H30z" />
    <path class="a2" d="M62 0h8L30 100h-8z" />
  {:else if design === 9}
    <rect class="a5" width="100" height="100" />
    <circle class="a4" cx="50" cy="50" r="30" />
    <circle class="a3" cx="50" cy="50" r="18" />
  {:else if design === 10}
    <rect class="a6" width="100" height="100" />
    <path class="a4" d="M0 0 100 100H0z" />
  {:else}
    <rect class="a5" width="100" height="100" />
    {#each [46, 36, 26, 16, 6] as r (r)}
      <circle class="ring" cx="50" cy="50" {r} />
    {/each}
  {/if}
</svg>
{/if}

<style>
  .cover {
    object-fit: cover;
    width: 100%;
    height: 100%;
    display: block;
  }
  .a1 { fill: var(--art-1); }
  .a2 { fill: var(--art-2); }
  .a3 { fill: var(--art-3); }
  .a4 { fill: var(--art-4); }
  .a5 { fill: var(--art-5); }
  .a6 { fill: var(--art-6); }
  .ring {
    fill: none;
    stroke: var(--art-1);
    stroke-width: 6;
  }
</style>
