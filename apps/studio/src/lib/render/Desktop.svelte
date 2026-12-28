<script lang="ts">
  // A live desktop that fills its parent's width.
  import { onMount } from 'svelte';
  import type { Theme } from '$lib/model';
  import { app, sample } from '$lib/state/app.svelte';
  import { wantFonts } from '$lib/state/fonts.svelte';
  import { DesktopPainter, SHOW_ALL, type Show } from './desktop';

  interface Props {
    theme: Theme; root?: string; width?: number; height?: number; monitor?: number; show?: Partial<Show>; playing?: boolean; fps?: number;
    /** Pixels per CSS pixel; thumbnails can do with less. */
    detail?: number; shaderWidth?: number; pointer?: boolean; label?: string; painter?: DesktopPainter | null;
  }
  let { theme, root = theme.meta.id, width = 1920, height = 1080, monitor = 0, show = {}, playing = true, fps = 30, detail = 1, shaderWidth = 960, pointer = false, label = '', painter = $bindable(null) }: Props = $props();

  let canvas: HTMLCanvasElement;
  let p: DesktopPainter | null = null;
  let seen = $state(true);
  let wallKey = '';

  onMount(() => {
    p = painter = new DesktopPainter(canvas, sample);
    const fit = () => { const r = canvas.getBoundingClientRect(), k = Math.min(2, devicePixelRatio) * detail; if (r.width) p?.resize(canvas.clientWidth * k, canvas.clientHeight * k); };
    const size = new ResizeObserver(fit);
    size.observe(canvas);
    const view = new IntersectionObserver((e) => (seen = e[e.length - 1].isIntersecting), { rootMargin: '80px' });
    view.observe(canvas);
    return () => { size.disconnect(); view.disconnect(); p?.destroy(); p = painter = null; };
  });

  $effect(() => wantFonts(root));
  $effect(() => {
    const text = JSON.stringify(theme);
    if (!p) return;
    p.theme = JSON.parse(text) as Theme;
    Object.assign(p, { root, w: width, h: height, monitor, maxFps: fps, shaderWidth, show: { ...SHOW_ALL, ...show }, playing: playing && seen && !app.calm });
    const key = JSON.stringify([root, p.theme.wallpapers, p.theme.palette, width, height, monitor, show.wallpaper]);
    p.changed(key !== wallKey);
    wallKey = key;
  });

  const at = (e: PointerEvent) => { const r = canvas.getBoundingClientRect(); return { x: ((e.clientX - r.left) / r.width) * width, y: ((e.clientY - r.top) / r.height) * height }; };
  function move(e: PointerEvent) { if (!p || !pointer) return; p.mouse = at(e); if (!app.calm) p.fx.move(p.mouse.x, p.mouse.y, p.time()); p.changed(); }
  function press(e: PointerEvent) { if (!p || !pointer || app.calm) return; const m = at(e); p.fx.click(m.x, m.y, p.time()); p.changed(); }
  function leave() { if (p) { p.mouse = null; p.changed(); } }
</script>

<div role="img" aria-label={label || `Preview of ${theme.meta.name}`}><canvas bind:this={canvas} style:aspect-ratio="{width} / {height}" onpointermove={move} onpointerdown={press} onpointerleave={leave}></canvas></div>

<style>canvas { display: block; width: 100%; background: var(--sink); }</style>
