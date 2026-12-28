<script lang="ts">
  import { handleEvents } from '../lib/events';
  import { g, live, refresh, s } from '../lib/state.svelte';
  import { play } from '../lib/sound';
  import { clockLong } from '../lib/text';
  import { toast } from '../lib/toast';
  import Back from '../ui/Back.svelte';
  import Berry from '../ui/Berry.svelte';
  import Icon from '../ui/Icon.svelte';
  const plots = $derived(live(() => Array.from({ length: g.plots() }, (_, k) => {
    const b = g.plot_berry(k);
    const left = g.plot_left(k);
    return { b, left, grown: b < 0 ? 0 : Math.max(0, 1 - left / (g.berry_hours(b) * 3600 * g.berry_time())) };
  })));
  function eat(k: number) {
    const b = g.eat(k);
    if (b >= 0) {
      play('skill');
      toast(`${g.berry_name(b)} eaten! ${g.berry_text(b)}`, 4);
    }
    handleEvents();
    refresh();
  }
</script>

<div class="page">
  <Back title="Berry Patch" />
  <p class="note">Plant a berry, let it grow, and eat it when you need it: a ripe one waits for you. They grow while the game is closed, too.</p>
  <div class="scroll stack">
    {#each plots as p, k (k)}
      <div class="card">
        <div class="line">
          {#if p.b < 0}<Icon name="soil" size={52} />{:else if p.left <= 0}<Berry b={p.b} size={52} />{:else}<Icon name={p.grown < 0.5 ? 'sprout' : `bush${p.b}`} size={52} />{/if}
          <div class="grow"><b>{p.b < 0 ? 'Empty Plot' : g.berry_name(p.b)}</b><div>{p.b < 0 ? 'Choose what to plant here.' : g.berry_text(p.b)}</div></div>
          {#if p.b < 0}<button class="blue" onclick={() => (s.window = { kind: 'plant', plot: k })}>Plant</button>
          {:else if p.left <= 0}<button class="go" onclick={() => eat(k)}>Eat</button>
          {:else}<button disabled>{clockLong(p.left)}</button>{/if}
        </div>
        {#if p.b >= 0 && p.left > 0}<div class="bar"><div style="transform:scaleX({p.grown})"></div></div>{/if}
      </div>
    {/each}
    <p class="note">The heart on a monster's row is its nature, and its colour is the flavour it likes. Pick a party that shares one, and a single berry helps them all.</p>
  </div>
</div>

<style>
  .card { flex: none; padding: 9px; display: flex; flex-direction: column; gap: 7px; font-size: 14px; color: var(--soft); }
  b { font-size: 17px; font-weight: 800; color: var(--purple); }
  button { flex: 0 0 88px; min-height: 48px; font-weight: 800; }
</style>
