<script lang="ts">
  import Field from './Field.svelte';
  let { label, value = $bindable(), hint = '', placeholder = '', lines = 1, max = 400 }: { label: string; value: string; hint?: string; placeholder?: string; lines?: number; max?: number } = $props();
</script>

<Field {label} {hint} stack>
  {#if lines > 1}<textarea class="input" aria-label={label} rows={lines} maxlength={max} {placeholder} bind:value></textarea>
  {:else}<input class="input" type="text" aria-label={label} maxlength={max} {placeholder} spellcheck="false" bind:value />{/if}
</Field>
