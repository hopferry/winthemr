<script lang="ts">
  // One widget, big, with its layers movable.
  import { onMount } from 'svelte';
  import { slotFor, type Theme } from '$lib/model';
  import Desktop from '$lib/render/Desktop.svelte';
  import { round } from '$lib/render/place';
  import { doc } from '$lib/state/doc.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Handles, { type Thing } from './Handles.svelte';
  import { align, type Align } from './geometry';
  import type { IconName } from '$lib/ui/icons';

  const w = $derived(doc.open_!);
  let port = $state<HTMLDivElement>();
  let room = $state({ w: 800, h: 500 });
  let hide = $state(false);
  onMount(() => { const o = new ResizeObserver(() => { if (port) room = { w: port.clientWidth, h: port.clientHeight }; }); o.observe(port!); return () => o.disconnect(); });
  const PAD = 60;
  const zoom = $derived(Math.max(0.2, Math.min(4, (room.w - 40) / (w.width + PAD * 2), (room.h - 90) / (w.height + PAD * 2))));
  const area = $derived({ x: 0, y: 0, w: w.width, h: w.height });
  const scene = $derived<Theme>({ ...doc.theme!, widgets: [{ ...w, anchor: 'topLeft', x: PAD, y: PAD, scale: 1, rotation: 0, monitor: 0 }], wallpapers: [slotFor(doc.theme!, doc.monitor)].map((s) => ({ ...s, monitor: null })) });
  const items = $derived<Thing[]>(w.layers.map((l, i) => ({ id: l.id, name: l.content.type === 'text' ? `Text ${l.content.text}` : `${l.content.type} ${i + 1}`, box: { x: l.x, y: l.y, w: l.width, h: l.height }, turn: l.rotation })));
  const at = (id: string) => w.layers.find((l) => l.id === id);
  const move = (id: string, x: number, y: number) => { const l = at(id); if (l) { l.x = round(x); l.y = round(y); } };
  function key(e: KeyboardEvent) {
    if (e.key === 'Delete' || e.key === 'Backspace') { w.layers = w.layers.filter((l) => !doc.layers.includes(l.id)); doc.layers = []; return true; }
    if (e.key === ']') { doc.stackLayers(e.ctrlKey ? 'front' : 'up'); return true; }
    if (e.key === '[') { doc.stackLayers(e.ctrlKey ? 'back' : 'down'); return true; }
    if (e.key === 'Escape') { if (doc.layers.length) doc.layers = []; else doc.leave(); return true; }
    return false;
  }
  const LINE: [Align, IconName, string][] = [['left', 'alignLeft', 'Line up left'], ['center', 'alignCenter', 'Centre'], ['right', 'alignRight', 'Line up right'], ['top', 'alignTop', 'Line up top'], ['middle', 'alignMiddle', 'Middle'], ['bottom', 'alignBottom', 'Line up bottom']];
</script>

<div class="stage" role="region" bind:this={port} aria-label="Widget layers">
  <div class="desk" style="width:{(w.width + PAD * 2) * zoom}px">
    <Desktop theme={scene} root={doc.theme!.meta.id} width={w.width + PAD * 2} height={w.height + PAD * 2} show={{ taskbar: false, dock: false }} label={w.name} />
    <div class="over" style="left:{PAD * zoom}px;top:{PAD * zoom}px;width:{w.width * zoom}px;height:{w.height * zoom}px">
      {#if !hide}<Handles {items} bind:selected={doc.layers} {area} {zoom} snapping onmove={move} onsize={(id, b) => { const l = at(id); if (l) Object.assign(l, { x: round(b.x), y: round(b.y), width: round(b.w), height: round(b.h) }); }} onturn={(id, t) => { const l = at(id); if (l) l.rotation = t; }} onkey={key} />{/if}
    </div>
  </div>
  <div class="bar" role="toolbar" aria-label="Layers">
    {#each LINE as [how, icon, label] (how)}<button class="btn flat small square" title={label} aria-label={label} disabled={!doc.layers.length} onclick={() => { for (const [id, p] of align(items.filter((i) => doc.layers.includes(i.id)), how, area)) move(id, p.x, p.y); }}><Icon name={icon} size={17} /></button>{/each}
    <button class="btn flat small" aria-pressed={hide} onclick={() => (hide = !hide)}><Icon name={hide ? 'eye' : 'eyeOff'} size={15} />{hide ? 'Edit' : 'Hide frames'}</button>
  </div>
</div>

<style>
  .stage { position: relative; display: grid; place-items: center; min-width: 0; min-height: 0; overflow: hidden; padding-bottom: 44px; background: var(--ground) radial-gradient(var(--dot) 1.2px, transparent 1.3px) 0 0 / 18px 18px; } .desk { position: relative; border-radius: 16px; overflow: hidden; box-shadow: var(--shadow); } .over { position: absolute; box-shadow: 0 0 0 1px #ffffff80, 0 0 0 2px #14171a59; }
  .bar { position: absolute; bottom: 8px; display: flex; gap: 2px; padding: 4px; border-radius: 13px; background: var(--panel); box-shadow: inset 0 0 0 1px var(--line), var(--shadow); }
</style>
