<script lang="ts">
  import { defaultOf, type Actor, type Grab, type Hover, type Move, type TextStyle } from '$lib/model';
  import BindField from '$lib/controls/BindField.svelte';
  import ColorField from '$lib/controls/ColorField.svelte';
  import FillField from '$lib/controls/FillField.svelte';
  import FontField from '$lib/controls/FontField.svelte';
  import Group from '$lib/controls/Group.svelte';
  import Pick from '$lib/controls/Pick.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import TextInput from '$lib/controls/TextInput.svelte';
  import AddWord from '$lib/rules/AddWord.svelte';
  import RuleList from '$lib/rules/RuleList.svelte';
  import SlotWord from '$lib/rules/SlotWord.svelte';
  import Words from '$lib/rules/Words.svelte';
  import { cast } from '$lib/rules/cast.svelte';
  import type { Said } from '$lib/rules/words';
  import Icon from '$lib/ui/Icon.svelte';
  import { measure, pickPicture } from './bring';
  import { mentions, pictureLook, ui } from './ui.svelte';

  let { actor }: { actor: Actor } = $props();
  const scene = $derived(ui.scene!), who = $derived(cast(true));
  const zones = $derived([[null, 'Anywhere'], ...scene.zones.map((z) => [z.id, z.id])] as [string | null, string][]);
  const said = (v: unknown) => v as Said;
  function drawFor(set: (zone: string) => void) { ui.tool = { kind: 'draw', open: false, then: (p) => set(ui.zone(p)) }; }
  async function swap() {
    const f = await pickPicture();
    if (!f) return;
    const { w, h } = await measure(f.ref);
    if (actor.look.type === 'sprite') actor.look.asset = f.ref; else { actor.look = pictureLook(f.ref); actor.height = Math.round((actor.width * h) / w); }
  }
  /** A picture becomes a sheet; the helper then asks how it is cut. */
  function cut() { if (actor.look.type === 'picture') actor.look = { type: 'sprite', asset: actor.look.asset, columns: 4, rows: 1, animations: {} }; ui.sheet = actor.id; }
  const words = $derived(actor.look.type === 'layers' ? actor.look.layers.find((l) => l.content.type === 'text')?.content : undefined);
  const style = $derived(words?.type === 'text' ? (words.style as TextStyle) : undefined);
  const animations = $derived(actor.look.type === 'sprite' ? Object.keys(actor.look.animations) : []);
  /** Whoever stands outside a new walking area is put into its middle. */
  function stepInto(id: string) {
    const p = scene.zones.find((z) => z.id === id)?.points ?? [];
    let inside = false;
    for (let i = 0, j = p.length - 1; i < p.length; j = i++) if ((p[i][1] > actor.y) !== (p[j][1] > actor.y) && actor.x < ((p[j][0] - p[i][0]) * (actor.y - p[i][1])) / (p[j][1] - p[i][1]) + p[i][0]) inside = !inside;
    if (inside || !p.length) return;
    actor.x = Math.round(p.reduce((n, q) => n + q[0], 0) / p.length); actor.y = Math.round(p.reduce((n, q) => n + q[1], 0) / p.length);
  }
</script>

<button type="button" class="btn flat small back" onclick={() => (ui.selected = [])}><Icon name="back" size={14} />Everyone</button>
<input class="name" aria-label="Name" maxlength="60" bind:value={actor.name} placeholder="Name" />

