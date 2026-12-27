<script lang="ts">
  /** A finished or failed step: Drip, a few words and up to two buttons. */
  import type { Snippet } from 'svelte'
  import Drip from '../lib/Drip.svelte'
  let { mood, title, text, notes = [], children, extra }: { mood: 'joy' | 'happy' | 'sad'; title: string; text: string; notes?: string[]; children: Snippet; extra?: Snippet } = $props()
</script>

<section>
  <Drip size={170} {mood} />
  <h1>{title}</h1>
  <p>{text}</p>
  {#each notes as note}<p class="note">{note}</p>{/each}
  {@render extra?.()}
  <div class="buttons">{@render children()}</div>
</section>

<style>
  section { position: absolute; inset: 40px 0 0; display: flex; flex-direction: column; align-items: center; justify-content: center; padding-bottom: 26px; text-align: center; }
  h1 { margin-top: 26px; }
  p { margin-top: 12px; max-width: 32em; font-size: 16px; color: rgb(255 255 255 / 0.86); }
  .note { max-width: 46em; font-size: 13.5px; color: #ffe3b8; }
  .buttons { display: flex; gap: 8px; margin-top: 28px; }
</style>
