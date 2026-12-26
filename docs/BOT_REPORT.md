# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 14 creatures take more than 8 times as long as planned. The worst: Teddiursa (17h 49m), Applin (11.0 days), Wo-Chien (14.0 days), Iron Hands (13.5 days), Iron Moth (13.1 days), Sinistea (9.5 days), Igglybuff (9h 00m), Gardevoir (20h 35m).
- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 553.3 days of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended 10 times: day 0.2 at zone 680 for 28 points, day 0.3 at zone 840 for 40 points, day 0.6 at zone 1290 for 72 points, day 1.6 at zone 1740 for 140 points, day 3.3 at zone 2160 for 283 points, day 9.3 at zone 2820 for 563 points, day 24.8 at zone 4030 for 1129 points, day 57.5 at zone 5320 for 2287 points, day 121.4 at zone 7210 for 4545 points, day 326.4 at zone 8790 for 9092 points.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.0 | day 0.8 | day 1.1 | day 1.2 | day 1.3 | 8% slower | 4m | 3h 25m (Magikarp) |
| Johto | day 1.3 | day 4.9 | day 5.3 | day 5.8 | day 6.3 | 7% slower | 7m | 17h 49m (Teddiursa) |
| Hoenn | day 6.7 | day 19.2 | day 22.7 | day 22.7 | day 23.6 | 4% faster | 7m | 33h 36m (Deoxys) |
| Sinnoh | day 24.6 | day 40.7 | day 41.9 | day 43.6 | day 44.4 | 16% faster | 6m | 33h 42m (Floatzel) |
| Unova | day 45.2 | day 85.6 | day 92.0 | day 97.8 | day 101.3 | same | 1h 25m | 2.2 days (Timburr) |
| Kalos | day 101.3 | day 118.1 | day 120.9 | day 124.9 | day 125.8 | 9% faster | 22m | 37h 26m (Sylveon) |
| Alola | day 125.9 | day 191.2 | day 204.8 | day 213.1 | day 219.2 | 22% slower | 1h 30m | 4.9 days (Mudsdale) |
| Galar | day 219.5 | day 335.9 | day 341.7 | day 341.7 | day 345.5 | 48% slower | 26m | 11.0 days (Applin) |
| Paldea | day 345.5 | day 496.6 | day 512.1 | day 528.9 | day 553.3 | 67% slower | 3m | 14.0 days (Wo-Chien) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | No skills | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 4m | same | 4m | 31m | 6m | 152 |
| 20 | Bulbasaur becomes Ivysaur | 5m | same | 5m | 1h 00m | 7m | 3.55e6 |
| 30 | Ivysaur becomes Venusaur | 5m | same | 5m | 1h 00m | 7m | 4.41e9 |
| 40 | Charmander joins | 5m | same | 5m | 1h 30m | 7m | 4.95e11 |
| 50 | Charmander becomes Charmeleon | 5m | same | 6m | 1h 30m | 8m | 3.38e12 |
| 60 | Charmeleon becomes Charizard | 5m | same | 6m | 2h 00m | 8m | 3.10e14 |
| 70 | Squirtle joins | 5m | same | 6m | 2h 00m | 8m | 6.57e16 |
| 80 | Squirtle becomes Wartortle | 5m | same | 6m | 2h 00m | 8m | 3.09e18 |
| 90 | Wartortle becomes Blastoise | 5m | same | 6m | 2h 30m | 8m | 1.78e20 |
| 100 | Caterpie joins | 6m | same | 6m | 3h 00m | 8m | 9.68e21 |
| 110 | Caterpie becomes Metapod | 6m | same | 7m | 3h 00m | 8m | 5.66e23 |
| 120 | Metapod becomes Butterfree | 6m | same | 7m | 3h 30m | 9m | 1.32e25 |
| 130 | Weedle joins | 6m | same | 7m | 4h 00m | 10m | 5.19e26 |
| 140 | Weedle becomes Kakuna | 8m | same | 8m | 4h 00m | 11m | 3.43e28 |
| 150 | Kakuna becomes Beedrill | 9m | same | 10m | 4h 30m | 13m | 2.97e30 |
| 160 | Pidgey joins | 10m | 3% faster | 11m | 5h 30m | 14m | 1.06e33 |
| 170 | Pidgey becomes Pidgeotto | 10m | same | 13m | 5h 30m | 17m | 1.45e35 |
| 180 | Pidgeotto becomes Pidgeot | 11m | 3% faster | 13m | 6h 00m | 17m | 9.23e34 |
| 190 | Rattata joins | 13m | same | 14m | 6h 00m | 17m | 1.93e35 |
| 200 | Rattata becomes Raticate | 14m | 4% faster | 15m | 6h 00m | 18m | 4.17e35 |
| 210 | Spearow joins | 16m | same | 17m | 6h 01m | 20m | 5.60e36 |
| 220 | Spearow becomes Fearow | 16m | 2% faster | 18m | 6h 30m | 22m | 2.40e36 |
| 230 | Ekans joins | 18m | same | 19m | 6h 30m | 24m | 4.49e36 |
| 240 | Ekans becomes Arbok | 20m | 4% slower | 21m | 6h 31m | 25m | 9.95e36 |
| 250 | Pikachu joins | 21m | 5% slower | 23m | 6h 35m | 25m | 1.02e39 |
| 260 | Pikachu becomes Raichu | 21m | 4% slower | 24m | 7h 00m | 25m | 1.59e38 |
| 270 | Sandshrew joins | 22m | 4% slower | 25m | 7h 00m | 27m | 2.91e38 |
| 280 | Sandshrew becomes Sandslash | 24m | 4% slower | 27m | 7h 00m | 29m | 5.95e38 |
| 290 | Nidoran F joins | 26m | 4% slower | 29m | 7h 02m | 32m | 8.94e38 |
| 300 | Nidoran F becomes Nidorina | 26m | 4% faster | 31m | 7h 30m | 34m | 9.49e39 |
| 310 | Nidorina becomes Nidoqueen | 28m | same | 34m | 7h 30m | 35m | 2.67e39 |
| 320 | Nidoran M joins | 33m | 10% slower | 42m | 8h 00m | 38m | 6.48e39 |
| 330 | Nidoran M becomes Nidorino | 36m | 9% faster | 46m | 8h 01m | 41m | 6.61e40 |
| 340 | Nidorino becomes Nidoking | 42m | same | 52m | 8h 30m | 44m | 4.29e40 |
| 350 | Clefairy joins | 43m | 13% faster | 1h 07m | 8h 30m | 44m | 1.01e41 |
| 360 | Clefairy becomes Clefable | 46m | 10% faster | 1h 09m | 8h 32m | 45m | 1.17e42 |
| 370 | Vulpix joins | 47m | 9% faster | 1h 11m | 9h 00m | 46m | 4.62e41 |
| 380 | Vulpix becomes Ninetales | 52m | 3% faster | 1h 13m | 9h 00m | 47m | 3.56e42 |
| 390 | Jigglypuff joins | 57m | same | 1h 28m | 9h 30m | 53m | 1.05e43 |
| 400 | Jigglypuff becomes Wigglytuff | 1h 01m | 3% slower | 1h 29m | 9h 30m | 58m | 2.49e43 |
| 410 | Zubat joins | 1h 02m | 4% faster | 1h 29m | 9h 31m | 58m | 2.06e44 |
| 420 | Zubat becomes Golbat | 1h 02m | 10% faster | 1h 31m | 9h 33m | 59m | 1.05e44 |
| 430 | Oddish joins | 1h 03m | 22% faster | 1h 34m | 10h 00m | 1h 01m | 4.56e44 |
| 440 | Oddish becomes Gloom | 1h 05m | 25% faster | 1h 35m | 10h 00m | 1h 02m | 2.33e44 |
| 450 | Gloom becomes Vileplume | 1h 07m | 27% faster | 1h 37m | 10h 03m | 1h 04m | 5.18e44 |
| 460 | Paras joins | 1h 08m | 33% faster | 1h 39m | 10h 30m | 1h 05m | 4.76e45 |
| 470 | Paras becomes Parasect | 1h 11m | 34% faster | 1h 42m | 10h 30m | 1h 07m | 3.14e45 |
| 480 | Venonat joins | 1h 13m | 35% faster | 1h 44m | 10h 31m | 1h 09m | 6.27e45 |
| 490 | Venonat becomes Venomoth | 1h 15m | 36% faster | 1h 48m | 11h 00m | 1h 11m | 1.31e46 |
| 500 | Diglett joins | 1h 17m | 35% faster | 1h 51m | 11h 00m | 1h 12m | 2.75e46 |
| 510 | Diglett becomes Dugtrio | 1h 24m | 34% faster | 2h 00m | 11h 02m | 1h 13m | 5.75e47 |
| 520 | Meowth joins | 1h 28m | 36% faster | 2h 05m | 11h 30m | 1h 15m | 1.49e47 |
| 530 | Meowth becomes Persian | 1h 34m | 37% faster | 2h 28m | 12h 00m | 1h 19m | 3.19e47 |
| 540 | Psyduck joins | 1h 40m | 38% faster | 2h 37m | 12h 30m | 1h 24m | 1.47e48 |
| 550 | Psyduck becomes Golduck | 1h 45m | 43% faster | 3h 00m | 12h 32m | 1h 27m | 4.17e48 |
| 560 | Mankey joins | 1h 48m | 44% faster | 3h 02m | 12h 36m | 1h 30m | 4.33e48 |
| 570 | Mankey becomes Primeape | 1h 55m | 43% faster | 3h 15m | 13h 00m | 1h 33m | 1.27e49 |
| 580 | Growlithe joins | 2h 00m | 42% faster | 3h 18m | 13h 30m | 1h 37m | 5.03e49 |
| 590 | Growlithe becomes Arcanine | 2h 09m | 41% faster | 3h 36m | 14h 00m | 1h 42m | 1.03e50 |
| 600 | Poliwag joins | 2h 38m | 40% faster | 6h 24m | 15h 00m | 2h 02m | 1.29e50 |
| 610 | Poliwag becomes Poliwhirl | 2h 53m | 43% faster | 6h 31m | 15h 30m | 2h 05m | 2.66e50 |
| 620 | Poliwhirl becomes Poliwrath | 3h 18m | 43% faster | 8h 12m | 16h 30m | 2h 09m | 8.03e50 |
| 630 | Abra joins | 3h 36m | 40% faster | 9h 19m | 17h 00m | 2h 12m | 2.10e51 |
| 640 | Abra becomes Kadabra | 3h 52m | 39% faster | 10h 14m | 17h 30m | 2h 16m | 3.16e51 |
| 650 | Kadabra becomes Alakazam | 4h 15m | 36% faster | 12h 22m | 18h 30m | 2h 24m | 6.70e51 |
| 660 | Machop joins | 5h 19m | 29% faster | 14h 43m | 19h 00m | 2h 44m | 4.00e52 |
| 670 | Machop becomes Machoke | 6h 07m | 30% faster | 16h 56m | 20h 30m | 3h 07m | 4.13e52 |
| 680 | Machoke becomes Machamp | 6h 44m | 25% faster | 18h 51m | 21h 30m | 4h 35m | 6.54e52 |
| 690 | Bellsprout joins | 8h 02m | 35% faster | 23h 08m | 24h 30m | 4h 49m | 1.25e53 |
| 700 | Bellsprout becomes Weepinbell | 9h 09m | 32% faster | 25h 51m | 26h 00m | 4h 54m | 2.58e53 |

The best player's badges: Brock at 15m, Misty at 41m, Lt. Surge at 1h 24m, Erika at 7h 57m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 68 shinies out of Kanto's 63 when it beats the Champion there, and 565 of 540 by the end of the year. It went hunting on purpose for 565; the others came while farming. The casual player had 0 by zone 700.

It bought 14718 levels and 92 moves, and pressed skills 1015 times.
