<script lang="ts">
  import { backend } from '$lib/backend';
  import { newSlot, slotFor, variant, type Fit, type Theme, type Wallpaper } from '$lib/model';
  import AssetField from '$lib/controls/AssetField.svelte';
  import ColorField from '$lib/controls/ColorField.svelte';
  import ColorList from '$lib/controls/ColorList.svelte';
  import Group from '$lib/controls/Group.svelte';
  import Pick from '$lib/controls/Pick.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import Thumb from '$lib/controls/Thumb.svelte';
  import { assets } from '$lib/render/images';
  import { shaderParams } from '$lib/render/shader';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import SideChoice from './SideChoice.svelte';

  const theme = $derived(doc.theme!), w = $derived(doc.wallpaper);
  const KINDS: [Wallpaper['type'], string][] = [['shader', 'Moving light'], ['particles', 'Particles'], ['gradient', 'Gradient'], ['color', 'One colour'], ['image', 'Picture'], ['slideshow', 'Slideshow'], ['video', 'Video'], ['scene', 'Scene with actors']];
  const FITS: [Fit, string][] = [['cover', 'Fill the screen'], ['contain', 'Show all of it'], ['stretch', 'Stretch'], ['center', 'Real size'], ['tile', 'Tiles']];
  const STYLES = [['dots', 'Dots'], ['network', 'Network'], ['stars', 'Stars'], ['fireflies', 'Fireflies'], ['snow', 'Snow'], ['rain', 'Rain'], ['bubbles', 'Bubbles'], ['leaves', 'Leaves'], ['matrix', 'Falling letters']] as [string, string][];
  let version = $state(0);
  $effect(() => assets.onReady(() => version++));
  const source = $derived.by(() => { void version; return w.type === 'shader' ? assets.text(w.asset, theme.meta.id) : null; });
  const params = $derived(source ? shaderParams(source) : []);
  const firstImage = $derived(app.content.images[0] ? `builtin:image/${app.content.images[0]}` : '');
  function change(type: Wallpaper['type']) {
    const first = { color: { color: '$bg' }, gradient: { stops: ['$bg', '$accent', '$accent2'], angle: 160 }, image: { asset: firstImage }, video: { asset: '', muted: true }, shader: { asset: `builtin:shader/${app.content.shaders[0]?.id ?? 'aurora'}` }, particles: {}, slideshow: { assets: firstImage ? [firstImage] : [] }, scene: {} }[type];
    doc.setWallpaper(variant<Wallpaper>('Wallpaper', type, first));
  }
  const own = $derived(theme.wallpapers.some((s) => s.monitor === doc.monitor));
  const show = { widgets: false, taskbar: false, dock: false };
  const preview = (x: Wallpaper): Theme => ({ ...doc.plain(), widgets: [], wallpapers: [newSlot(x)] });
  async function addSlide() { try { const ref = await backend.pickAsset(theme.meta.id, 'image'); if (ref && w.type === 'slideshow') w.assets.push(ref); } catch (e) { app.toast(String(e), 'bad'); } }
  const nice = (s: string) => { const t = s.replace(/([a-z])([A-Z])/g, '$1 $2').replace(/[_-]/g, ' ').toLowerCase(); return t[0].toUpperCase() + t.slice(1); };
</script>

