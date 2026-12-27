<script lang="ts">
  import { iconParts, type IconName } from './icons';
  let { name, size = 18, weight = 1.9 }: { name: IconName; size?: number; weight?: number } = $props();
  const parts = $derived(iconParts(name));
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={weight} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  {#each parts as p, i (i)}<path d={p.d} fill={p.filled ? 'currentColor' : 'none'} stroke={p.filled ? 'none' : 'currentColor'} />{/each}
</svg>

<style>svg { flex: none; display: block; }</style>
