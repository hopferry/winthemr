<script lang="ts">
  /** Wet paint in the window. `level` is how full it is, 0 to 100. */
  import type { Snippet } from 'svelte'
  let { level, children, below }: { level: number; children?: Snippet; below?: Snippet } = $props()

  // Two identical humps per period, so moving by one period loops without a seam.
  const wave = (height: number) => {
    const width = 460
    let d = `M0 ${height}`
    for (let i = 0; i < 6; i++) d += ` q${width / 4} ${i % 2 ? height * 1.6 : -height * 1.6} ${width / 2} 0`
    return `${d} V1000 H0 Z`
  }
</script>

<div class="paint" style:--level={level}>
  <svg class="back" viewBox="0 0 1380 1000" preserveAspectRatio="none"><path d={wave(16)} /></svg>
  <!-- Between the waves, so a swimmer is half in the paint. -->
  <div class="rider">{@render children?.()}</div>
  <svg class="front" viewBox="0 0 1380 1000" preserveAspectRatio="none">
    <defs>
      <linearGradient id="depth" x1="0" y1="0" x2="0" y2=".62">
        <stop offset="0" style:stop-color="color-mix(in oklab, var(--a), var(--bg) 12%)" />
        <stop offset=".34" style:stop-color="color-mix(in oklab, var(--a), var(--bg) 48%)" />
        <stop offset="1" style:stop-color="color-mix(in oklab, var(--b), var(--bg) 66%)" />
      </linearGradient>
    </defs>
    <path d={wave(12)} fill="url(#depth)" />
  </svg>
  <div class="under">{@render below?.()}</div>
</div>

<style>
  /* The surface sits a little below the window at 0 and above it at 100. */
  .paint { position: absolute; inset: 0; transform: translateY(calc(106% - var(--level) * 1.16%)); transition: transform 1.1s var(--out); pointer-events: none; }
  svg { position: absolute; top: 0; left: 0; width: 1380px; height: 1000px; will-change: transform; }
  .back { fill: color-mix(in oklab, var(--b), var(--bg) 35%); top: -14px; animation: flow 9s linear infinite reverse; }
  .front { animation: flow 6.5s linear infinite; }
  .rider, .under { position: absolute; top: 0; left: 0; right: 0; }
  @keyframes flow { to { transform: translateX(-460px); } }
</style>
