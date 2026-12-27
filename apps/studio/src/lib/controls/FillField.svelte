<script lang="ts">
  import { variant, type Fill } from '$lib/model';
  import { mainColor } from '$lib/render/scene';
  import ColorField from './ColorField.svelte';
  import ColorList from './ColorList.svelte';
  import Field from './Field.svelte';
  import Segment from './Segment.svelte';
  import Slider from './Slider.svelte';
  let { label = 'Fill', fill = $bindable(), glass = true, none = true }: { label?: string; fill: Fill; glass?: boolean; none?: boolean } = $props();

  type Kind = Fill['type'];
  const KINDS: { id: Kind; label: string }[] = $derived([...(none ? [{ id: 'none' as Kind, label: 'None' }] : []), { id: 'solid', label: 'Solid' }, { id: 'linear', label: 'Fade' }, { id: 'radial', label: 'Glow' }, ...(glass ? [{ id: 'glass' as Kind, label: 'Glass' }] : [])]);
  function change(kind: Kind) {
    const c = fill.type === 'none' ? '$accent' : mainColor(fill);
    fill = variant<Fill>('Fill', kind, kind === 'solid' ? { color: c } : kind === 'glass' ? { tint: '$surface', blur: 20 } : kind === 'none' ? {} : { stops: [c, '$accent2'], ...(kind === 'linear' ? { angle: 135 } : {}) });
  }
</script>

<div class="fill">
  <Field {label} stack><Segment {label} wide options={KINDS} bind:value={() => fill.type, change} /></Field>
  {#if fill.type === 'solid'}<ColorField label="Colour" bind:value={() => (fill.type === 'solid' ? fill.color : ''), (v) => { if (fill.type === 'solid') fill.color = v ?? '$accent'; }} />
  {:else if fill.type === 'linear'}<ColorList label="Colours" min={2} bind:colors={fill.stops} /><Slider label="Angle" min={0} max={360} unit="°" bind:value={fill.angle} />
  {:else if fill.type === 'radial'}<ColorList label="Colours" min={2} bind:colors={fill.stops} />
  {:else if fill.type === 'glass'}<ColorField label="Tint" clearable="No tint" bind:value={() => (fill.type === 'glass' ? fill.tint || null : null), (v) => { if (fill.type === 'glass') fill.tint = v ?? ''; }} /><Slider label="Frost" min={0} max={80} bind:value={fill.blur} />{/if}
</div>