<h2 class="top">Wallpaper</h2>
<SideChoice />
{#if doc.monitor > 0 || own}<Switch label="Only on screen {doc.monitor + 1}" bind:checked={() => own, (on) => { if (on) theme.wallpapers.push({ ...JSON.parse(JSON.stringify(slotFor(theme, doc.monitor))), monitor: doc.monitor }); else theme.wallpapers = theme.wallpapers.filter((s) => s.monitor !== doc.monitor); }} />{/if}
<Pick label="Kind" options={KINDS} bind:value={() => w.type, change} />

<Group title="Settings">
  {#if w.type === 'shader'}
    <Pick label="Scene" options={[...app.content.shaders.map((s) => [`builtin:shader/${s.id}`, nice(s.id)] as [string, string]), ...(w.asset.startsWith('builtin:') ? [] : [[w.asset, nice(w.asset.split('/').pop()!)] as [string, string]])]} bind:value={() => w.asset, (v) => { w.asset = v; w.params = {}; }} />
    {#each params as p (p.name)}<Slider label={nice(p.name)} min={p.min} max={p.max} step={(p.max - p.min) / 100} bind:value={() => w.params[p.name] ?? p.default, (v) => (w.params[p.name] = Math.round(v * 1000) / 1000)} />{/each}
    <ColorList label="Colours" min={0} max={4} bind:colors={w.colors} />
    {#if !w.colors.length}<p class="hint">Follows the theme’s colours.</p>{/if}
    <AssetField label="Your own shader" kind="shader" bind:value={() => (w.asset.startsWith('builtin:') ? null : w.asset), (v) => { if (v) { w.asset = v; w.params = {}; } }} hint="A .hlsl file" />
  {:else if w.type === 'particles'}
    <Pick label="Style" options={STYLES} bind:value={w.style} />
    <Slider label="How many" min={5} max={600} bind:value={w.count} /><Slider label="Speed" min={0} max={4} step={0.05} bind:value={w.speed} /><Slider label="Size" min={0.5} max={20} step={0.5} bind:value={w.size} />
    <ColorList label="Colours" bind:colors={w.colors} /><ColorList label="Behind" max={4} bind:colors={w.background} />
    <Pick label="Around the pointer" options={[['none', 'Nothing'], ['repel', 'Move away'], ['attract', 'Come closer'], ['link', 'Connect']] as [string, string][]} bind:value={w.mouse} />
    <Slider label="Dance to music" min={0} max={1} step={0.01} scale={100} unit="%" bind:value={w.audio} />
  {:else if w.type === 'gradient'}
    <ColorList label="Colours" min={2} bind:colors={w.stops} /><Slider label="Angle" min={0} max={360} unit="°" bind:value={w.angle} /><Switch label="Slowly moving" bind:checked={w.animate} />
  {:else if w.type === 'color'}<ColorField label="Colour" bind:value={() => w.color, (v) => (w.color = v ?? '$bg')} />
  {:else if w.type === 'image'}
    <AssetField label="Picture" bind:value={() => w.asset, (v) => (w.asset = v ?? '')} /><Pick label="Fit" options={FITS} bind:value={w.fit} />
    <Slider label="Blur" min={0} max={60} bind:value={w.blur} /><Slider label="Dim" min={0} max={1} step={0.01} scale={100} unit="%" bind:value={w.dim} /><Slider label="Depth" hint="Moves a little with the pointer" min={0} max={1} step={0.01} scale={100} unit="%" bind:value={w.parallax} />
  {:else if w.type === 'video'}
    <AssetField label="Video" kind="video" bind:value={() => w.asset || null, (v) => (w.asset = v ?? '')} /><Pick label="Fit" options={FITS} bind:value={w.fit} /><Slider label="Speed" min={0.25} max={2} step={0.05} unit="×" bind:value={w.speed} /><Switch label="No sound" bind:checked={w.muted} />
  {:else if w.type === 'scene'}
    <button class="btn main" onclick={() => (doc.panel = 'scene')}><Icon name="scene" size={16} />Open the scene editor</button>
  {:else}
    <ul class="slides">{#each w.assets as ref, i (i)}<li><img src={backend.assetUrl(ref, theme.meta.id)} alt="Slide {i + 1}" /><button class="btn small square" aria-label="Remove slide {i + 1}" onclick={() => w.assets.splice(i, 1)}><Icon name="close" size={13} /></button></li>{/each}</ul>
    <button class="btn small" onclick={addSlide}><Icon name="plus" size={14} />Add a picture</button>
    <Slider label="Seconds each" min={3} max={600} bind:value={w.seconds} /><Pick label="Fit" options={FITS} bind:value={w.fit} />
  {/if}
</Group>

<Group title="Ready-made"><div class="grid">{#each app.content.wallpapers as p (p.id)}<Thumb name={p.name} {show} theme={preview(p.wallpaper)} on={JSON.stringify(w) === JSON.stringify(p.wallpaper)} onpick={() => doc.setWallpaper(JSON.parse(JSON.stringify(p.wallpaper)))} />{/each}</div></Group>

<style>
  .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 14px 12px; --ground: var(--panel); }
  .slides { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; margin-bottom: 8px; } .slides li { position: relative; aspect-ratio: 16 / 10; } .slides img { width: 100%; height: 100%; object-fit: cover; border-radius: 8px; } .slides button { position: absolute; right: 3px; top: 3px; }
</style>
