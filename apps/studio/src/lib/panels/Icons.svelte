<script lang="ts">
  import { onMount } from 'svelte';
  import { backend, type InstalledApp } from '$lib/backend';
  import { defaultOf, type IconPack } from '$lib/model';
  import AssetField from '$lib/controls/AssetField.svelte';
  import Group from '$lib/controls/Group.svelte';
  import Maybe from '$lib/controls/Maybe.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import Tri from '$lib/controls/Tri.svelte';
  import { appPicture, picture } from '$lib/render/packs';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import { files } from '$lib/state/files.svelte';
  import { PLACES } from '$lib/theme/places';
  import { oops, toTile } from '$lib/theme/tiles';
  import IconTile from './IconTile.svelte';
  const t = $derived(doc.theme!), root = $derived(t.meta.id), pack = $derived(t.icons.pack);
  const SHOWN = ['files', 'browser', 'mail', 'music', 'settings'];
  const nice = (id: string) => { const n = id.replace(/-/g, ' '); return n[0].toUpperCase() + n.slice(1); };
  let find = $state(''), apps = $state.raw<InstalledApp[] | null>(null);
  const has = (name: string) => name.toLowerCase().includes(find.trim().toLowerCase());
  const groups = $derived(PLACES.map((g) => ({ ...g, places: g.places.filter((p) => has(p.name)) })).filter((g) => g.places.length));
  const mine = $derived((apps ?? []).filter((a) => has(a.name)));
  // The same choice as on the desktop, so a pack without this picture shows its stand-in.
  const urlOf = (p: IconPack | null, role: string) => { const ref = p && picture(p, role); return ref ? backend.assetUrl(ref, root) : null; };
  const isOwn = (spot: string) => Object.keys(pack?.files ?? {}).some((key) => key.toLowerCase() === spot.toLowerCase());
  const appUrl = (a: InstalledApp) => { const ref = pack && appPicture(pack, a.key, a.role); return ref ? backend.assetUrl(ref, root) : a.icon; };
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
  async function put(spot: string, ref: string) {
    const id = root;
    try {
      const tile = await toTile(ref, id);
      // Meanwhile somebody may have pressed undo, or left for another theme.
      if (doc.theme?.meta.id !== id) return;
      clear(spot);
      t.icons.pack ??= make();
      t.icons.pack.files[spot] = tile;
    } catch (e) { oops(e); }
  }
  async function pick(spot: string) { try { const ref = await backend.pickAsset(root, 'tile'); if (ref) await put(spot, ref); } catch (e) { oops(e); } }
  // Names of programs are the same in capitals.
  function clear(spot: string) {
    for (const key of Object.keys(pack?.files ?? {})) if (key.toLowerCase() === spot.toLowerCase()) delete pack!.files[key];
  }
  function undo(spot: string) {
    clear(spot);
    // Without any picture left, everything is Windows' own again.
    if (pack && !pack.builtin && !Object.keys(pack.files).length) t.icons.pack = null;
  }
  onMount(() => { backend.apps().then((list) => (apps = list), (e) => { apps = []; oops(e); }); });
  onMount(() => files.take('icons', (list, at) => {
    const pics = list.filter((f) => f.kind === 'image'), under = at && document.elementFromPoint(at.x, at.y)?.closest<HTMLElement>('[data-role]')?.dataset.role;
    if (under && pics[0]) { void put(under, pics[0].ref); return; }
    // Files named after what they are for find their own place.
    const placed = pics.filter((f) => { const n = f.name.replace(/(-[0-9a-f]{8})?\.\w+$/, '').toLowerCase(), spot = PLACES.flatMap((g) => g.places).find((p) => n === p.role.toLowerCase() || n === p.name.toLowerCase())?.role ?? apps?.find((a) => n === a.name.toLowerCase() || n === a.key)?.key; if (spot) void put(spot, f.ref); return spot; });
    app.toast(placed.length ? `${placed.length} ${placed.length === 1 ? 'icon' : 'icons'} replaced.` : 'Drop the picture on the icon it should replace.', placed.length ? 'good' : 'bad');
  }));
  const SYSTEM = [['thisPc', 'This PC'], ['recycleEmpty', 'Empty bin'], ['recycleFull', 'Full bin'], ['user', 'Your folder'], ['network', 'Network']];
</script>

