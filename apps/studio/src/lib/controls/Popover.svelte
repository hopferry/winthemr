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
  let trigger: HTMLButtonElement, panel: HTMLDivElement, inside: HTMLDivElement;

  const GAP = 6, EDGE = 8, TALLEST = 560;
  /** On the side with room, never past the window's edges; what does not fit scrolls. */
  function put() {
    const t = trigger.getBoundingClientRect(), below = innerHeight - t.bottom - GAP - EDGE, above = t.top - GAP - EDGE;
    if (t.bottom < 0 || t.top > innerHeight) { open = false; return; }
    const want = Math.min(TALLEST, inside.offsetHeight + panel.offsetHeight - panel.clientHeight + parseFloat(getComputedStyle(panel).paddingTop) * 2);
    const up = below < want && above > below, room = Math.min(TALLEST, Math.max(up ? above : below, 0)), h = Math.min(want, room);
    panel.style.maxHeight = `${room}px`;
    panel.style.left = `${Math.max(EDGE, Math.min(innerWidth - panel.offsetWidth - EDGE, t.left))}px`;
    panel.style.top = `${up ? t.top - GAP - h : t.bottom + GAP}px`;
  }
  // The contents arrive after the panel opens and can grow later: lists load, a search shortens them.
  $effect(() => {
    if (!open) return;
    const grown = new ResizeObserver(put), moved = (e: Event) => { if (!(e.target instanceof Node && panel.contains(e.target))) put(); };
    grown.observe(inside); addEventListener('resize', put); addEventListener('scroll', moved, true);
    return () => { grown.disconnect(); removeEventListener('resize', put); removeEventListener('scroll', moved, true); };
  });
  $effect(() => { if (!open && panel?.matches(':popover-open')) panel.hidePopover(); });
</script>

<button type="button" bind:this={trigger} class={cls} popovertarget={id} aria-label={name} title={label}>{@render button()}</button><!-- No space here: it would show in a sentence. --><div bind:this={panel} {id} popover="auto" class="pop scroll" style:width="{width}px" role="dialog" aria-label={label} ontoggle={(e) => { open = e.newState === 'open'; if (open) put(); }}>
  <div bind:this={inside}>{#if open}{@render children()}{/if}</div>
</div>

<style>
  .pop { position: fixed; inset: auto; margin: 0; padding: 12px; border: 0; border-radius: var(--r-l); max-width: calc(100vw - 16px); color: var(--ink); background: var(--panel); box-shadow: inset 0 0 0 1px var(--line-2), var(--shadow); opacity: 0; transform: translateY(-6px) scale(.98); transition: opacity .14s, transform .2s var(--ease), overlay .14s allow-discrete, display .14s allow-discrete; }
  .pop:popover-open { opacity: 1; transform: none; }
  @starting-style { .pop:popover-open { opacity: 0; transform: translateY(-6px) scale(.98); } }
</style>
