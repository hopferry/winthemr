<script lang="ts">
  import { onMount } from 'svelte';
  import { backend } from '$lib/backend';
  import type { Stats } from '$lib/model';
  import Group from '$lib/controls/Group.svelte';
  import Slider from '$lib/controls/Slider.svelte';
  import Switch from '$lib/controls/Switch.svelte';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  const p = $derived(doc.theme!.performance);
  let now = $state.raw<Stats | null>(null);
  let cpu = $state<number[]>([]);
  const LONG = 60;
  onMount(() => {
    const read = async () => { now = await backend.engine.stats().catch(() => null); if (now) cpu = [...cpu.slice(1 - LONG), now.cpuPercent]; };
    void read(); const t = setInterval(read, 1000); return () => clearInterval(t);
  });
  // What the engine calls its own parts.
  const PARTS: Record<string, string> = { wallpaper: 'Wallpaper', widgets: 'Widgets', dwm: 'Window borders', hotkeys: 'Hotkeys', dock: 'Dock', start: 'Start', fx: 'Mouse effects' };
  const top = $derived(Math.max(3, ...cpu) * 1.15);
  const line = $derived(cpu.map((v, i) => `${i ? 'L' : 'M'}${((i + LONG - cpu.length) / (LONG - 1)) * 300} ${70 - (v / top) * 64}`).join(''));
  const costs = $derived((now?.widgets ?? []).filter((c) => c.id && c.msPerSecond >= 0.05).sort((a, b) => b.msPerSecond - a.msPerSecond)), most = $derived(Math.max(4, ...costs.map((c) => c.msPerSecond)));
  const say = $derived(!now ? '' : now.cpuPercent < 1.5 ? 'Light as a feather.' : now.cpuPercent < 5 ? 'Fine for any PC.' : 'Working hard. A still wallpaper or fewer moving widgets will help.');
</script>

<h2 class="top">Speed</h2>
{#if now}
  <div class="meter" role="img" aria-label="Processor {now.cpuPercent.toFixed(1)} percent, memory {Math.round(now.memoryMb)} megabytes">
    <div class="nums"><p><b>{now.cpuPercent.toFixed(1)}<small>%</small></b>processor</p><p><b>{Math.round(now.memoryMb)}<small>MB</small></b>memory</p></div>
    <svg viewBox="0 0 300 72" preserveAspectRatio="none">{#if cpu.length > 1}<path class="area" d="{line}L300 72L{((LONG - cpu.length) / (LONG - 1)) * 300} 72Z" /><path class="line" d={line} />{/if}</svg>
  </div>
  <p class="hint">{say}</p>
  <Switch label="Pause everything" bind:checked={() => now?.paused ?? false, (on) => { void backend.engine.pause(on); if (now) now = { ...now, paused: on }; }} />
  <Group title="What costs most"><ul>{#each costs as c (c.id)}<li><span class="cut">{doc.widget(c.id)?.name || PARTS[c.id] || c.id}</span><i style:--w="{(c.msPerSecond / most) * 100}%"></i><small>{(c.msPerSecond / 10).toFixed(2)}%</small></li>{:else}<li class="hint">Nothing worth mentioning.</li>{/each}</ul></Group>
{:else}<div class="off"><p>The engine is {app.engine === 'missing' ? 'missing' : 'asleep'}, so there is nothing to measure.</p>{#if app.engine !== 'missing'}<button class="btn" onclick={() => { app.setLive(true); }}>Wake it with a preview</button>{/if}</div>{/if}
<Group title="Limits"><Slider label="Smoothness" min={10} max={144} unit="fps" bind:value={p.maxFps} /><Slider label="On battery" min={5} max={60} unit="fps" bind:value={p.batteryFps} /></Group>
<Group title="Take a break"><Switch label="When windows cover it" bind:checked={p.pauseWhenCovered} /><Switch label="In full-screen games and films" bind:checked={p.pauseOnFullscreen} /><Switch label="In battery saver" bind:checked={p.pauseOnBatterySaver} /></Group>

<style>
  .meter { position: relative; margin: 6px 0 8px; border-radius: 14px; background: #14171a; color: #f4f6f0; overflow: hidden; } .nums { display: flex; gap: 26px; padding: 16px 16px 0; } .nums p { font-weight: 550; color: #c6cdc9; } b { display: block; font: 850 36px/1 var(--display); font-stretch: 116%; letter-spacing: -.03em; font-variant-numeric: tabular-nums; color: #fff; } b small { font-size: 16px; margin-left: 3px; letter-spacing: 0; }
  svg { display: block; width: 100%; height: 72px; margin-top: 8px; } .line { fill: none; stroke: var(--sun); stroke-width: 2; vector-effect: non-scaling-stroke; } .area { fill: #ffd21f33; }
  li { display: grid; grid-template-columns: 1fr 84px 48px; align-items: center; gap: 10px; min-height: 30px; font-weight: 550; } li.hint { display: block; } li i { height: 8px; border-radius: 5px; background: linear-gradient(90deg, var(--ink) var(--w), var(--sink) 0); } li small { text-align: right; color: var(--ink-2); font-variant-numeric: tabular-nums; } .off { display: grid; gap: 12px; justify-items: start; padding: 10px 0 18px; }
</style>
