<script lang="ts">
  import { darken, lighten } from '../lib/colour';
  import { handleEvents } from '../lib/events';
  import { stageLayer } from '../lib/fx';
  import { creature, trainer } from '../lib/pics';
  import { g, GYMS, list, live, now, num, refresh, ROAMER, s, TOWER } from '../lib/state.svelte';
  import { clock, PLACES, s_ } from '../lib/text';
  import Creature from './Creature.svelte';
  import Icon from './Icon.svelte';
  import Scenery from './Scenery.svelte';
  import Type from './Type.svelte';
  import Weather from './Weather.svelte';

  const on = <T,>(what: () => T): T => (void s.monster, void s.slow, what());
  const types = $derived(on(() => list(g.monster_types())));
  const tint = $derived(g.type_colour(types[0]));
  const zone = $derived(on(() => g.zone()));
  const best = $derived(on(() => g.highest_zone()));
  const fighting = $derived(on(() => g.in_battle()));
  const auto = $derived(on(() => g.auto_advance()));
  const shiny = $derived(on(() => g.monster_is_shiny()));
  const big = $derived(on(() => g.monster_is_boss()));
  const name = $derived(on(() => g.monster_name()));
  const carries = $derived(on(() => g.monster_points()));
  const place = $derived(on(() => {
    if (g.is_roaming()) return 'Roaming Legendary';
    if (g.in_tower()) return `Battle Tower, Floor ${g.tower_floors() + 1}`;
    if (!g.in_battle()) return PLACES[types[0]];
    const [r, w] = [g.battle_region(), g.battle_who()];
    return g.trainer_place(r, w) + (w < GYMS && r !== 6 ? ' Gym' : '');
  }));
  const team = $derived(on(() => (!fighting ? [] : g.in_tower() ? list(g.tower_team()) : g.is_roaming() ? [g.monster_dex_number()] : list(g.trainer_team(g.battle_region(), g.battle_who())))));
  const beaten = $derived(on(() => g.battle_beaten()));
  const face = $derived(on(() => (fighting && !g.is_roaming() && !g.in_tower() ? trainer(g.trainer_name(g.battle_region(), g.battle_who())) : null)));
  const intro = $derived(now(() => Math.ceil(g.battle_intro())));
  const weather = $derived(on(() => g.weather()));
  const treats = $derived(live(() => [0, 1, 2, 3, 4, 5].map((f) => [f, g.treat_left(f)]).filter((x) => x[1] > 0)));
  const xAttack = $derived(live(() => g.x_attack_left()));
  const gifts = $derived(live(() => g.gifts()));
  const quiz = $derived(live(() => !g.in_battle() && g.quiz().length > 0));
  const roamer = $derived(live(() => (g.in_battle() ? 0 : g.roamer_near())));
  const hp = $derived(now(() => num(g.monster_hp())));
  const share = $derived(now(() => g.monster_hp_share()));
  const left = $derived(now(() => (big && !shiny ? g.boss_time_left() / g.boss_time_total() : 0)));
  const state = $derived(now(() => {
    if (shiny) return 'No Limit';
    if (big) return intro > 0 ? `Starts In ${intro}` : `${Math.ceil(g.boss_time_left())} s`;
    return zone === best ? `${g.kills()}/${g.kills_needed()}` : 'Farming';
  }));
  const tired = $derived(live(() => (big && !shiny && !fighting && zone === best ? g.tired_percent() : 0)));
  const strip = $derived(Array.from({ length: 5 }, (_, i) => Math.max(1, zone - 2) + i));
  const zoneLook = (z: number) => {
    const c = darken(g.type_colour(g.zone_main_type(z)), 0.35);
    const boss = g.is_boss_zone(z);
    return z === zone ? `background:${lighten(c, 0.28)};border-color:var(--gold)` : z > best ? `background:${darken(c, 0.5)};border-color:${boss ? '#a8302c' : '#20150c'}` : `background:${c};border-color:${boss ? '#e53935' : darken(c, 0.45)}`;
  };
  function go(z: number) {
    g.go_zone(z);
    handleEvents();
    refresh();
  }
  const act = (what: () => unknown) => () => { what(); handleEvents(); refresh(); };
</script>

