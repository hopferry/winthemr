<script lang="ts">
  // Selecting, dragging, sizing and turning things on a canvas, by mouse,
  // touch or keyboard. Used for widgets on the desktop and layers in a widget.
  import type { Box } from '$lib/render/scene';
  import { angleTo, bounds, overlaps, resize, snap, union, type Guide, type Handle, type Item } from './geometry';

  export interface Thing extends Item { name: string; locked?: boolean }
  interface Props {
    items: Thing[]; selected: string[]; area: Box; zoom: number; snapping: boolean; margin?: number;
    onmove: (id: string, x: number, y: number) => void; onsize: (id: string, box: Box) => void; onturn: (id: string, turn: number) => void;
    onopen?: (id: string) => void; onkey?: (e: KeyboardEvent) => boolean;
  }
  let { items, selected = $bindable(), area, zoom, snapping, margin = 0, onmove, onsize, onturn, onopen, onkey }: Props = $props();

  let guides = $state<Guide[]>([]);
  let lasso = $state<Box | null>(null);
  let badge = $state<{ x: number; y: number; text: string } | null>(null);
  let root: HTMLDivElement;

  const chosen = $derived(items.filter((i) => selected.includes(i.id)));
  const solo = $derived(chosen.length === 1 ? chosen[0] : null);
  const HANDLES: Handle[] = ['nw', 'n', 'ne', 'e', 'se', 's', 'sw', 'w'];
  const point = (e: PointerEvent) => { const r = root.getBoundingClientRect(); return { x: (e.clientX - r.left) / zoom + area.x, y: (e.clientY - r.top) / zoom + area.y }; };
  const css = (b: Box) => `left:${(b.x - area.x) * zoom}px;top:${(b.y - area.y) * zoom}px;width:${b.w * zoom}px;height:${b.h * zoom}px`;

  function track(e: PointerEvent, move: (e: PointerEvent, dx: number, dy: number) => void, end?: () => void) {
    const from = point(e), el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    const go = (m: PointerEvent) => { const p = point(m); move(m, p.x - from.x, p.y - from.y); };
    const stop = () => { el.removeEventListener('pointermove', go); el.removeEventListener('pointerup', stop); el.removeEventListener('pointercancel', stop); guides = []; badge = null; end?.(); };
    el.addEventListener('pointermove', go); el.addEventListener('pointerup', stop); el.addEventListener('pointercancel', stop);
  }

  function grab(e: PointerEvent, item: Thing) {
    if (e.button !== 0) return;
    e.stopPropagation();
    const add = e.shiftKey || e.ctrlKey;
    const was = selected.includes(item.id);
    if (add) selected = was ? selected.filter((i) => i !== item.id) : [...selected, item.id]; else if (!was) selected = [item.id];
    const moving = items.filter((i) => selected.includes(i.id) && !i.locked);
    if (!moving.length) return;
    const start = moving.map((m) => ({ id: m.id, ...m.box }));
    const whole = union(moving.map(bounds)), others = items.filter((i) => !selected.includes(i.id)).map(bounds);
    let moved = false;
    track(e, (m, dx, dy) => {
      if (!moved && Math.hypot(dx, dy) * zoom < 4) return;
      moved = true;
      if (m.shiftKey) { if (Math.abs(dx) > Math.abs(dy)) dy = 0; else dx = 0; }
      const at = { ...whole, x: whole.x + dx, y: whole.y + dy };
      const s = snapping && !m.altKey ? snap(at, others, area, 7 / zoom, margin) : { dx: 0, dy: 0, guides: [] };
      guides = s.guides;
      for (const b of start) onmove(b.id, b.x + dx + s.dx, b.y + dy + s.dy);
      badge = { x: at.x + s.dx, y: at.y + s.dy - 8 / zoom, text: `${Math.round(at.x + s.dx)}, ${Math.round(at.y + s.dy)}` };
    }, () => { if (!moved && was && !add && selected.length > 1) selected = [item.id]; });
  }

  function pull(e: PointerEvent, item: Thing, h: Handle) {
    e.stopPropagation();
    const from = { ...item.box };
    track(e, (m, dx, dy) => {
      const b = resize(from, item.turn, h, dx, dy, { ratio: m.shiftKey });
      onsize(item.id, b);
      badge = { x: b.x, y: b.y - 8 / zoom, text: `${Math.round(b.w)} × ${Math.round(b.h)}` };
    });
  }
  function turn(e: PointerEvent, item: Thing) {
    e.stopPropagation();
    track(e, (m) => { const p = point(m), a = angleTo(item.box, p.x, p.y, m.shiftKey ? 15 : 0); onturn(item.id, a); badge = { x: item.box.x, y: item.box.y - 8 / zoom, text: `${a}°` }; });
  }
  function sweep(e: PointerEvent) {
    if (e.button !== 0) return;
    const from = point(e), keep = e.shiftKey ? selected : [];
    selected = keep;
    track(e, (_, dx, dy) => {
      lasso = { x: Math.min(from.x, from.x + dx), y: Math.min(from.y, from.y + dy), w: Math.abs(dx), h: Math.abs(dy) };
      selected = [...new Set([...keep, ...items.filter((i) => overlaps(bounds(i), lasso!)).map((i) => i.id)])];
    }, () => (lasso = null));
  }

  function key(e: KeyboardEvent, item: Thing) {
    if (e.key === 'Enter' && onopen) { e.preventDefault(); onopen(item.id); return; }
    if (e.key === ' ') { e.preventDefault(); selected = selected.includes(item.id) ? selected.filter((i) => i !== item.id) : [...selected, item.id]; return; }
    const step = e.shiftKey ? 10 : 1;
    const d = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[e.key];
    if (d && !e.ctrlKey) {
      e.preventDefault();
      if (e.altKey && !item.locked) { onsize(item.id, { ...item.box, w: Math.max(8, item.box.w + d[0]), h: Math.max(8, item.box.h + d[1]) }); return; }
      for (const c of chosen) if (!c.locked) onmove(c.id, c.box.x + d[0], c.box.y + d[1]);
      return;
    }
    if (onkey?.(e)) e.preventDefault();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="layer" bind:this={root} onpointerdown={sweep}>
  {#each items as item (item.id)}
    <button class={['thing', { on: selected.includes(item.id), locked: item.locked }]} style="{css(item.box)};transform:rotate({item.turn}deg)" aria-label="{item.name}{item.locked ? ', locked' : ''}" aria-pressed={selected.includes(item.id)}
      onpointerdown={(e) => grab(e, item)} ondblclick={() => onopen?.(item.id)} onfocus={(e) => { if (e.currentTarget.matches(':focus-visible') && !selected.includes(item.id)) selected = [item.id]; }} onkeydown={(e) => key(e, item)}></button>
  {/each}

  {#if solo && !solo.locked}
    <div class="frame" style="{css(solo.box)};transform:rotate({solo.turn}deg)">
      {#each HANDLES.filter((h) => h.length > 1 || Math.min(solo.box.w, solo.box.h) * zoom > 58) as h (h)}<span class="handle {h}" role="presentation" onpointerdown={(e) => pull(e, solo, h)}></span>{/each}
      <span class="spin" role="presentation" onpointerdown={(e) => turn(e, solo)}></span>
    </div>
  {/if}

  {#each guides as g, i (i)}
    <i class="guide" style={g.axis === 'x' ? `left:${(g.at - area.x) * zoom}px;top:${(g.from - area.y) * zoom}px;height:${(g.to - g.from) * zoom}px;width:1px` : `top:${(g.at - area.y) * zoom}px;left:${(g.from - area.x) * zoom}px;width:${(g.to - g.from) * zoom}px;height:1px`}></i>
  {/each}
  {#if lasso}<i class="lasso" style={css(lasso)}></i>{/if}
  {#if badge}<span class="badge" style="left:{(badge.x - area.x) * zoom}px;top:{(badge.y - area.y) * zoom}px">{badge.text}</span>{/if}
</div>

<style>
  .layer { position: absolute; inset: 0; touch-action: none; }
  .thing { position: absolute; border-radius: 4px; cursor: grab; outline-offset: 0; }
  .thing:hover { box-shadow: 0 0 0 1.5px #fff, 0 0 0 2.5px #14171a; }
  .thing.on { box-shadow: 0 0 0 2px var(--sun), 0 0 0 3px #14171a; }
  .thing:active { cursor: grabbing; }
  .thing.locked { cursor: default; }
  .thing.on.locked { box-shadow: 0 0 0 1.5px #ff8a70, 0 0 0 2.5px #14171a; }
  .thing:focus-visible { outline: 3px solid var(--sun); outline-offset: 3px; }
  .frame { position: absolute; pointer-events: none; }
  .handle, .spin { position: absolute; width: 22px; height: 22px; margin: -11px; pointer-events: auto; }
  .handle::after, .spin::after { content: ''; position: absolute; inset: 6px; border-radius: 3px; background: var(--sun); box-shadow: 0 0 0 1.5px #14171a; transition: transform .15s var(--spring); }
  .handle:hover::after, .spin:hover::after { transform: scale(1.35); }
  .n, .s { left: 50%; cursor: ns-resize; } .e, .w { top: 50%; cursor: ew-resize; }
  .n, .ne, .nw { top: 0; } .s, .se, .sw { top: 100%; } .w, .nw, .sw { left: 0; } .e, .ne, .se { left: 100%; }
  .nw, .se { cursor: nwse-resize; } .ne, .sw { cursor: nesw-resize; }
  .n::after, .s::after { inset: 8px 4px; } .e::after, .w::after { inset: 4px 8px; }
  .spin { left: 50%; top: -26px; cursor: grab; }
  .spin::after { border-radius: 50%; }
  .spin::before { content: ''; position: absolute; left: 10.5px; top: 16px; height: 16px; width: 1.5px; background: var(--sun); }
  .guide { position: absolute; background: #ff4f8b; box-shadow: 0 0 0 .5px #ffffff8c; pointer-events: none; }
  .lasso { position: absolute; background: #ffd21f2e; box-shadow: inset 0 0 0 1.5px var(--sun); border-radius: 3px; pointer-events: none; }
  .badge { position: absolute; transform: translateY(-100%); padding: 2px 7px; border-radius: 6px; background: var(--sun); color: var(--on-sun); font: 650 11.5px var(--font); font-variant-numeric: tabular-nums; pointer-events: none; white-space: nowrap; }
</style>
