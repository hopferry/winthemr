<script lang="ts">
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import { motion } from '$lib/state/motion.svelte';
  import ColorField from '$lib/controls/ColorField.svelte';
  import Field from '$lib/controls/Field.svelte';
  import Group from '$lib/controls/Group.svelte';
  import Pick from '$lib/controls/Pick.svelte';
  import Segment from '$lib/controls/Segment.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import { LAYOUTS, places } from '$lib/render/arrange';
  import { addShortcuts, CURVE_NAMES, FEELS, FROM_NAMES, hasFeel, LAYOUT_NAMES, setFeel, SHORTCUTS, suited, surpriseFeel, WHENS } from '$lib/theme/feels';
  import Icon from '$lib/ui/Icon.svelte';
  import EffectTile from './EffectTile.svelte';

  const theme = $derived(doc.theme!), a = $derived(theme.arrange), how = $derived(a[motion.when]);
  const name = $derived(WHENS.find((w) => w.id === motion.when)!.label);
  const plays = $derived(how.effect !== 'windows' && how.effect !== 'snap');
  const TRAVEL = [['snap', 'At once'], ...Object.entries(CURVE_NAMES).filter(([k]) => k !== 'linear')] as [string, string][];
  const small = { x: 0, y: 0, w: 56, h: 36 };
  const boxes = (layout: string) => (layout === 'free' ? [{ x: 5, y: 5, w: 28, h: 18 }, { x: 22, y: 13, w: 29, h: 18 }] : places({ ...a, layout, gap: 3, margin: 3, marginWhenAlone: true }, small, layout === 'columns' || layout === 'rows' ? 3 : 4));
  const ready = $derived(SHORTCUTS.every(([, command]) => theme.hotkeys.some((h) => h.action.type === 'system' && h.action.command === command)));

  function pick(effect: string) {
    const e = motion.effects.find((e) => e.id === effect);
    a[motion.when] = e ? { ...suited(e, how.strength), from: how.from } : { ...how, effect };
    motion.show();
  }
  /** Shows the change once the slider is let go. */
  const again = () => motion.show();
</script>

<h2 class="top">Motion</h2>
<p class="hint">How the windows of all your apps open, close and stand together.</p>

