<script lang="ts">
  // Picks a built-in picture or brings in the user's own file.
  import { backend, type AssetKind } from '$lib/backend';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Field from './Field.svelte';
  import Popover from './Popover.svelte';
  let { label, value = $bindable(), kind = 'image', clearable = '', hint = '' }: { label: string; value: string | null; kind?: AssetKind; clearable?: string; hint?: string } = $props();
  let open = $state(false);
  const root = $derived(doc.theme?.meta.id ?? '');
  const visual = $derived(kind === 'image');
  const builtin = $derived(kind === 'image' ? [...app.content.images.map((i) => `builtin:image/${i}`), ...app.content.icons.map((i) => `builtin:icon/${i}`)] : []);
  const name = $derived(value ? value.split('/').pop()!.replace(/(-[0-9a-f]{8})?(\.\w+)?$/, '').replace(/[-_]/g, ' ') : clearable || 'Choose');
  async function own() { try { const ref = await backend.pickAsset(root, kind); if (ref) { value = ref; open = false; } } catch (e) { app.toast(String(e instanceof Error ? e.message : e), 'bad'); } }
</script>

{#snippet face()}<span class="face">{#if visual && value && !value.includes('{')}<img src={backend.assetUrl(value, root)} alt="" />{:else}<Icon name={visual ? 'image' : 'file'} size={16} />{/if}<span class="cut">{name}</span></span>{/snippet}

<Field {label} {hint}>
  {#if visual}
    <Popover button={face} {label} width={300} bind:open>
      <button type="button" class="btn main own" onclick={own}><Icon name="plus" size={16} />Use my own picture</button>
      <div class="grid scroll">{#each builtin as ref (ref)}<button type="button" class={{ on: value === ref }} aria-label={ref.split('/').pop()} title={ref.split('/').pop()} onclick={() => { value = ref; open = false; }}><img src={backend.assetUrl(ref, root)} alt="" loading="lazy" /></button>{/each}</div>
      {#if clearable}<button type="button" class="btn small" onclick={() => { value = null; open = false; }}>{clearable}</button>{/if}
    </Popover>
  {:else}
    <button type="button" class="face" onclick={own} title={value ?? ''}><Icon name="file" size={16} /><span class="cut">{name}</span></button>
    {#if value && clearable}<button type="button" class="btn flat small square" aria-label={clearable} title={clearable} onclick={() => (value = null)}><Icon name="close" size={14} /></button>{/if}
  {/if}
</Field>

<style>
  .face { display: flex; align-items: center; gap: 8px; max-width: 170px; min-height: 32px; padding: 4px 10px 4px 6px; border-radius: 9px; background: var(--raise); box-shadow: inset 0 0 0 1px var(--line-2); font-weight: 600; font-size: 12.5px; }
  .face:hover { box-shadow: inset 0 0 0 1px var(--ink-3); }
  .face img { width: 34px; height: 22px; object-fit: cover; border-radius: 5px; }
  .own { width: 100%; }
  .grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 6px; max-height: 260px; margin: 10px -4px; padding: 4px; }
  .grid button { aspect-ratio: 4 / 3; border-radius: 8px; overflow: hidden; background: var(--sink); } .grid img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .grid button:hover { transform: scale(1.05); } .grid .on { box-shadow: 0 0 0 2.5px var(--focus); }
</style>
