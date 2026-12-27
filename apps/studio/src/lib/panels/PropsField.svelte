<script lang="ts">
  // A widget's own settings, each with the control its value suggests.
  import type { Widget } from '$lib/model';
  import ColorField from '$lib/controls/ColorField.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import TextInput from '$lib/controls/TextInput.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  let { widget, editable = false }: { widget: Widget; editable?: boolean } = $props();
  const nice = (k: string) => { const t = k.replace(/([a-z])([A-Z])/g, '$1 $2').replace(/[_-]/g, ' ').toLowerCase(); return t[0].toUpperCase() + t.slice(1); };
  let name = $state(''), kind = $state('text');
  const key = $derived(name.trim().replace(/[^\w-]/g, ''));
  const FIRST: Record<string, unknown> = { text: '', number: 0, yes: true, color: '$accent' };
</script>

{#each Object.keys(widget.props) as k (k)}
  <div class="row"><div class="grow">
    {#if typeof widget.props[k] === 'boolean'}<Switch label={nice(k)} bind:checked={() => widget.props[k] as boolean, (v) => (widget.props[k] = v)} />
    {:else if typeof widget.props[k] === 'number'}<Slider label={nice(k)} min={Math.min(0, widget.props[k] as number)} max={Math.max(100, (widget.props[k] as number) * 2)} bind:value={() => widget.props[k] as number, (v) => (widget.props[k] = v)} />
    {:else if typeof widget.props[k] === 'string' && /^[$#]\w+$/.test(widget.props[k] as string)}<ColorField label={nice(k)} bind:value={() => widget.props[k] as string, (v) => (widget.props[k] = v ?? '$accent')} />
    {:else if typeof widget.props[k] === 'string'}<TextInput label={nice(k)} bind:value={() => widget.props[k] as string, (v) => (widget.props[k] = v)} />
    {:else}<p class="hint">{nice(k)} can be changed in Code.</p>{/if}
  </div>{#if editable}<button class="btn flat small square" aria-label="Remove {k}" onclick={() => { delete widget.props[k]; }}><Icon name="close" size={14} /></button>{/if}</div>
{/each}
{#if editable}<form class="row" onsubmit={(e) => { e.preventDefault(); if (key && !(key in widget.props)) { widget.props[key] = FIRST[kind]; name = ''; } }}><input class="input" placeholder="Option name" aria-label="Option name" maxlength="30" bind:value={name} /><select class="input" aria-label="Kind" bind:value={kind}><option value="text">Text</option><option value="number">Number</option><option value="yes">Switch</option><option value="color">Colour</option></select><button class="btn" disabled={!key}>Add</button></form><p class="hint">Use one in text as {'{prop.name}'}.</p>{/if}

<style>form { margin: 8px 0; } select { width: 96px; flex: none; }</style>
