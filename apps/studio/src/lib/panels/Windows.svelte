<script lang="ts">
  import AssetField from '$lib/controls/AssetField.svelte';
  import ColorField from '$lib/controls/ColorField.svelte';
  import Group from '$lib/controls/Group.svelte';
  import Maybe from '$lib/controls/Maybe.svelte';
  import Pick from '$lib/controls/Pick.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import TextInput from '$lib/controls/TextInput.svelte';
  import Tri from '$lib/controls/Tri.svelte';
  import { backend } from '$lib/backend';
  import { css, mix, resolve, toHex, type Rgba } from '$lib/render/color';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  const t = $derived(doc.theme!), w = $derived(t.windows);
  const SYSTEM = [['thisPc', 'This PC'], ['recycleEmpty', 'Empty bin'], ['recycleFull', 'Full bin'], ['user', 'Your folder'], ['network', 'Network']];
  const EVENTS = [['SystemNotification', 'Notification'], ['SystemAsterisk', 'Info'], ['SystemExclamation', 'Warning'], ['SystemHand', 'Error'], ['SystemQuestion', 'Question'], ['DeviceConnect', 'Plugged in'], ['DeviceDisconnect', 'Unplugged'], ['MailBeep', 'New mail'], ['LowBatteryAlarm', 'Low battery']];
  let player: HTMLAudioElement | undefined;
  function play(id: string) { const p = app.content.sounds.find((s) => s.id === id), ref = p && (p.events.SystemNotification ?? Object.values(p.events)[0]); if (!ref) return; const url = backend.assetUrl(ref, t.meta.id); if (!url) return; player?.pause(); player = new Audio(url); void player.play().catch(() => {}); }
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
  <ColorField label="Accent" clearable="Leave" bind:value={w.accent} /><Tri label="Apps" yes="Dark" no="Light" bind:value={w.darkApps} /><Tri label="Taskbar and Start" yes="Dark" no="Light" bind:value={w.darkSystem} />
  <Tri label="Accent on title bars" bind:value={w.accentOnTitleBars} /><Tri label="Accent on taskbar" bind:value={w.accentOnTaskbar} /><Tri label="See-through effects" bind:value={w.transparency} /><Tri label="Animations" bind:value={w.animations} />
</Group>
<Group title="Windows of other apps">
  <ColorField label="Border" clearable="Leave" bind:value={w.borderColor} /><ColorField label="Title bar" clearable="Leave" bind:value={w.titleBarColor} /><ColorField label="Title text" clearable="Leave" bind:value={w.titleTextColor} />
  <Pick label="Corners" options={[[null, 'Leave'], ['default', 'Windows default'], ['round', 'Round'], ['roundSmall', 'Slightly round'], ['square', 'Square']] as [string | null, string][]} bind:value={w.corners} /><Pick label="Background" options={[[null, 'Leave'], ['default', 'Windows default'], ['none', 'Plain'], ['mica', 'Mica'], ['acrylic', 'Acrylic'], ['tabbed', 'Tinted mica']] as [string | null, string][]} bind:value={w.backdrop} />
  <Maybe label="Fade windows behind" bind:value={w.inactiveOpacity} make={() => 92}><Slider label="Strength" min={20} max={100} unit="%" bind:value={() => w.inactiveOpacity ?? 100, (v) => (w.inactiveOpacity = v)} /></Maybe>
</Group>
<Group title="Desktop icons" open={false}>
  <Tri label="Desktop icons" yes="Show" no="Hide" bind:value={t.icons.showDesktopIcons} /><Tri label="Shortcut arrows" yes="Hide" no="Show" bind:value={t.icons.hideShortcutArrow} />
  <Maybe label="Set the size" bind:value={t.icons.desktopSize} make={() => 48}><Slider label="Size" min={16} max={256} step={8} bind:value={() => t.icons.desktopSize ?? 48, (v) => (t.icons.desktopSize = v)} /></Maybe>
  {#each SYSTEM as [id, name] (id)}<AssetField label={name} kind="icon" clearable="Leave" bind:value={() => t.icons.system[id] ?? null, (v) => { if (v) t.icons.system[id] = v; else delete t.icons.system[id]; }} />{/each}
</Group>
<Group title="Sounds">
  <div class="packs"><button class={{ on: !t.sounds.pack }} onclick={() => (t.sounds.pack = null)}>Leave mine</button>{#each app.content.sounds as p (p.id)}<button class={{ on: t.sounds.pack === p.id }} title={p.description} onclick={() => { t.sounds.pack = p.id; play(p.id); }}><Icon name={p.silent ? 'mute' : 'volume'} size={16} />{p.name}</button>{/each}</div>
  <details><summary class="hint">Your own sounds</summary>{#each EVENTS as [id, name] (id)}<AssetField label={name} kind="sound" clearable="From the set" bind:value={() => t.sounds.events[id] ?? null, (v) => { if (v) t.sounds.events[id] = v; else delete t.sounds.events[id]; }} />{/each}</details>
</Group>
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
  <Maybe label="See-through" bind:value={s.opacity} make={() => 88}><Slider label="Strength" min={0} max={100} unit="%" bind:value={() => s.opacity ?? 100, (v) => (s.opacity = v)} /></Maybe><TextInput label="Font" placeholder="Leave" bind:value={() => s.font ?? '', (v) => (s.font = v || null)} max={80} />
{/snippet}

<style>
  .packs { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; margin-bottom: 8px; } .packs button { display: flex; align-items: center; gap: 8px; padding: 9px 12px; border-radius: 10px; background: var(--sink); font-weight: 600; } .packs button:hover { background: var(--press); } .packs .on { box-shadow: inset 0 0 0 2.5px var(--focus); }
  pre { margin: 6px 0 10px; padding: 12px 14px; border-radius: 10px; font: 13px/1.5 var(--mono); box-shadow: 0 0 0 1px var(--line-2); overflow: hidden; } pre i { display: inline-block; width: 8px; height: 15px; vertical-align: -2px; } .ansi { display: grid; grid-template-columns: repeat(auto-fill, minmax(34px, 1fr)); gap: 6px; padding: 8px 0; } summary { padding: 6px 0; border-radius: 6px; }
</style>
