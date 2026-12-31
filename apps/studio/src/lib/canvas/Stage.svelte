<script lang="ts">
  // The big live desktop with everything on it movable, and its toolbar.
  import { onMount, tick } from 'svelte';
  import Desktop from '$lib/render/Desktop.svelte';
  import type { DesktopPainter, Show } from '$lib/render/desktop';
  import { moveTo, nearestAnchor, place, reanchor, round } from '$lib/render/place';
  import { taskbarHeight } from '$lib/render/shell';
  import type { Box } from '$lib/render/scene';
  import { doc } from '$lib/state/doc.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import type { IconName } from '$lib/ui/icons';
  import Handles, { type Thing } from './Handles.svelte';
  import { align, spread, type Align } from './geometry';

  let { simple = false }: { simple?: boolean } = $props();

  const SCREENS = [[1366, 768], [1536, 864], [1920, 1080], [2560, 1440], [3440, 1440], [1920, 1200]] as const;
  let port = $state<HTMLDivElement>();
  let room = $state({ w: 800, h: 500 });
  let zoomed = $state<number | null>(null); // null = fit
  let snapping = $state(true);
  let safe = $state(false);
  let trying = $state(false);
  let show = $state<Partial<Show>>({ icons: false });
  let painter = $state.raw<DesktopPainter | null>(null);

  const theme = $derived(doc.theme!);
  const screen = $derived(doc.screen);
  const fit = $derived(Math.max(0.1, Math.min((room.w - 48) / screen.w, (room.h - 40) / screen.h)));
  const zoom = $derived(zoomed ?? fit);
  const area = $derived<Box>({ x: 0, y: 0, ...screen });
  const things = $derived<Thing[]>(theme.widgets.filter((w) => w.monitor === doc.monitor).map((w) => ({ id: w.id, name: w.name, box: place(w, screen), turn: w.rotation, locked: w.locked })));
  const floor = $derived(taskbarHeight({ theme }));
  // Where the pointer itself is what to look at, nothing can be dragged.
  const pointing = $derived(trying || doc.panel === 'mouse' || doc.panel === 'dock' || (doc.panel === 'taskbar' && !simple && theme.taskbar.magnify > 1));
  const startOpen = $derived(doc.panel === 'start' && !simple);

  onMount(() => { const o = new ResizeObserver(() => { if (port) room = { w: port.clientWidth, h: port.clientHeight }; }); o.observe(port!); return () => o.disconnect(); });

  const move = (id: string, x: number, y: number) => { const w = doc.widget(id); if (w) moveTo(w, screen, x, y); };
  function size(id: string, b: Box) { const w = doc.widget(id); if (!w) return; w.width = round(b.w / w.scale); w.height = round(b.h / w.scale); moveTo(w, screen, b.x, b.y); }
  // Holding on to the nearest corner keeps a layout right on other screens.
  function dropped() { for (const w of doc.chosen) if (!w.locked) reanchor(w, screen, nearestAnchor(place(w, screen), screen)); }
  const line = (how: Align) => { for (const [id, p] of align(things.filter((t) => doc.selected.includes(t.id) && !t.locked), how, { ...area, h: area.h - floor })) move(id, p.x, p.y); dropped(); };
  const even = (axis: 'x' | 'y') => { for (const [id, p] of spread(things.filter((t) => doc.selected.includes(t.id) && !t.locked), axis)) move(id, p.x, p.y); };

  function key(e: KeyboardEvent): boolean {
    if (e.key === 'Delete' || e.key === 'Backspace') { doc.removeSelected(); return true; }
    if (e.key === ']') { doc.stack(e.ctrlKey ? 'front' : 'up'); return true; }
    if (e.key === '[') { doc.stack(e.ctrlKey ? 'back' : 'down'); return true; }
    if (e.key === 'Escape') { doc.selected = []; return true; }
    if (e.ctrlKey && e.key.toLowerCase() === 'd') { doc.duplicate(); return true; }
    if (e.ctrlKey && e.key.toLowerCase() === 'a') { doc.selected = things.map((t) => t.id); return true; }
    return false;
  }

  async function zoomTo(next: number | null, e?: WheelEvent) {
    const before = zoom, el = port!, x = e ? e.clientX - el.getBoundingClientRect().left : el.clientWidth / 2, y = e ? e.clientY - el.getBoundingClientRect().top : el.clientHeight / 2;
    const at = { x: (el.scrollLeft + x) / before, y: (el.scrollTop + y) / before };
    zoomed = next === null ? null : Math.max(fit * 0.5, Math.min(3, next));
    await tick();
    el.scrollTo(at.x * zoom - x, at.y * zoom - y);
  }
  const wheel = (e: WheelEvent) => { if (!e.ctrlKey) return; e.preventDefault(); void zoomTo(zoom * Math.exp(-e.deltaY / 400), e); };

  const LINE: [Align, IconName, string][] = [['left', 'alignLeft', 'Line up left'], ['center', 'alignCenter', 'Centre'], ['right', 'alignRight', 'Line up right'], ['top', 'alignTop', 'Line up top'], ['middle', 'alignMiddle', 'Middle'], ['bottom', 'alignBottom', 'Line up bottom']];
  const allLocked = $derived(doc.chosen.length > 0 && doc.chosen.every((w) => w.locked));
