<script lang="ts">
  import { clone, defaultOf, newLayer, uid, variant, type Action, type Content, type Layer } from '$lib/model';
  import ActionField from '$lib/controls/ActionField.svelte';
  import AssetField from '$lib/controls/AssetField.svelte';
  import BindField from '$lib/controls/BindField.svelte';
  import ColorField from '$lib/controls/ColorField.svelte';
  import Field from '$lib/controls/Field.svelte';
  import FillField from '$lib/controls/FillField.svelte';
  import Group from '$lib/controls/Group.svelte';
  import LaunchList from '$lib/controls/LaunchList.svelte';
  import Maybe from '$lib/controls/Maybe.svelte';
  import Pick from '$lib/controls/Pick.svelte';
  import Popover from '$lib/controls/Popover.svelte';
  import Segment from '$lib/controls/Segment.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import StrokeField from '$lib/controls/StrokeField.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import TextInput from '$lib/controls/TextInput.svelte';
  import TextStyleField from '$lib/controls/TextStyleField.svelte';
  import { GLYPHS } from '$lib/render/glyphs';
  import { render } from '$lib/render/bindings';
  import { app, sample } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import type { IconName } from '$lib/ui/icons';
  import PropsField from './PropsField.svelte';

  const w = $derived(doc.open_!), l = $derived(doc.layer);
  let tab = $state<'layers' | 'options' | 'script'>('layers');
  const KINDS: { type: Content['type']; label: string; icon: IconName; first: object; w?: number; h?: number }[] = [
    { type: 'text', label: 'Text', icon: 'text', first: { text: 'Hello' }, w: 200, h: 40 }, { type: 'shape', label: 'Shape', icon: 'shape', first: { shape: 'rect', fill: { type: 'solid', color: '$accent' }, radius: 16 } }, { type: 'image', label: 'Picture', icon: 'image', first: { asset: '', radius: 12 } }, { type: 'icon', label: 'Icon', icon: 'star', first: { glyph: 'EB52', color: '$accent' }, w: 40, h: 40 },
    { type: 'gauge', label: 'Gauge', icon: 'ring', first: { value: '{cpu.percent}', style: 'ring', fill: { type: 'solid', color: '$accent' } } }, { type: 'graph', label: 'Graph', icon: 'graph', first: { value: '{cpu.percent}', style: 'area', fill: { type: 'solid', color: '$accent' } }, w: 200, h: 70 }, { type: 'analogClock', label: 'Clock', icon: 'clock', first: { ticks: true }, w: 140, h: 140 }, { type: 'visualizer', label: 'Music', icon: 'bars', first: { style: 'bars', bars: 24, fill: { type: 'linear', stops: ['$accent', '$accent2'], angle: 0 } }, w: 200, h: 80 },
    { type: 'calendar', label: 'Calendar', icon: 'calendar', first: { style: { ...defaultOf<object>('TextStyle'), size: 13 } }, w: 220, h: 190 }, { type: 'note', label: 'Note', icon: 'note', first: { placeholder: 'Write something…' }, w: 200, h: 100 }, { type: 'launcher', label: 'Shortcuts', icon: 'rocket', first: { items: [{ name: 'Files', icon: 'builtin:icon/files', action: { type: 'open', target: 'explorer.exe' } }, { name: 'Web', icon: 'builtin:icon/browser', action: { type: 'open', target: 'https://example.org' } }] }, w: 120, h: 60 }, { type: 'pet', label: 'Pet', icon: 'paw', first: { kind: 'cat' }, w: 200, h: 90 },
  ];
  const kindOf = (x: Layer) => KINDS.find((k) => k.type === x.content.type)!;
  const nameOf = (x: Layer) => (x.content.type === 'text' ? render(x.content.text, sample.at(20, w.props)).trim() || x.content.text || 'Text' : kindOf(x).label);
  let adding = $state(false), glyphs = $state(false);
  function add(k: (typeof KINDS)[number]) {
    const width = k.w ?? 100, height = k.h ?? 100;
    w.layers.push(newLayer(variant<Content>('Content', k.type, k.first), { width, height, x: Math.round((w.width - width) / 2), y: Math.round((w.height - height) / 2) }));
    doc.layers = [w.layers.at(-1)!.id]; adding = false;
  }
  function copy() { const c = doc.layers.map((id) => { const x = clone(w.layers.find((y) => y.id === id)!); x.id = uid('layer'); x.x += 10; x.y += 10; return x; }); w.layers.push(...c); doc.layers = c.map((x) => x.id); }
  const remove = () => { w.layers = w.layers.filter((x) => !doc.layers.includes(x.id)); doc.layers = []; };
  const MOVES = [['float', 'Float'], ['pulse', 'Pulse'], ['spin', 'Spin'], ['sway', 'Sway'], ['fade', 'Fade'], ['bounce', 'Bounce'], ['hue', 'Change colour']] as [string, string][];
  // How far each kind of movement goes; the numbers mean different things.
  const AMOUNT: Record<string, [string, number, number, number, number, string, number]> = { float: ['Distance', 0, 60, 1, 6, 'px', 1], bounce: ['Height', 0, 80, 1, 10, 'px', 1], pulse: ['Growth', 0, 0.5, 0.01, 0.06, '%', 100], sway: ['Swing', 0, 45, 1, 4, '°', 1], fade: ['Depth', 0, 1, 0.01, 0.6, '%', 100] };
  const ASKS = [['network', 'Go online'], ['media', 'Control music'], ['launch', 'Open apps and links'], ['clipboard', 'Read the clipboard']];
