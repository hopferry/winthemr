<script lang="ts">
  import { onMount } from 'svelte';
  import { backend } from '$lib/backend';
  import { defaultOf, type IconPack } from '$lib/model';
  import AssetField from '$lib/controls/AssetField.svelte';
  import Group from '$lib/controls/Group.svelte';
  import Maybe from '$lib/controls/Maybe.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import Tri from '$lib/controls/Tri.svelte';
  import { picture } from '$lib/render/packs';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import { files } from '$lib/state/files.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  const t = $derived(doc.theme!), root = $derived(t.meta.id), pack = $derived(t.icons.pack);
  const ROLES: [string, string][] = [['files', 'Files'], ['browser', 'Browser'], ['mail', 'Mail'], ['music', 'Music'], ['photos', 'Photos'], ['video', 'Video'], ['notes', 'Notes'], ['terminal', 'Terminal'], ['settings', 'Settings'], ['store', 'Store'], ['games', 'Games'], ['chat', 'Chat'], ['code', 'Code'], ['calendar', 'Calendar'], ['calculator', 'Calculator'], ['camera', 'Camera'], ['documents', 'Documents'], ['downloads', 'Downloads'], ['folder', 'Folder'], ['trash', 'Bin'], ['trashFull', 'Full bin'], ['map', 'Maps'], ['clock', 'Clock'], ['paint', 'Paint'], ['weather', 'Weather'], ['start', 'Start'], ['other', 'Other apps']];
  const SHOWN = ['files', 'browser', 'mail', 'music', 'settings'];
  const nice = (id: string) => { const n = id.replace(/-/g, ' '); return n[0].toUpperCase() + n.slice(1); };
  // The same choice as on the desktop, so a pack without this picture shows its stand-in.
  const urlOf = (p: IconPack | null, role: string) => { const ref = p && picture(p, role); return ref ? backend.assetUrl(ref, root) : null; };
  const make = (): IconPack => ({ ...defaultOf<IconPack>('IconPack'), taskbar: true, desktop: true, dock: true });
  // Windows' own means all of them, also single system icons a theme brought along.
  const stock = $derived(!pack && !Object.keys(t.icons.system).length);
  function choose(id: string | null) {
    if (!id) {
      t.icons.pack = null; t.icons.system = {};
      // A preview only reaches the taskbar; the files on the desktop wait for Apply.
      if (app.applied) app.toast('Desktop icons go back when you apply.', 'plain', { label: 'Apply now', run: () => void doc.settle().then(() => app.apply(doc.plain())) });
      return;
    }
    t.icons.pack = { ...(pack ?? make()), builtin: `builtin:iconpack/${id}` }; }
  function put(role: string, ref: string) { t.icons.pack ??= make(); t.icons.pack.files[role] = ref; }
  async function pick(role: string) { try { const ref = await backend.pickAsset(root, 'image'); if (ref) put(role, ref); } catch (e) { app.toast(String(e instanceof Error ? e.message : e), 'bad'); } }
  onMount(() => files.take('icons', (list, at) => {
    const pics = list.filter((f) => f.kind === 'image'), under = at && document.elementFromPoint(at.x, at.y)?.closest<HTMLElement>('[data-role]')?.dataset.role;
    if (under && pics[0]) { put(under, pics[0].ref); return; }
    // Files named after what they are for find their own place.
    const placed = pics.filter((f) => { const n = f.name.replace(/(-[0-9a-f]{8})?\.\w+$/, '').toLowerCase(), role = ROLES.find(([id, name]) => n === id.toLowerCase() || n === name.toLowerCase())?.[0]; if (role) put(role, f.ref); return role; });
    app.toast(placed.length ? `${placed.length} ${placed.length === 1 ? 'icon' : 'icons'} replaced.` : 'Drop the picture on the icon it should replace.', placed.length ? 'good' : 'bad');
  }));
  const SYSTEM = [['thisPc', 'This PC'], ['recycleEmpty', 'Empty bin'], ['recycleFull', 'Full bin'], ['user', 'Your folder'], ['network', 'Network']];
</script>

