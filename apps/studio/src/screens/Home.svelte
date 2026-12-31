<script lang="ts">
  import { untrack } from 'svelte';
  import { backend } from '$lib/backend';
  import type { Theme } from '$lib/model';
  import Thumb from '$lib/controls/Thumb.svelte';
  import Desktop from '$lib/render/Desktop.svelte';
  import { app } from '$lib/state/app.svelte';
  import { fromPicture } from '$lib/state/picture.svelte';
  import { dress, PARTS, surprise, type Part } from '$lib/theme/mix';
  import Icon from '$lib/ui/Icon.svelte';
  import Popover from '$lib/controls/Popover.svelte';

  const all = $derived([...app.library, ...app.content.themes]);
  let pickedId = $state<string | null>(app.applied ?? app.resting);
  /** A mix from "Surprise me", until it is kept or left. */
  let mix = $state.raw<Theme | null>(null);
  let mixes = $state.raw<Theme[]>([]);
  let locked = $state<Part[]>([]);
  let rolls = $state(0);
  let find = $state('');
  let tag = $state<string | null>(null);
  let startOpen = $state(false);
  let strip = $state<HTMLElement>();

  const base = $derived(all.find((t) => t.meta.id === pickedId) ?? app.content.themes[0] ?? all[0]);
  const shown = $derived(mix ?? fromPicture.theme ?? base);
  const pictured = $derived(!mix && fromPicture.theme !== null);
  const look = $derived(shown ? dress(shown) : null);
  const tags = $derived.by(() => { const n = new Map<string, number>(); for (const t of all) for (const g of t.meta.tags) n.set(g, (n.get(g) ?? 0) + 1); return [...n].sort((a, b) => b[1] - a[1]).slice(0, 12).map(([g]) => g); });
  const fits = (t: Theme) => (!tag || t.meta.tags.includes(tag)) && `${t.meta.name} ${t.meta.author} ${t.meta.description} ${t.meta.tags.join(' ')}`.toLowerCase().includes(find.trim().toLowerCase());
  const mine = $derived(app.library.filter(fits)), theirs = $derived(app.content.themes.filter(fits));
  const long = $derived((shown?.meta.name.length ?? 0) > 12);

  /** Drawing every built-in look at start would take seconds on a PC without a graphics card. */
  const picture = (t: Theme) => (app.content.themes.includes(t) ? backend.assetUrl(`builtin:preview/theme/${t.meta.id}`, '') : null);
  function choose(t: Theme) { if (fromPicture.theme) locked = locked.filter((p) => p !== 'wallpaper'); mix = null; mixes = []; fromPicture.clear(); pickedId = t.meta.id; startOpen = false; }
  function step(d: number) { const i = all.findIndex((t) => t.meta.id === base?.meta.id); choose(all[(i + d + all.length) % all.length]); }
  function roll() {
    const from = shown;
    if (!from) return;
    rolls++;
    if (mix) mixes = [...mixes, mix];
    const made = surprise(from, app.content, new Set(locked));
    made.meta = { ...made.meta, id: from.meta.id, name: mixName(), author: '', description: 'Nobody has ever seen this one before.', tags: ['surprise'], preview: null };
    mix = made;
  }
  const A = ['Velvet', 'Lucky', 'Salted', 'Midnight', 'Paper', 'Electric', 'Quiet', 'Golden', 'Wild', 'Sunday', 'Neon', 'Soft'], B = ['Mango', 'Harbour', 'Static', 'Garden', 'Comet', 'Arcade', 'Lagoon', 'Parade', 'Thunder', 'Biscuit', 'Orbit', 'Jungle'];
  const mixName = () => `${A[Math.floor(Math.random() * A.length)]} ${B[Math.floor(Math.random() * B.length)]}`;
  /** A mix or a look from a picture becomes a theme of its own the moment it is used. */
  async function settled() { const made = mix ?? fromPicture.theme; if (!made) return shown; const kept = await app.keep(made); if (kept) choose(kept); return kept; }
  async function apply() { const t = await settled(); if (t) await app.apply(t); }
  async function edit() { const t = await settled(); if (t) await app.edit(t); }
  // A new picture is what somebody wants to see now, not the mix from before,
  // and a surprise should not take it away again.
  $effect(() => { if (fromPicture.sets.length) untrack(() => { mix = null; mixes = []; locked = ['wallpaper']; startOpen = false; document.querySelector('.home')?.scrollTo({ top: 0 }); }); });
  const back = () => { mix = mixes.at(-1) ?? null; mixes = mixes.slice(0, -1); };
  const toggle = (p: Part) => (locked = locked.includes(p) ? locked.filter((x) => x !== p) : [...locked, p]);

  $effect(() => { const id = base?.meta.id; untrack(() => strip?.querySelector(`[data-id="${CSS.escape(id ?? '')}"]`)?.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: app.calm ? 'auto' : 'smooth' })); });
  function arrows(e: KeyboardEvent) { if (e.key === 'ArrowRight') { e.preventDefault(); step(1); } if (e.key === 'ArrowLeft') { e.preventDefault(); step(-1); } }
