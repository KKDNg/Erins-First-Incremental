# Bot report

Made by `cargo run --release --example bot` (in `rust/`). Three bots play 12 hours of the real game rules.

- **Best**: never sleeps, tries every plan it knows every few minutes and keeps the best.
- **Casual**: looks at the game every 2 minutes, spends its gold and presses its skills.
- **No skills**: the best player, but never presses a skill.

## Problems

None found.

## Worth a look

- Too easy: 5 of the Big creatures between zones 30 and 80 fall about as fast as the animations allow, so nothing resists the best player there.
- Walls: these zones take the best player more than half an hour each: 130 (1h 04m), 140 (4h 21m), 150 (1h 31m).

## How long it takes

| Zone | Big creature | Best | Since last time | Casual | No skills | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 6m | new | 10m | 6m | 345 |
| 20 | Bulbasaur becomes Ivysaur | 8m | new | 16m | 9m | 957K |
| 30 | Ivysaur becomes Venusaur | 9m | new | 18m | 10m | 90,674K |
| 40 | Charmander joins | 11m | new | 20m | 11m | 203M |
| 50 | Charmander becomes Charmeleon | 12m | new | 24m | 13m | 24,819M |
| 60 | Charmeleon becomes Charizard | 13m | new | 28m | 14m | 5,017B |
| 70 | Squirtle joins | 14m | new | 31m | 15m | 459T |
| 80 | Squirtle becomes Wartortle | 15m | new | 34m | 16m | 9,303T |
| 90 | Wartortle becomes Blastoise | 17m | new | 39m | 19m | 1,597Qa |
| 100 | Caterpie joins | 21m | new | 48m | 24m | 39,484Qa |
| 110 | Caterpie becomes Metapod | 32m | new | 1h 06m | 39m | 1,863Qi |
| 120 | Metapod becomes Butterfree | 58m | new | 1h 49m | 1h 19m | 264Sx |
| 130 | Weedle joins | 2h 02m | new | 5h 38m | 3h 27m | 12,506Sx |
| 140 | Weedle becomes Kakuna | 6h 22m | new | - | 9h 01m | 1,137Sp |
| 150 | Kakuna becomes Beedrill | 7h 53m | new | - | 11h 02m | 3,853Sp |

In 12 hours the Big creatures fall up to zone 150 (best), 130 (casual) and 150 (no skills).
The best player bought 2739 levels and 29 upgrades, and pressed skills 514 times.
