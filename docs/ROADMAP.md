# Roadmap

Last updated: 2026-12-25. Status: **Phone version (Godot + Rust) has the core loop; porting the rest of the web version next.**

The rule for every step: if it makes the game harder to explain, leave it out.

## Done: phone version core loop

- [x] Godot 4.7 project with game rules in Rust (godot-rust), tested with `cargo test`
- [x] Fully idle combat (flat 1 DPS plus the types, no tapping), damage numbers, coins flying to the gold counter
- [x] 15 types unlocking every 10 zones, levels, x1/x10/x25/x100/Max
- [x] One shared level price that follows the total level, so spreading levels is a choice; all damage doubles every 14 total levels
- [x] 7 upgrades per type
- [x] Type effectiveness against each creature, shown on every type
- [x] 1,025 creatures in Pokédex order, one per 10 zones, Big creature with a 30-second timer
- [x] Auto advance, zone strip, step back and auto off when a Big creature wins
- [x] Saves on the phone, gold while away (24 h cap)
- [x] Placeholder creatures drawn by type and family; the owner's own pictures from `images/`
- [x] GitHub Actions: tests, Android debug APK, iOS Rust library

## Next: port the rest of the web version

- [ ] Treasure chests, and critical hits redesigned for a game without tapping
- [ ] 9 skills with cooldowns (three were about clicking and need new ideas)
- [ ] Ascension: souls from primal Big creatures and levels, +10% damage per soul; resets all levels so they can be spread differently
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
