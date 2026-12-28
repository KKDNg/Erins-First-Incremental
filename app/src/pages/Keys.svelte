<script lang="ts">
  import { item } from '../lib/pics';
  import { CHAMPION, g, live } from '../lib/state.svelte';
  import Back from '../ui/Back.svelte';
</script>

<div class="page">
  <Back title="Key Items" />
  <p class="note">Beat a region's Champion to get one. You keep it for good, also when you ascend, and it works by itself.</p>
  <div class="scroll stack">
    {#each Array(g.region_count()) as _, r}
      {@const have = live(() => g.has_badge(r, CHAMPION))}
      {@const pic = item(g.key_item_name(r))}
      <div class="card line" class:have>
        {#if pic}<img src={pic} alt="" width="44" height="44" />{:else}<i>{g.key_item_name(r)[0]}</i>{/if}
        <div class="grow"><div class="line"><b class="grow">{g.key_item_name(r)}</b><small class:good={have}>{have ? 'Yours' : `${g.region_name(r)}'s Champion`}</small></div><div>{g.key_item_text(r)}</div></div>
      </div>
    {/each}
  </div>
</div>

<style>
  .card { flex: none; padding: 8px 10px; gap: 10px; font-size: 14px; }
  .have { background: #ffe9a8; border: 3px solid #d99a00; }
  b { font-size: 16.5px; font-weight: 800; color: var(--purple); } small { font-size: 13px; color: var(--soft); } small.good { color: var(--green); }
  i { flex: 0 0 44px; height: 44px; display: grid; place-items: center; border-radius: 50%; background: #94836a; border: 3px solid #0003; color: #fff; font: 800 21px Nunito, sans-serif; }
  .have i { background: #8a4fc0; }
</style>
