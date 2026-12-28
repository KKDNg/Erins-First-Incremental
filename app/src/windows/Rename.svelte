<script lang="ts">
  import { s } from '../lib/state.svelte';
  import { save } from '../lib/save';
  let name = $state(s.name);
  function ok(e: Event) {
    e.preventDefault();
    if (name.trim()) s.name = name.trim().slice(0, 14);
    save();
    s.window = { kind: 'card' };
  }
</script>

<form onsubmit={ok}>
  <h2>What Is Your Name?</h2>
  <!-- svelte-ignore a11y_autofocus -->
  <input bind:value={name} maxlength="14" autofocus aria-label="Your Name" autocomplete="off" />
  <div class="foot"><button class="go" type="submit">OK</button></div>
</form>

<style>
  form { display: flex; flex-direction: column; gap: 10px; }
  input { font: inherit; font-size: 20px; padding: 10px; text-align: center; color: var(--ink); background: #fff8e4; border: 2px solid var(--row-edge); border-radius: 10px; -webkit-user-select: text; user-select: text; }
</style>
