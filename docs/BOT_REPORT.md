# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **Casual**: looks at the game every 30 minutes, spends its gold and fights.

## Problems

None found.

## Worth a look

- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 103.0 days of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended 8 times: day 0.2 at zone 1510 for 73 points, day 0.3 at zone 2510 for 226 points, day 0.5 at zone 3250 for 362 points, day 1.2 at zone 4270 for 678 points, day 6.0 at zone 5240 for 1342 points, day 17.6 at zone 6750 for 2684 points, day 50.2 at zone 8320 for 5373 points, day 102.7 at zone 10250 for 10751 points.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.0 | day 0.1 | day 0.2 | day 0.2 | day 0.2 | 37% faster | 1m | 6m (Bulbasaur) |
| Johto | day 0.2 | day 0.3 | day 0.3 | day 0.3 | day 0.3 | 51% faster | 1m | 4m (Azumarill) |
| Hoenn | day 0.3 | day 0.6 | day 0.6 | day 0.6 | day 0.6 | 89% faster | 2m | 56m (Spoink) |
| Sinnoh | day 0.7 | day 1.9 | day 1.9 | day 2.2 | day 2.3 | 93% faster | 3m | 4h 08m (Buneary) |
| Unova | day 2.5 | day 8.6 | day 10.6 | day 12.8 | day 13.4 | 79% faster | 6m | 23h 40m (Roggenrola) |
| Kalos | day 13.4 | day 22.1 | day 22.8 | day 23.6 | day 23.7 | 74% faster | 3m | 25h 48m (Pancham) |
| Alola | day 23.7 | day 31.0 | day 33.8 | day 34.9 | day 35.5 | 68% faster | 2m | 29h 30m (Necrozma) |
| Galar | day 37.3 | day 56.7 | day 58.7 | day 58.7 | day 59.1 | 64% faster | 2h 10m | 43h 21m (Thievul) |
| Paldea | day 59.3 | day 74.7 | day 86.8 | day 102.9 | day 103.0 | 63% faster | 2m | 3.2 days (Pecharunt) |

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
| 190 | Rattata joins | 13m | same | 6h 01m | 18m | 1.24e35 |
| 200 | Rattata becomes Raticate | 13m | same | 6h 02m | 20m | 2.19e35 |
| 210 | Spearow joins | 14m | same | 6h 06m | 20m | 4.57e35 |
| 220 | Spearow becomes Fearow | 15m | same | 6h 30m | 20m | 1.90e36 |
| 230 | Ekans joins | 16m | same | 6h 30m | 21m | 1.86e36 |
| 240 | Ekans becomes Arbok | 17m | 5% slower | 6h 31m | 22m | 7.47e36 |
| 250 | Pikachu joins | 18m | same | 6h 31m | 23m | 8.74e36 |
| 260 | Pikachu becomes Raichu | 19m | 2% slower | 6h 32m | 24m | 1.65e37 |
| 270 | Sandshrew joins | 20m | 3% slower | 6h 34m | 25m | 4.45e37 |
| 280 | Sandshrew becomes Sandslash | 21m | 4% slower | 7h 00m | 26m | 5.20e37 |
| 290 | Nidoran F joins | 22m | 3% slower | 7h 01m | 28m | 6.92e37 |
| 300 | Nidoran F becomes Nidorina | 24m | 5% slower | 7h 02m | 31m | 1.44e38 |
| 310 | Nidorina becomes Nidoqueen | 26m | 5% slower | 7h 04m | 32m | 3.78e38 |
| 320 | Nidoran M joins | 28m | 2% slower | 7h 08m | 35m | 4.61e38 |
| 330 | Nidoran M becomes Nidorino | 30m | 3% slower | 7h 30m | 38m | 9.42e38 |
| 340 | Nidorino becomes Nidoking | 32m | 2% slower | 7h 30m | 41m | 9.27e39 |
| 350 | Clefairy joins | 32m | 2% faster | 7h 32m | 43m | 9.94e39 |
| 360 | Clefairy becomes Clefable | 34m | same | 7h 35m | 45m | 1.14e40 |
| 370 | Vulpix joins | 35m | same | 8h 00m | 46m | 3.51e40 |
| 380 | Vulpix becomes Ninetales | 37m | 3% slower | 8h 01m | 48m | 3.56e40 |
| 390 | Jigglypuff joins | 39m | 5% slower | 8h 02m | 51m | 1.02e41 |
| 400 | Jigglypuff becomes Wigglytuff | 42m | 8% slower | 8h 06m | 54m | 1.09e41 |
| 410 | Zubat joins | 45m | 7% slower | 8h 31m | 58m | 3.80e41 |
| 420 | Zubat becomes Golbat | 48m | 7% slower | 8h 33m | 1h 02m | 7.93e41 |
| 430 | Oddish joins | 50m | 6% slower | 8h 36m | 1h 05m | 7.29e41 |
| 440 | Oddish becomes Gloom | 53m | 9% slower | 8h 39m | 1h 08m | 7.39e41 |
| 450 | Gloom becomes Vileplume | 55m | 10% slower | 8h 43m | 1h 11m | 1.57e42 |
| 460 | Paras joins | 56m | 11% slower | 8h 47m | 1h 12m | 3.17e42 |
| 470 | Paras becomes Parasect | 57m | 10% slower | 8h 51m | 1h 14m | 1.01e43 |
| 480 | Venonat joins | 57m | 9% slower | 9h 00m | 1h 17m | 3.34e43 |
| 490 | Venonat becomes Venomoth | 57m | 9% slower | 9h 00m | 1h 22m | 3.38e43 |
| 500 | Diglett joins | 58m | 10% slower | 9h 00m | 1h 22m | 8.53e43 |
| 510 | Diglett becomes Dugtrio | 58m | 10% slower | 9h 01m | 1h 22m | 1.69e44 |
| 520 | Meowth joins | 58m | 10% slower | 9h 01m | 1h 22m | 8.75e43 |
| 530 | Meowth becomes Persian | 59m | 10% slower | 9h 01m | 1h 23m | 8.83e43 |
| 540 | Psyduck joins | 59m | 10% slower | 9h 02m | 1h 23m | 9.14e43 |
| 550 | Psyduck becomes Golduck | 59m | 10% slower | 9h 03m | 1h 23m | 1.92e44 |
| 560 | Mankey joins | 1h 00m | 10% slower | 9h 04m | 1h 23m | 3.95e44 |
| 570 | Mankey becomes Primeape | 1h 00m | 10% slower | 9h 05m | 1h 23m | 8.02e44 |
| 580 | Growlithe joins | 1h 00m | 10% slower | 9h 05m | 1h 23m | 1.62e45 |
| 590 | Growlithe becomes Arcanine | 1h 00m | 10% slower | 9h 06m | 1h 24m | 1.64e45 |
| 600 | Poliwag joins | 1h 00m | 10% slower | 9h 08m | 1h 24m | 4.15e44 |
| 610 | Poliwag becomes Poliwhirl | 1h 01m | 10% slower | 9h 11m | 1h 24m | 4.19e44 |
| 620 | Poliwhirl becomes Poliwrath | 1h 01m | 10% slower | 9h 14m | 1h 24m | 9.04e44 |
| 630 | Abra joins | 1h 02m | 10% slower | 9h 18m | 1h 25m | 1.81e45 |
| 640 | Abra becomes Kadabra | 1h 02m | 10% slower | 9h 22m | 1h 25m | 1.82e45 |
| 650 | Kadabra becomes Alakazam | 1h 02m | 10% slower | 9h 27m | 1h 25m | 1.91e45 |
| 660 | Machop joins | 1h 02m | 10% slower | 9h 30m | 1h 25m | 1.93e45 |
| 670 | Machop becomes Machoke | 1h 03m | 10% slower | 9h 30m | 1h 25m | 4.90e45 |
| 680 | Machoke becomes Machamp | 1h 03m | 10% slower | 9h 31m | 1h 25m | 5.20e45 |
| 690 | Bellsprout joins | 1h 04m | 10% slower | 9h 31m | 1h 26m | 5.38e45 |
| 700 | Bellsprout becomes Weepinbell | 1h 04m | 10% slower | 9h 32m | 1h 26m | 6.02e45 |

The best player's badges: Brock at 11m, Misty at 32m, Lt. Surge at 58m, Erika at 1h 03m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 9 shinies out of Kanto's 63 when it beats the Champion there, and 551 of 540 by the end of the year. It went hunting on purpose for 551; the others came while farming. The casual player had 0 by zone 700.

It bought 9033 levels and 53 moves.
