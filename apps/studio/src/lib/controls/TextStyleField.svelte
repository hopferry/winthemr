<script lang="ts">
  import type { TextStyle } from '$lib/model';
  import FillField from './FillField.svelte';
  import Field from './Field.svelte';
  import Segment from './Segment.svelte';
  import Slider from './Slider.svelte';
  import Switch from './Switch.svelte';
  let { style = $bindable() }: { style: TextStyle } = $props();
  const FONTS = ['Segoe UI Variable Display', 'Segoe UI Variable Text', 'Segoe UI', 'Bahnschrift', 'Cascadia Code', 'Cascadia Mono', 'Consolas', 'Georgia', 'Cambria', 'Constantia', 'Candara', 'Corbel', 'Trebuchet MS', 'Verdana', 'Impact', 'Ink Free', 'Segoe Print', 'Segoe Script', 'Gabriola', 'Sitka Display', 'Comic Sans MS', 'Courier New', 'Lucida Console', 'Palatino Linotype', 'Arial'];
  const id = $props.id();
</script>

<Field label="Font" stack>
  <input class="input" list={id} aria-label="Font" bind:value={style.font} spellcheck="false" />
  <datalist {id}>{#each FONTS as f (f)}<option value={f}></option>{/each}</datalist>
</Field>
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
