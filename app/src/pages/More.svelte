<script lang="ts">
  import { g, live, num, s, type Page } from '../lib/state.svelte';
  import Icon from '../ui/Icon.svelte';
  const ripe = $derived(live(() => g.berries_ripe()));
  const tiles = $derived<[string, string, string, number, boolean, () => void][]>([
    ['berry0', 'Berries', live(() => (g.has_patch() ? (ripe ? `${ripe} Ripe` : 'Plant And Eat') : 'From Zone 80')), ripe, live(() => g.has_patch()), go('berries')],
    ['dex', 'Pokédex', `${num(live(() => g.registered()))} Of 1,025`, 0, true, go('dex')],
    ['sparkle', 'Shiny', `${num(live(() => g.shiny_count(-1)))} Found`, 0, true, go('shiny')],
    ['key', 'Key Items', live(() => (g.has_key_items() ? 'From Champions' : 'Later On')), 0, live(() => g.has_key_items()), go('keys')],
    ['card', 'Trainer Card', 'Medals, Hall Of Fame', 0, true, () => (s.window = { kind: 'card' })],
    ['help', 'How It Works', 'Every Part Explained', 0, true, () => (s.window = { kind: 'help' })],
  ]);
  function go(p: Page) {
    return () => { s.region = g.region(); s.page = p; };
  }
</script>

<div class="page"><div class="scroll grid">
  {#each tiles as [icon, title, text, n, there, press]}
    <button disabled={!there} onclick={press}><Icon name={icon} size={38} colour="#7a3fb0" /><b>{title}</b><small>{text}</small>{#if n > 0}<i>{n}</i>{/if}</button>
  {/each}
</div></div>

<style>
  .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; align-content: start; }
  button { position: relative; height: 104px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px; background: var(--row); border-color: var(--row-edge); color: var(--ink); }
  b { font-size: 17px; font-weight: 800; } small { font-size: 13px; color: var(--soft); }
  i { position: absolute; right: 7px; top: 7px; min-width: 24px; height: 24px; border-radius: 12px; background: #cc3527; color: #fff; font: 800 14px/24px Nunito, sans-serif; }
</style>
