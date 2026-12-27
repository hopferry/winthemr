<script lang="ts">
  // A place to try the pointer, and to draw one of your own.
  import { onMount } from 'svelte';
  import { backend } from '$lib/backend';
  import ColorField from '$lib/controls/ColorField.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import { css, resolve } from '$lib/render/color';
  import { drawCursor, encodeCur, hotspotOf, inksOf } from '$lib/render/cursors';
  import { MouseFx } from '$lib/render/mousefx';
  import type { Scene } from '$lib/render/scene';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import Icon from '$lib/ui/Icon.svelte';

  const theme = $derived(doc.theme!), m = $derived(theme.mouse);
  const art = $derived(app.content.cursors.find((c) => c.id === m.cursors?.builtin));
  let field: HTMLDivElement, ink: HTMLCanvasElement, pointer: HTMLCanvasElement;
  let role = $state('Arrow');
  let inside = $state(false);
  let tab = $state<'try' | 'draw'>('try');
  const fx = new MouseFx();
  let at = { x: 0, y: 0 };

  onMount(() => {
    let id = 0;
    const frame = () => {
      id = requestAnimationFrame(frame);
      if (tab !== 'try' || !field) return;
      const k = Math.min(2, devicePixelRatio), w = field.clientWidth, h = field.clientHeight, t = performance.now() / 1000;
      if (ink.width !== Math.round(w * k) || ink.height !== Math.round(h * k)) { ink.width = Math.round(w * k); ink.height = Math.round(h * k); }
      const c = ink.getContext('2d')!;
      c.setTransform(k, 0, 0, k, 0, 0); c.clearRect(0, 0, w, h);
      if (!app.calm) fx.paint(c, { theme, px: k, time: t } as Scene, m.trail, m.click);
      const size = m.size ?? 32, own = m.cursors?.files[role];
      pointer.width = pointer.height = Math.round(size * k);
      const p = pointer.getContext('2d')!;
      if (inside && art && !own) {
        const r = art.roles[role] ?? art.roles.Arrow, hot = hotspotOf(r);
        p.scale((size * k) / 32, (size * k) / 32); drawCursor(p, art, art.roles[role] ? role : 'Arrow', inksOf(theme, m.cursors), app.calm ? 0 : t);
        pointer.style.transform = `translate(${at.x - (hot[0] / 32) * size}px, ${at.y - (hot[1] / 32) * size}px)`;
      }
    };
    frame();
    return () => cancelAnimationFrame(id);
  });
  function move(e: PointerEvent) { const r = field.getBoundingClientRect(); at = { x: e.clientX - r.left, y: e.clientY - r.top }; fx.move(at.x, at.y, performance.now() / 1000); inside = true; role = (e.target as HTMLElement).closest<HTMLElement>('[data-role]')?.dataset.role ?? 'Arrow'; }

  // ------------------------------------------------------------- the maker
  const N = 32;
  let pixels = $state<(string | null)[]>(Array(N * N).fill(null));
  let color = $state<string | null>('$accent');
  let hot = $state<[number, number]>([2, 2]);
  let tool = $state<'pen' | 'rubber' | 'fill' | 'point'>('pen');
  let makerRole = $state('Arrow');
  let board = $state<HTMLCanvasElement>();
  let brush = $state(2);
  let past: (string | null)[][] = [];
  const paintBoard = () => {
    const c = board?.getContext('2d');
    if (!c || !board) return;
    c.clearRect(0, 0, N * 12, N * 12);
    pixels.forEach((p, i) => { const x = (i % N) * 12, y = Math.floor(i / N) * 12; c.fillStyle = p ?? ((i % N) + Math.floor(i / N)) % 2 ? p ?? '#00000012' : '#00000000'; c.fillRect(x, y, 12, 12); });
    c.strokeStyle = '#ff4f8b'; c.lineWidth = 2.5; c.strokeRect(hot[0] * 12 + 1, hot[1] * 12 + 1, 10, 10);
  };
  $effect(() => { void [pixels, hot, board, ...pixels]; paintBoard(); });
  function stroke(e: PointerEvent) {
    const r = board!.getBoundingClientRect(), x = Math.floor(((e.clientX - r.left) / r.width) * N), y = Math.floor(((e.clientY - r.top) / r.height) * N);
    if (x < 0 || y < 0 || x >= N || y >= N) return;
    if (tool === 'point') { hot = [x, y]; return; }
    const c = tool === 'rubber' ? null : css(resolve(theme.palette, color));
    if (tool === 'fill') { const from = pixels[y * N + x], todo = [[x, y]]; if (from === c) return; const next = [...pixels]; while (todo.length) { const [a, b] = todo.pop()!; if (a < 0 || b < 0 || a >= N || b >= N || next[b * N + a] !== from) continue; next[b * N + a] = c; todo.push([a + 1, b], [a - 1, b], [a, b + 1], [a, b - 1]); } pixels = next; return; }
    for (let dy = 0; dy < brush; dy++) for (let dx = 0; dx < brush; dx++) if (x + dx < N && y + dy < N) pixels[(y + dy) * N + x + dx] = c;
  }
  function begin(e: PointerEvent) { past = [...past.slice(-30), [...pixels]]; board!.setPointerCapture(e.pointerId); stroke(e); }
  function startFrom() {
    const from = art ?? app.content.cursors[0]; if (!from) return;
    past = [...past, [...pixels]];
    const c = document.createElement('canvas'); c.width = c.height = N; const g = c.getContext('2d', { willReadFrequently: true })!;
    drawCursor(g, from, makerRole, inksOf(theme, m.cursors)); const d = g.getImageData(0, 0, N, N).data;
    pixels = Array.from({ length: N * N }, (_, i) => (d[i * 4 + 3] < 40 ? null : `rgba(${d[i * 4]},${d[i * 4 + 1]},${d[i * 4 + 2]},${(d[i * 4 + 3] / 255).toFixed(3)})`));
    hot = hotspotOf(from.roles[makerRole] ?? {}).map((v) => Math.min(31, Math.floor(v))) as [number, number];
  }
  async function use() {
    // Whole-number sizes keep hand-drawn pixels crisp on every screen.
    const images = [32, 64, 96, 128].map((size) => {
      const c = document.createElement('canvas'); c.width = c.height = size; const g = c.getContext('2d')!, k = size / N;
      pixels.forEach((p, i) => { if (p) { g.fillStyle = p; g.fillRect((i % N) * k, Math.floor(i / N) * k, k, k); } });
      return { size, pixels: g.getImageData(0, 0, size, size).data };
    });
    try {
      const ref = await backend.addAsset(theme.meta.id, `cursor-${makerRole.toLowerCase()}.cur`, encodeCur(images, hot));
      m.cursors ??= { builtin: art?.id ?? null, fill: null, outline: null, files: {} };
      m.cursors.files[makerRole] = ref;
      app.toast('Your pointer is in the theme', 'good');
    } catch (e) { app.toast(`Could not save it. ${e instanceof Error ? e.message : e}`, 'bad'); }
  }
  const TOOLS = [['pen', 'pen', 'Draw'], ['rubber', 'close', 'Rub out'], ['fill', 'fill', 'Fill'], ['point', 'pin', 'Set the tip']] as const;
  const PLACES = [['Hand', 'A link', 'Point at me'], ['IBeam', 'Some text', 'Select these words'], ['Wait', 'Busy', 'Thinking hard'], ['AppStarting', 'Working', 'Nearly there'], ['Cross', 'Precise', 'Aim here'], ['No', 'Not allowed', 'Nope'], ['SizeAll', 'Move', 'Drag me'], ['SizeNWSE', 'Resize', 'Pull a corner'], ['SizeWE', 'Sideways', 'Left and right'], ['SizeNS', 'Up and down', 'Stretch'], ['Help', 'Help', 'Ask me'], ['NWPen', 'Pen', 'Sign here']] as const;
