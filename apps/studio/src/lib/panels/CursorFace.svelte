<script lang="ts">
  import { onMount } from 'svelte';
  import { drawCursor, type CursorArt, type Inks } from '$lib/render/cursors';
  import { app } from '$lib/state/app.svelte';
  let { art, role = 'Arrow', size = 32, inks = {} }: { art: CursorArt; role?: string; size?: number; inks?: Inks } = $props();
  let canvas: HTMLCanvasElement;
  function draw(time = 0) { const k = Math.min(3, devicePixelRatio), c = canvas.getContext('2d')!; canvas.width = canvas.height = Math.round(size * k); c.scale((size * k) / 32, (size * k) / 32); drawCursor(c, art, role, inks, time); }
  $effect(() => { void [art, role, size, inks]; draw(); });
  onMount(() => { if ((art.roles[role]?.frames ?? 1) < 2 || app.calm) return; const t = setInterval(() => draw(performance.now() / 1000), 50); return () => clearInterval(t); });
</script>

<canvas bind:this={canvas} style="width:{size}px;height:{size}px" aria-hidden="true"></canvas>

<style>canvas { display: block; }</style>
