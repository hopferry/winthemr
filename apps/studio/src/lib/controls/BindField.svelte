<script lang="ts">
  // Text with live values. Shows what it says right now, or what is wrong.
  import { bindingError, render, SOURCES, type Kind } from '$lib/render/bindings';
  import { sample } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Field from './Field.svelte';
  import Popover from './Popover.svelte';

  let { label, value = $bindable(), only, lines = 1, hint = '' }: { label: string; value: string; /** Limits the list, e.g. to numbers for gauges. */ only?: Kind[]; lines?: number; hint?: string } = $props();
  let box = $state<HTMLInputElement | HTMLTextAreaElement>();
  let find = $state('');
  let open = $state(false);

  const own = $derived(doc.open_?.props ?? {});
  const problem = $derived(bindingError(value));
  const now = $derived(value.includes('{') && !problem ? render(value, sample.at(20, own)) : '');
  const list = $derived([...SOURCES, ...Object.keys(own).map((k) => ({ name: `prop.${k}`, kind: 'Any' as Kind, group: 'This widget', label: k }))]
    .filter((s) => (!only || only.includes(s.kind) || s.kind === 'Any') && `${s.name} ${s.label} ${s.group}`.toLowerCase().includes(find.trim().toLowerCase())));
  const groups = $derived([...new Set(list.map((s) => s.group))].map((g) => ({ g, items: list.filter((s) => s.group === g) })));
  const FORMAT: Partial<Record<string, string>> = { time: ':HH:mm', date: ':dddd d MMMM', until: '@01-01:d', since: '@2026-01-01:d' };
  const BY_KIND: Partial<Record<Kind, string>> = { Number: ':0', Bytes: ':size' };

  function insert(s: (typeof list)[number]) {
    const lone = !!only;
    const bind = `{${s.name}${FORMAT[s.name] ?? (lone ? '' : s.name.startsWith('net.') && s.kind === 'Bytes' ? ':rate' : BY_KIND[s.kind] ?? '')}}`;
    const a = box?.selectionStart ?? value.length, b = box?.selectionEnd ?? value.length;
    value = lone ? bind : value.slice(0, a) + bind + value.slice(b);
    open = false;
  }
</script>

{#snippet plug()}<span class="btn small square"><Icon name="bolt" size={15} /></span>{/snippet}

<Field {label} {hint} stack>
  <div class="wrap">
    {#if lines > 1}<textarea bind:this={box} class={['input', { bad: problem }]} aria-label={label} rows={lines} spellcheck="false" bind:value></textarea>
    {:else}<input bind:this={box} class={['input', { bad: problem }]} type="text" aria-label={label} spellcheck="false" bind:value />{/if}
    <Popover button={plug} label="Add a live value" width={300} bind:open>
      <input class="input" type="search" placeholder="Find a live value" aria-label="Find a live value" bind:value={find} />
      <div class="list scroll">
        {#each groups as { g, items } (g)}
          <h4>{g}</h4>
          {#each items as s (s.name)}<button type="button" onclick={() => insert(s)}><span>{s.label}</span><small class="cut">{render(`{${s.name}${s.name === 'until' || s.name === 'since' ? FORMAT[s.name] : BY_KIND[s.kind] ?? ''}}`, sample.at(20, own))}</small></button>{/each}
        {:else}<p class="hint">Nothing by that name.</p>{/each}
      </div>
    </Popover>
  </div>
  {#if problem}<p class="problem">{problem}</p>{:else if now}<p class="hint cut">Now: {now}</p>{/if}
</Field>

<style>
  .wrap { display: flex; gap: 6px; align-items: flex-start; }
  .bad { box-shadow: inset 0 0 0 1.5px var(--bad); }
  .problem { color: var(--bad); font-size: 12.5px; }
  .list { max-height: 300px; margin: 8px -6px -4px; padding: 0 6px; }
  h4 { position: sticky; top: 0; padding: 8px 6px 3px; background: var(--panel); font-size: 12px; color: var(--ink-2); font-weight: 600; }
  .list button { display: flex; justify-content: space-between; gap: 12px; width: 100%; padding: 6px; border-radius: 7px; font-weight: 550; }
  .list button:hover { background: var(--hover); }
  small { color: var(--ink-2); max-width: 130px; }
</style>
