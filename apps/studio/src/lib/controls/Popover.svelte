<script lang="ts">
  // A button with a panel that opens beside it. Escape or a click outside
  // closes it (the browser's own popover behaviour).
  import type { Snippet } from 'svelte';
  let { button, children, label, width = 264, class: cls = '', open = $bindable(false) }: { button: Snippet; children: Snippet; label: string; width?: number; class?: string; open?: boolean } = $props();
  const id = $props.id();
  // What the button shows is part of its name, or speech control cannot find it.
  let shown = $state('');
  $effect(() => { const see = () => (shown = trigger.innerText.trim()), o = new MutationObserver(see); see(); o.observe(trigger, { subtree: true, childList: true, characterData: true }); return () => o.disconnect(); });
  const name = $derived(!shown || label.includes(shown) ? label : `${label}: ${shown}`);
  let trigger: HTMLButtonElement, panel: HTMLDivElement;

  function put() {
    const t = trigger.getBoundingClientRect(), h = panel.offsetHeight, below = innerHeight - t.bottom - 14;
    panel.style.left = `${Math.max(8, Math.min(innerWidth - width - 8, t.left))}px`;
    panel.style.top = below >= h || below > t.top ? `${Math.min(t.bottom + 6, innerHeight - h - 8)}px` : `${Math.max(8, t.top - h - 6)}px`;
  }
  $effect(() => { if (!open && panel?.matches(':popover-open')) panel.hidePopover(); });
</script>

<button type="button" bind:this={trigger} class={cls} popovertarget={id} aria-label={name} title={label}>{@render button()}</button><!-- No space here: it would show in a sentence. --><div bind:this={panel} {id} popover="auto" class="pop scroll" style:width="{width}px" role="dialog" aria-label={label} ontoggle={(e) => { open = e.newState === 'open'; if (open) put(); }}>
  {#if open}{@render children()}{/if}
</div>

<style>
  .pop { position: fixed; inset: auto; margin: 0; padding: 12px; border: 0; border-radius: var(--r-l); max-height: min(560px, calc(100vh - 16px)); color: var(--ink); background: var(--panel); box-shadow: inset 0 0 0 1px var(--line-2), var(--shadow); opacity: 0; transform: translateY(-6px) scale(.98); transition: opacity .14s, transform .2s var(--ease), overlay .14s allow-discrete, display .14s allow-discrete; }
  .pop:popover-open { opacity: 1; transform: none; }
  @starting-style { .pop:popover-open { opacity: 0; transform: translateY(-6px) scale(.98); } }
</style>
