<script lang="ts">
  let { checked = $bindable(false), label, hint = '', onchange }: { checked?: boolean; label: string; hint?: string; onchange?: (on: boolean) => void } = $props()
</script>

<label title={hint}>
  <input type="checkbox" role="switch" bind:checked onchange={() => onchange?.(checked)} />
  <span class="track"></span>
  <span class="text">{label}</span>
</label>

<style>
  label { display: inline-flex; align-items: center; gap: 9px; color: var(--quiet); cursor: pointer; transition: color 0.15s; }
  label:hover { color: #fff; }
  input { position: absolute; opacity: 0; }
  .track { position: relative; width: 32px; height: 18px; border-radius: 99px; background: rgb(255 255 255 / 0.18); transition: background 0.2s; flex: none; }
  .track::after { content: ''; position: absolute; left: 3px; top: 3px; width: 12px; height: 12px; border-radius: 50%; background: #fff; transition: transform 0.25s var(--spring); }
  input:checked + .track { background: var(--a); }
  input:checked + .track::after { transform: translateX(14px); }
  input:focus-visible + .track { outline: 2px solid #fff; outline-offset: 3px; }
</style>
