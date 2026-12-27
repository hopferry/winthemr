<script lang="ts">
  let { label, value = $bindable(), min = 0, max = 100, step = 1, unit = '', scale = 1, hint = '' }:
    { label: string; value: number; min?: number; max?: number; step?: number; unit?: string; /** Shown number = value × scale. */ scale?: number; hint?: string } = $props();
  const digits = $derived(step * scale >= 1 ? 0 : step * scale >= 0.1 ? 1 : 2);
  const shown = $derived(Number((value * scale).toFixed(digits)));
  const part = $derived(Math.max(0, Math.min(1, (value - min) / (max - min || 1))) * 100);
  function typed(e: Event & { currentTarget: HTMLInputElement }) {
    const n = Number(e.currentTarget.value) / scale;
    // Typing may go past the slider's comfortable range, but not below zero ones.
    if (e.currentTarget.value !== '' && Number.isFinite(n)) value = min >= 0 ? Math.max(0, n) : n;
    e.currentTarget.value = String(shown);
  }
</script>

<div class="slider">
  <span class="label">{label}{#if hint}<small class="hint">{hint}</small>{/if}</span>
  <span class="num"><input type="number" aria-label="{label}, exact" value={shown} step={step * scale} onchange={typed} />{#if unit}<span aria-hidden="true">{unit}</span>{/if}</span>
  <input class="range" type="range" aria-label={label} {min} {max} {step} bind:value style:--part="{part}%" />
</div>

<style>
  .slider { display: grid; grid-template-columns: 1fr auto; align-items: center; column-gap: 10px; padding: 5px 0 3px; }
  .label { font-weight: 550; } small { display: block; font-weight: 450; }
  .num { display: flex; align-items: center; gap: 2px; padding: 0 6px; border-radius: 6px; color: var(--ink-2); font-size: 12.5px; }
  .num:hover, .num:focus-within { background: var(--hover); }
  .num input { width: 42px; border: 0; background: none; text-align: right; padding: 2px 0; font-weight: 600; color: var(--ink); font-variant-numeric: tabular-nums; appearance: textfield; }
  .num input::-webkit-inner-spin-button { display: none; }
  .num input:focus { outline: none; box-shadow: 0 2px 0 var(--focus); }
  .range { grid-column: 1 / -1; appearance: none; width: 100%; height: 24px; margin: 0; background: none; }
  .range::-webkit-slider-runnable-track { height: 8px; border-radius: 9px; background: linear-gradient(90deg, var(--ink) var(--part), var(--sink) 0); box-shadow: inset 0 0 0 1px var(--line); }
  .range::-webkit-slider-thumb { appearance: none; width: 16px; height: 22px; margin-top: -7px; border-radius: 6px; background: var(--sun); box-shadow: inset 0 0 0 1.5px #14171a, inset 0 -4px 0 #7a5c0059; transition: transform .18s var(--spring); }
  .range:hover::-webkit-slider-thumb { transform: scale(1.1); }
  .range:active::-webkit-slider-thumb { transform: scale(1.12, .94); }
  .range:focus-visible { outline-offset: 0; border-radius: 8px; }
</style>
