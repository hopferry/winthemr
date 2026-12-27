<script lang="ts">
  // A small picture that comes alive under the pointer. With a ready-made
  // `still`, nothing is drawn until then.
  import type { Snippet } from 'svelte';
  import type { Theme } from '$lib/model';
  import Desktop from '$lib/render/Desktop.svelte';
  import type { Show } from '$lib/render/desktop';
  let { theme, root, name, on = false, onpick, show = {}, extra, caption = true, still }: { theme: Theme; root?: string; name: string; on?: boolean; onpick: () => void; show?: Partial<Show>; extra?: Snippet; caption?: boolean; still?: string | null } = $props();
  let awake = $state(false), broken = $state(false);
</script>

<button type="button" class={['thumb', { on }]} aria-pressed={on} aria-label={name} onclick={onpick} onpointerenter={() => (awake = true)} onpointerleave={() => (awake = false)} onfocus={() => (awake = true)} onblur={() => (awake = false)}>
  <span class="pic">{#if still && !broken}<img src={still} alt="" loading="lazy" decoding="async" onerror={() => (broken = true)} />{/if}{#if awake || !still || broken}<span class={{ over: still && !broken }}><Desktop {theme} {root} {show} playing={awake} fps={24} shaderWidth={360} label="" /></span>{/if}</span>
  {#if caption}<span class="cap cut">{name}</span>{/if}
  {@render extra?.()}
</button>

<style>
  .thumb { position: relative; display: block; width: 100%; border-radius: 10px; }
  img { display: block; width: 100%; aspect-ratio: 16 / 9; object-fit: cover; background: var(--sink); } .over { position: absolute; inset: 0; }
  .pic { position: relative; display: block; border-radius: 10px; overflow: hidden; box-shadow: 0 0 0 1px var(--line-2); transition: transform .25s var(--spring), box-shadow .15s; }
  .thumb:hover .pic { transform: translateY(-2px) scale(1.015); }
  .thumb:active .pic { transform: scale(.98); }
  .on .pic { box-shadow: 0 0 0 2px var(--ground), 0 0 0 4.5px var(--focus); }
  .cap { display: block; margin-top: 6px; font-size: 12.5px; font-weight: 600; }
</style>
