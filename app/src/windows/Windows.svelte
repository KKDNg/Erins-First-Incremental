<script lang="ts">
  import { s } from '../lib/state.svelte';
  import Ascend from './AskAscend.svelte';
  import Card from './Card.svelte';
  import Days from './Days.svelte';
  import Entry from './Entry.svelte';
  import Finale from './Finale.svelte';
  import Hall from './Hall.svelte';
  import Hatched from './Hatched.svelte';
  import Help from './Help.svelte';
  import Medals from './Medals.svelte';
  import Offline from './Offline.svelte';
  import Options from './Options.svelte';
  import Partner from './Partner.svelte';
  import Pick from './Pick.svelte';
  import Plant from './Plant.svelte';
  import Quiz from './Quiz.svelte';
  import Ready from './Ready.svelte';
  import TwoSaves from './TwoSaves.svelte';
  import Welcome from './Welcome.svelte';
  import Rename from './Rename.svelte';
  const all: Record<string, any> = { ascend: Ascend, card: Card, entry: Entry, hall: Hall, hatched: Hatched, help: Help, medals: Medals, offline: Offline, options: Options, partner: Partner, pick: Pick, plant: Plant, quiz: Quiz, ready: Ready, rename: Rename, twosaves: TwoSaves, days: Days, finale: Finale, welcome: Welcome };
  const What = $derived(s.window ? all[s.window.kind] : null);
  let shown = $state(0); // a press that opened the window does not close it again
  $effect(() => { if (s.window) shown = performance.now(); });
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && (s.window = null)} />

{#if s.window}
  <div class="shade" role="presentation" onclick={(e) => e.target === e.currentTarget && performance.now() - shown > 250 && (s.window = null)}>
    {#key s.window}<div class="window" role="dialog" aria-modal="true"><What {...s.window} /></div>{/key}
  </div>
{/if}

<style>
  .shade { position: absolute; inset: 0; z-index: 50; display: flex; align-items: center; justify-content: center; background: #000a; padding: max(10px, env(safe-area-inset-top)) 10px max(10px, env(safe-area-inset-bottom)); }
  .window { width: 100%; max-height: 100%; display: flex; flex-direction: column; gap: 9px; padding: 13px 11px; background: var(--paper); border: 3px solid var(--edge); border-radius: 15px; font-size: 15px; animation: up 0.14s; }
  @keyframes up { from { transform: scale(0.95); opacity: 0; } }
  .window :global(.foot) { flex: none; display: flex; gap: 7px; }
  .window :global(.foot button) { flex: 1 1 0; min-width: 0; padding: 0 5px; font-weight: 800; border-color: var(--gold); }
</style>
