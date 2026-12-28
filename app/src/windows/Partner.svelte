<script lang="ts">
  import { mix } from '../lib/colour';
  import { g, list, refresh, s } from '../lib/state.svelte';
  import { save } from '../lib/save';
  import { play } from '../lib/sound';
  import { toast } from '../lib/toast';
  import Pic from '../ui/Pic.svelte';
  import Type from '../ui/Type.svelte';
  function choose(n: number) {
    if (g.choose_partner(n)) {
      play('join');
      toast(`${g.name_of(n)} is your partner now! ${g.type_name(g.partner_type())} monsters do +${g.partner_percent()}% damage until you ascend.`, 5);
    }
    s.window = null;
    refresh();
    save();
  }
</script>

<h2>Choose Your Partner</h2>
<p class="note">Your partner travels with you until you ascend. All monsters of its type do +{g.partner_percent()}% damage. Reach a new region, and its starters are here next time.</p>
<div class="four">
  {#each list(g.starters()) as n}
    {@const t = g.types_of(n)[0]}
    <button style="background:{mix(g.type_colour(t), '#fbe7b8', 0.62)};border-color:{g.type_colour(t)}" onclick={() => choose(n)}><Pic {n} size={110} /><b>{g.name_of(n)}</b><span class="line good"><Type {t} size={20} />+{g.partner_percent()}%</span></button>
  {/each}
</div>
<div class="foot"><button onclick={() => (s.window = null)}>Later</button></div>

<style>
  .four { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .four button { height: 176px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px; color: var(--ink); border-width: 3px; }
  b { font-size: 17px; font-weight: 800; }
</style>
