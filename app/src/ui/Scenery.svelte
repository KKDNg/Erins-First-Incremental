<script lang="ts">
  import { darken, lighten, mix } from '../lib/colour';
  /** The sky follows the real time of day: light by day, warm at dawn and dusk, stars and a moon at night. */
  let { tint }: { tint: string } = $props();
  const ROCKS = [0.89, 0.63, 0.95, 0.72, 0.58, 0.83, 0.99, 0.66, 0.78];
  const STARS = Array.from({ length: 40 }, (_, i) => [(i * 73.7) % 393, (i * 41.3) % 130, 0.6 + ((i * 7) % 10) / 12]);
  let hour = $state(10);
  $effect(() => {
    const look = () => { const d = new Date(); hour = d.getHours() + d.getMinutes() / 60; };
    look();
    const t = setInterval(look, 60_000);
    return () => clearInterval(t);
  });
  const sun = $derived(Math.min(1, Math.max(0, Math.min((hour - 5) / 2, (19 - hour) / 2))));
  const top = $derived(mix(darken(tint, 0.82), darken(mix(tint, '#7fb8ea', 0.65), 0.35), sun));
  const low = $derived(mix(mix(darken(tint, 0.6), darken(mix(tint, '#cfe6f7', 0.5), 0.28), sun), darken('#d9793f', 0.25), (1 - Math.abs(sun - 0.5) * 2) * 0.6));
  const rock = $derived(mix(darken(tint, 0.78), darken(tint, 0.45), sun));
  const water = $derived(darken(mix(tint, '#2f8fe0', 0.6), 0.35));
  const dirt = $derived(mix('#7a5230', tint, 0.15));
  const grass = $derived(mix('#5fae3e', tint, 0.35));
</script>

<svg viewBox="0 0 393 246" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
  <defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color={top} /><stop offset="1" stop-color={low} /></linearGradient></defs>
  <rect x="-200" width="800" height="246" fill="url(#sky)" />
  {#if sun < 0.5}<g opacity={1 - sun * 2}>{#each STARS as [x, y, r]}<circle cx={x} cy={y} {r} fill="#fff" opacity={0.3 + r * 0.4} />{/each}<circle cx="118" cy="66" r="10" fill="#fff7d1" /><circle cx="122" cy="63" r="8.500" fill={top} /></g>{/if}
  {#each ROCKS as k, i}<path d="M{(i + 0.5) * 43.7 - 35} 152l10 {-88 * k}l22 {-38 * k}l24 {19 * k}l24 {107 * k}Z" fill={rock} />{/each}
  <rect x="-200" y="152" width="800" height="94" fill={water} />
  <path d="M10 170h40M340 176h46M4 200h30M352 212h36M20 226h40" stroke="#fff" stroke-opacity=".14" stroke-width="2" />
  <ellipse cx="196" cy="192" rx="146" ry="46" fill={darken(dirt, 0.25)} /><ellipse cx="196" cy="184" rx="149" ry="46" fill={dirt} />
  <ellipse cx="196" cy="174" rx="149" ry="45" fill={grass} /><ellipse cx="176" cy="167" rx="100" ry="26" fill={lighten(grass, 0.12)} />
</svg>

<style>svg { position: absolute; inset: 0; width: 100%; height: 100%; }</style>
