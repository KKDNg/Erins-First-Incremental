<script lang="ts">
  import { trainer } from '../lib/pics';
  import { CHAMPION, g, GYMS, list, live, num, s, TOWER, TRAINERS } from '../lib/state.svelte';
  import { s_ } from '../lib/text';
  import Ball from '../ui/Ball.svelte';
  import Badge from '../ui/Badge.svelte';
  import Pic from '../ui/Pic.svelte';
  import Turn from '../ui/Turn.svelte';
  import Type from '../ui/Type.svelte';

  const r = $derived(s.region);
  const have = $derived(live(() => g.badge_count(r)));
  const everyone = $derived(live(() => Math.round((g.badges_all() - 1) * 100)));
  const boosts = $derived(live(() => Array.from({ length: g.type_count() }, (_, t) => [t, g.badges_type(t)]).filter((x) => x[1] > 1)));
  const tower = $derived(live(() => (g.has_tower() ? { floor: g.tower_floors() + 1, points: g.tower_points(), tycoon: g.tower_tycoon(), team: list(g.tower_team()) } : null)));
  const fighting = $derived(live(() => g.in_battle()));
  const champion = $derived(live(() => g.has_badge(r, CHAMPION)));
  const tired = $derived(live(() => (g.at_league() === r ? g.trainers_tired_percent(r) : 0)));
  const league = $derived(live(() => (champion ? `${g.region_name(r)} Champion!` : g.can_challenge(r, GYMS) ? 'Challenge The Elite Four' : g.at_league() !== r ? `Opens After Zone ${num(g.region_last_zone(r))}`
    : have === GYMS ? 'Battle Going On' : `Needs ${GYMS - have} More Badge${s_(GYMS - have)}`)));
  function look(w: number) {
    const times = g.times_won(r, w);
    const zone = g.gym_zone(r, w);
    const here = g.highest_zone() >= zone;
    const can = w < GYMS && g.can_challenge(r, w);
    const state = w >= GYMS ? (times ? 'Earned' : '') : times && g.gym_done(r, w) ? 'Earned' : here ? 'Battle Going On' : times ? `Again At Zone ${num(zone)}` : `Zone ${num(zone)}`;
    return { times, can, state, prize: g.prize_text(r, w).replace('Everyone', 'Team') };
  }
  /** The first badge or ribbon this region still has to give, and where it waits. */
  const next = $derived(live(() => {
    const w = Array.from({ length: TRAINERS }, (_, w) => w).find((w) => !g.has_badge(r, w));
    if (w === undefined) return null;
    if (w >= GYMS) return { w, text: `Next: The Elite Four${g.highest_zone() > g.region_last_zone(r) ? '' : `, After Zone ${num(g.region_last_zone(r))}`}` };
    const zone = g.gym_zone(r, w);
    return { w, text: `Next: ${g.trainer_name(r, w)}${g.highest_zone() >= zone ? '' : ` At Zone ${num(zone)}`}` };
  }));
  const toNext = () => list_?.querySelectorAll('.gym, .league')[next!.w > GYMS ? GYMS : next!.w]?.scrollIntoView({ block: 'center', behavior: 'smooth' });
  let list_ = $state<HTMLElement>();
  $effect(() => { void r; list_?.scrollTo(0, 0); });
</script>

