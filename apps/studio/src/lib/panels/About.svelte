<script lang="ts">
  import TextInput from '$lib/controls/TextInput.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import { changes } from '$lib/theme/explain';
  import Icon from '$lib/ui/Icon.svelte';
  const t = $derived(doc.theme!);
  const does = $derived(changes(t));
</script>

<h2 class="top">About</h2>
<TextInput label="Name" bind:value={t.meta.name} max={60} /><TextInput label="Made by" placeholder="Your name or nickname" bind:value={t.meta.author} max={60} /><TextInput label="About" lines={3} placeholder="What is it like?" bind:value={t.meta.description} />
<TextInput label="Tags" hint="With commas between them" bind:value={() => t.meta.tags.join(', '), (v) => (t.meta.tags = v.split(',').map((x) => x.trimStart()).slice(0, 12))} max={200} /><TextInput label="Version" placeholder="1.0" bind:value={t.meta.version} max={20} />
<h3>This theme changes</h3>
<ul>{#each does as c, i (i)}<li><Icon name={c.icon} size={17} /><b>{c.title}</b><span class="hint cut">{c.detail}</span></li>{/each}</ul>

<style>h3 { font-size: 15px; margin: 22px 0 6px; } li { display: grid; grid-template-columns: 20px auto 1fr; gap: 9px; align-items: center; min-height: 34px; border-top: 1px solid var(--line); } li span { text-align: right; }</style>
