<script lang="ts">
  import { creature } from '../lib/pics';
  import { g, list, num, refresh, s } from '../lib/state.svelte';
  import { play } from '../lib/sound';
  const ask = list(g.quiz());
  const right = ask[4];
  let said = $state(0);
  let note = $state(g.quiz_streak() > 0 ? `${g.quiz_streak()} Right In A Row` : 'A Right Answer Pays Two Minutes Of Gold');
  if (ask.length < 5) s.window = null;
  function answer(n: number) {
    if (said) return;
    said = n;
    const gold = g.answer_quiz(n);
    play(n === right ? 'badge' : 'fail');
    note = n === right ? `It's ${g.name_of(right)}! +${num(gold)} Gold, ${g.quiz_streak()} Right In A Row` : `It's ${g.name_of(right)}! Better luck next time.`;
    refresh();
  }
</script>

{#if right}
  <h2 class="title">Who's That Pokémon?</h2>
  <button class="stage" aria-label={said ? 'Close' : 'A Shadow'} onclick={() => said && (s.window = null)}><img src={creature(right)} alt="" class:known={said > 0} /></button>
  <p class="says" class:good={said === right} class:bad={said > 0 && said !== right}>{note}</p>
  <div class="four">
    {#each ask.slice(0, 4) as n}<button class={said === 0 ? 'blue' : n === right ? 'go' : n === said ? 'fight' : 'blue'} onclick={() => (said ? (s.window = null) : answer(n))}>{g.name_of(n)}</button>{/each}
  </div>
  {#if said}<div class="foot"><button onclick={() => (s.window = null)}>Close</button></div>{/if}
{/if}

<style>
  .title { color: #b32e22; font-size: 23px; }
  .stage { height: 220px; display: grid; place-items: center; border: 4px solid #1d3f8f; border-radius: 14px; background: repeating-conic-gradient(#5aa7ee 0 15deg, #74b6f2 0 30deg); }
  .stage:active { filter: none !important; }
  img { width: 190px; height: 190px; object-fit: contain; filter: brightness(0); transition: filter 0.35s; }
  .known { filter: none; }
  .says { text-align: center; color: var(--soft); font-size: 15.5px; } .says.good { color: var(--green); } .bad { color: #a33a2c; }
  .four { display: grid; grid-template-columns: 1fr 1fr; gap: 7px; }
  .four button { min-height: 50px; font-weight: 800; font-size: 16px; }
</style>
