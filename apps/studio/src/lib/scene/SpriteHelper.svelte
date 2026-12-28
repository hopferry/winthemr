<script lang="ts">
  // Cuts a sheet into cells and says which cells are which animation.
  import { untrack } from 'svelte';
  import { backend } from '$lib/backend';
  import { defaultOf, type Actor, type Frames, type Look } from '$lib/model';
  import Slider from '$lib/controls/Slider.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import Dialog from '$lib/ui/Dialog.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { measure } from './bring';
  import { clearColor, flatColor, guessCells, pixelsOf } from './sheet';
  let { actor, onclose }: { actor: Actor; onclose: () => void } = $props();
  const look = $derived(actor.look as Extract<Look, { type: 'sprite' }>);
  const root = $derived(doc.theme!.meta.id), url = $derived(backend.assetUrl(look.asset, root) ?? '');
  const KNOWN: [string, string, string][] = [['idle', 'Standing', 'When it does nothing'], ['walk', 'Walking', 'While it moves'], ['held', 'Held', 'While you carry it'], ['land', 'Landing', 'When it touches the ground'], ['happy', 'Happy', 'After a click'], ['sleep', 'Asleep', 'At night, and after a while alone']];
  let chosen = $state('idle'), size = $state({ w: 1, h: 1 }), flat = $state<[number, number, number] | null>(null), busy = $state(false), own = $state(''), tick = $state(0);
  const total = $derived(look.columns * look.rows), now = $derived<Frames | undefined>(look.animations[chosen]);
  const names = $derived([...KNOWN.map(([id, n, about]) => ({ id, n, about })), ...Object.keys(look.animations).filter((k) => !KNOWN.some(([id]) => id === k)).map((id) => ({ id, n: id, about: 'When a reaction asks for it' }))]);

  $effect(() => { const ref = look.asset; untrack(() => void look_at(ref)); });
  async function look_at(ref: string) {
    try {
      const { w, h, img } = await measure(ref);
      size = { w, h };
      const { pixels } = pixelsOf(img);
      flat = flatColor(pixels);
      // A fresh sheet is cut for you; one that has animations stays as it is.
      if (!Object.keys(look.animations).length) { const g = guessCells(pixels); cut(g.columns, g.rows); look.animations = first(g.columns, g.rows); }
    } catch { app.toast('This picture can’t be read.', 'bad'); }
  }
  /** With several rows the first is usually a walk. */
  function first(c: number, r: number): Record<string, Frames> {
    const f = (frames: number[], fps: number): Frames => ({ ...defaultOf<Frames>('Frames'), frames, fps });
    const row = (n: number) => Array.from({ length: c }, (_, i) => n * c + i);
    return r > 1 ? { idle: f([c], 2), walk: f(row(0), 8) } : { idle: f(row(0), 6) };
  }
  function cut(c: number, r: number) {
    look.columns = Math.max(1, Math.min(64, Math.round(c) || 1)); look.rows = Math.max(1, Math.min(64, Math.round(r) || 1));
    for (const f of Object.values(look.animations)) f.frames = f.frames.filter((n) => n < look.columns * look.rows);
    // Keep the height on the stage; the width follows the shape of a cell.
    actor.width = Math.round((actor.height * (size.w / look.columns)) / (size.h / look.rows));
  }
  function toggle(n: number) {
    const f = look.animations[chosen];
    if (!f) { look.animations[chosen] = { ...defaultOf<Frames>('Frames'), frames: [n], fps: chosen === 'walk' ? 8 : 4, repeat: chosen !== 'land' && chosen !== 'happy', then: chosen === 'land' || chosen === 'happy' ? 'idle' : null }; return; }
    f.frames = f.frames.includes(n) ? f.frames.filter((x) => x !== n) : [...f.frames, n];
    if (!f.frames.length) delete look.animations[chosen];
  }
  async function clear() {
    if (!flat) return;
    busy = true;
    try {
      const { img } = await measure(look.asset), { canvas, ctx, pixels } = pixelsOf(img);
      clearColor(pixels, flat); ctx.putImageData(pixels, 0, 0);
      const blob = await canvas.convertToBlob({ type: 'image/png' });
      look.asset = await backend.addAsset(root, `${look.asset.split('/').pop()!.replace(/\.\w+$/, '')}.png`, new Uint8Array(await blob.arrayBuffer()));
    } catch (e) { app.toast(String(e instanceof Error ? e.message : e), 'bad'); } finally { busy = false; }
  }
  $effect(() => { const fps = now?.fps ?? 6, t = setInterval(() => tick++, 1000 / Math.max(0.5, fps)); return () => clearInterval(t); });
  const shown = $derived(now?.frames.length ? now.frames[(now.repeat ? tick : tick % (now.frames.length + 4)) % now.frames.length] ?? now.frames[0] : 0);
  const cell = (n: number) => `${look.columns > 1 ? ((n % look.columns) / (look.columns - 1)) * 100 : 0}% ${look.rows > 1 ? (Math.floor(n / look.columns) / (look.rows - 1)) * 100 : 0}%`;
  const ratio = $derived((size.w / look.columns) / (size.h / look.rows));
  function name() { const n = own.trim().toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '-').slice(0, 30); own = ''; if (n) chosen = n; }
  /** A picture shown twice is still one picture. */
  const count = (id: string) => new Set(look.animations[id]?.frames).size;
