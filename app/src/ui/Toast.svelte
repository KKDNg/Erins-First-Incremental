<script lang="ts">
  import { s } from '../lib/state.svelte';
  import { hideToast } from '../lib/toast';
</script>

<!-- It has a place of its own: the list above gets shorter for a moment, so nothing is ever covered. -->
{#if s.toast}{#key s.toast.id}<button class="toast" onclick={hideToast} aria-live="polite">{s.toast.text}</button>{/key}{/if}

<style>
  .toast { flex: none; margin: 4px 4px 0; min-height: 40px; padding: 7px 9px; color: #fff; background: #140d08; border: 2px solid var(--edge); border-radius: 12px; font-size: 14.5px; line-height: 1.25; white-space: pre-line; animation: in 0.15s; }
  @keyframes in { from { opacity: 0; transform: translateY(6px); } }
</style>
