<script lang="ts">
  // Whole sets of colours read from the wallpaper of the open theme.
  import Group from '$lib/controls/Group.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import { setPalette } from '$lib/theme/mix';
  import { setsFrom, type ColourSet } from '$lib/theme/picture';
  import { pixelsOf } from '$lib/theme/pixels';
  import SetLine from './SetLine.svelte';

  /** The other kinds are made of the theme's own colours. */
  const HAS_COLOURS = ['image', 'slideshow', 'video', 'shader', 'scene'];
  const theme = $derived(doc.theme!);
  // Not the palette: a new set must not change the list it was picked from.
  const source = $derived(HAS_COLOURS.includes(doc.wallpaper.type) ? JSON.stringify([doc.monitor, doc.wallpaper]) : '');
  let sets = $state.raw<ColourSet[]>([]), problem = $state('');
  $effect(() => {
    if (!source) return;
    let gone = false;
    pixelsOf(doc.plain(), theme.meta.id, doc.monitor).then((p) => { if (!gone) { sets = setsFrom(p); problem = ''; } }, (e: unknown) => { if (!gone) { sets = []; problem = e instanceof Error ? e.message : String(e); } });
    return () => { gone = true; };
  });
</script>

{#if source && (sets.length || problem)}
  <Group title="From your wallpaper">
    {#each sets as s (s.name)}<SetLine name={s.name} colors={s.colors} onpick={() => setPalette(theme, s.colors, s.dark)} />{/each}
    {#if problem}<p class="hint">{problem}</p>{/if}
  </Group>
{/if}
