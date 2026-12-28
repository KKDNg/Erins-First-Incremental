<script lang="ts">
  import { g, live, num, s } from '../lib/state.svelte';
  import Back from '../ui/Back.svelte';
  import Pic from '../ui/Pic.svelte';
  import Turn from '../ui/Turn.svelte';
  const known = $derived(live(() => g.registered()));
  const first = $derived(g.first_number(s.region));
  const last = $derived(g.region_last_zone(s.region) / 10);
  const all = $derived(Array.from({ length: last - first + 1 }, (_, i) => first + i));
  let scroll = $state<HTMLElement>();
  $effect(() => { void s.region; scroll?.scrollTo(0, 0); });
</script>

<div class="page">
  <Back title="Pokédex" />
  <Turn title="{g.region_name(s.region)}  ·  {Math.min(all.length, Math.max(0, known - first + 1))}/{all.length}" />
  <p class="note good">{num(known)} Registered: Whole Team +{num(live(() => g.dex_percent()))}%</p>
  <div class="scroll grid" bind:this={scroll}>
    {#each all as n (n)}
      <button disabled={n > known} class:gold={n <= known && g.is_legendary(n)} onclick={() => (s.window = { kind: 'entry', number: n })}>
        {#if n <= known}<Pic {n} size={52} /><span class="cut">{g.name_of(n)}</span>{:else}<i>?</i>{/if}<small>{String(n).padStart(4, '0')}</small>
      </button>
    {/each}
  </div>
</div>

<style>
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(78px, 1fr)); gap: 5px; align-content: start; }
  button { min-width: 0; height: 92px; padding: 2px; display: flex; flex-direction: column; align-items: center; justify-content: center; background: var(--row); border-color: var(--row-edge); color: var(--ink); font-size: 12.5px; content-visibility: auto; contain-intrinsic-size: 78px 92px; }
  button:disabled { background: #dccba0; }
  .gold { border: 3px solid #d99a00; }
  span { max-width: 100%; } small { font-size: 12px; color: var(--soft); }
  i { height: 56px; font: 800 30px/56px Nunito, sans-serif; color: #947a48; }
</style>
