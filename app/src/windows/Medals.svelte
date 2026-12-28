<script lang="ts">
  import { g, num, s } from '../lib/state.svelte';
  import { LEVELS } from '../lib/text';
  import Icon from '../ui/Icon.svelte';
  const all = Array.from({ length: g.medal_kinds() }, (_, k) => g.medal(k) as any);
</script>

<h2>Medals</h2>
<p class="note good">{g.medal_count()} Medals: +{g.medal_percent()}% Gold</p>
<div class="scroll grid">
  {#each all as d}<div class="line card" class:have={d.have > 0}><Icon name="medal{d.have === 0 ? 0 : Math.min(3, Math.max(1, Math.ceil((3 * d.have) / d.all)))}" size={32} /><div class="grow"><b class="cut">{d.name} {LEVELS[d.have]}</b><small>{d.what}</small><small class="good">{d.next > 0 ? `${num(d.now)} / ${num(d.next)}` : 'All Done!'}</small></div></div>{/each}
</div>
<div class="foot"><button onclick={() => (s.window = { kind: 'card' })}>Back</button></div>

<style>
  .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 5px; align-content: start; }
  .card { min-width: 0; padding: 5px 6px; background: #ecdbb0; border-color: #cfae6e; }
  .have { background: #ffe9a8; border-color: #d99a00; }
  b, small { display: block; } b { font-size: 14.5px; font-weight: 800; } small { font-size: 12px; color: var(--soft); } small.good { color: var(--green); }
</style>