{#snippet card(w: number)}
  {@const l = live(() => look(w))}
  {@const ball = g.ball_from(w)}
  {@const face = trainer(g.trainer_name(r, w))}
  <div class="card gym" class:won={l.times > 0}>
    <Badge {r} who={w} times={l.times} />
    <div class="grow">
      <div class="line name"><span class="cut">{g.trainer_prize(r, w)}</span>{#if ball >= 0}<Ball kind={ball} size={20} />{/if}</div>
      <div class="cut who">{g.trainer_name(r, w)}, {g.trainer_place(r, w)}</div>
      <div class="cut good prize">{l.prize}</div>
      <div class="team">{#each list(g.trainer_team(r, w)) as n}<Pic {n} size={26} shiny={false} />{/each}</div>
    </div>
    {#if face}<img src={face} alt="" loading="lazy" />{/if}
    {#if l.can}<button class="fight" onclick={() => (s.window = { kind: 'ready', region: r, who: w })}>Battle</button>{:else if l.state}<span class="state" class:good={l.state === 'Earned'}>{l.state}</span>{/if}
  </div>
{/snippet}

<div class="page">
  <Turn title="{g.region_name(r)}  ·  Badges {have}/8" />
  {#if next}<button class="next" onclick={toNext}>{next.text}</button>{/if}
  {#if tired > 0}<p class="note">Everyone here is tired of waiting: -{tired}% HP</p>{/if}
  <div class="scroll stack" bind:this={list_}>
    {#if tower}
      <div class="tower"><div class="grow"><b>Battle Tower, Floor {num(tower.floor)}</b><div class="good">{tower.tycoon ? 'Tower Tycoon: ' : '+'}{num(tower.points)} Battle Point{s_(tower.points)}</div></div>
        {#each tower.team as n}<Pic {n} size={34} shiny={false} />{/each}
        <button class="fight" disabled={fighting} onclick={() => (s.window = { kind: 'ready', region: TOWER, who: 0 })}>Battle</button></div>
    {/if}
    <div class="all good">{everyone > 0 ? `Your Badges: Everyone +${num(everyone)}%` : 'Win Badges To Boost Your Team'}{#each boosts as [t, x]}<span><Type {t} size={17} />x{num(x)}</span>{/each}</div>
    {#each Array(GYMS) as _, w}{@render card(w)}{/each}
    <h2>Elite Four And Champion</h2>
    <p class="note">One team after another. Lose, and you start again from the first, but every ribbon you have won stays.</p>
    <button class="league {champion ? 'violet' : 'fight'}" disabled={!live(() => g.can_challenge(r, GYMS))} onclick={() => (s.window = { kind: 'ready', region: r, who: GYMS })}>{league}</button>
    {#each Array(TRAINERS - GYMS) as _, k}{@render card(GYMS + k)}{/each}
    <button class="card key" class:won={champion} onclick={() => (s.page = 'keys')}><small>{champion ? 'Your Key Item' : 'Key Item From The Champion'}</small><b>{g.key_item_name(r)}</b><span class="good">{g.key_item_text(r)}</span></button>
  </div>
</div>

<style>
  .gym { flex: none; display: flex; align-items: center; gap: 8px; padding: 6px 7px; min-height: 92px; position: relative; }
  .won { background: #ffe9a8; }
  .name { font-size: 16px; font-weight: 800; } .who { font-size: 13px; color: var(--soft); } .prize { font-size: 13px; }
  .gym > img { width: 42px; height: 62px; object-fit: contain; }
  .team { display: flex; height: 27px; }
  .gym button, .state { flex: 0 0 76px; padding: 0 4px; }
  .gym button { font-weight: 800; }
  .state { font-size: 13px; text-align: center; color: var(--soft); }
  .state.good { color: var(--green); }
  .all { display: flex; flex-wrap: wrap; gap: 2px 8px; align-items: center; justify-content: center; font-size: 14px; }
  .all span { display: flex; align-items: center; gap: 2px; }
  .tower { flex: none; display: flex; align-items: center; gap: 3px; padding: 6px 7px; background: #dccbf2; border: 2px solid #7a3fb0; border-radius: 11px; font-size: 13.5px; }
  .tower b { font-size: 15px; color: #4a1f73; }
  .tower button { margin-left: 3px; }
  .next { flex: none; min-height: 0; padding: 5px; background: none; border: none; box-shadow: none; color: var(--purple); font-size: 15px; font-weight: 800; }
  .key { flex: none; padding: 8px 10px; display: flex; flex-direction: column; text-align: left; color: var(--ink); font-size: 14px; }
  .key b { font-size: 17px; color: var(--purple); }
  .key small { font-size: 13px; }
</style>
