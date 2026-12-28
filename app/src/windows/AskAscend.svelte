<script lang="ts">
  import { g, num, refresh, s } from '../lib/state.svelte';
  import { save } from '../lib/save';
  import { play } from '../lib/sound';
  import { s_ } from '../lib/text';
  import { toast } from '../lib/toast';
  const n = g.points_waiting();
  const start = g.start_zone();
  function yes() {
    if (!g.ascend()) return void (s.window = null);
    play('evolve');
    s.region = 0;
    s.dead = false;
    g.tick(0);
    s.monster++;
    refresh();
    save();
    toast(`You ascended! ${num(n)} Battle Point${n === 1 ? ' is' : 's are'} ready for held items.`, 5);
    s.window = { kind: 'partner' };
  }
</script>

<h2>Ascend For {num(n)} Battle Point{s_(n)}?</h2>
<p>{start > 1 ? `Your Max Repel starts you at zone ${num(start)}. The monsters from before it join you at once, with some gold to train them.` : 'You start again at zone 1 with only your Trainer.'} Your gold, levels and upgrades are gone.</p>
<p>You keep your badges, key items, shinies, Pokédex, medals, tower floors, held items and Battle Points. Your balls come back to you, and gyms can be won once more, for stronger badges. Then you choose a new partner.</p>
<div class="foot"><button onclick={() => (s.window = null)}>Not Yet</button><button class="violet" onclick={yes}>Ascend</button></div>

<style>p { text-align: center; line-height: 1.35; font-size: 16px; }</style>
