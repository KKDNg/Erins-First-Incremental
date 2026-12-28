<script lang="ts">
  import { g, list, refresh, s } from '../lib/state.svelte';
  import { play } from '../lib/sound';
  import { clockLong, s_ } from '../lib/text';
  import Berry from '../ui/Berry.svelte';
  let { plot }: { plot: number } = $props();
  const like = [0, 0, 0, 0, 0, 0];
  const mine = [0, 0, 0, 0, 0, 0];
  const party = list(g.party());
  for (let i = 1; i < g.hero_count(); i++) {
    like[g.flavour_of(i)]++;
    if (party.includes(i)) mine[g.flavour_of(i)]++;
  }
  /** "4 Hours", or the exact time once a Power Herb makes it shorter. */
  const hours = (b: number) => (g.berry_time() < 1 ? clockLong(g.berry_hours(b) * 3600 * g.berry_time()) : `${g.berry_hours(b)} Hour${s_(g.berry_hours(b))}`);
  function plant(b: number) {
    if (g.plant(plot, b)) play('click');
    s.window = null;
    refresh();
  }
</script>

<h2>What Do You Plant?</h2>
<div class="scroll stack">
  {#each Array(g.berry_kinds()) as _, b}
    <div class="card line"><Berry {b} size={40} /><div class="grow"><b>{g.berry_name(b)}, {hours(b)}</b><div>{g.berry_text(b)}</div>{#if b < 5}<div class="good">Liked By {like[b]}, {mine[b]} In Your Party</div>{/if}</div><button class="go" onclick={() => plant(b)}>Plant</button></div>
  {/each}
</div>
<div class="foot"><button onclick={() => (s.window = null)}>Not Now</button></div>

<style>
  .card { flex: none; padding: 7px 8px; font-size: 13.5px; }
  b { font-size: 15.5px; font-weight: 800; color: var(--purple); }
  button { flex: 0 0 70px; font-weight: 800; }
</style>
