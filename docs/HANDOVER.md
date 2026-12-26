# Handover

Read this first when picking the project up.

Last updated: 2026-12-26.

## Where things stand

- **Direction now: a web game in Godot 4.7 + Rust, hosted on GitHub Pages:** https://kkdng.github.io/Erins-First-Incremental/ . Repo: github.com/KKDNg/Erins-First-Incremental (public, owner's choice). Phone apps can still be built by hand.
- **Layout:** like Clicker Heroes (owner's reference screenshot): gold bar on top left, then four tabs, Monsters, Gyms, Shiny and Ascend; the type skills column in the middle; the creature on a floating island on the right with the zone strip on top. Base canvas 1280x720; upright phones switch to 720x1280 with the creature on top.
- **Name (owner's decision, 2026-12-25):** the game is called "Erin's First Incremental". It was called Erin's First Incremental before; the only places that old name remains are the lines that find saves made before the rename (`OLD_GAME_NAME` in `godot/scripts/main.gd`, `OLDKEY` in `web/src/template.html`). Godot stores saves in a folder named after the game, so changing the name again needs the same treatment. GitHub repo names cannot hold spaces or apostrophes, so the repo is `Erins-First-Incremental`; code uses `erins_first_incremental`.
- **No tapping (owner's decision, 2025-12-25):** the game is fully idle. You always have a flat 1 DPS (`BASE_DPS`), plus the monsters. Do not add click or tap mechanics back.
- **Damage is a straight line (owner's decision, 2026-12-26):** HP falls by your DPS every second without steps, and no damage numbers fly off the creature. (Before that it was one hit a second.) `Game::step` gives the same result however the time is cut up: `next_moment` says when the next thing happens, and until then everything is a straight line. DPS is a whole number, max HP too; the HP left is rounded up on screen. A creature stays on screen for at least 0.25 s (`APPEAR`) and its defeat takes 0.35 s (`DEATH_TIME`), but damage done in that time goes to the next one, so nothing is ever lost.
- **Critical hits (owner agreed, 2026-12-26):** once a second every creature on the team rolls, with base Speed / 512 as the chance (the rule of the first games: Pikachu 18%, Slowpoke 3%). If it wins, it does double damage for that second. Its row lights up; the chance is on every monster row. The DPS shown is without critical hits.
- **Balance target (owner's decisions, 2026-12-26):** a year of perfect play from Bulbasaur to the last Champion, **quick at the start and slower and slower towards the end**. The curve is `target` in `rust/examples/tune.rs`: nearly the third power, so Pokémon number N takes about 0.09 x N x N seconds. Champions fall on about day 1, 6, 20, 41, 93, 127, 180, 251 and 364, with 7 ascensions on the way. `data/balance.json` holds the HP growth per stretch, gym HP and league HP. `cargo run --release --example tune` (about 2 minutes) finds them again; **do this once at the end, not after every change (owner's decision, 2026-12-26)**, unless a change breaks the pace completely. It happened three times that day: with overkill without a limit, with the party, legendaries and new shiny rules, and with ascension and the Trainer's upgrades (each x2 for the whole team shortens the year a lot; without a retune it was 8 days). **After Big creatures began to carry points it was not tuned again: perfect play now takes about 198 days, with the same quick start and slow end.** If a run gets stuck or numbers pass 1e300, lower what multiplies the whole team first; changing `DAMAGE_POWER` hardly helps. After tuning, rebuild (the file is compiled in), then `--example year` to look at the pace and `--example bot -- --save`. Saves note the price level of a zone (`hp_note`), and loading one after a retune changes its gold by the same factor, so retuning does not spoil anyone's progress.
- **Ascension and held items (owner's design, 2026-12-26):** held items are this game's ancients.
  - Two pools of Battle Points (BP): the ones **owned**, and the ones **waiting**, which become yours when you ascend. Only owned points can be spent or raise damage. You can ascend as soon as 1 is waiting, which is after beating zone 100. Waiting points = (zones beaten / 100) ^ 1.5, rounded down.
  - **Big creatures can carry more (owner's idea, 2026-12-26):** from zone 100 on, each one beaten for the first time since the last ascension has a 10% chance (`BP_CHANCE`) to carry as many points as the next 25 zones would add, at least 1. They wait like the others (`Game::bp_found`). Only first wins count, or farming one spot would pay without end.
  - Ascending starts again at zone 1 with only the Trainer. Badges, shinies, held items and points stay (keeping badges is Claude's choice, so nobody has to beat every gym again). Leagues already won stay open.
  - Every unspent point gives +5% damage. **Spending must always be better than holding (owner's rule):** the Life Orb costs 1 point a level and adds 10% to the same sum, so it always beats an unspent point. A test checks that.
  - Items: Life Orb (damage), Amulet Coin (+10% gold), Scope Lens (+10% critical damage), a Plate (+20% damage for one type, free to change, named after the type), Focus Band (+1 second for Big ones and trainers, up to 30), Power Herb (skills recharge 10 s faster, up to 20), Shiny Charm (+25% shiny chance, up to 20), and the owner's own ideas: Expert Belt (Big ones and trainers have 2% less HP, up to 25), Lucky Egg (all gold prices 2% lower, up to 25), Luck Incense (1% chance of 10 times the gold, up to 25) Quick Claw (one win fewer needed per zone, up to 8), Destiny Knot (chance of carried points x1.1 a level) and Macho Brace (carried points x1.1 a level), both multiplied and up to 25. The Coin, Lens and Plate cost 1, 2, 3... points; the ones with a last level start at 5 and grow by half.
  - Pictures for them are optional: `images/items/Life Orb.png` and so on.
- **No auto levelling:** the owner said no (2026-12-26).
- **Gold (owner's rule, 2026-12-26):** the highest normal zone always pays the most per hour, whatever the team and types. So creatures your team is weak against pay more and easy ones less, in proportion to the time they take (`matchup_gold`), every zone pays 0.2% more for the same HP (`ZONE_GOLD`), and Big creatures pay a little less than the zone before them. Monster prices follow the 0.2% too. A test plays this out with lopsided teams.
- **Numbers (owner's decisions):** whole numbers with commas up to 99,999, then scientific notation with three digits, like 1.46e8 (`format_whole` in `rust/src/lib.rs`). Prices round up, everything else rounds down. Type multipliers (x0.5, x0.25) keep their decimals because rounding would make them wrong.
- **Wording (owner's decisions, 2026-12-26):** Say "monster", never "hero" (the code still calls a team member `Hero` and the one you fight `Monster`; players never see that). Capitalise Every Word in phrases (labels, buttons, headings); full sentences stay normal. No zone number in the place or creature name, because the strip shows it. New monsters are added at the bottom of the list, the Trainer stays on top. Monster rows show only their DPS against the current creature, not "Super Effective" and so on.
- **Owner's local copy:** `D:\Software\Repos\Erin's First Incremental` on the owner's PC. It does not update by itself: pull it after every push (delete permission is needed for git there).
- **Creatures join your team (owner's decision, 2026-12-25):**
  - You start with the **Trainer** (no type, 5 gold, no moves). Each level does 1 damage and gives the whole team +1% (owner's request, 2026-12-26). The levels add up. It also has its own upgrades (owner's request, 2026-12-26): one at level 0 and one more every 1,000 levels, each doubling the whole team's damage (`TRAINER_BOOST`), without an end. A first win over a Big creature makes it join you.
  - **Evolutions replace:** if you own the creature it evolves from, it takes that monster's place and keeps its level **and price** (`Hero::joined_as`). Giving it the new creature's price and base damage broke the balance (Golbat at level 900 to Crobat). **It knows everything its earlier forms could have learned, bought or not (owner's decision, 2026-12-26)**, so there is no reason to put off evolving (`Creature::inherited`, never saved). It still has its own full list to learn on top. Branches (Eevee): the first replaces it, later ones join as new monsters, and know Eevee's moves too, from their first level on. Babies met after their evolution join as new monsters.
  - **Prices like Clicker Heroes:** each monster's price grows 7% with its own level and its damage doubles every 14 of its own levels. First level = 5 kills of gold in its zone; damage per level = 0.6 x cost^0.75 x base stat / 84. The 0.75 (`DAMAGE_POWER`) decides how big all numbers get: at 0.8 they passed the f64 limit before the end of the year.
  - **Base stats (owner's idea):** the higher of Attack and Special Attack.
  - **Moves (owner's idea):** bought at 10 times their level in the games, using the list from the generation the creature first appeared in. An attack adds its power in percent to that monster's damage, any other move gives the whole team +2%, and Pay Day, Make It Rain and Happy Hour give +25% gold. Stone evolutions use their earlier form's list. The 24 creatures that never learn anything by level (Caterpie, Metapod, Abra, Ditto...) get their starting moves at level 10. **Saves store moves by position in `data/moves.json`: never reorder that list** (`make_data.py` keeps the order and adds new ones at the end).
  - A monster hits with the better of its types against the creature in front of it.
  - **Type skills** fill the middle column. Having a monster of a type unlocks its skill: all monsters of the type hit twice as hard for 30 seconds, then it recharges (5 minutes from pressing it). Recharging continues while the game is closed.
  - **Upgrades are pictures (owner's decision, 2026-12-26):** every monster row shows all its moves as small pictures to click; the name only shows on mouse-over (on a phone, press one you can't buy yet). A sword is its own damage, three people the whole team, a coin gold, and arrows everything from its earlier forms. Grey needs a level, faded needs gold, a gold edge can be bought, a green tick is learned. There is no Moves page any more. One control draws a whole row (`upgrades.gd`).
- **Regions, gyms and leagues (owner's idea, 2026-12-26):** each generation is a region.
  - 8 gyms and the league split a region into 9 equal parts (Kanto: zones 170, 340, 500, 670, 840, 1010, 1170, 1340, league after 1510). A gym opens when its zone is reached; it can be skipped for now and retried freely.
  - A gym is the leader's whole real team on one 60-second timer. Every creature pays gold. The badge doubles its type and gives everyone +25%.
  - The region's last Big creature joins you, but the next zone only opens after the league, which needs all 8 badges: 4 Elite Four members and the Champion, 90 seconds each, one after another. Losing starts again from the first member, but ribbons already won stay (each like a badge). Each team has much more HP than the one before (`LEAGUE_STEPS`), so each is a wall. The Champion's trophy doubles everyone.
  - Alola uses its trial captains and kahunas as gyms, and Galar its Champion Cup as Elite Four, because the games have no others.
  - Teams, badges and places are in `tools/data/leagues.txt`; `tools/data/make_data.py` turns that and the PokeAPI CSV files into `data/*.json`.
- **Overkill (owner's idea, no limit since 2026-12-26):** damage left after a kill goes on to the next creatures of the same zone, however many that is. It stays inside the zone. It works on Big creatures that were beaten before, but not on a first win over one, and not in trainer battles.
- **Shinies (owner's ideas, 2026-12-26):** **only the Big version of a family's final evolution can be shiny**, 1 time in 4,096 (`SHINY_ODDS`), also while the game is closed. **Every overkilled one has its own roll, without a limit** (owner's decision), so a zone far below you gives up its shiny at once. **Each family can be found once per ascension** (`Game::found`), and again after the next one.
  - Shinies are the treasure chests: each pays ten minutes of the best zone's gold (`SHINY_TREASURE`).
  - The whole family turns shiny for good, with +100% damage for every time it was found (x2, x3, x4...). The whole team gets +2% for every family that is shiny at all, once.
  - It has no time limit, so it cannot get away. It stops overkill and shows itself for 2 seconds before anything hits it, so nobody misses one. The Shiny tab lists each family by its first final evolution, in the region where that lives (Zubat's family is under Johto, because of Crobat); pressing it goes to its Big zone and stops Auto (`Game::hunt`). The Best Zone button goes back.
- **Party of 6 (owner's choice, 2026-12-26):** press **+ Party** on a monster's row (or its picture) to put it in the party: x3 damage (`PARTY_BOOST`). Press In Party, or its slot at the top, to take it out. The button was added because the owner could not tell how to pick them. Change it any time except during a trainer battle, so it pays to pick the right types first. It is empty again after ascending. The owner wants more mechanics like this, to make the game more complex and interactive; weather, expeditions and roaming legendaries were offered and not picked.
- **Walls and power spikes (owner's wish, 2026-12-26; keep it in mind when balancing):** legendaries (`legendary` in `data/dex.json`, 94 of them) are both. Their Big version has 2.5 times the HP of others (`LEGENDARY_HP`), and once they join they do 5 times the damage (`LEGENDARY_DAMAGE`). Leagues, gyms and evolutions are the other walls and spikes.
- **The game goes on while closed (owner's request, 2026-12-26):** closed, in a hidden tab or on a sleeping phone, it plays exactly as if it were open, without a time limit: zones are won, creatures join, shinies turn up. The main script compares real time between frames; a gap over 5 seconds counts as time away. `Game::come_back` really plays the time, until the team gets stuck at a Big creature it can't beat (at least the first hour), and works out the rest in one go. What needs the player (levels, moves, gyms) still does.
- **Crowns (owner's request, 2026-12-26):** `data/crowns.json` says where the top of the head is in every creature's picture: percent across, percent down, and half the crown's width. Claude placed all 1,025 by eye. The shiny pictures have the same poses, so they share it. If the owner replaces a picture with a different pose, change its three numbers.
- **Types by generation (owner's request):** creatures have the types of the generation they first appeared in. Dark and Steel appear with Johto, Fairy with Kalos. **Stellar** has no creatures: it is a 19th skill that boosts everyone, unlocked by reaching Paldea.
- **Old saves** (before version 4) keep their zone and every creature already beaten. Levels start again with a fair amount of gold for that zone (`from_old_save` in `rules.rs`), because prices and health changed too much to keep them.
- **All pictures live in `images/`** (owner's request, 2026-12-25): `creatures/`, `shiny/`, `types/`, `badges/`, `trainers/`, `items/`, `skills/` and `other/`. That is the only place to add or change them. The owner drops new files there and says so. `tools/sync_images.py` shrinks them into the `godot` folder (not in git; both GitHub workflows run it before importing). Badges and trainers are optional: without a picture the game draws a medal (`badge.gd`) and shows no trainer. The owner supplied all gym leaders and badges (2026-12-26; originals in C:\Users\Kevin\Downloads\Gym Leaders). Still missing: the Elite Four, the Champions and everyone in Alola; `images/NAMES.md` lists every name and marks the missing ones. Badges that several regions have start with the region (`Paldea Bug Badge.png`). Some extra leaders (Cheren, Roxie, Marlon, Iris, Juan...) are there but not used by the game. A trainer shows on the gym card, large before the battle, and at the side during it. A PNG or JPG beats an existing WebP with the same number; when tidying up, convert it to WebP and remove the old one.
- **Web font has no symbols** like arrows, stars or ticks: use plain text in labels.
- **Creature pictures:** the owner supplied 1,025 PNGs (originals in C:\Users\Kevin\Downloads\Monsters, 475x475). `images/creatures` holds them trimmed to 384px WebP (26 MB), and `images/shiny` the same for the shiny ones (originals in C:\Users\Kevin\Downloads\Monsters Shiny, which also has a "Pixel Sprites" folder that is not used). The website does not pack them: `tools/web_pics.py` puts both beside the game, each with a `manifest.json`, and `pics.gd` downloads each as its creature appears (plus the next one). Godot web downloads need `accept_gzip = false`. Creature names are the real Pokémon names (owner's request; ASCII-safe: "Nidoran F/M", straight apostrophes). The original made-up names are kept in `data/creatures.csv`.
- **Type icons:** the owner's icons are in `images/types/<type>.png`; they show on the skill buttons, monster rows, badges and creature chips. The Trainer shows a letter until `images/other/trainer.png` exists.
- **Done in the Godot version:** everything above, plus zones with a Big creature on a 30-second timer every 10th zone, auto advance and zone strip, gold with flying coins, saving, and a game that goes on while closed.
- **Not yet ported from the web version:** mystery gifts. See ROADMAP. Gilds will not come: shinies replace them (owner's decision, 2026-12-26).
- **Builds:** pushing to main publishes the website. Android APK and iOS library build only when started by hand (docs/BUILDING.md has the web build gotchas: godot-rust pinned to 0.5.0, no wasm exceptions).
- **Web version:** [Erin's First Incremental web](https://claude.ai/artifact/7LCcv8dgCVkLmtMUUynFKg), kept in `web/` as the reference for features still to port.

## Godot + Rust layout

- `rust/src/rules.rs`: all rules, no Godot code, with `cargo test` tests. `Data` holds the lists and the HP curve, `Game` the player's progress and any battle going on.
- `rust/src/lib.rs`: the `IncrementalGame` node Godot sees. Events (killed, critical, spawned, zone_opened, monster_joined, gym_opened, battle_won and so on) are queued and read with `take_events()` each frame instead of signals, so scripts can call back into the node safely.
- `rust/src/bot.rs` and `rust/examples/bot.rs`: the bot. It plays the real rules (`rules.rs`), not a copy. **Year** (`play_year`) plays the whole journey in seconds by skipping ahead while farming. It counts a shiny as found after 4,096 kills and hunts one on purpose when that beats farming gold. **Best** plays every hit up to zone 700, trying every `Plan` every few minutes from its 4 best positions. **No skills** and **Casual** (looks every 30 minutes) show the difference those make. Best and Year agree within a few percent at zone 500; it is not a proof of perfect play. `forecast` works out exactly whether a trainer battle would be won.
  - While playing it checks every step (`Watch::check`) and does a full check at every Big creature (`Watch::check_deeply`: saves survive, nothing bought makes you weaker, skills start, boost and wear off, no badge or region comes too early).
  - Results are in `docs/BOT_REPORT.md`; `docs/bot-last.json` holds the times to compare with. Run with `--save` after every rules change and commit both.
  - It runs on every push (job "Tests and the bot" in `pages.yml`), and a problem stops the website from being updated. The report shows on the run's summary page.
  - **Adding a feature:** if gold buys it, add it to `Buy` and `offers`; if it is a choice of when, add it to `Plan`; if it has a rule that must always hold, add it to `Watch::check`. No need to tune until the final balance pass. The bot tests the rules only. How the screen looks is tested by `godot/tests/screenshots.gd`.
- `godot/scripts/main.gd`: builds the whole screen in code: the Monsters, Gyms, Shiny and Ascend pages, the skills and the stage. `creature.gd` draws placeholders, `badge.gd` badges; `pics.gd` finds the owner's pictures. Only rows in view are refreshed, because there can be hundreds of monsters.
- `godot/tests/screenshots.gd`: plays through monsters, moves, a gym, the league, the next region and an old save, prints FAILED for anything wrong, and saves screenshots (`xvfb-run` on Linux; run it at 1280x720 and 720x1280).
- Saves: `user://save.json` = {"game": Rust JSON, "saved_at": unix time}. The Rust loader accepts Godot-style floats for whole numbers.
- Numbers are f64, up to about 1e308. The year ends with about 1e266 DPS and 1e280 gold, so there is little room left for more boosts without lowering others.

## The first web version

Everything from here on describes the older single-file web game in `web/`. It is kept only as a reference for ideas that may still be brought over, like mystery gifts. Its rules are not the current ones.

## The game

It plays like Clicker Heroes: the owner asked for a full clone of its gameplay, with animation. Mechanics follow that game; names, characters, art and text are original.

- **Zones and creatures:** each creature owns 10 zones; zones 1 to 9 are 10 of it each, zone 10 is its Big version on a 30-second timer. There are 1,025 creatures in Pokédex order with the matching Pokédex types (so zones run to 10,250), then they repeat as "Elder" versions. Names and drawings are original and generated (the owner chose original names, since official art isn't used): families share a look, later stages are bigger. Steel, Dark and Fairy are not in the game, so those types became Rock, Ghost and Psychic (198 type slots). Scenery follows the creature's main type.
- **Monster health:** zones 1 to 140: 10 x (zone - 1 + 1.55^(zone - 1)); after 140: x1.145 per zone. Bosses x10. Plain JavaScript numbers overflow around zone 4,900; a big-number library is needed before players get that far.
- **Gold:** health / 10, at least 1. Coins drop, bounce, and fly to the counter by themselves or when touched. Treasure chests (1%) pay 10x.
- **Auto advance:** on by default. Failing a boss with it on sends you back one zone and turns it off.
- **Types (the "heroes"):** 15, in this unlock order: Normal, Fire, Water, Electric, Grass, Ice, Fighting, Poison, Ground, Flying, Psychic, Bug, Rock, Ghost, Dragon. Normal is open from the start; each next one unlocks after another 10 zones (Fire after zone 10, Dragon after 140). Every type costs and hits the same: 5 gold base, x1.07 per level, 1 damage per level, damage doubles every 14 levels.
- **Type effectiveness:** each creature has one or two of the 15 types. A type's passive damage is multiplied by the real type chart against them (2, 0.5, or 0 which counts as 0.25; dual types multiply). The panel tags each type "super effective", "not very effective" or "barely works" against the current monster.
- **Clicks:** 1 + total type levels, x click upgrades, plus a share of DPS from Normal's level-100 upgrade. Clicks are not typed.
- **Upgrades:** 7 per type at levels 10 to 150, priced at 10 to 30 times that level's price: mostly x2 or x4 to that type, plus all-types damage, gold, critical chance and click damage. The first 9 types each unlock one skill at level 50.
- **Skills (9):** Frenzy, Surge, Sure Strike, Prospector, Golden Taps, Oath, Overcharge, Amplify, Rewind. Keys 1 to 9.
- **Gifts:** a mystery gift appears every 3 to 6 minutes: gold, double damage for 60 seconds, or a skill reset.
- **Gilds:** first clears of zone 100, 110, 120 and so on give a random levelled type +50% damage, kept for good.
- **Ascension:** souls come from primal bosses (zone 100 and up: 25%, always on 100, 200...) and 1 per 2,000 type levels. Each unspent soul is +10% damage. 12 ancients to spend souls on, including Affinity: +50% damage per level for one type the player picks.
- **Away:** gold for up to 24 hours. Saves every 10 seconds in the browser; save codes in Options.
- **Testing:** Options has a game speed slider and cheats.

A test bot (10 clicks a second, always levelling the best type for the current monster, all skills) reached zone 50 in 4 minutes, 100 in 15 (with bosses every 10 zones; 14 with every 5), then hit a wall: zone 125 took 2.2 hours. Doubling every 12 levels removed all walls; every 15 stalled at zone 100. No person has playtested it yet.

**Keep it simple** stays the rule for anything the owner has not asked for.

## Files

| File | What it is |
| --- | --- |
| [Erin's First Incremental](https://claude.ai/artifact/7LCcv8dgCVkLmtMUUynFKg) | The game: one HTML page, no libraries. Read the artifact for the source |
| [Brainstorm doc](https://claude.ai/artifact/SQW2rKVnepgD5PdKvKtHgD) | Earlier ideas, mostly replaced by the clone |
| [Erin's First Incremental game data](https://claude.ai/artifact/Akvsm3kgqujyBGkieRDoUS) | Sheet of every game number and list: Rules, Creatures (1,025: zones, name, types, stage), Types, Type chart, Upgrades, Skills, Ancients, Zone preview. Appearance columns and biomes were removed because they confused the owner. Yellow cells are for the owner to edit; when asked to "update the game from the sheet", read it and copy the values into the game's lists |
| `ROADMAP.md` | What is done and what comes next |
| `encounter-order.csv` | Study data: all 1,025 Pokémon in Pokédex order with their rounds |

## What the owner wants

- A Clicker Heroes clone, complete with animation, as the base to modify step by step
- Easy to play, good user experience, a bit of RNG, playable on mobile, simple mechanics with tons of depth, a social flex element
- Bosses every 10 zones; each block of 10 zones is the next Pokédex entry, through all 1,025 (kept as original creatures in the same slots and types)
- The heroes to be the 15 Pokémon-style types, unlocking every 10 zones, all with the same cost and damage; the player levels whichever type is effective. Later, an ancient to amplify a chosen type (added as Affinity)
- A handover file and a roadmap file, kept up to date

## Image pack (player's own pictures)

Options has "Your own pictures": the player picks a folder or files from their device. The first number in each file name (1 to 1025) is the Pokédex slot, so 1.png, 001.png and 25-name.png all work. If two files share a number, a plain-number name wins. Pictures are stored in the browser's IndexedDB (database erins-first-incremental-pics, store pics, key = number) and are not in the save code. Missing numbers fall back to the drawn creature. Small images (160px wide or less) are scaled up with pixelated rendering. Claude does not supply or download official art; the player brings their own.

## Where the art and names come from

Erin's First Incremental copies how Clicker Heroes plays, not its content. The name, layout art, skills, ancients and text are its own. The creature names, creature pictures and type icons are Pokémon ones the owner supplied or asked for. 

## For whoever edits the game

- Types (TY), the type chart (CHART), creature types (MT), upgrades, skills, ancients and biomes are lists near the top of the script. BASE_COST, BASE_DMG, DOUBLE and UNLOCK set the type numbers; GD sets gold.
- Saves are under `erins-first-incremental.save.3` (older ones under `erins-first-incremental.save.3` are still read). Keep that key and the type order, or old saves break.
- `window.__t` exposes the game for automated tests; `__t.fast(true)` turns visuals off for simulation.
- Numbers are plain JavaScript numbers and overflow past about zone 4,900.

## Open decisions

1. The game's name, and a name for the tokens
2. Whether the type unlock order, costs and doubling speed feel right
3. Whether to bring back types or Pokédex-style creature order on top of the clone
4. Whether the wall around zone 30 feels right
