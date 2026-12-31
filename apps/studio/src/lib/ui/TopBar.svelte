<script lang="ts">
  import { backend } from '$lib/backend';
  import Popover from '$lib/controls/Popover.svelte';
  import Segment from '$lib/controls/Segment.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import { resolve, toHex, mix } from '$lib/render/color';
  import { app, type Level } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import Drip from './Drip.svelte';
  import Icon from './Icon.svelte';
  import Share from './Share.svelte';

  const LEVELS: { id: Level; label: string }[] = [{ id: 'easy', label: 'Easy' }, { id: 'studio', label: 'Studio' }, { id: 'code', label: 'Code' }];
  const editing = $derived(app.screen === 'edit' && doc.theme !== null);
  let sharing = $state(false);
  let menu = $state(false);
  $effect(() => { if (menu) void app.checkAutostart(); });
  // Drip wears whatever is being made.
  const coat = $derived.by(() => {
    if (!editing) return {};
    const p = doc.theme!.palette, a = { ...resolve(p, '$accent'), a: 1 };
    return { from: toHex({ ...resolve(p, '$accent2'), a: 1 }), to: toHex(a), deep: toHex(mix(a, { r: 0, g: 0, b: 0, a: 1 }, 0.25)) };
  });
</script>

{#snippet more()}<span class="btn flat square"><Icon name="more" weight={3} /></span>{/snippet}

<header data-tauri-drag-region class={{ editing }}>
  {#if editing}
    <button class="btn flat square" aria-label="Back to the gallery" title="Back to the gallery" onclick={() => app.goHome()}><Icon name="back" /></button>
    <Drip size={26} {...coat} />
    <input class="title" aria-label="Theme name" maxlength="60" spellcheck="false" bind:value={doc.theme!.meta.name} />
    <button class="btn flat square" aria-label="Undo" title="Undo  Ctrl+Z" disabled={!doc.canUndo && !doc.saving} onclick={() => doc.undo()}><Icon name="undo" /></button>
    <button class="btn flat square" aria-label="Redo" title="Redo  Ctrl+Y" disabled={!doc.canRedo} onclick={() => doc.redo()}><Icon name="redo" /></button>
    <span class="grow" data-tauri-drag-region></span>
    <Segment label="How deep" options={LEVELS} bind:value={() => app.level, (l) => app.setLevel(l)} />
    <span class="grow" data-tauri-drag-region></span>
  {:else}
    <span class="brand" data-tauri-drag-region><Drip size={28} /><b>WinThemr</b></span>
    <span class="grow" data-tauri-drag-region></span>
    <button class="btn flat" onclick={() => app.pickImport()}><Icon name="open" />Open a file</button>
  {/if}

  {#if app.update}<button class="btn main update" title="Install version {app.update.version}. Your themes and settings stay." disabled={app.updating !== null || app.working !== null} onclick={() => app.installUpdate()}><Icon name="download" /><span>{app.updating === null ? 'Update' : app.updating < 100 ? `Fetching ${app.updating}%` : 'Installing…'}</span></button>{/if}
  <button class="btn flat normal" title="Undo everything WinThemr changed in Windows" disabled={app.working !== null} onclick={() => app.restore()}><Icon name="rotate" /><span>{app.working === 'restore' ? 'Putting it back…' : 'Back to normal'}</span></button>
  {#if editing}
    <button class="btn flat square" title="Share as a file" aria-label="Share as a file" onclick={() => (sharing = true)}><Icon name="share" /></button>
    <button class="btn main apply" disabled={app.working !== null} onclick={() => doc.settle().then(() => app.apply(doc.whole()))}>{app.working === 'apply' ? 'Applying…' : 'Apply'}</button>
  {/if}
  <Popover button={more} label="Options" bind:open={menu} width={280}>
    <Segment label="Colours of this window" wide options={[{ id: 'auto', label: 'Auto' }, { id: 'light', label: 'Light', icon: 'sun' }, { id: 'dark', label: 'Dark', icon: 'moon' }]} bind:value={() => app.mode, (m) => app.setMode(m)} />
    <Switch label="Show changes on my desktop" hint="While you edit. Nothing is kept until you apply." bind:checked={() => app.livePreview, (on) => app.setLive(on)} />
    <Switch label="Start WinThemr with Windows" hint={app.autostart ? 'Your look comes back when you sign in.' : 'Off: your look is gone after a restart.'} bind:checked={() => app.autostart, (on) => void app.setAutostart(on)} />
    <Switch label="Look for updates" hint="Asks GitHub once a day. Nothing about you is sent." bind:checked={() => app.autoUpdate, (on) => app.setAutoUpdate(on)} />
    <button class="btn flat line" disabled={app.checkingUpdate || app.updating !== null} onclick={() => app.update ? app.installUpdate() : app.checkUpdate(true)}><Icon name="download" />{app.checkingUpdate ? 'Looking…' : app.update ? `Update to ${app.update.version}` : 'Check for updates now'}</button>
    <button class="btn flat line" title="Restarts Start, search and the taskbar, as signing out would. Open folder windows close." disabled={app.working !== null} onclick={() => { menu = false; void app.repair(); }}><Icon name="wand" />{app.working === 'repair' ? 'Restarting…' : 'Fix Start and taskbar'}</button>
    <button class="btn flat line" onclick={() => { menu = false; app.welcomed = false; void app.goHome(); }}><Icon name="help" />Show the welcome again</button>
    <p class="hint status"><i class={{ up: app.engine === 'on' }}></i>{app.version && `Version ${app.version}. `}{app.engine === 'on' ? 'Engine running' : app.engine === 'starting' ? 'Engine starting' : app.engine === 'missing' ? 'Engine not found. Reinstall WinThemr to fix this.' : 'Engine asleep. It wakes when you apply a theme.'}</p>
  </Popover>

  <div class="wins">
    <button aria-label="Minimise" onclick={() => backend.window.minimize()}><Icon name="minus" size={15} /></button>
    <button aria-label={app.maximized ? 'Restore' : 'Maximise'} onclick={() => backend.window.toggleMaximize()}><Icon name={app.maximized ? 'restore' : 'maximize'} size={13} /></button>
    <button class="close" aria-label="Close" onclick={() => backend.window.close()}><Icon name="close" size={15} /></button>
  </div>
</header>
{#if sharing && editing}<Share onclose={() => (sharing = false)} />{/if}

<style>
  header { display: flex; align-items: center; gap: 6px; padding-left: 12px; background: var(--panel); border-bottom: 1px solid var(--line); position: relative; z-index: 5; }
  header.editing { padding-left: 8px; }
  .brand { display: flex; align-items: center; gap: 9px; }
  .brand b { font: 800 18px var(--display); letter-spacing: -.03em; pointer-events: none; }
  .brand :global(svg) { pointer-events: none; }
  .title { width: clamp(110px, 17vw, 240px); height: 34px; padding: 0 9px; border: 0; border-radius: 8px; background: none; font: 700 15.5px var(--display); letter-spacing: -.01em; text-overflow: ellipsis; }
  .title:hover { background: var(--hover); } .title:focus { outline: none; background: var(--raise); box-shadow: inset 0 0 0 2px var(--focus); }
  .apply { min-width: 88px; } .update { font-variant-numeric: tabular-nums; }
  .wins { display: flex; align-self: stretch; margin-left: 4px; }
  .wins button { display: grid; place-items: center; width: 44px; color: var(--ink-2); }
  .wins button:hover { background: var(--hover); color: var(--ink); } .wins .close:hover { background: #d92d20; color: #fff; }
  .wins button:focus-visible { outline-offset: -3px; }
  .line { width: 100%; justify-content: flex-start; margin: 4px 0; }
  .status { display: flex; gap: 8px; align-items: baseline; padding: 6px 4px 0; border-top: 1px solid var(--line); }
  .status i { width: 8px; height: 8px; flex: none; border-radius: 50%; background: var(--ink-3); } .status .up { background: #22b573; }
  @media (max-width: 1180px) { .editing { gap: 2px; } .editing .title { width: 138px; } .editing .normal { padding-inline: 8px; } .wins button { width: 38px; } }
</style>
