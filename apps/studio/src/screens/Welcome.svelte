<script lang="ts">
  // Three quick, skippable steps: hello, pick a mood, choose a level.
  import { onMount } from 'svelte';
  import { fade } from 'svelte/transition';
  import Thumb from '$lib/controls/Thumb.svelte';
  import { resolve, toHex, mix } from '$lib/render/color';
  import { app, type Level } from '$lib/state/app.svelte';
  import { dress } from '$lib/theme/mix';
  import Drip from '$lib/ui/Drip.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import type { IconName } from '$lib/ui/icons';

  let step = $state(0);
  const themes = $derived(app.content.themes.slice(0, 6));
  let chosen = $state(0);
  const theme = $derived(themes[chosen]);
  const look = $derived(theme && step > 0 ? dress(theme) : { bg: '#FFD21F', ink: '#14171A', soft: '#3A3520', key: '#14171A', onKey: '#FFD21F' });
  const coat = $derived.by(() => { if (!theme || step === 0) return {}; const p = theme.palette, a = { ...resolve(p, '$accent'), a: 1 }; return { from: toHex({ ...resolve(p, '$accent2'), a: 1 }), to: toHex(a), deep: toHex(mix(a, { r: 0, g: 0, b: 0, a: 1 }, 0.3)) }; });
  const LEVELS: { id: Level; name: string; text: string; icon: IconName }[] = [
    { id: 'easy', name: 'Easy', text: 'Pick, recolour, done.', icon: 'palette' }, { id: 'studio', name: 'Studio', text: 'Every knob there is.', icon: 'sliders' }, { id: 'code', name: 'Code', text: 'Shaders, scripts and JSON.', icon: 'code' },
  ];
  let box: HTMLDivElement;
  onMount(() => box.focus());
  function done() { app.finishWelcome(); }
  async function finish(l: Level) { app.setLevel(l); done(); if (theme) await app.edit(theme); }
</script>

<div class="hi" bind:this={box} role="dialog" aria-modal="true" aria-label="Welcome" tabindex="-1" style:--bg={look.bg} style:--fg={look.ink} style:--soft={look.soft} style:--key={look.key} style:--on-key={look.onKey} transition:fade={{ duration: app.calm ? 0 : 220 }} onkeydown={(e) => { if (e.key === 'Escape') done(); }}>
  <button class="skip" onclick={done}>Skip</button>
  {#if step === 0}
    <div class="one"><Drip size={210} watch /><h1>Your PC is about to get <em>interesting</em></h1><p>I’m Drip. Wallpaper, widgets, taskbar, pointer: we can change the lot, and put it all back with one click.</p><button class="btn big go" onclick={() => (step = 1)}>Let’s go<Icon name="forward" /></button></div>
  {:else if step === 1}
    <div class="two"><div class="head"><Drip size={74} watch {...coat} /><h1>Which one feels like you?</h1></div>
      <div class="grid">{#each themes as t, i (t.meta.id)}<Thumb theme={t} name={t.meta.name} on={i === chosen} onpick={() => (chosen = i)} />{/each}</div>
      <button class="btn big go" onclick={() => (step = 2)}>This one<Icon name="forward" /></button></div>
  {:else}
    <div class="two"><div class="head"><Drip size={74} watch {...coat} /><h1>How deep do you want to go?</h1></div>
      <div class="levels">{#each LEVELS as l (l.id)}<button onclick={() => finish(l.id)}><Icon name={l.icon} size={34} weight={1.7} /><b>{l.name}</b><span>{l.text}</span></button>{/each}</div>
      <p>You can switch any time.</p></div>
  {/if}
</div>

<style>
  .hi { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; padding: 30px; overflow: auto; background: var(--bg); color: var(--fg); transition: background-color .5s, color .3s; } .hi:focus { outline: none; }
  .hi :focus-visible { outline-color: currentColor; }
  .skip { position: absolute; right: 24px; top: 20px; padding: 8px 14px; border-radius: 10px; font-weight: 650; z-index: 1; } .skip:hover { background: color-mix(in srgb, currentColor 14%, transparent); }
  .one { display: grid; justify-items: start; gap: 22px; max-width: 900px; }
  h1 { font-size: clamp(44px, 7.6vw, 116px); font-weight: 900; font-stretch: 130%; letter-spacing: -.05em; line-height: .88; } em { font-style: normal; display: inline-block; animation: wide 5s ease-in-out infinite alternate; transform-origin: left; } @keyframes wide { from { font-stretch: 60%; } to { font-stretch: 150%; } }
  p { font-size: 18px; max-width: 46ch; color: var(--soft); font-weight: 500; } .go { background: var(--key); color: var(--on-key); min-width: 150px; } .go:hover { background: color-mix(in oklab, var(--key), var(--on-key) 14%) !important; }
  .two { display: grid; gap: clamp(16px, 3.4vh, 32px); justify-items: start; width: min(1080px, 100%); } .head { display: flex; align-items: center; gap: 20px; } .two h1 { font-size: clamp(32px, 4.6vw, 64px); }
  .grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 18px 20px; width: 100%; max-width: calc((100vh - 290px) * 2.35); --ground: var(--bg); --focus: var(--fg); --line-2: color-mix(in srgb, var(--fg) 30%, transparent); }
  .levels { display: grid; grid-template-columns: repeat(3, 1fr); width: 100%; border-block: 2px solid; } .levels button { display: grid; gap: 8px; padding: 28px 24px 30px; border-left: 2px solid; transition: background-color .15s, color .15s; } .levels button:first-child { border: 0; } .levels button:hover, .levels button:focus-visible { background: var(--key); color: var(--on-key); } .levels b { font: 850 34px/1 var(--display); font-stretch: 124%; letter-spacing: -.03em; margin-top: 22px; } .levels span { font-size: 15px; font-weight: 500; }
</style>
