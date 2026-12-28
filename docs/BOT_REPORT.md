# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **Casual**: looks at the game every 30 minutes, spends its gold and fights.

## Problems

None found.

## Worth a look

- 1 creatures take more than 8 times as long as planned. The worst: Roggenrola (2.5 days).
- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 276.6 days of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended 9 times: day 0.3 at zone 1510 for 79 points, day 0.3 at zone 1800 for 102 points, day 0.4 at zone 2320 for 191 points, day 1.6 at zone 3000 for 374 points, day 4.6 at zone 3770 for 749 points, day 28.5 at zone 4680 for 1525 points, day 51.1 at zone 5260 for 3032 points, day 91.0 at zone 7140 for 6052 points, day 165.4 at zone 8870 for 12111 points.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.0 | day 0.2 | day 0.3 | day 0.3 | day 0.3 | same | 2m | 9m (Magikarp) |
| Johto | day 0.3 | day 0.5 | day 0.5 | day 0.6 | day 0.6 | 19% faster | 2m | 1h 05m (Donphan) |
| Hoenn | day 0.6 | day 4.5 | day 5.4 | day 5.6 | day 5.7 | 8% slower | 3m | 15h 00m (Regirock) |
| Sinnoh | day 5.8 | day 30.1 | day 31.3 | day 31.7 | day 32.0 | 121% slower | 43m | 40h 38m (Tangrowth) |
| Unova | day 34.4 | day 57.2 | day 60.0 | day 63.6 | day 64.4 | 40% slower | 19m | 2.5 days (Roggenrola) |
| Kalos | day 64.4 | day 91.7 | day 92.0 | day 92.1 | day 92.2 | 68% slower | 5h 40m | 2.4 days (Sylveon) |
| Alola | day 92.2 | day 100.1 | day 105.2 | day 110.3 | day 111.2 | 13% slower | 22m | 38h 15m (Necrozma) |
| Galar | day 111.5 | day 165.8 | day 166.2 | day 166.2 | day 166.2 | 41% slower | 5h 41m | 3.3 days (Flapple) |
| Paldea | day 166.3 | day 216.0 | day 238.2 | day 256.4 | day 276.6 | 41% slower | 2h 15m | 4.1 days (Okidogi) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 4m | same | 31m | 6m | 152 |
| 20 | Bulbasaur becomes Ivysaur | 5m | same | 1h 00m | 7m | 4.37e5 |
| 30 | Ivysaur becomes Venusaur | 5m | same | 1h 30m | 7m | 5.35e8 |
| 40 | Charmander joins | 5m | same | 1h 30m | 7m | 6.09e10 |
| 50 | Charmander becomes Charmeleon | 6m | same | 1h 31m | 8m | 3.35e12 |
| 60 | Charmeleon becomes Charizard | 6m | same | 2h 00m | 8m | 1.52e14 |
| 70 | Squirtle joins | 6m | same | 2h 01m | 8m | 1.36e16 |
| 80 | Squirtle becomes Wartortle | 6m | same | 2h 30m | 8m | 6.27e17 |
| 90 | Wartortle becomes Blastoise | 6m | same | 2h 31m | 8m | 2.75e19 |
| 100 | Caterpie joins | 6m | same | 3h 00m | 8m | 1.55e21 |
| 110 | Caterpie becomes Metapod | 7m | same | 3h 31m | 8m | 1.33e23 |
| 120 | Metapod becomes Butterfree | 7m | same | 3h 32m | 8m | 1.05e25 |
| 130 | Weedle joins | 7m | same | 4h 00m | 9m | 4.49e26 |
| 140 | Weedle becomes Kakuna | 8m | same | 4h 30m | 10m | 2.73e28 |
| 150 | Kakuna becomes Beedrill | 9m | same | 5h 00m | 12m | 2.35e30 |
| 160 | Pidgey joins | 10m | same | 5h 30m | 14m | 2.37e32 |
| 170 | Pidgey becomes Pidgeotto | 11m | same | 6h 00m | 17m | 2.30e34 |
| 180 | Pidgeotto becomes Pidgeot | 12m | same | 6h 00m | 17m | 1.02e35 |
| 190 | Rattata joins | 13m | same | 6h 01m | 19m | 1.24e35 |
| 200 | Rattata becomes Raticate | 13m | same | 6h 02m | 20m | 2.57e35 |
| 210 | Spearow joins | 14m | same | 6h 05m | 21m | 4.58e35 |
| 220 | Spearow becomes Fearow | 15m | same | 6h 10m | 22m | 1.88e36 |
| 230 | Ekans joins | 16m | same | 6h 30m | 23m | 3.53e36 |
| 240 | Ekans becomes Arbok | 16m | same | 6h 31m | 25m | 3.85e36 |
| 250 | Pikachu joins | 18m | same | 6h 31m | 26m | 1.63e37 |
| 260 | Pikachu becomes Raichu | 19m | same | 6h 34m | 28m | 2.42e37 |
| 270 | Sandshrew joins | 19m | same | 6h 37m | 29m | 5.37e37 |
| 280 | Sandshrew becomes Sandslash | 20m | same | 7h 01m | 30m | 6.08e37 |
| 290 | Nidoran F joins | 22m | same | 7h 02m | 32m | 7.15e37 |
| 300 | Nidoran F becomes Nidorina | 23m | same | 7h 03m | 34m | 2.88e38 |
| 310 | Nidorina becomes Nidoqueen | 24m | same | 7h 05m | 36m | 3.68e38 |
| 320 | Nidoran M joins | 27m | same | 7h 30m | 37m | 3.19e38 |
| 330 | Nidoran M becomes Nidorino | 29m | same | 7h 31m | 39m | 1.28e39 |
| 340 | Nidorino becomes Nidoking | 31m | same | 7h 31m | 41m | 2.94e39 |
| 350 | Clefairy joins | 33m | same | 7h 34m | 45m | 7.77e39 |
| 360 | Clefairy becomes Clefable | 34m | same | 8h 00m | 47m | 2.41e40 |
| 370 | Vulpix joins | 35m | same | 8h 01m | 48m | 4.79e40 |
| 380 | Vulpix becomes Ninetales | 36m | same | 8h 03m | 50m | 9.77e40 |
| 390 | Jigglypuff joins | 37m | same | 8h 30m | 54m | 1.08e41 |
| 400 | Jigglypuff becomes Wigglytuff | 39m | same | 8h 31m | 58m | 1.32e41 |
| 410 | Zubat joins | 42m | same | 8h 34m | 1h 02m | 2.69e41 |
| 420 | Zubat becomes Golbat | 44m | same | 9h 01m | 1h 06m | 5.59e41 |
| 430 | Oddish joins | 47m | same | 9h 03m | 1h 10m | 8.30e41 |
| 440 | Oddish becomes Gloom | 48m | same | 9h 06m | 1h 13m | 1.95e42 |
| 450 | Gloom becomes Vileplume | 50m | same | 9h 09m | 1h 16m | 2.37e42 |
| 460 | Paras joins | 50m | same | 9h 12m | 1h 18m | 4.22e42 |
| 470 | Paras becomes Parasect | 51m | same | 9h 15m | 1h 19m | 4.82e42 |
| 480 | Venonat joins | 52m | same | 9h 30m | 1h 23m | 1.01e44 |
| 490 | Venonat becomes Venomoth | 52m | same | 9h 30m | 1h 27m | 1.01e44 |
| 500 | Diglett joins | 53m | same | 9h 30m | 1h 29m | 2.60e44 |
| 510 | Diglett becomes Dugtrio | 53m | same | 9h 31m | 1h 29m | 2.41e44 |
| 520 | Meowth joins | 53m | same | 9h 31m | 1h 30m | 2.50e44 |
| 530 | Meowth becomes Persian | 53m | same | 9h 32m | 1h 30m | 2.52e44 |
| 540 | Psyduck joins | 54m | same | 9h 33m | 1h 31m | 1.29e44 |
| 550 | Psyduck becomes Golduck | 54m | same | 9h 35m | 1h 31m | 2.64e44 |
| 560 | Mankey joins | 54m | same | 9h 37m | 1h 31m | 5.53e44 |
| 570 | Mankey becomes Primeape | 54m | same | 9h 38m | 1h 32m | 5.58e44 |
| 580 | Growlithe joins | 54m | same | 9h 40m | 1h 32m | 1.13e45 |
| 590 | Growlithe becomes Arcanine | 55m | same | 9h 41m | 1h 32m | 1.14e45 |
| 600 | Poliwag joins | 55m | same | 10h 00m | 1h 33m | 5.84e44 |
| 610 | Poliwag becomes Poliwhirl | 55m | same | 10h 01m | 1h 33m | 5.92e44 |
| 620 | Poliwhirl becomes Poliwrath | 56m | same | 10h 01m | 1h 34m | 1.29e45 |
| 630 | Abra joins | 56m | same | 10h 02m | 1h 34m | 2.56e45 |
| 640 | Abra becomes Kadabra | 56m | same | 10h 02m | 1h 34m | 2.59e45 |
| 650 | Kadabra becomes Alakazam | 57m | same | 10h 03m | 1h 34m | 2.71e45 |
| 660 | Machop joins | 57m | same | 10h 04m | 1h 35m | 2.75e45 |
| 670 | Machop becomes Machoke | 57m | same | 10h 05m | 1h 35m | 7.05e45 |
| 680 | Machoke becomes Machamp | 58m | same | 10h 07m | 1h 36m | 1.49e46 |
| 690 | Bellsprout joins | 58m | same | 10h 12m | 1h 36m | 7.91e45 |
| 700 | Bellsprout becomes Weepinbell | 58m | same | 10h 30m | 1h 37m | 8.80e45 |

The best player's badges: Brock at 11m, Misty at 32m, Lt. Surge at 53m, Erika at 57m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 39 shinies out of Kanto's 63 when it beats the Champion there, and 557 of 540 by the end of the year. It went hunting on purpose for 557; the others came while farming. The casual player had 0 by zone 700.

It bought 9173 levels and 54 moves.
