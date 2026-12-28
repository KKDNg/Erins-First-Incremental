<script lang="ts">
  import { g, list, num, refresh, s } from '../lib/state.svelte';
  import { play } from '../lib/sound';
  import { s_ } from '../lib/text';
  import { toast } from '../lib/toast';
  import Pic from '../ui/Pic.svelte';
  import Type from '../ui/Type.svelte';
  let { job, title }: { job: number; title: string } = $props();
  // svelte-ignore state_referenced_locally
  const j = g.job(job) as any;
  // svelte-ignore state_referenced_locally
  const free = list(g.job_candidates(job));
  let chosen = $state<number[]>([]);
  const points = (x: number) => num(Math.max(1, Math.round(x)));
  const pay = $derived.by(() => {
    if (j.egg) return `Brings An Egg From A ${g.type_name(j.type)} Family`;
    const got = g.job_pay(job, Int32Array.from(chosen));
    if (j.points) return chosen.length ? `Brings About ${points(got)} Of ${points(j.best)} Battle Points` : `Up To About ${points(j.best)} Battle Points`;
    return chosen.length ? `Brings ${num(got)} Of ${num(j.best)} Gold` : `Up To ${num(j.best)} Gold`;
  });
  function toggle(i: number) {
    play('click');
    if (chosen.includes(i)) chosen = chosen.filter((x) => x !== i);
    else chosen = [...chosen.slice(chosen.length >= g.job_size() ? 1 : 0), i]; // the first one makes room
  }
  function send() {
    if (g.send_job(job, Int32Array.from(chosen))) play('skill');
    else toast('Somebody is busy by now. Pick again.');
    s.window = null;
    refresh();
  }
</script>

<h2>{title}</h2>
<p class="note">Pick up to {g.job_size()} {g.type_name(j.type)} monsters for {j.hours} hour{s_(j.hours)}. The more go, the more they bring; the number is their DPS. They can't fight until they are back.</p>
<div class="scroll grid">
  {#each free as i (i)}
    {@const n = g.hero_number(i)}
    <button class:in={chosen.includes(i)} aria-pressed={chosen.includes(i)} onclick={() => toggle(i)}><Pic {n} size={52} /><span class="cut">{g.name_of(n)}</span><small class="cut">{num(g.hero_dps(i))}</small><span class="line">{#each list(g.types_of(n)) as t}<Type {t} size={16} />{/each}</span></button>
  {/each}
</div>
{#if !free.length}<p class="note">Nobody is free. Only monsters of this type with a level and outside your party can go.</p>{/if}
<p class="good pay">{pay}</p>
<div class="foot"><button class="go" disabled={!chosen.length} onclick={send}>Send{chosen.length ? ` ${chosen.length}` : ''}</button><button class="blue" disabled={!free.length} onclick={() => { chosen = free.slice(0, g.job_size()); play('click'); }}>Pick For Me</button><button onclick={() => (s.window = null)}>Not Now</button></div>

<style>
  .grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 5px; max-height: 45vh; align-content: start; }
  .grid button { min-width: 0; height: 112px; padding: 2px; display: flex; flex-direction: column; align-items: center; justify-content: center; background: var(--row); border-color: var(--row-edge); color: var(--ink); font-size: 13px; content-visibility: auto; contain-intrinsic-size: 80px 112px; }
  .grid .in { background: #ffdf7e; border: 4px solid #d99a00; }
  .cut { max-width: 100%; } small { font-size: 12px; color: var(--soft); }
  .line { gap: 3px; }
  .pay { text-align: center; }
</style>
