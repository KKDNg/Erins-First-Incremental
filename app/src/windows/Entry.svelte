<script lang="ts">
  import { g, list, s } from '../lib/state.svelte';
  import { names, size } from '../lib/text';
  import Pic from '../ui/Pic.svelte';
  import Type from '../ui/Type.svelte';
  let { number: n }: { number: number } = $props();
  const a = $derived(g.about(n) as any);
  const stats = $derived(list(g.base_stats(n)));
  const family = $derived([a.from > 0 ? `Evolves From ${g.name_of(a.from)}` : '', a.into.length ? `Evolves Into ${names(list(a.into).map((k) => g.name_of(k)))}` : ''].filter(Boolean));
  const more = $derived([g.is_legendary(n) && 'Legendary', g.has_mega(n) && 'Can Mega Evolve', g.times_shiny(n) > 0 && `Found Shiny x${g.times_shiny(n)}`, g.eggs_of(n) > 0 && `Hatched x${g.eggs_of(n)}: +${g.eggs_of(n) * g.egg_percent()}%`].filter(Boolean));
</script>

<button class="all scroll" onclick={() => (s.window = null)}>
  <span class="line"><Pic {n} size={150} /><span class="grow facts"><small>No. {String(n).padStart(4, '0')}</small><b class="name">{g.name_of(n)}</b><small>{a.category}</small>
    <span class="line">{#each list(g.types_of(n)) as t}<Type {t} size={26} />{/each}</span><span>{size(a.height)} m, {size(a.weight)} kg</span><span>Attack {stats[0]}, Speed {stats[1]}</span><span>{Math.round(g.critical_chance(n) * 100)}% Critical</span></span></span>
  <span class="text">{a.text}</span>
  {#each family as x}<span>{x}</span>{/each}
  <span class="line">Weak To {#each list(g.weak_to(n)) as t}<Type {t} size={23} />{/each}</span>
  <span class="good">{g.ability_name(n)}: {g.ability_text(n)}</span>
  {#if more.length}<span class="gold">{more.join('  ·  ')}</span>{/if}
</button>
<div class="foot"><button onclick={() => (s.window = null)}>Close</button></div>

<style>
  .all { display: flex; flex-direction: column; align-items: center; gap: 8px; padding: 0; background: none; border: 0; color: var(--ink); font-size: 15.5px; }
  .all > .line:first-child { width: 100%; gap: 12px; }
  .facts { display: flex; flex-direction: column; gap: 2px; text-align: left; }
  .name { font-size: 23px; font-weight: 800; color: var(--purple); overflow-wrap: anywhere; }
  small { font-size: 14px; color: var(--soft); }
  .text { padding: 9px 11px; background: #fff8e4; border: 2px solid var(--row-edge); border-radius: 10px; }
  .line { flex-wrap: wrap; justify-content: center; } .facts .line, .all > .line:first-child { flex-wrap: nowrap; justify-content: flex-start; }
  .gold { color: #8a6200; }
</style>
