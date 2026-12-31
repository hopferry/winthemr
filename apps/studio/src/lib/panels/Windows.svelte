<script lang="ts">
  import AssetField from '$lib/controls/AssetField.svelte';
  import ColorField from '$lib/controls/ColorField.svelte';
  import FontField from '$lib/controls/FontField.svelte';
  import Group from '$lib/controls/Group.svelte';
  import Maybe from '$lib/controls/Maybe.svelte';
  import Pick from '$lib/controls/Pick.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import Tri from '$lib/controls/Tri.svelte';
  import { css, mix, resolve, toHex, type Rgba } from '$lib/render/color';
  import { doc } from '$lib/state/doc.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  const t = $derived(doc.theme!), w = $derived(t.windows), goesAlong = $derived(!!t.dayNight?.on && t.dayNight.windows);
  /** Sixteen terminal colours that belong to the palette. */
  function terminal() {
    const c = (k: string): Rgba => ({ ...resolve(t.palette, k), a: 1 }), a = c('$accent'), b = c('$accent2'), bg = c('$bg'), text = c('$text');
    const pull = (hex: string) => mix(resolve({}, hex), a, 0.22), base = ['#E5484D', '#46A758', '#F5B83D'].map(pull);
    const eight = [mix(bg, text, 0.12), ...base, a, mix(a, base[0], 0.5), b, mix(text, bg, 0.2)];
    return { background: '$bg', foreground: '$text', cursor: '$accent', selection: toHex(mix(bg, a, 0.4)), ansi: [...eight, ...eight.map((x) => mix(x, text, 0.28))].map(toHex), opacity: null, font: null };
  }
  const NAMES = ['Black', 'Red', 'Green', 'Yellow', 'Blue', 'Magenta', 'Cyan', 'White'];
</script>

<h2 class="top">Windows</h2>
<p class="hint">Real Windows settings. “Leave” keeps what people already have.</p>
<Group title="Colours">
  <ColorField label="Accent" clearable="Leave" bind:value={w.accent} />
  {#if goesAlong && doc.side !== doc.home}<p class="hint">Light and dark follow the colours on this side. You can change that under Colours, Day and night.</p>
  {:else}<Tri label="Apps" yes="Dark" no="Light" bind:value={w.darkApps} /><Tri label="Taskbar" yes="Dark" no="Light" bind:value={w.darkSystem} />{/if}
  <Tri label="Tint titles" bind:value={w.accentOnTitleBars} /><Tri label="Tint taskbar" bind:value={w.accentOnTaskbar} /><Tri label="See-through" bind:value={w.transparency} /><Tri label="Animations" bind:value={w.animations} />
</Group>
<Group title="Windows of other apps">
  <ColorField label="Border" clearable="Leave" bind:value={w.borderColor} /><ColorField label="Border without focus" clearable="Same" bind:value={w.inactiveBorderColor} /><ColorField label="Title bar" clearable="Leave" bind:value={w.titleBarColor} /><ColorField label="Title text" clearable="Leave" bind:value={w.titleTextColor} />
  <Pick label="Corners" options={[[null, 'Leave'], ['default', 'Windows default'], ['round', 'Round'], ['roundSmall', 'Slightly round'], ['square', 'Square']] as [string | null, string][]} bind:value={w.corners} /><Pick label="Background" options={[[null, 'Leave'], ['default', 'Windows default'], ['none', 'Plain'], ['mica', 'Mica'], ['acrylic', 'Acrylic'], ['tabbed', 'Tinted mica']] as [string | null, string][]} bind:value={w.backdrop} />
  <Maybe label="Fade windows behind" bind:value={w.inactiveOpacity} make={() => 92}><Slider label="Strength" min={20} max={100} unit="%" bind:value={() => w.inactiveOpacity ?? 100, (v) => (w.inactiveOpacity = v)} /></Maybe>
</Group>
<button class="btn" onclick={() => (doc.panel = 'motion')}><Icon name="run" size={16} />Layouts, gaps and animations</button>
<Group title="Lock screen"><AssetField label="Picture" clearable="Leave" bind:value={t.lockScreen.image} /></Group>
<Group title="Terminal"><Maybe label="Add a colour scheme" hint="For Windows Terminal" bind:value={t.terminal} make={terminal}>
  {#if t.terminal}{@render term(t.terminal)}{/if}
</Maybe></Group>
{#snippet term(s: NonNullable<typeof t.terminal>)}
  <pre style:background={css(resolve(t.palette, s.background))} style:color={css(resolve(t.palette, s.foreground))}><span style:color={css(resolve(t.palette, s.ansi[2]))}>sam</span>:<span style:color={css(resolve(t.palette, s.ansi[4]))}>~/projects</span>$ make tea
<span style:color={css(resolve(t.palette, s.ansi[3]))}>warning:</span> kettle is <span style:color={css(resolve(t.palette, s.ansi[1]))}>hot</span>
<i style:background={css(resolve(t.palette, s.cursor))}></i></pre>
  <button class="btn small" onclick={() => (t.terminal = { ...terminal(), font: s.font, opacity: s.opacity })}><Icon name="wand" size={14} />Match the theme</button>
  <ColorField label="Background" bind:value={() => s.background, (v) => (s.background = v ?? '$bg')} /><ColorField label="Text" bind:value={() => s.foreground, (v) => (s.foreground = v ?? '$text')} /><ColorField label="Cursor" bind:value={() => s.cursor, (v) => (s.cursor = v ?? '$accent')} /><ColorField label="Selection" bind:value={() => s.selection, (v) => (s.selection = v ?? '$accent')} />
  <div class="ansi">{#each s.ansi as _, i (i)}<ColorField bare label="{i > 7 ? 'Bright ' : ''}{NAMES[i % 8]}" bind:value={() => s.ansi[i], (v) => { if (v) s.ansi[i] = v; }} />{/each}</div>
  <Maybe label="See-through" bind:value={s.opacity} make={() => 88}><Slider label="Strength" min={0} max={100} unit="%" bind:value={() => s.opacity ?? 100, (v) => (s.opacity = v)} /></Maybe><FontField clearable="Leave" bind:value={s.font} />
{/snippet}

<style>
  pre { margin: 6px 0 10px; padding: 12px 14px; border-radius: 10px; font: 13px/1.5 var(--mono); box-shadow: 0 0 0 1px var(--line-2); overflow: hidden; } pre i { display: inline-block; width: 8px; height: 15px; vertical-align: -2px; } .ansi { display: grid; grid-template-columns: repeat(auto-fill, minmax(34px, 1fr)); gap: 6px; padding: 8px 0; }
</style>
