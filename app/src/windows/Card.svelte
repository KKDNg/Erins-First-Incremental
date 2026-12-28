<script lang="ts">
  import { facts, picture } from '../lib/card';
  import { darken, mix } from '../lib/colour';
  import { hand } from '../lib/save';
  import { g, s } from '../lib/state.svelte';
  import Pic from '../ui/Pic.svelte';
  const f = facts();
  // Made ready in advance: phones only open the Share sheet right after a press.
  let file = $state.raw<File | null>(null);
  void picture().then((x) => (file = x));
</script>

<div class="id" style="background:{mix(f.tint, '#fff8e4', 0.72)};border-color:{darken(f.tint, 0.25)};--deep:{darken(f.tint, 0.5)}">
  <div class="line top"><b class="grow">Trainer Card</b><small>Erin's First Incremental</small></div>
  <div class="line">
    <div class="grow"><div class="name">{f.name}</div>{#each f.lines as [k, v]}<div class="fact"><span>{k}</span><span>{v}</span></div>{/each}</div>
    {#if f.face}<Pic n={f.face} size={116} />{/if}
  </div>
  <div class="team">{#each Array(6) as _, k}<div>{#if f.party[k]}<Pic n={f.party[k]} size={44} />{/if}</div>{/each}</div>
  <div class="champion">{f.champion ? `Champion Of ${f.champion}` : 'On The Way To The First Champion'}</div>
</div>
<div class="foot"><button style="background:#8a6200" onclick={() => (s.window = { kind: 'medals' })}>Medals ({g.medal_count()})</button><button class="violet" onclick={() => (s.window = { kind: 'hall' })}>Hall Of Fame</button></div>
<div class="foot"><button class="blue" disabled={!file} onclick={() => file && hand(file)}>Save Picture</button><button onclick={() => (s.window = { kind: 'rename' })}>Change Name</button><button onclick={() => (s.window = null)}>Close</button></div>

<style>
  .id { border: 5px solid; border-radius: 16px; padding: 10px 11px; display: flex; flex-direction: column; gap: 7px; }
  .top b, .champion { color: var(--deep); font-weight: 800; } .top b { font-size: 18px; } small { color: var(--deep); font-size: 12.5px; }
  .name { font-size: 24px; font-weight: 800; }
  .fact { display: flex; justify-content: space-between; gap: 6px; font-size: 13px; white-space: nowrap; } .fact span:first-child { color: var(--soft); }
  .team { display: flex; gap: 5px; } .team div { flex: 1 1 0; min-width: 0; height: 50px; display: grid; place-items: center; background: #fff8; border: 2px solid #0003; border-radius: 10px; }
  .champion { text-align: center; font-size: 14px; }
</style>
