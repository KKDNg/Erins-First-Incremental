<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { g, list, live, num, QTYS, refresh, s } from '../lib/state.svelte';
  import { play } from '../lib/sound';
  import { toast } from '../lib/toast';
  import Ball from '../ui/Ball.svelte';
  import Pic from '../ui/Pic.svelte';
  import Row from '../ui/Row.svelte';

  const dps = $derived(live(() => num(g.dps())));
  const ready = $derived(live(() => g.upgrades_ready()));
  /** The best ball you have, and how many still wait for a monster. */
  const ball = $derived(live(() => [3, 2, 1, 0].find((k) => g.balls_free(k) > 0) ?? [3, 2, 1, 0].find((k) => g.balls(k) > 0) ?? -1));
  const waiting = $derived(live(() => [0, 1, 2, 3].reduce((n, k) => n + g.balls_free(k), 0)));
  const party = $derived(live(() => list(g.party())));
  const boost = $derived(live(() => g.party_boost()));
  const team = $derived(live(() => Array.from({ length: g.hero_count() }, (_, i) => g.hero_number(i))));
  let scroll = $state<HTMLElement>();
  let watch = $state.raw<IntersectionObserver>();
  let count = 0;

  onMount(() => {
    watch = new IntersectionObserver((all) => all.forEach((e) => (e.target as any).see?.(e.isIntersecting)), { root: scroll, rootMargin: '350px 0px' });
    return () => watch?.disconnect();
  });
  // New monsters go at the bottom. Do not pull the list away from someone reading further up.
  $effect.pre(() => {
    const n = team.length;
    if (!scroll || !watch || n === count) return;
    const end = count === 0 || n < count || scroll.scrollTop > scroll.scrollHeight - scroll.clientHeight - 60;
    count = n;
    if (end) tick().then(async () => {
      for (let k = 0; k < 3; k++) {
        scroll?.scrollTo(0, 1e7);
        await new Promise((ok) => requestAnimationFrame(ok));
      }
    });
  });

  function toggle(i: number) {
    if (g.toggle_party(i)) play('click');
    else if (g.is_away(i)) toast(`${g.name_of(g.hero_number(i))} is at work. See Jobs.`);
    else if (g.hero_level(i) === 0) toast('It needs a level first.');
    else toast(g.in_battle() ? "You can't change your party during a battle." : `Your party is full. Press one of the ${g.party_size()} at the top to take it out.`);
    refresh();
  }
  function slot(k: number) {
    if (k < party.length) toggle(party[k]);
    else toast(`Press + Party on a monster in the list to add it. Party monsters do x${boost} damage.`);
  }
  function best() {
    if (g.best_party()) {
      play('click');
      toast(`Your strongest six against ${g.name_of(g.monster_dex_number())}.`);
    } else toast(g.in_battle() ? "You can't change your party during a battle." : 'You have no monsters with a level yet.');
    refresh();
  }
  function learn() {
    const n = g.learn_all();
    if (n > 0) {
      play('learn');
      toast(`${n} upgrade${n === 1 ? '' : 's'} learned!`);
    }
    refresh();
  }
</script>

<div class="page">
  <div class="line head">
    <span class="grow cut dps">{dps} DPS</span>
    {#if ready > 0}<button class="go" onclick={learn}>Learn All ({ready})</button>{/if}
    <button class="qty" onclick={() => { s.qty = (s.qty + 1) % QTYS.length; refresh(); }}>Buy {QTYS[s.qty] ? `x${QTYS[s.qty]}` : 'Max'}</button>
  </div>
  <div class="line slots">
    {#each Array(6) as _, k}
      <button class:full={k < party.length} aria-label={k < party.length ? `Take ${g.name_of(g.hero_number(party[k]))} Out` : 'Empty Place In Your Party'} onclick={() => slot(k)}>{#if k < party.length}<Pic n={g.hero_number(party[k])} size={40} />{:else}+{/if}</button>
    {/each}
    {#if ball >= 0}<button class="balls" aria-label="Balls" onclick={() => (s.window = { kind: 'balls' })}><Ball kind={ball} size={28} />{#if waiting}<em>{waiting}</em>{/if}</button>{/if}
    <button class="best" onclick={best}>Best</button>
  </div>
  <div class="scroll stack" bind:this={scroll}>
    {#if watch}{#each team as n, i (i + '-' + n)}<Row {i} {n} {watch} {toggle} />{/each}{/if}
  </div>
</div>

<style>
  .head { height: 42px; padding-left: 6px; }
  .dps { font-size: 19px; font-weight: 800; }
  .head button { font-size: 14.5px; font-weight: 800; height: 42px; min-height: 0; }
  .qty { width: 92px; background: #94540f; border-color: #4f3214; }
  @media (max-width: 389px) { .dps { font-size: 16px; } .head button { padding: 0 8px; } .qty { width: 78px; } }
  .slots { gap: 4px; }
  .slots button { flex: 1 1 0; min-width: 0; height: 46px; padding: 0; display: grid; place-items: center; background: #e9d5a4; border-color: #c4a566; color: #94733a; font-size: 20px; }
  .slots .full { background: #fff3cf; border-color: #b8860b; }
  .slots .balls { flex: 0 0 44px; position: relative; background: #fff3cf; border-color: var(--gold); }
  .balls em { position: absolute; right: -4px; top: -7px; min-width: 19px; padding: 0 4px; border-radius: 10px; background: #c62f2f; color: #fff; font: 800 13px/19px Nunito, sans-serif; }
  .slots .best { flex: 0 0 56px; background: var(--purple); border-color: #41196b; color: #fff; font-size: 15px; font-weight: 800; }
  .scroll { gap: 5px; }
</style>
