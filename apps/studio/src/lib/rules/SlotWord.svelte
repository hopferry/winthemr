<script lang="ts">
  // A word in a sentence. Clicking it opens just what is needed to change it.
  import type { Action } from '$lib/model';
  import ActionField from '$lib/controls/ActionField.svelte';
  import BindField from '$lib/controls/BindField.svelte';
  import ColorList from '$lib/controls/ColorList.svelte';
  import Popover from '$lib/controls/Popover.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import { SOURCES } from '$lib/render/bindings';
  import SoundList from '$lib/sound/SoundList.svelte';
  import { DOES, DAYS, type Cast, type Said, type Slot } from './words';

  let { gap: slot, value, key, cast, label, extra = false }: { gap: Slot; value: Said; key: string; cast: Cast; label: string; /** A quiet extra after the sentence. */ extra?: boolean } = $props();
  let open = $state(false);
  const get = <T,>() => value[key] as T;
  function pick(v: unknown) { value[key] = v; open = false; }

  type Option = [unknown, string, string?];
  const options = $derived.by((): Option[] | null => {
    const tags = [...new Set(cast.actors.flatMap((a) => a.tags))].map((t): Option => [t, `Any ${t}`, 'Everyone with this tag']);
    const actors = cast.actors.map((a): Option => [a.id, a.name || a.id]);
    // Only something that is done can be about whoever set it off.
    const doing = DOES.some((w) => w.first.type === value.type);
    switch (slot.as) {
      case 'actor': return [...(slot.pointer ? [['pointer', 'The pointer'] as Option] : []), ...(slot.none ? [[null, slot.none] as Option] : []), ...actors, ...(doing && (tags.length || actors.length > 1) ? [['this', 'The same one', 'Whoever set this off'] as Option] : []), ...tags];
      case 'zone': return [[null, slot.none[0].toUpperCase() + slot.none.slice(1)], ...cast.zones.map((z): Option => [z, z])];
      case 'drop': return [[null, 'Anywhere'], ...cast.zones.map((z): Option => [z, z, 'Area']), ...actors, ...tags];
      case 'page': return [...cast.pages.map((p): Option => [p, p]), ...(doing && cast.pages.length > 2 ? [['next', 'The next one'] as Option, ['previous', 'The previous one'] as Option] : [])];
      case 'playlist': return cast.playlists.map((p) => [p.id, p.name]);
      case 'animation': return [...new Set(cast.actors.filter((a) => a.id === value[slot.of] || a.tags.includes(String(value[slot.of])) || value[slot.of] === 'this').flatMap((a) => a.animations))].map((a) => [a, a]);
      case 'choice': return slot.options.map(([id, name]) => [id, name[0].toUpperCase() + name.slice(1)]);
      case 'yes': return [[true, slot.yes[0].toUpperCase() + slot.yes.slice(1)], [false, slot.no[0].toUpperCase() + slot.no.slice(1)]];
      default: return null;
    }
  });
  const EMPTY: Partial<Record<Slot['as'], string>> = { actor: 'There is nobody on the stage yet.', page: 'Add pages on the Stage tab first.', playlist: 'Make a playlist on the Sounds page first.', animation: 'This one has no animations yet. Give it a sprite sheet.' };
  const APPS = ['notepad.exe', 'explorer.exe', 'chrome.exe', 'firefox.exe', 'msedge.exe', 'spotify.exe', 'discord.exe', 'steam.exe', 'code.exe', 'obs64.exe'];
  const TODAY: Record<string, string> = { mon: 'Mon', tue: 'Tue', wed: 'Wed', thu: 'Thu', fri: 'Fri', sat: 'Sat', sun: 'Sun' };
  const id = $props.id();
  // "12" stays a number, so comparing and adding work.
  const typed = (s: string) => (s.trim() !== '' && Number.isFinite(Number(s)) ? Number(s) : s);
</script>

