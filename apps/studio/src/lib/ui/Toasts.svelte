<script lang="ts">
  import { fly } from 'svelte/transition';
  import { app } from '$lib/state/app.svelte';
  import Icon from './Icon.svelte';
</script>

<div class="toasts" role="status" aria-live="polite">
  {#each app.toasts as t (t.id)}
    <div class="toast {t.tone}" transition:fly={{ y: 24, duration: app.calm ? 0 : 260 }}>
      <Icon name={t.tone === 'good' ? 'check' : t.tone === 'bad' ? 'warning' : 'info'} size={17} />
      <span class="selectable">{t.text}</span>
      {#if t.action}<button class="do" onclick={() => { t.action!.run(); app.dismiss(t.id); }}>{t.action.label}</button>{/if}
      <button class="x" aria-label="Dismiss" onclick={() => app.dismiss(t.id)}><Icon name="close" size={14} /></button>
    </div>
  {/each}
</div>

<style>
  .toasts { position: fixed; z-index: 80; bottom: 60px; left: 50%; transform: translateX(-50%); display: grid; gap: 8px; justify-items: center; pointer-events: none; }
  .toast { display: flex; align-items: center; gap: 10px; max-width: min(620px, 86vw); padding: 9px 9px 9px 14px; border-radius: 13px; background: #14171a; color: #f4f6f0; font-weight: 550; box-shadow: 0 0 0 1px #ffffff2b, 0 12px 40px -6px #000a; pointer-events: auto; }
  .good > :global(svg:first-child) { color: #7fe3b5; } .bad > :global(svg:first-child) { color: #ff9d8c; }
  .do { padding: 5px 10px; border-radius: 8px; background: var(--sun); color: var(--on-sun); font-weight: 700; white-space: nowrap; }
  .x { display: grid; place-items: center; width: 26px; height: 26px; border-radius: 8px; } .x:hover { background: #ffffff24; }
  button:focus-visible { outline-color: var(--sun); }
</style>
