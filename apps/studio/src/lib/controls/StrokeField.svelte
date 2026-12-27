<script lang="ts">
  import type { Stroke } from '$lib/model';
  import ColorField from './ColorField.svelte';
  import Maybe from './Maybe.svelte';
  import Slider from './Slider.svelte';
  let { label = 'Outline', stroke = $bindable() }: { label?: string; stroke: Stroke | null } = $props();
</script>

<Maybe {label} bind:value={stroke} make={() => ({ color: '$accent', width: 1 })}>
  {#if stroke}<ColorField label="Colour" bind:value={() => stroke!.color, (v) => (stroke!.color = v ?? '$accent')} /><Slider label="Thickness" min={0} max={16} step={0.5} bind:value={stroke.width} />{/if}
</Maybe>
