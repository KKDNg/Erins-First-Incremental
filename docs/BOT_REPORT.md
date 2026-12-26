# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 10 creatures take more than 8 times as long as planned. The worst: Landorus (7.1 days), Chansey (4h 12m), Meloetta (5.2 days), Naganadel (7.5 days), Keldeo (4.4 days), Finneon (2.1 days), Tornadus (4.1 days), Blacephalon (6.3 days).
- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 364.1 days of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended 7 times: day 0.1 at zone 511 for 11 points, day 0.2 at zone 850 for 24 points, day 0.6 at zone 1130 for 37 points, day 1.5 at zone 1820 for 77 points, day 6.4 at zone 2930 for 158 points, day 30.5 at zone 4560 for 307 points, day 129.7 at zone 7510 for 650 points.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.0 | day 1.0 | day 1.2 | day 1.2 | day 1.3 | 84% faster | 5m | 4h 12m (Chansey) |
| Johto | day 1.3 | day 4.2 | day 5.0 | day 5.2 | day 5.6 | 74% faster | 11m | 7h 23m (Suicune) |
| Hoenn | day 5.8 | day 14.5 | day 17.7 | day 19.1 | day 19.7 | 62% faster | 37m | 19h 03m (Deoxys) |
| Sinnoh | day 20.0 | day 36.0 | day 38.8 | day 40.0 | day 40.9 | 52% faster | 2h 31m | 2.1 days (Finneon) |
| Unova | day 41.5 | day 56.9 | day 87.1 | day 93.0 | day 93.0 | 36% faster | 2h 12m | 7.1 days (Landorus) |
| Kalos | day 95.5 | day 119.1 | day 123.9 | day 125.2 | day 127.2 | 29% faster | 41m | 2.7 days (Flabébé) |
| Alola | day 127.4 | day 153.4 | day 173.1 | day 174.7 | day 179.5 | 20% faster | 2h 19m | 7.5 days (Naganadel) |
| Galar | day 181.2 | day 225.6 | day 243.7 | day 243.7 | day 250.7 | 12% faster | 7h 58m | 6.9 days (Basculegion) |
| Paldea | day 251.2 | day 326.3 | day 352.0 | day 352.7 | day 364.1 | same | 7h 46m | 6.8 days (Pecharunt) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | No skills | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 5m | 4% faster | 5m | 1h 00m | 8m | 407 |
| 20 | Bulbasaur becomes Ivysaur | 6m | 20% faster | 6m | 1h 01m | 9m | 2.30e5 |
| 30 | Ivysaur becomes Venusaur | 6m | 23% faster | 6m | 1h 30m | 10m | 9.97e6 |
| 40 | Charmander joins | 6m | 23% faster | 7m | 1h 30m | 10m | 3.23e8 |
| 50 | Charmander becomes Charmeleon | 6m | 24% faster | 7m | 2h 00m | 10m | 1.23e10 |
| 60 | Charmeleon becomes Charizard | 7m | 25% faster | 7m | 2h 00m | 10m | 1.56e11 |
| 70 | Squirtle joins | 7m | 26% faster | 7m | 2h 00m | 10m | 1.61e13 |
| 80 | Squirtle becomes Wartortle | 7m | 28% faster | 7m | 2h 30m | 10m | 4.23e14 |
| 90 | Wartortle becomes Blastoise | 7m | 34% faster | 7m | 2h 30m | 10m | 5.60e15 |
| 100 | Caterpie joins | 7m | 41% faster | 8m | 3h 00m | 10m | 1.16e17 |
| 110 | Caterpie becomes Metapod | 7m | 47% faster | 8m | 3h 01m | 11m | 1.24e18 |
| 120 | Metapod becomes Butterfree | 8m | 55% faster | 8m | 3h 30m | 11m | 2.78e19 |
| 130 | Weedle joins | 8m | 66% faster | 9m | 4h 00m | 11m | 4.65e20 |
| 140 | Weedle becomes Kakuna | 9m | 77% faster | 10m | 4h 01m | 12m | 1.27e22 |
| 150 | Kakuna becomes Beedrill | 10m | 83% faster | 11m | 4h 30m | 13m | 1.40e23 |
| 160 | Pidgey joins | 12m | 89% faster | 13m | 5h 00m | 16m | 9.51e24 |
| 170 | Pidgey becomes Pidgeotto | 14m | 94% faster | 15m | 5h 30m | 18m | 7.43e25 |
| 180 | Pidgeotto becomes Pidgeot | 15m | 94% faster | 16m | 5h 31m | 18m | 5.67e26 |
| 190 | Rattata joins | 16m | 94% faster | 17m | 5h 34m | 18m | 2.45e27 |
| 200 | Rattata becomes Raticate | 17m | 94% faster | 17m | 6h 00m | 19m | 5.11e27 |
| 210 | Spearow joins | 17m | 95% faster | 18m | 6h 00m | 20m | 2.80e28 |
| 220 | Spearow becomes Fearow | 18m | 95% faster | 18m | 6h 01m | 20m | 2.86e28 |
| 230 | Ekans joins | 19m | 95% faster | 19m | 6h 02m | 21m | 3.11e28 |
| 240 | Ekans becomes Arbok | 20m | 95% faster | 20m | 6h 06m | 22m | 6.80e28 |
| 250 | Pikachu joins | 21m | 96% faster | 21m | 6h 30m | 22m | 1.45e29 |
| 260 | Pikachu becomes Raichu | 22m | 96% faster | 22m | 6h 31m | 23m | 2.91e29 |
| 270 | Sandshrew joins | 22m | 96% faster | 23m | 6h 31m | 24m | 1.23e30 |
| 280 | Sandshrew becomes Sandslash | 23m | 96% faster | 23m | 6h 33m | 25m | 1.23e30 |
| 290 | Nidoran F joins | 25m | 96% faster | 25m | 7h 00m | 27m | 1.38e30 |
| 300 | Nidoran F becomes Nidorina | 27m | 96% faster | 28m | 7h 01m | 29m | 5.94e30 |
| 310 | Nidorina becomes Nidoqueen | 29m | 96% faster | 30m | 7h 03m | 30m | 1.16e31 |
| 320 | Nidoran M joins | 32m | 97% faster | 33m | 7h 30m | 33m | 1.25e31 |
| 330 | Nidoran M becomes Nidorino | 33m | 97% faster | 35m | 7h 31m | 36m | 2.73e31 |
| 340 | Nidorino becomes Nidoking | 34m | 97% faster | 36m | 7h 32m | 37m | 1.11e32 |
| 350 | Clefairy joins | 36m | 97% faster | 38m | 8h 00m | 38m | 1.20e32 |
| 360 | Clefairy becomes Clefable | 38m | 97% faster | 38m | 8h 00m | 38m | 1.23e33 |
| 370 | Vulpix joins | 38m | 97% faster | 39m | 8h 01m | 38m | 2.73e33 |
| 380 | Vulpix becomes Ninetales | 39m | 98% faster | 39m | 8h 02m | 39m | 5.54e33 |
| 390 | Jigglypuff joins | 40m | 98% faster | 41m | 8h 30m | 40m | 5.95e33 |
| 400 | Jigglypuff becomes Wigglytuff | 42m | 98% faster | 42m | 8h 31m | 42m | 1.24e34 |
| 410 | Zubat joins | 43m | 98% faster | 44m | 8h 33m | 44m | 2.71e34 |
| 420 | Zubat becomes Golbat | 45m | 98% faster | 46m | 9h 00m | 46m | 2.76e34 |
| 430 | Oddish joins | 48m | 98% faster | 49m | 9h 02m | 49m | 6.31e34 |
| 440 | Oddish becomes Gloom | 52m | 98% faster | 52m | 9h 30m | 52m | 1.70e35 |
| 450 | Gloom becomes Vileplume | 56m | 98% faster | 58m | 9h 32m | 56m | 3.16e35 |
| 460 | Paras joins | 59m | 98% faster | 1h 01m | 10h 00m | 59m | 4.05e35 |
| 470 | Paras becomes Parasect | 1h 02m | 98% faster | 1h 05m | 10h 01m | 1h 03m | 8.23e35 |
| 480 | Venonat joins | 1h 06m | 98% faster | 1h 10m | 10h 03m | 1h 06m | 2.81e36 |
| 490 | Venonat becomes Venomoth | 1h 10m | new | 1h 19m | 10h 30m | 1h 10m | 5.62e36 |
| 500 | Diglett joins | 1h 12m | new | 1h 21m | 10h 31m | 1h 12m | 1.21e37 |
| 510 | Diglett becomes Dugtrio | 1h 17m | new | 1h 26m | 10h 33m | 1h 16m | 2.62e37 |
| 520 | Meowth joins | 1h 28m | new | 1h 34m | 11h 00m | 1h 38m | 6.92e37 |
| 530 | Meowth becomes Persian | 1h 33m | new | 1h 47m | 11h 30m | 1h 40m | 1.44e38 |
| 540 | Psyduck joins | 1h 47m | new | 2h 09m | 12h 00m | 1h 42m | 1.78e38 |
| 550 | Psyduck becomes Golduck | 2h 05m | new | 2h 26m | 12h 30m | 1h 44m | 7.09e38 |
| 560 | Mankey joins | 2h 10m | new | 2h 28m | 12h 32m | 1h 46m | 1.54e39 |
| 570 | Mankey becomes Primeape | 2h 21m | new | 2h 44m | 13h 00m | 1h 48m | 3.02e39 |
| 580 | Growlithe joins | 2h 26m | new | 2h 46m | 13h 02m | 1h 49m | 6.02e39 |
| 590 | Growlithe becomes Arcanine | 2h 33m | new | 2h 59m | 13h 30m | 1h 51m | 1.25e40 |
| 600 | Poliwag joins | 3h 49m | new | 4h 23m | 14h 30m | 1h 57m | 3.24e40 |
| 610 | Poliwag becomes Poliwhirl | 4h 24m | new | 4h 58m | 15h 00m | 2h 02m | 7.05e40 |
| 620 | Poliwhirl becomes Poliwrath | 4h 54m | new | 5h 39m | 15h 30m | 2h 07m | 1.61e41 |
| 630 | Abra joins | 4h 59m | new | 5h 41m | 16h 00m | 2h 10m | 3.15e41 |
| 640 | Abra becomes Kadabra | 5h 40m | new | 6h 32m | 16h 30m | 2h 14m | 6.44e41 |
| 650 | Kadabra becomes Alakazam | 6h 28m | new | 8h 07m | 17h 30m | 2h 19m | 1.46e42 |
| 660 | Machop joins | 7h 13m | new | 9h 05m | 18h 30m | 2h 25m | 3.01e42 |
| 670 | Machop becomes Machoke | 8h 11m | new | 10h 35m | 19h 30m | 2h 32m | 6.29e42 |
| 680 | Machoke becomes Machamp | 9h 12m | new | 12h 02m | 20h 30m | 2h 39m | 1.39e43 |
| 690 | Bellsprout joins | 10h 35m | new | 13h 25m | 22h 30m | 2h 53m | 2.07e43 |
| 700 | Bellsprout becomes Weepinbell | 10h 42m | new | 14h 48m | 23h 00m | 2h 57m | 2.08e43 |

The best player's badges: Brock at 17m, Misty at 37m, Lt. Surge at 1h 23m, Erika at 10h 05m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 4 shinies out of Kanto's 63 when it beats the Champion there, and 539 of 540 by the end of the year. It went hunting on purpose for 539; the others came while farming. The casual player had 0 by zone 700.

It bought 14240 levels and 94 moves, and pressed skills 1082 times.
