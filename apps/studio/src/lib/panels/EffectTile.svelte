<script lang="ts">
  // A button that shows what an effect does: still until the pointer is on it.
  import type { Theme } from '$lib/model';
  import { ease } from '$lib/render/arrange';
  import type { Effect } from '$lib/render/moves';
  import { paintSample } from '$lib/render/yard';
  import { app } from '$lib/state/app.svelte';
  import { suited } from '$lib/theme/feels';

  let { effect: film, theme, on, onpick }: { effect: Effect; theme: Theme; on: boolean; onpick: () => void } = $props();
  const W = 84, H = 58, HALF = 0.5;
  let canvas: HTMLCanvasElement;
  let over = $state(false);

  $effect(() => {
    const how = suited(film), px = Math.min(2, devicePixelRatio), g = canvas.getContext('2d')!, started = performance.now();
    canvas.width = W * px; canvas.height = H * px;
    const draw = (t: number) => { g.setTransform(px, 0, 0, px, 0, 0); g.clearRect(0, 0, W, H); paintSample(g, W, H, px, film, how, t, theme); };
    if (!over || app.calm) return draw(HALF);
    let id = 0;
    // There, a moment of rest, and back again.
    const long = Math.max(0.5, how.seconds), rest = 0.35, round = (long + rest) * 2;
    const frame = () => {
      const t = ((performance.now() - started) / 1000) % round;
      draw(ease(how.curve, t < long + rest ? t / long : 1 - (t - long - rest) / long));
      id = requestAnimationFrame(frame);
    };
    frame();
    return () => cancelAnimationFrame(id);
  });
</script>

<button class={['tile', { on }]} aria-pressed={on} title={film.about} onclick={onpick} onpointerenter={() => (over = true)} onpointerleave={() => (over = false)} onfocus={() => (over = true)} onblur={() => (over = false)}>
  <canvas bind:this={canvas} style:width="{W}px" style:height="{H}px" aria-hidden="true"></canvas><span class="cut">{film.name}</span>
</button>

<style>
  .tile { display: grid; justify-items: center; gap: 2px; padding: 4px 2px 7px; border-radius: 11px; background: var(--sink); font-size: 11.5px; font-weight: 600; min-width: 0; overflow: hidden; transition: background-color .12s; }
  .tile:hover { background: var(--press); } .on { box-shadow: inset 0 0 0 2.5px var(--focus); } canvas { max-width: 100%; } span { max-width: 100%; }
</style>
