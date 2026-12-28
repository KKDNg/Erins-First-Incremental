<script lang="ts">
  import { onMount } from 'svelte';
  import { s } from '../lib/state.svelte';
  import { keepAll, kept, onHomeScreen } from '../lib/offline';
  let share = $state(0);
  let busy = $state(false);
  const home = onHomeScreen();
  onMount(() => void kept().then((x) => (share = x)));
  async function all() {
    busy = true;
    await keepAll((x) => (share = x));
    busy = false;
  }
</script>

<h2>Play Without Internet</h2>
{#if !home}
  <p>Put the game on your Home Screen and it opens like an app:</p>
  <ol><li>Open this page in Safari.</li><li>Press the Share button.</li><li>Choose Add To Home Screen.</li></ol>
  <p class="note">The Home Screen app has a save of its own. To take your game along, save a backup under Options here, and load it in the app.</p>
{:else}<p>The game is on your Home Screen and opens without internet.</p>{/if}
<p>Pictures kept on this device: {Math.floor(share * 100)}%</p>
<div class="bar"><div style="transform:scaleX({share})"></div></div>
<p class="note">All 2,050 pictures are about 52 MB. {home ? 'They come by themselves while you play.' : 'The others show a gap when you have no internet.'}</p>
<div class="foot"><button class="go" disabled={busy || share >= 1} onclick={all}>{share >= 1 ? 'All There' : busy ? 'Coming...' : 'Get All Pictures'}</button><button onclick={() => (s.window = { kind: 'options' })}>Back</button></div>

<style>p { line-height: 1.35; } ol { margin: 0; padding-left: 26px; line-height: 1.5; }</style>