<h2 class="top">Icons</h2>
<div class="packs">
  <button type="button" class={{ on: stock }} aria-pressed={stock} onclick={() => choose(null)}><b>Windows’ own</b><small class="hint">Every icon as Windows has it</small></button>
  {#each app.content.iconPacks as p (p.id)}{const on = $derived(pack?.builtin === `builtin:iconpack/${p.id}`)}<button type="button" class={{ on }} aria-pressed={on} onclick={() => choose(p.id)}><b>{nice(p.id)}</b><span class="strip">{#each SHOWN.filter((r) => p.roles.includes(r)) as r (r)}<img src={backend.assetUrl(`builtin:iconpack/${p.id}/${r}`, '')} alt="" loading="lazy" />{/each}</span></button>{/each}
  {#if !app.content.iconPacks.length && !pack}<button type="button" onclick={() => (t.icons.pack = make())}><b>My own pictures</b><small class="hint">Start an icon pack from nothing</small></button>{/if}
</div>

{#if pack}
  <Group title="Where">
    <p class="hint gap">The desktop follows when you press Apply.</p>
    <Switch label="Taskbar" bind:checked={pack.taskbar} /><Switch label="Desktop" hint="Put back exactly when you leave the theme" bind:checked={pack.desktop} /><Switch label="Dock and Start" bind:checked={pack.dock} />
    <Switch label="Leave other apps alone" hint="Or they all get the same picture" bind:checked={pack.keepUnknown} />
  </Group>
  <Group title="One by one">
    <p class="hint gap">Click an icon, or drop a picture on it.</p>
    <div class="grid">{#each ROLES as [role, name] (role)}{const url = $derived(urlOf(pack, role))}<div data-role={role}><button type="button" class={{ own: pack.files[role] }} aria-label="{name}: choose a picture" onclick={() => pick(role)}>{#if url}<img src={url} alt="" loading="lazy" />{:else}<Icon name="plus" size={16} />{/if}</button><small class="cut">{name}</small>{#if pack.files[role]}<button type="button" class="x" aria-label="{name}: back to the pack" title="Back to the pack" onclick={() => { delete pack.files[role]; }}><Icon name="close" size={11} /></button>{/if}</div>{/each}</div>
  </Group>
{/if}

<Group title="Desktop" open={!pack}>
  <Tri label="Icons" yes="Show" no="Hide" bind:value={t.icons.showDesktopIcons} /><Tri label="Arrows" yes="Hide" no="Show" bind:value={t.icons.hideShortcutArrow} />
  <Maybe label="Set the size" bind:value={t.icons.desktopSize} make={() => 48}><Slider label="Size" min={16} max={256} step={8} bind:value={() => t.icons.desktopSize ?? 48, (v) => (t.icons.desktopSize = v)} /></Maybe>
  {#each SYSTEM as [id, name] (id)}<AssetField label={name} kind="icon" clearable="Leave" bind:value={() => t.icons.system[id] ?? null, (v) => { if (v) t.icons.system[id] = v; else delete t.icons.system[id]; }} />{/each}
</Group>

<style>
  .packs { display: grid; gap: 8px; margin-bottom: 14px; } .packs button { padding: 10px 13px 11px; border-radius: 13px; text-align: left; background: var(--raise); box-shadow: inset 0 0 0 1px var(--line); } .packs button:hover { box-shadow: inset 0 0 0 1px var(--ink-3); } .packs .on, .packs .on:hover { box-shadow: inset 0 0 0 3px var(--sun), inset 0 0 0 4px #14171a; } .packs b { display: block; font: 750 14px var(--display); }
  .strip { display: flex; gap: 9px; margin-top: 8px; } .strip img { width: 40px; height: 40px; object-fit: contain; }
  .gap { margin-bottom: 10px; } .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(64px, 1fr)); gap: 12px 8px; } .grid > div { position: relative; text-align: center; } .grid button:not(.x) { width: 100%; aspect-ratio: 1; display: grid; place-items: center; border-radius: 13px; background: var(--sink); color: var(--ink-3); } .grid button:not(.x):hover { background: var(--press); } .grid img { width: 76%; height: 76%; object-fit: contain; } .grid small { display: block; margin-top: 3px; font-size: 11.5px; }
  .own { box-shadow: inset 0 0 0 2px var(--sun); } .x { position: absolute; right: -4px; top: -4px; width: 21px; height: 21px; display: grid; place-items: center; border-radius: 7px; background: var(--ink); color: var(--panel); }
</style>
