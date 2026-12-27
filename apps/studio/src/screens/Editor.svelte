<script lang="ts">
  import Stage from '$lib/canvas/Stage.svelte';
  import { app } from '$lib/state/app.svelte';
</script>

<Stage simple={app.level === 'easy'} />
