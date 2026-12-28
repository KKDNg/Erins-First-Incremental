# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **Casual**: looks at the game every 30 minutes, spends its gold and fights.

## Problems

None found.

## Worth a look

- 5 creatures take more than 8 times as long as planned. The worst: Klink (6.3 days), Remoraid (19h 26m), Zapdos (5h 28m), Seaking (3h 32m), Wishiwashi (4.8 days).
- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 297.8 days of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended 12 times: day 0.1 at zone 690 for 29 points, day 0.2 at zone 790 for 34 points, day 0.5 at zone 1190 for 63 points, day 1.6 at zone 1510 for 127 points, day 2.9 at zone 2230 for 254 points, day 6.2 at zone 2690 for 510 points, day 11.3 at zone 3310 for 1018 points, day 22.1 at zone 4130 for 2039 points, day 39.2 at zone 4930 for 4074 points, day 72.4 at zone 5990 for 8150 points, day 139.2 at zone 7460 for 16300 points, day 257.3 at zone 9050 for 32604 points.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.0 | day 0.9 | day 1.5 | day 1.8 | day 1.9 | 969% slower | 3m | 5h 28m (Zapdos) |
| Johto | day 1.9 | day 4.8 | day 5.3 | day 5.4 | day 5.6 | 1876% slower | 8m | 19h 26m (Remoraid) |
| Hoenn | day 6.2 | day 15.8 | day 17.7 | day 18.3 | day 19.0 | 2890% slower | 54m | 17h 37m (Cacnea) |
| Sinnoh | day 19.8 | day 31.1 | day 33.9 | day 40.1 | day 40.1 | 1611% slower | 1h 32m | 20h 13m (Uxie) |
| Unova | day 40.5 | day 81.2 | day 84.6 | day 89.7 | day 89.7 | 571% slower | 1h 53m | 6.3 days (Klink) |
| Kalos | day 90.0 | day 111.5 | day 115.2 | day 119.3 | day 119.8 | 405% slower | 3h 22m | 2.5 days (Sylveon) |
| Alola | day 121.5 | day 167.8 | day 171.9 | day 176.4 | day 178.1 | 402% slower | 9h 12m | 4.8 days (Wishiwashi) |
| Galar | day 178.2 | day 219.4 | day 249.8 | day 249.8 | day 257.8 | 336% slower | 7h 53m | 6.2 days (Enamorus) |
| Paldea | day 257.9 | day 288.6 | day 292.2 | day 295.5 | day 297.8 | 189% slower | 11m | 2.6 days (Charcadet) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 4m | same | 31m | 6m | 152 |
| 20 | Bulbasaur becomes Ivysaur | 5m | same | 1h 00m | 7m | 4.43e5 |
| 30 | Ivysaur becomes Venusaur | 5m | same | 1h 30m | 7m | 5.50e8 |
| 40 | Charmander joins | 6m | same | 1h 30m | 7m | 6.25e10 |
| 50 | Charmander becomes Charmeleon | 6m | same | 2h 00m | 8m | 3.40e12 |
| 60 | Charmeleon becomes Charizard | 6m | same | 2h 00m | 8m | 1.50e14 |
| 70 | Squirtle joins | 6m | same | 2h 01m | 8m | 1.37e16 |
| 80 | Squirtle becomes Wartortle | 6m | same | 2h 30m | 8m | 6.31e17 |
| 90 | Wartortle becomes Blastoise | 6m | same | 2h 31m | 8m | 3.01e19 |
| 100 | Caterpie joins | 6m | same | 3h 00m | 8m | 3.22e21 |
| 110 | Caterpie becomes Metapod | 7m | same | 3h 30m | 8m | 1.44e23 |
| 120 | Metapod becomes Butterfree | 7m | same | 3h 31m | 8m | 1.12e25 |
| 130 | Weedle joins | 7m | same | 4h 00m | 9m | 4.75e26 |
| 140 | Weedle becomes Kakuna | 8m | 2% slower | 4h 30m | 10m | 3.03e28 |
| 150 | Kakuna becomes Beedrill | 9m | 4% slower | 5h 01m | 12m | 2.59e30 |
| 160 | Pidgey joins | 10m | 4% slower | 5h 30m | 14m | 2.78e32 |
| 170 | Pidgey becomes Pidgeotto | 12m | 3% slower | 6h 00m | 16m | 2.27e34 |
| 180 | Pidgeotto becomes Pidgeot | 12m | 3% slower | 6h 00m | 17m | 1.06e35 |
| 190 | Rattata joins | 13m | 3% slower | 6h 01m | 17m | 2.20e35 |
| 200 | Rattata becomes Raticate | 14m | same | 6h 04m | 19m | 4.60e35 |
| 210 | Spearow joins | 14m | 2% slower | 6h 08m | 19m | 9.63e35 |
| 220 | Spearow becomes Fearow | 15m | 3% slower | 6h 30m | 20m | 1.84e36 |
| 230 | Ekans joins | 17m | 10% slower | 6h 31m | 21m | 1.59e37 |
| 240 | Ekans becomes Arbok | 18m | 3% slower | 6h 31m | 22m | 1.64e37 |
| 250 | Pikachu joins | 18m | 2% slower | 6h 35m | 23m | 1.92e37 |
| 260 | Pikachu becomes Raichu | 20m | 4% slower | 7h 01m | 25m | 2.63e37 |
| 270 | Sandshrew joins | 21m | 5% slower | 7h 01m | 26m | 6.64e37 |
| 280 | Sandshrew becomes Sandslash | 22m | 5% slower | 7h 02m | 27m | 1.02e38 |
| 290 | Nidoran F joins | 23m | 4% slower | 7h 05m | 30m | 1.53e38 |
| 300 | Nidoran F becomes Nidorina | 25m | same | 7h 30m | 32m | 6.29e38 |
| 310 | Nidorina becomes Nidoqueen | 26m | same | 7h 30m | 35m | 5.63e38 |
| 320 | Nidoran M joins | 28m | same | 7h 32m | 38m | 1.36e39 |
| 330 | Nidoran M becomes Nidorino | 30m | same | 7h 36m | 42m | 1.72e39 |
| 340 | Nidorino becomes Nidoking | 32m | 2% slower | 8h 00m | 45m | 5.65e39 |
| 350 | Clefairy joins | 35m | 8% slower | 8h 01m | 51m | 2.48e40 |
| 360 | Clefairy becomes Clefable | 36m | 6% slower | 8h 03m | 54m | 5.38e40 |
| 370 | Vulpix joins | 37m | 6% slower | 8h 06m | 55m | 1.06e41 |
| 380 | Vulpix becomes Ninetales | 38m | 5% slower | 8h 30m | 57m | 2.14e41 |
| 390 | Jigglypuff joins | 41m | 6% slower | 8h 31m | 1h 01m | 1.81e41 |
| 400 | Jigglypuff becomes Wigglytuff | 44m | 3% slower | 8h 34m | 1h 06m | 2.32e41 |
| 410 | Zubat joins | 48m | 7% slower | 9h 01m | 1h 10m | 9.60e41 |
| 420 | Zubat becomes Golbat | 52m | 10% slower | 9h 03m | 1h 15m | 1.97e42 |
| 430 | Oddish joins | 57m | 14% slower | 9h 30m | 1h 16m | 8.18e42 |
| 440 | Oddish becomes Gloom | 58m | 11% slower | 9h 31m | 1h 16m | 1.63e43 |
| 450 | Gloom becomes Vileplume | 1h 00m | 10% slower | 9h 33m | 1h 17m | 7.23e43 |
| 460 | Paras joins | 1h 01m | 10% slower | 10h 00m | 1h 18m | 9.25e43 |
| 470 | Paras becomes Parasect | 1h 04m | 12% slower | 10h 01m | 1h 20m | 3.91e44 |
| 480 | Venonat joins | 1h 05m | 15% slower | 10h 03m | 1h 21m | 1.31e45 |
| 490 | Venonat becomes Venomoth | 1h 08m | 19% slower | 10h 30m | 1h 23m | 2.68e45 |
| 500 | Diglett joins | 1h 11m | 23% slower | 10h 31m | 1h 25m | 1.39e46 |
| 510 | Diglett becomes Dugtrio | 1h 12m | 24% slower | 10h 32m | 1h 27m | 2.67e46 |
| 520 | Meowth joins | 1h 16m | 30% slower | 11h 00m | 1h 30m | 5.71e46 |
| 530 | Meowth becomes Persian | 1h 26m | 47% slower | 11h 03m | 1h 34m | 2.48e47 |
| 540 | Psyduck joins | 1h 35m | 61% slower | 11h 30m | 1h 42m | 5.20e47 |
| 550 | Psyduck becomes Golduck | 1h 44m | 75% slower | 12h 00m | 1h 48m | 1.07e48 |
| 560 | Mankey joins | 1h 51m | 86% slower | 12h 02m | 1h 49m | 4.61e48 |
| 570 | Mankey becomes Primeape | 2h 02m | 104% slower | 12h 32m | 1h 51m | 1.49e49 |
| 580 | Growlithe joins | 2h 04m | 107% slower | 12h 36m | 1h 53m | 3.04e49 |
| 590 | Growlithe becomes Arcanine | 2h 11m | 119% slower | 13h 00m | 1h 57m | 6.84e49 |
| 600 | Poliwag joins | 3h 33m | 252% slower | 14h 31m | 2h 08m | 2.36e50 |
| 610 | Poliwag becomes Poliwhirl | 4h 07m | 306% slower | 15h 00m | 2h 13m | 5.39e50 |
| 620 | Poliwhirl becomes Poliwrath | 5h 23m | 427% slower | 16h 00m | 2h 22m | 2.39e51 |
| 630 | Abra joins | 5h 32m | 440% slower | 17h 01m | 2h 25m | 4.78e51 |
| 640 | Abra becomes Kadabra | 6h 00m | 483% slower | 18h 31m | 2h 31m | 1.46e52 |
| 650 | Kadabra becomes Alakazam | 7h 12m | 596% slower | 20h 01m | 2h 40m | 4.11e52 |
| 660 | Machop joins | 8h 14m | 692% slower | 22h 00m | 2h 47m | 1.00e53 |
| 670 | Machop becomes Machoke | 8h 46m | 734% slower | 23h 01m | 2h 57m | 2.71e53 |
| 680 | Machoke becomes Machamp | 9h 40m | 817% slower | 25h 01m | 3h 13m | 5.86e53 |
| 690 | Bellsprout joins | 14h 16m | 1241% slower | 32h 01m | 4h 05m | 1.32e54 |
| 700 | Bellsprout becomes Weepinbell | 19h 15m | 1696% slower | 33h 01m | 4h 11m | 2.31e54 |

The best player's badges: Brock at 12m, Misty at 35m, Lt. Surge at 1h 11m, Erika at 12h 16m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 66 shinies out of Kanto's 63 when it beats the Champion there, and 560 of 540 by the end of the year. It went hunting on purpose for 560; the others came while farming. The casual player had 0 by zone 700.

It bought 18826 levels and 110 moves.
