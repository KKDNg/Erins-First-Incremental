<script lang="ts">
  import { CHAMPION, g, live } from '../lib/state.svelte';
  import Back from '../ui/Back.svelte';
  import Glyph from '../ui/Glyph.svelte';
</script>

<div class="page">
  <Back title="Key Items" />
  <p class="note">Beat a region's Champion to get one. You keep it for good, also when you ascend, and it works by itself.</p>
  <div class="scroll stack">
    {#each Array(g.region_count()) as _, r}
      {@const have = live(() => g.has_badge(r, CHAMPION))}
      <div class="card line" class:have>
        <Glyph name={g.key_item_name(r)} colour={have ? '#8a4fc0' : '#94836a'} size={46} />
        <div class="grow"><div class="line"><b class="grow">{g.key_item_name(r)}</b><small class:good={have}>{have ? 'Yours' : `${g.region_name(r)}'s Champion`}</small></div><div>{g.key_item_text(r)}</div></div>
      </div>
    {/each}
  </div>
</div>

<style>
  .card { flex: none; padding: 8px 10px; gap: 10px; font-size: 14px; }
  .have { background: #ffe9a8; border: 3px solid #d99a00; }
  b { font-size: 16.5px; font-weight: 800; color: var(--purple); } small { font-size: 13px; color: var(--soft); } small.good { color: var(--green); }
</style>
