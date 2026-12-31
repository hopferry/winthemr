<script lang="ts">
  import ColorField from '$lib/controls/ColorField.svelte';
  import FillField from '$lib/controls/FillField.svelte';
  import Group from '$lib/controls/Group.svelte';
  import Pick from '$lib/controls/Pick.svelte';
  import Segment from '$lib/controls/Segment.svelte';
  import Field from '$lib/controls/Field.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import StrokeField from '$lib/controls/StrokeField.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import Tri from '$lib/controls/Tri.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import ReadyMade from './ReadyMade.svelte';
  import RulesHint from './RulesHint.svelte';
  const t = $derived(doc.theme!.taskbar);
  const MODES: [string, string][] = [['full', 'Edge to edge'], ['floating', 'Floating bar'], ['islands', 'Islands'], ['hidden', 'Hidden']];
</script>

<h2 class="top">Taskbar</h2>
<Switch label="Give it a new look" hint="Off keeps the normal Windows taskbar." bind:checked={t.styled} />
{#if t.styled}
  <Group title="Shape">
    <Pick label="Style" options={MODES} bind:value={t.mode} />
    {#if t.mode !== 'hidden'}
      {#if t.mode !== 'full'}<Slider label="Space around it" min={0} max={40} bind:value={t.margin} />{/if}
      <Slider label="Round corners" min={0} max={40} bind:value={t.radius} /><Slider label="Height" hint={t.height === 0 ? 'Normal height' : ''} min={0} max={90} bind:value={t.height} />
    {/if}
  </Group>
  <Group title="Colours"><FillField label="Background" bind:fill={t.background} /><StrokeField bind:stroke={t.border} /><ColorField label="Text and icons" clearable="Automatic" bind:value={t.text} /></Group>
  <Group title="Icons">
    <Slider label="Icon size" hint={t.iconSize === 0 ? 'Normal size' : ''} min={0} max={64} bind:value={t.iconSize} /><Slider label="Space between" min={0} max={32} bind:value={t.itemSpacing} />
    <Pick label="Open apps show" options={[['line', 'A line'], ['dot', 'A dot'], ['glow', 'A glow'], ['none', 'Nothing']] as [string, string][]} bind:value={t.indicator} /><ColorField label="Mark colour" clearable="Main" bind:value={t.indicatorColor} />
  </Group>
  <Group title="Clock"><Pick label="Time" options={[...new Map([['', 'Windows default'], ['HH:mm', '15:04'], ['h:mm tt', '3:04 PM'], ['HH:mm:ss', '15:04:05'], ['ddd HH:mm', 'Sun 15:04'], ['ddd d MMM  HH:mm', 'Sun 27 Dec 15:04'], [t.clockFormat, t.clockFormat || 'Windows default']])]} bind:value={t.clockFormat} /></Group>
{/if}
{#if !t.styled || t.mode !== 'hidden'}
  <Group title="Under your hand">
    <Slider label="Grow under the pointer" hint={t.magnify > 1 ? 'Try it in the preview' : 'Off'} min={1} max={1.6} step={0.05} unit="×" bind:value={t.magnify} />
    <Switch label="Turn the wheel for volume" hint="Anywhere on the bar, except beside the clock" bind:checked={() => t.wheel === 'volume', (on) => (t.wheel = on ? 'volume' : 'none')} />
  </Group>
{/if}
<Group title="Windows settings">
  <Field label="Icons sit"><Segment label="Icons sit" bind:value={t.alignment} options={[{ id: null, label: 'Leave' }, { id: 'left', label: 'Left' }, { id: 'center', label: 'Middle' }]} /></Field>
  <Tri label="Hide when not used" bind:value={t.autoHide} /><Tri label="Search" yes="Show" no="Hide" bind:value={t.showSearch} /><Tri label="Task view" yes="Show" no="Hide" bind:value={t.showTaskView} /><Tri label="Widgets button" yes="Show" no="Hide" bind:value={t.showWidgetsButton} />
</Group>
<ReadyMade part="taskbar" />
<RulesHint count={t.rules.length} />
