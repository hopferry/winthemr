<script lang="ts" generics="T">
  // Shows its controls only when the theme sets this at all.
  import type { Snippet } from 'svelte';
  import Switch from './Switch.svelte';
  let { label, value = $bindable(), make, hint = '', children }: { label: string; value: T | null; make: () => T; hint?: string; children?: Snippet } = $props();
</script>

<div class={['maybe', { on: value !== null }]}>
  <Switch {label} {hint} bind:checked={() => value !== null, (on) => (value = on ? make() : null)} />
  {#if value !== null && children}<div class="inner">{@render children()}</div>{/if}
</div>

<style>.inner { padding: 2px 0 8px 12px; border-left: 3px solid var(--sun); margin: 2px 0 6px 2px; }</style>
