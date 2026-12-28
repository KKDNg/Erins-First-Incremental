<script lang="ts">
  import { goldPlace } from '../lib/fx';
  import { g, now, num, s } from '../lib/state.svelte';
  import Icon from './Icon.svelte';
  const gold = $derived(now(() => num(g.gold())));
</script>

<header>
  <button aria-label="Trainer Card, Medals And Hall Of Fame" onclick={() => (s.window = { kind: 'card' })}><Icon name="card" size={23} colour="#e8c98a" /></button>
  <div class="gold"><i use:goldPlace></i><span>{gold}</span></div>
  <button aria-label="Options" onclick={() => (s.window = { kind: 'options' })}><Icon name="gear" size={25} colour="#e8c98a" /></button>
</header>

<style>
  header { flex: none; display: flex; align-items: center; margin: 0 6px 4px; padding: 0 3px; height: 48px; background: #140c07; border: 2px solid var(--edge); border-radius: 12px; }
  button { width: 44px; min-height: 40px; height: 40px; padding: 0; display: grid; place-items: center; background: #3a2410; border-color: #6b4a2b; }
  .gold { flex: 1; display: flex; align-items: center; justify-content: center; gap: 9px; color: #fff; font-size: 27px; font-weight: 800; font-variant-numeric: tabular-nums; }
  i { width: 23px; height: 23px; border-radius: 50%; background: var(--gold); border: 3px solid #b8860b; }
</style>
