# Handover

Read this first when picking the project up.

Last updated: 2026-12-26.

## Where things stand

- **Direction now: a web game in Godot 4.7 + Rust, hosted on GitHub Pages:** https://kkdng.github.io/Erins-First-Incremental/ . Repo: github.com/KKDNg/Erins-First-Incremental (public, owner's choice). Phone apps can still be built by hand.
- **Layout:** like Clicker Heroes (owner's reference screenshot): gold bar, tabs and the types list on the left with big LVL UP buttons and upgrade squares, a skills column in the middle (empty slots for now), and the creature on a floating island on the right with the zone strip on top. Base canvas 1280x720; upright phones switch to 720x1280 with the creature on top.
- **Name (owner's decision, 2026-12-25):** the game is called "Erin's First Incremental". It was called Erin's First Incremental before; the only places that old name remains are the lines that find saves made before the rename (`OLD_GAME_NAME` in `godot/scripts/main.gd`, `OLDKEY` in `web/src/template.html`). Godot stores saves in a folder named after the game, so changing the name again needs the same treatment. GitHub repo names cannot hold spaces or apostrophes, so the repo is `Erins-First-Incremental`; code uses `erins_first_incremental`.
- **No tapping (owner's decision, 2026-12-25):** the game is fully idle. You always have a flat 1 DPS (`BASE_DPS`), plus the types. Tap damage, tap upgrades and the tap hint are gone. Damage lands as one hit a second of your full DPS (`HIT_EVERY`; the first hit is 0.25 s after a creature appears), the owner's request: the DPS label, the number that pops up and the HP drop are always the same whole number. DPS is rounded to a whole number and HP rounded up for that reason. Do not add click or tap mechanics back; several features of the web version assume clicks and need a new design (critical hits, the Frenzy, Golden Taps and Sure Strike skills, the Fervor, Ferocity and Stillness ancients).
- **Balance target (owner's decision, 2026-12-26):** a year of perfect play from Bulbasaur to Pokémon 1,025, so Pokémon number N takes about N minutes and Gen 1 about 8 days. Not in the game yet. Details in ROADMAP; planning model in `tools/year`.
- **Numbers are whole (owner's decision):** `format_whole` in `rust/src/lib.rs` uses the smallest suffix that leaves at most 5 digits (33,840 / 146M / 10,191M). Prices round up, everything else rounds down. Type multipliers (x0.5, x0.25) keep their decimals because rounding would make them wrong.
- **Owner's local copy:** `D:\Software\Repos\Erin's First Incremental` on the owner's PC. It does not update by itself: pull it after every push (delete permission is needed for git there).
- **Creatures are the heroes (owner's decision, 2026-12-25), replacing the 15 types as heroes and the short-lived shared level price:**
  - You start with the **Trainer** (no type, 5 gold, 1 damage a level, no upgrades). A first win over a Big creature makes it join you.
  - **Evolutions replace:** if you own the creature it evolves from, it takes that hero's place and keeps its level and upgrades, with the evolution's own price and damage. Branches (Eevee): the first replaces it, later ones join as new heroes. Babies met after their evolution (Pichu after Raichu) join as new heroes.
  - **Prices like Clicker Heroes:** each hero's price grows 7% with its own level, its damage doubles every 14 of its own levels, and it has 7 upgrades. Later heroes cost more and hit harder: first level = 5 kills of gold in its zone, damage = 0.6 x cost^0.8 (`hero_cost`, `hero_damage`).
  - A hero hits with the better of its types against the creature in front of it.
  - **Type skills** fill the middle column (15 buttons). Having a hero of a type unlocks its skill: all heroes of the type hit twice as hard for 30 seconds, then it recharges (5 minutes from pressing it). Recharging continues while the game is closed.
- **Old saves** (versions 1 and 2, when types were the heroes) get their gold back once, and every Big creature already beaten joins (`upgrade_old_save` in `rules.rs`).
- **All pictures live in `images/`** (owner's request, 2026-12-25): `creatures/`, `types/`, `skills/` and `other/`. That is the only place to add or change them. The owner drops new files there and says so. `tools/sync_images.py` shrinks them into `godot/pics` and `godot/types` (not in git; both GitHub workflows run it before importing). A PNG or JPG beats an existing WebP with the same number; when tidying up, convert it to WebP and remove the old one.
- **Web font has no symbols** like arrows, stars or ticks: use plain text in labels.
- **Creature pictures:** the owner supplied 1,025 PNGs (originals in C:\Users\Kevin\Downloads\Monsters, 475x475). `images/creatures` holds them trimmed to 384px WebP (26 MB). The website does not pack them: `tools/web_pics.py` puts them beside the game with `manifest.json`, and `pics.gd` downloads each as its creature appears (plus the next one). Godot web downloads need `accept_gzip = false`. Creature names are the real Pokémon names (owner's request; ASCII-safe: "Nidoran F/M", straight apostrophes). The original made-up names are kept in `data/creatures.csv`.
- **Type icons:** the owner's icons are in `images/types/<type>.png`; they show on the skill buttons, hero rows and creature chips. Dark, Steel, Fairy and Stellar are kept for later: the owner plans to unlock those types through prestige (not decided yet). The Trainer shows a letter until `images/other/trainer.png` exists.
- **Done in the Godot version (core loop):** 15 types with levels and their 7 upgrades, type effectiveness, zones with a Big creature on a 30-second timer every 10th zone, auto advance and zone strip, gold with flying coins, damage numbers, saving to the phone, gold while away (up to 24 h), placeholder creatures drawn by type, and the owner's own pictures from `godot/pics/`.
- **Not yet ported from the web version:** skills, ancients, ascension/souls, gilds, treasure chests, mystery gifts, critical hits. See ROADMAP.
- **Builds:** pushing to main publishes the website. Android APK and iOS library build only when started by hand (docs/BUILDING.md has the web build gotchas: godot-rust pinned to 0.5.0, no wasm exceptions).
- **Web version:** [Erin's First Incremental web](https://claude.ai/artifact/7LCcv8dgCVkLmtMUUynFKg), kept in `web/` as the reference for features still to port.

## Godot + Rust layout

- `rust/src/rules.rs`: all rules, no Godot code, with `cargo test` tests. Numbers match the web version.
- `rust/src/lib.rs`: the `IncrementalGame` node Godot sees. Events (killed, hit, spawned, zone_opened, hero_joined, hero_evolved, skill_unlocked, boss_failed, doubled) are queued and read with `take_events()` each frame instead of signals, so scripts can call back into the node safely.
- `rust/src/bot.rs` and `rust/examples/bot.rs`: the bot. It plays the real rules (`rules.rs`), not a copy. Three players: **Best** (every few minutes tries every `Plan` from its 8 best positions and keeps the best results), **No skills** (the same without type skills) and **Casual** (looks every 2 minutes). Letting Best keep 40 positions instead of 8 changes its times by a few percent, so it is close to the best possible within the plans it knows; it is not a proof of perfect play. While playing it checks every step (`Watch::check`) and does a full check at every Big creature (`Watch::check_deeply`: saves survive, nothing bought makes you weaker, skills start, boost and wear off).
  - Results are in `docs/BOT_REPORT.md`; `docs/bot-last.json` holds the times to compare with. Run with `--save` after every rules change and commit both.
  - It runs on every push (job "Tests and the bot" in `pages.yml`), and a problem stops the website from being updated. The report shows on the run's summary page.
  - **Adding a feature:** if gold buys it, add it to `Buy` and `offers`; if it is a choice of when, add it to `Plan`; if it has a rule that must always hold, add it to `Watch::check`. The bot tests the rules only. How the screen looks is tested by `godot/tests/screenshots.gd`.
  - What it found on 2026-12-26: no problems; zones 20 to 90 take the best player only 1 to 2 minutes per 10 zones, zone 130 takes 2 hours and zone 150 nearly 8.
- `godot/scripts/main.gd`: builds the whole screen in code (portrait, 720x1280 canvas, stretches to any phone). `creature.gd` draws placeholders; `pics.gd` finds the owner's pictures.
- `godot/tests/screenshots.gd`: plays briefly and saves screenshots (`xvfb-run` on Linux).
- Saves: `user://save.json` = {"game": Rust JSON, "saved_at": unix time}. The Rust loader accepts Godot-style floats for whole numbers.
- Numbers are f64, so they overflow around zone 4,900, same as the web version. Fine for now.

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
