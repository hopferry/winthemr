<script lang="ts">
  import { defaultOf, type Particles, type Rule } from '$lib/model';
  import AssetField from '$lib/controls/AssetField.svelte';
  import ColorField from '$lib/controls/ColorField.svelte';
  import ColorList from '$lib/controls/ColorList.svelte';
  import FillField from '$lib/controls/FillField.svelte';
  import Group from '$lib/controls/Group.svelte';
  import Maybe from '$lib/controls/Maybe.svelte';
  import Pick from '$lib/controls/Pick.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import { app } from '$lib/state/app.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { newText } from './made';
  import { ui } from './ui.svelte';
  const s = $derived(ui.scene!);
  const WEATHER = [['snow', 'Snow'], ['rain', 'Rain'], ['leaves', 'Leaves'], ['fireflies', 'Fireflies'], ['bubbles', 'Bubbles'], ['stars', 'Stars'], ['dots', 'Dust in the light']] as [string, string][];
  const COLORS: Record<string, string[]> = { snow: ['#ffffff'], rain: ['#c9d8ea99'], leaves: ['#8dbf67', '#c9b458'], fireflies: ['#ffe58a'], bubbles: ['#dff4ff'], stars: ['#ffffff'], dots: ['#fff2cf88'] };
  const weather = (style = 'snow'): Particles => ({ ...defaultOf<Particles>('Particles'), style, count: style === 'rain' ? 120 : style === 'fireflies' ? 24 : 60, size: 3, speed: 0.7, colors: COLORS[style], mouse: 'none' });

  function addPage() {
    if (!s.pages.length) { s.pages.push('Home'); }
    let n = s.pages.length + 1;
    while (s.pages.includes(`Page ${n}`)) n++;
    const name = `Page ${n}`, home = s.pages[0];
    s.pages.push(name);
    // Every page needs a way there and back, so make both.
    const go = (label: string, page: string, to: string, x: number) => {
      const a = ui.add({ ...newText(label), page, x, y: s.height - 90, name: label }, label);
      if (a) { a.hover = { ...defaultOf('Hover') as object, scale: 1.06 } as typeof a.hover; s.rules.push({ ...defaultOf<Rule>('Rule'), name: `To ${to}`, when: [{ type: 'click', actor: a.id }], run: [{ after: 0, do: { type: 'page', page: to } }] }); }
    };
    go(name, home, name, s.width - 320); go('Back', name, home, 320);
    s.interactive = true; ui.selected = []; ui.tab = 'stage'; ui.page = name;
    app.toast(`${name} is ready, with a button there and back.`, 'good');
  }
  function removePage(p: string) {
    s.pages = s.pages.filter((x) => x !== p);
    ui.remove(s.actors.filter((a) => a.page === p).map((a) => a.id));
    s.rules = s.rules.filter((r) => !JSON.stringify(r).includes(`"page":${JSON.stringify(p)}`));
    if (s.pages.length === 1) { for (const a of s.actors) a.page = null; s.pages = []; }
    ui.page = '';
  }
</script>

