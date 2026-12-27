<script lang="ts">
  import type { Color } from '$lib/model';
  import Icon from '$lib/ui/Icon.svelte';
  import ColorField from './ColorField.svelte';
  import Field from './Field.svelte';
  let { label, colors = $bindable(), min = 1, max = 6 }: { label: string; colors: Color[]; min?: number; max?: number } = $props();
</script>

<Field {label}>
  {#each colors as _, i (i)}
    <ColorField bare label="{label} {i + 1}" bind:value={() => colors[i], (v) => (colors[i] = v ?? '$accent')} onremove={colors.length > min ? () => colors.splice(i, 1) : undefined} />
  {/each}
  {#if colors.length < max}<button type="button" class="btn small square" aria-label="Add a colour" title="Add a colour" onclick={() => colors.push(colors.length % 2 ? '$accent2' : '$accent')}><Icon name="plus" size={14} /></button>{/if}
</Field>
