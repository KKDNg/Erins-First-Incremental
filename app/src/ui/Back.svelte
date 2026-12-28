<script lang="ts">
  import { s } from '../lib/state.svelte';
  let { title }: { title: string } = $props();
</script>
<div class="line"><button onclick={() => (s.page = 'more')}>Back</button><h2 class="grow">{title}</h2><span></span></div>
<style>button, span { width: 62px; min-height: 38px; padding: 0; font-size: 14.5px; }</style>
