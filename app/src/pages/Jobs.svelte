<script lang="ts">
  import { g, list, live, num, refresh, s } from '../lib/state.svelte';
  import { play } from '../lib/sound';
  import { clockLong, JOBS, s_ } from '../lib/text';
  import { toast } from '../lib/toast';
  import Pic from '../ui/Pic.svelte';
  import Type from '../ui/Type.svelte';
  type Job = { type: number; hours: number; points: boolean; egg: boolean; name: number; state: number; left: number; team: Int32Array; pay: number; best: number; free: number };
  const jobs = $derived(live(() => Array.from({ length: g.job_count() }, (_, k) => ({ ...(g.job(k) as any), free: g.job_candidates(k).length }) as Job)));
  const title = (j: Job) => (j.egg ? 'Day Care' : JOBS[j.type][j.name % 2]);
  const amount = (j: Job, x: number) => (j.points ? `${num(Math.max(1, Math.round(x)))} Battle Point${s_(Math.max(1, Math.round(x)))}` : `${num(Math.max(1, x))} Gold`);
  function collect(k: number) {
    const got = g.finish_job(k) as any;
    play('points');
    if (got.hatched > 0) {
      play('join');
      s.window = { kind: 'hatched', number: got.hatched };
    } else if (got.points > 0) toast(`They brought back ${num(got.points)} Battle Point${s_(got.points)}!`, 4);
    else if (got.gold > 0) toast(`They brought back ${num(got.gold)} gold!`, 4);
    refresh();
  }
</script>

<div class="page">
  <h2>Poké Jobs</h2>
  <p class="note">Send monsters from outside your party to work, also while the game is closed. They can't fight until they are back, and bring gold, Battle Points or an Egg.</p>
  <div class="scroll stack">
    {#each jobs as j, k (k)}
      <div class="card">
        <div class="line">
          <Type t={j.type} size={44} />
          <div class="grow">
            <div class="cut name">{title(j)}</div>
            <div class="cut wants">Wants {g.type_name(j.type)}, {j.hours} Hour{s_(j.hours)}</div>
            <div class="good">{j.egg ? `Brings An Egg From A ${g.type_name(j.type)} Family` : j.state === 0 ? `Up To ${amount(j, j.best)}` : `Brings ${amount(j, j.pay)}`}</div>
          </div>
          {#if j.state === 0}<button class="blue" disabled={j.free === 0} onclick={() => (s.window = { kind: 'pick', job: k, title: title(j) })}>Choose</button>
          {:else if j.state === 1}<button disabled>{clockLong(j.left)}</button>
          {:else}<button class="go" onclick={() => collect(k)}>Collect</button>{/if}
        </div>
        {#if j.state === 0}<p class="note">{j.free === 0 ? `No ${g.type_name(j.type)} monster is free. It needs a level, and must be outside your party.` : `${j.free} ${g.type_name(j.type)} Monster${s_(j.free)} Can Go`}</p>
        {:else}<div class="line who">{#each list(j.team) as n}<Pic {n} size={42} />{/each}<span>{j.state === 1 ? 'At Work' : 'They Are Back!'}</span></div>{/if}
        {#if j.state === 1}<div class="bar"><div style="transform:scaleX({1 - j.left / (j.hours * 3600)})"></div></div>{/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .card { flex: none; padding: 9px; display: flex; flex-direction: column; gap: 6px; font-size: 14px; }
  .name { font-size: 17.5px; font-weight: 800; color: var(--purple); } .wants { color: var(--soft); }
  button { flex: 0 0 92px; min-height: 48px; font-weight: 800; }
  .who span { color: var(--soft); }
</style>
