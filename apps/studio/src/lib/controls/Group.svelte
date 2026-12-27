<script lang="ts">
  // A foldable part of a panel.
  import type { Snippet } from 'svelte';
  import Icon from '$lib/ui/Icon.svelte';
  let { title, open = true, children }: { title: string; open?: boolean; children: Snippet } = $props();
</script>

<details {open}>
  <summary><span>{title}</span><Icon name="down" size={16} /></summary>
  <div class="body">{@render children()}</div>
</details>

<style>
  details { border-top: 1px solid var(--line); padding: 2px 0; }
  details:first-child { border-top: 0; }
  summary { display: flex; align-items: center; justify-content: space-between; min-height: 40px; list-style: none; font: 750 14px var(--display); font-stretch: 112%; letter-spacing: -.005em; border-radius: 8px; }
  summary :global(svg) { color: var(--ink-3); transition: transform .2s var(--ease); }
  details:not([open]) summary :global(svg) { transform: rotate(-90deg); }
  summary:hover :global(svg) { color: var(--ink); }
  .body { padding-bottom: 12px; }
</style>
