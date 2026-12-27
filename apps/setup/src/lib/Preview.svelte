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
    if (live) painter.onpaint = watchSpeed()
    painter.resize(width * devicePixelRatio, ((width * 9) / 16) * devicePixelRatio)
    return () => painter?.destroy()
  })
  /** Without a graphics chip the moving picture would keep the whole PC busy. */
  function watchSpeed() {
    let count = 0, start = 0
    return () => {
      if (count++ === 3) start = performance.now()
      if (count < 11) return
      if (performance.now() - start > 900) painter!.playing = false
      painter!.onpaint = null
    }
  }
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