</script>

<section class="stage" aria-label="Desktop">
  <div class={['port scroll', { free: zoomed !== null }]} bind:this={port} onwheel={wheel}>
    <div class="desk" style="width:{screen.w * zoom}px;height:{screen.h * zoom}px">
      <Desktop {theme} width={screen.w} height={screen.h} monitor={doc.monitor} show={{ ...show, start: startOpen }} pointer={pointing} shaderWidth={1280} fps={30} bind:painter label="Your desktop" />
      {#if !pointing}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="over" onpointerup={() => queueMicrotask(dropped)}>
          <Handles items={things} bind:selected={doc.selected} {area} {zoom} {snapping} margin={40} onmove={move} onsize={size} onturn={(id, t) => { const w = doc.widget(id); if (w) w.rotation = t; }} onopen={simple ? undefined : (id) => doc.enter(id)} onkey={key} />
        </div>
      {/if}
      {#if safe}<i class="safe" style="inset:{40 * zoom}px {40 * zoom}px {(40 + floor) * zoom}px"></i><i class="keep" style="height:{floor * zoom}px"></i>{/if}
    </div>
  </div>

  {#if doc.selected.length && !pointing}
    <div class="bar pick" role="toolbar" aria-label="Selection">
      {#each LINE as [how, icon, label] (how)}<button class="btn flat small square" aria-label={label} title={label} onclick={() => line(how)}><Icon name={icon} size={17} /></button>{/each}
      {#if doc.selected.length > 2}<button class="btn flat small square" title="Even gaps" aria-label="Even gaps" onclick={() => even('x')}><Icon name="spread" size={17} /></button>{/if}
      <i class="gap"></i>
      <button class="btn flat small square" title="Bring forward  ]" aria-label="Bring forward" onclick={() => doc.stack('up')}><Icon name="front" size={17} /></button>
      <button class="btn flat small square" title="Send back  [" aria-label="Send back" onclick={() => doc.stack('down')}><Icon name="behind" size={17} /></button>
      <button class="btn flat small square" title={allLocked ? 'Unlock' : 'Lock in place'} aria-label={allLocked ? 'Unlock' : 'Lock in place'} aria-pressed={allLocked} onclick={() => { const to = !allLocked; for (const w of doc.chosen) w.locked = to; }}><Icon name={allLocked ? 'lock' : 'unlock'} size={17} /></button>
      <button class="btn flat small square" title="Duplicate  Ctrl+D" aria-label="Duplicate" onclick={() => doc.duplicate()}><Icon name="copy" size={17} /></button>
      <button class="btn flat small square bad" title="Delete" aria-label="Delete" onclick={() => doc.removeSelected()}><Icon name="trash" size={17} /></button>
    </div>
  {/if}

  <div class="bar base" role="toolbar" aria-label="View">
    <button class="btn flat small" aria-pressed={trying} title="Move the pointer over the desktop to try it" onclick={() => (trying = !trying)}><Icon name={trying ? 'pause' : 'play'} size={14} />{trying ? 'Stop' : 'Try it'}</button>
    <i class="gap"></i>
    <label class="pickone"><span class="sr">Screen size</span><Icon name="monitor" size={15} />
      <select value="{screen.w}x{screen.h}" onchange={(e) => { const [w, h] = e.currentTarget.value.split('x').map(Number); doc.screen = { w, h }; }}>
        {#each SCREENS as [w, h] (`${w}x${h}`)}<option value="{w}x{h}">{w} × {h}</option>{/each}
      </select></label>
    {#if !simple}
      <label class="pickone"><span class="sr">Monitor</span>
        <select value={doc.monitor} onchange={(e) => { doc.monitor = Number(e.currentTarget.value); doc.selected = []; }}>{#each [0, 1, 2] as m (m)}<option value={m}>Screen {m + 1}</option>{/each}</select></label>
      <button class="btn flat small square" aria-pressed={snapping} title="Snap to edges" aria-label="Snap to edges" onclick={() => (snapping = !snapping)}><Icon name="magnet" size={16} /></button>
      <button class="btn flat small square" aria-pressed={safe} title="Safe area" aria-label="Safe area" onclick={() => (safe = !safe)}><Icon name="guides" size={16} /></button>
      <button class="btn flat small square" aria-pressed={show.icons} title="Desktop icons" aria-label="Desktop icons" onclick={() => (show = { ...show, icons: !show.icons })}><Icon name="folder" size={16} /></button>
    {/if}
    <i class="gap"></i>
    <button class="btn flat small square" title="Zoom out" aria-label="Zoom out" onclick={() => zoomTo(zoom / 1.25)}><Icon name="minus" size={15} /></button>
    <button class="btn flat small pct" title="Fit the window" onclick={() => zoomTo(null)}>{zoomed === null ? 'Fit' : `${Math.round(zoom * 100)}%`}</button>
    <button class="btn flat small square" title="Zoom in" aria-label="Zoom in" onclick={() => zoomTo(zoom * 1.25)}><Icon name="plus" size={15} /></button>
  </div>
</section>

<style>
  .stage { position: relative; min-width: 0; min-height: 0; background: var(--ground) radial-gradient(var(--dot) 1.2px, transparent 1.3px) 0 0 / 18px 18px; overflow: hidden; }
  .port { position: absolute; inset: 0 0 44px; display: grid; place-items: center; overflow: hidden; }
  .port.free { overflow: auto; place-items: safe center; }
  .desk { position: relative; border-radius: 10px; box-shadow: 0 0 0 5px #14171a, 0 0 0 6px var(--line-2), 0 24px 60px -12px #0008; margin: 20px 24px; flex: none; }
  .desk :global(canvas) { border-radius: 6px; }
  .over { position: absolute; inset: 0; }
  .safe { position: absolute; border: 1.5px dashed #ff4f8b; border-radius: 4px; pointer-events: none; }
  .keep { position: absolute; inset: auto 0 0; background: repeating-linear-gradient(45deg, #ff4f8b4d 0 6px, transparent 6px 12px); pointer-events: none; }
  .bar { position: absolute; left: 50%; transform: translateX(-50%); display: flex; align-items: center; gap: 2px; padding: 4px; border-radius: 13px; background: var(--panel); box-shadow: inset 0 0 0 1px var(--line), var(--shadow); }
  .base { bottom: 8px; } .pick { top: 10px; }
  .gap { width: 1px; height: 18px; margin: 0 5px; background: var(--line-2); }
  .pct { min-width: 46px; font-variant-numeric: tabular-nums; }
  .pickone { display: flex; align-items: center; gap: 6px; padding-left: 7px; border-radius: 9px; }
  .pickone:hover { background: var(--hover); }
  .pickone select { appearance: none; border: 0; background: none; min-height: 28px; padding: 0 8px 0 0; font-weight: 600; font-size: 12.5px; border-radius: 9px; }
</style>
