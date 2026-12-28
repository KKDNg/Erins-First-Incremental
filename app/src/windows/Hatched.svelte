<script lang="ts">
  import { g, list, s } from '../lib/state.svelte';
  import { names } from '../lib/text';
  import Pic from '../ui/Pic.svelte';
  let { number }: { number: number } = $props();
  const times = $derived(g.eggs_of(number));
  const team = $derived(list(g.family_on_team(number)).map((n) => g.name_of(n)));
</script>

<button class="all" onclick={() => (s.window = null)}>
  <h2>The Egg Hatched!</h2><Pic n={number} size={180} /><b>{g.name_of(number)}</b>
  <span class="good">+{g.egg_percent()}% Damage For Its Whole Family</span>
  {#if times > 1}<span class="good">Hatched x{times}: +{times * g.egg_percent()}% Now</span>{/if}
  <span class="note">{team.length ? `It helps ${names(team)} on your team.` : 'Nobody from this family is on your team yet. The bonus waits for them.'} You keep it for good, also when you ascend.</span>
</button>
<div class="foot"><button onclick={() => (s.window = null)}>Close</button></div>

<style>
  .all { display: flex; flex-direction: column; align-items: center; gap: 7px; background: none; border: 0; color: var(--ink); font-size: 16px; }
  b { font-size: 23px; font-weight: 800; }
</style>