</script>

{#snippet plus()}<span class="btn main small"><Icon name="plus" size={15} />Add</span>{/snippet}
{#snippet glyph()}<span class="btn small">Choose</span>{/snippet}

<button class="btn flat small back" onclick={() => doc.leave()}><Icon name="back" size={15} />Done</button>
<h2 class="top cut">{w.name}</h2>
<Segment label="Part" wide bind:value={tab} options={[{ id: 'layers', label: 'Layers' }, { id: 'options', label: 'Options' }, { id: 'script', label: 'Script' }]} />

{#if tab === 'layers'}
  <div class="row head"><h3 class="grow">Layers</h3>
    {#if doc.layers.length}<button class="btn flat small square" title="Up" aria-label="Move layer up" onclick={() => doc.stackLayers('up')}><Icon name="up" size={15} /></button><button class="btn flat small square" title="Down" aria-label="Move layer down" onclick={() => doc.stackLayers('down')}><Icon name="down" size={15} /></button><button class="btn flat small square" title="Duplicate" aria-label="Duplicate layer" onclick={copy}><Icon name="copy" size={15} /></button><button class="btn flat small square" title="Delete" aria-label="Delete layer" onclick={remove}><Icon name="trash" size={15} /></button>{/if}
    <Popover button={plus} label="Add a layer" width={286} bind:open={adding}><div class="kinds">{#each KINDS as k (k.type)}<button onclick={() => add(k)}><Icon name={k.icon} size={22} />{k.label}</button>{/each}</div></Popover>
  </div>
  <ul class="list">{#each [...w.layers].reverse() as x (x.id)}<li><button class={{ on: doc.layers.includes(x.id) }} aria-pressed={doc.layers.includes(x.id)} onclick={(e) => (doc.layers = e.ctrlKey || e.shiftKey ? (doc.layers.includes(x.id) ? doc.layers.filter((i) => i !== x.id) : [...doc.layers, x.id]) : [x.id])}><Icon name={kindOf(x).icon} size={16} /><span class="cut">{nameOf(x)}</span></button></li>{:else}<li class="hint">Empty. Add a first layer.</li>{/each}</ul>

  {#if l}
    {#key l.id}
    <Group title={kindOf(l).label}>{@render content(l.content)}</Group>
    <Group title="Place" open={false}>
      <div class="xy">{#each [['x', 'Across'], ['y', 'Down'], ['width', 'Width'], ['height', 'Height']] as [k, label] (k)}<label>{label}<input class="input" type="number" bind:value={() => l[k as 'x'], (v) => { if (Number.isFinite(v)) l[k as 'x'] = v; }} /></label>{/each}</div>
      <Slider label="Turn" min={-180} max={180} unit="°" bind:value={l.rotation} /><Slider label="Strength" min={0} max={1} step={0.01} scale={100} unit="%" bind:value={l.opacity} />
      <Maybe label="Only show sometimes" bind:value={l.visible} make={() => '{media.present}'}><BindField label="Show when" hint="Hides on empty, 0 or false" bind:value={() => l.visible ?? '', (v) => (l.visible = v)} /></Maybe>
    </Group>
    <Group title="Effects" open={!!(l.shadow || l.animation)}>
      <Maybe label="Shadow" bind:value={l.shadow} make={() => ({ color: '#00000080', blur: 16, x: 0, y: 6 })}>{#if l.shadow}<ColorField label="Colour" bind:value={() => l.shadow!.color, (v) => (l.shadow!.color = v ?? '#00000080')} /><Slider label="Softness" min={0} max={80} bind:value={l.shadow.blur} /><Slider label="Across" min={-40} max={40} bind:value={l.shadow.x} /><Slider label="Down" min={-40} max={40} bind:value={l.shadow.y} />{/if}</Maybe>
      <Maybe label="Movement" bind:value={l.animation} make={() => ({ kind: 'float', seconds: 3, amount: 6, when: 'always' })}>{#if l.animation}<Pick label="Kind" options={MOVES} bind:value={() => l.animation!.kind, (v) => { l.animation!.kind = v; l.animation!.amount = AMOUNT[v]?.[4] ?? 0; }} /><Slider label="One round takes" min={0.2} max={30} step={0.1} unit="s" bind:value={l.animation.seconds} />{#if AMOUNT[l.animation.kind]}<Slider label={AMOUNT[l.animation.kind][0]} min={AMOUNT[l.animation.kind][1]} max={AMOUNT[l.animation.kind][2]} step={AMOUNT[l.animation.kind][3]} unit={AMOUNT[l.animation.kind][5]} scale={AMOUNT[l.animation.kind][6]} bind:value={l.animation.amount} />{/if}<Field label="When"><Segment label="When" bind:value={l.animation.when} options={[{ id: 'always', label: 'Always' }, { id: 'hover', label: 'Under the pointer' }]} /></Field>{/if}</Maybe>
    </Group>
    <Group title="Click" open={l.onClick !== null}><ActionField bind:action={() => l.onClick ?? { type: 'none' }, (a: Action) => (l.onClick = a.type === 'none' ? null : a)} /></Group>
    {/key}
  {:else if doc.layers.length > 1}<p class="hint">{doc.layers.length} layers picked.</p>{/if}
{:else if tab === 'options'}
  <Group title="Widget"><TextInput label="Name" bind:value={w.name} max={60} /><div class="xy"><label>Width<input class="input" type="number" min="8" bind:value={w.width} /></label><label>Height<input class="input" type="number" min="8" bind:value={w.height} /></label></div></Group>
  <Group title="Options people can change"><PropsField widget={w} editable /></Group>
{:else}
  <Group title="Script">
    <p class="hint">A small Rhai script can work out values and react to clicks. It runs in a locked box.</p>
    <button class="btn wide" onclick={() => { w.script ??= '// Runs once a second.\nfn tick() {\n}\n'; app.setLevel('code'); }}><Icon name="code" size={16} />{w.script ? 'Edit the script' : 'Write a script'}</button>{#if w.script !== null}<button class="btn flat bad wide" onclick={() => { w.script = null; w.permissions = []; }}>Remove the script</button>{/if}
  </Group>
  <Group title="What it may do"><p class="hint">People see this list before they add your theme.</p>{#each ASKS as [id, label] (id)}<Switch {label} bind:checked={() => w.permissions.includes(id), (on) => (w.permissions = on ? [...w.permissions, id] : w.permissions.filter((p) => p !== id))} />{/each}</Group>
{/if}

{#snippet content(c: Content)}
  {#if c.type === 'text'}<BindField label="Says" lines={2} bind:value={c.text} /><TextStyleField bind:style={c.style} />
  {:else if c.type === 'shape'}<Pick label="Shape" options={[['rect', 'Box'], ['pill', 'Pill'], ['ellipse', 'Circle'], ['line', 'Line']] as [string, string][]} bind:value={c.shape} /><FillField bind:fill={c.fill} />{#if c.shape === 'rect'}<Slider label="Round corners" min={0} max={120} bind:value={c.radius} />{/if}<StrokeField bind:stroke={c.stroke} />
  {:else if c.type === 'image'}<AssetField label="Picture" bind:value={() => c.asset, (v) => (c.asset = v ?? '')} /><Switch label="Album art of the song" bind:checked={() => c.asset.includes('{media.art'), (on) => (c.asset = on ? '{media.art|builtin:image/widget/sleeve}' : 'builtin:image/widget/sleeve')} /><Pick label="Fit" options={[['cover', 'Fill'], ['contain', 'Show all'], ['stretch', 'Stretch'], ['center', 'Real size'], ['tile', 'Tiles']] as [typeof c.fit, string][]} bind:value={c.fit} /><Slider label="Round corners" min={0} max={120} bind:value={c.radius} /><ColorField label="Tint" clearable="No tint" bind:value={c.tint} />
  {:else if c.type === 'icon'}
    <Field label="Icon"><Popover button={glyph} label="Choose an icon" width={300} bind:open={glyphs}><div class="glyphs">{#each GLYPHS as [hex, icon, name] (hex)}<button class={{ on: c.glyph === hex }} title={name} aria-label={name} onclick={() => { c.glyph = hex; glyphs = false; }}><Icon name={icon} size={20} /></button>{/each}</div></Popover></Field>
    <BindField label="Code" hint="Any Segoe Fluent Icons code works" bind:value={c.glyph} /><ColorField label="Colour" clearable="Text colour" bind:value={c.color} />
  {:else if c.type === 'gauge'}<BindField label="Follows" only={['Number']} bind:value={c.value} /><Pick label="Style" options={[['ring', 'Ring'], ['arc', 'Arc'], ['bar', 'Bar'], ['segments', 'Blocks']] as [string, string][]} bind:value={() => c.style || 'ring', (v) => (c.style = v)} /><FillField bind:fill={c.fill} glass={false} none={false} /><ColorField label="Empty part" clearable="Automatic" bind:value={c.track} />{#if c.style !== 'bar'}<Slider label="Thickness" min={1} max={40} bind:value={c.thickness} />{/if}
  {:else if c.type === 'graph'}<BindField label="Follows" only={['Number']} bind:value={c.value} /><Pick label="Style" options={[['line', 'Line'], ['area', 'Filled'], ['bars', 'Bars']] as [string, string][]} bind:value={() => c.style || 'line', (v) => (c.style = v)} /><FillField bind:fill={c.fill} glass={false} none={false} /><Slider label="Seconds shown" min={10} max={240} bind:value={c.samples} />
  {:else if c.type === 'analogClock'}<FillField label="Face" bind:fill={c.face} /><ColorField label="Hands" clearable="Text colour" bind:value={c.hands} /><ColorField label="Seconds" clearable="Main colour" bind:value={c.seconds} /><Switch label="Marks" bind:checked={c.ticks} />
  {:else if c.type === 'visualizer'}<Pick label="Style" options={[['bars', 'Bars'], ['wave', 'Wave'], ['ring', 'Ring'], ['dots', 'Dots']] as [string, string][]} bind:value={() => c.style || 'bars', (v) => (c.style = v)} /><Slider label="How many" min={4} max={128} bind:value={c.bars} /><FillField bind:fill={c.fill} glass={false} none={false} />
  {:else if c.type === 'calendar'}<ColorField label="Today" clearable="Main colour" bind:value={c.today} /><TextStyleField bind:style={c.style} />
  {:else if c.type === 'note'}<TextInput label="Hint while empty" bind:value={c.placeholder} /><TextStyleField bind:style={c.style} />
  {:else if c.type === 'launcher'}<LaunchList bind:items={c.items} /><Slider label="Icon size" min={16} max={128} bind:value={c.iconSize} /><Slider label="Columns" hint={c.columns === 0 ? 'As many as fit' : ''} min={0} max={12} bind:value={c.columns} />
  {:else if c.type === 'sprite'}<AssetField label="Sheet" bind:value={() => c.asset, (v) => (c.asset = v ?? '')} /><Slider label="Pictures across" min={1} max={32} bind:value={c.columns} /><Slider label="Pictures down" min={1} max={32} bind:value={c.rows} /><Slider label="Speed" min={0} max={4} step={0.1} bind:value={c.speed} />
  {:else}<Pick label="Who" options={[['cat', 'Cat'], ['fox', 'Fox'], ['duck', 'Duck'], ['ghost', 'Ghost'], ['slime', 'Slime']] as [string, string][]} bind:value={c.kind} /><Slider label="Energy" min={0} max={4} step={0.1} bind:value={c.speed} />{/if}
{/snippet}

<style>
  .back { margin: -6px 0 8px -8px; } .head { margin-top: 14px; gap: 2px; } h3 { font-size: 14px; } .wide { width: 100%; margin-top: 8px; }
  .list { margin: 6px -8px 10px; max-height: 210px; overflow: auto; } .list button { display: flex; align-items: center; gap: 9px; width: 100%; min-height: 32px; padding: 0 8px; border-radius: 8px; font-weight: 550; } .list button:hover { background: var(--hover); } .list .on, .list .on:hover { background: var(--sun); color: var(--on-sun); } .list .hint { padding: 6px 8px; }
  .kinds { display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px; } .kinds button { display: grid; justify-items: center; gap: 6px; padding: 11px 4px 9px; border-radius: 11px; font-weight: 600; font-size: 12.5px; } .kinds button:hover { background: var(--sun); color: var(--on-sun); }
  .glyphs { display: grid; grid-template-columns: repeat(7, 1fr); gap: 2px; } .glyphs button { display: grid; place-items: center; aspect-ratio: 1; border-radius: 8px; } .glyphs button:hover { background: var(--hover); } .glyphs .on { background: var(--sun); color: var(--on-sun); }
  .xy { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin: 6px 0 8px; } .xy label { font-size: 12.5px; font-weight: 550; } .xy input { margin-top: 3px; }
</style>
