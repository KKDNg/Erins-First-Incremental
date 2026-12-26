# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 12 creatures take more than 8 times as long as planned. The worst: Pecharunt (16.9 days), Enamorus (9.5 days), Necrozma (7.1 days), Hoopa (5.4 days), Blacephalon (6.8 days), Shellder (2h 00m), Basculegion (8.3 days), Landorus (4.2 days).
- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 382.7 days of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended 9 times: day 0.1 at zone 512 for 19 points, day 0.2 at zone 900 for 34 points, day 0.4 at zone 1130 for 55 points, day 1.5 at zone 1730 for 135 points, day 3.3 at zone 2310 for 243 points, day 9.7 at zone 3270 for 486 points, day 32.1 at zone 4450 for 972 points, day 63.8 at zone 6170 for 1944 points, day 263.7 at zone 9210 for 3966 points.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.0 | day 0.7 | day 1.1 | day 1.2 | day 1.3 | same | 4m | 3h 41m (Mewtwo) |
| Johto | day 1.4 | day 4.2 | day 5.2 | day 5.4 | day 5.9 | same | 9m | 11h 42m (Phanpy) |
| Hoenn | day 6.1 | day 13.9 | day 18.6 | day 18.6 | day 20.4 | same | 7m | 27h 06m (Deoxys) |
| Sinnoh | day 20.7 | day 37.0 | day 38.9 | day 41.4 | day 42.9 | same | 2h 00m | 45h 06m (Garchomp) |
| Unova | day 43.6 | day 66.4 | day 85.0 | day 93.4 | day 97.4 | same | 1h 42m | 4.2 days (Landorus) |
| Kalos | day 97.7 | day 114.8 | day 128.1 | day 128.1 | day 135.1 | same | 4m | 5.4 days (Hoopa) |
| Alola | day 135.1 | day 165.9 | day 182.7 | day 187.2 | day 190.8 | same | 8m | 7.1 days (Necrozma) |
| Galar | day 191.3 | day 231.6 | day 257.0 | day 257.0 | day 263.3 | same | 2h 06m | 9.5 days (Enamorus) |
| Paldea | day 263.4 | day 306.0 | day 345.9 | day 356.2 | day 382.7 | same | 24m | 16.9 days (Pecharunt) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | No skills | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 5m | same | 5m | 1h 00m | 8m | 407 |
| 20 | Bulbasaur becomes Ivysaur | 6m | same | 6m | 1h 30m | 9m | 3.25e6 |
| 30 | Ivysaur becomes Venusaur | 6m | same | 6m | 1h 30m | 9m | 1.96e9 |
| 40 | Charmander joins | 6m | same | 6m | 1h 30m | 9m | 5.57e10 |
| 50 | Charmander becomes Charmeleon | 6m | same | 6m | 2h 00m | 9m | 3.04e12 |
| 60 | Charmeleon becomes Charizard | 6m | same | 6m | 2h 00m | 9m | 1.52e14 |
| 70 | Squirtle joins | 6m | same | 7m | 2h 30m | 9m | 1.35e16 |
| 80 | Squirtle becomes Wartortle | 6m | same | 7m | 2h 30m | 9m | 6.68e17 |
| 90 | Wartortle becomes Blastoise | 6m | same | 7m | 3h 00m | 10m | 2.67e19 |
| 100 | Caterpie joins | 6m | same | 7m | 3h 00m | 10m | 1.09e21 |
| 110 | Caterpie becomes Metapod | 7m | same | 7m | 3h 31m | 10m | 4.53e22 |
| 120 | Metapod becomes Butterfree | 7m | same | 8m | 4h 00m | 10m | 2.39e24 |
| 130 | Weedle joins | 7m | same | 8m | 4h 00m | 11m | 6.65e25 |
| 140 | Weedle becomes Kakuna | 8m | same | 9m | 4h 30m | 12m | 3.35e27 |
| 150 | Kakuna becomes Beedrill | 10m | same | 11m | 5h 00m | 13m | 2.11e29 |
| 160 | Pidgey joins | 11m | same | 12m | 5h 31m | 15m | 2.93e31 |
| 170 | Pidgey becomes Pidgeotto | 13m | same | 15m | 6h 00m | 18m | 1.02e33 |
| 180 | Pidgeotto becomes Pidgeot | 15m | same | 15m | 6h 30m | 18m | 5.02e33 |
| 190 | Rattata joins | 16m | same | 16m | 6h 30m | 18m | 1.13e34 |
| 200 | Rattata becomes Raticate | 17m | same | 17m | 6h 31m | 19m | 5.96e34 |
| 210 | Spearow joins | 17m | same | 18m | 6h 33m | 20m | 5.84e34 |
| 220 | Spearow becomes Fearow | 18m | same | 19m | 6h 36m | 21m | 1.18e35 |
| 230 | Ekans joins | 19m | same | 19m | 7h 00m | 22m | 2.66e35 |
| 240 | Ekans becomes Arbok | 21m | same | 20m | 7h 00m | 23m | 2.81e35 |
| 250 | Pikachu joins | 23m | same | 21m | 7h 02m | 25m | 1.19e36 |
| 260 | Pikachu becomes Raichu | 24m | same | 24m | 7h 05m | 25m | 1.20e36 |
| 270 | Sandshrew joins | 25m | same | 25m | 7h 08m | 26m | 4.92e36 |
| 280 | Sandshrew becomes Sandslash | 26m | same | 26m | 7h 31m | 27m | 4.97e36 |
| 290 | Nidoran F joins | 28m | same | 30m | 7h 34m | 29m | 5.40e36 |
| 300 | Nidoran F becomes Nidorina | 32m | same | 32m | 8h 00m | 32m | 2.32e37 |
| 310 | Nidorina becomes Nidoqueen | 34m | same | 35m | 8h 00m | 34m | 4.62e37 |
| 320 | Nidoran M joins | 38m | same | 40m | 8h 03m | 37m | 4.88e37 |
| 330 | Nidoran M becomes Nidorino | 43m | same | 46m | 8h 30m | 42m | 1.11e38 |
| 340 | Nidorino becomes Nidoking | 45m | same | 49m | 8h 31m | 44m | 2.11e38 |
| 350 | Clefairy joins | 58m | same | 1h 02m | 9h 00m | 50m | 5.02e38 |
| 360 | Clefairy becomes Clefable | 1h 03m | same | 1h 03m | 9h 01m | 55m | 2.33e39 |
| 370 | Vulpix joins | 1h 04m | same | 1h 04m | 9h 02m | 55m | 5.16e39 |
| 380 | Vulpix becomes Ninetales | 1h 06m | same | 1h 06m | 9h 04m | 55m | 5.20e39 |
| 390 | Jigglypuff joins | 1h 09m | same | 1h 10m | 9h 31m | 55m | 1.10e40 |
| 400 | Jigglypuff becomes Wigglytuff | 1h 14m | same | 1h 14m | 10h 00m | 55m | 4.51e40 |
| 410 | Zubat joins | 1h 17m | same | 1h 17m | 10h 01m | 55m | 2.55e40 |
| 420 | Zubat becomes Golbat | 1h 22m | same | 1h 26m | 10h 05m | 55m | 5.42e40 |
| 430 | Oddish joins | 1h 33m | same | 1h 39m | 10h 30m | 56m | 1.19e41 |
| 440 | Oddish becomes Gloom | 1h 39m | same | 1h 53m | 11h 01m | 57m | 2.40e41 |
| 450 | Gloom becomes Vileplume | 1h 46m | same | 2h 09m | 11h 30m | 59m | 5.50e41 |
| 460 | Paras joins | 1h 56m | same | 2h 34m | 11h 32m | 1h 02m | 1.56e42 |
| 470 | Paras becomes Parasect | 2h 03m | same | 2h 55m | 12h 00m | 1h 05m | 2.08e42 |
| 480 | Venonat joins | 2h 13m | same | 2h 57m | 12h 03m | 1h 08m | 5.37e42 |
| 490 | Venonat becomes Venomoth | 2h 28m | same | 3h 16m | 12h 31m | 1h 12m | 1.05e43 |
| 500 | Diglett joins | 2h 33m | same | 3h 19m | 12h 34m | 1h 14m | 2.16e43 |
| 510 | Diglett becomes Dugtrio | 2h 48m | same | 3h 46m | 13h 01m | 1h 18m | 4.54e43 |
| 520 | Meowth joins | 3h 23m | same | 4h 38m | 13h 30m | 1h 42m | 1.24e44 |
| 530 | Meowth becomes Persian | 3h 48m | same | 5h 16m | 14h 30m | 1h 42m | 2.60e44 |
| 540 | Psyduck joins | 4h 19m | same | 6h 20m | 15h 00m | 1h 42m | 2.97e44 |
| 550 | Psyduck becomes Golduck | 4h 50m | same | 7h 00m | 16h 00m | 1h 44m | 6.19e44 |
| 560 | Mankey joins | 5h 00m | same | 7h 03m | 16h 30m | 1h 44m | 1.25e45 |
| 570 | Mankey becomes Primeape | 5h 35m | same | 7h 36m | 16h 33m | 1h 46m | 2.60e45 |
| 580 | Growlithe joins | 6h 05m | same | 7h 39m | 17h 00m | 1h 46m | 5.39e45 |
| 590 | Growlithe becomes Arcanine | 6h 15m | same | 8h 35m | 17h 31m | 1h 48m | 1.10e46 |
| 600 | Poliwag joins | 8h 57m | same | 12h 37m | 19h 30m | 1h 52m | 2.68e46 |
| 610 | Poliwag becomes Poliwhirl | 10h 13m | same | 14h 02m | 21h 00m | 1h 56m | 5.88e46 |
| 620 | Poliwhirl becomes Poliwrath | 11h 54m | same | 15h 45m | 23h 00m | 2h 00m | 1.40e47 |
| 630 | Abra joins | 11h 59m | same | 15h 48m | 23h 30m | 2h 02m | 2.58e47 |
| 640 | Abra becomes Kadabra | 13h 55m | same | 19h 06m | 24h 30m | 2h 05m | 5.64e47 |
| 650 | Kadabra becomes Alakazam | 18h 14m | same | 21h 58m | 26h 30m | 2h 09m | 1.22e48 |
| 660 | Machop joins | 20h 20m | same | 24h 39m | 29h 00m | 2h 13m | 2.57e48 |
| 670 | Machop becomes Machoke | 23h 06m | same | 28h 14m | 31h 00m | 2h 16m | 5.42e48 |
| 680 | Machoke becomes Machamp | 25h 47m | same | 30h 58m | 33h 30m | 2h 19m | 1.19e49 |
| 690 | Bellsprout joins | 28h 52m | same | 33h 53m | 37h 00m | 2h 27m | 1.63e49 |
| 700 | Bellsprout becomes Weepinbell | 32h 00m | same | 37h 30m | 39h 30m | 2h 30m | 3.39e49 |

The best player's badges: Brock at 17m, Misty at 1h 03m, Lt. Surge at 3h 08m, Erika at 28h 47m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 67 shinies out of Kanto's 63 when it beats the Champion there, and 568 of 540 by the end of the year. It went hunting on purpose for 568; the others came while farming. The casual player had 0 by zone 700.

It bought 15098 levels and 95 moves, and pressed skills 3463 times.
