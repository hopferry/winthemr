<script lang="ts">
  // The menu that adds a trigger, a condition, something to do or a behaviour.
  import Popover from '$lib/controls/Popover.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { listFor, make, type Cast, type Part, type Said, type Word } from './words';
  let { part, cast, label, onadd, who = '', quiet = false, mini = false }: { /** Only a plus. */ mini?: boolean; part: Part; cast: Cast; label: string; onadd: (v: Said) => void; who?: string; quiet?: boolean } = $props();
  let open = $state(false), find = $state('');
  const hits = $derived(listFor(part, cast.scene).filter((w) => `${w.menu} ${w.group}`.toLowerCase().includes(find.trim().toLowerCase())));
  const groups = $derived([...new Set(hits.map((w) => w.group))]);
  function add(w: Word<Said>) { onadd(make(part, w, cast, who)); open = false; find = ''; }
</script>

{#snippet face()}{#if mini}<span class="mini"><Icon name="plus" size={13} /></span>{:else}<span class={['btn', 'small', { flat: quiet }]}><Icon name="plus" size={14} />{label}</span>{/if}{/snippet}
<Popover button={face} {label} width={296} bind:open>
  {#if listFor(part, cast.scene).length > 14}<input class="input" type="search" placeholder="Find" aria-label="Find" bind:value={find} onkeydown={(e) => { if (e.key === 'Enter' && hits[0]) { e.preventDefault(); add(hits[0]); } }} />{/if}
  <div class="menu scroll">{#each groups as g (g)}<h4>{g}</h4>{#each hits.filter((w) => w.group === g) as w (w.id)}<button type="button" onclick={() => add(w)}><Icon name={w.icon} size={17} />{w.menu[0].toUpperCase() + w.menu.slice(1)}</button>{/each}{:else}<p class="hint">Nothing by that name.</p>{/each}</div>
</Popover>

<style>
  .mini { display: inline-grid; place-items: center; width: 22px; height: 22px; border-radius: 7px; color: var(--ink-3); vertical-align: middle; } .mini:hover { background: var(--hover); color: var(--ink); }
  .menu { max-height: 330px; margin: 4px -8px -8px; padding: 0 4px 6px; }
  h4 { padding: 9px 8px 3px; font-size: 12px; font-weight: 600; color: var(--ink-2); }
  button { display: flex; align-items: center; gap: 10px; width: 100%; padding: 7px 8px; border-radius: 8px; font-weight: 600; }
  button:hover { background: var(--sun); color: var(--on-sun); }
  p { padding: 10px; }
</style>
