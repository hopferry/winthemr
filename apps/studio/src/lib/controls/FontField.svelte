<script lang="ts">
  // Every typeface shown in its own letters.
  import { backend } from '$lib/backend';
  import { BUILTIN_FONTS, wantFont } from '$lib/render/fonts';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import { fontsOf, loadFonts } from '$lib/state/fonts.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Field from './Field.svelte';
  import Popover from './Popover.svelte';
  let { label = 'Typeface', value = $bindable(), clearable = '' }: { label?: string; value: string | null; clearable?: string } = $props();
  const WINDOWS = ['Segoe UI Variable Display', 'Segoe UI Variable Text', 'Segoe UI', 'Bahnschrift', 'Cascadia Code', 'Cascadia Mono', 'Consolas', 'Georgia', 'Cambria', 'Constantia', 'Candara', 'Corbel', 'Trebuchet MS', 'Verdana', 'Impact', 'Ink Free', 'Segoe Print', 'Segoe Script', 'Gabriola', 'Sitka Display', 'Comic Sans MS', 'Courier New', 'Lucida Console', 'Palatino Linotype', 'Arial'];
  let open = $state(false);
  const root = $derived(doc.theme?.meta.id ?? ''), own = $derived(fontsOf(root));
  $effect(() => { if (open) BUILTIN_FONTS.forEach(wantFont); });
  $effect(() => { if (value) wantFont(value); });
  const pick = (f: string | null) => { value = f; open = false; };
  async function mine() {
    try {
      const ref = await backend.pickAsset(root, 'font');
      if (!ref) return;
      const family = (await loadFonts(root)).find((f) => f.asset === ref)?.family;
      if (family) pick(family); else app.toast('That font file can’t be read.', 'bad');
    } catch (e) { app.toast(String(e instanceof Error ? e.message : e), 'bad'); }
  }
</script>

{#snippet face()}<span class="face cut" style:font-family={value ? `"${value}"` : undefined}>{value ?? clearable}</span>{/snippet}
{#snippet list(title: string, names: string[])}{#if names.length}<h4>{title}</h4>{#each names as f (f)}<button type="button" class={['one', { on: f === value }]} style:font-family="&quot;{f}&quot;, var(--font)" onclick={() => pick(f)}>{f}</button>{/each}{/if}{/snippet}

<Field {label}>
  <Popover button={face} {label} width={290} bind:open>
    <div class="scroll all">
      {#if clearable}<button type="button" class={['one', { on: value === null }]} onclick={() => pick(null)}>{clearable}</button>{/if}
      {@render list('In this theme', own.map((f) => f.family))}{@render list('With WinThemr', BUILTIN_FONTS)}{@render list('With Windows', WINDOWS)}
    </div>
    <button type="button" class="btn small mine" onclick={mine}><Icon name="plus" size={14} />Use my own font file</button>
    <p class="hint">It travels with the theme, so check that its licence allows sharing.</p>
  </Popover>
</Field>

<style>
  .face { display: block; max-width: 190px; padding: 5px 11px; border-radius: 9px; background: var(--raise); box-shadow: inset 0 0 0 1px var(--line-2); font-size: 15px; line-height: 1.45; } .face:hover { box-shadow: inset 0 0 0 1px var(--ink-3); }
  .all { max-height: 330px; margin: -4px -6px 8px; padding: 0 6px; } h4 { padding: 10px 8px 3px; font-size: 12px; font-weight: 600; color: var(--ink-2); }
  .one { display: block; width: 100%; text-align: left; padding: 5px 9px; border-radius: 8px; font-size: 19px; line-height: 1.4; } .one:hover { background: var(--hover); } .on, .on:hover { background: var(--sun); color: var(--on-sun); }
  .mine { width: 100%; margin-bottom: 6px; }
</style>
