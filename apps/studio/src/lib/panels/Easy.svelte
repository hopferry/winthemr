<script lang="ts">
  import { newSlot, type Theme } from '$lib/model';
  import Group from '$lib/controls/Group.svelte';
  import Segment from '$lib/controls/Segment.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import ColorField from '$lib/controls/ColorField.svelte';
  import Thumb from '$lib/controls/Thumb.svelte';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import { applyFeel, isDark, NEUTRAL, PALETTES, recolour, setLaunch, setPalette, setWallpaper, surprise, type Feel } from '$lib/theme/mix';
  import { giveSides } from '$lib/theme/daynight';
  import Icon from '$lib/ui/Icon.svelte';
  import AddWidgets from './AddWidgets.svelte';
  import CursorFace from './CursorFace.svelte';

  // Only Studio can open the other side.
  doc.openSide(doc.home);
  const theme = $derived(doc.theme!);
  let feel = $state<Feel>({ ...NEUTRAL });
  let base = $state.raw<Theme>(doc.plain());
  function tune(key: keyof Feel, v: number) { feel[key] = v; applyFeel(theme, base, feel); }
  function mix() {
    const made = surprise(doc.plain(), app.content, new Set());
    made.meta = doc.plain().meta;
    if (theme.dayNight?.on) giveSides(made);
    doc.theme = made;
    rebase();
  }
  // Anything else that changes shapes becomes the new starting point.
  function rebase() { base = doc.plain(); feel = { ...NEUTRAL }; }
  const with_ = (over: Partial<Theme>): Theme => ({ ...doc.plain(), widgets: [], ...over });
  const quiet = { widgets: false, taskbar: false, dock: false };
  const FEEL: [keyof Feel, string, number, number][] = [['round', 'Roundness', 0, 2], ['glass', 'Frost', 0, 2], ['size', 'Size of things', 0.7, 1.5], ['motion', 'Movement', 0.2, 2], ['quiet', 'Widget strength', 0.3, 1]];
</script>

<div class="row top-row"><h2 class="top">Make it yours</h2><button class="btn main small" title="Mix everything up" onclick={mix}><Icon name="dice" size={16} />Mix it up</button></div>

<Group title="Colours">
  <div class="pals">
    {#each PALETTES as p (p.name)}
      <button class={['pal', { on: theme.palette.accent === p.colors.accent && theme.palette.bg === p.colors.bg }]} aria-label="{p.name} colours" title={p.name} onclick={() => setPalette(theme, p.colors, p.dark)} style:background={p.colors.bg}><i style:background={p.colors.accent}></i><i style:background={p.colors.accent2}></i><i style:background={p.colors.text}></i></button>
    {/each}
  </div>
  <div class="row between"><ColorField label="Main colour" raw bind:value={() => theme.palette.accent, (v) => { if (v) recolour(theme, v, isDark(theme)); }} /></div>
  <Segment label="Light or dark" wide options={[{ id: false, label: 'Light' }, { id: true, label: 'Dark' }]} bind:value={() => isDark(theme), (d) => recolour(theme, theme.palette.accent, d)} />
  <Switch label="Day and night" hint="A darker side that comes with the evening" bind:checked={() => !!theme.dayNight?.on, (on) => { if (on) giveSides(theme); else theme.dayNight!.on = false; }} />
</Group>

<Group title="Wallpaper">
  <div class="papers">{#each app.content.wallpapers as w (w.id)}<Thumb name={w.name} caption={false} show={quiet} theme={with_({ wallpapers: [newSlot(w.wallpaper)] })} on={JSON.stringify(doc.wallpaper) === JSON.stringify(w.wallpaper)} onpick={() => setWallpaper(theme, w.wallpaper)} />{/each}</div>
</Group>

<Group title="Feel">
  {#each FEEL as [key, label, min, max] (key)}<Slider {label} {min} {max} step={0.05} scale={100} unit="%" bind:value={() => feel[key], (v) => tune(key, v)} />{/each}
</Group>

<Group title="Widgets"><AddWidgets onadd={rebase} /></Group>

{#if app.content.launchers.length}
  <Group title="Dock, taskbar and Start">
    <div class="papers two">{#each app.content.launchers as l (l.id)}<Thumb name={l.name} theme={with_({ taskbar: l.taskbar ?? theme.taskbar, start: l.start ?? theme.start, dock: l.dock ?? theme.dock })} onpick={() => { setLaunch(theme, l); rebase(); }} />{/each}</div>
  </Group>
{/if}

<Group title="Pointer">
  <div class="cursors">
    <button class={['cur', { on: !theme.mouse.cursors }]} onclick={() => (theme.mouse.cursors = null)}>Leave mine</button>
    {#each app.content.cursors as c (c.id)}<button class={['cur', { on: theme.mouse.cursors?.builtin === c.id }]} title={c.description} aria-label={c.name} onclick={() => (theme.mouse.cursors = { builtin: c.id, fill: null, outline: null, files: {} })}><CursorFace art={c} size={34} /></button>{/each}
  </div>
  <Segment label="Trail" wide bind:value={() => theme.mouse.trail?.style ?? null, (s) => (theme.mouse.trail = s ? { style: s, colors: ['$accent', '$accent2'], length: 0.4, size: 6 } : null)} options={[{ id: null, label: 'No trail' }, { id: 'comet', label: 'Comet' }, { id: 'sparkle', label: 'Sparkle' }, { id: 'hearts', label: 'Hearts' }]} />
</Group>
<p class="hint more">Want more? Switch to Studio at the top for every setting.</p>

<style>
  .top-row { justify-content: space-between; margin-bottom: 4px; } .between { margin: 6px 0; } .between :global(.color) { flex: 1; }
  .pals { display: grid; grid-template-columns: repeat(6, 1fr); gap: 7px; }
  .pal { height: 44px; border-radius: 10px; display: flex; align-items: end; padding: 6px; gap: 2px; box-shadow: inset 0 0 0 1px var(--line-2); transition: transform .2s var(--spring); } .pal:hover { transform: scale(1.08) rotate(-2deg); } .pal i { flex: 1; height: 14px; border-radius: 4px; } .pal.on { box-shadow: 0 0 0 2px var(--panel), 0 0 0 4.5px var(--focus); }
  .papers { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; --ground: var(--panel); } .two { grid-template-columns: 1fr 1fr; }
  .cursors { display: grid; grid-template-columns: repeat(auto-fill, minmax(50px, 1fr)); gap: 6px; margin-bottom: 12px; } .cur { height: 52px; display: grid; place-items: center; text-align: center; font-size: 12px; font-weight: 600; line-height: 1.15; border-radius: 11px; background: var(--sink); } .cur:hover { background: var(--press); } .cur.on { box-shadow: inset 0 0 0 2.5px var(--focus); }
  .more { padding-top: 14px; }
</style>