</script>

<section class="play" style:--a={css(resolve(theme.palette, '$accent'))} style:--b={css({ ...resolve(theme.palette, '$bg'), a: 1 })} style:--t={css(resolve(theme.palette, '$text'))}>
  <div class="tabs" role="tablist" aria-label="Pointer tools"><button role="tab" aria-selected={tab === 'try'} onclick={() => (tab = 'try')}>Playground</button><button role="tab" aria-selected={tab === 'draw'} onclick={() => (tab = 'draw')}>Draw your own</button></div>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div bind:this={field} class={['field', { bare: art && !m.cursors?.files[role], off: tab !== 'try' }]} onpointermove={move} onpointerleave={() => (inside = false)} onpointerdown={(e) => { const r = field.getBoundingClientRect(); fx.click(e.clientX - r.left, e.clientY - r.top, performance.now() / 1000); }}>
    <h2>Wiggle, click, repeat</h2>
    <div class="spots">{#each PLACES as [r, name, say] (r)}<div class="spot" data-role={r}><b>{name}</b><span>{say}</span></div>{/each}</div>
    <canvas class="ink" bind:this={ink}></canvas><canvas class={['pointer', { gone: !inside || !art }]} bind:this={pointer}></canvas>
  </div>
  {#if tab === 'draw'}
    <div class="maker scroll">
      <canvas class="board" width={N * 12} height={N * 12} bind:this={board} onpointerdown={begin} onpointermove={(e) => { if (e.buttons && board?.hasPointerCapture(e.pointerId)) stroke(e); }} aria-label="Drawing board, 32 by 32"></canvas>
      <div class="side">
        <div class="row">{#each TOOLS as [id, icon, label] (id)}<button class="btn square" aria-label={label} title={label} aria-pressed={tool === id} onclick={() => (tool = id)}><Icon name={icon} size={17} /></button>{/each}<button class="btn square" aria-label="Undo a stroke" title="Undo a stroke" onclick={() => { const p = past.pop(); if (p) pixels = p; }}><Icon name="undo" size={17} /></button></div>
        <ColorField label="Paint" bind:value={color} /><Slider label="Brush" min={1} max={6} bind:value={brush} />
        <label class="for">Pointer for <select class="input" bind:value={makerRole}>{#each ['Arrow', 'Hand', 'IBeam', 'Cross', 'No', 'Help', 'SizeAll', 'UpArrow', 'NWPen'] as r (r)}<option value={r}>{r === 'Arrow' ? 'Normal' : r === 'IBeam' ? 'Text' : r === 'SizeAll' ? 'Move' : r === 'UpArrow' ? 'Alternate' : r === 'NWPen' ? 'Pen' : r === 'Cross' ? 'Precise' : r === 'No' ? 'Not allowed' : r === 'Hand' ? 'Link' : r}</option>{/each}</select></label>
        <button class="btn" onclick={startFrom}><Icon name="wand" size={16} />Start from this set</button><button class="btn" onclick={() => { past = [...past, [...pixels]]; pixels = Array(N * N).fill(null); }}>Clear</button><button class="btn main" disabled={!pixels.some(Boolean)} onclick={use}>Use this pointer</button>
        <p class="hint">The pink square is the tip that clicks.</p>
      </div>
    </div>
  {/if}
</section>

<style>
  .play { position: relative; display: flex; flex-direction: column; min-width: 0; min-height: 0; background: var(--b); color: var(--t); overflow: hidden; }
  .tabs { position: absolute; z-index: 3; top: 14px; left: 50%; transform: translateX(-50%); display: flex; gap: 2px; padding: 4px; border-radius: 13px; background: var(--panel); color: var(--ink); box-shadow: var(--shadow); } .tabs button { padding: 6px 14px; border-radius: 9px; font-weight: 650; white-space: nowrap; } .tabs button:hover { background: var(--hover); } .tabs [aria-selected='true'], .tabs [aria-selected='true']:hover { background: var(--sun); color: var(--on-sun); }
  .field { flex: 1; position: relative; display: grid; align-content: center; gap: clamp(16px, 4vh, 40px); padding: 70px clamp(20px, 4vw, 70px) 30px; } .field.bare, .field.bare * { cursor: none; } .off { display: none; } h2 { font-size: clamp(30px, 4.4vw, 76px); font-weight: 900; font-stretch: 130%; letter-spacing: -.045em; }
  .spots { display: grid; grid-template-columns: repeat(auto-fit, minmax(118px, 1fr)); border: 1.5px solid color-mix(in srgb, var(--t) 28%, transparent); border-radius: 18px; overflow: hidden; } .spot { display: grid; gap: 3px; padding: clamp(12px, 2.4vh, 24px) 16px; box-shadow: 0 0 0 .75px color-mix(in srgb, var(--t) 28%, transparent); transition: background-color .15s; } .spot:hover { background: color-mix(in srgb, var(--a) 26%, transparent); } .spot span { opacity: .78; font-size: 12.5px; }
  .ink { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; } .pointer { position: absolute; left: 0; top: 0; pointer-events: none; } .gone { opacity: 0; }
  .maker { flex: 1; display: flex; flex-wrap: wrap; align-items: center; justify-content: center; align-content: center; gap: 28px; padding: 72px 20px 20px; background: var(--ground); color: var(--ink); } .board { width: min(384px, 52vh, 90%); aspect-ratio: 1; border-radius: 12px; background: #fff; box-shadow: 0 0 0 6px #14171a, var(--shadow); image-rendering: pixelated; cursor: crosshair; touch-action: none; } .side { display: grid; gap: 8px; width: 210px; } .for { display: flex; align-items: center; gap: 10px; font-weight: 550; white-space: nowrap; }
</style>
