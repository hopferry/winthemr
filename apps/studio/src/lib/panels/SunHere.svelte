<script lang="ts">
  // What the sun does here today, and where "here" is. That stays on this PC.
  import { backend } from '$lib/backend';
  import type { SunTimes } from '$lib/model';
  import Icon from '$lib/ui/Icon.svelte';
  let { from, to }: { /** The set times, for when nobody knows. */ from: string; to: string } = $props();

  let sun = $state.raw<SunTimes | null>(null), city = $state(''), busy = $state(false), problem = $state('');
  async function ask(where: string | null) {
    busy = true; problem = '';
    try { sun = await backend.engine.sun(where); city = ''; } catch (e) { problem = e instanceof Error ? e.message : String(e); }
    busy = false;
  }
  void ask(null);

  const today = $derived.by(() => {
    if (!sun) return problem ? '' : 'Looking at the sun…';
    if (!sun.known) return `WinThemr doesn’t know where this PC is, so day starts at ${from} and night at ${to}. Type a city to use the sun.`;
    if (sun.rise && sun.set) return `Today the sun rises at ${sun.rise} and sets at ${sun.set}.`;
    if (sun.rise || sun.set) return sun.rise ? `Today the sun rises at ${sun.rise} and does not set.` : `Today the sun sets at ${sun.set}.`;
    return sun.up ? 'Today the sun does not set, so it stays day.' : 'Today the sun does not rise, so it stays night.';
  });
  const here = $derived(!sun?.known ? '' : sun.city ? `For ${sun.city}.` : 'Guessed from the region and time zone in Windows.');
</script>

<div class="sun" aria-live="polite">
  <Icon name="sun" size={18} />
  <p><b>{today}</b> <span class="hint">{here}</span>{#if sun?.city}<button class="link" onclick={() => ask('')} disabled={busy}>Guess instead</button>{/if}</p>
</div>
<form class="row" onsubmit={(e) => { e.preventDefault(); if (city.trim()) void ask(city.trim()); }}>
  <input class="input" placeholder="A city near you" aria-label="A city near you" maxlength="60" autocomplete="off" spellcheck="false" bind:value={city} /><button class="btn" disabled={busy || !city.trim()}>{busy && city ? 'Looking…' : 'Use'}</button>
</form>
{#if problem}<p class="problem">{problem}</p>{/if}

<style>
  .sun { display: flex; gap: 9px; margin: 12px 0 8px; } .sun :global(svg) { flex: none; margin-top: 1px; } b { font-weight: 600; }
  .link { margin-left: 6px; text-decoration: underline; text-underline-offset: 2px; font-weight: 600; }
  form { margin-bottom: 6px; } .problem { margin: 4px 0 8px; color: var(--bad); font-weight: 600; }
</style>
