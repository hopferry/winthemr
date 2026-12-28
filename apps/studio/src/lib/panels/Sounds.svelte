<script lang="ts">
  // One place for every sound: Windows' own, one for each thing that happens,
  // and music.
  import { onMount } from 'svelte';
  import { backend, type RuleSet } from '$lib/backend';
  import { clone, defaultOf, uid, type Do, type Playlist, type Rule, type Trigger } from '$lib/model';
  import AssetField from '$lib/controls/AssetField.svelte';
  import Group from '$lib/controls/Group.svelte';
  import Pick from '$lib/controls/Pick.svelte';
  import Popover from '$lib/controls/Popover.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import AddWord from '$lib/rules/AddWord.svelte';
  import RuleList from '$lib/rules/RuleList.svelte';
  import Words from '$lib/rules/Words.svelte';
  import { cast } from '$lib/rules/cast.svelte';
  import type { Said } from '$lib/rules/words';
  import { hush, play, soundName } from '$lib/sound/play';
  import SoundList from '$lib/sound/SoundList.svelte';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import { files, type Dropped } from '$lib/state/files.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import type { IconName } from '$lib/ui/icons';

  const t = $derived(doc.theme!), a = $derived(t.audio), root = $derived(t.meta.id);
  type Sound = Extract<Do, { type: 'sound' }>;
  const sys = (event: string): Trigger => ({ type: 'system', event, app: null });
  const MOMENTS: [string, IconName, string, Trigger][] = [
    ['open', 'window', 'An app opens', sys('appOpen')], ['close', 'close', 'An app closes', sys('appClose')], ['min', 'minus', 'A window is minimised', sys('windowMinimize')], ['max', 'maximize', 'A window is maximised', sys('windowMaximize')], ['focus', 'front', 'You switch windows', sys('windowFocus')],
    ['start', 'start', 'Start opens', sys('startOpen')], ['dock', 'dock', 'You click the dock', sys('dockClick')], ['message', 'bell', 'A message pops up', sys('notification')], ['volume', 'volume', 'The volume changes', sys('volumeChange')], ['bin', 'trash', 'The bin changes', sys('recycleBin')],
    ['sign', 'power', 'You sign in', sys('signIn')], ['unlock', 'unlock', 'You unlock the PC', sys('unlock')], ['lock', 'lock', 'The PC is locked', sys('lock')], ['plug', 'bolt', 'The charger goes in', sys('chargerOn')], ['unplug', 'battery', 'The charger comes out', sys('chargerOff')], ['low', 'battery', 'The battery is low', sys('batteryLow')],
    ['usb', 'usb', 'A device is plugged in', sys('deviceOn')], ['hour', 'clock', 'Every full hour', { type: 'hour' }],
  ];
  const soundOf = (r: Rule) => r.run[0]?.do as Sound;
  /** A plain "this sound for that moment"; anything more is shown as a sentence. */
  const isPlain = (r: Rule, w?: Trigger) => r.when.length === 1 && !r.onlyIf.length && r.run.length === 1 && r.run[0].do.type === 'sound' && MOMENTS.some(([, , , x]) => (!w || x === w) && JSON.stringify(x) === JSON.stringify(r.when[0]));
  const plainFor = (w: Trigger) => t.rules.find((r) => isPlain(r, w));
  function set(w: Trigger, name: string, sounds: string[]) {
    const had = plainFor(w);
    if (had && sounds.length) soundOf(had).sounds = sounds;
    else if (had) t.rules.splice(t.rules.indexOf(had), 1);
    else if (sounds.length) t.rules.push({ ...defaultOf<Rule>('Rule'), name, when: [clone(w)], run: [{ after: 0, do: { type: 'sound', sounds, volume: 0.8, vary: 0 } }] });
  }
  async function hear(ref: string | undefined, volume = 1, vary = 0) { if (!ref) return; try { await play(ref, root, volume * a.volume * a.effects, vary); } catch (e) { app.toast((e as Error).message, 'bad'); } }
  const hearRule = (r: Rule) => { for (const s of r.run) if (s.do.type === 'sound') { const d = s.do; setTimeout(() => void hear(d.sounds[Math.floor(Math.random() * d.sounds.length)], d.volume, d.vary), s.after * 1000); } };

  // A set is on when its rules or playlists are here, whatever was changed in them.
  const ofSet = (r: RuleSet) => ({ rules: new Set(r.rules.map((x) => x.name)), music: new Set(r.music.map((x) => x.id)) });
  const hasSet = (r: RuleSet) => { const own = ofSet(r); return t.rules.some((x) => own.rules.has(x.name)) || a.music.some((x) => own.music.has(x.id)); };
  function useSet(r: RuleSet, on: boolean) {
    const own = ofSet(r);
    t.rules = t.rules.filter((x) => !own.rules.has(x.name)); a.music = a.music.filter((x) => !own.music.has(x.id));
    if (!on) return;
    t.rules.push(...clone(r.rules)); a.music.push(...clone(r.music));
    if (r.rules[0]) hearRule(r.rules[0]);
  }
  const KINDS: Record<string, string> = { clicks: 'Clicks', nature: 'Nature', fun: 'For fun', time: 'Time', music: 'Music', windows: 'Windows' };
  const kinds = $derived([...new Set([...Object.keys(KINDS), ...app.content.ruleSets.map((r) => r.category)])].filter((k) => app.content.ruleSets.some((r) => r.category === k)).map((k) => [k, KINDS[k] ?? (k || 'More')] as const));
  /** The set whose description is shown. */
  let about = $state.raw<RuleSet | null>(null);

  // ------------------------------------------------------------------ music
  let listening = $state('');
  function newList(tracks: string[] = []) { const p: Playlist = { ...defaultOf<Playlist>('Playlist'), id: uid('music'), name: a.music.length ? `Music ${a.music.length + 1}` : 'Music', tracks }; a.music.push(p); }
  async function addTrack(p: Playlist) { try { const ref = await backend.pickAsset(root, 'sound'); if (ref) p.tracks.push(ref); } catch (e) { app.toast(String(e instanceof Error ? e.message : e), 'bad'); } }
  async function listen(ref: string, p: Playlist) { if (listening === ref) { hush(); return; } listening = ref; try { await play(ref, root, p.volume * a.volume * a.musicVolume); } catch (e) { app.toast((e as Error).message, 'bad'); } finally { if (listening === ref) listening = ''; } }
  onMount(() => {
    const drop = files.take('sounds', (list: Dropped[]) => {
      const refs = list.filter((f) => f.kind === 'sound').map((f) => f.ref);
      if (!refs.length) { app.toast('Drop sound files here: wav, ogg, mp3, m4a or flac.', 'bad'); return; }
      if (a.music.length) a.music[0].tracks.push(...refs); else newList(refs);
      app.toast(`${refs.length === 1 ? 'One track' : `${refs.length} tracks`} added to ${a.music[0].name}.`, 'good');
    });
    return () => { drop(); hush(); };
  });
  const WINDOWS = [['SystemNotification', 'Notification'], ['SystemAsterisk', 'Info'], ['SystemExclamation', 'Warning'], ['SystemHand', 'Error'], ['SystemQuestion', 'Question'], ['DeviceConnect', 'Plugged in'], ['DeviceDisconnect', 'Unplugged'], ['MailBeep', 'New mail'], ['LowBatteryAlarm', 'Low battery']];
  const quiet = $derived(!!a.quietFrom && !!a.quietTo);
