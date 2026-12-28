<script lang="ts">
  import { item } from '../lib/pics';
  import { g } from '../lib/state.svelte';
  import Icon from './Icon.svelte';
  let { b, size }: { b: number; size: number } = $props();
  const src = $derived(item(g.berry_name(b)));
</script>
{#if src}<img {src} alt="" width={size} height={size} style="object-fit:contain" />{:else}<Icon name="berry{b}" {size} />{/if}
