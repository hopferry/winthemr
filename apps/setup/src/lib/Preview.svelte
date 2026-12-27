<script lang="ts">
  /** A small desktop wearing a theme. `live` moves; otherwise it is one still frame. */
  import { css, paint, rgba, stops } from './color'
  import { shaderView } from './shader'
  import type { Look, Particles, TextStyle, Widget } from './types'

  let { look, width, live = false }: { look: Look; width: number; live?: boolean } = $props()
  const theme = $derived(look.theme)
  const palette = $derived(theme.palette)
  const wallpaper = $derived(theme.wallpapers?.[0]?.source ?? { type: 'color', color: '$bg' } as const)
  const height = $derived(Math.round((width * 9) / 16))

  const backdrop = $derived.by(() => {
    if (wallpaper.type === 'color') return css(wallpaper.color, palette)
    if (wallpaper.type === 'gradient') return `linear-gradient(${90 + (wallpaper.angle ?? 0)}deg, ${stops(wallpaper.stops, palette)})`
    if (wallpaper.type === 'particles') return `linear-gradient(180deg, ${stops(wallpaper.background, palette)})`
    return `radial-gradient(120% 90% at 20% 100%, ${css('$accent', palette)}, transparent 60%), radial-gradient(110% 90% at 90% 0%, ${css('$accent2', palette)}, transparent 55%), ${css('$bg', palette)}`
  })

  /** Draws on the canvas for as long as it is on screen. */
  function animate(canvas: HTMLCanvasElement) {
    $effect(() => {
      const still = !live || matchMedia('(prefers-reduced-motion: reduce)').matches
      let draw: ((seconds: number) => void) | undefined, dispose = () => {}
      if (wallpaper.type === 'shader' && look.shader) {
        const colors = (wallpaper.colors?.length ? wallpaper.colors : ['$bg', '$accent', '$accent2', '$text']).map((c) => css(c, palette, '#000000'))
        const view = shaderView(canvas, look.shader, colors, wallpaper.params ?? {})
        if (view) { draw = view.draw; dispose = view.dispose }
      } else if (wallpaper.type === 'particles') draw = particles(canvas, wallpaper)
      if (!draw) return
      canvas.style.opacity = '1'
      // A few seconds in, so that a still frame isn't an empty start.
      draw(12)
      if (still) return dispose
      const start = performance.now()
      let frame = 0, last = 0
      const tick = (now: number) => {
        frame = requestAnimationFrame(tick)
        if (now - last < 30) return
        last = now
        draw!(12 + (now - start) / 1000)
      }
      frame = requestAnimationFrame(tick)
      return () => { cancelAnimationFrame(frame); dispose() }
    })
  }

  function particles(canvas: HTMLCanvasElement, p: Particles) {
    const c = canvas.getContext('2d')!, falls = ['snow', 'rain', 'leaves', 'matrix'].includes(p.style)
    const colors = p.colors.map((x) => css(x, palette, '#ffffff')).map((x) => rgba(x).slice(0, 3).map((n) => Math.round(n * 255)).join(' '))
    const seeds = Array.from({ length: Math.min(160, p.count) }, (_, i) => [0.618, 0.754, 0.569, 0.38].map((k) => ((i + 1) * k * 7.13) % 1))
    return (seconds: number) => {
      const { width: w, height: h } = canvas, unit = w / 1920
      c.clearRect(0, 0, w, h)
      seeds.forEach(([x, y, z, s], i) => {
        const travel = seconds * p.speed * (0.02 + z * 0.05)
        const px = ((x + (falls ? Math.sin(seconds + i) * 0.01 : travel * (s - 0.5)) + 10) % 1) * w
        const py = ((y + (falls ? travel * 2 : p.style === 'bubbles' ? -travel : travel * (z - 0.5)) + 100) % 1) * h
        const glow = 0.45 + 0.55 * Math.abs(Math.sin(seconds * (0.4 + s) + i))
        c.fillStyle = `rgb(${colors[i % colors.length]} / ${glow})`
        c.beginPath()
        if (p.style === 'rain') c.rect(px, py, 2 * unit, 26 * unit * (0.5 + z))
        else c.arc(px, py, Math.max(0.6, p.size * unit * (0.7 + z)), 0, 7)
        c.fill()
      })
    }
  }

  // ---------------------------------------------------------------- widgets
  const place = (w: Widget) => {
    const wide = w.width * w.scale, tall = w.height * w.scale, a = w.anchor.toLowerCase()
    const x = a.includes('right') ? 1920 - wide - Math.abs(w.x) : a.includes('left') ? w.x : (1920 - wide) / 2 + w.x
    const y = a.includes('bottom') ? 1080 - tall - Math.abs(w.y) : a.includes('top') ? w.y : (1080 - tall) / 2 + w.y
    return `left:${x}px;top:${y}px;width:${w.width}px;height:${w.height}px;scale:${w.scale};opacity:${w.opacity ?? 1}`
  }
  const samples: Record<string, string> = { cpu: '18', memory: '42', gpu: '7', battery: '86', weather: '21', media: 'Song title', disk: '55', net: '1.2', user: 'you' }
  /** Bindings such as `{time:HH:mm}` with believable values. */
  const fillIn = (text: string, props: Record<string, unknown> = {}) => text.replace(/\{([^}]+)\}/g, (_, body: string) => {
    const [name, format = ''] = body.split(/:(.*)/s)
    if (name === 'time' || name === 'date') return clock(format || (name === 'time' ? 'HH:mm' : 'dddd d MMMM'))
    if (name.startsWith('prop.')) return String(props[name.slice(5)] ?? '')
    return samples[name.split('.')[0]] ?? ''
  })
  const clock = (format: string) => format.replace(/HH|H|hh|h|mm|ss|tt|dddd|ddd|dd|d|MMMM|MMM|MM|yyyy/g, (t) => ({
    HH: '10', H: '10', hh: '10', h: '10', mm: '08', ss: '24', tt: 'AM', dddd: 'Friday', ddd: 'Fri', dd: '12', d: '12', MMMM: 'June', MMM: 'Jun', MM: '06', yyyy: '2026',
  })[t] ?? t)

  function textStyle(s: Partial<TextStyle> = {}) {
    const fill = s.fill ?? { type: 'solid', color: '$text' } as const
    const colour = fill.type === 'solid' ? `color:${css(fill.color, palette)}` : `background:${paint(fill, palette)};background-clip:text;color:transparent`
    const along = { left: 'start', center: 'center', right: 'end' }[s.align ?? 'left'], down = { top: 'start', middle: 'center', bottom: 'end' }[s.valign ?? 'middle']
    return `${colour};font:${s.italic ? 'italic ' : ''}${s.weight ?? 400} ${s.size ?? 16}px/1.1 '${s.font ?? 'Segoe UI Variable Display'}','Segoe UI',system-ui,sans-serif;letter-spacing:${s.letterSpacing ?? 0}px;justify-content:${along};align-items:${down}${s.glow ? `;text-shadow:0 0 ${s.glow}px currentColor` : ''}`
  }

  const bar = $derived(theme.taskbar)
  const showBar = $derived(!(theme.dock.enabled && theme.dock.replaceTaskbar) && bar.mode !== 'hidden')
  const floating = $derived(bar.styled && bar.mode !== 'full')
