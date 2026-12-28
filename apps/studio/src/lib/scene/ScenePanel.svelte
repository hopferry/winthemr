<script lang="ts">
  import { doc } from '$lib/state/doc.svelte';
  import { backend } from '$lib/backend';
  import RuleList from '$lib/rules/RuleList.svelte';
  import { cast } from '$lib/rules/cast.svelte';
  import type { Actor } from '$lib/model';
  import { restingCell } from '$lib/render/stage';
  import Icon from '$lib/ui/Icon.svelte';
  import Popover from '$lib/controls/Popover.svelte';
  import ActorEditor from './ActorEditor.svelte';
  import { bring, pickPicture } from './bring';
  import SpriteHelper from './SpriteHelper.svelte';
  import StageTab from './StageTab.svelte';
  import Starters from './Starters.svelte';
  import { newText } from './made';
  import { ui, type Tab } from './ui.svelte';

  const scene = $derived(ui.scene);
  const MODES = [['still', 'Still', 'A picture. Nothing moves.', 'image'], ['animated', 'Animated', 'It moves by itself. The pointer does nothing.', 'film'], ['interactive', 'Interactive', 'It waits for you to click and grab.', 'hand'], ['both', 'Both', 'It lives, and you can play with it.', 'sparkle']] as const;
  const TABS: [Tab, string][] = [['cast', 'Cast'], ['reactions', 'Reactions'], ['stage', 'Stage']];
  let adding = $state(false), changing = $state(false);
  async function picture() { adding = false; const f = await pickPicture(); if (f) await bring([f], null); }
  const root = $derived(doc.theme!.meta.id);
  const everyone = $derived(scene ? scene.actors.filter((a) => !a.page || a.page === ui.openPage) : []);
  function tiny(a: Actor): string {
    if (a.look.type === 'sprite') { const n = restingCell(a) ?? 0, c = a.look.columns, r = a.look.rows; return `background-size:${c * 100}% ${r * 100}%;background-position:${c > 1 ? ((n % c) / (c - 1)) * 100 : 0}% ${r > 1 ? (Math.floor(n / c) / (r - 1)) * 100 : 0}%`; }
    return 'background-size:contain;background-position:center';
  }
  const image = (a: Actor) => (a.look.type === 'sprite' || a.look.type === 'picture' ? backend.assetUrl(a.look.asset, root) : null);
  const sheet = $derived(ui.sheet ? ui.find(ui.sheet) : undefined);
  // CSP has no inline styles in markup; setting them from code is fine.
  const face = (a: Actor) => (el: HTMLElement) => { const u = image(a); if (u) { el.style.cssText = tiny(a); el.style.backgroundImage = `url("${u}")`; } };
</script>

