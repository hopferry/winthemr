<script lang="ts">
  import type { WidgetPreset } from '$lib/backend';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import WidgetFace from './WidgetFace.svelte';
  let { onadd }: { onadd?: () => void } = $props();
  let kind = $state('');
  const NAMES: Record<string, string> = { clock: 'Clocks', system: 'PC', media: 'Music', weather: 'Weather', productivity: 'Useful', fun: 'Fun', decor: 'Decor' };
  const kinds = $derived([...new Set(app.content.widgets.map((w) => w.category))]);
  const list = $derived(app.content.widgets.filter((w) => !kind || w.category === kind));
  function add(p: WidgetPreset) {
    // New widgets land in a free-ish spot: a small step for each one there.
    const n = (doc.theme!.widgets.length % 6) * 28;
    doc.add({ ...p.widget, name: p.name, anchor: 'topLeft', x: 80 + n, y: 80 + n });
    onadd?.();
  }
</script>

<div class="kinds" role="group" aria-label="Kinds"><button aria-pressed={!kind} onclick={() => (kind = '')}>All</button>{#each kinds as k (k)}<button aria-pressed={kind === k} onclick={() => (kind = k)}>{NAMES[k] ?? k}</button>{/each}</div>
<div class="grid">{#each list as p (p.id)}<button class="add" title={p.description} onclick={() => add(p)}><WidgetFace widget={p.widget} /><span class="cut">{p.name}</span></button>{:else}<p class="hint">No widgets here.</p>{/each}</div>

<style>
  .kinds { display: flex; flex-wrap: wrap; gap: 4px; margin-bottom: 10px; } .kinds button { padding: 4px 10px; border-radius: 8px; font-size: 12.5px; font-weight: 600; color: var(--ink-2); } .kinds button:hover { background: var(--hover); } .kinds [aria-pressed='true'], .kinds [aria-pressed='true']:hover { background: var(--ink); color: var(--panel); }
  .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; } .add { border-radius: 12px; padding: 5px 5px 7px; min-width: 0; transition: background-color .15s; } .add:hover { background: var(--hover); } .add:hover :global(.face) { transform: scale(1.02); } .add span { display: block; padding: 6px 5px 0; font-size: 12.5px; font-weight: 600; }
</style>
