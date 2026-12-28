<script lang="ts">
  // The stage with its actors: drag things around, shape areas and paths, drop
  // pictures in, and press Play to see it all come alive in the same place.
  import { onMount } from 'svelte';
  import Handles, { type Thing } from '$lib/canvas/Handles.svelte';
  import { app, sample } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import { files } from '$lib/state/files.svelte';
  import type { Box, Scene as Painted } from '$lib/render/scene';
  import { Backdrop, paintWallpaper } from '$lib/render/scene';
  import { assets } from '$lib/render/images';
  import { resting, type Frame } from '$lib/render/stage';
  import { defaultOf, type Do, type Rule, type Scene } from '$lib/model';
  import { sayAction } from '$lib/rules/actions';
  import Icon from '$lib/ui/Icon.svelte';
  import Shape from './Shape.svelte';
  import { bring } from './bring';
  import { play as playSound } from '$lib/sound/play';
  import { loaded, Player } from './runner';
  import { simplify, ui } from './ui.svelte';

  let room = $state({ w: 800, h: 500 }), port = $state<HTMLElement>(), canvas = $state<HTMLCanvasElement>();
  let snapping = $state(true), over = $state(false), tip = $state(''), done = $state('');
  const scene = $derived(ui.scene!), theme = $derived(doc.theme!);
  const area = $derived<Box>({ x: 0, y: 0, w: scene.width, h: scene.height });
  const zoom = $derived(Math.max(0.05, Math.min((room.w - 40) / scene.width, (room.h - 88) / scene.height)));
  const things = $derived<Thing[]>(scene.actors.filter((a) => !a.page || a.page === ui.openPage).toSorted((a, b) => (a.z ?? a.y) - (b.z ?? b.y))
    .map((a) => ({ id: a.id, name: a.name || a.id, box: { x: a.x - a.width / 2, y: a.y - a.height, w: a.width, h: a.height }, turn: a.rotation, locked: a.locked })));
  const backdrop = new Backdrop();
  let player: Player | null = null, frame: Frame | null = null, before = 0;
  const pointer = { at: null as [number, number] | null };

  onMount(() => {
    void loaded();
    const o = new ResizeObserver(() => { if (port) room = { w: port.clientWidth, h: port.clientHeight }; });
    o.observe(port!);
    const off = assets.onReady(() => { if (!ui.playing) paint(0); });
    const drop = files.take('scene', (list, at) => { over = false; void bring(list, at && toStage(at.x, at.y)); }, (on) => (over = on));
    return () => { o.disconnect(); off(); drop(); stop(); };
  });

  function paint(time: number) {
    const ctx = canvas?.getContext('2d', { alpha: false });
    if (!ctx || !canvas || !doc.theme) return;
    const px = canvas.width / scene.width;
    ctx.setTransform(px, 0, 0, px, 0, 0);
    // Stage and picture have the same shape here, so the fit does not matter.
    const s: Painted = { theme, root: theme.meta.id, w: scene.width, h: scene.height, px, time, data: sample, mouse: null, backdrop, shaderWidth: 640, still: !ui.playing, frame };
    paintWallpaper(ctx, s, scene);
  }
  const dpr = Math.min(2, devicePixelRatio || 1);
  $effect(() => { if (!canvas) return; canvas.width = Math.round(scene.width * zoom * dpr); canvas.height = Math.round(scene.height * zoom * dpr); if (!ui.playing) paint(0); });
  $effect(() => { JSON.stringify([scene, theme.palette, ui.openPage]); if (!ui.playing) { frame = restingFrame(); paint(0); } });
  // Everybody on the page that is open in the editor.
  function restingFrame(): Frame | null { return ui.openPage && ui.openPage !== scene.pages[0] ? { views: resting(scene, ui.openPage), sparks: [], page: ui.openPage, state: scene.state, time: 0 } : null; }

  // ------------------------------------------------------------------- play
  let loop = 0;
  $effect(() => { if (ui.playing) begin(); else stop(); return stop; });
  function begin() {
    ui.tool = null;
    // `loaded` only takes time once.
    void loaded().then(() => {
      if (!ui.playing || !ui.scene) return;
      try { player = ui.player = new Player($state.snapshot(ui.scene) as Scene, theme.meta.id, sample); }
      catch (e) { console.error(e); ui.playing = false; app.toast('The scene did not start. Look at Reactions for anything unfinished.', 'bad'); return; }
      if (ui.openPage !== scene.pages[0] && ui.openPage) player.run({ ...defaultOf<Rule>('Rule'), run: [{ after: 0, do: { type: 'page', page: ui.openPage } }] });
      before = performance.now(); loop = requestAnimationFrame(tick);
    });
  }
  function tick(now: number) {
    if (!player) return;
    const dt = Math.min(0.1, (now - before) / 1000);
    before = now;
    if (pointer.at) hand = player.move(...pointer.at) ? 'pointer' : 'default'; else player.leave();
    player.advance(dt, now / 1000, pointer.at);
    frame = player.frame;
    paint(now / 1000);
    for (const h of player.take()) react(h.do, h.pitch);
    const under = frame.views.findLast((v) => v.hover > 0.1);
    tip = (under && scene.actors[under.actor]?.hover?.tooltip) || '';
    loop = requestAnimationFrame(tick);
  }
  function stop() { cancelAnimationFrame(loop); player = ui.player = null; tip = ''; done = ''; frame = doc.theme && ui.scene ? restingFrame() : null; if (ui.scene) paint(0); }
  let doneTimer = 0;
  function react(d: Do, pitch: number) {
    if (d.type === 'sound' && d.sounds.length) void playSound(d.sounds[Math.floor(Math.random() * d.sounds.length)], theme.meta.id, d.volume, 0, pitch).catch(() => {});
    // Opening real programs from a preview would be a surprise.
    if (d.type === 'act' || d.type === 'music') { done = d.type === 'act' ? `On your desktop this would ${sayAction(d.action) || 'do nothing yet'}.` : 'On your desktop this would change the music.'; clearTimeout(doneTimer); doneTimer = window.setTimeout(() => (done = ''), 3500); }
  }
  const toStage = (x: number, y: number): [number, number] => { const r = canvas!.getBoundingClientRect(); return [((x - r.left) / r.width) * scene.width, ((y - r.top) / r.height) * scene.height]; };
  let hand = $state('default');
  function hover(e: PointerEvent) { pointer.at = toStage(e.clientX, e.clientY); }

  // ------------------------------------------------------------------- edit
  const move = (id: string, x: number, y: number) => { const a = ui.find(id); if (a) { a.x = Math.round(x + a.width / 2); a.y = Math.round(y + a.height); } };
  function size(id: string, b: Box) { const a = ui.find(id); if (a) { a.width = Math.max(4, Math.round(b.w)); a.height = Math.max(4, Math.round(b.h)); a.x = Math.round(b.x + b.w / 2); a.y = Math.round(b.y + b.h); } }
  function key(e: KeyboardEvent): boolean {
    if (e.key === 'Delete' || e.key === 'Backspace') { ui.remove(); return true; }
    if (e.key === 'Escape') { ui.selected = []; return true; }
    if (e.ctrlKey && e.key.toLowerCase() === 'd') { ui.duplicate(); return true; }
    if (e.ctrlKey && e.key.toLowerCase() === 'a') { ui.selected = things.map((t) => t.id); return true; }
    return false;
  }
  function keys(e: KeyboardEvent) { if (e.key === 'Escape' && (ui.playing || ui.tool)) { ui.playing = false; ui.tool = null; } }

  let line = $state<[number, number][]>([]);
  function draw(e: PointerEvent) {
    const t = ui.tool, el = e.currentTarget as HTMLElement;
    if (t?.kind !== 'draw' || e.button !== 0) return;
    el.setPointerCapture(e.pointerId);
    line = [toStage(e.clientX, e.clientY)];
    const go = (m: PointerEvent) => { const p = toStage(m.clientX, m.clientY); line.push([Math.max(0, Math.min(scene.width, p[0])), Math.max(0, Math.min(scene.height, p[1]))]); };
    const end = () => {
      el.removeEventListener('pointermove', go); el.removeEventListener('pointerup', end); el.removeEventListener('pointercancel', end);
      let p = simplify($state.snapshot(line) as [number, number][], scene.height / 90);
      const [x, y] = line[0], reach = scene.width * 0.12;
      line = [];
      // A click instead of a drawing gives a shape to start from.
      if (p.length < (t.open ? 2 : 4)) p = t.open ? [[x, y], [Math.min(scene.width, x + reach), y]] : [[x - reach, y - reach / 3], [x + reach, y - reach / 3], [x + reach, y + reach / 3], [x - reach, y + reach / 3]];
      ui.tool = null;
      t.then(p.map(([a, b]) => [Math.round(Math.max(0, Math.min(scene.width, a))), Math.round(Math.max(0, Math.min(scene.height, b)))]));
    };
    el.addEventListener('pointermove', go); el.addEventListener('pointerup', end); el.addEventListener('pointercancel', end);
  }
  const zone = $derived(ui.tool?.kind === 'zone' ? scene.zones.find((z) => z.id === (ui.tool as { id: string }).id) : undefined);
  const path = $derived.by(() => { const t = ui.tool; return t?.kind === 'path' ? ui.find(t.actor)?.moves.find((m) => m.type === 'path') : undefined; });
  // Areas the chosen actor uses are shown faintly.
  const shown = $derived(new Set(ui.tab === 'stage' ? scene.zones.map((z) => z.id) : [ui.actor?.zone, ui.actor?.grab?.zone, ...(ui.actor?.moves ?? []).map((m) => (m.type === 'wander' ? m.zone : null))].filter((z) => !!z)));
