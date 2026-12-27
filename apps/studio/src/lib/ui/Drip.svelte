<script lang="ts">
  // The WinThemr mascot, wearing the current theme's colours.
  import { onMount } from 'svelte';
  import { app } from '$lib/state/app.svelte';
  let { size = 28, from = '#22D3EE', to = '#7C5CFF', deep = '#6A35F2', watch = false }: { size?: number; from?: string; to?: string; deep?: string; watch?: boolean } = $props();
  const id = $props.id();
  let svg: SVGSVGElement;
  let look = $state({ x: 0, y: 0 });
  let blink = $state(false);
  onMount(() => {
    if (app.calm) return;
    const eye = (e: PointerEvent) => { const r = svg.getBoundingClientRect(), dx = e.clientX - r.left - r.width / 2, dy = e.clientY - r.top - r.height / 2, d = Math.hypot(dx, dy) || 1, k = Math.min(1, d / 200) * 4.5; look = { x: (dx / d) * k, y: (dy / d) * k }; };
    if (watch) addEventListener('pointermove', eye);
    const t = setInterval(() => { blink = true; setTimeout(() => (blink = false), 130); }, 4300);
    return () => { removeEventListener('pointermove', eye); clearInterval(t); };
  });
</script>

<svg bind:this={svg} width={size} height={size} viewBox="0 0 100 100" aria-hidden="true">
  <defs><linearGradient id="{id}-g" x1=".6" y1="0" x2=".4" y2="1"><stop offset="0" stop-color={from} /><stop offset=".42" stop-color={to} /><stop offset="1" stop-color={deep} /></linearGradient></defs>
  <path d="M66 5C58 2 50 8 45 15C36 28 5 34 5 62C5 84 24 96 50 96S95 84 95 62C95 44 82 35 71 28C62 22 61 15 67 11C70 9 69 6 66 5Z" fill="url(#{id}-g)" />
  <g transform="translate({look.x} {look.y})">
    <path d="M25 63C25 84 50 84 50 66C50 84 75 84 75 63" fill="none" stroke="#fff" stroke-width="10" stroke-linecap="round" stroke-linejoin="round" />
    <ellipse cx="33" cy="46" rx="6.6" ry={blink ? 1 : 8} fill="#fff" /><ellipse cx="67" cy="46" rx="6.6" ry={blink ? 1 : 8} fill="#fff" />
  </g>
</svg>

<style>svg { display: block; flex: none; }</style>
