<script lang="ts">
  import { onMount, type Snippet } from 'svelte';
  import Icon from './Icon.svelte';
  let { title, onclose, children, width = 720 }: { title: string; onclose: () => void; children: Snippet; width?: number } = $props();
  let el: HTMLDialogElement;
  onMount(() => el.showModal());
</script>

<dialog bind:this={el} aria-label={title} style:width="min({width}px, 94vw)" onclose={onclose} onpointerdown={(e) => { if (e.target === el) el.close(); }}>
  <div class="in"><header><h2>{title}</h2><button class="btn flat square" aria-label="Close" onclick={() => el.close()}><Icon name="close" /></button></header>{@render children()}</div>
</dialog>

<style>
  dialog { padding: 0; border: 0; border-radius: 22px; color: var(--ink); background: var(--panel); box-shadow: 0 0 0 1px var(--line-2), 0 40px 100px -20px #000b; max-height: 92vh; overflow: auto; }
  dialog[open] { animation: up .3s var(--ease); } @keyframes up { from { opacity: 0; transform: translateY(18px) scale(.98); } }
  dialog::backdrop { background: #0b0d0ea8; }
  .in { padding: 22px 24px 24px; } header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 16px; } h2 { font-size: 28px; }
</style>
