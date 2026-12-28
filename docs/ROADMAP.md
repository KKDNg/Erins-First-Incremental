# Roadmap

Last updated: 2026-12-28. Status: **The whole journey is in: nine regions, gyms, leagues and moves. So are weather, abilities, Mega Evolution and the rest of the evening of 2026-12-26. The new iPhone app is ready to try. Next: playing it, and changing what is not fun.**

The rule for every step: if it makes the game harder to explain, leave it out.

## Done: phone version core loop

- [x] Godot 4.7 project with game rules in Rust (godot-rust), tested with `cargo test`
- [x] Fully idle combat (flat 1 DPS plus the monsters, no tapping), coins flying to the gold counter
- [x] Creatures as monsters: beat a Big creature and it joins; evolutions replace it and keep its level
- [x] A Trainer to start with; each monster has its own price and x1/x10/x25/x100/Max buying
- [x] Type effectiveness against each creature, shown on every monster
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
- [x] New types with their generation: Dark and Steel, and Fairy
- [x] A year of perfect play from start to finish, tuned and tested by the bot
- [x] Shinies: Big final evolutions are shiny 1 time in 4,096, a whole family turns shiny, a Shiny tab to collect and hunt them
- [x] Overkill without a limit, and gold that is always best in the highest zone
- [x] Every creature has moves
- [x] The game goes on while it is closed, just as if it were open
- [x] Critical hits by base Speed: double damage for a second
- [x] Damage as a straight line, no damage numbers
- [x] Upgrades as pictures on the monster rows, names on mouse-over
- [x] Evolutions know everything their earlier forms could learn
- [x] Ascension for Battle Points, and 13 held items to spend them on
- [x] Big creatures sometimes carry Battle Points
- [x] A party of 6 that does x3 damage
- [x] Legendaries as walls and power spikes
- [x] Every overkilled one can be shiny; each family once per ascension, stronger every time
- [x] Shinies as treasure chests, and a ball that counts how often each was found
- [x] Roaming legendaries: one comes near every hour or two, and stays hurt if it gets away
- [x] Attacks of a monster's own type have x1.5 power
- [x] Pictures of every trainer
- [x] A partner for every journey, and a key item from every Champion
- [x] Weather, real abilities, Mega Evolution, Pokérus
- [x] Mystery gifts and Who's That Pokémon
- [x] Poké Jobs (the expeditions) and Eggs
- [x] A Pokédex, and the Battle Tower
- [x] Medals, a Hall of Fame and a Trainer Card to share
- [x] Get Ready before battles, Best party, Learn All
- [x] Sound, options, statistics (save codes were in for a day; the owner did not want them)
- [x] Big ones that stand in the way get tired, and a new balance over the year
- [x] The website can go on a phone's home screen; every version is played in a real browser before it is published
- [x] Trainer upgrades every 1,000 levels
- [x] Level 1000: x10 damage for every monster
- [x] Choose who goes on a Poké Job
- [x] Starters of the newest region you have reached, and always Pikachu
- [x] A Pokédex page for everyone, with an own text
- [x] How It Works and Key Items windows
- [x] Messages close with a press
- [x] Natures and berries
- [x] A Key Items tab
- [x] Big ones show the Battle Points they carry; eggs on the rows and a hatch window; an Exp. Share for more jobs
- [x] Type skills taken out, and what used them does something else (owner, 2026-12-28)
- [x] Gyms can be won again once per ascension, for a stronger badge (owner, 2026-12-28)
- [x] Max Repel to start further on after ascending; the item for one type is out (owner, 2026-12-28)
- [x] The iPhone app: new screens in Svelte with the same Rust rules, works offline, on a test address beside the old game (owner said yes, 2026-12-28)
- [x] A pace that starts quick and slows down over the year
- [x] Room for trainer pictures on gym cards and in battles
- [x] Crowns on the heads of all 1,025 Big creatures
- [x] Scientific notation, Capitalised Phrases, newest monster at the bottom, no zone number in names

## Next

- [ ] Hear from the owner which of the new things are fun, and which are too much
- [ ] The rival (owner's decisions, 2026-12-28): **surprise visits**, not a race; beating him gives gold and Battle Points only, unless a further mechanic is agreed. One rival per region, with the partner that beats yours. The owner is not sure yet and asked when exactly he appears. Claude's proposal: three visits a region, each right after a Big one in a random zone of a stretch: before gym 1, between gyms 4 and 5, between gym 8 and the league
- [ ] Poké, Great, Ultra and Master Balls: NOT for catching roaming legendaries (the owner said no). The owner likes them as a non-luck version of shinies (2026-12-28): an upgrade on one monster you choose, shown on its row. Placement is being decided on the [iPhone screen grid](https://claude.ai/artifact/8NfeduSmcxXtiU8cXfePgG). First guess: Great +50%, Ultra x2, Master x3, all given back when ascending
- [ ] The owner likes all new mechanics but wants to change how they work: ask what. Idea: gifts, jobs and Who's That Pokémon also give berries and balls
- [ ] Switch over: once the owner is happy with the new app on the iPhone, the old address leads to it and the Godot version goes
- [x] Built 2026-12-28. The owner wants Rust with "an appropriate front-end" and asked for advice (2026-12-28). It must become a **personal app that works offline** (owner, same day). Claude's advice: keep the Rust rules, replace Godot by Svelte and TypeScript, packed with Tauri 2. **It will mostly be played on an iPhone, and there will be no desktop view** (owner, same day), so Claude suggests a Home Screen web app that works offline. The owner said yes to the rebuild
- [ ] Later, says the owner: pictures and music

## Then: feel like a phone game

- [ ] Haptics
- [ ] Splash screen (the app icon is there)
- [ ] Handle notches and very tall or short screens (test on real phones)
- [ ] Release signing for Android; iPhone via Xcode

## Later ideas

- [ ] Port the game data spreadsheet so creatures and rules can be edited without code
- [ ] Try it: keep 1 of 3 random perks after each restart
- [ ] A daily challenge that is the same for everyone

## Left out on purpose

Anything the owner has not asked for. Auto levelling (the owner said no, 2026-12-26). Gilds are out too: shinies replace them (owner, 2026-12-26). Clans, mercenaries, relics and the second prestige layer from Clicker Heroes are not in.
