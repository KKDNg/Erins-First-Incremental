<script lang="ts">
  import { flinch } from '../lib/events';
  import { creature } from '../lib/pics';
  import { g, s } from '../lib/state.svelte';
  import Icon from './Icon.svelte';
  const n = $derived((void s.monster, g.monster_dex_number()));
  const shiny = $derived((void s.monster, g.monster_is_shiny()));
  const big = $derived((void s.monster, g.monster_is_boss()));
  const scale = $derived((void s.monster, [0.76, 0.88, 1][g.monster_stage()] ?? 1));
  const crown = $derived(g.crown(n));
  let img = $state<HTMLImageElement>();
  let [w, h] = $state.raw([0, 0]);
  let [bw, bh] = $state.raw([0, 0]);
  let nat = $state.raw([1, 1]);
  let box = $state<HTMLElement>();
  $effect(() => {
    if (!box) return;
    const o = new ResizeObserver(() => ([bw, bh] = [box!.clientWidth, box!.clientHeight]));
    o.observe(box);
    return () => o.disconnect();
  });
  const fit = $derived(Math.min((bw * scale) / nat[0], ((bh - (big ? 13 : 0)) * scale) / nat[1]));
  $effect(() => void ([w, h] = [nat[0] * fit, nat[1] * fit]));
  const half = $derived((Math.max(w, h) * crown[2]) / 100);
  let shake = $state<HTMLElement>();
  $effect(() => {
    const hit = () => shake?.animate([{ transform: 'scale(1.1,.86)' }, { transform: 'none' }], 150);
    flinch.addEventListener('hit', hit);
    return () => flinch.removeEventListener('hit', hit);
  });
</script>

<div class="box" bind:this={box}>
  {#key s.monster}
    <div class="appear" class:dead={s.dead}>
      <div class="bob" bind:this={shake} style="width:{w}px;height:{h}px">
        <img bind:this={img} src={creature(n, shiny)} alt={g.monster_name()} style="width:{w}px;height:{h}px" onload={() => img && (nat = [img.naturalWidth, img.naturalHeight])} draggable="false" />
        {#if big && w > 0}<div class="crown" style="left:{(w * crown[0]) / 100 - half}px;top:{(h * crown[1]) / 100 - half * 1.35}px"><Icon name="crown" size={half * 2} /></div>{/if}
        {#if shiny}{#each Array(8) as _, i}<div class="star" style="left:{50 + 46 * Math.cos(i * 2.4)}%;top:{50 + 44 * Math.sin(i * 2.4)}%;animation-delay:{i * -0.31}s"><Icon name="sparkle" size={15} colour="#fff2a0" /></div>{/each}{/if}
      </div>
    </div>
  {/key}
</div>

<style>
  .box { position: absolute; left: 88px; right: 88px; top: 74px; bottom: 53px; display: flex; align-items: flex-end; justify-content: center; pointer-events: none; }
  .appear { transform-origin: bottom; animation: appear 0.22s ease-out; }
  .appear::before { content: ''; position: absolute; left: 12%; right: 12%; bottom: -5px; height: 12px; border-radius: 50%; background: #0002; }
  .bob { position: relative; transform-origin: bottom; animation: bob 1.75s ease-in-out infinite; }
  .dead { transition: transform 0.32s, opacity 0.32s; transform: scale(1.35, 0); opacity: 0; }
  .crown, .star { position: absolute; }
  .star { margin: -7px; animation: twinkle 2.4s infinite; }
  @keyframes appear { from { transform: scale(0); } }
  @keyframes bob { 50% { transform: scaleY(1.035); } }
  @keyframes twinkle { 0%, 100% { opacity: 0; transform: scale(0.2); } 50% { opacity: 1; transform: none; } }
</style>
