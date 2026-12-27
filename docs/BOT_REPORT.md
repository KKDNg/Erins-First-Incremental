# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 2 creatures take more than 8 times as long as planned. The worst: Sunflora (10h 29m), Chingling (39h 41m).
- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 133.4 days of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended 10 times: day 0.3 at zone 820 for 41 points, day 0.4 at zone 1020 for 44 points, day 1.0 at zone 1680 for 107 points, day 1.9 at zone 1920 for 192 points, day 4.1 at zone 2510 for 384 points, day 8.1 at zone 3380 for 770 points, day 17.0 at zone 4330 for 1541 points, day 32.5 at zone 5400 for 3081 points, day 61.0 at zone 7200 for 6160 points, day 120.1 at zone 8970 for 12322 points.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.0 | day 0.7 | day 0.8 | day 0.9 | day 0.9 | 21% faster | 3m | 1h 43m (Magneton) |
| Johto | day 0.9 | day 3.4 | day 3.7 | day 4.1 | day 4.9 | 3% faster | 12m | 10h 29m (Sunflora) |
| Hoenn | day 5.0 | day 9.9 | day 10.7 | day 11.1 | day 11.7 | 3% faster | 13m | 17h 27m (Solrock) |
| Sinnoh | day 11.8 | day 21.2 | day 22.4 | day 23.3 | day 23.7 | 21% slower | 27m | 39h 41m (Chingling) |
| Unova | day 24.5 | day 40.7 | day 42.4 | day 43.8 | day 44.4 | 19% slower | 1h 20m | 44h 59m (Sewaddle) |
| Kalos | day 44.5 | day 58.8 | day 63.8 | day 64.8 | day 65.1 | 45% slower | 3h 10m | 3.0 days (Hoopa) |
| Alola | day 65.3 | day 77.3 | day 81.1 | day 83.0 | day 84.1 | 26% slower | 1h 05m | 44h 21m (Necrozma) |
| Galar | day 84.3 | day 119.3 | day 122.4 | day 122.4 | day 123.3 | 62% slower | 5h 12m | 2.3 days (Spectrier) |
| Paldea | day 123.3 | day 130.0 | day 131.2 | day 131.9 | day 133.4 | 43% slower | 3m | 25h 58m (Okidogi) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | No skills | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 4m | same | 4m | 31m | 6m | 152 |
| 20 | Bulbasaur becomes Ivysaur | 5m | same | 5m | 1h 00m | 7m | 3.51e6 |
| 30 | Ivysaur becomes Venusaur | 5m | same | 5m | 1h 00m | 7m | 4.33e9 |
| 40 | Charmander joins | 5m | same | 5m | 1h 30m | 7m | 4.93e11 |
| 50 | Charmander becomes Charmeleon | 5m | same | 6m | 1h 30m | 8m | 3.42e12 |
| 60 | Charmeleon becomes Charizard | 5m | same | 6m | 2h 00m | 8m | 1.57e14 |
| 70 | Squirtle joins | 5m | same | 6m | 2h 00m | 8m | 5.64e16 |
| 80 | Squirtle becomes Wartortle | 5m | same | 6m | 2h 00m | 8m | 1.50e18 |
| 90 | Wartortle becomes Blastoise | 5m | same | 6m | 2h 30m | 8m | 8.15e19 |
| 100 | Caterpie joins | 6m | same | 6m | 3h 00m | 8m | 9.58e21 |
| 110 | Caterpie becomes Metapod | 6m | same | 7m | 3h 00m | 8m | 5.87e23 |
| 120 | Metapod becomes Butterfree | 6m | same | 7m | 3h 30m | 8m | 1.08e25 |
| 130 | Weedle joins | 6m | same | 7m | 4h 00m | 9m | 2.77e26 |
| 140 | Weedle becomes Kakuna | 7m | same | 8m | 4h 00m | 10m | 2.81e28 |
| 150 | Kakuna becomes Beedrill | 9m | same | 9m | 4h 30m | 12m | 9.91e29 |
| 160 | Pidgey joins | 10m | same | 10m | 5h 00m | 14m | 7.84e32 |
| 170 | Pidgey becomes Pidgeotto | 10m | same | 11m | 6h 00m | 16m | 3.43e35 |
| 180 | Pidgeotto becomes Pidgeot | 11m | same | 12m | 6h 00m | 16m | 3.89e35 |
| 190 | Rattata joins | 11m | same | 12m | 6h 00m | 17m | 1.74e35 |
| 200 | Rattata becomes Raticate | 13m | same | 13m | 6h 01m | 18m | 3.76e35 |
| 210 | Spearow joins | 15m | same | 14m | 6h 04m | 19m | 7.80e35 |
| 220 | Spearow becomes Fearow | 16m | same | 15m | 6h 30m | 22m | 1.39e37 |
| 230 | Ekans joins | 17m | same | 15m | 6h 30m | 22m | 4.01e36 |
| 240 | Ekans becomes Arbok | 19m | same | 17m | 6h 32m | 22m | 8.67e36 |
| 250 | Pikachu joins | 21m | same | 18m | 7h 00m | 24m | 1.11e39 |
| 260 | Pikachu becomes Raichu | 21m | same | 20m | 7h 00m | 26m | 1.23e39 |
| 270 | Sandshrew joins | 22m | 2% slower | 21m | 7h 00m | 28m | 5.34e38 |
| 280 | Sandshrew becomes Sandslash | 23m | same | 24m | 7h 30m | 30m | 9.83e38 |
| 290 | Nidoran F joins | 26m | 4% faster | 29m | 7h 31m | 34m | 1.24e39 |
| 300 | Nidoran F becomes Nidorina | 35m | 16% slower | 33m | 8h 00m | 37m | 1.88e40 |
| 310 | Nidorina becomes Nidoqueen | 40m | 21% slower | 36m | 8h 00m | 40m | 1.29e40 |
| 320 | Nidoran M joins | 45m | 10% slower | 47m | 8h 30m | 45m | 8.02e40 |
| 330 | Nidoran M becomes Nidorino | 51m | 10% slower | 58m | 9h 00m | 51m | 1.62e41 |
| 340 | Nidorino becomes Nidoking | 57m | 10% slower | 1h 10m | 9h 00m | 57m | 3.92e41 |
| 350 | Clefairy joins | 1h 05m | 4% slower | 1h 23m | 9h 30m | 1h 12m | 8.29e41 |
| 360 | Clefairy becomes Clefable | 1h 09m | same | 1h 26m | 10h 00m | 1h 13m | 9.56e42 |
| 370 | Vulpix joins | 1h 09m | same | 1h 27m | 10h 00m | 1h 13m | 1.88e44 |
| 380 | Vulpix becomes Ninetales | 1h 10m | same | 1h 28m | 10h 00m | 1h 13m | 7.50e43 |
| 390 | Jigglypuff joins | 1h 12m | same | 1h 29m | 10h 01m | 1h 14m | 5.28e43 |
| 400 | Jigglypuff becomes Wigglytuff | 1h 14m | same | 1h 31m | 10h 30m | 1h 15m | 1.17e44 |
| 410 | Zubat joins | 1h 15m | same | 1h 34m | 10h 30m | 1h 16m | 2.43e44 |
| 420 | Zubat becomes Golbat | 1h 18m | same | 1h 35m | 10h 32m | 1h 17m | 1.04e45 |
| 430 | Oddish joins | 1h 20m | same | 1h 41m | 11h 00m | 1h 19m | 1.18e45 |
| 440 | Oddish becomes Gloom | 1h 23m | same | 1h 43m | 11h 02m | 1h 21m | 3.45e45 |
| 450 | Gloom becomes Vileplume | 1h 25m | same | 1h 46m | 11h 30m | 1h 24m | 7.47e45 |
| 460 | Paras joins | 1h 28m | same | 1h 48m | 11h 30m | 1h 26m | 1.56e46 |
| 470 | Paras becomes Parasect | 1h 30m | same | 2h 00m | 11h 32m | 1h 29m | 3.15e46 |
| 480 | Venonat joins | 1h 33m | same | 2h 03m | 11h 35m | 1h 30m | 4.42e46 |
| 490 | Venonat becomes Venomoth | 1h 35m | same | 2h 07m | 12h 00m | 1h 33m | 1.87e47 |
| 500 | Diglett joins | 1h 36m | same | 2h 10m | 12h 00m | 1h 34m | 7.83e47 |
| 510 | Diglett becomes Dugtrio | 1h 38m | 5% faster | 2h 14m | 12h 02m | 1h 34m | 6.60e47 |
| 520 | Meowth joins | 1h 42m | 9% faster | 2h 17m | 12h 30m | 1h 37m | 2.22e48 |
| 530 | Meowth becomes Persian | 1h 47m | 13% faster | 2h 36m | 13h 00m | 1h 41m | 4.69e48 |
| 540 | Psyduck joins | 1h 58m | 14% faster | 2h 51m | 13h 30m | 1h 45m | 5.23e48 |
| 550 | Psyduck becomes Golduck | 2h 08m | 14% faster | 2h 57m | 14h 00m | 1h 49m | 3.18e49 |
| 560 | Mankey joins | 2h 13m | 15% faster | 3h 00m | 14h 31m | 1h 52m | 4.35e49 |
| 570 | Mankey becomes Primeape | 2h 19m | 14% faster | 3h 40m | 15h 00m | 1h 56m | 9.30e49 |
| 580 | Growlithe joins | 2h 25m | 13% faster | 3h 43m | 15h 01m | 1h 58m | 1.64e50 |
| 590 | Growlithe becomes Arcanine | 2h 34m | 11% faster | 3h 56m | 15h 30m | 2h 01m | 1.68e50 |
| 600 | Poliwag joins | 3h 02m | 11% faster | 5h 32m | 16h 00m | 2h 15m | 2.81e50 |
| 610 | Poliwag becomes Poliwhirl | 3h 46m | 5% slower | 5h 52m | 16h 30m | 2h 18m | 7.72e50 |
| 620 | Poliwhirl becomes Poliwrath | 3h 57m | 3% faster | 6h 52m | 17h 00m | 2h 21m | 1.23e51 |
| 630 | Abra joins | 4h 13m | same | 6h 55m | 18h 00m | 2h 23m | 3.33e51 |
| 640 | Abra becomes Kadabra | 4h 53m | 13% slower | 8h 04m | 18h 30m | 2h 27m | 1.01e52 |
| 650 | Kadabra becomes Alakazam | 5h 33m | 17% slower | 9h 21m | 19h 00m | 2h 32m | 1.09e52 |
| 660 | Machop joins | 5h 53m | 16% slower | 10h 54m | 19h 30m | 2h 44m | 2.17e52 |
| 670 | Machop becomes Machoke | 6h 31m | 15% slower | 12h 06m | 20h 00m | 2h 55m | 9.56e52 |
| 680 | Machoke becomes Machamp | 7h 18m | 23% slower | 12h 44m | 21h 30m | 3h 04m | 1.10e53 |
| 690 | Bellsprout joins | 8h 09m | 2% slower | 16h 06m | 22h 30m | 3h 35m | 1.16e53 |
| 700 | Bellsprout becomes Weepinbell | 8h 24m | 2% slower | 17h 09m | 23h 31m | 3h 40m | 2.21e53 |

The best player's badges: Brock at 15m, Misty at 1h 04m, Lt. Surge at 1h 39m, Erika at 8h 18m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 66 shinies out of Kanto's 63 when it beats the Champion there, and 565 of 540 by the end of the year. It went hunting on purpose for 565; the others came while farming. The casual player had 0 by zone 700.

It bought 15482 levels and 92 moves, and pressed skills 981 times.