<Group title="Ready-made">
  <div class="feels">{#each FEELS as f (f.name)}<button class={['feel', { on: hasFeel(theme, f) }]} aria-pressed={hasFeel(theme, f)} onclick={() => { setFeel(theme, f); motion.show('open'); }}><b>{f.name}</b><span>{f.say}</span></button>{/each}</div>
  <button class="btn" onclick={() => { surpriseFeel(theme, motion.effects); motion.show('open'); }}><Icon name="dice" size={16} />Surprise me</button>
</Group>

<Group title="Animations">
  <Segment label="When a window should" wide options={WHENS} bind:value={() => motion.when, (v) => motion.show(v)} />
  <div class="tiles">
    <button class={['plain', { on: how.effect === 'windows' }]} aria-pressed={how.effect === 'windows'} onclick={() => pick('windows')}><Icon name="window" size={22} /><span>Windows’ own</span></button>
    <button class={['plain', { on: how.effect === 'snap' }]} aria-pressed={how.effect === 'snap'} onclick={() => pick('snap')}><Icon name="bolt" size={22} /><span>At once</span></button>
    {#each motion.effects as e (e.id)}<EffectTile effect={e} {theme} on={how.effect === e.id} onpick={() => pick(e.id)} />{/each}
  </div>
  {#if plays}
    <div onchange={again}>
      <Slider label="Takes" min={0.1} max={2} step={0.05} unit="s" bind:value={how.seconds} />
      <Slider label="How wild" min={0} max={1} step={0.05} scale={100} unit="%" bind:value={how.strength} />
      <Pick label="Speeds up like" options={Object.entries(CURVE_NAMES)} bind:value={how.curve} />
      <Pick label="Comes from" options={Object.entries(FROM_NAMES)} bind:value={how.from} />
    </div>
    <button class="btn small" onclick={() => { for (const w of WHENS) a[w.id] = { ...how }; }}><Icon name="copy" size={14} />Use “{name}” for all four</button>
  {/if}
  {#if theme.windows.animations === false}<p class="hint warn">This theme turns Windows’ animations off, so these stay off too. <button class="link" onclick={() => (theme.windows.animations = true)}>Turn them on</button></p>{/if}
</Group>

<Group title="Layout">
  <div class="layouts">{#each LAYOUTS as l (l)}<button class={['plain', { on: a.layout === l }]} aria-pressed={a.layout === l} onclick={() => (a.layout = l)}>
    <svg viewBox="0 0 56 36" width="56" height="36" aria-hidden="true">{#each boxes(l) as b, i (i)}<rect x={b.x} y={b.y} width={b.w} height={b.h} rx="2.5" class={{ first: i === 0 }} />{/each}</svg><span>{LAYOUT_NAMES[l]}</span></button>{/each}</div>
  {#if a.layout !== 'free'}
    <Slider label="Between windows" min={0} max={60} unit="px" bind:value={a.gap} />
    <Slider label="Around the edge" min={0} max={120} unit="px" bind:value={a.margin} />
    <Switch label="Also around a window alone" bind:checked={a.marginWhenAlone} />
    {#if ['main', 'centre', 'spiral'].includes(a.layout)}<Slider label="Main window" min={20} max={80} unit="%" bind:value={a.mainShare} />{/if}
    {#if a.layout === 'main'}<Pick label="Main window is" options={[['left', 'Left'], ['right', 'Right'], ['top', 'On top'], ['bottom', 'At the bottom']] as [string, string][]} bind:value={a.mainSide} />{/if}
    <Pick label="New windows go" options={[['last', 'Last'], ['first', 'First']] as [string, string][]} bind:value={a.newWindows} />
    <Pick label="They move" options={TRAVEL} bind:value={a.travel} />
    {#if a.travel !== 'snap'}<Slider label="Moving takes" min={0.1} max={1.5} step={0.05} unit="s" bind:value={a.travelSeconds} />{/if}
    <Field label="Leave these alone" hint="Programs, with commas between" stack><input class="input" aria-label="Leave these alone" placeholder="spotify, calc" value={a.keepFree.join(', ')} onchange={(e) => (a.keepFree = e.currentTarget.value.split(',').map((s) => s.trim()).filter(Boolean))} /></Field>
    <p class="hint">Drag a window onto another and they swap. Resize the main one and the rest follow.</p>
  {/if}
</Group>

<Group title="Edges">
  <Pick label="Corners" options={[[null, 'Leave'], ['default', 'Windows default'], ['round', 'Round'], ['roundSmall', 'Slightly round'], ['square', 'Square']] as [string | null, string][]} bind:value={theme.windows.corners} />
  <ColorField label="Border" clearable="Leave" bind:value={theme.windows.borderColor} /><ColorField label="Border without focus" clearable="Same" bind:value={theme.windows.inactiveBorderColor} />
</Group>

<Group title="Keys">
  {#if ready}<p class="hint">The window keys are in this theme. <button class="link" onclick={() => (doc.panel = 'hotkeys')}>See them</button></p>
  {:else}<p class="hint">Walk between windows, swap them and change the layout with Ctrl+Alt and a letter.</p><button class="btn" onclick={() => { addShortcuts(theme); app.toast('Window keys added', 'good'); }}><Icon name="keyboard" size={16} />Add window keys</button>{/if}
</Group>

<style>
  .feels { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; margin-bottom: 8px; }
  .feel { display: grid; align-content: start; gap: 1px; padding: 9px 11px; border-radius: 11px; background: var(--sink); text-align: left; transition: background-color .12s, transform .25s var(--spring); } .feel span { font-size: 12px; line-height: 1.3; color: var(--ink-2); } .feel:hover { background: var(--press); transform: rotate(-.8deg) scale(1.02); }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(78px, 1fr)); gap: 6px; margin: 8px 0; } .layouts { display: grid; grid-template-columns: repeat(auto-fill, minmax(78px, 1fr)); gap: 6px; margin-bottom: 8px; }
  .plain { display: grid; justify-items: center; align-content: center; gap: 5px; min-height: 76px; padding: 6px 3px; border-radius: 11px; background: var(--sink); font-size: 11.5px; line-height: 1.2; font-weight: 600; text-align: center; min-width: 0; transition: background-color .12s; } .plain:hover { background: var(--press); }
  .on { box-shadow: inset 0 0 0 2.5px var(--focus); }
  rect { fill: var(--ink-3); } .first { fill: var(--sun); stroke: #14171a; stroke-width: 1; }
  .link { font-weight: 650; text-decoration: underline; color: var(--ink); } .warn { margin-top: 8px; }
</style>
