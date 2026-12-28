<script lang="ts">
  import { g, GYMS, live, s, type Page } from '../lib/state.svelte';
  import Ball from './Ball.svelte';
  import Icon from './Icon.svelte';
  const more = ['more', 'berries', 'dex', 'shiny', 'keys'];
  const gyms = $derived(live(() => {
    const r = g.region();
    let n = Number(g.can_challenge(r, GYMS));
    for (let k = 0; k <= r; k++) for (let w = 0; w < GYMS; w++) n += Number(g.can_challenge(k, w));
    return n;
  }));
  const jobs = $derived(live(() => g.jobs_done()));
  const ripe = $derived(live(() => g.berries_ripe()));
  const hasJobs = $derived(live(() => g.has_jobs()));
  const balls = $derived(live(() => [0, 1, 2, 3].reduce((n, k) => n + g.balls_free(k), 0)));
  const hasBalls = $derived(live(() => [0, 1, 2, 3].some((k) => g.balls(k) > 0)));
  const tabs = $derived<[Page, string, number, boolean][]>([['monsters', 'Monsters', 0, true], ['gyms', 'Gyms', gyms, true], ['jobs', 'Jobs', jobs, hasJobs], ['balls', 'Balls', balls, hasBalls], ['ascend', 'Ascend', 0, true], ['more', 'More', ripe, true]]);
  function open(p: Page) {
    s.region = g.region();
    s.page = p;
  }
</script>

<nav>
  {#each tabs as [p, text, n, there] (p)}
    <button class:on={s.page === p || (p === 'more' && more.includes(s.page))} disabled={!there} onclick={() => open(p)} aria-current={s.page === p ? 'page' : undefined} aria-label={text}>{#if p === 'balls'}<Ball kind={0} size={29} />{:else}<Icon name={p} size={29} colour="#ffe9bd" />{/if}{#if n > 0}<b>{n}</b>{/if}</button>
  {/each}
</nav>

<style>
  nav { flex: none; display: flex; gap: 4px; padding: 7px 5px 4px; }
  button { position: relative; flex: 1 1 0; min-width: 0; height: 48px; padding: 0; display: grid; place-items: center; color: #fff; font-weight: 800; background: #5c3f24; border-color: #2f1d0c; }
  .on { background: #a55f16; border-color: var(--gold); }
  b { position: absolute; right: -2px; top: -7px; min-width: 20px; height: 20px; padding: 0 5px; border-radius: 10px; background: #cc3527; font-size: 12px; line-height: 20px; }
</style>
