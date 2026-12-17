<!--
  A native range input under the .onda-slider skin. The input sits invisibly on
  top of the drawing, so keyboard, screen readers and pointer all use the real control.
-->
<script lang="ts">
  let {
    value = $bindable(0),
    min = 0,
    max = 100,
    step = 1,
    label,
    valueText,
    knob = "always",
    disabled = false,
    oninput,
    onchange,
  }: {
    value?: number;
    min?: number;
    max?: number;
    step?: number;
    label: string;
    valueText?: string;
    knob?: "always" | "hover";
    disabled?: boolean;
    /** Every step while dragging or typing. */
    oninput?: (value: number) => void;
    /** When a drag ends or a key step lands. */
    onchange?: (value: number) => void;
  } = $props();

  const pct = $derived(max > min ? ((value - min) / (max - min)) * 100 : 0);
</script>

<div class="slider" class:knob-on-hover={knob === "hover"} class:is-disabled={disabled}>
  <div class="onda-slider">
    <div class="onda-slider__fill" style:width="{pct}%"></div>
    <div class="onda-slider__knob" style:left="{pct}%"></div>
  </div>
  <input
    type="range"
    {min}
    {max}
    {step}
    {disabled}
    bind:value
    oninput={(e) => oninput?.(e.currentTarget.valueAsNumber)}
    onchange={(e) => onchange?.(e.currentTarget.valueAsNumber)}
    aria-label={label}
    aria-valuetext={valueText}
  />
</div>

<style>
  .slider {
    position: relative;
    display: flex;
    align-items: center;
    height: 24px;
    width: 100%;
  }
  .slider .onda-slider {
    flex: 1;
  }
  input {
    position: absolute;
    left: 0;
    top: 50%;
    width: 100%;
    height: 44px;
    margin: 0;
    transform: translateY(-50%);
    opacity: 0;
    cursor: pointer;
  }
  input:disabled {
    cursor: not-allowed;
  }
  .slider:has(input:focus-visible) .onda-slider {
    outline: 3px solid var(--focus);
    outline-offset: 2px;
  }
  .knob-on-hover .onda-slider__knob {
    opacity: 0;
  }
  .knob-on-hover:hover .onda-slider__knob,
  .knob-on-hover:focus-within .onda-slider__knob {
    opacity: 1;
  }
  .is-disabled {
    opacity: 0.5;
  }
</style>
