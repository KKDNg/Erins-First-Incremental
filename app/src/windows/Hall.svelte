<script lang="ts">
  import { g, list, s } from '../lib/state.svelte';
  import { capital, longTime } from '../lib/text';
  import Pic from '../ui/Pic.svelte';
  const hall = g.hall() as any[];
</script>

<h2>Hall Of Fame</h2>
<div class="scroll stack">
  {#if !hall.length}<p class="note">Beat a Champion, and the party that did it is remembered here for good.</p>{/if}
  {#each hall as f}<div class="fame"><b>Champion Of {g.region_name(f.region)}</b><small>After {capital(longTime(f.seconds))}, Journey {f.journey}</small><div class="line">{#each list(f.party) as n}<Pic {n} size={46} />{/each}</div></div>{/each}
</div>
<div class="foot"><button onclick={() => (s.window = { kind: 'card' })}>Back</button></div>

<style>
  .fame { flex: none; padding: 8px 10px; background: #ecdcff; border: 2px solid #7a3fb0; border-radius: 11px; }
  b, small { display: block; } b { font-size: 16px; font-weight: 800; color: #4a1f73; } small { font-size: 13px; color: var(--soft); } .line { justify-content: center; margin-top: 3px; }
</style>
