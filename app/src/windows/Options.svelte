<script lang="ts">
  import { g, num, s } from '../lib/state.svelte';
  import { backUp, canUndo, restore, startOver, undoStartOver } from '../lib/save';
  import { play, setVolume, volume } from '../lib/sound';
  import { capital, longTime } from '../lib/text';
  let loud = $state(volume());
  let sure = $state(false);
  let file = $state<HTMLInputElement>();
  const st = g.statistics() as any;
  const facts = [['Time Played', capital(longTime(st.seconds))], ['Best Zone Ever', num(st.best)], ['Wins', num(st.wins)], ['Big Ones Beaten', num(st.bosses)], ['Gold Earned', num(st.gold)], ['Ascensions', num(st.ascensions)],
    ['Badges, Ribbons', num(st.badges)], ['Battle Points', num(st.points)], ['Shinies Found', num(st.shinies)], ['Registered', num(g.registered())]];
</script>

<h2>Options</h2>
<div class="scroll stack">
  <label class="line">Sound <input class="grow" type="range" min="0" max="1" step="0.05" bind:value={loud} oninput={() => { setVolume(loud); play('learn'); }} /><span class="much">{loud > 0 ? `${Math.round(loud * 100)}%` : 'Off'}</span></label>
  <button class="go" onclick={() => (s.window = { kind: 'help' })}>How It Works</button>
  <button class="blue" onclick={() => (s.window = { kind: 'offline' })}>Play Without Internet</button>
  <h3>Backup</h3>
  <p class="note">Your game is saved on this device only. Keep a backup file now and then, or use one to move to another device.</p>
  <div class="foot"><button onclick={backUp}>Save A Backup</button><button onclick={() => file?.click()}>Load A Backup</button></div>
  <button onclick={() => (s.window = { kind: 'days' })}>Go Back To An Earlier Day</button>
  <input bind:this={file} type="file" accept=".json,application/json" hidden onchange={() => file?.files?.[0] && restore(file.files[0])} />
  <h3>Statistics</h3>
  <dl>{#each facts as [k, v]}<div><dt>{k}</dt><dd>{v}</dd></div>{/each}</dl>
  <div class="foot"><button class="fight" onclick={() => (sure ? startOver() : (sure = true))}>{sure ? 'Really? Press Again' : 'Start Over'}</button>{#if canUndo()}<button onclick={undoStartOver}>Undo Last Change</button>{/if}</div>
</div>
<div class="foot"><button onclick={() => (s.window = null)}>Close</button></div>

<style>
  label { font-size: 16.5px; } input[type='range'] { height: 36px; accent-color: var(--purple); } .much { width: 46px; text-align: right; }
  .stack > button { font-weight: 800; }
  h3 { margin: 5px 0 0; font-size: 17px; font-weight: 800; color: var(--purple); text-align: center; }
  dl { margin: 0; display: grid; grid-template-columns: 1fr 1fr; gap: 3px 14px; font-size: 13.5px; }
  dl div { display: flex; justify-content: space-between; gap: 4px; } dt { color: var(--soft); } dd { margin: 0; white-space: nowrap; }
</style>
