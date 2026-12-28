<script lang="ts">
  import Gold from './ui/Gold.svelte';
  import Stage from './ui/Stage.svelte';
  import Tabs from './ui/Tabs.svelte';
  import Toast from './ui/Toast.svelte';
  import Windows from './windows/Windows.svelte';
  import { s } from './lib/state.svelte';
  import Monsters from './pages/Monsters.svelte';
  import Gyms from './pages/Gyms.svelte';
  import Jobs from './pages/Jobs.svelte';
  import Ascend from './pages/Ascend.svelte';
  import More from './pages/More.svelte';
  import Berries from './pages/Berries.svelte';
  import Dex from './pages/Dex.svelte';
  import Shiny from './pages/Shiny.svelte';
  import Balls from './pages/Balls.svelte';
  import Keys from './pages/Keys.svelte';
  const pages = { monsters: Monsters, gyms: Gyms, jobs: Jobs, ascend: Ascend, more: More, berries: Berries, dex: Dex, shiny: Shiny, keys: Keys, balls: Balls };
  const Page = $derived(pages[s.page]);
</script>

<div class="phone">
  <Gold />
  <Stage />
  <main><Page /></main>
  <Toast />
  <Tabs />
  <Windows />
</div>
<div class="turn">Turn Your Phone Upright To Play</div>

<style>
  .phone {
    position: absolute; inset: 0; margin: auto; width: 100%; max-width: 430px; height: 100%; max-height: 932px; overflow: hidden; background: var(--frame);
    display: flex; flex-direction: column; padding: max(6px, env(safe-area-inset-top)) 0 max(6px, calc(env(safe-area-inset-bottom) - 8px));
  }
  main { flex: 1; min-height: 0; margin: 5px 4px 0; background: var(--paper); border: 2.5px solid var(--edge); border-radius: 13px; display: flex; flex-direction: column; overflow: hidden; }
  .turn { display: none; position: absolute; inset: 0; z-index: 99; place-items: center; background: #160e08; color: var(--paper); font-size: 22px; font-weight: 800; }
  @media (max-height: 470px) and (orientation: landscape) { .turn { display: grid; } }
  /* On a computer it keeps the shape of a phone */
  @media (min-width: 500px) and (min-height: 700px) { .phone { border-radius: 26px; box-shadow: 0 0 0 9px #0b0704, 0 0 60px #000; max-height: min(932px, calc(100% - 24px)); padding-top: 12px; } }
</style>