{#if actor.look.type === 'picture' || actor.look.type === 'sprite'}
  <div class="looks"><button type="button" class="btn small" onclick={swap}><Icon name="image" size={14} />Other picture</button><button type="button" class="btn small" onclick={cut}><Icon name="film" size={14} />{actor.look.type === 'sprite' ? 'Animations' : 'It is a sheet of pictures'}</button></div>
{:else if words?.type === 'text' && style}
  <BindField label="Words" lines={2} bind:value={words.text} />
  <FontField label="Typeface" bind:value={() => style.font, (v) => (style.font = v ?? style.font)} /><Slider label="Size" min={8} max={300} bind:value={style.size} /><FillField label="Colour" bind:fill={style.fill} />
{/if}

<Group title="What it does">
  <div class="does">
    {#each actor.moves as m, i (m)}
      <div class="one"><div><Words part="Move" value={said(m)} cast={who} />
        {#if m.type === 'path'}<button type="button" class="btn small" onclick={() => (ui.tool = { kind: 'path', actor: actor.id })}><Icon name="route" size={14} />Shape the path</button><button type="button" class="btn small" onclick={() => (ui.tool = { kind: 'draw', open: true, then: (p) => { m.points = p; ui.tool = { kind: 'path', actor: actor.id }; } })}><Icon name="pen" size={14} />Draw it</button>{/if}
        {#if m.type === 'wander'}{#if m.zone && scene.zones.some((z) => z.id === m.zone)}<button type="button" class="btn small" onclick={() => (ui.tool = { kind: 'zone', id: m.zone! })}><Icon name="area" size={14} />Shape the area</button>{:else}<button type="button" class="btn small" onclick={() => drawFor((z) => { m.zone = z; actor.zone ??= z; stepInto(z); })}><Icon name="pen" size={14} />Draw where it may walk</button>{/if}{/if}
      </div><button type="button" class="x" aria-label="It no longer does this" title="Remove" onclick={() => { actor.moves.splice(i, 1); ui.tool = null; }}><Icon name="close" size={13} /></button></div>
    {/each}
    <AddWord part="Move" cast={who} who={actor.id} label={actor.moves.length ? 'And it also…' : 'Give it something to do'} onadd={(v) => ui.give(actor, v as unknown as Move)} />
  </div>

  <Switch label="Can be picked up" bind:checked={() => actor.grab !== null, (on) => { actor.grab = on ? { ...defaultOf<Grab>('Grab'), gravity: true, zone: actor.zone } : null; if (on) scene.interactive = true; }} />
  {#if actor.grab}{const g = $derived(actor.grab)}<div class="inner">
    <p>Put it down {@render word(g, 'zone', g.zone ?? 'anywhere')}</p>
    {#if scene.zones.length === 0}<button type="button" class="btn small" onclick={() => drawFor((z) => { g.zone = z; })}><Icon name="pen" size={14} />Draw where it may land</button>{/if}
    <Switch label="Can be thrown" bind:checked={g.throw} /><Switch label="Falls to the ground" bind:checked={g.gravity} />
    {#if g.gravity}<Slider label="Bounces" min={0} max={0.95} step={0.01} scale={100} unit="%" bind:value={g.bounce} />{/if}
    <Switch label="Stays where I left it" hint="Also after a restart" bind:checked={g.remember} />
  </div>{/if}

  <Switch label="Notices the pointer" bind:checked={() => actor.hover !== null, (on) => { actor.hover = on ? defaultOf<Hover>('Hover') : null; if (on) scene.interactive = true; }} />
  {#if actor.hover}{const h = $derived(actor.hover)}<div class="inner">
    <Slider label="Grows to" min={0.8} max={1.6} step={0.01} scale={100} unit="%" bind:value={h.scale} /><Slider label="Rises by" min={0} max={80} bind:value={h.lift} />
    <ColorField label="Glow" clearable="None" bind:value={h.glow} />
    {#if animations.length}<Pick label="Plays" options={[[null, 'Nothing'], ...animations.map((a) => [a, a] as [string, string])] as [string | null, string][]} bind:value={h.animation} />{/if}
    <TextInput label="Says what it is" placeholder="A small label" max={80} bind:value={() => h.tooltip ?? '', (v) => (h.tooltip = v || null)} />
  </div>{/if}

  <Slider label="How many" min={1} max={40} bind:value={actor.count} />
</Group>

<Group title="When something happens to it">
  <RuleList rules={scene.rules} cast={who} who={actor.id} pick={(r) => mentions(r, actor.id)} first={() => [{ type: 'click', actor: actor.id }]} label="When it is clicked…" ontry={(r) => { if (ui.playing) ui.player?.run(r); else { ui.playing = true; setTimeout(() => ui.player?.run(r), 500); } }} />
</Group>

<Group title="Place" open={false}>
  {#if scene.pages.length}<Pick label="On page" options={[[null, 'Every page'], ...scene.pages.map((p) => [p, p] as [string, string])] as [string | null, string][]} bind:value={actor.page} />{/if}
  <Pick label="Belongs to" options={zones} bind:value={actor.zone} hint="Copies are spread out there" />
  <Slider label="Across" min={0} max={scene.width} bind:value={actor.x} /><Slider label="Down" min={0} max={scene.height} bind:value={actor.y} />
  <Slider label="Width" min={4} max={scene.width} bind:value={actor.width} /><Slider label="Height" min={4} max={scene.height} bind:value={actor.height} />
  <Slider label="Turn" min={-180} max={180} unit="°" bind:value={actor.rotation} /><Slider label="Strength" min={0} max={1} step={0.01} scale={100} unit="%" bind:value={actor.opacity} />
  <Switch label="Mirrored" bind:checked={actor.flip} /><Switch label="Locked while editing" bind:checked={actor.locked} />
  <Pick label="In front of others" options={[['auto', 'When it stands lower'], ['front', 'Always'], ['back', 'Never']] as [string, string][]} bind:value={() => (actor.z === null ? 'auto' : actor.z > 0 ? 'front' : 'back'), (v) => (actor.z = v === 'auto' ? null : v === 'front' ? 100000 : -1)} />
  <Slider label="Closeness" hint="Moves more with the pointer when the stage has depth" min={0} max={1} step={0.01} scale={100} unit="%" bind:value={actor.depth} />
  <TextInput label="Tags" hint="Words a reaction can use for a whole group" placeholder="bird, friend" bind:value={() => actor.tags.join(', '), (v) => (actor.tags = v.split(',').map((t) => t.trim()).filter(Boolean).slice(0, 8))} />
  <BindField label="Only there when" hint="Hidden when this is empty or 0" bind:value={() => actor.visible ?? '', (v) => (actor.visible = v || null)} />
</Group>

{#snippet word(g: Grab, key: string, label: string)}<SlotWord gap={{ as: 'zone', none: 'anywhere' }} value={g as unknown as Said} {key} cast={who} {label} />{/snippet}

<style>
  .back { margin: -4px 0 6px -8px; }
  .name { width: 100%; border: 0; padding: 2px 0 6px; margin-bottom: 8px; background: none; font: 700 25px var(--display); color: var(--ink); border-bottom: 2px solid transparent; } .name:hover { border-color: var(--line-2); } .name:focus { outline: none; border-color: var(--focus); }
  .looks { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 12px; }
  .does { display: grid; gap: 8px; margin-bottom: 10px; justify-items: start; } .one { width: 100%; display: flex; gap: 6px; padding: 8px 8px 8px 12px; border-radius: 12px; background: var(--raise); box-shadow: inset 0 0 0 1px var(--line); } .one > div { flex: 1; min-width: 0; } .one .btn { margin: 4px 6px 2px 0; }
  .x { width: 24px; height: 24px; border-radius: 7px; display: grid; place-items: center; color: var(--ink-2); flex: none; } .x:hover { background: var(--hover); color: var(--bad); }
  .inner { padding: 2px 0 8px 12px; border-left: 3px solid var(--sun); margin: 2px 0 6px 2px; } .inner p { font-weight: 550; line-height: 2; }
</style>
