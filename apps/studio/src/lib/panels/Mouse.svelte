<script lang="ts">
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import AssetField from '$lib/controls/AssetField.svelte';
  import ColorField from '$lib/controls/ColorField.svelte';
  import ColorList from '$lib/controls/ColorList.svelte';
  import Group from '$lib/controls/Group.svelte';
  import Maybe from '$lib/controls/Maybe.svelte';
  import Pick from '$lib/controls/Pick.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import Tri from '$lib/controls/Tri.svelte';
  import { inksOf, ROLES } from '$lib/render/cursors';
  import CursorFace from './CursorFace.svelte';
  const theme = $derived(doc.theme!), m = $derived(theme.mouse);
  const TRAILS = [['line', 'Line'], ['comet', 'Comet'], ['rainbow', 'Rainbow'], ['dots', 'Dots'], ['sparkle', 'Sparkle'], ['bubbles', 'Bubbles'], ['snow', 'Snow'], ['hearts', 'Hearts']] as [string, string][];
  const CLICKS = [['ripple', 'Ripple'], ['ring', 'Ring'], ['burst', 'Burst'], ['spark', 'Sparks'], ['confetti', 'Confetti']] as [string, string][];
  const inks = $derived(inksOf(theme, m.cursors));
</script>

<h2 class="top">Mouse</h2>
<p class="hint">Try everything on the playground.</p>
<Group title="Pointer">
  <div class="sets">
    <button class={['set', { on: !m.cursors }]} onclick={() => (m.cursors = null)}>Leave mine</button>
    {#each app.content.cursors as c (c.id)}<button class={['set', { on: m.cursors?.builtin === c.id }]} title={c.description} onclick={() => (m.cursors = { builtin: c.id, fill: m.cursors?.fill ?? null, outline: m.cursors?.outline ?? null, files: m.cursors?.files ?? {} })}><CursorFace art={c} size={32} {inks} /><span class="cut">{c.name}</span></button>{/each}
  </div>
  {#if m.cursors}<ColorField label="Inside" clearable="As drawn" bind:value={m.cursors.fill} /><ColorField label="Edge" clearable="As drawn" bind:value={m.cursors.outline} />{/if}
  <Maybe label="Set the size" bind:value={m.size} make={() => 48}><Slider label="Size" min={32} max={160} step={8} bind:value={() => m.size ?? 32, (v) => (m.size = v)} /></Maybe>
</Group>
<Group title="Trail"><Maybe label="Leave a trail" bind:value={m.trail} make={() => ({ style: 'comet', colors: ['$accent', '$accent2'], length: 0.4, size: 6 })}>
  {#if m.trail}<Pick label="Style" options={TRAILS} bind:value={m.trail.style} /><ColorList label="Colours" bind:colors={m.trail.colors} /><Slider label="Lasts" min={0.1} max={2} step={0.05} unit="s" bind:value={m.trail.length} /><Slider label="Size" min={1} max={30} bind:value={m.trail.size} />{/if}
</Maybe></Group>
<Group title="Clicks"><Maybe label="Click effect" bind:value={m.click} make={() => ({ style: 'ripple', colors: ['$accent'], size: 48 })}>
  {#if m.click}<Pick label="Style" options={CLICKS} bind:value={m.click.style} /><ColorList label="Colours" bind:colors={m.click.colors} /><Slider label="Size" min={12} max={200} bind:value={m.click.size} />{/if}
</Maybe></Group>
<Group title="How it moves" open={false}>
  <Maybe label="Set pointer speed" bind:value={m.speed} make={() => 10}><Slider label="Speed" min={1} max={20} bind:value={() => m.speed ?? 10, (v) => (m.speed = v)} /></Maybe>
  <Tri label="Faster when you hurry" bind:value={m.acceleration} />
  <Maybe label="Set scrolling" bind:value={m.scrollLines} make={() => 3}><Slider label="Lines per notch" min={1} max={20} bind:value={() => m.scrollLines ?? 3, (v) => (m.scrollLines = v)} /></Maybe>
  <Maybe label="Set double-click time" bind:value={m.doubleClickMs} make={() => 500}><Slider label="Time" min={200} max={900} step={10} unit="ms" bind:value={() => m.doubleClickMs ?? 500, (v) => (m.doubleClickMs = v)} /></Maybe>
  <Tri label="Swap the buttons" yes="Swap" no="Normal" bind:value={m.swapButtons} />
</Group>
{#if m.cursors}<Group title="Your own files" open={false}>{#each ROLES as [role, name] (role)}<AssetField label={name} kind="cursor" clearable="From the set" bind:value={() => m.cursors?.files[role] ?? null, (v) => { if (!m.cursors) return; if (v) m.cursors.files[role] = v; else delete m.cursors.files[role]; }} />{/each}</Group>{/if}

<style>
  .sets { display: grid; grid-template-columns: repeat(auto-fill, minmax(70px, 1fr)); gap: 6px; margin-bottom: 8px; } .set { display: grid; justify-items: center; align-content: center; gap: 5px; height: 72px; padding: 4px; border-radius: 11px; background: var(--sink); font-size: 11.5px; font-weight: 600; text-align: center; min-width: 0; transition: background-color .12s; } .set span { max-width: 100%; }
  .set:hover { background: var(--press); } .set:hover :global(canvas) { transform: scale(1.18) rotate(-6deg); } .set :global(canvas) { transition: transform .25s var(--spring); } .set.on { box-shadow: inset 0 0 0 2.5px var(--focus); }
</style>
