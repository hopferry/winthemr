<script lang="ts">
  import type { Color } from '$lib/model';
  import { css, fromHsv, parseHex, resolve, toHex, toHsv, type Hsv } from '$lib/render/color';
  import { doc } from '$lib/state/doc.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Popover from './Popover.svelte';

  let { label, value = $bindable(), clearable = '', raw = false, bare = false, onremove }:
    { label: string; value: Color | null; /** Name for "no colour"; empty = always needs one. */ clearable?: string; /** No palette links: for the palette itself. */ raw?: boolean; bare?: boolean; onremove?: () => void } = $props();

  const palette = $derived(doc.theme?.palette ?? {});
  const now = $derived(resolve(palette, value));
  let hsv = $state<Hsv>({ h: 0, s: 0, v: 0 });
  let open = $state(false);
  // Grey has no hue; keep the last one so the sliders do not jump.
  $effect(() => { const n = toHsv(now); if (toHex(fromHsv(hsv, now.a)) !== toHex(now)) hsv = n.s < 0.001 ? { ...n, h: hsv.h } : n; });

  const set = (h: Hsv, a = now.a || 1) => { hsv = h; value = toHex(fromHsv(h, a)); };
  function field(e: PointerEvent) {
    const el = e.currentTarget as HTMLElement, r = el.getBoundingClientRect(), c = (n: number) => Math.max(0, Math.min(1, n));
    if (e.type === 'pointerdown') el.setPointerCapture(e.pointerId); else if (!el.hasPointerCapture(e.pointerId)) return;
    set({ ...hsv, s: c((e.clientX - r.left) / r.width), v: 1 - c((e.clientY - r.top) / r.height) });
  }
  function nudge(e: KeyboardEvent) {
    const d = { ArrowLeft: [-0.02, 0], ArrowRight: [0.02, 0], ArrowUp: [0, 0.02], ArrowDown: [0, -0.02] }[e.key];
    if (!d) return;
    e.preventDefault(); set({ ...hsv, s: Math.max(0, Math.min(1, hsv.s + d[0])), v: Math.max(0, Math.min(1, hsv.v + d[1])) });
  }
  const typed = (e: Event & { currentTarget: HTMLInputElement }) => { const c = parseHex(e.currentTarget.value.startsWith('#') ? e.currentTarget.value : `#${e.currentTarget.value}`); if (c) value = toHex(c); e.currentTarget.value = toHex(now); };
  const dropper = 'EyeDropper' in window;
  async function sip() { try { const got = await new (window as unknown as { EyeDropper: new () => { open(): Promise<{ sRGBHex: string }> } }).EyeDropper().open(); const c = parseHex(got.sRGBHex); if (c) value = toHex({ ...c, a: now.a || 1 }); } catch { /* Escape */ } }
  const linked = $derived(value?.startsWith('$') ? value.slice(1) : null);
  const NAMES: Record<string, string> = { accent: 'Main', accent2: 'Second', bg: 'Back', surface: 'Surface', text: 'Text', muted: 'Quiet' };
</script>