<section>
  <Scenery {tint} />
  {#if face}<img class="trainer" class:front={intro > 0} src={face} alt="" />{/if}
  {#if !face || intro <= 0}<Creature />{/if}
  <Weather kind={weather} />
  <button class="about" aria-label="Read About It" onclick={() => (s.window = { kind: 'entry', number: g.monster_dex_number() })}></button>

  <div class="strip">
    {#if fighting}
      <div class="team">{#each team as n, k}<img src={creature(n)} alt={g.name_of(n)} class:now={k === beaten} class:out={k < beaten} />{/each}</div>
      <button class="side" onclick={act(() => g.leave_battle())}>Leave</button>
    {:else}
      <button class="arrow" aria-label="Zone Before" disabled={zone <= 1} onclick={() => go(zone - 1)}>&lt;</button>
      {#each strip as z (z)}<button class="zone" class:far={z > 9999} style={zoneLook(z)} disabled={z > best} onclick={() => go(z)}>{z}</button>{/each}
      <button class="arrow" aria-label="Next Zone" disabled={zone >= best} onclick={() => go(zone + 1)}>&gt;</button>
      <button class="side" class:go={auto} onclick={act(() => g.set_auto_advance(!auto))}>Auto {auto ? 'On' : 'Off'}</button>
    {/if}
  </div>

  <div class="middle">
    <div class="place">{place}</div>
    {#if weather >= 0}
      <div class="chip"><Icon name="weather{weather}" size={16} /><span class="cut">{g.weather_name(weather)}</span>{#each list(g.weather_types(weather)).filter((t) => g.type_visible(t)) as t}<Type {t} size={16} />{/each}<span class="plus">+{g.weather_percent()}%</span></div>
    {/if}
    {#if treats.length || xAttack > 0}
      <div class="chip">{#each treats as [f, t]}<Icon name="berry{f < 5 ? f : 6}" size={16} />{clock(t)}{/each}{#if xAttack > 0}<span class="plus">X Attack {clock(xAttack)}</span>{/if}</div>
    {/if}
    {#if carries > 0}<div class="chip carries">Carries {num(carries)} Battle Point{s_(carries)}</div>{/if}
    {#if !fighting && zone < best - 1}<button class="best" onclick={() => { g.set_auto_advance(true); go(best); }}>Best Zone</button>{/if}
  </div>

  {#if gifts > 0}<button class="pop left one" style="background:#2f7a45" onclick={act(() => g.open_gift())}><Icon name="gift" size={36} />{gifts === 1 ? 'Gift' : `${gifts} Gifts`}</button>{/if}
  {#if quiz}<button class="pop left two" style="background:#2355b8" onclick={() => (s.window = { kind: 'quiz' })}><i>?</i>Who's That?</button>{/if}
  {#if roamer > 0}<button class="pop right one glow" style="background:#4e2a85" onclick={() => (s.window = { kind: 'ready', region: ROAMER, who: 0 })}><img src={creature(roamer)} alt="" />{live(() => g.roamer_left()) >= 100 ? 'Legendary' : `${live(() => g.roamer_left())}% HP`}{#if live(() => g.roamers()) > 1}<em>{live(() => g.roamers())}</em>{/if}</button>{/if}

  <div class="hp">
    <div class="line"><span class="cut" class:shiny>{name}</span>{#each types as t}<Type {t} size={17} />{/each}<span class="grow"></span>{#if tired > 0}<small>-{tired}%</small>{/if}<b>{hp} HP</b><em>{state}</em></div>
    <div class="bar"><div style="background:#e2473c;transform:scaleX({share})"></div></div>
    <div class="time" style="visibility:{big && !shiny ? 'visible' : 'hidden'}"><div style="transform:scaleX({left})"></div></div>
  </div>
  <div class="fx" use:stageLayer></div>
</section>

<style>
  section { position: relative; flex: none; height: clamp(212px, 28.5vh, 262px); overflow: hidden; color: #fff; }
  .strip { position: absolute; left: 6px; right: 6px; top: 6px; display: flex; gap: 3px; height: 40px; }
  .strip button { min-height: 40px; height: 40px; padding: 0; font-weight: 800; border-width: 2.5px; border-radius: 9px; }
  .arrow { flex: 0 0 34px; background: #e8a317; border-color: #7a4d0a; color: #2b1a05; font-size: 18px; }
  .zone { flex: 1 1 0; min-width: 0; font-size: 15px; }
  .zone:disabled { filter: none; opacity: 0.8; }
  .zone.far { font-size: 12.5px; }
  .side { flex: 0 0 80px; margin-left: 3px; font-size: 15px; background: #7f5227; border-color: #3f2811; }
  .side.go { background: #2f8a3b; border-color: #174a1f; }
  .team { flex: 1; min-width: 0; display: flex; gap: 3px; }
  .team img { flex: 0 1 40px; min-width: 0; height: 40px; padding: 2px; object-fit: contain; background: var(--frame); border: 2px solid #1a110b; border-radius: 9px; }
  .team .now { border-color: var(--gold); }
  .team .out { opacity: 0.4; filter: grayscale(1); }
  .middle { position: absolute; left: 88px; right: 88px; top: 49px; display: flex; flex-direction: column; align-items: center; gap: 2px; pointer-events: none; z-index: 2; }
  .place { max-width: 100%; font-size: 17px; font-weight: 800; text-align: center; line-height: 1.1; text-shadow: 0 0 3px #000, 0 0 3px #000, 0 1px 2px #000; }
  .chip { display: flex; align-items: center; gap: 4px; max-width: 100%; height: 20px; padding: 0 8px; border-radius: 10px; background: #15122acc; font-size: 12.5px; white-space: nowrap; }
  .carries { background: var(--purple); border: 1.5px solid var(--gold); color: #ffe08a; }
  .plus { color: #9fe8a8; }
  .best { pointer-events: auto; min-height: 30px; height: 30px; margin-top: 2px; font-size: 13.5px; font-weight: 800; background: #e8a317; border-color: #7a4d0a; color: #2b1a05; }
  .pop { position: absolute; width: 78px; height: calc((100% - 106px) / 2); min-height: 0; padding: 0 0 4px; display: flex; flex-direction: column; align-items: center; justify-content: flex-end; gap: 1px; border: 2.5px solid var(--gold); border-radius: 11px; font-size: 12.5px; font-weight: 800; line-height: 1.05; z-index: 3; }
  .pop img { height: 60%; max-width: 64px; object-fit: contain; }
  .pop i { font: 800 30px/1 Nunito, sans-serif; color: #ffd34d; }
  .pop :global(svg) { max-height: 60%; }
  .left { left: 6px; } .right { right: 6px; } .one { top: 51px; } .two { top: calc(51px + (100% - 106px) / 2 + 4px); }
  .pop em { position: absolute; left: -5px; top: -5px; min-width: 20px; padding: 0 4px; border-radius: 10px; background: #cc3527; font: 800 12.5px/20px Nunito, sans-serif; }
  .glow { animation: glow 2.2s ease-in-out infinite; }
  @keyframes glow { 50% { filter: brightness(1.22); } }
  .about { position: absolute; left: 118px; right: 118px; top: 104px; bottom: 50px; background: none; border: 0; min-height: 0; }
  .hp { position: absolute; left: 6px; right: 6px; bottom: 4px; padding: 3px 9px 5px; background: #12142be0; border-radius: 11px; font-size: 15px; font-weight: 800; pointer-events: none; }
  .hp .line { height: 21px; gap: 5px; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .hp b { font-weight: 800; color: #ff9f95; } .hp em { font-style: normal; font-size: 13px; color: #ffd58a; min-width: 30px; text-align: right; }
  .hp small { font-size: 12px; color: #a9d8ff; }
  .hp .bar { height: 10px; background: #0b0e1e; }
  .shiny { color: var(--gold); }
  .time { margin-top: 2px; height: 4px; border-radius: 2px; background: #0b0e1e; overflow: hidden; }
  .time > div { height: 100%; background: #ffae1f; transform-origin: left; }
  .trainer { position: absolute; right: 8px; bottom: 54px; height: 46%; max-width: 80px; object-fit: contain; object-position: bottom right; }
  .trainer.front { right: 50%; transform: translateX(50%); height: 58%; max-width: 180px; object-position: bottom; }
  @media (max-width: 389px) { .arrow { flex-basis: 30px; } .side { flex-basis: 74px; font-size: 14px; } .zone.far { font-size: 12px; letter-spacing: -0.4px; } }
  .fx { position: absolute; inset: 0; pointer-events: none; z-index: 5; }
</style>