<Group title="Background">
  <AssetField label="Picture" clearable="No picture" bind:value={s.background} />
  {#if !s.background}<FillField label="Colour" bind:fill={s.fill} />{/if}
  <Slider label="Depth" hint="Closer things shift with the pointer" min={0} max={80} bind:value={() => s.parallax, (v) => { s.parallax = v; if (v) { s.interactive = true; if (s.actors.every((a) => a.depth === 0)) for (const a of s.actors) a.depth = Math.round((a.y / s.height) * 100) / 100; } }} />
  <Switch label="Hard pixels" hint="For pixel art" bind:checked={s.pixelated} />
</Group>

<Group title="Areas">
  <p class="hint">Where animals may walk and things may land.</p>
  <ul>{#each s.zones as z, i (z)}<li class={{ on: ui.tool?.kind === 'zone' && ui.tool.id === z.id }}><button type="button" class="btn flat small square" aria-label="Shape {z.id}" title="Shape it" onclick={() => (ui.tool = { kind: 'zone', id: z.id })}><Icon name="area" size={17} /></button><input class="input" aria-label="Name of the area" value={z.id} maxlength="40" onchange={(e) => { ui.renameZone(z.id, e.currentTarget.value); e.currentTarget.value = z.id; }} /><button type="button" class="btn flat small square" aria-label="Remove {z.id}" title="Remove" onclick={() => { ui.tool = null; s.zones.splice(i, 1); }}><Icon name="trash" size={15} /></button></li>{/each}</ul>
  <button type="button" class="btn small" onclick={() => (ui.tool = { kind: 'draw', open: false, then: (p) => ui.zone(p) })}><Icon name="pen" size={14} />Draw an area</button>
</Group>

<Group title="Pages">
  <p class="hint">Screens to switch between, like a menu.</p>
  <ul>{#each s.pages as p, i (p)}<li><input class="input" aria-label="Name of the page" value={p} maxlength="40" onchange={(e) => { ui.renamePage(p, e.currentTarget.value); e.currentTarget.value = s.pages[i] ?? ''; }} /><button type="button" class="btn small" onclick={() => (ui.page = p)}>Show</button>{#if i}<button type="button" class="btn flat small square" aria-label="Remove {p}" title="Remove the page and everything on it" onclick={() => removePage(p)}><Icon name="trash" size={15} /></button>{/if}</li>{/each}</ul>
  <button type="button" class="btn small" onclick={addPage}><Icon name="plus" size={14} />Add a page</button>
  {#if s.pages.length}<Pick label="Change with" options={[['fade', 'A fade'], ['slide', 'A slide'], ['zoom', 'A zoom'], ['none', 'Nothing']] as [string, string][]} bind:value={s.pageChange} />{/if}
</Group>

<Group title="Weather and light">
  <Maybe label="Weather" bind:value={() => s.weather, (v) => { s.weather = v; if (v) s.animated = true; }} make={() => weather()}>
    {#if s.weather}{const w = $derived(s.weather)}<Pick label="Kind" options={WEATHER} bind:value={() => w.style, (v) => (s.weather = weather(v))} />
      <Slider label="How much" min={5} max={400} bind:value={w.count} /><Slider label="Speed" min={0} max={3} step={0.05} bind:value={w.speed} /><Slider label="Size" min={0.5} max={14} step={0.5} bind:value={w.size} /><ColorList label="Colours" bind:colors={w.colors} />{/if}
  </Maybe>
  <Switch label="Follows the time of day" hint="Warm mornings, blue nights" bind:checked={() => s.light.length > 0, (on) => (s.light = on ? [{ at: '05:00', color: '#1b2a5a90' }, { at: '07:00', color: '#ffb07a30' }, { at: '09:00', color: '#ffffff00' }, { at: '18:00', color: '#ff9a5a26' }, { at: '21:00', color: '#1b2a5a80' }] : [])} />
  {#each s.light as l, i (l)}<div class="light"><input class="input" type="time" aria-label="Time" bind:value={() => l.at, (v) => { if (v) l.at = v; }} /><ColorField bare label="Light at {l.at}" bind:value={() => l.color, (v) => (l.color = v ?? '#ffffff00')} onremove={() => s.light.splice(i, 1)} /></div>{/each}
  {#if s.light.length && s.light.length < 12}<button type="button" class="btn small" onclick={() => s.light.push({ at: '12:00', color: '#ffffff00' })}><Icon name="plus" size={14} />Another time</button>{/if}
</Group>

<Group title="Numbers and words" open={false}>
  <p class="hint">Things a reaction can count or change. Show one in a text with {'{state.name}'}.</p>
  {#each Object.keys(s.state) as k (k)}<div class="light"><b class="cut">{k}</b><input class="input" aria-label="{k} at the start" value={String(s.state[k])} onchange={(e) => { const v = e.currentTarget.value; s.state[k] = v !== '' && Number.isFinite(Number(v)) ? Number(v) : v; }} /><label class="keep"><input type="checkbox" checked={s.remember.includes(k)} onchange={(e) => (s.remember = e.currentTarget.checked ? [...s.remember, k] : s.remember.filter((x) => x !== k))} />keep</label><button type="button" class="btn flat small square" aria-label="Remove {k}" onclick={() => { delete s.state[k]; s.remember = s.remember.filter((x) => x !== k); }}><Icon name="trash" size={15} /></button></div>{/each}
  <button type="button" class="btn small" onclick={() => { let n = 1; while (`count${n}` in s.state) n++; s.state[`count${n}`] = 0; }}><Icon name="plus" size={14} />Add one</button>
</Group>

<Group title="Script" open={false}><p class="hint">For anything the sentences can’t say.</p><button type="button" class="btn small" onclick={() => app.setLevel('code')}><Icon name="code" size={14} />{s.script ? 'Edit the script' : 'Write a script'}</button></Group>

<style>
  ul { display: grid; gap: 4px; margin: 8px 0; } li, .light { display: flex; align-items: center; gap: 6px; border-radius: 10px; } li .input { flex: 1; min-width: 0; } .on { box-shadow: 0 0 0 2px var(--sun); } .light { margin: 6px 0; } .light b { flex: 1; } .light .input { width: 108px; } .keep { display: flex; align-items: center; gap: 4px; font-size: 12.5px; }
  .btn + :global(.field) { margin-top: 6px; }
</style>
