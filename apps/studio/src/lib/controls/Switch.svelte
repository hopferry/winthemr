<script lang="ts">
  let { label, checked = $bindable(), hint = '' }: { label: string; checked: boolean; hint?: string } = $props();
</script>

<label class="switch">
  <span>{label}{#if hint}<small class="hint">{hint}</small>{/if}</span>
  <input type="checkbox" role="switch" bind:checked />
</label>

<style>
  .switch { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 36px; font-weight: 550; }
  small { display: block; font-weight: 450; line-height: 1.3; }
  input { appearance: none; flex: none; position: relative; width: 42px; height: 24px; margin: 0; border-radius: 9px; background: var(--sink); box-shadow: inset 0 0 0 1.5px var(--line-2); transition: background-color .15s; }
  input::after { content: ''; position: absolute; left: 4px; top: 4px; width: 16px; height: 16px; border-radius: 5px; background: var(--ink-3); transition: transform .28s var(--spring), background-color .15s; }
  input:checked { background: var(--sun); box-shadow: inset 0 0 0 1.5px #14171a; }
  input:checked::after { transform: translateX(18px); background: #14171a; }
  input:active::after { width: 20px; }
  input:checked:active::after { transform: translateX(14px); }
</style>
