<script lang="ts">
  import ActionField from '$lib/controls/ActionField.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  const list = $derived(doc.theme!.hotkeys);
  let hearing = $state(-1);
  const KEYS: Record<string, string> = { ' ': 'Space', ArrowUp: 'Up', ArrowDown: 'Down', ArrowLeft: 'Left', ArrowRight: 'Right', '+': 'Plus' };
  function hear(e: KeyboardEvent, i: number) {
    if (hearing !== i) return;
    e.preventDefault(); e.stopPropagation();
    if (e.key === 'Escape') { hearing = -1; return; }
    if (['Control', 'Alt', 'Shift', 'Meta'].includes(e.key)) return;
    const mods = [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', e.metaKey && 'Win'].filter(Boolean);
    if (!mods.length) return;
    // The physical key, so Shift+1 is not written as "!".
    const key = /^(Key|Digit)/.test(e.code) ? e.code.replace(/^(Key|Digit)/, '') : KEYS[e.key] ?? (e.key.length === 1 ? e.key.toUpperCase() : e.key);
    list[i].keys = [...mods, key].join('+'); hearing = -1;
  }
  const twice = (keys: string) => list.filter((h) => h.keys.toLowerCase() === keys.toLowerCase()).length > 1;
  function add() { list.push({ keys: 'Ctrl+Alt+T', action: { type: 'system', command: 'startMenu' } }); hearing = list.length - 1; }
</script>

<h2 class="top">Hotkeys</h2>
<p class="hint">Work anywhere in Windows while the theme is on.</p>
{#each list as h, i (i)}
  <div class="key">
    <div class="row"><button class={['btn', 'grow', { on: hearing === i }]} {@attach (el) => { if (hearing === i) el.focus(); }} onclick={() => (hearing = hearing === i ? -1 : i)} onkeydown={(e) => hear(e, i)} onblur={() => { if (hearing === i) hearing = -1; }} aria-label="{h.keys.split('+').join(' ')}, change these keys">{#if hearing === i}Press the keys…{:else}{#each h.keys.split('+') as k, n (n)}<kbd>{k}</kbd>{' '}{/each}{/if}</button><button class="btn flat square" aria-label="Remove {h.keys}" onclick={() => list.splice(i, 1)}><Icon name="close" size={16} /></button></div>
    {#if twice(h.keys)}<p class="twice">These keys are used twice.</p>{/if}
    <ActionField label="Does" bind:action={h.action} />
  </div>
{:else}<p class="none">None yet. Try one that opens Start, or switches to another theme.</p>{/each}
<button class="btn main" onclick={add}><Icon name="plus" size={16} />Add a hotkey</button>

<style>.key > .row { margin-bottom: 8px; } .key { padding: 12px 0; border-bottom: 1px solid var(--line); } .on { background: var(--sun); color: var(--on-sun); } .twice { color: var(--bad); font-weight: 600; margin-top: 6px; } .none { margin: 18px 0; } .btn.main { margin-top: 16px; }</style>
