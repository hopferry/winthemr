<script lang="ts">
  // Which side of a look with a day and a night is on the stage and in the panels.
  import Segment from '$lib/controls/Segment.svelte';
  import { doc } from '$lib/state/doc.svelte';
</script>

{#if doc.theme?.dayNight?.on}
  <div><Segment label="Side to change" wide options={[{ id: 'day' as const, label: 'Day' }, { id: 'night' as const, label: 'Night' }]} bind:value={() => doc.side, (s) => doc.openSide(s)} /></div>
{/if}

<style>div { margin: 4px 0 10px; }</style>
