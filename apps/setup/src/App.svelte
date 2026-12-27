<script lang="ts">
  import { fade } from 'svelte/transition'
  import { css, ground } from './lib/color'
  import Confetti from './lib/Confetti.svelte'
  import Drip from './lib/Drip.svelte'
  import Paint from './lib/Paint.svelte'
  import Switch from './lib/Switch.svelte'
  import { setup } from './lib/setup'
  import type { Choices, Info, Problem, Progress } from './lib/types'
  import Looks from './screens/Looks.svelte'
  import Message from './screens/Message.svelte'
  import Welcome from './screens/Welcome.svelte'
  import Working from './screens/Working.svelte'

  type Screen = 'welcome' | 'looks' | 'installing' | 'done' | 'failed' | 'remove' | 'removing' | 'removed'
  let info = $state<Info>()
  let screen = $state<Screen>('welcome')
  let choices = $state<Choices>({ dir: '', theme: null, autostart: false, desktopShortcut: false, allowDowngrade: false })
  let progress = $state<Progress>({ percent: 0, label: '' })
  let notes = $state<string[]>([])
  let problem = $state<Problem>({ message: '', log: null })
  let keepThemes = $state(true)
  let offerAutostart = $state(false)

  const look = $derived(info?.looks.find((l) => l.meta.id === choices.theme))
  const palette = $derived(look && screen !== 'welcome' ? look.palette : {})
  const level = $derived({
    welcome: 24, looks: 0, installing: 27 + progress.percent * 0.26, done: 104, failed: 9,
    remove: 9, removing: 53 - progress.percent * 0.26, removed: 9,
  }[screen])

  setup.then(async (s) => {
    info = await s.info()
    choices = { ...choices, dir: info.dir, autostart: info.autostart, desktopShortcut: info.desktopShortcut, theme: info.installed ? null : (info.looks[0]?.meta.id ?? null) }
    screen = info.uninstall ? 'remove' : 'welcome'
    if (info.demo) show(info.demo as Screen)
    // Two frames: the first one draws, so the window never opens empty.
    requestAnimationFrame(() => requestAnimationFrame(() => s.ready()))
  })

  /** Work that takes a blink still gets time to be seen. */
  const pause = (ms: number) => new Promise((r) => setTimeout(r, ms))
  async function work(during: Screen, after: Screen, job: (onProgress: (p: Progress) => void) => Promise<string[]>) {
    progress = { percent: 0, label: 'Getting ready' }
    screen = during
    try {
      const [result] = await Promise.all([job((p) => (progress = p)), pause(1800)])
      notes = result
      await pause(500)
      screen = after
    } catch (e) {
      problem = typeof e === 'object' && e && 'message' in e ? (e as Problem) : { message: String(e), log: null }
      screen = 'failed'
    }
  }
  const install = () => {
    offerAutostart = !!look && !choices.autostart
    return work('installing', 'done', async (p) => (await setup).install({ ...choices, allowDowngrade: info!.newer }, p))
  }
  const uninstall = () => work('removing', 'removed', async (p) => (await setup).uninstall(info!.dir, !keepThemes, p))
  const finish = async (open: string | null = null) => (await setup).finish(open)

  /** Shows one screen with made-up content, for screenshots. */
  function show(name: Screen) {
    screen = name
    offerAutostart = true
    progress = name === 'removing' ? { percent: 45, label: 'Putting your desktop back' } : { percent: 62, label: 'Moving in' }
    problem = { message: "There isn't enough free space on that drive.", log: 'C:\\Users\\Sam\\AppData\\Local\\WinThemr\\logs\\setup.log' }
  }
  const busy = $derived(screen === 'installing' || screen === 'removing')
</script>

