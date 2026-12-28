<script lang="ts">
  import { badge, type } from '../lib/pics';
  import { CHAMPION, g } from '../lib/state.svelte';
  /** The owner's picture of a badge, ribbon or trophy, or a drawn medal. Dark until it is earned; the number counts wins. */
  let { r, who, times, size = 44 }: { r: number; who: number; times: number; size?: number } = $props();
  const src = $derived(badge(g.region_name(r), g.trainer_prize(r, who)));
  const kind = $derived(g.trainer_type(r, who));
  const colour = $derived(kind < 0 ? '#ffcc33' : g.type_colour(kind));
  const icon = $derived(kind < 0 ? null : type(g.type_name(kind)));
</script>

<div style="width:{size}px;height:{size}px" class:dark={times === 0}>
  {#if src}<img {src} alt="" />
  {:else if who === CHAMPION}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="m12 1 3.200 7.300 7.900.8-5.900 5.300 1.700 7.800L12 18.200l-6.900 4 1.700-7.800L.9 9.100l7.900-.8Z" fill={colour} stroke="#0006" /></svg>
  {:else}<span style="background:{colour}">{#if icon}<img src={icon} alt="" />{/if}</span>{/if}
  {#if times > 1}<b>x{times}</b>{/if}
</div>

<style>
  div { position: relative; flex: none; }
  img, svg { width: 100%; height: 100%; object-fit: contain; }
  span { display: grid; place-items: center; width: 100%; height: 100%; border-radius: 50%; border: 3px solid #0005; padding: 15%; }
  .dark :is(img, svg, span) { filter: brightness(0.35) saturate(0.6); }
  b { position: absolute; right: -4px; bottom: -4px; font-size: 14px; color: #fff; background: #2b1a05; border-radius: 7px; padding: 0 4px; }
</style>
