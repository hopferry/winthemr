<script lang="ts">
  import { newLayer, newWidget, type Anchor } from '$lib/model';
  import Field from '$lib/controls/Field.svelte';
  import Group from '$lib/controls/Group.svelte';
  import Segment from '$lib/controls/Segment.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import TextInput from '$lib/controls/TextInput.svelte';
  import { ANCHORS, reanchor } from '$lib/render/place';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import AddWidgets from './AddWidgets.svelte';
  import PropsField from './PropsField.svelte';
  const theme = $derived(doc.theme!), w = $derived(doc.one), here = $derived(theme.widgets.filter((x) => x.monitor === doc.monitor));
  const WORDS: Record<Anchor, string> = { topLeft: 'Top left', top: 'Top', topRight: 'Top right', left: 'Left', center: 'Middle', right: 'Right', bottomLeft: 'Bottom left', bottom: 'Bottom', bottomRight: 'Bottom right' };
  function blank() { doc.add(newWidget({ name: 'New widget', x: 120, y: 120, layers: [newLayer({ type: 'shape', shape: 'rect', fill: { type: 'glass', blur: 24, tint: '$surface' }, stroke: null, radius: 24 }, { width: 240, height: 120 })] })); doc.enter(doc.selected[0]); }
</script>

{#if w}
  <button class="btn flat small back" onclick={() => (doc.selected = [])}><Icon name="back" size={15} />All widgets</button>
  <h2 class="top cut">{w.name}</h2>
  <button class="btn main wide" onclick={() => doc.enter(w.id)}><Icon name="shape" size={17} />Open its layers</button>
  {#if Object.keys(w.props).length}<Group title="Options"><PropsField widget={w} /></Group>{/if}
  <Group title="Size and place">
    <Slider label="Scale" min={0.3} max={3} step={0.05} scale={100} unit="%" bind:value={w.scale} /><Slider label="Turn" min={-180} max={180} unit="°" bind:value={w.rotation} /><Slider label="Strength" min={0.05} max={1} step={0.01} scale={100} unit="%" bind:value={w.opacity} />
    <div class="xy">{#each [['x', 'Across'], ['y', 'Down'], ['width', 'Width'], ['height', 'Height']] as [k, label] (k)}<label>{label}<input class="input" type="number" step="1" min={k.length > 1 ? 1 : undefined} bind:value={() => w[k as 'x'], (v) => { if (Number.isFinite(v)) w[k as 'x'] = v; }} /></label>{/each}</div>
    <Field label="Holds on to" hint={WORDS[w.anchor]}><div class="anchors" role="radiogroup" aria-label="Holds on to">{#each ANCHORS as a (a)}<button role="radio" aria-checked={w.anchor === a} aria-label={WORDS[a]} title={WORDS[a]} onclick={() => reanchor(w, doc.screen, a)}></button>{/each}</div></Field>
  </Group>
  <Group title="Behaviour">
    <TextInput label="Name" bind:value={w.name} max={60} />
    <Field label="Sits"><Segment label="Sits" bind:value={w.layer} options={[{ id: 'desktop', label: 'Desktop' }, { id: 'normal', label: 'Between' }, { id: 'top', label: 'On top' }]} /></Field>
    <Switch label="Locked" hint="Can’t be dragged by accident." bind:checked={w.locked} /><Switch label="Clicks go through" bind:checked={w.clickThrough} />
  </Group>
{:else}
  <h2 class="top">Widgets</h2>
  {#if doc.selected.length > 1}<p class="hint many">{doc.selected.length} widgets picked. Drag any one to move them together.</p>{/if}
  <Group title="On this screen">
    {#if here.length && app.engine !== 'missing'}<button class="btn wide" aria-pressed={app.arranging} onclick={() => app.arrange(!app.arranging)}><Icon name={app.arranging ? 'check' : 'monitor'} size={16} />{app.arranging ? 'Done arranging' : 'Arrange on my desktop'}</button>{/if}
    <ul>{#each [...here].reverse() as x (x.id)}<li class={{ on: doc.selected.includes(x.id) }}><button class="name" onclick={() => (doc.selected = [x.id])}><Icon name={x.locked ? 'lock' : 'widgets'} size={16} /><span class="cut">{x.name}</span></button><button class="btn flat small square" aria-label="Open the layers of {x.name}" title="Open its layers" onclick={() => doc.enter(x.id)}><Icon name="shape" size={15} /></button><button class="btn flat small square" aria-label="Delete {x.name}" title="Delete" onclick={() => { doc.selected = [x.id]; doc.removeSelected(); }}><Icon name="trash" size={15} /></button></li>{:else}<li class="hint none">Nothing yet. Add one below.</li>{/each}</ul>
  </Group>
  <Group title="Add one"><button class="btn wide" onclick={blank}><Icon name="plus" size={16} />Build from nothing</button><AddWidgets /></Group>
{/if}

<style>
  .back { margin: -6px 0 8px -8px; } .wide { width: 100%; margin-bottom: 12px; } .many { margin-bottom: 8px; }
  li { display: flex; align-items: center; border-radius: 9px; margin-inline: -8px; } li:hover { background: var(--hover); } li.on { background: var(--press); } li.none, li.none:hover { padding: 4px 8px; background: none; } .name { flex: 1; min-width: 0; display: flex; align-items: center; gap: 9px; min-height: 34px; padding: 0 8px; border-radius: 9px; font-weight: 600; }
  .xy { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin: 8px 0; } .xy label { font-size: 12.5px; font-weight: 550; } .xy input { margin-top: 3px; }
  .anchors { display: grid; grid-template-columns: repeat(3, 22px); gap: 3px; padding: 5px; border-radius: 9px; background: var(--sink); } .anchors button { height: 16px; border-radius: 4px; background: var(--line-2); } .anchors button:hover { background: var(--ink-3); } .anchors [aria-checked='true'] { background: var(--sun); box-shadow: 0 0 0 1.5px #14171a; }
</style>
