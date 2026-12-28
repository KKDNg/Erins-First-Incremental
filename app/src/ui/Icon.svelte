<script lang="ts">
  let { name, size = 24, colour = '#fff' }: { name: string; size?: number; colour?: string } = $props();
  const BERRIES = ['#e0562f', '#e3c22a', '#5b6fd6', '#6fb04a', '#ee83b8', '#c93a3a', '#f0a830'];
  const berry = $derived(BERRIES[Number(name.at(-1)) || 0]);
  const metal = $derived(({ medal0: '#b5a37c', medal1: '#cd8a4b', medal2: '#c3ccd6', medal3: '#ffcf3f' } as Record<string, string>)[name]);
</script>

{#snippet leaves(x: number, y: number, k: number)}
  <path d="M{x} {y}l{-4 * k} {-4 * k}l{-5 * k} {0.5 * k}l{4 * k} {4 * k}z" fill="#4f9a3c" stroke="none" /><path d="M{x} {y}l{4 * k} {-4 * k}l{5 * k} {0.5 * k}l{-4 * k} {4 * k}z" fill="#66b54c" stroke="none" />
{/snippet}
{#snippet fruit(x: number, y: number, r: number)}
  <circle cx={x} cy={y} {r} fill={berry} stroke="#0004" stroke-width="1.2" /><circle cx={x - r * 0.33} cy={y - r * 0.35} r={r * 0.26} fill="#fff9" />{@render leaves(x, y - r * 0.8, r / 9)}
{/snippet}

<svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke={colour} stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
  {#if name === 'card'}<rect x="2" y="5" width="20" height="14" rx="2" /><circle cx="8" cy="11" r="2" /><path d="M5 16h6M14 10h5M14 14h5" />
  {:else if name === 'gear'}<circle cx="12" cy="12" r="6.2" fill={colour} stroke="none" /><path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.600l2.200 2.200M16.200 16.200l2.200 2.200M18.400 5.600l-2.200 2.200M7.800 16.200l-2.200 2.200" stroke-width="3.6" stroke-linecap="butt" /><circle cx="12" cy="12" r="2.6" fill="#3a2410" stroke="none" />
  {:else if name === 'gift'}<path d="M3 11h18v10H3z" fill="#d33a2f" stroke="none" /><path d="M2 7h20v5H2z" fill="#ee5346" stroke="none" /><path d="M12 7v14" stroke="#ffd34d" stroke-width="3" stroke-linecap="butt" /><path d="M12 7C8 7 6 2 9 2s3 5 3 5 0-5 3-5 1 5-3 5Z" stroke="#ffd34d" />
  {:else if name === 'monsters'}<g fill={colour} stroke="none"><ellipse cx="5" cy="11.500" rx="2.300" ry="3" transform="rotate(-20 5 11.500)" /><ellipse cx="9.300" cy="6.500" rx="2.400" ry="3.300" transform="rotate(-6 9.300 6.500)" /><ellipse cx="14.700" cy="6.500" rx="2.400" ry="3.300" transform="rotate(6 14.700 6.500)" /><ellipse cx="19" cy="11.500" rx="2.300" ry="3" transform="rotate(20 19 11.500)" /><path d="M12 11.500c3 0 6.300 3.700 6.300 6.600 0 2.300-1.800 3.200-3.500 2.900-1-.200-1.900-.500-2.800-.500s-1.800.300-2.800.500c-1.700.300-3.500-.600-3.500-2.900 0-2.900 3.300-6.600 6.300-6.600Z" /></g>
  {:else if name === 'gyms'}<path d="M12 2.200 20.500 6v6c0 5-3.500 8.300-8.500 10-5-1.700-8.500-5-8.500-10V6Z" /><path d="m12 7 1.500 3.200 3.400.4-2.500 2.400.7 3.400-3.100-1.700-3.100 1.700.7-3.400-2.500-2.400 3.400-.4Z" fill={colour} stroke="none" />
  {:else if name === 'jobs'}<rect x="2.500" y="7.500" width="19" height="13" rx="2" /><path d="M8.500 7.500V5a1.500 1.500 0 0 1 1.500-1.500h4A1.500 1.500 0 0 1 15.500 5v2.500M2.500 13h7M14.500 13h7" /><rect x="9.800" y="11.300" width="4.400" height="3.600" rx="1" fill={colour} stroke="none" />
  {:else if name === 'ascend'}<path d="m5 12.500 7-7 7 7M5 19.500l7-7 7 7" stroke-width="3" />
  {:else if name === 'more'}<g fill={colour} stroke="none"><circle cx="5" cy="12" r="2.500" /><circle cx="12" cy="12" r="2.500" /><circle cx="19" cy="12" r="2.500" /></g>
  {:else if name === 'crown'}<path d="M3 18 2 7l6 4 4-7 4 7 6-4-1 11Z" fill="#ffd447" stroke="#b8860b" stroke-width="1.6" />
  {:else if name === 'sparkle'}<path d="M12 1.500l2.600 7.900L22.500 12l-7.900 2.600L12 22.500l-2.600-7.900L1.500 12l7.900-2.600Z" fill={colour} stroke="none" />
  {:else if name === 'egg'}<path d="M12 2c4 0 7.500 6.500 7.500 11.500a7.500 7.500 0 0 1-15 0C4.500 8.500 8 2 12 2Z" fill="#fff6dc" stroke="#8a6a3c" stroke-width="1.8" /><g fill="#4faf5c" stroke="none"><circle cx="9.200" cy="10" r="2" /><circle cx="15" cy="13.500" r="2" /><circle cx="10.200" cy="17" r="2" /></g>
  {:else if name.startsWith('berry')}{@render fruit(12, 14, 8)}
  {:else if name === 'soil' || name === 'sprout' || name.startsWith('bush')}
    <path d="M1.500 22a10.500 5 0 0 1 21 0Z" fill="#7a4a24" stroke="none" />
    {#if name !== 'soil'}<path d="M12 18v{name === 'sprout' ? -5 : -9}" stroke="#4f9a3c" stroke-width="1.600" />{@render leaves(12, name === 'sprout' ? 14 : 16, 1)}{/if}
    {#if name.startsWith('bush')}{@render fruit(12, 6.5, 4.6)}{/if}
  {:else if metal}
    <path d="M10 10 4 1h5l5 8Z" fill={name === 'medal0' ? '#a89a7c' : '#4a7fd0'} stroke="none" /><path d="M14 10l6-9h-5l-5 8Z" fill={name === 'medal0' ? '#a89a7c' : '#d9433f'} stroke="none" />
    <circle cx="12" cy="15" r="7.500" fill={metal} stroke="#0004" stroke-width="1.500" /><path d="m12 10.500 1.300 3 3.200.2-2.500 2 .9 3.100L12 17l-2.900 1.800.9-3.100-2.500-2 3.200-.2Z" fill="#fffa" stroke="none" />
  {:else if name === 'weather0' || name === 'weather1'}<circle cx="12" cy="12" r="5" fill={name === 'weather1' ? '#ffcf3f' : '#ffe9a0'} stroke="none" /><path stroke={name === 'weather1' ? '#ffcf3f' : '#ffe9a0'} d="M12 2v2.500M12 19.500V22M2 12h2.500M19.500 12H22M5 5l1.700 1.700M17.300 17.300 19 19M19 5l-1.700 1.700M6.700 17.300 5 19" />
  {:else if name === 'weather2' || name === 'weather5'}<path d="M7 14a4 4 0 0 1 .4-8 5.500 5.500 0 0 1 10.200 1.500A3.300 3.300 0 0 1 17.500 14Z" fill={name === 'weather2' ? '#c9d6e6' : '#a9a7bd'} stroke="none" />{#if name === 'weather2'}<path d="M8 17l-1 4M12.500 17l-1 4M17 17l-1 4" stroke="#6db4ff" />{:else}<path d="M4 17.500h16M6 21.500h12" stroke="#a9a7bd" />{/if}
  {:else if name === 'weather3'}<path d="M5 5h16M3 10h16M5 15h16M3 20h16" stroke="#e3bb6b" />
  {:else if name === 'weather4'}<path d="M12 2v20M3.300 7l17.400 10M20.700 7 3.300 17" stroke="#dff4ff" />
  {:else if name === 'weather6'}<path d="M2 7h12a2.500 2.500 0 1 0-2.500-2.500M2 12h17a2.500 2.500 0 1 1-2.500 2.500M2 17h9a2.300 2.300 0 1 1-2.300 2.300" stroke="#d5efe6" />
  {:else if name === 'dex'}<rect x="4" y="2.500" width="16" height="19" rx="2.500" /><circle cx="9" cy="8" r="2.500" /><path d="M8 14h8M8 17.500h5" />
  {:else if name === 'key'}<circle cx="7.500" cy="15.500" r="4.500" /><path d="M11 12 20 3M16 7l3 3M19 4l2 2" />
  {:else if name === 'help'}<circle cx="12" cy="12" r="9.500" /><path d="M9 9.200a3 3 0 1 1 4.200 2.800c-.8.400-1.200 1-1.200 2M12 17.500v.1" />
  {/if}
</svg>

<style>svg { display: block; flex: none; }</style>
