<script lang="ts">
  import { g, list, num, s } from '../lib/state.svelte';
  /** Every part of the game in a sentence or two. Only what has been reached so far is listed. */
  const zone = g.highest_zone();
  const again = g.ascensions() > 0;
  const topics = ([
    ['Your Team', 'Beat a Big one and it joins you. Levels make it stronger. When it evolves it keeps its level and knows everything its earlier form could learn.', true],
    ['Small Pictures On A Row', 'Everything a monster can learn. A sword is more damage for itself (with a star: a move of its own type, which counts x1.5), three people is more for the whole team, a coin is more gold. Grey needs a level, a gold edge can be bought, a tick is learned. Press one to buy it, or to read what it is.', true],
    ['Abilities', 'The first picture on a row. Every monster has its real ability, and it works by itself. Many are simply more damage. Some only count in one weather, against Big ones and trainers, or in the last 10 seconds against them. Others give more gold, more critical hits, or more damage for the whole team. Press the picture to read it.', true],
    [`Level ${num(g.master_level())}`, `Every monster that reaches it does x${g.master_boost()} damage from then on. The star at the end of its row lights up.`, true],
    ['Types', 'A monster hits harder or softer depending on its type and the type of what is in front of it. Press the creature on the island to see what it is weak to.', true],
    ['Critical Hits', 'Every second each monster has a chance to do double damage. The faster it is in the games, the bigger the chance.', true],
    ['Party', `Pick six monsters for x${g.party_boost()} damage. You can change them at any time, except in a battle.`, g.hero_count() > 4 || again],
    ['Partner', `The one you chose at the start. All monsters of its type do +${g.partner_percent()}% damage until you ascend. The further you have been, the newer the ones to choose from.`, true],
    ['Weather', 'It changes every ten minutes and makes some types stronger. The bar under the place name shows which.', zone > 30 || again],
    ['Shinies', 'Big final evolutions are shiny 1 time in 4,096. A shiny pays ten minutes of gold, and its whole family does more damage for good, every time you find it. Once per ascension for each family.', true],
    ["Mystery Gifts And Who's That Pokémon", 'Both turn up by themselves on the left of the island. Up to three gifts wait for you.', zone > 10 || again],
    ['Natures', 'The heart on a row. Every monster gets one of the 25 real natures when it joins you, and keeps it until you ascend. Each helps a little with one thing, and its colour shows the flavour it likes: red is spicy, yellow sour, blue dry, green bitter, pink sweet. Grey ones do nothing, like in the games.', g.hero_count() > 2 || again],
    ['Berries', 'Plant them under More, then Berries. Five of them make every monster that likes the flavour do +50% damage for half an hour. A Leppa Berry brings a mystery gift right away, and a Pinap Berry doubles your gold for ten minutes. A ripe one waits until you eat it.', g.has_patch()],
    ['Poké Jobs', "Under Jobs, send up to three monsters of the type a job wants. They can't fight meanwhile, and bring back gold, Battle Points or an Egg. An Egg makes one family stronger for good: the egg on its row shows it. An Exp. Share (under Ascend) gives you more jobs at a time.", g.has_jobs()],
    ['Gyms And League', 'A gym is a whole team on one timer. Its badge makes your team stronger for good. With all eight you can take on the Elite Four and the Champion, who open the next region. After you ascend, every gym can be won once more, and its badge does more for its type each time: x2, x3, x4.', true],
    ['Balls', 'The 1st, 4th and 8th gym of every region and its Champion each give you a ball, once. Press the ball at the bottom and give one to a monster: it does x1.25, x1.5, x2 or x3 damage. One ball for each monster. They all come back to you when you ascend.', list([0, 1, 2, 3]).some((k) => g.balls(k) > 0)],
    ['Key Items', "Every region's Champion gives you one, and you keep it for good. It works by itself: there is nothing to switch on.", g.has_key_items()],
    ['Mega Evolution', `The Key Stone lets one monster Mega Evolve for x${g.mega_boost()} damage. Press the round M on its picture. Only the ones that can in the games have it.`, g.has_key_stone()],
    ['Roaming Legendaries', 'One comes near every hour or two. Up to three wait until you fight them. If it gets away it stays hurt, so try again later.', zone > 100 || again],
    ['Pokérus', 'A rare and friendly virus: 1 win in 21,845 gives it to a monster in your party, which then does +50% damage until you ascend. For four hours it can spread to the others in the party. Look for PKRS on the row.', zone > 100 || again],
    ['Battle Tower', 'One floor after another, under Gyms. Every floor pays Battle Points once.', g.has_tower()],
    ['Stuck?', 'Whoever stands in your way gets tired: the Big one, or the gym leaders and the Elite Four at the end of a region, loses 2% of its HP every hour, also while the game is closed. The one at your best zone stays tired when you ascend. So come back later.', true],
    ['Ascending', 'You start again at zone 1, but the Battle Points you found become yours. Spend them on held items: that always beats keeping them. Badges, shinies, key items and the Pokédex stay. A Max Repel lets you start further on.', zone > 60 || again],
  ] as [string, string, boolean][]).filter((t) => t[2]);
</script>

<h2>How It Works</h2>
<div class="scroll">{#each topics as [title, text]}<h3>{title}</h3><p>{text}</p>{/each}</div>
<div class="foot"><button onclick={() => (s.window = null)}>Close</button></div>

<style>h3 { margin: 11px 0 2px; font-size: 16.5px; font-weight: 800; color: var(--purple); } h3:first-child { margin-top: 0; } p { font-weight: 600; line-height: 1.35; }</style>
