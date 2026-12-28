<script lang="ts">
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import type { Scene, Theme } from '$lib/model';
  import Icon from '$lib/ui/Icon.svelte';
  import { open, STARTERS, type Starter } from '../../starters';
  import { emptyScene, ui } from './ui.svelte';
  let { onpick }: { onpick?: () => void } = $props();
  let busy = $state('');
  // Whole scenes that came with themes can be taken apart as well.
  const own = $derived(app.content.themes.flatMap((t): { theme: Theme; scene: Scene }[] => { const w = t.wallpapers.find((x) => x.source.type === 'scene')?.source; return w?.type === 'scene' ? [{ theme: t, scene: w }] : []; }));
  function put(scene: Scene) { ui.reset(); doc.setWallpaper({ type: 'scene', ...scene }); onpick?.(); }
  async function take(s: Starter) {
    busy = s.id;
    try { put(await open(s, doc.theme!.meta.id)); } catch (e) { app.toast(String(e instanceof Error ? e.message : e), 'bad'); } finally { busy = ''; }
  }
</script>

<ul>
  {#each STARTERS as s (s.id)}<li><button type="button" disabled={!!busy} onclick={() => take(s)}><span class="pic"><img src={s.picture} alt="" />{#each s.cast as c, i (i)}<i style="{c.style};background-image:url({c.url})"></i>{/each}</span><b>{s.name}</b><small class="hint">{busy === s.id ? 'Setting the stage…' : s.about}</small></button></li>{/each}
  {#each own as { theme, scene } (theme.meta.id)}<li><button type="button" class="slim" onclick={() => put(JSON.parse(JSON.stringify(scene)) as Scene)}><Icon name="scene" size={18} /><b>{theme.meta.name}</b></button></li>{/each}
  <li><button type="button" class="slim" onclick={() => put(emptyScene())}><Icon name="plus" size={18} /><b>Empty stage</b></button></li>
</ul>

<style>
  ul { display: grid; gap: 14px; } button { display: block; width: 100%; text-align: left; border-radius: 12px; } .pic { position: relative; display: block; aspect-ratio: 16 / 9; overflow: hidden; border-radius: 12px; margin-bottom: 7px; box-shadow: 0 0 0 1px var(--line-2); transition: transform .25s var(--spring); } button:hover .pic { transform: translateY(-2px); } .pic img { width: 100%; height: 100%; object-fit: cover; display: block; } .pic i { position: absolute; }
  b { font: 750 15px var(--display); } small { display: block; }
  .slim { display: flex; align-items: center; gap: 10px; padding: 11px 12px; background: var(--raise); box-shadow: inset 0 0 0 1px var(--line-2); } .slim:hover { box-shadow: inset 0 0 0 1px var(--ink-3); }
</style>
