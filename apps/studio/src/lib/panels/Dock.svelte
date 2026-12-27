<script lang="ts">
  import FillField from '$lib/controls/FillField.svelte';
  import Group from '$lib/controls/Group.svelte';
  import LaunchList from '$lib/controls/LaunchList.svelte';
  import Pick from '$lib/controls/Pick.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import StrokeField from '$lib/controls/StrokeField.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import ReadyMade from './ReadyMade.svelte';
  import { doc } from '$lib/state/doc.svelte';
  const d = $derived(doc.theme!.dock);
</script>

<h2 class="top">Dock</h2>
<Switch label="Show a dock" bind:checked={d.enabled} />
{#if d.enabled}
  <Group title="Place">
    <Pick label="Edge" options={[['bottom', 'Bottom'], ['top', 'Top'], ['left', 'Left'], ['right', 'Right']] as [string, string][]} bind:value={d.edge} /><Slider label="Distance from the edge" min={0} max={60} bind:value={d.margin} />
    <Switch label="Instead of the taskbar" hint="The taskbar hides while the dock is on." bind:checked={d.replaceTaskbar} /><Switch label="Hide when not used" bind:checked={d.autoHide} />
  </Group>
  <Group title="Icons">
    <Slider label="Icon size" min={24} max={112} bind:value={d.iconSize} /><Slider label="Grow under the pointer" min={1} max={2.5} step={0.05} unit="×" bind:value={d.magnify} /><Slider label="Space between" min={0} max={32} bind:value={d.spacing} />
    <Switch label="Names" bind:checked={d.labels} /><Switch label="Open apps" bind:checked={d.showRunning} />
    {#if d.showRunning}<Pick label="Open apps show" options={[['dot', 'A dot'], ['line', 'A line'], ['glow', 'A glow'], ['none', 'Nothing']] as [string, string][]} bind:value={d.indicator} />{/if}
  </Group>
  <Group title="Look"><FillField label="Background" bind:fill={d.background} /><StrokeField bind:stroke={d.border} /><Slider label="Round corners" min={0} max={60} bind:value={d.radius} /><Slider label="Inner space" min={0} max={32} bind:value={d.padding} /></Group>
  <Group title="Shortcuts"><LaunchList bind:items={d.items} empty="Starts with your pinned apps." /></Group>
  <p class="hint">Move your pointer over the dock to try it.</p>
{/if}
<ReadyMade part="dock" />