</script>

<svelte:window onkeydown={keys} />

<section class={['wrap', { over, playing: ui.playing }]} aria-label="Stage" >
  <div class="bar">
    <button class={['btn', { main: !ui.playing }]} onclick={() => (ui.playing = !ui.playing)}><Icon name={ui.playing ? 'pause' : 'play'} size={15} />{ui.playing ? 'Stop' : 'Play'}</button>
    {#if scene.pages.length && !ui.playing}<div class="pages" role="tablist" aria-label="Pages">{#each scene.pages as p (p)}<button role="tab" aria-selected={p === ui.openPage} class={{ on: p === ui.openPage }} onclick={() => { ui.page = p; ui.selected = []; }}>{p}</button>{/each}</div>{/if}
    <span class="hint grow">{#if ui.playing}{scene.interactive ? 'Try it: click, point, pick things up. Esc stops.' : 'This is how it moves. Esc stops.'}{:else if ui.tool?.kind === 'draw'}Draw {ui.tool.open ? 'the path' : 'around the area'} with the pointer. Esc cancels.{:else if ui.tool}Drag the points. Click a small one to add a corner.{/if}</span>
    {#if !ui.playing}
      {#if ui.tool}<button class="btn small" onclick={() => (ui.tool = null)}><Icon name="check" size={14} />Done</button>
      {:else if ui.selected.length}
        <button class="btn flat small square" title="Duplicate  Ctrl+D" aria-label="Duplicate" onclick={() => ui.duplicate()}><Icon name="copy" size={17} /></button>
        <button class="btn flat small square bad" title="Delete" aria-label="Delete" onclick={() => ui.remove()}><Icon name="trash" size={17} /></button>
      {/if}
      <button class="btn flat small square" title="Line things up" aria-label="Line things up" aria-pressed={snapping} onclick={() => (snapping = !snapping)}><Icon name="magnet" size={17} /></button>
    {/if}
  </div>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="stage" style="width:{scene.width * zoom}px;height:{scene.height * zoom}px;cursor:{ui.playing ? hand : ui.tool?.kind === 'draw' ? 'crosshair' : 'default'}"
    onpointermove={ui.playing ? hover : undefined} onpointerleave={() => (pointer.at = null)}
    onpointerdown={(e) => { if (ui.playing && player && e.button === 0) { e.currentTarget.setPointerCapture(e.pointerId); player.press(...toStage(e.clientX, e.clientY)); } else draw(e); }}
    onpointerup={(e) => { if (ui.playing) player?.release(...toStage(e.clientX, e.clientY)); }}>
    <canvas bind:this={canvas} aria-hidden="true"></canvas>
    {#if !ui.playing}
      <svg viewBox="0 0 {scene.width} {scene.height}" aria-hidden="true">
        {#each scene.zones as z (z.id)}{#if shown.has(z.id) && z !== zone}<polygon points={z.points.map((p) => p.join()).join(' ')} class="faint" /><text x={z.points[0]?.[0]} y={z.points[0]?.[1]} dx={10 / zoom} dy={18 / zoom} font-size={13 / zoom}>{z.id}</text>{/if}{/each}
        {#if line.length > 1}<polyline points={line.map((p) => p.join()).join(' ')} class="line" style:stroke-width={3 / zoom} />{/if}
      </svg>
      {#if zone}<Shape points={zone.points as [number, number][]} {zoom} {area} closed label={zone.id} />
      {:else if path?.type === 'path'}<Shape points={path.points as [number, number][]} {zoom} {area} closed={path.repeat === 'loop' || !path.repeat} label="Path" />
      {:else if !ui.tool}<Handles items={things} bind:selected={ui.selected} {area} {zoom} {snapping} onmove={move} onsize={size} onturn={(id, t) => { const a = ui.find(id); if (a) a.rotation = t; }} onopen={(id) => { ui.selected = [id]; ui.tab = 'cast'; }} onkey={key} />{/if}
    {/if}
    {#if tip}<span class="tip">{tip}</span>{/if}
    {#if !scene.actors.length && !scene.background && !ui.playing}<p class="empty">Drop pictures here</p>{/if}
  </div>
  {#if done}<p class="done" role="status">{done}</p>{/if}
  {#if over}<p class="done">Let go to put it on the stage</p>{/if}
</section>

<style>
  .wrap { position: relative; min-width: 0; min-height: 0; overflow: hidden; display: grid; grid-template-rows: auto 1fr; justify-items: center; align-items: center; background: var(--ground); }
  .bar { width: 100%; display: flex; align-items: center; gap: 8px; padding: 10px 14px; min-height: 56px; } .bar .hint { min-width: 0; }
  .stage { position: relative; border-radius: 6px; box-shadow: 0 0 0 1px var(--line-2), 0 18px 50px -24px #000a; touch-action: none; margin-bottom: 20px; } .playing .stage { box-shadow: 0 0 0 3px var(--sun), 0 18px 50px -24px #000a; } .over .stage { box-shadow: 0 0 0 4px var(--sun); }
  canvas { display: block; width: 100%; height: 100%; border-radius: inherit; } svg { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; overflow: visible; }
  .faint { fill: #ffd21f1f; stroke: #ffd21fb3; stroke-width: 1.5px; stroke-dasharray: 6 5; vector-effect: non-scaling-stroke; } .line { fill: #ffd21f33; stroke: var(--sun); stroke-linejoin: round; stroke-linecap: round; }
  text { fill: #fff; font-weight: 650; paint-order: stroke; stroke: #000a; stroke-width: 3px; vector-effect: non-scaling-stroke; }
  .pages { display: flex; gap: 2px; padding: 3px; border-radius: var(--r); background: var(--sink); overflow: auto; } .pages button { padding: 4px 10px; border-radius: 7px; font-weight: 600; font-size: 12.5px; color: var(--ink-2); white-space: nowrap; } .pages .on { background: var(--raise); color: var(--ink); box-shadow: inset 0 0 0 1px var(--line-2); }
  .empty { position: absolute; inset: 0; display: grid; place-items: center; font: 750 22px var(--display); color: var(--ink-2); pointer-events: none; }
  .done, .tip { position: absolute; bottom: 26px; left: 50%; transform: translateX(-50%); padding: 8px 14px; border-radius: 10px; background: #14171a; color: #fff; font-weight: 600; pointer-events: none; }
</style>
