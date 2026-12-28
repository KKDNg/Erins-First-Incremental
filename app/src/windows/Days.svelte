<script lang="ts">
  import { onMount } from 'svelte';
  import { days, goBackTo } from '../lib/save';
  import { num, s } from '../lib/state.svelte';
  import { s_ } from '../lib/text';
  let all = $state.raw<Awaited<ReturnType<typeof days>> | null>(null);
  let sure = $state('');
  onMount(() => void days().then((x) => (all = x)).catch(() => (all = [])));
  const nice = (day: string) => new Date(`${day}T12:00`).toLocaleDateString(undefined, { weekday: 'long', day: 'numeric', month: 'long' });
</script>

<h2>Earlier Days</h2>
<p class="note">The game keeps a copy of how every day began, for a week. Only go back if something went wrong.</p>
<div class="scroll stack">
  {#each all ?? [] as d (d.day)}
    <div class="card line"><div class="grow"><b>{nice(d.day)}</b><small>Best Zone {num(d.facts.zone)}, {num(d.facts.monsters)} Monster{s_(d.facts.monsters)}, {num(d.facts.ascensions)} Ascension{s_(d.facts.ascensions)}</small></div>
      <button class={sure === d.day ? 'fight' : ''} onclick={() => (sure === d.day ? goBackTo(d.text) : (sure = d.day))}>{sure === d.day ? 'Sure?' : 'Go Back'}</button></div>
  {/each}
  {#if all && !all.length}<p class="note">There are no copies yet. The first one comes today.</p>{/if}
</div>
<div class="foot"><button onclick={() => (s.window = { kind: 'options' })}>Back</button></div>

<style>
  .card { flex: none; padding: 7px 9px; } b { display: block; font-weight: 800; color: var(--purple); } small { font-size: 13px; color: var(--soft); }
  .card button { flex: 0 0 86px; }
</style>
