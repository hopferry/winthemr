<script lang="ts">
  // When … if … do …, read as one sentence.
  import type { Condition, Rule } from '$lib/model';
  import Popover from '$lib/controls/Popover.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import AddWord from './AddWord.svelte';
  import SlotWord from './SlotWord.svelte';
  import { type Cast, type Said } from './words';
  import Words from './Words.svelte';
  let { rule, cast, onremove, oncopy, ontry, who = '' }: { rule: Rule; cast: Cast; onremove: () => void; oncopy: () => void; ontry?: () => void; /** New words are about this actor. */ who?: string } = $props();
  let more = $state(false);
  const said = (v: unknown) => v as Said;
  const flip = (i: number) => { const c = rule.onlyIf[i]; rule.onlyIf[i] = c.type === 'not' ? c.not : ({ type: 'not', not: $state.snapshot(c) } as Condition); };
</script>

{#snippet dots()}<span class="btn flat small square"><Icon name="more" size={16} weight={3} /></span>{/snippet}
{#snippet drop(label: string, go: () => void)}<button type="button" class="x" aria-label={label} title={label} onclick={go}><Icon name="close" size={12} /></button>{/snippet}

{#snippet tools()}<div class="tools">
    {#if rule.off}<span class="hint">Off</span>{/if}
    {#if ontry}<button type="button" class="btn flat small square" aria-label="Try it now" title="Try it now" onclick={ontry}><Icon name="play" size={12} /></button>{/if}
    <Popover button={dots} label="More about this rule" width={270} bind:open={more}>
      <input class="input" aria-label="Name of this rule" placeholder="Name (only for you)" maxlength="60" bind:value={rule.name} />
      <Slider label="Chance" hint="How often it really happens" min={0.01} max={1} step={0.01} scale={100} unit="%" bind:value={rule.chance} />
      <Slider label="Then rest for" min={0} max={600} step={0.5} unit="s" bind:value={rule.cooldown} />
      {#if rule.run.length > 1}<Switch label="Do only one of them" hint="A different one each time" bind:checked={rule.pickOne} />{/if}
      <Switch label="Switched on" bind:checked={() => !rule.off, (v) => (rule.off = !v)} />
      <div class="row"><button class="btn small grow" onclick={() => { more = false; oncopy(); }}><Icon name="copy" size={14} />Copy</button><button class="btn small bad grow" onclick={() => { more = false; onremove(); }}><Icon name="trash" size={14} />Delete</button></div>
    </Popover>
  </div>{/snippet}

<!-- Svelte drops a space at the edge of a block or an element, so the spaces between words are written as {' '}. -->
<article class={{ off: rule.off }} aria-label={rule.name || 'Rule'}>
  <div class="line first"><b>When</b><div>{#each rule.when as w, i (w)}<div class="part"><p>{#if i}<em>or</em>{' '}{/if}<Words part="Trigger" value={said(w)} {cast} />{#if i === rule.when.length - 1}{' '}<AddWord part="Trigger" {cast} {who} mini label="or when…" onadd={(v) => rule.when.push(v as never)} />{/if}</p>{#if rule.when.length > 1}{@render drop('Remove this', () => rule.when.splice(i, 1))}{/if}</div>{:else}<AddWord part="Trigger" {cast} {who} label="Choose when" onadd={(v) => rule.when.push(v as never)} />{/each}</div>{@render tools()}</div>
  {#if rule.onlyIf.length}<div class="line"><b>if</b><div>
    {#each rule.onlyIf as c, i (c)}<div class="part"><p>{#if i}<em>and</em>{' '}{/if}
      {#if c.type === 'any'}{#each c.any as o, j (o)}{#if j}{' '}<em>or</em>{' '}{/if}<Words part="Condition" value={said(o)} {cast} />{/each}
      {:else}<button type="button" class="not" aria-pressed={c.type === 'not'} title={c.type === 'not' ? 'Make it “is”' : 'Make it “is not”'} onclick={() => flip(i)}>{c.type === 'not' ? 'not:' : 'yes:'}</button> <Words part="Condition" value={said(c.type === 'not' ? c.not : c)} {cast} />{/if}
      {#if i === rule.onlyIf.length - 1}<AddWord part="Condition" {cast} mini label="and…" onadd={(v) => rule.onlyIf.push(v as never)} />{/if}</p>{@render drop('Remove this', () => rule.onlyIf.splice(i, 1))}</div>{/each}</div></div>{/if}
  <div class="line"><b>{rule.pickOne && rule.run.length > 1 ? 'either' : 'do'}</b><div>{#each rule.run as s, i (s)}<div class="part"><p>{#if i && rule.pickOne}<em>or</em>{' '}{/if}{#if s.after > 0 || (i > 0 && !rule.pickOne)}{const wait = $derived({ type: 'wait', get after() { return s.after; }, set after(v) { s.after = v; } } as unknown as Said)}{@render after(wait, s.after)}{' '}{/if}<Words part="Do" value={said(s.do)} {cast} /></p>{@render drop('Remove this', () => rule.run.splice(i, 1))}</div>{/each}
    {#if !rule.run.length}<AddWord part="Do" {cast} {who} label="Choose what happens" onadd={(v) => rule.run.push({ after: 0, do: v } as never)} />{/if}</div></div>
  {#if rule.run.length || !rule.onlyIf.length}<div class="more">{#if rule.run.length}<AddWord part="Do" {cast} {who} quiet label={rule.pickOne ? 'or do…' : 'and do…'} onadd={(v) => rule.run.push({ after: 0, do: v } as never)} />{/if}{#if !rule.onlyIf.length}<AddWord part="Condition" {cast} quiet label="only if…" onadd={(v) => rule.onlyIf.push(v as never)} />{/if}</div>{/if}
</article>

{#snippet after(wait: Said, seconds: number)}<SlotWord gap={{ as: 'number', min: 0, max: 60, step: 0.1, unit: 's' }} value={wait} key="after" cast={cast} label={seconds > 0 ? `after ${seconds} s` : 'and at once'} extra />{/snippet}

<style>
  article { padding: 10px 10px 8px 12px; border-radius: var(--r-l); background: var(--raise); box-shadow: inset 0 0 0 1px var(--line); }
  .off { opacity: .6; }
  .line { display: grid; grid-template-columns: 50px minmax(0, 1fr); align-items: baseline; } .line.first { grid-template-columns: 50px minmax(0, 1fr) auto; } .tools { align-self: start; display: flex; align-items: center; margin: -4px -4px 0 6px; }
  .line > b { font: 750 13px/2 var(--display); }
  .more { display: flex; flex-wrap: wrap; gap: 2px; margin: 2px 0 0 40px; }
  .part { display: flex; align-items: flex-start; gap: 4px; } p { flex: 1; min-width: 0; overflow-wrap: break-word; } em { font-style: normal; color: var(--ink-2); }
  .x { flex: none; width: 24px; height: 24px; margin-top: 1px; border-radius: 7px; display: grid; place-items: center; color: var(--ink-3); } .x:hover { background: var(--hover); color: var(--bad); }
  .not { color: var(--ink-2); padding: 0 2px; border-radius: 5px; } .not:hover { background: var(--hover); color: var(--ink); } .not[aria-pressed='true'] { color: var(--bad); font-weight: 700; }
</style>
