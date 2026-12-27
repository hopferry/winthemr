<script lang="ts">
  import Drip from '../lib/Drip.svelte'
  import type { Info } from '../lib/types'
  let { info, next, update, close }: { info: Info; next: () => void; update: () => void; close: () => void } = $props()

  const words = $derived(
    info.newer ? { title: 'You have a newer one.', text: `WinThemr ${info.installed} is installed, and this is ${info.version}. Going back can make newer themes look different.`, go: 'Keep the newer one' }
    : !info.installed ? { title: 'Make Windows yours.', text: 'Moving wallpapers, widgets, docks, cursors and a taskbar with taste. Free and open source.', go: "Let's go" }
    : info.installed === info.version ? { title: 'WinThemr is already here.', text: 'Something not right? Install it again. Your themes and settings stay.', go: 'Install again' }
    : { title: 'A fresh coat of paint.', text: `WinThemr ${info.version} is ready to replace ${info.installed}. Your themes and settings stay.`, go: 'Update' },
  )
  /** Enter works straight away, without a focus ring that nobody asked for. */
  const focus = (button: HTMLElement) => button.focus({ focusVisible: false } as FocusOptions)
</script>

<section>
  <div class="words">
    <h1>{words.title}</h1>
    <p>{words.text}</p>
    {#if info.notice}<p class="notice">{info.notice}</p>{/if}
    <div class="buttons">
      <button class="primary" {@attach focus} onclick={info.newer ? close : info.installed ? update : next}>{words.go}</button>
      {#if info.newer}<button class="secondary" onclick={update}>Install {info.version} anyway</button>{/if}
    </div>
  </div>
  <div class="drip"><Drip size={250} /></div>
</section>
<footer>
  <span>Version {info.version}{info.sizeMb ? `, ${info.sizeMb} MB` : ''}</span>
  <span>Only for you, no admin rights needed</span>
</footer>

<style>
  section { position: absolute; inset: 40px 0 0; display: grid; grid-template-columns: 1fr 370px; align-items: center; padding: 0 0 92px 64px; }
  h1 { font-size: 58px; max-width: 8.5em; }
  p { margin-top: 18px; max-width: 25em; font-size: 17px; color: var(--quiet); }
  .notice { font-size: 14px; color: #ffd9a0; }
  .buttons { display: flex; gap: 8px; margin-top: 30px; }
  .drip { justify-self: center; align-self: end; margin-bottom: -4px; }
  footer { position: absolute; left: 64px; right: 64px; bottom: 26px; display: flex; justify-content: space-between; font-size: 13px; color: rgb(255 255 255 / 0.78); }
</style>