{#if !scene}
  <h2 class="top">Scene</h2>
  <p class="intro">Bring the wallpaper to life. Take one of these apart, or start with your own pictures.</p>
  <Starters />
{:else if ui.actor && ui.tab === 'cast'}
  <ActorEditor actor={ui.actor} />
{:else}
  <header><h2 class="top">Scene</h2>
    {#snippet swap()}<span class="btn small flat">Start from another</span>{/snippet}
    <Popover button={swap} label="Start from another scene" width={320} bind:open={changing}><p class="hint note">This replaces the scene. Undo brings it back.</p><Starters onpick={() => (changing = false)} /></Popover>
  </header>
  <div class="modes" role="radiogroup" aria-label="What this scene does">
    {#each MODES as [id, name, about, icon] (id)}<label class={{ on: ui.mode === id }}><input class="sr" type="radio" name="mode" checked={ui.mode === id} onchange={() => (ui.mode = id)} /><Icon name={icon} size={19} /><b>{name}</b><small class="sr">{about}</small></label>{/each}
  </div>
  <p class="hint about">{MODES.find(([id]) => id === ui.mode)![2]}</p>
  <div class="tabs" role="tablist" aria-label="Parts of the scene">{#each TABS as [id, name] (id)}<button role="tab" aria-selected={ui.tab === id} class={{ on: ui.tab === id }} onclick={() => { ui.tab = id; ui.tool = null; }}>{name}{#if id === 'reactions' && scene.rules.length}<small>{scene.rules.length}</small>{/if}</button>{/each}</div>

  {#if ui.tab === 'cast'}
    <ul>
      {#each everyone as a (a.id)}<li><button type="button" class="row" onclick={() => (ui.selected = [a.id])}>{#if image(a)}<i class="face" {@attach face(a)}></i>{:else}<i class="face"><Icon name={a.look.type === 'layers' ? 'text' : 'area'} size={18} /></i>{/if}<span class="cut">{a.name || a.id}</span><Icon name="forward" size={14} /></button></li>
      {:else}<li class="hint none">Nobody here yet. Drop pictures on the stage, or press Add.</li>{/each}
    </ul>
    {#snippet plus()}<span class="btn main"><Icon name="plus" size={16} />Add to the stage</span>{/snippet}
    <Popover button={plus} label="Add to the stage" width={280} bind:open={adding}>
      <button type="button" class="pick" onclick={picture}><Icon name="image" size={18} /><span>A picture<small class="hint">An animal, a cloud, a tree. Or a sheet with an animation.</small></span></button>
      <button type="button" class="pick" onclick={() => { adding = false; ui.add(newText(), 'Text'); }}><Icon name="text" size={18} /><span>Text<small class="hint">A sign, a clock, the weather</small></span></button>
      <button type="button" class="pick" onclick={() => { adding = false; ui.add({ look: { type: 'area' }, width: 220, height: 160 }, 'Hotspot'); }}><Icon name="area" size={18} /><span>Something to click<small class="hint">Invisible, over a part of the background</small></span></button>
    </Popover>
  {:else if ui.tab === 'reactions'}
    <p class="hint about">When something happens, do something. Click any yellow word to change it.</p>
    <RuleList rules={scene.rules} cast={cast(true)} label="New reaction" ontry={(r) => { if (ui.playing) ui.player?.run(r); else { ui.playing = true; setTimeout(() => ui.player?.run(r), 500); } }} />
  {:else}<StageTab />{/if}
{/if}
{#if sheet?.look.type === 'sprite'}<SpriteHelper actor={sheet} onclose={() => (ui.sheet = null)} />{/if}

<style>
  .intro { margin: -4px 0 16px; color: var(--ink-2); } header { display: flex; align-items: baseline; justify-content: space-between; } .note { margin-bottom: 10px; }
  .modes { display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px; padding: 4px; border-radius: 14px; background: var(--sink); box-shadow: inset 0 0 0 1px var(--line); }
  .modes label { display: grid; justify-items: center; gap: 4px; padding: 9px 2px 7px; border-radius: 11px; color: var(--ink-2); transition: background-color .15s; } .modes label:hover { background: var(--hover); color: var(--ink); } .modes .on, .modes .on:hover { background: var(--sun); color: var(--on-sun); box-shadow: inset 0 0 0 1.5px #14171a; } .modes b { font-size: 12px; font-weight: 650; } .modes label:has(:focus-visible) { outline: 2.5px solid var(--focus); outline-offset: 1px; }
  .about { margin: 8px 2px 12px; }
  .tabs { display: flex; gap: 18px; border-bottom: 1px solid var(--line-2); margin-bottom: 12px; } .tabs button { padding: 6px 0 9px; font: 700 14px var(--display); color: var(--ink-2); box-shadow: inset 0 0 0 var(--ink); } .tabs button:hover { color: var(--ink); } .tabs .on { color: var(--ink); box-shadow: inset 0 -3px 0 var(--ink); } .tabs small { margin-left: 5px; font: 600 11.5px var(--font); color: var(--ink-2); }
  ul { display: grid; gap: 2px; margin: 0 -6px 12px; } .row { display: flex; align-items: center; gap: 11px; width: 100%; padding: 5px 8px 5px 6px; border-radius: 10px; font-weight: 600; text-align: left; } .row span { flex: 1; } .row:hover { background: var(--hover); } .row > :global(svg) { color: var(--ink-3); }
  .face { width: 42px; height: 42px; flex: none; border-radius: 9px; display: grid; place-items: center; background: var(--sink) no-repeat; color: var(--ink-2); } .none { padding: 10px 6px; }
  .pick { display: flex; gap: 12px; align-items: flex-start; width: 100%; padding: 9px; border-radius: 10px; text-align: left; font-weight: 650; } .pick:hover { background: var(--hover); } .pick small { display: block; font-weight: 450; }
</style>
