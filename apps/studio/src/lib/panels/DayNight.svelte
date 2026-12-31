<script lang="ts">
  // One look with a day and a night side: when they change, and which one is open.
  import Group from '$lib/controls/Group.svelte';
  import Segment from '$lib/controls/Segment.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import { giveSides, opposite } from '$lib/theme/daynight';
  import SideChoice from './SideChoice.svelte';
  import SunHere from './SunHere.svelte';
  const theme = $derived(doc.theme!), d = $derived(theme.dayNight), at = $derived(opposite(doc.home) === 'night' ? 'at night' : 'by day');
  // Seen from its own side, how dark it is belongs to the wallpaper.
  const dim = $derived(doc.side === doc.home ? (d?.other.dim ?? 0) : (theme.wallpapers[0]?.dim ?? 0));
  function darker(v: number) { if (doc.side === doc.home) d!.other.dim = v; else for (const s of theme.wallpapers) s.dim = v; }
</script>

<Group title="Day and night">
  <Switch label="Two sides" hint="The look changes by itself in the evening and in the morning" bind:checked={() => !!d?.on, (on) => doc.atHome((t) => { if (on) giveSides(t); else t.dayNight!.on = false; })} />
  {#if d?.on}
    <SideChoice />
    <p class="hint which">You see and change the {doc.side} side: its colours and its wallpaper. Everything else is the same on both.</p>
    <Segment label="When it changes" wide options={[{ id: 'sun' as const, label: 'With the sun' }, { id: 'times' as const, label: 'At set times' }]} bind:value={d.when} />
    {#if d.when === 'sun'}<SunHere from={d.dayFrom} to={d.nightFrom} />
    {:else}<div class="times"><label>Day from<input class="input" type="time" bind:value={() => d.dayFrom, (v) => { if (v) d.dayFrom = v; }} /></label><label>Night from<input class="input" type="time" bind:value={() => d.nightFrom, (v) => { if (v) d.nightFrom = v; }} /></label></div>{/if}
    {#if theme.wallpapers.length}<Slider label="Darker wallpaper {at}" min={0} max={0.9} step={0.05} scale={100} unit="%" bind:value={() => dim, darker} />{/if}
    <Switch label="Windows goes along" hint="Its own light and dark mode follows the colours" bind:checked={() => d.windows, (on) => doc.atHome((t) => { t.dayNight!.windows = on; })} />
  {/if}
</Group>

<style>
  .which { margin: 8px 0 12px; }
  .times { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin: 12px 0 6px; } .times label { display: grid; gap: 4px; font-weight: 550; } .times input { width: 100%; min-width: 0; }
</style>
