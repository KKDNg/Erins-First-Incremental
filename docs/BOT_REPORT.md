# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 7 creatures take more than 8 times as long as planned. The worst: Hitmontop (20h 42m), Breloom (23h 58m), Cherubi (46h 43m), Shroomish (21h 14m), Politoed (8h 59m), Swoobat (2.8 days), Mewtwo (5h 12m).
- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 331.6 days of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended 10 times: day 0.2 at zone 690 for 33 points, day 0.3 at zone 990 for 47 points, day 0.9 at zone 1500 for 81 points, day 2.0 at zone 1860 for 166 points, day 4.4 at zone 2370 for 329 points, day 10.9 at zone 3190 for 671 points, day 29.1 at zone 4200 for 1329 points, day 74.1 at zone 5540 for 2674 points, day 153.3 at zone 7500 for 5399 points, day 325.5 at zone 10250 for 10734 points.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.0 | day 0.7 | day 1.1 | day 1.1 | day 1.2 | 16% faster | 5m | 5h 12m (Mewtwo) |
| Johto | day 1.2 | day 5.3 | day 5.4 | day 5.7 | day 5.9 | 6% slower | 9m | 20h 42m (Hitmontop) |
| Hoenn | day 6.1 | day 19.6 | day 22.4 | day 22.8 | day 24.7 | 48% slower | 18m | 23h 58m (Breloom) |
| Sinnoh | day 24.8 | day 42.7 | day 48.8 | day 51.4 | day 53.1 | 35% slower | 2h 32m | 46h 43m (Cherubi) |
| Unova | day 55.0 | day 89.4 | day 98.1 | day 102.7 | day 103.0 | 10% faster | 1h 18m | 2.8 days (Swoobat) |
| Kalos | day 103.3 | day 129.8 | day 133.1 | day 136.8 | day 138.0 | 29% faster | 2h 52m | 47h 54m (Spritzee) |
| Alola | day 139.3 | day 167.4 | day 173.1 | day 177.2 | day 180.3 | 25% faster | 1h 15m | 4.0 days (Mudsdale) |
| Galar | day 180.4 | day 220.9 | day 230.7 | day 230.7 | day 233.3 | 18% faster | 9m | 4.7 days (Enamorus) |
| Paldea | day 233.3 | day 298.0 | day 306.6 | day 328.1 | day 331.6 | 12% faster | 3m | 7.1 days (Armarouge) |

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
| 120 | Metapod becomes Butterfree | 6m | 3% slower | 7m | 3h 30m | 9m | 1.32e25 |
| 130 | Weedle joins | 6m | 7% slower | 7m | 4h 00m | 10m | 5.19e26 |
| 140 | Weedle becomes Kakuna | 8m | 11% slower | 8m | 4h 00m | 11m | 3.43e28 |
| 150 | Kakuna becomes Beedrill | 9m | 19% slower | 10m | 4h 30m | 13m | 2.97e30 |
| 160 | Pidgey joins | 10m | 15% slower | 11m | 5h 30m | 14m | 2.55e32 |
| 170 | Pidgey becomes Pidgeotto | 11m | 8% slower | 13m | 5h 30m | 17m | 7.36e34 |
| 180 | Pidgeotto becomes Pidgeot | 12m | 14% slower | 14m | 6h 00m | 17m | 8.29e34 |
| 190 | Rattata joins | 13m | 19% slower | 15m | 6h 00m | 17m | 1.82e35 |
| 200 | Rattata becomes Raticate | 15m | 27% slower | 16m | 6h 00m | 18m | 1.98e35 |
| 210 | Spearow joins | 16m | 26% slower | 18m | 6h 01m | 19m | 4.13e36 |
| 220 | Spearow becomes Fearow | 17m | 24% slower | 19m | 6h 03m | 20m | 1.99e36 |
| 230 | Ekans joins | 18m | 25% slower | 21m | 6h 30m | 23m | 4.19e36 |
| 240 | Ekans becomes Arbok | 20m | 30% slower | 22m | 6h 30m | 23m | 1.52e38 |
| 250 | Pikachu joins | 20m | 24% slower | 24m | 6h 31m | 24m | 3.88e37 |
| 260 | Pikachu becomes Raichu | 21m | 18% slower | 25m | 7h 00m | 26m | 5.86e37 |
| 270 | Sandshrew joins | 21m | 18% slower | 26m | 7h 00m | 27m | 1.22e38 |
| 280 | Sandshrew becomes Sandslash | 23m | 17% slower | 28m | 7h 00m | 30m | 1.24e38 |
| 290 | Nidoran F joins | 24m | 20% slower | 33m | 7h 01m | 35m | 5.33e38 |
| 300 | Nidoran F becomes Nidorina | 27m | 24% slower | 36m | 7h 05m | 40m | 2.69e38 |
| 310 | Nidorina becomes Nidoqueen | 29m | 23% slower | 38m | 7h 30m | 42m | 1.11e39 |
| 320 | Nidoran M joins | 30m | 12% slower | 45m | 7h 30m | 47m | 1.17e39 |
| 330 | Nidoran M becomes Nidorino | 39m | 22% slower | 52m | 8h 00m | 52m | 6.88e39 |
| 340 | Nidorino becomes Nidoking | 41m | 17% slower | 54m | 8h 01m | 54m | 6.80e39 |
| 350 | Clefairy joins | 50m | 16% slower | 1h 10m | 8h 30m | 1h 01m | 7.22e40 |
| 360 | Clefairy becomes Clefable | 51m | 15% slower | 1h 11m | 8h 30m | 1h 06m | 6.10e40 |
| 370 | Vulpix joins | 52m | 14% slower | 1h 11m | 8h 31m | 1h 06m | 1.23e41 |
| 380 | Vulpix becomes Ninetales | 54m | 13% slower | 1h 13m | 8h 32m | 1h 06m | 2.49e41 |
| 390 | Jigglypuff joins | 56m | 7% slower | 1h 16m | 9h 00m | 1h 07m | 2.69e41 |
| 400 | Jigglypuff becomes Wigglytuff | 59m | 7% slower | 1h 18m | 9h 02m | 1h 07m | 2.41e42 |
| 410 | Zubat joins | 1h 04m | 6% slower | 1h 22m | 9h 30m | 1h 07m | 8.15e41 |
| 420 | Zubat becomes Golbat | 1h 10m | 10% slower | 1h 32m | 9h 31m | 1h 07m | 3.47e42 |
| 430 | Oddish joins | 1h 21m | 18% slower | 1h 51m | 10h 00m | 1h 08m | 5.74e42 |
| 440 | Oddish becomes Gloom | 1h 27m | 12% slower | 2h 09m | 10h 30m | 1h 09m | 1.17e43 |
| 450 | Gloom becomes Vileplume | 1h 32m | 11% slower | 2h 12m | 10h 31m | 1h 10m | 1.84e43 |
| 460 | Paras joins | 1h 42m | 13% slower | 2h 38m | 11h 00m | 1h 12m | 2.11e44 |
| 470 | Paras becomes Parasect | 1h 47m | 9% slower | 2h 56m | 11h 30m | 1h 15m | 2.92e44 |
| 480 | Venonat joins | 1h 52m | 10% slower | 2h 58m | 11h 30m | 1h 16m | 1.82e44 |
| 490 | Venonat becomes Venomoth | 1h 57m | 9% slower | 3h 16m | 11h 32m | 1h 19m | 3.34e44 |
| 500 | Diglett joins | 1h 59m | 6% slower | 3h 18m | 11h 34m | 1h 23m | 1.54e44 |
| 510 | Diglett becomes Dugtrio | 2h 07m | 8% slower | 4h 01m | 11h 37m | 1h 24m | 4.31e44 |
| 520 | Meowth joins | 2h 18m | 8% slower | 4h 06m | 12h 00m | 1h 28m | 8.39e44 |
| 530 | Meowth becomes Persian | 2h 28m | 12% slower | 4h 31m | 12h 30m | 1h 33m | 1.14e45 |
| 540 | Psyduck joins | 2h 41m | 9% slower | 5h 08m | 13h 30m | 1h 40m | 1.84e45 |
| 550 | Psyduck becomes Golduck | 3h 05m | 13% slower | 5h 40m | 13h 32m | 1h 46m | 2.99e45 |
| 560 | Mankey joins | 3h 14m | 13% slower | 5h 42m | 14h 00m | 1h 50m | 6.04e45 |
| 570 | Mankey becomes Primeape | 3h 23m | 10% slower | 5h 45m | 14h 01m | 1h 55m | 1.73e46 |
| 580 | Growlithe joins | 3h 28m | 7% slower | 5h 47m | 14h 04m | 1h 57m | 3.48e46 |
| 590 | Growlithe becomes Arcanine | 3h 38m | 7% slower | 6h 16m | 14h 30m | 2h 01m | 2.41e46 |
| 600 | Poliwag joins | 4h 22m | same | 7h 46m | 15h 30m | 2h 12m | 3.86e46 |
| 610 | Poliwag becomes Poliwhirl | 5h 05m | 10% slower | 8h 49m | 16h 00m | 2h 24m | 8.07e46 |
| 620 | Poliwhirl becomes Poliwrath | 5h 50m | 11% slower | 9h 02m | 16h 30m | 2h 39m | 1.24e47 |
| 630 | Abra joins | 5h 58m | 10% slower | 9h 05m | 17h 00m | 2h 44m | 3.50e47 |
| 640 | Abra becomes Kadabra | 6h 18m | 10% slower | 9h 55m | 17h 30m | 2h 58m | 7.25e47 |
| 650 | Kadabra becomes Alakazam | 6h 39m | 11% slower | 11h 02m | 18h 00m | 3h 01m | 7.77e47 |
| 660 | Machop joins | 7h 30m | 22% slower | 12h 29m | 19h 00m | 3h 06m | 1.63e48 |
| 670 | Machop becomes Machoke | 8h 41m | 37% slower | 13h 24m | 21h 00m | 3h 14m | 2.32e48 |
| 680 | Machoke becomes Machamp | 8h 58m | 25% slower | 15h 30m | 22h 00m | 3h 27m | 3.62e48 |
| 690 | Bellsprout joins | 12h 27m | 42% slower | 17h 15m | 24h 30m | 4h 53m | 6.74e48 |
| 700 | Bellsprout becomes Weepinbell | 13h 24m | 39% slower | 18h 43m | 25h 31m | 4h 57m | 2.02e49 |

The best player's badges: Brock at 15m, Misty at 50m, Lt. Surge at 2h 18m, Erika at 12h 22m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 68 shinies out of Kanto's 63 when it beats the Champion there, and 568 of 540 by the end of the year. It went hunting on purpose for 568; the others came while farming. The casual player had 0 by zone 700.

It bought 13282 levels and 81 moves, and pressed skills 1479 times.
