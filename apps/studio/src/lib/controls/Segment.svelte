<script lang="ts" generics="T extends string | number | boolean | null">
  import Icon from '$lib/ui/Icon.svelte';
  import type { IconName } from '$lib/ui/icons';
  let { label, options, value = $bindable(), wide = false }: { label: string; options: { id: T; label: string; icon?: IconName }[]; value: T; wide?: boolean } = $props();
  const name = $props.id();
</script>

<div class={['seg', { wide }]} role="radiogroup" aria-label={label}>
  {#each options as o (o.id)}
    <label class={{ on: o.id === value }} title={o.icon ? o.label : undefined}>
      <input class="sr" type="radio" {name} checked={o.id === value} onchange={() => (value = o.id)} />
      {#if o.icon}<Icon name={o.icon} size={16} /><span class="sr">{o.label}</span>{:else}{o.label}{/if}
    </label>
  {/each}
</div>

<style>
  .seg { display: inline-flex; padding: 3px; gap: 2px; border-radius: var(--r); background: var(--sink); box-shadow: inset 0 0 0 1px var(--line); }
  .wide { display: flex; } .wide > label { flex: 1 1 auto; padding: 0 5px; }
  label { position: relative; display: grid; place-items: center; min-height: 27px; padding: 0 10px; border-radius: 8px; font-weight: 600; font-size: 12.5px; color: var(--ink-2); white-space: nowrap; transition: background-color .15s, color .15s; }
  label:hover { color: var(--ink); background: var(--hover); }
  .on, .on:hover { background: var(--raise); color: var(--ink); box-shadow: inset 0 0 0 1px var(--line-2), inset 0 -2px 0 var(--line); }
  label:has(:focus-visible) { outline: 2.5px solid var(--focus); outline-offset: 1px; }
</style>
