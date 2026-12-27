<script lang="ts">
  // A widget on its own, over the theme's wallpaper colour.
  import type { Theme, Widget } from '$lib/model';
  import Desktop from '$lib/render/Desktop.svelte';
  import { doc } from '$lib/state/doc.svelte';
  let { widget, ratio = 1.5 }: { widget: Widget; ratio?: number } = $props();
  let awake = $state(false);
  const t = $derived(doc.theme!);
  // A pretend screen just larger than the widget.
  const pad = 26;
  const w = $derived(Math.max(widget.width * widget.scale + pad * 2, (widget.height * widget.scale + pad * 2) * ratio)), h = $derived(w / ratio);
  const scene = $derived<Theme>({ ...t, palette: { ...t.palette }, wallpapers: [{ monitor: null, source: { type: 'gradient', stops: ['$bg', '$accent'], angle: 145, animate: false } }], widgets: [{ ...widget, id: 'face', anchor: 'center', x: 0, y: 0, rotation: 0, monitor: 0 }] });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="face" onpointerenter={() => (awake = true)} onpointerleave={() => (awake = false)}><Desktop theme={scene} width={w} height={h} show={{ taskbar: false, dock: false }} playing={awake} label="" /></div>

<style>.face { border-radius: 9px; overflow: hidden; transition: transform .25s var(--spring); box-shadow: 0 0 0 1px var(--line-2); pointer-events: auto; }</style>
