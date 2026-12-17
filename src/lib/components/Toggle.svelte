<!-- An on/off setting: a native checkbox with role="switch", drawn as a cel slab. -->
<script lang="ts">
  let {
    checked = $bindable(false),
    label,
    disabled = false,
  }: { checked?: boolean; label: string; disabled?: boolean } = $props();
</script>

<input type="checkbox" role="switch" class="toggle" bind:checked aria-label={label} {disabled} />

<style>
  .toggle {
    appearance: none;
    position: relative;
    flex: none;
    width: 52px;
    height: 30px;
    margin: 0;
    background: var(--surface-2);
    border: var(--stroke-2) solid var(--ink);
    border-radius: var(--radius-1);
    cursor: pointer;
  }
  .toggle::after {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 18px;
    height: 18px;
    background: var(--text-muted);
    border-radius: var(--radius-0);
    transition: transform 120ms ease;
  }
  .toggle:checked {
    background: var(--lime);
  }
  .toggle:checked::after {
    background: var(--ink);
    transform: translateX(22px);
  }
  .toggle:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  :global(html[data-motion="off"]) .toggle::after {
    transition: none;
  }
  @media (prefers-reduced-motion: reduce) {
    :global(html:not([data-motion="on"])) .toggle::after {
      transition: none;
    }
  }
</style>
