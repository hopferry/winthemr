<script lang="ts">
  import type { Progress } from '../lib/types'
  let { progress }: { progress: Progress } = $props()
</script>

<section role="status">
  <h1>{progress.label}</h1>
</section>

<style>
  section { position: absolute; top: 60px; left: 0; right: 0; text-align: center; text-shadow: 0 2px 18px rgb(0 0 0 / 0.35); }
  h1 { font-size: 40px; }
</style>
