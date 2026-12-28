<script lang="ts">
  import { facts } from '../lib/card';
  import { g, s } from '../lib/state.svelte';
  import Icon from '../ui/Icon.svelte';
  import Pic from '../ui/Pic.svelte';
  const f = facts();
  const regions = Array.from({ length: g.region_count() }, (_, r) => g.region_name(r));
</script>

<div class="crown"><Icon name="crown" size={70} /></div>
<h2>Champion Of All Nine Regions!</h2>
<p>{s.name}, you did it. From one Bulbasaur in a meadow to the very last Champion.</p>
<div class="line team">{#each f.party as n}<Pic {n} size={54} />{/each}</div>
<p class="note">{regions.join('  ·  ')}</p>
<dl>{#each f.lines as [k, v]}<dt>{k}</dt><dd>{v}</dd>{/each}</dl>
<p class="note">Your team can go on for as long as you like: there are still shinies to find, floors to climb and medals to win.</p>
<div class="foot"><button class="blue" onclick={() => (s.window = { kind: 'card' })}>Trainer Card</button><button class="go" onclick={() => (s.window = null)}>Keep Playing</button></div>

<style>
  .crown { display: grid; place-items: center; animation: float 2s ease-in-out infinite; }
  @keyframes float { 50% { transform: translateY(-6px); } }
  h2 { font-size: 24px; color: #8a6200; }
  p { text-align: center; line-height: 1.35; }
  .team { justify-content: center; }
  dl { margin: 0; display: grid; grid-template-columns: 1fr auto; gap: 2px 12px; font-size: 14.5px; } dt { color: var(--soft); } dd { margin: 0; text-align: right; font-weight: 800; }
</style>
