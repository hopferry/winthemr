<script lang="ts">
  /** A short burst of paint drops in the theme's colours. */
  const drops = Array.from({ length: 46 }, (_, i) => {
    const angle = Math.random() * Math.PI * 2, reach = 160 + Math.random() * 330
    return { x: Math.cos(angle) * reach, y: Math.sin(angle) * reach * 0.62 - 60, size: 6 + Math.random() * 14, wait: Math.random() * 0.18, color: ['var(--a)', 'var(--b)', '#fff'][i % 3] }
  })
</script>

<div>
  {#each drops as d}<i style="--x:{d.x}px;--y:{d.y}px;width:{d.size}px;height:{d.size}px;background:{d.color};animation-delay:{d.wait}s"></i>{/each}
</div>

<style>
  div { position: absolute; left: 50%; top: 38%; }
  i { position: absolute; border-radius: 50% 50% 50% 8%; opacity: 0; animation: burst 1.5s cubic-bezier(0.1, 0.7, 0.3, 1) both; }
  @keyframes burst {
    0% { opacity: 1; transform: translate(0, 0) scale(0.2) rotate(0); }
    70% { opacity: 1; }
    100% { opacity: 0; transform: translate(var(--x), calc(var(--y) + 90px)) scale(1) rotate(200deg); }
  }
</style>
