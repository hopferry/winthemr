<script lang="ts">
  // One icon that can be replaced: click it, or drop a picture on it.
  import Icon from '$lib/ui/Icon.svelte';
  let { name, spot, url, own, onpick, onreset }: { name: string; /** Its name in the icon pack. */ spot: string; url: string | null; /** The theme has a picture just for this. */ own: boolean; onpick: () => void; onreset: () => void } = $props();
</script>

<div class="tile" data-role={spot}>
  <button type="button" class={['face', { own }]} aria-label="{name}: choose a picture" title={name} onclick={onpick}>{#if url}<img src={url} alt="" loading="lazy" />{:else}<Icon name="plus" size={16} />{/if}</button>
  <small>{name}</small>
  {#if own}<button type="button" class="x" aria-label="{name}: undo my picture" title="Undo my picture" onclick={onreset}><Icon name="close" size={12} /></button>{/if}
</div>

<style>
  .tile { position: relative; min-width: 0; text-align: center; }
  .face { width: 100%; aspect-ratio: 1; display: grid; place-items: center; border-radius: 13px; background: var(--sink); color: var(--ink-3); } .face:hover { background: var(--press); }
  .own { box-shadow: inset 0 0 0 2px var(--sun); }
  img { width: 76%; height: 76%; object-fit: contain; }
  small { display: -webkit-box; margin-top: 3px; font-size: 11.5px; line-height: 1.25; overflow: hidden; overflow-wrap: anywhere; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; }
  .x { position: absolute; right: -5px; top: -5px; width: 24px; height: 24px; display: grid; place-items: center; border-radius: 8px; background: var(--ink); color: var(--panel); }
</style>
