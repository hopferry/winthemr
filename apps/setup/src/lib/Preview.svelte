<script lang="ts">
  /** A small desktop wearing a theme. `live` moves; otherwise it is one still picture. */
  import { onMount } from 'svelte'
  import type { Theme } from '$lib/model'
  import { SampleData } from '$lib/render/data'
  import { DesktopPainter } from '$lib/render/desktop'

  let { theme, width, live = false }: { theme: Theme; width: number; live?: boolean } = $props()
  let canvas: HTMLCanvasElement
  let painter = $state.raw<DesktopPainter>()

  onMount(() => {
    painter = new DesktopPainter(canvas, new SampleData())
    painter.shaderWidth = live ? width : 320
    painter.playing = live && !matchMedia('(prefers-reduced-motion: reduce)').matches
    painter.resize(width * devicePixelRatio, ((width * 9) / 16) * devicePixelRatio)
    return () => painter?.destroy()
  })
  $effect(() => {
    if (!painter) return
    painter.theme = $state.snapshot(theme) as Theme
    painter.changed(true)
  })
</script>

<canvas bind:this={canvas} style:width="{width}px"></canvas>

<style>
  canvas { display: block; aspect-ratio: 16 / 9; }
</style>
