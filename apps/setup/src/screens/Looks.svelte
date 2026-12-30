<script lang="ts">
  import { css } from '../lib/color'
  import Drip from '../lib/Drip.svelte'
  import Preview from '../lib/Preview.svelte'
  import Switch from '../lib/Switch.svelte'
  import { setup } from '../lib/setup'
  import type { Choices, Info } from '../lib/types'

  let { info, choices = $bindable(), back, install }: { info: Info; choices: Choices; back: () => void; install: () => void } = $props()
  const chosen = $derived(info.looks.find((l) => l.meta.id === choices.theme))
  const ids = $derived([...info.looks.map((l) => l.meta.id as string | null), null])
  let problem = $state<string | null>(null)
  let row: HTMLElement

  async function changeFolder() {
    const folder = await (await setup).pickFolder()
    if (folder) { choices.dir = folder.dir; problem = folder.problem }
  }
  function keys(event: KeyboardEvent) {
    const move = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key]
    if (!move) return
    event.preventDefault()
    const at = (ids.indexOf(choices.theme) + move + ids.length) % ids.length
    choices.theme = ids[at]
    ;(row.children[at] as HTMLElement).focus()
  }
  const shortDir = $derived(choices.dir.length > 44 ? `${choices.dir.slice(0, 12)}…${choices.dir.slice(-30)}` : choices.dir)
</script>

<section>
  <div class="stage">
    {#if chosen}
      <Preview theme={chosen} width={536} live />
    {:else}
      <div class="own"><Drip size={120} /></div>
    {/if}
  </div>
  <div class="words">
    <h1>Pick a first look</h1>
    <p>Change anything later, or go back to your own desktop with one click.</p>
    <div class="about">
      {#if chosen}
        <div class="dots">{#each ['accent', 'accent2', 'text', 'bg'] as key}<i style:background={css(`$${key}`, chosen.palette)}></i>{/each}</div>
        <h2>{chosen.meta.name}</h2>
        <p>{chosen.meta.description}</p>
      {:else}
        <h2>Keep my desktop</h2>
        <p>Nothing changes until you pick something in WinThemr.</p>
      {/if}
    </div>
  </div>
  <div class="row" role="radiogroup" tabindex="-1" aria-label="First look" bind:this={row} onkeydown={keys}>
    {#each info.looks as look (look.meta.id)}
      {const on = $derived(look.meta.id === choices.theme)}
      <button role="radio" aria-checked={on} aria-label={look.meta.name} tabindex={on ? 0 : -1} class={{ on }} onclick={() => (choices.theme = look.meta.id)}>
        <span><Preview theme={look} width={130} /></span>{look.meta.name}
      </button>
    {/each}
    <button role="radio" aria-checked={!choices.theme} aria-label="Keep my desktop" tabindex={choices.theme ? -1 : 0} class={['keep', { on: !choices.theme }]} onclick={() => (choices.theme = null)}><span>As it is</span>Keep my desktop</button>
  </div>
</section>

<footer>
  <div class="options">
    <div class="switches">
      <Switch bind:checked={choices.desktopShortcut} label="Desktop shortcut" />
      {#if chosen}<span class="stays">WinThemr will start with Windows, so your look stays after a restart.</span>{/if}
    </div>
    <button class={['folder', { bad: problem }]} title={choices.dir} onclick={changeFolder}>{problem ?? shortDir} <u>Change</u></button>
  </div>
  <button class="secondary" onclick={back}>Back</button>
  <button class="primary" disabled={!!problem} onclick={install}>{chosen ? `Install with ${chosen.meta.name}` : 'Install'}</button>
</footer>

<style>
  section { position: absolute; inset: 44px 40px 0; display: grid; grid-template-columns: 536px 1fr; grid-template-rows: 302px 100px; gap: 18px 32px; }
  .stage { border-radius: 16px; overflow: hidden; box-shadow: 0 0 0 1px var(--line), 0 24px 60px -20px color-mix(in oklab, var(--a) 55%, transparent); }
  .own { height: 100%; display: grid; place-items: center; background: rgb(255 255 255 / 0.05); }
  .words { display: flex; flex-direction: column; }
  h1 { font-size: 36px; }
  h2 { font: 650 20px/1.2 'Segoe UI Variable Display', 'Segoe UI', sans-serif; }
  p { margin-top: 10px; color: var(--quiet); font-size: 14.5px; }
  .about { margin-top: auto; }
  .about p { margin-top: 4px; }
  .dots { display: flex; gap: 6px; margin-bottom: 12px; }
  .dots i { width: 18px; height: 18px; border-radius: 50%; box-shadow: 0 0 0 1px rgb(255 255 255 / 0.25); }
  .row { grid-column: 1 / -1; display: flex; justify-content: space-between; }
  .row button { width: 130px; font-size: 12.5px; color: var(--quiet); }
  .row span { display: grid; place-items: center; height: 73px; margin-bottom: 9px; border-radius: 12px; overflow: hidden; box-shadow: 0 0 0 1px var(--line); transition: transform 0.25s var(--spring), box-shadow 0.2s; }
  .row button:hover span { transform: translateY(-3px); }
  .row .on { color: #fff; }
  .row .on span { box-shadow: 0 0 0 2px var(--bg), 0 0 0 4.5px #fff; }
  .row button:focus-visible { outline: none; }
  .row button:focus-visible span { outline: 2px solid #fff; outline-offset: 7px; }
  .keep span { background: rgb(255 255 255 / 0.07); font-size: 13.5px; }
  footer { position: absolute; left: 40px; right: 40px; bottom: 24px; display: flex; align-items: center; gap: 6px; }
  .options { margin-right: auto; font-size: 13px; }
  .switches { display: flex; align-items: center; gap: 22px; }
  .stays { color: #fff; }
  .folder { margin-top: 7px; color: rgb(255 255 255 / 0.62); }
  .folder:hover { color: #fff; }
  .bad { color: #ffc9a0; }
  .primary:disabled { opacity: 0.4; pointer-events: none; }
</style>
