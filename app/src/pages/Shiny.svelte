<script lang="ts">
  import { handleEvents } from '../lib/events';
  import { g, list, live, num, refresh, s } from '../lib/state.svelte';
  import { toast } from '../lib/toast';
  import Back from '../ui/Back.svelte';
  import Icon from '../ui/Icon.svelte';
  import Pic from '../ui/Pic.svelte';
  import Turn from '../ui/Turn.svelte';
  const families = $derived(list(g.shiny_families(s.region)));
  const found = $derived(live(() => g.shiny_count(-1)));
  function look(n: number) {
    const zone = g.hunt_zone(n);
    const times = g.times_shiny(n);
    const met = g.highest_zone() >= zone;
    const now = g.shiny_found(n) ? 'Found' : !met ? `Zone ${num(zone)}` : !g.in_battle() && !g.auto_advance() && g.zone() === zone ? 'Hunting...' : times ? 'Hunt Again' : 'Hunt';
    return { times, met, now };
  }
  function hunt(n: number) {
    if (g.in_battle()) return toast('Finish the battle first.');
    g.hunt(n);
    handleEvents();
    refresh();
    toast(`Hunting for a shiny Big ${g.name_of(n)}. Auto is off, so you stay here.`, 3);
  }
  let scroll = $state<HTMLElement>();
  $effect(() => { void s.region; scroll?.scrollTo(0, 0); });
</script>

<div class="page">
  <Back title="Shiny" />
  <Turn title="{g.region_name(s.region)}  ·  {live(() => g.shiny_count(s.region))}/{families.length}" />
  <p class="note good">{found > 0 ? `Your ${num(found)} Shin${found === 1 ? 'y' : 'ies'}: Whole Team +${num(Math.round(live(() => g.shiny_boost())))}%` : `1 In ${num(live(() => g.shiny_odds()))} Big Final Evolutions Is Shiny`}</p>
  <div class="scroll" bind:this={scroll}>
    <p class="note">Only Big final evolutions can be shiny, each family once per ascension. A shiny drops ten minutes of gold, and its family gets +100% damage every time. Press one to hunt it.</p>
    <div class="grid">
      {#each families as n (n)}
        {@const l = live(() => look(n))}
        <button disabled={!l.met || l.now === 'Found'} class:found={l.now === 'Found'} class:hunting={l.now === 'Hunting...'} onclick={() => hunt(n)}>
          <Pic {n} size={56} dark={!l.met} /><span class="cut">{l.met ? g.name_of(n) : '?'}</span><small>{l.now}</small>
          {#if l.times > 0}<i><Icon name="sparkle" size={11} />x{l.times}</i>{/if}
        </button>
      {/each}
    </div>
  </div>
</div>

<style>
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(84px, 1fr)); gap: 5px; margin-top: 7px; }
  button { position: relative; min-width: 0; height: 104px; padding: 2px; display: flex; flex-direction: column; align-items: center; justify-content: center; background: var(--row); border-color: var(--row-edge); color: var(--ink); font-size: 13px; content-visibility: auto; contain-intrinsic-size: 84px 104px; }
  button:disabled { filter: none; opacity: 1; background: #dccba0; }
  span { max-width: 100%; } small { font-size: 12.5px; color: var(--green); } button:disabled small { color: var(--soft); }
  button.found { background: #fff0b0; border: 3px solid var(--gold); } .hunting { border: 3px solid #3f9c45; }
  i { position: absolute; left: 4px; top: 4px; display: flex; align-items: center; gap: 2px; padding: 1px 5px; border-radius: 8px; background: #8a3a00; color: #fff; font: 800 12px Nunito, sans-serif; }
</style>
