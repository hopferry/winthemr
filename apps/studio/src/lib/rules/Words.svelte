<script lang="ts">
  // One sentence whose underlined words can be changed in place.
  import type { Action } from '$lib/model';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import SlotWord from './SlotWord.svelte';
  import { show, tokens, wordFor, type Cast, type Part, type Said } from './words';
  import { sayAction } from './actions';
  let { part, value, cast }: { part: Part; value: Said; cast: Cast } = $props();
  const word = $derived(wordFor(part, value));
  const action = (v: unknown) => sayAction(v as Action, { themes: [...app.library, ...app.content.themes], widgets: doc.theme?.widgets ?? [] });
</script>

{#if word}<span class="say">{#each tokens(word) as t, i (i)}{#if 'text' in t}{t.text}{:else}<SlotWord gap={t.slot} {value} key={t.key} {cast} label={show(t.slot, value[t.key], cast, action)} />{/if}{/each}{#each word.more ?? [] as k (k)}{' '}<SlotWord extra gap={word.fields[k]} {value} key={k} {cast} label={k === 'vary' ? `${show(word.fields[k], value[k], cast)} different each time` : `${show(word.fields[k], value[k], cast)} ${k === 'volume' ? 'loud' : ''}`.trim()} />{/each}</span>
{:else}<span class="say hint">Something this version does not know ({value.type})</span>{/if}

<style>.say { line-height: 2; } </style>
