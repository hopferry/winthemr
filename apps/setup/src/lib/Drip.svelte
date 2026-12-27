<script lang="ts">
  /** Drip, the WinThemr logo, alive. The shape is assets/brand/logo.svg. */
  let { size = 200, mood = 'happy' }: { size?: number; mood?: 'happy' | 'busy' | 'sad' | 'joy' } = $props()

  const MOUTHS = {
    happy: 'M28 64C28 81 50 81 50 65C50 81 72 81 72 64',
    busy: 'M34 67C34 79 50 79 50 68C50 79 66 79 66 67',
    joy: 'M27 62C27 84 50 84 50 66C50 84 73 84 73 62',
    sad: 'M32 77C32 65 50 65 50 75C50 65 68 65 68 77',
  }
  let element: SVGSVGElement
  let look = $state({ x: 0, y: 0 })
  const eyes = $derived(mood === 'busy' ? { x: 0, y: -3 } : look)

  function follow(event: PointerEvent) {
    const box = element.getBoundingClientRect()
    const x = event.clientX - (box.left + box.width / 2), y = event.clientY - (box.top + box.height / 2)
    const distance = Math.hypot(x, y) || 1, reach = Math.min(1, distance / 160)
    look = { x: (x / distance) * 4 * reach, y: (y / distance) * 3.2 * reach }
  }
</script>

<svelte:window onpointermove={follow} />

<svg bind:this={element} class={mood} width={size} height={size} viewBox="0 0 100 100" aria-hidden="true">
  <defs>
    <linearGradient id="drip" x1=".6" y1="0" x2=".4" y2="1">
      <stop offset="0" style:stop-color="var(--b)" />
      <stop offset=".45" style:stop-color="var(--a)" />
      <stop offset="1" style:stop-color="color-mix(in oklab, var(--a), #1b0a6b 28%)" />
    </linearGradient>
  </defs>
  <g class="body">
    <path d="M66 5C58 2 50 8 45 15C36 28 5 34 5 62C5 84 24 96 50 96S95 84 95 62C95 44 82 35 71 28C62 22 61 15 67 11C70 9 69 6 66 5Z" fill="url(#drip)" />
    <path class="shine" d="M17 60C18 48 27 42 36 38" />
    <g class="face" style:transform="translate({eyes.x}px, {eyes.y}px)">
      <path class="mouth" d={MOUTHS[mood]} style:d="path('{MOUTHS[mood]}')" />
      {#if mood === 'joy'}
        <path class="mouth thin" d="M29 50L35 43.5L41 50M59 50L65 43.5L71 50" />
      {:else}
        <g class="eyes"><ellipse cx="35" cy="49" rx="5.2" ry="6.6" /><ellipse cx="65" cy="49" rx="5.2" ry="6.6" /></g>
      {/if}
    </g>
  </g>
</svg>

<style>
  svg { overflow: visible; filter: drop-shadow(0 14px 26px rgb(0 0 0 / 0.35)); }
  .body { transform-origin: 50% 96%; animation: breathe 3.6s ease-in-out infinite; }
  .busy .body { animation-duration: 1s; }
  .joy .body { animation: hop 0.9s var(--out) infinite alternate; }
  .sad .body { animation-duration: 6s; }
  .face { transition: transform 0.18s ease-out; }
  .mouth { fill: none; stroke: #fff; stroke-width: 8.4; stroke-linecap: round; stroke-linejoin: round; transition: d 0.4s var(--out); }
  .thin { stroke-width: 6; }
  .shine { fill: none; stroke: #fff; stroke-opacity: 0.35; stroke-width: 4.5; stroke-linecap: round; }
  .eyes { fill: #fff; transform-origin: 50% 49px; animation: blink 5s infinite; }
  @keyframes breathe { 50% { transform: scale(1.025, 0.965); } }
  @keyframes hop { from { transform: scale(1.06, 0.92); } to { transform: translateY(-9px) scale(0.98, 1.03); } }
  @keyframes blink { 0%, 94%, 100% { transform: scaleY(1); } 97% { transform: scaleY(0.08); } }
</style>
