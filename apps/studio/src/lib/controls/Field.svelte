<script lang="ts">
  import type { Snippet } from 'svelte';
  let { label, hint = '', stack = false, children }: { label: string; hint?: string; stack?: boolean; children: Snippet } = $props();
  const id = $props.id();
</script>

<div class={['field', { stack }]} role="group" aria-labelledby={id}>
  <span class="label" {id}>{label}{#if hint}<small class="hint">{hint}</small>{/if}</span>
  <div class="value">{@render children()}</div>
</div>

<style>
  .field { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 36px; }
  .label { font-weight: 550; min-width: 0; }
  small { display: block; font-weight: 450; line-height: 1.3; }
  .value { display: flex; align-items: center; gap: 6px; justify-content: flex-end; flex: none; max-width: 68%; }
  .stack { flex-direction: column; align-items: stretch; gap: 6px; padding-block: 5px; }
  .stack .value { max-width: none; flex-direction: column; align-items: stretch; }
</style>
