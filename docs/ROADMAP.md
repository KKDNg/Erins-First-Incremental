# Roadmap

Last updated: 2026-12-26. Status: **The whole journey is in: nine regions, gyms, leagues and moves. Next: one of the features below.**

The rule for every step: if it makes the game harder to explain, leave it out.

## Done: phone version core loop

- [x] Godot 4.7 project with game rules in Rust (godot-rust), tested with `cargo test`
- [x] Fully idle combat (flat 1 DPS plus the heroes, no tapping), coins flying to the gold counter
- [x] Creatures as heroes: beat a Big creature and it joins; evolutions replace it and keep its level
- [x] A Trainer to start with; each hero has its own price and x1/x10/x25/x100/Max buying
- [x] 15 type skills: double damage for heroes of a type for 30 seconds, then recharge
- [x] Type effectiveness against each creature, shown on every hero
- [x] 1,025 creatures in Pokédex order, one per 10 zones, Big creature with a 30-second timer
- [x] Auto advance, zone strip, step back and auto off when a Big creature wins
- [x] Saves on the phone
- [x] Placeholder creatures drawn by type and family; the owner's own pictures from `images/`
- [x] A bot that plays the game well and checks the rules on every push; a problem stops the website update
- [x] GitHub Actions: tests, Android debug APK, iOS Rust library

## Done: the journey (2026-12-26)

- [x] Damage from base stats
- [x] Trainer levels boost the whole team
- [x] 673 real moves as upgrades, at 10 times their real level
- [x] Evolving keeps the price, so late evolutions do not break the balance
- [x] 9 regions with 8 gyms each, whole teams on one timer, and badges you can look at under the Gyms tab
- [x] Elite Four and Champion at the end of every region; the next region opens after the Champion
- [x] New types with their generation: Dark and Steel, Fairy, and a Stellar skill
- [x] A year of perfect play from start to finish, tuned and tested by the bot
- [x] Shinies: Big final evolutions are shiny 1 time in 4,096, a whole family turns shiny, a Shiny tab to collect and hunt them
- [x] Overkill without a limit, and gold that is always best in the highest zone
- [x] Every creature has moves
- [x] The game goes on while it is closed, just as if it were open
- [x] Critical hits by base Speed: double damage for a second
- [x] Damage as a straight line, no damage numbers
- [x] Upgrades as pictures on the hero rows, names on mouse-over
- [x] Evolutions know everything their earlier forms could learn
- [x] Crowns on the heads of all 1,025 Big creatures
- [x] Scientific notation, Capitalised Phrases, newest hero at the bottom, no zone number in names

## Next (owner: "the things you are reminding me of, unless you come up with cooler ideas")

Ideas from Claude, none decided:

- [ ] **Roaming legendaries** instead of treasure chests: now and then one appears for a few seconds and pays a lot if you beat it in time
- [ ] **Held items** instead of ancients: spend prestige tokens on Leftovers, Choice Band, Amulet Coin and so on, one idea per item
- [ ] **New Game+** as ascension: go back to Kanto and keep something. Must fit inside the year, or start after it

## Still to come from the web version

- [ ] Treasure chests
- [ ] Ascension: souls from primal Big creatures and levels, +10% damage per soul; resets heroes and levels
- [ ] Ancients, including Affinity (boost one chosen type)
- [ ] Mystery gifts (and gilds, if shinies do not replace them)
- [ ] Options screen: sound, delete save

## Then: feel like a phone game

- [ ] Sounds and haptics on kill and level up
- [ ] App icon and splash screen
- [ ] Handle notches and very tall or short screens (test on real phones)
- [ ] Release signing for Android; iPhone via Xcode

## Later ideas

- [ ] Port the game data spreadsheet so creatures and rules can be edited without code
- [ ] Achievements and a stats screen
- [ ] Try it: keep 1 of 3 random perks after each restart
- [ ] A share picture of your progress
- [ ] A daily challenge that is the same for everyone

## Left out on purpose

Anything the owner has not asked for. Auto levelling (the owner said no, 2026-12-26). Clans, mercenaries, relics and the second prestige layer from Clicker Heroes are not in.
