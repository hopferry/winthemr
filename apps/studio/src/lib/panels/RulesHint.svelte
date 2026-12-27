<script lang="ts">
  import { app } from '$lib/state/app.svelte';
  let { count }: { count: number } = $props();
</script>
<p class="hint">{count ? `${count} style ${count === 1 ? 'rule' : 'rules'} on top of this.` : 'Need to change one tiny thing?'} <button onclick={() => app.setLevel('code')}>Style rules are in Code</button></p>
<style>p { padding: 14px 0; border-top: 1px solid var(--line); } button { font-weight: 650; text-decoration: underline; text-underline-offset: 3px; color: var(--ink); border-radius: 4px; }</style>