</script>

{#snippet ours()}<span class="btn small flat">Our music</span>{/snippet}
<h2 class="top">Sounds</h2>

{#if app.content.ruleSets.length}<Group title="Ready-made">
  {#each kinds as [kind, name] (kind)}<div class="kind" role="group" aria-label={name}><span>{name}</span><div class="packs">{#each app.content.ruleSets.filter((r) => r.category === kind) as r (r.id)}{const on = $derived(hasSet(r))}<button type="button" class={{ on }} aria-pressed={on} onpointerenter={() => (about = r)} onfocus={() => (about = r)} onclick={() => useSet(r, !on)}>{r.name}</button>{/each}</div></div>{/each}
  <p class="hint about">{about?.description ?? 'Click one to hear it and switch it on. Mix as many as you like.'}</p>
</Group>{/if}

<Group title="Windows’ own sounds">
  <div class="packs"><button type="button" class={{ on: !t.sounds.pack }} aria-pressed={!t.sounds.pack} onclick={() => (t.sounds.pack = null)}>Leave mine</button>{#each app.content.sounds as p (p.id)}<button type="button" class={{ on: t.sounds.pack === p.id }} aria-pressed={t.sounds.pack === p.id} title={p.description} onclick={() => { t.sounds.pack = p.id; void hear(p.events.SystemNotification ?? Object.values(p.events)[0]); }}>{p.name}</button>{/each}</div>
  <details><summary class="hint">Change single ones</summary>{#each WINDOWS as [id, name] (id)}<AssetField label={name} kind="sound" clearable="From the set" bind:value={() => t.sounds.events[id] ?? null, (v) => { if (v) t.sounds.events[id] = v; else delete t.sounds.events[id]; }} />{/each}</details>
</Group>

<Group title="A sound when…">
  <ul class="moments">
    {#each MOMENTS as [id, icon, name, w] (id)}{const r = $derived(plainFor(w))}
      {#snippet face()}<span class={['chip cut', { set: r }]}>{r ? (soundOf(r).sounds.length > 1 ? `${soundOf(r).sounds.length} sounds` : soundName(soundOf(r).sounds[0])) : 'Add'}</span>{/snippet}
      <li><Icon name={icon} size={17} /><span class="grow">{name}</span>
        {#if r}<button type="button" class="hear" aria-label="Listen: {name}" onclick={() => hearRule(r)}><Icon name="play" size={12} /></button>{/if}
        <Popover button={face} label="Sound when: {name}" width={300}>
          <SoundList bind:sounds={() => (r ? soundOf(r).sounds : []), (v) => set(w, name, v)} />
          {#if r}{const s = $derived(soundOf(r))}<Slider label="Volume" min={0} max={1} step={0.01} scale={100} unit="%" bind:value={s.volume} /><Slider label="Different each time" min={0} max={0.5} step={0.01} scale={100} unit="%" bind:value={s.vary} /><Slider label="Chance" min={0.01} max={1} step={0.01} scale={100} unit="%" bind:value={r.chance} /><button type="button" class="btn small bad" onclick={() => set(w, name, [])}>No sound here</button>{/if}
        </Popover></li>
    {/each}
  </ul>
</Group>

<Group title="Music">
  {#each a.music as p, i (p.id)}
    <article>
      <div class="row"><input class="title grow" aria-label="Name of the playlist" maxlength="60" bind:value={p.name} /><button type="button" class="btn flat small square" aria-label="Delete {p.name}" onclick={() => a.music.splice(i, 1)}><Icon name="trash" size={15} /></button></div>
      <ol>{#each p.tracks as ref, n (n)}<li><button type="button" class="hear" aria-label="Listen to {soundName(ref)}" onclick={() => listen(ref, p)}><Icon name={listening === ref ? 'pause' : 'play'} size={12} /></button><span class="cut grow">{soundName(ref)}</span>
        {#if n}<button type="button" class="hear" aria-label="Move up" onclick={() => p.tracks.splice(n - 1, 0, ...p.tracks.splice(n, 1))}><Icon name="up" size={13} /></button>{/if}<button type="button" class="hear" aria-label="Remove {soundName(ref)}" onclick={() => p.tracks.splice(n, 1)}><Icon name="close" size={12} /></button></li>{:else}<li class="hint">Drop music files here, or add them.</li>{/each}</ol>
      <button type="button" class="btn small" onclick={() => addTrack(p)}><Icon name="plus" size={14} />Add a track</button>
      {#if app.content.music.length}<Popover button={ours} label="Add music from WinThemr" width={260}><ul class="tracks">{#each app.content.music as id (id)}{const ref = $derived(`builtin:music/${id}`)}<li><button type="button" class="hear" aria-label="Listen to {soundName(ref)}" onclick={() => listen(ref, p)}><Icon name={listening === ref ? 'pause' : 'play'} size={12} /></button><button type="button" class="grow pick" aria-pressed={p.tracks.includes(ref)} onclick={() => { if (p.tracks.includes(ref)) p.tracks = p.tracks.filter((x) => x !== ref); else p.tracks.push(ref); }}>{soundName(ref)}</button>{#if p.tracks.includes(ref)}<Icon name="check" size={14} />{/if}</li>{/each}</ul></Popover>{/if}
      <div class="when"><b>Plays</b> {#if !p.auto}only when a rule starts it{:else}by itself{#each p.onlyIf as c, k (c)}{k ? ' and' : ', if'} <Words part="Condition" value={(c.type === 'not' ? c.not : c) as unknown as Said} cast={cast(false)} /><button type="button" class="hear" aria-label="Remove this" onclick={() => p.onlyIf.splice(k, 1)}><Icon name="close" size={11} /></button>{/each} <AddWord part="Condition" cast={cast(false)} quiet label={p.onlyIf.length ? 'and…' : 'only if…'} onadd={(v) => p.onlyIf.push(v as never)} />{/if}</div>
      <Switch label="Starts by itself" bind:checked={p.auto} /><Switch label="Any order" bind:checked={p.shuffle} />
      <Slider label="Volume" min={0} max={1} step={0.01} scale={100} unit="%" bind:value={p.volume} /><Slider label="Fade" min={0} max={15} step={0.5} unit="s" bind:value={p.fade} /><Slider label="Silence between" min={0} max={600} unit="s" bind:value={p.gap} />
    </article>
  {/each}
  <button type="button" class="btn small" onclick={() => newList()}><Icon name="plus" size={14} />New playlist</button>
</Group>

<Group title="How loud, and when not">
  <Slider label="Everything" min={0} max={1} step={0.01} scale={100} unit="%" bind:value={a.volume} /><Slider label="Sounds" min={0} max={1} step={0.01} scale={100} unit="%" bind:value={a.effects} /><Slider label="Music" min={0} max={1} step={0.01} scale={100} unit="%" bind:value={a.musicVolume} />
  <Pick label="When other apps play" options={[['pause', 'Pause our music'], ['lower', 'Turn it down'], ['off', 'Play on']] as [string, string][]} bind:value={a.whenOthersPlay} />
  <Switch label="Silent in full screen" hint="Games, films, presentations" bind:checked={a.muteInFullScreen} />
  <Switch label="Quiet hours" bind:checked={() => quiet, (on) => { a.quietFrom = on ? '22:00' : ''; a.quietTo = on ? '07:00' : ''; }} />
  {#if quiet}<div class="row hours"><input class="input" type="time" aria-label="Quiet from" bind:value={() => a.quietFrom, (v) => { if (v) a.quietFrom = v; }} />until<input class="input" type="time" aria-label="Quiet until" bind:value={() => a.quietTo, (v) => { if (v) a.quietTo = v; }} /></div>{/if}
</Group>

<Group title="Your own rules">
  <p class="hint gap">For one app only, at a time of day, by chance… Click a yellow word to change it.</p>
  <RuleList rules={t.rules} cast={cast(false)} pick={(r) => !isPlain(r)} first={() => [{ type: 'system', event: 'appOpen', app: 'notepad.exe' }]} ontry={hearRule} />
</Group>

<style>
  .kind { display: grid; grid-template-columns: 62px 1fr; gap: 10px; align-items: baseline; margin-bottom: 8px; }
  .kind > span { font-weight: 550; }
  .about { min-height: 2.7em; margin: 4px 0 0; }
  .packs { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 8px; } .packs button { padding: 7px 12px; border-radius: 9px; background: var(--sink); font-weight: 600; } .packs button:hover { background: var(--press); } .packs .on { background: var(--sun); color: var(--on-sun); }
  .moments { margin: 0 -6px; } .moments li { display: flex; align-items: center; gap: 9px; min-height: 36px; padding: 0 6px; border-radius: 9px; font-weight: 550; } .moments li:hover { background: var(--hover); } .moments li > :global(svg) { color: var(--ink-2); }
  .chip { display: block; max-width: 116px; padding: 4px 10px; border-radius: 8px; font-size: 12.5px; font-weight: 600; color: var(--ink-2); box-shadow: inset 0 0 0 1px var(--line-2); } .chip:hover { color: var(--ink); box-shadow: inset 0 0 0 1px var(--ink-3); } .set, .set:hover { background: var(--sun); color: var(--on-sun); box-shadow: none; }
  .hear { width: 26px; height: 26px; border-radius: 8px; display: inline-grid; place-items: center; flex: none; vertical-align: middle; } .hear:hover { background: var(--press); }
  article { padding: 8px 12px 10px; margin-bottom: 10px; border-radius: var(--r-l); background: var(--raise); box-shadow: inset 0 0 0 1px var(--line); } .title { border: 0; background: none; padding: 4px 0; font: 750 16px var(--display); color: var(--ink); min-width: 0; } .title:focus { outline: none; box-shadow: 0 2px 0 var(--focus); }
  .tracks li { display: flex; align-items: center; gap: 6px; border-radius: 8px; padding-right: 8px; } .tracks li:hover { background: var(--hover); } .pick { text-align: left; padding: 6px 0; font-weight: 600; }
  ol { margin: 4px -4px 8px; } ol li { display: flex; align-items: center; gap: 6px; padding: 1px 4px; border-radius: 8px; font-weight: 550; } .when { line-height: 2; margin: 8px 0 4px; } .hours { gap: 10px; } .gap { margin-bottom: 10px; } summary { padding: 6px 0; }
</style>
