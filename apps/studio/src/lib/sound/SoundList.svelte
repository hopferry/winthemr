<script lang="ts">
  // One or more sounds; with several, one is taken by chance each time.
  import { backend } from '$lib/backend';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { hush, play, soundName } from './play';
  let { sounds = $bindable() }: { sounds: string[] } = $props();
  const root = $derived(doc.theme?.meta.id ?? '');
  let playing = $state<string | null>(null), find = $state('');
  const all = $derived.by(() => {
    const groups = new Map<string, string[]>();
    for (const id of app.content.soundFiles) { const g = id.includes('/') ? id.split('/')[0] : 'more'; groups.set(g, [...(groups.get(g) ?? []), `builtin:sound/${id}`]); }
    const q = find.trim().toLowerCase();
    return [...groups].map(([g, refs]) => ({ g: g[0].toUpperCase() + g.slice(1).replace(/-/g, ' '), refs: refs.filter((r) => `${g} ${soundName(r)}`.toLowerCase().includes(q)) })).filter((x) => x.refs.length);
  });
  async function listen(ref: string) {
    if (playing === ref) { hush(); return; }
    playing = ref;
    try { await play(ref, root); } catch (e) { app.toast((e as Error).message, 'bad'); } finally { if (playing === ref) playing = null; }
  }
  const toggle = (ref: string) => { if (sounds.includes(ref)) sounds = sounds.filter((s) => s !== ref); else { sounds = [...sounds, ref]; void listen(ref); } };
  async function own() { try { const ref = await backend.pickAsset(root, 'sound'); if (ref) toggle(ref); } catch (e) { app.toast(String(e instanceof Error ? e.message : e), 'bad'); } }
</script>

{#snippet row(ref: string, on: boolean)}
  <li class={{ on }}><button type="button" class="hear" aria-label="Listen to {soundName(ref)}" onclick={() => listen(ref)}><Icon name={playing === ref ? 'pause' : 'play'} size={12} /></button><button type="button" class="name cut" aria-pressed={on} onclick={() => toggle(ref)}>{soundName(ref)}</button>{#if on}<Icon name="check" size={14} />{/if}</li>
{/snippet}

<button type="button" class="btn small own" onclick={own}><Icon name="plus" size={14} />Use my own file</button>
{#if sounds.some((s) => !s.startsWith('builtin:'))}<ul>{#each sounds.filter((s) => !s.startsWith('builtin:')) as s (s)}{@render row(s, true)}{/each}</ul>{/if}
<input class="input" type="search" placeholder="Find a sound" aria-label="Find a sound" bind:value={find} />
<div class="scroll all">{#each all as { g, refs } (g)}<h4>{g}</h4><ul>{#each refs as r (r)}{@render row(r, sounds.includes(r))}{/each}</ul>{:else}<p class="hint">Nothing by that name.</p>{/each}</div>
{#if sounds.length > 1}<p class="hint">One of these {sounds.length}, by chance.</p>{/if}

<style>
  .own { width: 100%; margin-bottom: 8px; } .all { max-height: 240px; margin: 6px -6px 0; padding: 0 6px; } h4 { padding: 8px 6px 2px; font-size: 12px; font-weight: 600; color: var(--ink-2); } ul { margin-bottom: 6px; }
  li { display: flex; align-items: center; gap: 6px; padding-right: 8px; border-radius: 8px; } li:hover { background: var(--hover); } .on { background: var(--sun); color: var(--on-sun); } .on:hover { background: var(--sun); }
  .hear { width: 28px; height: 28px; display: grid; place-items: center; flex: none; } .name { flex: 1; text-align: left; padding: 5px 0; font-weight: 600; }
  p { padding: 6px; }
</style>
