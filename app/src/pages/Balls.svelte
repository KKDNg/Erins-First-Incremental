<script lang="ts">
  import { g, list, live, num, refresh } from '../lib/state.svelte';
  import { save } from '../lib/save';
  import { play } from '../lib/sound';
  import Ball from '../ui/Ball.svelte';
  import Pic from '../ui/Pic.svelte';
  import Type from '../ui/Type.svelte';
  const FROM = ['1st Gym', '4th Gym', '8th Gym', 'Champion'];
  const kinds = $derived(live(() => Array.from({ length: g.ball_kinds() }, (_, k) => ({ k, all: g.balls(k), free: g.balls_free(k), x: g.ball_boost(k) }))));
  const bestFree = () => [3, 2, 1, 0].find((k) => g.balls_free(k) > 0) ?? -1;
  let kind = $state(bestFree());
  let chosen = $state(0);
  // The strongest first. Only worked out again when somebody joins, so nobody jumps away under your finger.
  const heroes = $derived(live(() => g.hero_count()));
  const team = $derived(Array.from({ length: heroes - 1 }, (_, k) => k + 1).filter((i) => g.hero_level(i) > 0).map((i) => [i, g.hero_dps(i)]).sort((a, b) => b[1] - a[1]).map((x) => x[0]));
  const old = $derived(chosen ? live(() => g.hero_ball(chosen)) : -1);
  const ok = $derived(live(() => chosen > 0 && g.can_give_ball(chosen, kind)));
  const says = $derived(kind < 0 ? 'Every ball is with a monster.' : !chosen ? 'Pick a monster.'
    : !ok ? (g.in_battle() ? 'Finish the battle first.' : `${g.name_of(g.hero_number(chosen))} already has a ball that is as good.`)
    : `${g.name_of(g.hero_number(chosen))}: x${+(g.ball_boost(kind) / (old >= 0 ? g.ball_boost(old) : 1)).toFixed(2)} Damage${old >= 0 ? `, and the ${g.ball_name(old)} comes back` : ''}`);
  function give() {
    if (!g.give_ball(chosen, kind)) return;
    play('badge');
    chosen = 0;
    if (g.balls_free(kind) === 0) kind = bestFree();
    refresh();
    save();
  }
</script>

<div class="page">
<div class="scroll all">
<h2>Balls</h2>
<p class="note">A ball stays with its monster until you ascend, then it comes back.</p>
<div class="kinds">
  {#each kinds as b (b.k)}
    <button class:in={kind === b.k} disabled={b.free === 0} onclick={() => { kind = b.k; play('click'); }}><Ball kind={b.k} size={32} /><b>x{b.x}</b><span>{b.all ? `${b.free} Of ${b.all}` : FROM[b.k]}</span></button>
  {/each}
</div>
<div class="grid">
  {#each team as i (i)}
    {@const n = g.hero_number(i)}
    {@const has = live(() => g.hero_ball(i))}
    <button class:in={chosen === i} aria-pressed={chosen === i} onclick={() => { chosen = chosen === i ? 0 : i; play('click'); }}><span class="pic"><Pic {n} size={50} />{#if has >= 0}<span class="has"><Ball kind={has} size={20} /></span>{/if}</span><span class="cut">{g.name_of(n)}</span><small class="cut">{live(() => num(g.hero_dps(i)))}</small><span class="line">{#each list(g.types_of(n)) as t}<Type {t} size={16} />{/each}</span></button>
  {/each}
</div>
</div>
<p class="says" class:good={ok}>{says}</p>
<button class="go give" disabled={!ok} onclick={give}>Give The Ball</button>
</div>

<style>
  .all { flex: 1; min-height: 0; display: flex; flex-direction: column; gap: 6px; }
  .grid { flex: none; }
  .kinds { flex: none; display: grid; grid-template-columns: repeat(4, 1fr); gap: 5px; }
  .kinds button { min-width: 0; padding: 5px 2px; display: flex; flex-direction: column; align-items: center; gap: 1px; background: var(--row); border-color: var(--row-edge); color: var(--ink); font-size: 13px; }
  h2 { flex: none; } .note { flex: none; }
  b { font-size: 15px; font-weight: 800; }
  .grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 5px; align-content: start; }
  .grid button { min-width: 0; height: 110px; padding: 2px; display: flex; flex-direction: column; align-items: center; justify-content: center; background: var(--row); border-color: var(--row-edge); color: var(--ink); font-size: 13px; content-visibility: auto; contain-intrinsic-size: 80px 110px; }
  button.in { background: #ffdf7e !important; border-color: #d99a00 !important; box-shadow: inset 0 0 0 2px #d99a00; }
  .cut { max-width: 100%; } small { font-size: 12px; color: var(--soft); } .line { gap: 3px; }
  .pic { position: relative; height: 50px; } .has { position: absolute; left: -9px; bottom: -3px; }
  .give { flex: none; font-weight: 800; }
  .says { flex: none; margin: 0; text-align: center; font-weight: 700; }
</style>