{#snippet word()}<span class={['word', { missing: !label, extra }]}>{label || 'choose…'}</span>{/snippet}

<Popover button={word} label="{label || 'Choose'}, change" width={slot.as === 'sounds' || slot.as === 'action' ? 310 : 244} bind:open class="slot">
  {#if options}
    <div class="options scroll">{#each options as [v, name, note], i (i)}<button type="button" class={{ on: get() === v }} aria-pressed={get() === v} onclick={() => pick(v)}>{name}{#if note}<small class="hint">{note}</small>{/if}</button>{:else}<p class="hint">{EMPTY[slot.as] ?? 'Nothing to choose from yet.'}</p>{/each}</div>
  {:else if slot.as === 'number'}
    <Slider label={slot.words ? label[0]?.toUpperCase() + label.slice(1) : key === 'vary' ? 'Different each time' : key[0].toUpperCase() + key.slice(1)} min={slot.min} max={slot.max} step={slot.step ?? 1} unit={slot.unit ?? ''} scale={slot.scale ?? 1} bind:value={() => get<number>(), (v) => (value[key] = v)} />
  {:else if slot.as === 'time'}
    <input class="input" type="time" aria-label="Time" bind:value={() => get<string>(), (v) => { if (v) value[key] = v; }} />
  {:else if slot.as === 'days'}
    <div class="days">{#each DAYS as d (d)}<label class={{ on: get<string[]>().includes(d) }}><input class="sr" type="checkbox" checked={get<string[]>().includes(d)} onchange={() => { const now = get<string[]>(); value[key] = DAYS.filter((x) => (x === d ? !now.includes(d) : now.includes(x))); }} />{TODAY[d]}</label>{/each}</div>
  {:else if slot.as === 'app'}
    <input class="input" type="text" aria-label="Program" placeholder="notepad.exe" list="{id}-apps" spellcheck="false" bind:value={() => get<string | null>() ?? '', (v) => (value[key] = v.trim() || (slot.none ? null : ''))} />
    <datalist id="{id}-apps">{#each APPS as a (a)}<option value={a}></option>{/each}</datalist>
    <p class="hint gap">The name Task Manager shows under Details.{#if slot.none}{' '}Leave it empty for any app.{/if}</p>
  {:else if slot.as === 'name'}
    <input class="input" type="text" aria-label="Name" list="{id}-names" maxlength="40" spellcheck="false" bind:value={() => get<string>(), (v) => (value[key] = v.replace(/[^\p{L}\p{N}_-]/gu, ''))} />
    <datalist id="{id}-names">{#each cast.names as n (n)}<option value={n}></option>{/each}</datalist>
    <p class="hint gap">{slot.what === 'signal' ? 'Any word. Another rule can wait for it.' : `Show it in a text with {state.${get<string>() || 'name'}}.`}</p>
  {:else if slot.as === 'source'}
    <input class="input" type="text" aria-label="Live value" list="{id}-sources" spellcheck="false" bind:value={() => get<string>(), (v) => (value[key] = v.trim())} />
    <datalist id="{id}-sources">{#each cast.names as n (n)}<option value="state.{n}">{n}</option>{/each}{#each SOURCES as s (s.name)}<option value={s.name}>{s.label}</option>{/each}</datalist>
  {:else if slot.as === 'value'}
    <input class="input" type="text" aria-label="Value" bind:value={() => String(get() ?? ''), (v) => (value[key] = typed(v))} />
  {:else if slot.as === 'text'}
    {#if slot.live}<BindField label="Words" bind:value={() => get<string>(), (v) => (value[key] = v)} />{:else}<input class="input" type="text" aria-label="Words" placeholder={slot.placeholder} bind:value={() => get<string>(), (v) => (value[key] = v)} />{/if}
  {:else if slot.as === 'sounds'}<SoundList bind:sounds={() => get<string[]>(), (v) => (value[key] = v)} />
  {:else if slot.as === 'colors'}<ColorList label="Colours" min={0} bind:colors={() => get<string[]>(), (v) => (value[key] = v)} />
  {:else if slot.as === 'action'}<ActionField label="Do" bind:action={() => get<Action>(), (v) => (value[key] = v)} />{/if}
</Popover>

<style>
  .word { font-weight: 700; padding: 2px 2px 1px; border-radius: 6px; background: linear-gradient(var(--sun), var(--sun)) 2px calc(100% - 1px) / calc(100% - 4px) 2.5px no-repeat; transition: background-size .16s var(--ease); }
  :global(.slot):hover .word { background-size: 100% 100%; color: var(--on-sun); }
  .extra { font-weight: 550; font-size: 12.5px; color: var(--ink-2); background-size: calc(100% - 4px) 1px; margin-left: 5px; }
  .missing { color: var(--bad); }
  :global(.slot) { display: inline; line-height: 1.5; }
  .options { display: grid; max-height: 290px; margin: -4px; } .options button { padding: 7px 9px; border-radius: 8px; font-weight: 600; } .options button:hover { background: var(--hover); } .options .on { background: var(--sun); color: var(--on-sun); } .options .on small { color: inherit; } .options small { display: block; font-weight: 450; } .options p { padding: 6px; }
  .days { display: flex; gap: 4px; } .days label { flex: 1; text-align: center; padding: 6px 0; border-radius: 7px; font-size: 11.5px; font-weight: 600; background: var(--sink); } .days .on { background: var(--sun); color: var(--on-sun); } .days label:has(:focus-visible) { outline: 2.5px solid var(--focus); }
  .gap { margin-top: 6px; }
</style>
