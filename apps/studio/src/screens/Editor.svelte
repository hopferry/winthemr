<script lang="ts">
  import Stage from '$lib/canvas/Stage.svelte';
  import WidgetStage from '$lib/canvas/WidgetStage.svelte';
  import About from '$lib/panels/About.svelte';
  import Dock from '$lib/panels/Dock.svelte';
  import Easy from '$lib/panels/Easy.svelte';
  import Hotkeys from '$lib/panels/Hotkeys.svelte';
  import Look from '$lib/panels/Look.svelte';
  import Motion from '$lib/panels/Motion.svelte';
  import Mouse from '$lib/panels/Mouse.svelte';
  import Playground from '$lib/panels/Playground.svelte';
  import Yard from '$lib/panels/Yard.svelte';
  import Speed from '$lib/panels/Speed.svelte';
  import Start from '$lib/panels/Start.svelte';
  import Taskbar from '$lib/panels/Taskbar.svelte';
  import Wallpaper from '$lib/panels/Wallpaper.svelte';
  import Widgets from '$lib/panels/Widgets.svelte';
  import WidgetEditor from '$lib/panels/WidgetEditor.svelte';
  import Windows from '$lib/panels/Windows.svelte';
  import Icons from '$lib/panels/Icons.svelte';
  import Sounds from '$lib/panels/Sounds.svelte';
  import ScenePanel from '$lib/scene/ScenePanel.svelte';
  import SceneStage from '$lib/scene/SceneStage.svelte';
  import { app } from '$lib/state/app.svelte';
  import { doc, type Panel } from '$lib/state/doc.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import type { IconName } from '$lib/ui/icons';

  const PANELS: { id: Panel; label: string; icon: IconName }[] = [
    { id: 'look', label: 'Colours', icon: 'palette' }, { id: 'wallpaper', label: 'Wallpaper', icon: 'image' }, { id: 'scene', label: 'Scene', icon: 'scene' }, { id: 'widgets', label: 'Widgets', icon: 'widgets' }, { id: 'taskbar', label: 'Taskbar', icon: 'taskbar' }, { id: 'start', label: 'Start', icon: 'start' },
    { id: 'dock', label: 'Dock', icon: 'dock' }, { id: 'mouse', label: 'Mouse', icon: 'mouse' }, { id: 'windows', label: 'Windows', icon: 'window' }, { id: 'motion', label: 'Motion', icon: 'run' }, { id: 'icons', label: 'Icons', icon: 'star' }, { id: 'sounds', label: 'Sounds', icon: 'music' }, { id: 'hotkeys', label: 'Hotkeys', icon: 'keyboard' }, { id: 'speed', label: 'Speed', icon: 'gauge' }, { id: 'about', label: 'About', icon: 'info' },
  ];
  const inside = $derived(app.level === 'studio' && doc.panel === 'widgets' && doc.open_ !== undefined);
  // Selecting something on the desktop shows its settings.
  $effect(() => { if (doc.selected.length && app.level === 'studio' && !['widgets', 'mouse', 'dock'].includes(doc.panel)) doc.panel = 'widgets'; });
  function go(p: Panel) { if (p !== 'widgets' || doc.inside) doc.leave(); if (p !== 'widgets') doc.selected = []; doc.panel = p; }
  function rail(e: KeyboardEvent) {
    const d = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (!d) return;
    e.preventDefault();
    const all = [...(e.currentTarget as HTMLElement).querySelectorAll('button')], i = all.indexOf(document.activeElement as HTMLButtonElement);
    all[(i + d + all.length) % all.length].focus();
  }
</script>

{#if app.level === 'easy'}
  <div class="easy"><aside class="panel scroll" aria-label="Easy settings"><Easy /></aside><Stage simple /></div>
{:else if app.level === 'code'}
  {#await import('$lib/code/Code.svelte') then { default: Code }}<div class="code"><Code /><Stage /></div>{:catch}<p class="oops">The code editor did not load. Restart WinThemr to try again.</p>{/await}
{:else}
  <div class="studio">
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <nav aria-label="Parts of the theme" class="scroll" onkeydown={rail}>
      {#each PANELS as p (p.id)}<button class={{ on: doc.panel === p.id }} aria-current={doc.panel === p.id ? 'page' : undefined} onclick={() => go(p.id)}><Icon name={p.icon} size={20} />{p.label}</button>{/each}
    </nav>
    <aside class="panel scroll" aria-label={PANELS.find((p) => p.id === doc.panel)?.label}>
      {#if inside}<WidgetEditor />
      {:else if doc.panel === 'look'}<Look />{:else if doc.panel === 'wallpaper'}<Wallpaper />{:else if doc.panel === 'scene'}<ScenePanel />{:else if doc.panel === 'icons'}<Icons />{:else if doc.panel === 'sounds'}<Sounds />{:else if doc.panel === 'widgets'}<Widgets />{:else if doc.panel === 'taskbar'}<Taskbar />{:else if doc.panel === 'start'}<Start />
      {:else if doc.panel === 'dock'}<Dock />{:else if doc.panel === 'mouse'}<Mouse />{:else if doc.panel === 'windows'}<Windows />{:else if doc.panel === 'motion'}<Motion />{:else if doc.panel === 'hotkeys'}<Hotkeys />{:else if doc.panel === 'speed'}<Speed />{:else}<About />{/if}
    </aside>
    {#if inside}<WidgetStage />{:else if doc.panel === 'scene' && doc.wallpaper.type === 'scene'}<SceneStage />{:else if doc.panel === 'mouse'}<Playground />{:else if doc.panel === 'motion'}<Yard />{:else}<Stage />{/if}
  </div>
{/if}

<style>
  .easy, .studio, .code { height: 100%; display: grid; min-height: 0; } .easy { grid-template-columns: clamp(300px, 27vw, 380px) minmax(0, 1fr); } .studio { grid-template-columns: 76px clamp(280px, 24vw, 350px) minmax(0, 1fr); } .code { grid-template-columns: minmax(380px, 1fr) minmax(0, 1fr); }
  .panel { background: var(--panel); border-right: 1px solid var(--line); padding: 16px 16px 40px; min-height: 0; }
  .panel :global(.top) { font-size: 25px; margin-bottom: 12px; } .panel > :global(details) { margin-top: 8px; } .panel > :global(.hint:has(+ details)) { margin-bottom: 14px; }
  nav { display: flex; flex-direction: column; gap: 2px; padding: 8px 6px; background: var(--panel); border-right: 1px solid var(--line); scrollbar-width: none; }
  nav button { display: grid; justify-items: center; gap: 3px; padding: 7px 2px 6px; border-radius: 10px; font-size: 11.5px; font-weight: 600; color: var(--ink-2); flex: none; transition: background-color .12s; } nav button :global(svg) { transition: transform .25s var(--spring); }
  nav button:hover { background: var(--hover); color: var(--ink); } nav button:hover :global(svg) { transform: translateY(-1px) scale(1.08); } nav .on, nav .on:hover { background: var(--sun); color: var(--on-sun); }
  .oops { padding: 40px; }
  @media (max-height: 700px) { nav { gap: 0; padding-block: 5px; } nav button { padding: 5px 2px 4px; gap: 2px; } }
</style>
