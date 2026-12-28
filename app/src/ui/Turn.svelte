<script lang="ts">
  import { g, s } from '../lib/state.svelte';
  let { title }: { title: string } = $props();
</script>

<div class="line">
  <button aria-label="Region Before" disabled={s.region === 0} onclick={() => s.region--}>&lt;</button>
  <h2 class="grow cut">{title}</h2>
  <button aria-label="Next Region" disabled={s.region >= g.region_count() - 1} onclick={() => s.region++}>&gt;</button>
</div>

<style>button { width: 46px; min-height: 40px; font-size: 20px; font-weight: 800; padding: 0; }</style>
