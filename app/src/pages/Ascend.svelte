<script lang="ts">
  import { item } from '../lib/pics';
  import { g, live, num, QTYS, refresh, s } from '../lib/state.svelte';
  import { play } from '../lib/sound';
  import { s_ } from '../lib/text';
  import Type from '../ui/Type.svelte';
  const PLATE = 3;
  const COLOURS = ['#b0427a', '#b97d08', '#66727d', '#3f8a49', '#c2502e', '#4d7f26', '#3f79c9', '#8c3b2e', '#478a42', '#9a7220', '#73777f', '#a8324a', '#4f6fb0', '#2c78b2'];
  const own = $derived(live(() => g.points()));
  const waiting = $derived(live(() => g.points_waiting()));
  const next = $derived(live(() => num(g.points_next_zone())));
  const fighting = $derived(live(() => g.in_battle()));
  const items = $derived(live(() => Array.from({ length: g.item_count() }, (_, i) => {
    const q = QTYS[s.qty];
    const price = g.item_price(i, q);
    const level = g.item_level(i);
    return { name: g.item_name(i), level, text: level > 0 ? g.item_text(i, false) : `${g.item_text(i, true)}/Lvl`, done: g.item_is_done(i), times: g.item_levels_for(i, q), price, poor: price > g.points() };
  })));
  const plate = $derived(live(() => g.plate_type()));
  const types = $derived(live(() => Array.from({ length: g.type_count() }, (_, t) => t).filter((t) => g.type_visible(t) || t === g.plate_type())));
  function buy(i: number) {
    if (g.buy_item(i, QTYS[s.qty])) play('click');
    refresh();
  }
</script>

<div class="page">
  <div class="line pools">
    <div class="card"><small>Battle Points Owned</small><b>{num(own)}</b><small class="good">{own > 0 ? `Unspent: +${num(own * g.point_percent())}% Damage` : `Unspent: +${g.point_percent()}% Damage Each`}</small></div>
    <div class="card"><small>Yours When You Ascend</small><b>{num(waiting)}</b><small class="good">Next One After Zone {next}</small></div>
  </div>
  <div class="line">
    <button class="violet grow" disabled={waiting < 1 || fighting} onclick={() => (s.window = { kind: 'ascend' })}>{waiting >= 1 ? `Ascend For ${num(waiting)} Battle Point${s_(waiting)}` : `Beat Zone ${next} To Ascend`}</button>
    <button class="qty" onclick={() => { s.qty = (s.qty + 1) % QTYS.length; refresh(); }}>Buy {QTYS[s.qty] ? `x${QTYS[s.qty]}` : 'Max'}</button>
  </div>
  <div class="scroll stack">
    <p class="note">From zone 100 on, Big ones have a {Math.round(live(() => g.points_chance()))}% chance to carry more points, and roaming legendaries bring some too. Held items are yours for good.</p>
    {#each items as x, i (i)}
      {@const pic = item(i === PLATE ? 'Silk Scarf' : x.name)}
      <div class="card item">
        <div class="line">
          <button class="blue" disabled={x.done || x.poor} onclick={() => buy(i)}>{#if x.done}MAX{:else}LVL UP{x.times === 1 ? '' : ` x${num(x.times)}`}<br />{num(x.price)} BP{/if}</button>
          <div class="grow"><div class="line name"><b class="cut">{x.name}</b><span>Lvl {num(x.level)}</span></div><div class="text">{x.text}</div></div>
          {#if pic}<img src={pic} alt="" width="42" height="42" />{:else}<i style="background:{COLOURS[i]}">{x.name[0]}</i>{/if}
        </div>
        {#if i === PLATE}<div class="types">{#each types as t}<button class:on={t === plate} aria-label={g.type_name(t)} onclick={() => { g.set_plate_type(t); refresh(); }}><Type {t} size={26} /></button>{/each}</div>{/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .pools .card { flex: 1 1 0; padding: 5px 4px; text-align: center; display: flex; flex-direction: column; }
  .pools b { font-size: 25px; font-weight: 800; color: var(--purple); }
  small { font-size: 12.5px; color: var(--soft); } small.good { color: var(--green); }
  .violet { font-weight: 800; font-size: 15px; }
  .qty { width: 92px; background: #94540f; border-color: #4f3214; font-size: 14.5px; font-weight: 800; }
  .item { flex: none; padding: 7px; }
  .item .blue { flex: 0 0 92px; height: 52px; padding: 0 2px; font-size: 14px; font-weight: 800; }
  .name { font-size: 16.5px; } .name b { flex: 1; color: var(--purple); font-weight: 800; } .name span { font-size: 14px; }
  .text { font-size: 13.5px; color: var(--soft); }
  i { flex: 0 0 42px; height: 42px; display: grid; place-items: center; border-radius: 50%; color: #fff; font: 800 20px Nunito, sans-serif; border: 3px solid #0004; }
  img { object-fit: contain; }
  .types { display: flex; flex-wrap: wrap; gap: 4px; margin-top: 7px; }
  .types button { width: 37px; min-height: 37px; padding: 0; display: grid; place-items: center; background: #8a6a45; border-color: #5c3612; }
  .types .on { background: var(--gold); border-color: #b8860b; }
</style>
