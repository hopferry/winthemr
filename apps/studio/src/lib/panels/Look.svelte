<script lang="ts">
  import ColorField from '$lib/controls/ColorField.svelte';
  import Group from '$lib/controls/Group.svelte';
  import Segment from '$lib/controls/Segment.svelte';
  import { contrast, resolve } from '$lib/render/color';
  import { doc } from '$lib/state/doc.svelte';
  import { isDark, legible, PALETTES, recolour, setPalette } from '$lib/theme/mix';
  import Icon from '$lib/ui/Icon.svelte';
  const theme = $derived(doc.theme!);
  const NAMES: [string, string][] = [['accent', 'Main'], ['accent2', 'Second'], ['bg', 'Background'], ['surface', 'Surfaces'], ['text', 'Text'], ['muted', 'Quiet text']];
  const extra = $derived(Object.keys(theme.palette).filter((k) => !NAMES.some(([n]) => n === k)));
  let name = $state('');
  const ratio = $derived(Math.min(contrast(resolve(theme.palette, '$text'), resolve(theme.palette, '$bg')), contrast(resolve(theme.palette, '$text'), { ...resolve(theme.palette, '$surface'), a: 1 })));
  const key = $derived(name.trim().replace(/[^\w-]/g, ''));
  function add() { if (key && !(key in theme.palette)) { theme.palette[key] = '#FFFFFF'; name = ''; } }
</script>

<h2 class="top">Colours</h2>
<p class="hint">Everything in the theme follows these.</p>
<Group title="Palette">
  {#each NAMES as [k, label] (k)}<ColorField {label} raw bind:value={() => theme.palette[k] ?? '#808080', (v) => (theme.palette[k] = v ?? '#808080')} />{/each}
  {#if ratio < 4.5}<p class="warn"><Icon name="warning" size={16} /><span>Text will be hard to read.</span><button class="btn small" onclick={() => legible(theme)}>Fix it</button></p>{/if}
  <p class="hint build">Or build the whole set from the main colour:</p>
  <Segment label="Build from the main colour" wide options={[{ id: false, label: 'Light set' }, { id: true, label: 'Dark set' }]} bind:value={() => isDark(theme), (d) => recolour(theme, theme.palette.accent, d)} />
</Group>
<Group title="Ready-made">
  {#each PALETTES as p (p.name)}<button class="line" onclick={() => setPalette(theme, p.colors, p.dark)}><span>{p.name}</span><span class="bar">{#each ['bg', 'surface', 'accent', 'accent2', 'text'] as c (c)}<i style:background={p.colors[c]}></i>{/each}</span></button>{/each}
</Group>
<Group title="Your own colours" open={extra.length > 0}>
  {#each extra as k (k)}<ColorField label={k} raw bind:value={() => theme.palette[k], (v) => { if (v) theme.palette[k] = v; }} onremove={() => { delete theme.palette[k]; }} />{/each}
  <form class="row" onsubmit={(e) => { e.preventDefault(); add(); }}><input class="input" placeholder="Name, like “warm”" aria-label="New colour name" maxlength="24" bind:value={name} /><button class="btn" disabled={!key}>Add</button></form>
</Group>

<style>
  .build { margin: 10px 0 6px; }
  .warn { display: flex; align-items: center; gap: 8px; margin: 6px 0 10px; padding: 7px 8px 7px 12px; border-radius: 10px; background: var(--bad-bg); color: var(--bad); font-weight: 600; } .warn span { flex: 1; } .warn .btn { color: var(--ink); }
  .line { display: flex; width: calc(100% + 16px); margin-inline: -8px; align-items: center; justify-content: space-between; padding: 6px 8px; border-radius: 9px; font-weight: 550; } .line:hover { background: var(--hover); }
  .bar { display: flex; width: 130px; height: 24px; border-radius: 7px; overflow: hidden; box-shadow: 0 0 0 1px var(--line-2); } .bar i { flex: 1; } form { margin-top: 8px; }
</style>
