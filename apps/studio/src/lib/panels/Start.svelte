<script lang="ts">
  import ColorField from '$lib/controls/ColorField.svelte';
  import FillField from '$lib/controls/FillField.svelte';
  import Group from '$lib/controls/Group.svelte';
  import LaunchList from '$lib/controls/LaunchList.svelte';
  import Pick from '$lib/controls/Pick.svelte';
  import Segment from '$lib/controls/Segment.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import StrokeField from '$lib/controls/StrokeField.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import ReadyMade from './ReadyMade.svelte';
  import RulesHint from './RulesHint.svelte';
  const s = $derived(doc.theme!.start);
</script>

<h2 class="top">Start</h2>
<Segment label="Which menu" wide bind:value={s.mode} options={[{ id: 'windows', label: 'Normal' }, { id: 'styled', label: 'Recoloured' }, { id: 'replacement', label: 'Brand new' }]} />
<p class="hint say">{s.mode === 'windows' ? 'The menu you know, untouched.' : s.mode === 'styled' ? 'The Windows menu in your colours.' : 'WinThemr draws its own menu. It opens with the Windows key too.'}</p>
{#if s.mode !== 'windows'}
  {#if s.mode === 'replacement'}
    <Group title="Layout">
      <Pick label="Layout" options={[['grid', 'Grid'], ['list', 'List'], ['tiles', 'Tiles'], ['launchpad', 'Full screen'], ['spotlight', 'Search first'], ['radial', 'Wheel']] as [string, string][]} bind:value={s.layout} />
      <Slider label="Width" min={320} max={1400} step={10} bind:value={s.width} /><Slider label="Height" min={320} max={1000} step={10} bind:value={s.height} /><Slider label="Columns" min={2} max={12} bind:value={s.columns} /><Slider label="Icon size" min={16} max={96} bind:value={s.iconSize} />
      <Pick label="Opens with" options={[['slide', 'A slide'], ['fade', 'A fade'], ['zoom', 'A zoom'], ['none', 'No fuss']] as [string, string][]} bind:value={s.animation} />
    </Group>
    <Group title="Shows"><Switch label="Search" bind:checked={s.showSearch} /><Switch label="Your name" bind:checked={s.showUser} /><Switch label="Power button" bind:checked={s.showPower} /><Switch label="Recent files" bind:checked={s.showRecent} /></Group>
    <Group title="Pinned"><LaunchList bind:items={s.pinned} empty="Your usual apps appear by themselves." /></Group>
  {/if}
  <Group title="Look"><FillField label="Background" bind:fill={s.background} /><StrokeField bind:stroke={s.border} /><Slider label="Round corners" min={0} max={60} bind:value={s.radius} /><ColorField label="Text" clearable="Automatic" bind:value={s.text} /></Group>
{/if}
<ReadyMade part="start" />
{#if s.mode === 'styled'}<RulesHint count={s.rules.length} />{/if}
<style>.say { margin: 10px 0; }</style>
