<script lang="ts">
  // One whole set of colours to pick, with its name.
  let { name, colors, onpick }: { name: string; colors: Record<string, string>; onpick: () => void } = $props();
</script>

<button class="line" onclick={onpick}><span>{name}</span><span class="bar">{#each ['bg', 'surface', 'accent', 'accent2', 'text'] as c (c)}<i style:background={colors[c]}></i>{/each}</span></button>

<style>
  .line { display: flex; width: calc(100% + 16px); margin-inline: -8px; align-items: center; justify-content: space-between; padding: 6px 8px; border-radius: 9px; font-weight: 550; } .line:hover { background: var(--hover); }
  .bar { display: flex; width: 130px; height: 24px; border-radius: 7px; overflow: hidden; box-shadow: 0 0 0 1px var(--line-2); } .bar i { flex: 1; }
</style>
