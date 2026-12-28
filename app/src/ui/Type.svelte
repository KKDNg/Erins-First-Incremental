<script lang="ts">
  import { type } from '../lib/pics';
  import { g } from '../lib/state.svelte';
  let { t, size = 20 }: { t: number; size?: number } = $props();
  const name = $derived(g.type_name(t));
  const src = $derived(type(name));
</script>

{#if src}<img {src} alt={name} width={size} height={size} draggable="false" />{:else}<span style="width:{size}px;height:{size}px;background:{g.type_colour(t)};font-size:{size * 0.55}px" title={name}>{name[0]}</span>{/if}

<style>
  img { flex: none; object-fit: contain; }
  span { flex: none; display: inline-grid; place-items: center; border-radius: 50%; color: #fff; }
</style>
