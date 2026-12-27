<script lang="ts">
  // A Windows setting a theme may leave alone.
  import Segment from './Segment.svelte';
  import Field from './Field.svelte';
  let { label, value = $bindable(), hint = '', yes = 'On', no = 'Off' }: { label: string; value: boolean | null; hint?: string; yes?: string; no?: string } = $props();
</script>

<Field {label} {hint}><Segment {label} bind:value options={[{ id: null, label: 'Leave' }, { id: true, label: yes }, { id: false, label: no }]} /></Field>
