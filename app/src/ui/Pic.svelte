<script lang="ts">
  import { creature } from '../lib/pics';
  import { g } from '../lib/state.svelte';
  /** A creature, in its shiny colours if its family is shiny (or as told). */
  let { n, size, shiny, dark = false }: { n: number; size: number; shiny?: boolean; dark?: boolean } = $props();
  const src = $derived(creature(n, shiny ?? g.is_shiny(n)));
</script>

<img {src} alt={dark ? '' : g.name_of(n)} width={size} height={size} class:dark loading="lazy" decoding="async" draggable="false" />

<style>
  img { object-fit: contain; flex: none; }
  .dark { filter: brightness(0) opacity(0.45); }
</style>
