<script lang="ts">
  import { handleEvents } from '../lib/events';
  import { monsterRow } from '../lib/fx';
  import { you } from '../lib/pics';
  import { g, list, num, QTYS, refresh, s } from '../lib/state.svelte';
  import { play } from '../lib/sound';
  import { toast } from '../lib/toast';
  import { buyUpgrade, upgradesOf, upgradeText, type Upgrade } from '../lib/upgrades';
  import Ball from './Ball.svelte';
  import Icon from './Icon.svelte';
  import Pic from './Pic.svelte';
  import Type from './Type.svelte';
  import Upgrades from './Upgrades.svelte';
  /** One monster of the team. Only the ones in view are drawn and kept up to date, as there can be hundreds. */
  let { i, n, watch, toggle }: { i: number; n: number; watch: IntersectionObserver; toggle: (i: number) => void } = $props();

  let seen = $state(false);
  let height = $state(96);
  let el = $state<HTMLElement>();
  let r = $state.raw<ReturnType<typeof look> | null>(null);

  function look() {
    const level = g.hero_level(i);
    const eff = g.hero_effectiveness(i);
    const q = QTYS[s.qty];
    const price = g.hero_price(i, q);
    const dps = num(g.hero_dps(i) * eff);
    const team = list(g.party());
    return {
      level, times: g.hero_levels_for(i, q), price: g.format_price(price), poor: price > g.gold(),
      does: n === 0 ? (level === 0 ? 'Whole Team +1%/Lvl' : `Whole Team +${num(Math.round(g.trainer_boost()))}%`)
        : level === 0 ? `+${num(g.hero_next_level_gain(i) * eff)}/Lvl` : `${dps} DPS, ${Math.round(g.hero_critical(i) * 100)}% Crit`,
      upgrades: level >= 1 || n === 0 ? upgradesOf(i) : [],
      shiny: g.times_shiny(n), eggs: n > 0 ? g.eggs_of(n) : 0, virus: g.has_virus(i), away: g.is_away(i),
      chosen: team.includes(i), closed: team.length >= g.party_size() || g.in_battle(),
      ball: g.hero_ball(i), mega: g.is_mega(i), canMega: g.can_mega(i), partner: n === 0 ? g.partner() : 0,
    };
  }
  $effect(() => {
    if (!seen) return;
    void s.slow;
    r = look();
  });
  $effect(() => {
    if (!el) return;
    const me = el;
    (me as any).see = (on: boolean) => (seen = on);
    watch.observe(me);
    return () => watch.unobserve(me);
  });
  const types = $derived(n > 0 ? list(g.types_of(n)) : []);

  // Damage doubles every 14 levels (DOUBLE in the rules). It happens so often that only the row itself says so, for a moment.
  const DOUBLE = 14;
  let grew = $state(0);
  let timer = 0;
  function buy() {
    const was = g.hero_level(i);
    if (!g.buy(i, QTYS[s.qty])) return;
    play('click');
    const times = Math.floor(g.hero_level(i) / DOUBLE) - Math.floor(was / DOUBLE);
    if (n > 0 && times > 0) {
      grew = 2 ** times;
      clearTimeout(timer);
      timer = window.setTimeout(() => (grew = 0), 1600);
    }
    el?.animate([{ filter: 'brightness(1.15)' }, { filter: 'none' }], 300);
    handleEvents();
    refresh();
  }
  function upgrade(u: Upgrade) {
    if (buyUpgrade(i, u)) play('learn');
    else toast(upgradeText(i, u), 3);
    refresh();
  }
  function mega() {
    const name = g.name_of(n);
    if (!g.toggle_mega(i)) toast(`${name} can't Mega Evolve right now.`);
    else if (g.is_mega(i)) {
      play('evolve');
      toast(`${name} Mega Evolved! x${g.mega_boost()} damage, ${g.megas_at_once() === 1 ? 'one monster' : 'two monsters'} at a time.`, 3);
    }
    refresh();
  }
  function partner() {
    if (g.partner() === 0) s.window = { kind: 'partner' };
    else toast(`${g.name_of(g.partner())} is your partner: ${g.type_name(g.partner_type())} monsters do +${g.partner_percent()}% damage until you ascend.`, 4);
  }
</script>

