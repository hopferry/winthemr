<script lang="ts">
  import { fade } from 'svelte/transition';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import { files } from '$lib/state/files.svelte';
  import TopBar from '$lib/ui/TopBar.svelte';
  import Toasts from '$lib/ui/Toasts.svelte';
  import Drip from '$lib/ui/Drip.svelte';
  import Home from './screens/Home.svelte';
  import Editor from './screens/Editor.svelte';
  import Incoming from './screens/Incoming.svelte';
  import Welcome from './screens/Welcome.svelte';

  $effect(() => { document.documentElement.dataset.mode = app.dark ? 'dark' : 'light'; });

  function key(e: KeyboardEvent) {
    if (!e.ctrlKey || e.altKey) return;
    const k = e.key.toLowerCase(), typing = (e.target as HTMLElement).closest('input:not([type=range]):not([type=checkbox]):not([type=radio]), textarea, .cm-editor');
    if (k === 'o') { e.preventDefault(); void app.pickImport(); }
    if (app.screen !== 'edit' || typing) return;
    if (k === 'z') { e.preventDefault(); if (e.shiftKey) doc.redo(); else doc.undo(); }
    if (k === 'y') { e.preventDefault(); doc.redo(); }
    if (k === 's') { e.preventDefault(); void doc.settle().then(() => app.toast('Saved. WinThemr always saves by itself.', 'good')); }
  }
</script>

<!-- A page menu with Reload and Print has no place in an app. -->
<svelte:window onkeydown={key} oncontextmenu={(e) => { if (!(e.target as HTMLElement).closest('input, textarea, .selectable, .cm')) e.preventDefault(); }} />

<div class="app">
  <TopBar />
  <main>
    {#if app.screen === 'edit' && doc.theme}<Editor />
    {:else if app.screen === 'incoming' && app.incoming}<Incoming incoming={app.incoming} />
    {:else}<Home />{/if}
  </main>
</div>
{#if !app.welcomed && app.screen === 'home'}<Welcome />{/if}
{#if app.dragging && app.screen === 'edit' && files.wanted}<p class="here">Let go to add it</p>
{:else if app.dragging}
  <div class="drop" transition:fade={{ duration: app.calm ? 0 : 120 }}><Drip size={120} /><h2>Drop it here</h2><p>You will see what it does before anything changes.</p></div>
{/if}
<Toasts />

<style>
  .app { height: 100%; display: grid; grid-template-rows: var(--bar) minmax(0, 1fr); }
  main { min-height: 0; min-width: 0; }
  .drop { position: fixed; inset: 0; z-index: 90; display: grid; place-content: center; justify-items: center; gap: 12px; background: #ffd21ff2; color: var(--on-sun); outline: 5px dashed #14171a; outline-offset: -22px; pointer-events: none; }
  .here { position: fixed; z-index: 90; bottom: 28px; left: 50%; transform: translateX(-50%); padding: 10px 18px; border-radius: 12px; background: var(--sun); color: var(--on-sun); font: 700 16px var(--display); box-shadow: var(--shadow); pointer-events: none; }
  .drop h2 { font-size: 52px; }
</style>
