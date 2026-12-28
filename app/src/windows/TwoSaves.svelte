<script lang="ts">
  import { choose, hereFacts, other, type Facts } from '../lib/save';
  import { num, s } from '../lib/state.svelte';
  import { capital, longTime } from '../lib/text';
  const here = hereFacts();
  const old = other?.facts;
  if (!old) s.window = null;
</script>

{#snippet one(title: string, f: Facts, isOld: boolean)}
  <div class="card" class:old={isOld}>
    <b>{title}</b>
    <dl><dt>Best Zone</dt><dd>{num(f.zone)}</dd><dt>Monsters</dt><dd>{num(f.monsters)}</dd><dt>Ascensions</dt><dd>{num(f.ascensions)}</dd><dt>Played</dt><dd>{capital(longTime(f.seconds))}</dd></dl>
    <button class="go" onclick={() => choose(isOld)}>Play This One</button>
  </div>
{/snippet}

<h2>Which Game Do You Want To Keep?</h2>
<p class="note">There is only one game now. You played both, so pick the save to go on with. Options can undo this once.</p>
{#if old}<div class="two">{@render one('From The Old Version', old, true)}{@render one('From This App', here, false)}</div>{/if}

<style>
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .card { min-width: 0; padding: 10px 8px; display: flex; flex-direction: column; gap: 7px; text-align: center; }
  b { font-size: 16px; font-weight: 800; color: var(--purple); }
  dl { margin: 0; display: grid; gap: 1px; } dt { font-size: 13px; color: var(--soft); } dd { margin: 0 0 5px; font-size: 16px; font-weight: 800; }
</style>
