<script lang="ts">
  import { item } from '../lib/pics';
  import { g } from '../lib/state.svelte';
  import Icon from './Icon.svelte';
  /** The owner's picture of a ball (images/items/Great Ball.png), or a plain coloured one with its letter (a star for the Master Ball, as M is Mega Evolution). */
  let { kind, size }: { kind: number; size: number } = $props();
  const COLOURS = ['#d8483c', '#2f6fd0', '#2f2f36', '#7a3fb0'];
  const src = $derived(item(g.ball_name(kind)));
</script>

{#if src}<img {src} alt={g.ball_name(kind)} width={size} height={size} />
{:else}<i role="img" aria-label={g.ball_name(kind)} style="width:{size}px;height:{size}px;font-size:{size * 0.55}px;background:radial-gradient(circle at 34% 28%, #fff9 0 12%, transparent 34%), {COLOURS[kind]}">{#if kind === 3}<Icon name="sparkle" size={size * 0.6} colour="#ffe08a" />{:else}{g.ball_name(kind)[0]}{/if}</i>{/if}

<style>
  img { object-fit: contain; flex: none; }
  i { flex: none; display: inline-grid; place-items: center; border-radius: 50%; border: 2px solid var(--gold); color: #fff; font-family: Nunito, sans-serif; font-weight: 800; font-style: normal; line-height: 1; }
</style>
