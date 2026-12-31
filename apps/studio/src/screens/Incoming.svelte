<script lang="ts">
  import type { Incoming } from '$lib/backend';
  import Desktop from '$lib/render/Desktop.svelte';
  import { app } from '$lib/state/app.svelte';
  import { asks, changes, inside, size } from '$lib/theme/explain';
  import Icon from '$lib/ui/Icon.svelte';
  let { incoming }: { incoming: Incoming } = $props();
  const t = $derived(incoming.theme);
  const does = $derived(changes(t)), wants = $derived(asks(t));
  const files = $derived(inside(incoming.files));
  let busy = $state(false);
  const go = async (then: 'keep' | 'apply' | 'edit') => { busy = true; await app.accept(then); busy = false; };
</script>

<div class="in">
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (it scrolls, and keys have to reach that) -->
  <div class="left scroll" role="region" aria-label="About this theme" tabindex="0">
    <p class="file cut"><Icon name="file" size={16} />{incoming.file}, {size(incoming.bytes)}</p>
    {#if files}<p class="hint">Everything it needs is inside: {files}.</p>{/if}
    <h1>{t.meta.name || 'Unnamed theme'}</h1>
    {#if t.meta.author}<p class="by">by {t.meta.author}</p>{/if}
    <p class="about">{t.meta.description}</p>

    {#if wants.length}
      <h2>What it asks for</h2>
      <ul class="wants">{#each wants as a, i (i)}<li><b>{a.title}</b> {a.detail}</li>{/each}</ul>
    {:else}<p class="calm"><Icon name="shield" size={18} />No scripts, and nothing that opens by itself.</p>{/if}

    {#if incoming.leftOut.length}
      <h2>What was taken out</h2>
      <p class="hint selectable out">Themes from other people may not open these: {incoming.leftOut.slice(0, 10).join(', ')}{incoming.leftOut.length > 10 ? ` and ${incoming.leftOut.length - 10} more` : ''}. The rest of the theme works without them.</p>
    {/if}

    <h2>What it changes</h2>
    <ul class="does">{#each does as c, i (i)}<li><Icon name={c.icon} size={19} /><b>{c.title}</b><span>{c.detail}</span></li>{:else}<li><Icon name="info" /><b>Nothing much</b><span>only a few colours</span></li>{/each}</ul>
    {#if incoming.problems.length}<details><summary>{incoming.problems.length} small {incoming.problems.length === 1 ? 'mistake' : 'mistakes'} in this file</summary><ul class="hint selectable">{#each incoming.problems.slice(0, 20) as p, i (i)}<li>{p.path}: {p.message}</li>{/each}</ul></details>{/if}
  </div>
  <div class="right">
    <div class="glass"><Desktop theme={t} root={`incoming-${incoming.token}`} pointer shaderWidth={1280} /></div>
    <div class="acts">
      <button class="btn big" disabled={busy} onclick={() => app.refuse()}>No thanks</button><span class="grow"></span>
      <button class="btn big" disabled={busy} onclick={() => go('keep')}>{incoming.replaces ? 'Replace mine' : 'Add to library'}</button>
      <button class="btn big main" disabled={busy} onclick={() => go('apply')}>Add and apply</button>
    </div>
    <p class="hint">Nothing has changed yet. “Back to normal” always undoes everything.</p>
  </div>
</div>

<style>
  .in { height: 100%; display: grid; grid-template-columns: minmax(300px, 1fr) minmax(0, 1.55fr); }
  .left { padding: clamp(20px, 4vh, 48px) clamp(20px, 3vw, 48px); background: var(--panel); border-right: 1px solid var(--line); }
  .file { display: flex; gap: 7px; align-items: center; color: var(--ink-2); } h1 { font-size: clamp(34px, 4.6vw, 72px); font-weight: 800; letter-spacing: -.025em; line-height: .94; margin: 14px 0 8px; overflow-wrap: anywhere; }
  .by { font-weight: 600; } .out { overflow-wrap: anywhere; } .about { margin-top: 10px; max-width: 44ch; color: var(--ink-2); font-size: 15px; } h2 { font-size: 17px; margin: 28px 0 10px; }
  .does li { display: grid; grid-template-columns: 26px auto 1fr; align-items: center; gap: 8px; padding: 8px 0; border-top: 1px solid var(--line); } .does li:first-child { border: 0; } .does span { color: var(--ink-2); text-align: right; }
  .wants { display: grid; gap: 8px; } .wants li { padding: 10px 14px; border-radius: 12px; background: var(--sun); color: var(--on-sun); overflow-wrap: anywhere; } .calm { display: flex; gap: 8px; align-items: center; margin-top: 24px; padding: 10px 14px; border-radius: 12px; background: var(--good-bg); color: var(--good); font-weight: 600; } details { margin-top: 18px; }
  .right { display: flex; flex-direction: column; justify-content: center; gap: 16px; padding: 24px clamp(20px, 3vw, 48px); min-width: 0; } .glass { border-radius: 14px; overflow: hidden; box-shadow: 0 0 0 6px #14171a, 0 0 0 7px var(--line-2), 0 30px 70px -20px #000a; }
  .acts { display: flex; gap: 10px; margin-top: 8px; } @media (max-width: 1100px) { .acts .btn { padding-inline: 14px; font-size: 14px; } } .right .hint { text-align: right; }
</style>