<h2 class="top">Icons</h2>
<div class="packs">
  <button type="button" class={{ on: stock }} aria-pressed={stock} onclick={() => choose(null)}><b>Windows’ own</b><small class="hint">Every icon as Windows has it</small></button>
  {#each app.content.iconPacks as p (p.id)}{const on = $derived(pack?.builtin === `builtin:iconpack/${p.id}`)}<button type="button" class={{ on }} aria-pressed={on} onclick={() => choose(p.id)}><b>{nice(p.id)}</b><span class="strip">{#each SHOWN.filter((r) => p.roles.includes(r)) as r (r)}<img src={backend.assetUrl(`builtin:iconpack/${p.id}/${r}`, '')} alt="" loading="lazy" />{/each}</span></button>{/each}
</div>

{#if pack}
  <Group title="Where">
    <p class="hint gap">The desktop follows when you press Apply.</p>
    <Switch label="Taskbar" bind:checked={pack.taskbar} /><Switch label="Desktop" hint="Put back exactly when you leave the theme" bind:checked={pack.desktop} /><Switch label="Dock and Start" bind:checked={pack.dock} />
    <Switch label="Leave other apps alone" hint="Or they all get the same picture" bind:checked={pack.keepUnknown} />
  </Group>
{/if}

<Group title="Every icon">
  <p class="hint">Click one, or drop a picture on it. Your pictures travel with the theme.</p>
  <input class="input find" type="search" placeholder="Find an app or icon" aria-label="Find an app or icon" bind:value={find} />
  {#each groups as g (g.title)}
    <h3>{g.title}</h3>{#if g.hint}<p class="hint">{g.hint}</p>{/if}
    <div class="grid">{#each g.places as p (p.role)}<IconTile name={p.name} spot={p.role} url={urlOf(pack, p.role)} own={isOwn(p.role)} onpick={() => pick(p.role)} onreset={() => undo(p.role)} />{/each}</div>
  {/each}
  {#if !apps}<h3>Apps on this PC</h3><p class="hint" role="status">Looking for your apps…</p>
  {:else if mine.length}
    <h3>Apps on this PC</h3><p class="hint">A picture here is for that one app only</p>
    <div class="grid">{#each mine as a (a.key)}<IconTile name={a.name} spot={a.key} url={appUrl(a)} own={isOwn(a.key)} onpick={() => pick(a.key)} onreset={() => undo(a.key)} />{/each}</div>
  {/if}
  {#if find && apps && !groups.length && !mine.length}<p class="hint none">Nothing is called “{find}”.</p>{/if}
</Group>

<Group title="Desktop settings" open={!pack}>
  <Tri label="Icons" yes="Show" no="Hide" bind:value={t.icons.showDesktopIcons} /><Tri label="Arrows" yes="Hide" no="Show" bind:value={t.icons.hideShortcutArrow} />
  <Maybe label="Set the size" bind:value={t.icons.desktopSize} make={() => 48}><Slider label="Size" min={16} max={256} step={8} bind:value={() => t.icons.desktopSize ?? 48, (v) => (t.icons.desktopSize = v)} /></Maybe>
  {#each SYSTEM as [id, name] (id)}<AssetField label={name} kind="icon" clearable="Leave" bind:value={() => t.icons.system[id] ?? null, (v) => { if (v) t.icons.system[id] = v; else delete t.icons.system[id]; }} />{/each}
</Group>

<style>
  .packs { display: grid; gap: 8px; margin-bottom: 14px; } .packs button { padding: 10px 13px 11px; border-radius: 13px; text-align: left; background: var(--raise); box-shadow: inset 0 0 0 1px var(--line); } .packs button:hover { box-shadow: inset 0 0 0 1px var(--ink-3); } .packs .on, .packs .on:hover { box-shadow: inset 0 0 0 3px var(--sun), inset 0 0 0 4px #14171a; } .packs b { display: block; font: 750 14px var(--display); }
  .strip { display: flex; gap: 9px; margin-top: 8px; } .strip img { width: 40px; height: 40px; object-fit: contain; }
  .gap { margin-bottom: 10px; } .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(64px, 1fr)); gap: 12px 8px; margin-top: 8px; }
  .find { width: 100%; margin: 10px 0 2px; } h3 { margin: 16px 0 0; font: 700 13px var(--display); } .none { margin-top: 12px; }
</style>
