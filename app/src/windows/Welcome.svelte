<script lang="ts">
  import { g, live, num, s, type Away, type Page } from '../lib/state.svelte';
  import { capital, longTime, s_ } from '../lib/text';
  import Pic from '../ui/Pic.svelte';
  let { away }: { away: Away } = $props();
  const few = $derived(away.joined.slice(-5));
  /** What waits for you, and where. */
  const waits = $derived(live(() => ([
    [g.jobs_done(), (n) => `${n} Job${s_(n)} Done`, 'jobs'], [g.berries_ripe(), (n) => `${n} Berr${n === 1 ? 'y' : 'ies'} Ripe`, 'berries'],
    [g.gifts(), (n) => `${n} Gift${s_(n)} To Open`, 'monsters'], [g.roamers(), (n) => `${n} Roaming Legendar${n === 1 ? 'y' : 'ies'}`, 'monsters'],
  ] as [number, (n: number) => string, Page][]).filter((x) => x[0] > 0)));
  const go = (p: Page) => () => { s.page = p; s.window = null; };
</script>

<h2>Welcome Back!</h2>
<p class="note">Your team kept going for {longTime(away.seconds)}.</p>
<div class="facts">
  {#if away.gold > 0}<div><span>Gold</span><b>+{num(away.gold)}</b></div>{/if}
  {#if away.zones > 0}<div><span>New Zone{s_(away.zones)}</span><b>{num(away.zones)}</b></div>{/if}
  {#if away.points > 0}<div><span>Battle Points Found</span><b>{num(away.points)}</b></div>{/if}
</div>
{#if few.length}<div class="who"><b>{capital('joined you')}</b><div class="line">{#each few as n}<div><Pic {n} size={54} /><small>{g.name_of(n)}</small></div>{/each}</div>{#if away.joined.length > 5}<small>And {away.joined.length - 5} More</small>{/if}</div>{/if}
{#if away.shinies.length}<div class="who shiny"><b>Now Shiny</b><div class="line">{#each away.shinies.slice(0, 5) as n}<div><Pic {n} size={54} shiny={true} /><small>{g.name_of(n)}</small></div>{/each}</div></div>{/if}
{#each waits as [n, text, page]}<button class="blue wait" onclick={go(page)}>{text(n)}</button>{/each}
<div class="foot"><button class="go" onclick={() => (s.window = null)}>Go On</button></div>

<style>
  .facts { display: flex; flex-direction: column; gap: 4px; }
  .facts div { display: flex; justify-content: space-between; padding: 7px 11px; background: #fff8e4; border: 2px solid var(--row-edge); border-radius: 10px; }
  .facts b { font-weight: 800; color: var(--green); }
  .who { display: flex; flex-direction: column; align-items: center; gap: 3px; }
  .who > b { color: var(--purple); font-weight: 800; }
  .who .line { justify-content: center; align-items: flex-end; } .who .line > div { width: 62px; display: flex; flex-direction: column; align-items: center; }
  small { font-size: 12px; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .shiny > b { color: #8a6200; }
  .wait { font-weight: 800; }
</style>