<main style:--a={css('$accent', palette, '#7c5cff').slice(0, 7)} style:--b={css('$accent2', palette, '#22d3ee').slice(0, 7)} style:--bg={ground(palette)}>
  <Paint {level}>
    {#if busy}<div class="surfer" in:fade={{ duration: 200 }}><Drip size={150} mood={screen === 'removing' ? 'happy' : 'busy'} /></div>{/if}
    {#snippet below()}{#if busy}<p class="percent" in:fade={{ duration: 200 }}>{Math.round(progress.percent)}%</p>{/if}{/snippet}
  </Paint>

  {#if info}
    {#key screen}
      <div class="screen" in:fade={{ duration: 260, delay: 90 }} out:fade={{ duration: 110 }}>
        {#if screen === 'welcome'}
          <Welcome {info} next={() => (screen = 'looks')} update={install} close={() => finish()} />
        {:else if screen === 'looks'}
          <Looks {info} bind:choices back={() => (screen = 'welcome')} {install} />
        {:else if busy}
          <Working {progress} />
        {:else if screen === 'done'}
          <Confetti />
          <Message mood="joy" title="You're all set." text={look && !notes.length ? `${look.meta.name} is on your desktop. Now make it yours.` : 'WinThemr is ready when you are.'} {notes}>
            {#snippet extra()}
              {#if offerAutostart}<div class="keep"><Switch bind:checked={choices.autostart} onchange={async (on) => (await setup).setAutostart(choices.dir, on)} label="Start with Windows, so your look is back after a restart" /></div>{/if}
            {/snippet}
            <button class="primary" onclick={() => finish(choices.dir)}>Open WinThemr</button>
            <button class="secondary" onclick={() => finish()}>Close</button>
          </Message>
        {:else if screen === 'failed'}
          <Message mood="sad" title="That didn't work." text="{problem.message} {info.uninstall ? '' : 'Your PC is just as it was before.'}" notes={problem.log ? [`Details: ${problem.log}`] : []}>
            <button class="primary" onclick={info.uninstall ? uninstall : install}>Try again</button>
            <button class="secondary" onclick={() => finish()}>Close</button>
          </Message>
        {:else if screen === 'remove'}
          <Message mood="happy" title="Remove WinThemr?" text="Your desktop goes back to how it was before WinThemr.">
            {#snippet extra()}<div class="keep"><Switch bind:checked={keepThemes} label={keepThemes ? 'Keep my themes, in case I come back' : 'My themes will be deleted too'} /></div>{/snippet}
            <button class="primary" onclick={uninstall}>Remove</button>
            <button class="secondary" onclick={() => finish()}>Cancel</button>
          </Message>
        {:else if screen === 'removed'}
          <Message mood="happy" title={notes.length ? 'WinThemr is gone.' : 'All clean.'} text={notes.length ? 'There is something you should know:' : 'Your desktop is back how it was. Thanks for trying WinThemr.'} {notes}>
            <button class="primary" onclick={() => finish()}>Close</button>
          </Message>
        {/if}
      </div>
    {/key}
  {/if}

  <header data-tauri-drag-region>
    {#if !busy}
      <button aria-label="Minimise" onclick={async () => (await setup).minimize()}><svg viewBox="0 0 10 10"><path d="M1 5h8" /></svg></button>
      <button aria-label="Close" class="close" onclick={() => finish()}><svg viewBox="0 0 10 10"><path d="M1 1l8 8M9 1l-8 8" /></svg></button>
    {/if}
  </header>
</main>

<style>
  main { position: relative; height: 100%; overflow: hidden; transition: --a 0.6s, --b 0.6s, --bg 0.6s;
    background: radial-gradient(90% 80% at 85% 0%, color-mix(in oklab, var(--a) 26%, transparent), transparent), var(--bg); }
  .screen { position: absolute; inset: 0; }
  .surfer { position: absolute; left: 50%; top: -128px; margin-left: -75px; animation: surf 3.2s ease-in-out infinite; }
  .percent { margin-top: 74px; text-align: center; text-shadow: 0 1px 14px rgb(0 0 0 / 0.35); font: 700 34px/1 'Segoe UI Variable Display', 'Segoe UI', sans-serif; font-variant-numeric: tabular-nums; }
  .keep { margin-top: 22px; font-size: 14px; }
  header { position: absolute; top: 0; left: 0; right: 0; height: 36px; display: flex; justify-content: flex-end; }
  header button { width: 46px; height: 32px; display: grid; place-items: center; transition: background 0.12s; }
  header button:hover { background: rgb(255 255 255 / 0.12); }
  header .close:hover { background: #e5484d; }
  header svg { width: 10px; height: 10px; stroke: currentColor; fill: none; stroke-width: 1.1; pointer-events: none; }
  @keyframes surf { 0%, 100% { transform: translateY(5px) rotate(-5deg); } 50% { transform: translateY(-5px) rotate(5deg); } }
</style>