</script>

{#snippet dots()}<span class="btn small square"><Icon name="more" size={15} weight={3} /></span>{/snippet}

{#if shown && look}
<div class="home scroll">
  {#if app.applied && !app.autostart}
    <p class="leaving" role="alert"><span><b>Your look will be gone after a restart.</b> WinThemr has to start with Windows to bring it back.</span><button class="btn" onclick={() => app.setAutostart(true)}>Keep my look</button></p>
  {/if}
  <section class="hero" aria-label="Chosen theme" style:--bg={look.bg} style:--fg={look.ink} style:--soft={look.soft} style:--key={look.key} style:--on-key={look.onKey}>
    <div class="say">
      <p class="by">{#if pictured}From your picture{:else if app.applied === shown.meta.id && !mix}<span class="live">On your desktop</span>{:else if app.resting === shown.meta.id && !mix}Put away when WinThemr stopped. Apply it to bring it back.{:else if mix}Surprise number {rolls}{:else if app.isMine(shown.meta.id)}Made by {shown.meta.author || 'you'}{:else}Built in{/if}</p>
      {#key shown.meta.name}<h1 class={{ long }}>{shown.meta.name}</h1>{/key}
      <p class="about">{shown.meta.description}</p>
      {#if pictured && fromPicture.sets.length > 1}
        <div class="sets" role="radiogroup" aria-label="Colours from the picture">
          {#each fromPicture.sets as s, i (s.name)}
            <button role="radio" aria-checked={fromPicture.chosen === i} onclick={() => fromPicture.choose(i)}><span class="swatch" aria-hidden="true">{#each ['bg', 'accent', 'accent2', 'text'] as c (c)}<i style:background={s.colors[c]}></i>{/each}</span>{s.name}</button>
          {/each}
        </div>
      {/if}
      <div class="acts">
        <button class="btn big paint" disabled={app.working !== null} onclick={apply}>{app.working === 'apply' ? 'Applying…' : 'Apply'}</button>
        <button class="btn big ghost" onclick={edit}><Icon name="brush" />Make it mine</button>
      </div>
    </div>
    <div class="screen">
      <div class="glass"><Desktop theme={shown} show={{ start: startOpen }} pointer shaderWidth={1280} /></div>
      <button class="peek" aria-pressed={startOpen} onclick={() => (startOpen = !startOpen)}><Icon name="start" size={15} />{startOpen ? 'Close Start' : 'Open Start'}</button>
    </div>
  </section>

  <section class="mixer" aria-label="Surprise me">
    <button class="dice" onclick={roll}><span class="die" style:--turn="{rolls * 360}deg"><Icon name="dice" size={26} /></span>Surprise me</button>
    <button class="pic" disabled={fromPicture.reading} onclick={() => app.fromPicture(true)}><Icon name="image" size={20} />{fromPicture.reading ? 'Looking…' : 'From a picture'}</button>
    <div class="reels">
      {#each PARTS as p (p.id)}
        <button class={['reel', { on: locked.includes(p.id) }]} aria-pressed={locked.includes(p.id)} title={locked.includes(p.id) ? 'Let it change' : 'Keep this part'} onclick={() => toggle(p.id)}><Icon name={locked.includes(p.id) ? 'lock' : 'unlock'} size={15} />{p.label}</button>
      {/each}
    </div>
    <button class="btn flat square" aria-label="Previous surprise" title="Previous surprise" disabled={!mix} onclick={back}><Icon name="undo" /></button>
  </section>

  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <section class="strip scroll" aria-label="All themes" bind:this={strip} onkeydown={arrows}>
    {#each all as t (t.meta.id)}<div class="cell" data-id={t.meta.id}><Thumb theme={t} still={picture(t)} name={t.meta.name} on={shown === t} onpick={() => choose(t)} /></div>{/each}
  </section>

  <section class="shelf">
    <div class="tools">
      <h2>Find a look</h2>
      <label class="search"><Icon name="search" size={16} /><input type="search" placeholder="Name, colour or mood" aria-label="Search themes" bind:value={find} /></label>
    </div>
    {#if tags.length}<div class="tags" role="group" aria-label="Tags">{#each tags as g (g)}<button aria-pressed={tag === g} onclick={() => (tag = tag === g ? null : g)}>{g}</button>{/each}</div>{/if}
    {#if mine.length}
      <h3>Yours</h3>
      <ul class="wall">{#each mine as t (t.meta.id)}
        <li><Thumb theme={t} still={picture(t)} name={t.meta.name} caption={false} on={shown === t} onpick={() => { choose(t); document.querySelector('.home')?.scrollTo({ top: 0, behavior: app.calm ? 'auto' : 'smooth' }); }} />
          <div class="row foot"><span class="grow cut name">{t.meta.name}</span>
            <button class="btn small" onclick={() => app.edit(t)}>Edit</button>
            <Popover button={dots} label="More for {t.meta.name}" width={180}>
              <button class="btn flat full" onclick={() => app.duplicate(t)}><Icon name="copy" />Duplicate</button><button class="btn flat bad full" onclick={() => app.remove(t)}><Icon name="trash" />Delete</button>
            </Popover></div></li>
      {/each}</ul>
    {/if}
    {#if theirs.length}
      <h3>Built in</h3>
      <ul class="wall">{#each theirs as t (t.meta.id)}
        <li><Thumb theme={t} still={picture(t)} name={t.meta.name} caption={false} on={shown === t} onpick={() => { choose(t); document.querySelector('.home')?.scrollTo({ top: 0, behavior: app.calm ? 'auto' : 'smooth' }); }} />
          <div class="row foot"><span class="grow cut name">{t.meta.name}</span><span class="chips" aria-hidden="true">{#each ['accent', 'accent2', 'bg', 'text'] as c (c)}<i style:background={t.palette[c]}></i>{/each}</span></div></li>
      {/each}</ul>
    {/if}
    {#if !mine.length && !theirs.length}<p class="none">Nothing like that yet. <button class="btn small" onclick={() => { find = ''; tag = null; }}>Show everything</button></p>{/if}
  </section>
</div>
{:else}
<div class="empty"><h2>No themes found</h2><p class="hint">Open a .winthemr file to get going.</p><button class="btn main" onclick={() => app.pickImport()}>Open a file</button></div>
{/if}

<style>
  .home { height: 100%; }
  .leaving { display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 10px clamp(20px, 3.2vw, 56px); background: var(--sun); color: var(--on-sun); }
  .leaving .btn { flex: none; background: var(--on-sun); color: var(--sun); }
  .hero { display: grid; grid-template-columns: minmax(270px, 1fr) minmax(0, 2.05fr); gap: clamp(20px, 3vw, 52px); align-items: center; padding: clamp(18px, 3.4vh, 44px) clamp(20px, 3.2vw, 56px) clamp(18px, 3vh, 34px); background: var(--bg); color: var(--fg); transition: background-color .5s var(--ease), color .3s; overflow: hidden; }
  .say { display: flex; flex-direction: column; gap: clamp(8px, 1.6vh, 18px); min-width: 0; }
  .by { font-weight: 600; color: var(--soft); }
  .live { display: inline-block; padding: 3px 9px; border-radius: 7px; background: var(--key); color: var(--on-key); }
  h1 { font-size: clamp(38px, 5.5vw, 104px); font-weight: 800; line-height: .9; letter-spacing: -.025em; overflow-wrap: anywhere; hyphens: auto; animation: settle .55s var(--ease); }
  h1.long { font-size: clamp(32px, 4.3vw, 80px); }
  @keyframes settle { from { opacity: 0; transform: translateX(-14px); } }
  .about { font-size: clamp(13.5px, 1.15vw, 17px); line-height: 1.45; color: var(--soft); max-width: 38ch; text-wrap: pretty; }
  .acts { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 4px; }
  .paint { --bg: var(--key); --fg: var(--on-key); background: var(--key); color: var(--on-key); min-width: 116px; }
  .paint:hover:not(:disabled) { background: color-mix(in oklab, var(--key), var(--on-key) 12%); }
  .ghost { background: transparent; color: inherit; box-shadow: inset 0 0 0 2px color-mix(in srgb, currentColor 45%, transparent); padding-bottom: 0; }
  .ghost:hover:not(:disabled) { background: color-mix(in srgb, currentColor 12%, transparent); }
  .hero :focus-visible { outline-color: currentColor; }
  .sets { display: grid; grid-template-columns: repeat(4, minmax(0, 76px)); gap: 12px; }
  .sets button { display: grid; gap: 5px; justify-items: start; min-width: 0; font-weight: 600; font-size: 12.5px; color: var(--soft); border-radius: 9px; }
  .swatch { display: flex; width: 100%; height: 30px; border-radius: 9px; overflow: hidden; box-shadow: 0 0 0 1px color-mix(in srgb, currentColor 40%, transparent); transition: transform .2s var(--spring); } .swatch i { flex: 1; } .swatch i:first-child { flex: 1.6; }
  .sets button:hover .swatch { transform: translateY(-2px); } .sets [aria-checked='true'] { color: var(--fg); } .sets [aria-checked='true'] .swatch { box-shadow: 0 0 0 2px var(--bg), 0 0 0 4.5px var(--fg); }
  .screen { position: relative; max-width: calc((100vh - var(--bar) - 250px) * 1.78); min-width: min(100%, 520px); width: 100%; justify-self: end; }
  .glass { border-radius: 14px; overflow: hidden; box-shadow: 0 0 0 6px #14171a, 0 0 0 7.5px color-mix(in srgb, var(--fg) 30%, transparent), 0 30px 70px -20px #000b; }
  .peek { position: absolute; right: 12px; top: 12px; display: flex; align-items: center; gap: 6px; padding: 6px 11px; border-radius: 9px; background: #14171ad9; color: #fff; font-weight: 600; font-size: 12.5px; opacity: 0; transition: opacity .15s; }
  .screen:hover .peek, .peek:focus-visible, .peek[aria-pressed='true'] { opacity: 1; }

  .mixer { display: flex; align-items: center; gap: 14px; padding: 10px clamp(20px, 3.2vw, 56px); background: #14171a; color: #f4f6f0; }
  .dice { display: flex; align-items: center; gap: 10px; min-height: 44px; padding: 0 18px 3px 12px; border-radius: 13px; background: var(--sun); color: var(--on-sun); font: 800 16px var(--display); letter-spacing: -.01em; white-space: nowrap; box-shadow: inset 0 -4px 0 #7a5c0066; transition: transform .1s; }
  .dice:hover { background: #ffdc4d; } .dice:active { transform: translateY(2px); box-shadow: inset 0 -1px 0 #7a5c0066; }
  .pic { display: flex; align-items: center; gap: 9px; min-height: 44px; padding: 0 16px 0 13px; border-radius: 13px; background: #f4f6f0; color: #14171a; font: 800 16px var(--display); letter-spacing: -.01em; white-space: nowrap; transition: transform .1s; }
  .pic:hover { background: #fff; } .pic:active { transform: translateY(2px); }
  .die { display: block; transform: rotate(var(--turn)); transition: transform .7s var(--spring); }
  .reels { display: flex; gap: 6px; flex: 1; min-width: 0; overflow-x: auto; scrollbar-width: none; padding: 3px; }
  .reel { display: flex; align-items: center; gap: 7px; min-height: 36px; padding: 0 12px; border-radius: 10px; font-weight: 600; white-space: nowrap; color: #c6cdc9; box-shadow: inset 0 0 0 1px #ffffff2e; transition: background-color .15s; }
  .reel:hover { background: #ffffff1a; } .reel.on { background: #f4f6f0; color: #14171a; }
  .mixer .btn { color: #f4f6f0; --fg: #f4f6f0; --hover: #ffffff1f; }
  .mixer :focus-visible { outline-color: #fff; }

  .strip { display: flex; gap: 14px; padding: 16px clamp(20px, 3.2vw, 56px) 14px; background: var(--panel); border-bottom: 1px solid var(--line); scroll-padding-inline: 60px; }
  .cell { flex: 0 0 clamp(148px, 12.5vw, 220px); }
  .shelf { padding: 34px clamp(20px, 3.2vw, 56px) 60px; }
  .tools { display: flex; align-items: end; justify-content: space-between; gap: 20px; flex-wrap: wrap; }
  h2 { font-size: clamp(26px, 2.6vw, 40px); } h3 { font-size: 17px; margin: 30px 0 14px; }
  .search { display: flex; align-items: center; gap: 8px; width: min(320px, 100%); padding: 0 12px; border-radius: 12px; background: var(--raise); box-shadow: inset 0 0 0 1px var(--line-2); }
  .search:focus-within { box-shadow: inset 0 0 0 2.5px var(--focus); } .search input { flex: 1; min-width: 0; min-height: 40px; border: 0; background: none; outline: none; }
  .search input::placeholder { color: var(--ink-3); opacity: 1; }
  .tags { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 16px; }
  .tags button { padding: 5px 12px; border-radius: 9px; font-weight: 600; font-size: 12.5px; color: var(--ink-2); box-shadow: inset 0 0 0 1px var(--line-2); }
  .tags button:hover { background: var(--hover); color: var(--ink); } .tags button[aria-pressed='true'] { background: var(--ink); color: var(--ground); }
  .wall { display: grid; grid-template-columns: repeat(auto-fill, minmax(clamp(210px, 21vw, 340px), 1fr)); gap: 26px 20px; }
  .foot { margin-top: 9px; min-height: 28px; gap: 5px; } .name { font-weight: 650; font-size: 14px; }
  .chips { display: flex; } .chips i { width: 16px; height: 16px; margin-left: -5px; border-radius: 6px; box-shadow: 0 0 0 1.5px var(--ground); }
  .full { width: 100%; justify-content: flex-start; } .none { margin-top: 30px; }
  .empty { height: 100%; display: grid; place-content: center; justify-items: center; gap: 12px; }
</style>
