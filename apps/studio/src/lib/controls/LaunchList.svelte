<script lang="ts">
  import type { LaunchItem } from '$lib/model';
  import Icon from '$lib/ui/Icon.svelte';
  import ActionField from './ActionField.svelte';
  import AssetField from './AssetField.svelte';
  import TextInput from './TextInput.svelte';
  let { items = $bindable(), empty = 'Nothing here yet.' }: { items: LaunchItem[]; empty?: string } = $props();
  let open = $state(-1);
  function add() { items.push({ name: 'New shortcut', icon: null, action: { type: 'open', target: '' } }); open = items.length - 1; }
  function shift(i: number, d: number) { const j = i + d; if (j < 0 || j >= items.length) return; [items[i], items[j]] = [items[j], items[i]]; open = open === i ? j : open; }
</script>

{#each items as item, i (i)}
  <div class={['item', { open: open === i }]}>
    <div class="row head">
      <button type="button" class="grow row name" aria-expanded={open === i} onclick={() => (open = open === i ? -1 : i)}><Icon name={open === i ? 'down' : 'right'} size={15} /><span class="cut">{item.name || 'Unnamed'}</span></button>
      <button type="button" class="btn flat small square" aria-label="Move {item.name} up" disabled={i === 0} onclick={() => shift(i, -1)}><Icon name="up" size={14} /></button>
      <button type="button" class="btn flat small square" aria-label="Move {item.name} down" disabled={i === items.length - 1} onclick={() => shift(i, 1)}><Icon name="down" size={14} /></button>
      <button type="button" class="btn flat small square" aria-label="Remove {item.name}" onclick={() => { items.splice(i, 1); open = -1; }}><Icon name="close" size={14} /></button>
    </div>
    {#if open === i}<div class="body"><TextInput label="Name" bind:value={item.name} max={60} /><AssetField label="Picture" clearable="App’s own icon" bind:value={item.icon} /><ActionField bind:action={item.action} /></div>{/if}
  </div>
{:else}<p class="hint">{empty}</p>{/each}
<button type="button" class="btn small add" onclick={add}><Icon name="plus" size={15} />Add a shortcut</button>

<style>
  .item { border-radius: 9px; } .item.open { background: var(--hover); }
  .head { gap: 0; padding-right: 2px; } .name { min-height: 34px; padding: 0 6px; font-weight: 600; border-radius: 8px; }
  .body { padding: 0 10px 8px; } .add { margin-top: 8px; }
</style>
