<script lang="ts">
  import type { TextStyle } from '$lib/model';
  import FillField from './FillField.svelte';
  import Field from './Field.svelte';
  import FontField from './FontField.svelte';
  import Segment from './Segment.svelte';
  import Slider from './Slider.svelte';
  import Switch from './Switch.svelte';
  let { style = $bindable() }: { style: TextStyle } = $props();
</script>

<FontField bind:value={() => style.font, (v) => (style.font = v ?? style.font)} />
<Slider label="Size" min={6} max={220} bind:value={style.size} />
<Slider label="Weight" min={100} max={900} step={10} bind:value={style.weight} />
<Slider label="Letter spacing" min={-4} max={24} step={0.5} bind:value={style.letterSpacing} />
<Slider label="Glow" min={0} max={40} bind:value={style.glow} />
<Field label="Position">
  <Segment label="Across" bind:value={style.align} options={[{ id: 'left', label: 'Left', icon: 'alignLeft' }, { id: 'center', label: 'Centre', icon: 'alignCenter' }, { id: 'right', label: 'Right', icon: 'alignRight' }]} />
  <Segment label="Up and down" bind:value={style.valign} options={[{ id: 'top', label: 'Top', icon: 'alignTop' }, { id: 'middle', label: 'Middle', icon: 'alignMiddle' }, { id: 'bottom', label: 'Bottom', icon: 'alignBottom' }]} />
</Field>
<Switch label="Italic" bind:checked={style.italic} />
<FillField label="Colour" bind:fill={style.fill} glass={false} none={false} />
