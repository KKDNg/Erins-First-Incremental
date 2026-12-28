<script lang="ts">
  import { s } from '../lib/state.svelte';
  import { hideToast } from '../lib/toast';
</script>

{#if s.toast}{#key s.toast.id}<button class="toast" onclick={hideToast} aria-live="polite">{s.toast.text}</button>{/key}{/if}

<style>
  .toast { position: absolute; z-index: 30; left: 10px; right: 10px; bottom: 8px; min-height: 40px; padding: 7px 9px; background: #140d08f2; border: 2px solid var(--edge); border-radius: 12px; font-size: 14.5px; line-height: 1.25; white-space: pre-line; animation: in 0.15s; }
  @keyframes in { from { opacity: 0; transform: translateY(6px); } }
</style>