</script>

<div class="desk" style:width="{width}px" style:height="{height}px" style:background={backdrop}>
  {#key look}<canvas width={live ? width : 208} height={live ? height : 117} {@attach animate}></canvas>{/key}
  <div class="screen" style:scale={width / 1920}>
    {#each theme.widgets.slice(0, 8) as widget}
      <div class="widget" style={place(widget)}>
        {#each widget.layers as layer}
          {const c = $derived(layer.content)}
          <div class="layer" style="left:{layer.x}px;top:{layer.y}px;width:{layer.width}px;height:{layer.height}px;opacity:{layer.opacity ?? 1}">
            {#if c.type === 'text'}
              <span style={textStyle(c.style)}>{fillIn(c.text, widget.props)}</span>
            {:else if c.type === 'shape'}
              <i style:background={paint(c.fill, palette)} style:border-radius={c.shape === 'ellipse' ? '50%' : c.shape === 'pill' ? '999px' : `${c.radius ?? 0}px`}
                style:border={c.stroke ? `${c.stroke.width}px solid ${css(c.stroke.color, palette)}` : 'none'}></i>
            {:else if c.type === 'gauge' && (c.style ?? 'ring') !== 'bar'}
              <i class="ring" style:--color={css('$accent', palette)} style:--thick="{c.thickness ?? 8}px"></i>
            {:else if c.type === 'gauge' || c.type === 'graph' || c.type === 'visualizer'}
              <i class="bars" style:--color={css('$accent', palette)}></i>
            {:else if c.type === 'analogClock'}
              <i class="clock" style:background={paint(c.face, palette)} style:--hands={css(c.hands ?? '$text', palette)} style:--second={css(c.seconds ?? '$accent', palette)}></i>
            {/if}
          </div>
        {/each}
      </div>
    {/each}
    {#if showBar}
      <div class={['taskbar', { floating, left: bar.alignment === 'left' }]}
        style:background={bar.styled ? paint(bar.background, palette) : 'rgb(28 28 34 / .82)'} style:border-radius={floating ? `${bar.radius || 18}px` : '0'}>
        {#each { length: 7 } as _, i}<b style:background={i ? `color-mix(in oklab, ${css(i % 2 ? '$accent' : '$accent2', palette)}, #fff ${i * 9}%)` : css('$accent', palette)}></b>{/each}
        <em style:background={css('$text', palette)}></em>
      </div>
    {/if}
    {#if theme.dock.enabled}
      <div class="dock {theme.dock.edge}" style:background={paint(theme.dock.background, palette)} style:border-radius="{theme.dock.radius}px">
        {#each { length: 8 } as _, i}<b style:background="color-mix(in oklab, {css('$accent', palette)}, {css('$accent2', palette)} {i * 14}%)"></b>{/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .desk { position: relative; overflow: hidden; border-radius: inherit; }
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; transition: opacity 0.3s; }
  .screen { position: absolute; width: 1920px; height: 1080px; transform-origin: 0 0; }
  .widget { position: absolute; transform-origin: 0 0; }
  .layer { position: absolute; }
  .layer > * { display: flex; width: 100%; height: 100%; white-space: nowrap; }
  .ring { border-radius: 50%; background: conic-gradient(var(--color) 42%, rgb(255 255 255 / 0.15) 0); mask: radial-gradient(closest-side, transparent calc(100% - var(--thick)), #000 calc(100% - var(--thick) + 1px)); }
  .bars { background: linear-gradient(0deg, var(--color), transparent); opacity: 0.55; border-radius: 6px; }
  .clock { border-radius: 50%; position: relative; }
  .clock::before, .clock::after { content: ''; position: absolute; left: 50%; bottom: 50%; width: 4%; height: 26%; margin-left: -2%; border-radius: 99px; background: var(--hands); transform-origin: 50% 100%; transform: rotate(-56deg); }
  .clock::after { height: 38%; background: var(--second); transform: rotate(48deg); }
  .taskbar { position: absolute; left: 0; right: 0; bottom: 0; height: 60px; display: flex; align-items: center; justify-content: center; gap: 16px; }
  .taskbar.left { justify-content: start; padding-left: 20px; }
  .floating { left: 24px; right: 24px; bottom: 14px; }
  .taskbar em { position: absolute; right: 26px; width: 74px; height: 12px; border-radius: 9px; opacity: 0.75; }
  b { width: 34px; height: 34px; border-radius: 9px; }
  .dock { position: absolute; display: flex; gap: 14px; padding: 14px; }
  .dock b { width: 62px; height: 62px; border-radius: 16px; }
  .dock.bottom { bottom: 22px; left: 50%; transform: translateX(-50%); }
  .dock.top { top: 22px; left: 50%; transform: translateX(-50%); }
  .dock.left { left: 22px; top: 50%; transform: translateY(-50%); flex-direction: column; }
  .dock.right { right: 22px; top: 50%; transform: translateY(-50%); flex-direction: column; }
</style>