</script>

<Dialog title="Animations" width={900} {onclose}>
  <div class="cols">
    <div>
      <div class="cut">
        <label>Across <input class="input" type="number" min="1" max="64" value={look.columns} onchange={(e) => cut(Number(e.currentTarget.value), look.rows)} /></label>
        <label>Down <input class="input" type="number" min="1" max="64" value={look.rows} onchange={(e) => cut(look.columns, Number(e.currentTarget.value))} /></label>
        <button type="button" class="btn small" onclick={async () => { const { img } = await measure(look.asset), g = guessCells(pixelsOf(img).pixels); cut(g.columns, g.rows); }}><Icon name="wand" size={14} />Find the cells</button>
        {#if flat}<button type="button" class="btn small" disabled={busy} onclick={clear}><i class="dot" style:background="rgb({flat.join()})"></i>{busy ? 'Removing…' : 'Remove the background colour'}</button>{/if}
      </div>
      <div class="sheet" style:aspect-ratio={size.w / size.h} style:max-width="calc(56vh * {size.w / size.h})">
        <img src={url} alt="" crossorigin="anonymous" />
        <div class="grid" style:grid-template-columns="repeat({look.columns}, 1fr)" style:grid-template-rows="repeat({look.rows}, 1fr)">
          {#each { length: Math.min(total, 1024) } as _, n (n)}{const at = $derived(now?.frames.indexOf(n) ?? -1)}<button type="button" class={{ on: at >= 0 }} aria-pressed={at >= 0} aria-label="Picture {n + 1}{at >= 0 ? `, number ${at + 1} in ${chosen}` : ''}" onclick={() => toggle(n)}>{#if at >= 0}<b>{at + 1}</b>{/if}</button>{/each}
        </div>
      </div>
      <p class="hint">Click the pictures that belong to “{names.find((n) => n.id === chosen)?.n ?? chosen}”, in order.</p>
    </div>
    <div class="side">
      <div class="live" style:aspect-ratio="1"><i style:background-image="url(&quot;{url}&quot;)" style:background-size="{look.columns * 100}% {look.rows * 100}%" style:background-position={cell(shown)} style:aspect-ratio={ratio} style:width={ratio >= 1 ? '86%' : `${86 * ratio}%`}></i></div>
      <ul>{#each names as n (n.id)}<li><button type="button" class={{ on: chosen === n.id }} aria-pressed={chosen === n.id} onclick={() => (chosen = n.id)}><b>{n.n}</b><small>{count(n.id) ? `${count(n.id)} ${count(n.id) === 1 ? 'picture' : 'pictures'}` : n.about}</small></button></li>{/each}</ul>
      <form onsubmit={(e) => { e.preventDefault(); name(); }}><input class="input" placeholder="Another one, such as dance" aria-label="Name of another animation" bind:value={own} /><button class="btn small" disabled={!own.trim()}>Add</button></form>
      {#if now}<Slider label="Pictures a second" min={0.5} max={30} step={0.5} bind:value={now.fps} /><Switch label="Over and over" bind:checked={() => now.repeat, (on) => { now.repeat = on; now.then = on ? null : 'idle'; }} />{/if}
    </div>
  </div>
  <div class="end"><button class="btn main" onclick={onclose}><Icon name="check" size={16} />Done</button></div>
</Dialog>

<style>
  .cols { display: grid; grid-template-columns: minmax(0, 1fr) 270px; gap: 22px; } .cut { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; margin-bottom: 12px; } label { font-weight: 550; } .cut .input { width: 62px; margin-left: 4px; } .dot { width: 13px; height: 13px; border-radius: 4px; box-shadow: 0 0 0 1px var(--line-2); }
  .sheet, .live { background: repeating-conic-gradient(#8a8f9440 0 25%, #8a8f9418 0 50%) 0 0 / 22px 22px; border-radius: 10px; } .sheet { position: relative; width: 100%; margin-bottom: 8px; } .sheet img { width: 100%; height: 100%; display: block; }
  .grid { position: absolute; inset: 0; display: grid; } .grid button { position: relative; box-shadow: inset 0 0 0 .5px #14171a66; } .grid button:hover { background: #ffd21f40; } .grid .on { box-shadow: inset 0 0 0 3px var(--sun), inset 0 0 0 4px #14171a; } .grid b { position: absolute; left: 5px; top: 5px; min-width: 20px; padding: 1px 5px; border-radius: 6px; background: var(--sun); color: var(--on-sun); font-size: 12px; } .grid button:focus-visible { outline: 3px solid var(--focus); outline-offset: -3px; }
  .live { width: 100%; max-height: 190px; display: grid; place-items: center; margin-bottom: 10px; overflow: hidden; } .live i { display: block; max-height: 176px; background-repeat: no-repeat; }
  ul { display: grid; gap: 2px; margin-bottom: 8px; } li button { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; width: 100%; padding: 6px 10px; border-radius: 9px; text-align: left; } li button:hover { background: var(--hover); } li .on, li .on:hover { background: var(--sun); color: var(--on-sun); } small { color: var(--ink-2); text-align: right; } .on small { color: inherit; }
  form { display: flex; gap: 6px; margin-bottom: 6px; } form .input { flex: 1; min-width: 0; } .end { display: flex; justify-content: flex-end; margin-top: 16px; }
</style>
