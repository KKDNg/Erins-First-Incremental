# Roadmap

Last updated: 2026-12-26. Status: **The core loop is live. Next: the Gen 1 journey (gyms, badges, moves, Elite Four), being designed with the owner.**

The rule for every step: if it makes the game harder to explain, leave it out.

## Done: phone version core loop

- [x] Godot 4.7 project with game rules in Rust (godot-rust), tested with `cargo test`
- [x] Fully idle combat (flat 1 DPS plus the types, no tapping), damage numbers, coins flying to the gold counter
- [x] Creatures as heroes: beat a Big creature and it joins; evolutions replace it and keep its level
- [x] A Trainer to start with; each hero has its own price, 7 upgrades and x1/x10/x25/x100/Max buying
- [x] 15 type skills: double damage for heroes of a type for 30 seconds, then recharge
- [x] Type effectiveness against each creature, shown on every hero
- [x] 1,025 creatures in Pokédex order, one per 10 zones, Big creature with a 30-second timer
- [x] Auto advance, zone strip, step back and auto off when a Big creature wins
- [x] Saves on the phone, gold while away (24 h cap)
- [x] Placeholder creatures drawn by type and family; the owner's own pictures from `images/`
- [x] A bot that plays the game well and checks the rules on every push; a problem stops the website update
- [x] GitHub Actions: tests, Android debug APK, iOS Rust library

## Next: the Gen 1 journey (owner's idea, 2026-12-26; not built yet)

The owner's order: battle Pokémon and win gym badges at an even rate until the end of the generation (Mew, zone 1,510), then the Elite Four and the Champion.

**Decided by the owner**
- [ ] A button that opens Gym Battles. Winning earns a badge that boosts damage (Boulder Badge: Rock)
- [ ] A Pokémon's damage depends on its base stats as well as its level
- [ ] Elite Four: fight the member's whole real team, one after another, on a single timer; each defeat pays gold. It is a big grind wall
- [ ] More mechanics will come from the owner later

**Balance target (owner's decision, 2026-12-26): from Bulbasaur to the very end takes a year of perfect play**
- Read as all 1,025 Pokémon (zone 10,250). Gyms, Elite Fours and every later boost fit inside that year
- Rule of thumb: Pokémon number N should take the best player about N minutes. 1 + 2 + ... + 1,025 minutes = 365 days
- Generations end on about day 8, 22, 52, 85, 146, 181, 228, 285 and 365. In Gen 1 the gyms open after about 3 hours, 12 hours, 1.1, 2, 3.1, 4.4, 6.1 and 8 days
- The dial is one HP growth number per generation. Whatever is added later (badges, ascension, ancients, chests, critical hits) makes players faster, so retune HP afterwards to keep the year
- Planning model: `tools/year`. It hits the year with about x1.22 HP per zone up to Pokémon 18, x1.03 for the rest of Gen 1, then x1.01 to x1.12 depending on the generation. HP ends near 10^215, inside the 10^308 limit, so big-number support is not needed for this plan
- **Evolving must not raise the hero's price or base damage.** With the live rule (keeps its level, takes the new Pokémon's price and damage) a Golbat at level 900 becoming Crobat 127 Pokémon later makes the player absurdly strong, then the next wall lasts for years. Instead: keep level and price, and hit harder through better base stats and new moves
- Still uneven in the model: type matchups make single Pokémon take from minutes to days. Smooth this with the real bot
- Less than perfect play, by the model: Gen 1 takes 10 days when looking every 2 hours, 16 when looking 3 times a day, 30 once a day (8 when perfect). To the end of Gen 5: 156, 189 and 267 days (146 when perfect). Later generations are not reliable in the model yet
- The real bot is too slow for a year of play. It needs a mode that skips ahead while farming

**Being discussed** (Claude's proposals)
- Upgrades become real moves, bought at the Red/Blue learn level x10 (Charizard: Ember 90, Leer 150, Rage 240, Slash 360, Flamethrower 460, Fire Spin 550). Attacks multiply that Pokémon's damage by 1 + power/50; other moves give the whole team +5% (+10% overflows the number limit within the year). Learned moves stay after evolving. Stone evolutions learn their earlier form's list. Caterpie, Metapod, Weedle, Kakuna, Abra and Ditto learn nothing
- Base stat used: the higher of Attack and Special Attack, divided by the Gen 1 average of 84 (Magikarp x0.18, Gyarados x1.49, Mewtwo x1.83)
- Gyms open after Pokémon 18, 38, 57, 76, 94, 113, 132 and 151, in the real order. Optional until the Elite Four, which needs all 8 badges
- Each badge: x2 for its type and +25% for everyone. The +25% matters because the first Rock Pokémon (Geodude) joins at zone 740, long after Brock
- Elite Four wins do the same for Ice, Fighting, Ghost and Dragon. The Champion boosts every type, which covers Normal, Flying and Bug
- Beating the Champion opens the next generation and its new types (Dark and Steel with Gen 2)

**Open questions for the owner:** whether losing to the Elite Four sends you back to the first member; what non-attack moves do; go-ahead to build

**Measured with the bot in a scratch copy** (base stats and moves x10 in, no gyms or badges yet)
- With the live rules a sensible player is still at zone 250 after 30 days of nonstop play, so zone HP must grow more slowly for the journey to be possible
- Moves x10 alone turn zones 20 to 90 from 1 to 2 minutes per 10 zones into a real climb
- HP growth of 1.55 to zone 20, then per zone: 1.06 reaches Mew in 12 hours, 1.065 in 22 hours, 1.07 in 3 days (5 days when looking every 2 hours), 1.075 in 25 days. Retune once badges are in

## After that: port the rest of the web version

- [ ] Treasure chests, and critical hits redesigned for a game without tapping
- [ ] Ascension: souls from primal Big creatures and levels, +10% damage per soul; resets heroes and levels
- [ ] Ancients, including Affinity (boost one chosen type)
- [ ] Gilds and mystery gifts
- [ ] Options screen: damage numbers, screen shake, sound, delete save

## Then: feel like a phone game

- [ ] Sounds and haptics on kill and level up
- [ ] App icon and splash screen
- [ ] Handle notches and very tall or short screens (test on real phones)
- [ ] Bigger numbers past zone 4,900 (switch from f64 to a big-number type)
- [ ] Release signing for Android; iPhone via Xcode

## Later ideas

- [ ] Port the game data spreadsheet so creatures and rules can be edited without code
- [ ] Achievements and a stats screen
- [ ] Add Steel, Dark and Fairy as types 16 to 18, if wanted
- [ ] Try it: keep 1 of 3 random perks after each restart
- [ ] A share picture of your progress
- [ ] A daily challenge that is the same for everyone

## Left out on purpose

Anything the owner has not asked for. Clans, mercenaries, relics and the second prestige layer from Clicker Heroes are not in.
