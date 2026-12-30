<script lang="ts">
  import { variant, type Action } from '$lib/model';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import Pick from './Pick.svelte';
  import TextInput from './TextInput.svelte';
  let { label = 'When clicked', action = $bindable(), nothing = 'Do nothing' }: { label?: string; action: Action; nothing?: string } = $props();
  const KINDS = $derived([['none', nothing], ['open', 'Open something'], ['media', 'Control music'], ['system', 'Do a Windows thing'], ['applyTheme', 'Switch theme'], ['toggleWidget', 'Show or hide a widget']] as const);
  const MEDIA = [['playPause', 'Play or pause'], ['next', 'Next song'], ['previous', 'Previous song'], ['mute', 'Mute'], ['volumeUp', 'Louder'], ['volumeDown', 'Quieter']] as const;
  const SYSTEM = [['startMenu', 'Open Start'], ['search', 'Open Search'], ['showDesktop', 'Show the desktop'], ['taskView', 'Task view'], ['settings', 'Windows Settings'], ['lock', 'Lock the PC'], ['studio', 'Open WinThemr'], ['nextLayout', 'Next window layout'], ['nextWindow', 'Go to the next window'], ['previousWindow', 'Go to the window before'], ['swapWindow', 'Swap with the next window'], ['makeMain', 'Make this the main window'], ['freeWindow', 'Let this window float, or not'], ['widerMain', 'Bigger main window'], ['narrowerMain', 'Smaller main window']] as const;
  const themes = $derived([...app.library, ...app.content.themes].map((t) => [t.meta.id, t.meta.name] as const));
  const widgets = $derived((doc.theme?.widgets ?? []).map((w) => [w.id, w.name] as const));
  function change(type: Action['type']) {
    const first = { open: { target: '' }, media: { command: 'playPause' }, system: { command: 'startMenu' }, applyTheme: { id: themes[0]?.[0] ?? '' }, toggleWidget: { id: widgets[0]?.[0] ?? '' }, none: {} }[type];
    action = variant<Action>('Action', type, first);
  }
</script>

<Pick {label} options={KINDS} bind:value={() => action.type, change} />
{#if action.type === 'open'}<TextInput label="What to open" placeholder="notepad.exe, a folder or https://…" bind:value={action.target} max={1000} />
{:else if action.type === 'media'}<Pick label="Button" options={MEDIA as unknown as [string, string][]} bind:value={action.command} />
{:else if action.type === 'system'}<Pick label="Which" options={SYSTEM as unknown as [string, string][]} bind:value={action.command} />
{:else if action.type === 'applyTheme'}<Pick label="Theme" options={themes} bind:value={action.id} />
{:else if action.type === 'toggleWidget'}<Pick label="Widget" options={widgets} bind:value={action.id} />{/if}
