<script lang="ts">
  // The corners of an area, or the points of a path.
  import type { Box } from '$lib/render/scene';
  let { points, zoom, area, closed, label }: { points: [number, number][]; zoom: number; area: Box; closed: boolean; label: string } = $props();
  let root: HTMLDivElement;
  const keep = (x: number, y: number): [number, number] => [Math.round(Math.max(0, Math.min(area.w, x))), Math.round(Math.max(0, Math.min(area.h, y)))];
  const middles = $derived(points.map((p, i) => ({ i, to: points[(i + 1) % points.length], p })).filter(({ i }) => closed || i < points.length - 1).map(({ i, p, to }) => ({ i, x: (p[0] + to[0]) / 2, y: (p[1] + to[1]) / 2 })));
  const least = $derived(closed ? 3 : 2);
  function drag(e: PointerEvent, i: number) {
    if (e.button !== 0) return;
    e.stopPropagation(); e.preventDefault();
    const go = (m: PointerEvent) => { const r = root.getBoundingClientRect(); points[i] = keep((m.clientX - r.left) / zoom, (m.clientY - r.top) / zoom); };
    const end = () => { removeEventListener('pointermove', go); removeEventListener('pointerup', end); removeEventListener('pointercancel', end); };
    addEventListener('pointermove', go); addEventListener('pointerup', end); addEventListener('pointercancel', end);
    (root.querySelectorAll('.corner')[i] as HTMLElement | undefined)?.focus();
  }
  function whole(e: PointerEvent) {
    e.stopPropagation();
    const from = points.map((p) => [...p]), x = e.clientX, y = e.clientY, xs = from.map((p) => p[0]), ys = from.map((p) => p[1]);
    const go = (m: PointerEvent) => { const dx = Math.max(-Math.min(...xs), Math.min(area.w - Math.max(...xs), (m.clientX - x) / zoom)), dy = Math.max(-Math.min(...ys), Math.min(area.h - Math.max(...ys), (m.clientY - y) / zoom)); from.forEach((p, i) => (points[i] = keep(p[0] + dx, p[1] + dy))); };
    const end = () => { removeEventListener('pointermove', go); removeEventListener('pointerup', end); };
    addEventListener('pointermove', go); addEventListener('pointerup', end);
  }
  function key(e: KeyboardEvent, i: number) {
    const s = e.shiftKey ? 50 : 10, d = { ArrowLeft: [-s, 0], ArrowRight: [s, 0], ArrowUp: [0, -s], ArrowDown: [0, s] }[e.key];
    if (d) { e.preventDefault(); points[i] = keep(points[i][0] + d[0], points[i][1] + d[1]); }
    if ((e.key === 'Delete' || e.key === 'Backspace') && points.length > least) { e.preventDefault(); e.stopPropagation(); points.splice(i, 1); }
  }
  function add(e: PointerEvent | MouseEvent, i: number, x: number, y: number) { points.splice(i + 1, 0, keep(x, y)); if (e instanceof PointerEvent && e.type === 'pointerdown') drag(e, i + 1); }
  const list = $derived(points.map((p) => p.join()).join(' '));
</script>

<div class="shape" bind:this={root}>
  <svg viewBox="0 0 {area.w} {area.h}" aria-hidden="true">
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    {#if closed}<polygon points={list} onpointerdown={whole} />{:else}<polyline points={list} onpointerdown={whole} />{/if}
  </svg>
  {#each middles as m (m.i)}<button type="button" class="mid" style="left:{m.x * zoom}px;top:{m.y * zoom}px" aria-label="Add a point after {m.i + 1}" onpointerdown={(e) => { if (e.button === 0) add(e, m.i, m.x, m.y); }} onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); add(e as unknown as MouseEvent, m.i, m.x, m.y); } }}></button>{/each}
  {#each points as p, i (i)}<button type="button" class="corner" style="left:{p[0] * zoom}px;top:{p[1] * zoom}px" aria-label="{label}, point {i + 1}. Arrow keys move it, Delete removes it" title="Drag. Double-click removes it" onpointerdown={(e) => drag(e, i)} ondblclick={() => { if (points.length > least) points.splice(i, 1); }} onkeydown={(e) => key(e, i)}></button>{/each}
</div>

<style>
  .shape, svg { position: absolute; inset: 0; width: 100%; height: 100%; } svg { overflow: visible; }
  polygon, polyline { fill: #ffd21f3d; stroke: var(--sun); stroke-width: 2.5px; vector-effect: non-scaling-stroke; stroke-linejoin: round; cursor: move; } polyline { fill: none; stroke-width: 5px; }
  button { position: absolute; width: 26px; height: 26px; margin: -13px; cursor: grab; } button::after { content: ''; position: absolute; inset: 6px; border-radius: 4px; background: var(--sun); box-shadow: 0 0 0 1.5px #14171a; transition: transform .15s var(--spring); }
  button:hover::after { transform: scale(1.25); } .mid::after { inset: 9px; border-radius: 50%; background: #fff; } button:focus-visible { outline: 3px solid var(--sun); outline-offset: -2px; border-radius: 8px; }
</style>
