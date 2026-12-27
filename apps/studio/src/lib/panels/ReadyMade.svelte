<script lang="ts">
  // Built-in ways to launch things, shown on this theme.
  import { clone, type Theme } from '$lib/model';
  import Group from '$lib/controls/Group.svelte';
  import Thumb from '$lib/controls/Thumb.svelte';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  let { part }: { part: 'taskbar' | 'start' | 'dock' } = $props();
  const theme = $derived(doc.theme!);
  const list = $derived(app.content.launchers.filter((l) => l[part] && (part !== 'dock' || l.dock!.enabled) && (part !== 'taskbar' || l.taskbar!.styled) && (part !== 'start' || l.start!.mode !== 'windows')));
  const wear = (l: (typeof list)[number]): Theme => ({ ...doc.plain(), widgets: [], [part]: l[part] });
</script>

{#if list.length}
  <Group title="Ready-made"><div class="grid">{#each list as l (l.id)}<Thumb name={l.name} theme={wear(l)} show={{ start: part === 'start' }} on={JSON.stringify(theme[part]) === JSON.stringify(l[part])} onpick={() => { Object.assign(theme, { [part]: clone(l[part]) }); }} />{/each}</div></Group>
{/if}

<style>.grid { display: grid; grid-template-columns: 1fr 1fr; gap: 14px 12px; --ground: var(--panel); }</style>