<article class="card" class:chosen={r?.chosen} bind:this={el} use:monsterRow={n} style={seen && r ? '' : `height:${height}px`}>
  {#if seen && r}
    <div class="inside" bind:offsetHeight={null, (h: number) => h > 0 && (height = h + 4)}>
      <button class="blue buy" class:long={r.times >= 100} disabled={r.poor} onclick={buy}><span>{r.level === 0 ? 'HIRE' : 'LVL UP'}{r.times === 1 ? '' : ` x${num(r.times)}`}</span><span>{r.price}</span></button>
      <div class="mid">
        <div class="line top"><b class="cut" class:m={r.mega}>{r.mega ? 'Mega ' : ''}{g.name_of(n)}</b>{#each types as t}<Type {t} size={17} />{/each}<span class="lvl">Lvl {num(r.level)}</span></div>
        <div class="line does"><span class="much" class:grew={grew > 0}>{grew > 0 ? `x${num(grew)} Damage!` : r.does}</span>
          {#if r.virus}<button class="tag" style="color:#b01a68" onclick={() => toast('Pokérus: +50% Damage Until You Ascend', 3)}>PKRS</button>{/if}
          {#if r.eggs > 0}<button class="tag" onclick={() => toast(`Hatched x${r!.eggs}: +${r!.eggs * g.egg_percent()}% Damage`, 3)}><Icon name="egg" size={16} />{r.eggs > 1 ? `x${r.eggs}` : ''}</button>{/if}
          {#if r.shiny > 0}<button class="tag star" onclick={() => toast(`Found Shiny ${r!.shiny === 1 ? 'Once' : `${r!.shiny} Times`}\nx${r!.shiny + 1} Damage`, 3)}><Icon name="sparkle" size={11} />x{r.shiny}</button>{/if}
        </div>
        <Upgrades all={r.upgrades} press={upgrade} />
      </div>
      <div class="end">
        {#if n === 0}
          <button class="face" aria-label="Your Partner" onclick={partner}>{#if r.partner > 0}<Pic n={r.partner} size={58} />{:else if you}<img src={you} alt="Trainer" width="58" height="58" />{:else}<i>T</i>{/if}</button>
        {:else}
          <button class="face" class:away={r.away} aria-label="In Or Out Of Your Party" onclick={() => toggle(i)}><Pic {n} size={50} /></button>
          {#if r.ball >= 0}<button class="ball" aria-label={g.ball_name(r.ball)} onclick={() => toast(`${g.ball_name(r!.ball)}: x${g.ball_boost(r!.ball)} Damage Until You Ascend`, 3)}><Ball kind={r.ball} size={24} /></button>{/if}
          {#if r.canMega}<button class="gem" class:on={r.mega} aria-label="Mega Evolve" onclick={mega}>M</button>{/if}
          <button class="party" class:in={r.chosen} class:shut={!r.chosen && (r.closed || r.away)} onclick={() => toggle(i)}>{r.away ? 'At Work' : r.chosen ? 'In Party' : '+ Party'}</button>
        {/if}
      </div>
    </div>
  {/if}
</article>

<style>
  article { flex: none; }
  .chosen { background: #ffe9a8; border-color: #d99a00; box-shadow: inset 0 0 0 1.5px #d99a00; }
  .inside { display: flex; gap: 8px; padding: 6px; align-items: stretch; min-height: 88px; }
  .buy { flex: 0 0 92px; width: 92px; align-self: center; height: 76px; padding: 0; border-width: 2.5px; font-size: 14.5px; font-weight: 800; line-height: 1.35; display: flex; flex-direction: column; align-items: center; justify-content: center; white-space: nowrap; }
  .long { font-size: 13px; }
  .mid { flex: 1; min-width: 0; }
  .top { gap: 4px; font-size: 16.5px; font-weight: 800; height: 21px; }
  .top b { font-weight: 800; color: var(--purple); }
  .top .m { color: #a8195f; }
  .lvl { margin-left: auto; font-size: 14px; white-space: nowrap; }
  .does { min-height: 19px; flex-wrap: wrap; row-gap: 1px; font-size: 13px; color: var(--soft); gap: 4px; }
  .much { margin-right: auto; white-space: nowrap; }
  .grew { color: var(--green); font-weight: 800; font-size: 14px; }
  .tag { position: relative; min-height: 0; height: 18px; padding: 0 2px; border: 0; background: none; color: var(--ink); font-size: 12px; font-weight: 800; display: flex; align-items: center; }
  .tag::after { content: ''; position: absolute; inset: -7px -3px; }
  .star { background: #8a3a00; color: #fff; border-radius: 8px; padding: 0 5px; gap: 2px; }
  .end { position: relative; flex: 0 0 66px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px; }
  .face { min-height: 0; padding: 0; border: 0; background: none; }
  .face i { display: grid; place-items: center; width: 54px; height: 54px; border-radius: 50%; border: 3px solid #4f3214; background: #8a5a2b; font: 800 25px Nunito, sans-serif; }
  .away { filter: brightness(0.5); }
  .party { min-height: 0; width: 66px; height: 26px; padding: 0; font-size: 12.5px; font-weight: 800; border-radius: 8px; background: var(--purple); border-color: #41196b; }
  .party.in { background: var(--go); border-color: #14532a; }
  .party.shut { background: #84735a; border-color: #5f5240; }
  .party::after { content: ''; position: absolute; left: -4px; right: -6px; bottom: -6px; height: 40px; }
  .gem { position: absolute; right: -2px; top: -2px; width: 26px; min-height: 0; height: 26px; padding: 0; border-radius: 50%; font-size: 13px; font-weight: 800; background: #74619a; border-color: #453663; }
  .ball { position: absolute; left: -3px; top: 30px; min-height: 0; padding: 0; border: 0; background: none; display: flex; }
  .gem.on { background: #c2307f; border-color: var(--gold); }
  .gem::after { content: ''; position: absolute; inset: -8px; }
</style>
