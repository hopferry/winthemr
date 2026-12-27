<script lang="ts">
  import { onMount } from 'svelte';
  import { backend } from '$lib/backend';
  import TextInput from '$lib/controls/TextInput.svelte';
  import { snapshot } from '$lib/render/desktop';
  import { app, sample } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import { asks } from '$lib/theme/explain';
  import Dialog from './Dialog.svelte';
  import Icon from './Icon.svelte';

  let { onclose }: { onclose: () => void } = $props();
  const theme = $derived(doc.theme!);
  let picture = $state<{ url: string; bytes: Uint8Array } | null>(null);
  let working = $state(false);
  const notes = $derived(asks(theme));
  let tags = $state(doc.theme!.meta.tags.join(', '));

  onMount(() => { void draw(); return () => { if (picture) URL.revokeObjectURL(picture.url); }; });
  async function draw() {
    try { const blob = await snapshot(doc.plain(), theme.meta.id, sample, 1280, 720); picture = { url: URL.createObjectURL(blob), bytes: new Uint8Array(await blob.arrayBuffer()) }; } catch (e) { console.error(e); }
  }
  async function send() {
    working = true;
    theme.meta.tags = tags.split(',').map((t) => t.trim().toLowerCase()).filter(Boolean).slice(0, 12);
    theme.meta.version ||= '1.0';
    await doc.settle();
    try { const where = await backend.exportTheme(doc.plain(), picture?.bytes ?? null); if (where) { app.toast(`Saved to ${where}`, 'good'); onclose(); } } catch (e) { app.toast(`Could not save it. ${e instanceof Error ? e.message : e}`, 'bad'); }
    working = false;
  }
</script>

<Dialog title="Share your theme" {onclose} width={820}>
  <div class="split">
    <figure>{#if picture}<img src={picture.url} alt="Preview of {theme.meta.name}" />{:else}<span class="hint">Taking a picture…</span>{/if}</figure>
    <div class="form">
      <TextInput label="Name" bind:value={theme.meta.name} max={60} />
      <TextInput label="Made by" placeholder="Your name or nickname" bind:value={theme.meta.author} max={60} />
      <TextInput label="About" placeholder="What is it like?" lines={3} bind:value={theme.meta.description} max={400} />
      <TextInput label="Tags" placeholder="calm, dark, space" bind:value={tags} max={200} />
    </div>
  </div>
  {#if notes.length}<p class="note"><Icon name="info" size={16} />People will be told that {notes.length === 1 ? 'one part' : `${notes.length} parts`} of this theme can run a script or open things.</p>{/if}
  <div class="row end"><p class="hint grow">One file with everything in it. Notes you typed on your desktop stay with you.</p><button class="btn big main" disabled={working || !theme.meta.name.trim()} onclick={send}><Icon name="share" />{working ? 'Saving…' : 'Save the file'}</button></div>
</Dialog>

<style>
  .split { display: grid; grid-template-columns: 1.15fr 1fr; gap: 22px; } figure { margin: 0; align-self: start; aspect-ratio: 16 / 9; display: grid; place-items: center; border-radius: 12px; overflow: hidden; background: var(--sink); box-shadow: 0 0 0 5px #14171a; } img { width: 100%; display: block; }
  .form { margin-top: -6px; } .note { display: flex; gap: 8px; margin-top: 16px; color: var(--ink-2); } .end { margin-top: 18px; gap: 20px; }
</style>
