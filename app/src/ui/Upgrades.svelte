<script lang="ts">
  import { mix } from '../lib/colour';
  import type { Upgrade } from '../lib/upgrades';
  let { all, press }: { all: Upgrade[]; press: (u: Upgrade) => void } = $props();
  const COLOURS = { attack: '#c93f31', same: '#c93f31', team: '#326cbd', gold: '#b97d08', evolved: '#8a4fc0', ability: '#178880', master: '#bd7d00', nature: '' };
  const HEARTS = ['#d64d27', '#bd9b00', '#5264cf', '#47903a', '#d9579b', '#857d70'];
  const tile = (u: Upgrade) => {
    const c = u.look === 'nature' ? HEARTS[u.flavour ?? 5] : COLOURS[u.look];
    return u.state === 'locked' ? '#a8977c' : u.state === 'saving' ? mix(c, '#a8977c', 0.55) : c;
  };
  const NAMES = { attack: 'Attack', same: 'Attack Of Its Own Type', team: 'Team Move', gold: 'Gold Move', evolved: 'Evolution', ability: 'Ability', master: 'Level 1000', nature: 'Nature' };
</script>

<div>
  {#each all as u (u.id)}
    <button class={u.state} style="background:{tile(u)}" aria-label="{NAMES[u.look]}, {u.state}" onclick={() => press(u)}>
      <svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round">
        {#if u.look === 'attack' || u.look === 'same'}<path d="M20.500 3.500v3.500l-9.500 9.500-3.500-3.500 9.500-9.500Z" fill="currentColor" stroke="none" /><path d="m5 11.500 7.500 7.500M8 16l-4.500 4.500" />{#if u.look === 'same'}<path d="m6.500 1 1.500 4 4 1.500-4 1.500-1.500 4L5 8 1 6.500 5 5Z" fill="#ffe27a" stroke="none" />{/if}
        {:else if u.look === 'team'}<g fill="currentColor" stroke="none"><circle cx="12" cy="7.500" r="3.700" /><path d="M6.500 19.500c0-5 2.200-7.300 5.500-7.300s5.500 2.300 5.500 7.300Z" /><g opacity=".75"><circle cx="4.700" cy="10" r="2.500" /><circle cx="19.300" cy="10" r="2.500" /><path d="M1 18.500c0-3.500 1.400-5.200 3.700-5.200.6 0 1 .1 1.400.3-.8 1.300-1.200 3-1.200 4.900ZM23 18.500c0-3.500-1.400-5.200-3.700-5.200-.6 0-1 .1-1.400.3.8 1.300 1.200 3 1.200 4.900Z" /></g></g>
        {:else if u.look === 'gold'}<circle cx="12" cy="12" r="8.500" fill="currentColor" stroke="none" /><circle cx="12" cy="12" r="5.200" stroke="#b97d08" stroke-width="1.600" />
        {:else if u.look === 'evolved'}<path d="m5.500 11.500 6.500-6.500 6.500 6.500M5.500 18.500 12 12l6.500 6.500" stroke-width="3" />
        {:else if u.look === 'ability'}<path d="M12 12c1.500-2.200 4.700-.7 4.200 2.300-.6 3.600-5.600 5-8.700 2.200C3.500 12.800 5 6 10.500 4.500c5-1.300 9.500 2 9.800 7" stroke-width="2.700" />
        {:else if u.look === 'master'}<path d="m12 2.500 2.800 6.200 6.700.7-5 4.500 1.400 6.600L12 17.100l-5.900 3.400 1.400-6.600-5-4.500 6.700-.7Z" fill="currentColor" stroke="none" />
        {:else}<path d="M12 20.500C5 15.500 3 12 3 8.600a4.700 4.700 0 0 1 9-1.900 4.700 4.700 0 0 1 9 1.900c0 3.400-2 6.900-9 11.900Z" fill="currentColor" stroke="none" />{/if}
      </svg>
      {#if u.state === 'learned'}<i><svg viewBox="0 0 12 12" aria-hidden="true"><path d="m2.500 6.300 2.400 2.500 4.600-5.300" fill="none" stroke="#fff" stroke-width="2.200" /></svg></i>{/if}
    </button>
  {/each}
</div>

<style>
  div { display: flex; flex-wrap: wrap; gap: 4px 3px; margin-top: 4px; }
  button { position: relative; width: 25px; height: 25px; min-height: 0; padding: 2px; border: 2px solid #0005; border-radius: 7px; color: #fff; }
  /* A finger is wider than the picture */
  button::after { content: ''; position: absolute; inset: -5px -4px; }
  svg { display: block; width: 100%; height: 100%; }
  .locked { color: #fff9; border-color: #87765c; }
  .saving { color: #fffc; }
  .ready { border-color: var(--gold); box-shadow: 0 0 5px 1px #ffbe1a; }
  .learned { border-color: #1f7437; }
  i { position: absolute; right: -4px; bottom: -4px; width: 12px; height: 12px; border-radius: 50%; background: #1f7437; padding: 1px; }
</style>
