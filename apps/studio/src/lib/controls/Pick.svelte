<script lang="ts" generics="T extends string | null">
  import Field from './Field.svelte';
  let { label, options, value = $bindable(), hint = '' }: { label: string; options: readonly (readonly [T, string])[]; value: T; hint?: string } = $props();
</script>

<Field {label} {hint}>
  <select class="input" aria-label={label} value={value ?? ''} onchange={(e) => (value = options.find(([id]) => (id ?? '') === e.currentTarget.value)![0])}>
    {#each options as [id, name] (id)}<option value={id ?? ''}>{name}</option>{/each}
  </select>
</Field>
