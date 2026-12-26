# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 17 creatures take more than 8 times as long as planned. The worst: Okidogi (57.4 days), Bruxish (18.0 days), Koraidon (22.5 days), Celebi (24h 35m), Woobat (3.8 days), Wooper (10h 26m), Tangrowth (2.4 days), Mareanie (5.9 days).
- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 610.4 days of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended 10 times: day 0.2 at zone 790 for 41 points, day 0.4 at zone 1160 for 57 points, day 1.0 at zone 1510 for 98 points, day 2.2 at zone 1940 for 197 points, day 5.1 at zone 2510 for 399 points, day 14.8 at zone 3490 for 792 points, day 36.8 at zone 4650 for 1643 points, day 87.5 at zone 5910 for 3255 points, day 228.7 at zone 7790 for 6551 points, day 562.4 at zone 10137 for 13970 points.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.0 | day 0.6 | day 0.8 | day 1.2 | day 1.3 | same | 4m | 2h 13m (Mewtwo) |
| Johto | day 1.3 | day 4.2 | day 6.0 | day 6.0 | day 6.0 | 8% slower | 7m | 24h 35m (Celebi) |
| Hoenn | day 6.2 | day 18.0 | day 19.2 | day 20.5 | day 21.7 | 10% slower | 8m | 29h 03m (Feebas) |
| Sinnoh | day 21.7 | day 40.5 | day 46.3 | day 48.4 | day 50.3 | 20% slower | 11m | 2.4 days (Tangrowth) |
| Unova | day 52.5 | day 107.8 | day 114.1 | day 121.2 | day 121.3 | 4% slower | 3h 08m | 3.8 days (Woobat) |
| Kalos | day 121.7 | day 153.3 | day 159.9 | day 162.4 | day 165.3 | 11% slower | 7m | 3.6 days (Sylveon) |
| Alola | day 167.2 | day 253.2 | day 262.0 | day 265.3 | day 269.6 | 45% slower | 1h 13m | 18.0 days (Bruxish) |
| Galar | day 270.7 | day 337.4 | day 344.7 | day 349.0 | day 355.3 | 32% slower | 4m | 4.6 days (Eternatus) |
| Paldea | day 356.3 | day 562.4 | day 593.0 | day 593.0 | day 610.4 | 69% slower | 5m | 57.4 days (Okidogi) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | No skills | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 5m | same | 5m | 1h 00m | 8m | 411 |
| 20 | Bulbasaur becomes Ivysaur | 6m | same | 6m | 1h 30m | 9m | 6.37e6 |
| 30 | Ivysaur becomes Venusaur | 6m | same | 6m | 1h 30m | 9m | 3.78e9 |
| 40 | Charmander joins | 6m | same | 6m | 1h 30m | 9m | 4.31e11 |
| 50 | Charmander becomes Charmeleon | 6m | same | 6m | 2h 00m | 9m | 2.96e12 |
| 60 | Charmeleon becomes Charizard | 6m | same | 6m | 2h 00m | 9m | 7.41e13 |
| 70 | Squirtle joins | 6m | same | 7m | 2h 30m | 9m | 6.87e15 |
| 80 | Squirtle becomes Wartortle | 6m | same | 7m | 2h 30m | 9m | 1.69e18 |
| 90 | Wartortle becomes Blastoise | 6m | same | 7m | 3h 00m | 10m | 4.52e19 |
| 100 | Caterpie joins | 6m | same | 7m | 3h 00m | 10m | 1.98e21 |
| 110 | Caterpie becomes Metapod | 6m | same | 7m | 3h 30m | 10m | 1.46e23 |
| 120 | Metapod becomes Butterfree | 7m | same | 8m | 4h 00m | 10m | 2.16e24 |
| 130 | Weedle joins | 7m | same | 8m | 4h 00m | 11m | 8.77e25 |
| 140 | Weedle becomes Kakuna | 8m | same | 9m | 4h 30m | 11m | 3.07e27 |
| 150 | Kakuna becomes Beedrill | 10m | same | 10m | 5h 00m | 13m | 1.79e29 |
| 160 | Pidgey joins | 11m | same | 12m | 5h 30m | 15m | 5.02e31 |
| 170 | Pidgey becomes Pidgeotto | 13m | same | 15m | 6h 00m | 18m | 8.72e32 |
| 180 | Pidgeotto becomes Pidgeot | 15m | same | 16m | 6h 00m | 18m | 4.01e33 |
| 190 | Rattata joins | 15m | same | 16m | 6h 30m | 18m | 8.72e34 |
| 200 | Rattata becomes Raticate | 16m | same | 17m | 6h 30m | 19m | 1.82e35 |
| 210 | Spearow joins | 17m | same | 19m | 6h 31m | 20m | 9.38e34 |
| 220 | Spearow becomes Fearow | 18m | same | 20m | 6h 34m | 21m | 3.45e36 |
| 230 | Ekans joins | 18m | same | 22m | 7h 00m | 23m | 9.05e35 |
| 240 | Ekans becomes Arbok | 19m | same | 23m | 7h 00m | 24m | 9.20e35 |
| 250 | Pikachu joins | 21m | same | 26m | 7h 02m | 25m | 1.93e36 |
| 260 | Pikachu becomes Raichu | 23m | same | 28m | 7h 30m | 26m | 1.97e36 |
| 270 | Sandshrew joins | 23m | same | 30m | 7h 30m | 27m | 3.37e37 |
| 280 | Sandshrew becomes Sandslash | 26m | same | 33m | 7h 30m | 28m | 8.59e36 |
| 290 | Nidoran F joins | 32m | same | 37m | 7h 34m | 32m | 4.03e37 |
| 300 | Nidoran F becomes Nidorina | 37m | same | 48m | 8h 00m | 36m | 1.56e38 |
| 310 | Nidorina becomes Nidoqueen | 40m | same | 50m | 8h 01m | 37m | 1.16e38 |
| 320 | Nidoran M joins | 45m | same | 1h 01m | 8h 30m | 40m | 2.40e38 |
| 330 | Nidoran M becomes Nidorino | 52m | same | 1h 07m | 8h 31m | 42m | 1.43e39 |
| 340 | Nidorino becomes Nidoking | 56m | same | 1h 09m | 9h 00m | 44m | 1.41e39 |
| 350 | Clefairy joins | 1h 07m | same | 1h 30m | 9h 01m | 45m | 3.35e39 |
| 360 | Clefairy becomes Clefable | 1h 12m | same | 1h 32m | 9h 04m | 46m | 1.26e40 |
| 370 | Vulpix joins | 1h 14m | same | 1h 34m | 9h 30m | 47m | 5.08e40 |
| 380 | Vulpix becomes Ninetales | 1h 15m | same | 1h 41m | 9h 30m | 48m | 2.07e41 |
| 390 | Jigglypuff joins | 1h 20m | same | 1h 47m | 10h 00m | 52m | 4.40e41 |
| 400 | Jigglypuff becomes Wigglytuff | 1h 30m | same | 2h 06m | 10h 30m | 56m | 3.56e41 |
| 410 | Zubat joins | 1h 40m | same | 2h 21m | 10h 32m | 59m | 1.43e42 |
| 420 | Zubat becomes Golbat | 1h 50m | same | 2h 34m | 11h 00m | 1h 03m | 3.02e42 |
| 430 | Oddish joins | 1h 59m | same | 3h 04m | 11h 30m | 1h 08m | 3.61e42 |
| 440 | Oddish becomes Gloom | 2h 04m | same | 3h 32m | 12h 00m | 1h 10m | 5.48e42 |
| 450 | Gloom becomes Vileplume | 2h 14m | same | 3h 37m | 12h 02m | 1h 13m | 8.13e42 |
| 460 | Paras joins | 2h 24m | same | 3h 41m | 12h 30m | 1h 16m | 1.40e43 |
| 470 | Paras becomes Parasect | 2h 31m | same | 4h 16m | 12h 30m | 1h 20m | 1.95e43 |
| 480 | Venonat joins | 2h 36m | same | 4h 17m | 12h 31m | 1h 22m | 3.46e43 |
| 490 | Venonat becomes Venomoth | 2h 42m | same | 4h 21m | 12h 35m | 1h 25m | 3.50e43 |
| 500 | Diglett joins | 2h 47m | same | 4h 24m | 12h 38m | 1h 27m | 6.48e43 |
| 510 | Diglett becomes Dugtrio | 2h 53m | same | 5h 15m | 13h 00m | 1h 27m | 8.66e43 |
| 520 | Meowth joins | 3h 08m | same | 5h 57m | 13h 30m | 1h 30m | 1.67e44 |
| 530 | Meowth becomes Persian | 3h 13m | same | 6h 42m | 14h 00m | 1h 33m | 2.29e44 |
| 540 | Psyduck joins | 3h 27m | same | 7h 53m | 14h 30m | 1h 41m | 1.74e44 |
| 550 | Psyduck becomes Golduck | 3h 42m | same | 7h 56m | 15h 00m | 1h 46m | 1.48e44 |
| 560 | Mankey joins | 3h 52m | same | 7h 58m | 15h 01m | 1h 51m | 5.47e44 |
| 570 | Mankey becomes Primeape | 3h 58m | same | 8h 01m | 15h 05m | 1h 54m | 5.52e44 |
| 580 | Growlithe joins | 4h 03m | same | 8h 04m | 15h 07m | 1h 55m | 1.56e45 |
| 590 | Growlithe becomes Arcanine | 4h 08m | same | 8h 28m | 15h 30m | 1h 58m | 1.58e45 |
| 600 | Poliwag joins | 4h 43m | same | 10h 48m | 16h 00m | 2h 06m | 1.28e45 |
| 610 | Poliwag becomes Poliwhirl | 5h 09m | same | 11h 03m | 16h 30m | 2h 11m | 1.80e45 |
| 620 | Poliwhirl becomes Poliwrath | 5h 19m | same | 11h 24m | 17h 00m | 2h 19m | 2.81e45 |
| 630 | Abra joins | 5h 34m | same | 11h 27m | 17h 01m | 2h 26m | 7.52e45 |
| 640 | Abra becomes Kadabra | 5h 44m | same | 11h 30m | 17h 30m | 2h 33m | 1.12e46 |
| 650 | Kadabra becomes Alakazam | 5h 50m | same | 11h 43m | 18h 00m | 2h 40m | 1.18e46 |
| 660 | Machop joins | 6h 01m | same | 12h 21m | 18h 30m | 2h 48m | 8.39e45 |
| 670 | Machop becomes Machoke | 6h 16m | same | 12h 34m | 19h 00m | 3h 01m | 1.66e46 |
| 680 | Machoke becomes Machamp | 6h 36m | same | 14h 13m | 19h 02m | 3h 09m | 1.98e46 |
| 690 | Bellsprout joins | 7h 15m | same | 16h 04m | 19h 30m | 3h 37m | 5.41e46 |
| 700 | Bellsprout becomes Weepinbell | 7h 25m | same | 17h 03m | 20h 01m | 3h 47m | 5.47e46 |

The best player's badges: Brock at 15m, Misty at 1h 10m, Lt. Surge at 3h 03m, Erika at 7h 12m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 67 shinies out of Kanto's 63 when it beats the Champion there, and 567 of 540 by the end of the year. It went hunting on purpose for 567; the others came while farming. The casual player had 0 by zone 700.

It bought 10723 levels and 64 moves, and pressed skills 862 times.