{#snippet swatch()}<span class={['swatch', { none: !value }]}><i style:background={css(now)}></i>{#if linked && !raw}<b title="Linked to {linked}"></b>{/if}</span>{/snippet}

<div class={['color', { bare }]}>
  {#if !bare}<span class="name">{label}</span>{/if}
  {#if !bare}<span class="hint code">{linked ? NAMES[linked] ?? linked : value ? toHex(now) : clearable}</span>{/if}
  <Popover button={swatch} label="{label} colour" class="trigger" bind:open>
    {#if !raw}
      <div class="links" role="group" aria-label="Theme colours">
        {#each Object.keys(palette) as k (k)}
          <button type="button" class={['link', { on: value === `$${k}` }]} onclick={() => (value = `$${k}`)} title="Follow the theme's {NAMES[k] ?? k} colour"><i style:background={css(resolve(palette, `$${k}`))}></i>{NAMES[k] ?? k}</button>
        {/each}
      </div>
    {/if}
    <div class="sv" role="slider" tabindex="0" aria-label="Shade" aria-valuenow={Math.round(hsv.s * 100)} aria-valuetext="{Math.round(hsv.s * 100)}% strong, {Math.round(hsv.v * 100)}% bright" style:--h={css(fromHsv({ h: hsv.h, s: 1, v: 1 }))} onpointerdown={field} onpointermove={field} onkeydown={nudge}>
      <i style="left:{hsv.s * 100}%;top:{(1 - hsv.v) * 100}%;background:{css({ ...now, a: 1 })}"></i>
    </div>
    <input class="hue" type="range" aria-label="Hue" min="0" max="359" step="1" value={hsv.h} oninput={(e) => set({ ...hsv, h: Number(e.currentTarget.value) })} />
    <input class="alpha" type="range" aria-label="Opacity" min="0" max="1" step="0.01" value={now.a} style:--c={css({ ...now, a: 1 })} oninput={(e) => (value = toHex({ ...now, a: Number(e.currentTarget.value) }))} />
    <div class="row foot">
      <input class="input" aria-label="Colour code" value={toHex(now)} onchange={typed} spellcheck="false" />
      {#if dropper}<button type="button" class="btn small square" title="Pick from the screen" aria-label="Pick from the screen" onclick={sip}><Icon name="pipette" size={15} /></button>{/if}
      {#if clearable}<button type="button" class="btn small" onclick={() => { value = null; open = false; }}>{clearable}</button>{/if}
      {#if onremove}<button type="button" class="btn small square bad" title="Remove" aria-label="Remove" onclick={() => { open = false; onremove?.(); }}><Icon name="trash" size={15} /></button>{/if}
    </div>
  </Popover>
</div>

<style>
  .color { display: flex; align-items: center; gap: 8px; min-height: 36px; } .bare { min-height: 0; }
  .name { flex: 1; font-weight: 550; } .code { font-variant-numeric: tabular-nums; }
  .color :global(.trigger) { border-radius: 9px; }
  .swatch { position: relative; display: block; width: 34px; height: 26px; border-radius: 9px; overflow: hidden; background: repeating-conic-gradient(#bbb 0 25%, #fff 0 50%) 0 0 / 10px 10px; box-shadow: 0 0 0 1px var(--line-2); transition: transform .2s var(--spring); }
  .swatch:hover { transform: scale(1.08); }
  .swatch i { position: absolute; inset: 0; } .swatch::after { content: ''; position: absolute; inset: 0; border-radius: inherit; box-shadow: inset 0 0 0 1px #0002; }
  .swatch b { position: absolute; right: 3px; bottom: 3px; width: 6px; height: 6px; border-radius: 50%; background: #fff; box-shadow: 0 0 0 1px #14171a; z-index: 1; }
  .none { background: linear-gradient(to top right, transparent 47%, #e5484d 47% 53%, transparent 53%), var(--raise); }
  .links { display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px; margin-bottom: 10px; }
  .link { display: flex; align-items: center; gap: 6px; padding: 5px 7px; border-radius: 8px; font-size: 12px; font-weight: 600; overflow: hidden; }
  .link:hover { background: var(--hover); } .link.on { background: var(--press); box-shadow: inset 0 0 0 1.5px var(--focus); }
  .link i { width: 14px; height: 14px; border-radius: 5px; flex: none; box-shadow: 0 0 0 1px var(--line-2); }
  .sv { position: relative; height: 140px; border-radius: 10px; touch-action: none; background: linear-gradient(to top, #000, transparent), linear-gradient(to right, #fff, var(--h)); box-shadow: inset 0 0 0 1px var(--line); cursor: crosshair; }
  .sv i { position: absolute; width: 16px; height: 16px; margin: -8px; border-radius: 50%; box-shadow: 0 0 0 2px #fff, 0 0 0 3.5px #14171a; }
  .hue, .alpha { appearance: none; display: block; width: 100%; height: 14px; margin: 12px 0 0; border-radius: 7px; }
  .hue { background: linear-gradient(90deg, red, #ff0, #0f0, #0ff, #00f, #f0f, red); }
  .alpha { background: linear-gradient(90deg, transparent, var(--c)), repeating-conic-gradient(#bbb 0 25%, #fff 0 50%) 0 0 / 10px 10px; }
  .hue::-webkit-slider-thumb, .alpha::-webkit-slider-thumb { appearance: none; width: 12px; height: 20px; border-radius: 5px; background: #fff; box-shadow: 0 0 0 1.5px #14171a; }
  .foot { margin-top: 12px; }
</style>
