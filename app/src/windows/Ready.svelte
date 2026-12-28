<script lang="ts">
  import { handleEvents } from '../lib/events';
  import { trainer } from '../lib/pics';
  import { g, GYMS, list, live, refresh, ROAMER, s, TOWER, TRAINERS } from '../lib/state.svelte';
  import { play } from '../lib/sound';
  import { s_ } from '../lib/text';
  import Pic from '../ui/Pic.svelte';
  import Type from '../ui/Type.svelte';
  let { region, who }: { region: number; who: number } = $props();
  const league = $derived(region < TOWER && who === GYMS);
  const foes = $derived(list(g.foes(region, who)));
  const title = $derived(region === TOWER ? `Battle Tower, Floor ${g.tower_floors() + 1}` : region === ROAMER ? `Roaming ${g.name_of(foes[0])}` : league ? `Elite Four Of ${g.region_name(region)}` : `${g.trainer_name(region, who)}, ${g.trainer_place(region, who)}`);
  const face = $derived(region < TOWER ? trainer(g.trainer_name(region, who)) : null);
  const weak = $derived.by(() => {
    const all = league ? Array.from({ length: TRAINERS - GYMS }, (_, k) => list(g.foes(region, GYMS + k))).flat() : foes;
    const count = new Map<number, number>();
    for (const n of all) for (const t of list(g.weak_to(n))) count.set(t, (count.get(t) ?? 0) + 1);
    return [...count].sort((a, b) => b[1] - a[1]).map((x) => x[0]).filter((t) => g.type_visible(t)).slice(0, 6);
  });
  const party = $derived(live(() => list(g.party()).map((i) => g.hero_number(i))));
  const guess = $derived(live(() => (league ? Array.from({ length: TRAINERS - GYMS }, (_, k) => GYMS + k) : [who]).map((w) => {
    const [takes, have] = list(g.estimate(region, w));
    const long = (t: number) => (t > 3600 ? 'Over An Hour' : t > 180 ? `${Math.ceil(t / 60)} Minutes` : `${Math.max(1, Math.ceil(t))} Second${s_(Math.max(1, Math.ceil(t)))}`);
    return { ok: takes <= have, text: league ? `${g.trainer_name(region, w)}: ${long(takes)} Of ${Math.round(have)}` : `Takes About ${long(takes)}, You Have ${Math.round(have)}`.replace('About Over', 'Over') };
  })));
  if (g.in_battle()) s.window = null;
  function best() {
    if (g.best_party_for(region, who)) play('click');
    refresh();
  }
  function go() {
    if (region === TOWER) g.fight_tower();
    else if (region === ROAMER) g.fight_roamer();
    else g.challenge(region, who);
    s.window = null; // last: `region` and `who` go with the window
    handleEvents();
    refresh();
  }
</script>

<h2>{title}</h2>
<div class="line there">
  {#if face}<img src={face} alt="" />{/if}
  <div class="grow">
    <div class="team">{#each foes as n}<Pic {n} size={foes.length === 1 ? 120 : 54} shiny={false} />{/each}</div>
    <div class="line weak">Weak To {#each weak as t}<Type {t} size={25} />{/each}</div>
  </div>
</div>
<div class="line slots">
  {#each Array(6) as _, k}<div class:full={k < party.length}>{#if k < party.length}<Pic n={party[k]} size={42} />{/if}</div>{/each}
  <button onclick={best}>Best</button>
</div>
{#each guess as x}<p class="guess" class:good={x.ok}>{x.text}</p>{/each}
<p class="note">That is without berries and X Attacks. They can make the difference.</p>
<div class="foot"><button class="fight" onclick={go}>Battle!</button><button onclick={() => (s.window = null)}>Not Yet</button></div>

<style>
  .there img { width: 92px; height: 120px; object-fit: contain; }
  .team { display: flex; flex-wrap: wrap; justify-content: center; }
  .weak { white-space: nowrap; gap: 4px; justify-content: center; margin-top: 6px; }
  .slots { gap: 4px; }
  .slots div { flex: 1 1 0; height: 48px; display: grid; place-items: center; background: #e9d5a4; border: 2px solid #c4a566; border-radius: 9px; min-width: 0; }
  .slots .full { background: #fff3cf; border-color: #b8860b; }
  .slots button { flex: 0 0 58px; height: 48px; padding: 0; background: var(--purple); font-weight: 800; }
  .guess { text-align: center; font-weight: 800; font-size: 16px; color: #a8321f; } .guess.good { color: var(--green); }
</style>
