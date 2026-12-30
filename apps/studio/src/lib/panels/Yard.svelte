<script lang="ts">
  // The play area of the Motion panel: pretend windows on this theme's desktop.
  import { onMount } from 'svelte';
  import type { Theme } from '$lib/model';
  import Desktop from '$lib/render/Desktop.svelte';
  import { taskbarHeight } from '$lib/render/shell';
  import { Yard } from '$lib/render/yard';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import { motion } from '$lib/state/motion.svelte';
  import type { When } from '$lib/theme/feels';
  import Icon from '$lib/ui/Icon.svelte';

  const W = 1600, H = 900, MOST = 6, BAR = 34;
  const theme = $derived(doc.theme!);
  const yard = new Yard();
  let canvas: HTMLCanvasElement;
  let port = $state({ w: 0, h: 0 });
  let open = $state(0), small = $state(0);
  let id = 0, later: ReturnType<typeof setTimeout> | undefined;
  const width = $derived(Math.max(100, Math.min(port.w - 48, ((port.h - 40) * W) / H)));
  const now = () => performance.now() / 1000;

  function draw() {
    cancelAnimationFrame(id);
    const k = Math.min(2, devicePixelRatio) * (width / W), g = canvas.getContext('2d')!;
    if (canvas.width !== Math.round(W * k)) { canvas.width = Math.round(W * k); canvas.height = Math.round(H * k); }
    yard.px = k;
    g.setTransform(k, 0, 0, k, 0, 0); g.clearRect(0, 0, W, H);
    if (yard.paint(g, now())) id = requestAnimationFrame(draw);
    open = yard.shown.length; small = yard.minimised.length;
  }

  /** Shows one of the four movements, whatever is on the desktop right now. */
  function show(when: When) {
    clearTimeout(later);
    if (when === 'open') { if (yard.shown.length >= MOST) yard.close(now(), yard.shown[0]); yard.open(now()); }
    else if (when === 'restore') { if (!yard.minimised.length) yard.minimise(-99); yard.paint(canvas.getContext('2d')!, now()); yard.restore(now()); }
    else {
      if (when === 'close') yard.close(now()); else yard.minimise(now());
      // An empty desktop has nothing to try.
      if (yard.shown.length < 2) later = setTimeout(() => { yard.open(now()); draw(); }, theme.arrange[when].seconds * 1000 + 500);
    }
    draw();
  }

  $effect(() => {
    yard.theme = JSON.parse(JSON.stringify(theme)) as Theme;
    yard.effects = motion.effects; yard.calm = app.calm; yard.floor = taskbarHeight({ theme });
    // The first ones stand there already.
    if (!yard.windows.length) { for (let i = 0; i < 3; i++) yard.open(-99); }
    yard.settle(now());
    void width;
    draw();
  });
  let shown = motion.plays;
  $effect(() => { const n = motion.plays, when = motion.when; if (n === shown) return; shown = n; queueMicrotask(() => show(when)); });
  onMount(() => () => { cancelAnimationFrame(id); clearTimeout(later); yard.destroy(); });

  const at = (e: PointerEvent) => { const r = canvas.getBoundingClientRect(); return { x: ((e.clientX - r.left) / r.width) * W, y: ((e.clientY - r.top) / r.height) * H }; };
  function press(e: PointerEvent) {
    const p = (yard.pointer = at(e)), w = yard.at(p.x, p.y);
    if (!w) return motion.show('open');
    yard.raise(w);
    const x = w.at.x + w.at.w - p.x;
    if (p.y - w.at.y < BAR && x < 44) motion.show('close');
    else if (p.y - w.at.y < BAR && x > 78 && x < 122) motion.show('minimise');
    else draw();
  }
</script>

<section class="stage" aria-label="Play area">
  <div class="port" bind:clientWidth={port.w} bind:clientHeight={port.h}>
    <div class="desk" style:width="{width}px">
      <Desktop {theme} width={W} height={H} show={{ widgets: false, mouse: false, start: false }} shaderWidth={960} fps={20} label="Your desktop" />
      <div class="windows" role="img" aria-label="{open} pretend windows"><canvas bind:this={canvas} onpointerdown={press} onpointermove={(e) => (yard.pointer = at(e))}></canvas></div>
    </div>
  </div>
  <div class="bar" role="toolbar" aria-label="Try it">
    <button class="btn flat small" onclick={() => motion.show('open')}><Icon name="plus" size={15} />Open a window</button>
    <button class="btn flat small" disabled={!open} onclick={() => motion.show('close')}><Icon name="close" size={15} />Close</button>
    <button class="btn flat small" disabled={!open} onclick={() => motion.show('minimise')}><Icon name="minus" size={15} />Minimise</button>
    <button class="btn flat small" disabled={!small} onclick={() => motion.show('restore')}><Icon name="restore" size={15} />Bring back</button>
    {#if theme.arrange.layout !== 'free'}<i></i><button class="btn flat small" disabled={open < 2} onclick={() => { yard.makeMain(now()); draw(); }}><Icon name="star" size={15} />Make main</button>{/if}
  </div>
</section>

<style>
  .stage { position: relative; min-width: 0; min-height: 0; background: var(--ground) radial-gradient(var(--dot) 1.2px, transparent 1.3px) 0 0 / 18px 18px; overflow: hidden; }
  .port { position: absolute; inset: 0 0 48px; display: grid; place-items: center; overflow: hidden; }
  .desk { position: relative; border-radius: 10px; box-shadow: 0 0 0 5px #14171a, 0 0 0 6px var(--line-2), 0 24px 60px -12px #0008; } .desk :global(canvas) { border-radius: 6px; }
  .windows { position: absolute; inset: 0; cursor: pointer; } .windows canvas { display: block; width: 100%; height: 100%; }
  .bar { position: absolute; bottom: 8px; left: 50%; transform: translateX(-50%); display: flex; align-items: center; gap: 2px; padding: 4px; border-radius: 13px; background: var(--panel); box-shadow: inset 0 0 0 1px var(--line), var(--shadow); white-space: nowrap; } i { width: 1px; height: 18px; margin: 0 5px; background: var(--line-2); }
</style>
