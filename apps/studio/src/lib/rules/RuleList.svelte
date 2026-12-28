<script lang="ts">
  import { clone, defaultOf, type Rule, type Trigger } from '$lib/model';
  import Icon from '$lib/ui/Icon.svelte';
  import RuleCard from './RuleCard.svelte';
  import type { Cast } from './words';
  let { rules, cast, pick = () => true, first, who = '', label = 'New rule', ontry }: { rules: Rule[]; cast: Cast; /** Which of them to show. */ pick?: (r: Rule) => boolean; /** What a new one starts with. */ first?: () => Trigger[]; who?: string; label?: string; ontry?: (r: Rule) => void } = $props();
  const shown = $derived(rules.filter(pick));
</script>

<div class="rules">
  {#each shown as r (r)}<RuleCard rule={r} {cast} {who} ontry={ontry && (() => ontry(r))} onremove={() => rules.splice(rules.indexOf(r), 1)} oncopy={() => rules.splice(rules.indexOf(r) + 1, 0, clone($state.snapshot(r) as Rule))} />{/each}
  <button type="button" class="btn small new" onclick={() => rules.push({ ...defaultOf<Rule>('Rule'), when: first?.() ?? [] })}><Icon name="plus" size={14} />{label}</button>
</div>

<style>.rules { display: grid; gap: 9px; } .new { justify-self: start; }</style>
