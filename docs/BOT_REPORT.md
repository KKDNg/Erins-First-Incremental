# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 2 creatures take more than 8 times as long as planned. The worst: Slowbro (2h 15m), Umbreon (9h 10m).
- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 93.3 days of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended 9 times: day 0.3 at zone 800 for 35 points, day 0.6 at zone 1270 for 64 points, day 1.2 at zone 1680 for 118 points, day 2.4 at zone 1970 for 219 points, day 5.3 at zone 2680 for 458 points, day 9.5 at zone 3510 for 897 points, day 18.1 at zone 4700 for 1797 points, day 33.5 at zone 6190 for 3595 points, day 66.9 at zone 8210 for 7215 points.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.0 | day 0.8 | day 1.0 | day 1.1 | day 1.2 | 16% faster | 5m | 2h 47m (Pinsir) |
| Johto | day 1.2 | day 4.2 | day 4.4 | day 4.9 | day 5.1 | 11% faster | 12m | 9h 10m (Umbreon) |
| Hoenn | day 5.6 | day 10.7 | day 11.4 | day 11.8 | day 12.0 | 30% faster | 11m | 15h 27m (Castform) |
| Sinnoh | day 12.0 | day 18.9 | day 19.1 | day 19.5 | day 19.6 | 52% faster | 17m | 29h 09m (Leafeon) |
| Unova | day 19.9 | day 35.4 | day 36.3 | day 37.0 | day 37.3 | 59% faster | 50m | 27h 57m (Mienfoo) |
| Kalos | day 37.3 | day 42.3 | day 43.0 | day 44.4 | day 44.8 | 63% faster | 53m | 16h 33m (Sylveon) |
| Alola | day 45.1 | day 60.0 | day 63.2 | day 65.5 | day 66.7 | 61% faster | 1h 34m | 35h 32m (Necrozma) |
| Galar | day 67.1 | day 73.9 | day 75.3 | day 75.3 | day 76.3 | 65% faster | 13m | 18h 11m (Basculegion) |
| Paldea | day 76.3 | day 85.9 | day 88.3 | day 90.6 | day 93.3 | 75% faster | 6m | 28h 00m (Okidogi) |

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
| 100 | Caterpie joins | 6m | same | 6m | 3h 00m | 8m | 9.71e21 |
| 110 | Caterpie becomes Metapod | 6m | same | 7m | 3h 00m | 8m | 5.92e23 |
| 120 | Metapod becomes Butterfree | 6m | 2% faster | 7m | 3h 30m | 8m | 8.09e24 |
| 130 | Weedle joins | 6m | 3% faster | 7m | 4h 00m | 9m | 2.91e26 |
| 140 | Weedle becomes Kakuna | 7m | 3% faster | 8m | 4h 00m | 10m | 2.86e28 |
| 150 | Kakuna becomes Beedrill | 9m | 2% faster | 9m | 4h 30m | 12m | 1.18e30 |
| 160 | Pidgey joins | 10m | same | 10m | 5h 00m | 14m | 7.95e32 |
| 170 | Pidgey becomes Pidgeotto | 10m | same | 11m | 5h 30m | 16m | 3.42e35 |
| 180 | Pidgeotto becomes Pidgeot | 11m | same | 12m | 5h 30m | 16m | 3.74e35 |
| 190 | Rattata joins | 11m | same | 13m | 6h 00m | 17m | 1.64e35 |
| 200 | Rattata becomes Raticate | 13m | 3% slower | 14m | 6h 00m | 18m | 3.54e35 |
| 210 | Spearow joins | 15m | 5% slower | 15m | 6h 01m | 19m | 7.35e35 |
| 220 | Spearow becomes Fearow | 16m | same | 16m | 6h 30m | 21m | 1.04e37 |
| 230 | Ekans joins | 17m | 4% slower | 19m | 6h 30m | 24m | 7.24e36 |
| 240 | Ekans becomes Arbok | 19m | 10% slower | 21m | 6h 31m | 24m | 2.33e37 |
| 250 | Pikachu joins | 21m | 17% slower | 23m | 7h 00m | 24m | 2.06e39 |
| 260 | Pikachu becomes Raichu | 21m | 11% slower | 24m | 7h 00m | 26m | 2.10e39 |
| 270 | Sandshrew joins | 22m | 5% slower | 25m | 7h 00m | 27m | 5.39e38 |
| 280 | Sandshrew becomes Sandslash | 23m | 5% slower | 27m | 7h 01m | 30m | 8.42e38 |
| 290 | Nidoran F joins | 27m | same | 33m | 7h 30m | 36m | 1.28e39 |
| 300 | Nidoran F becomes Nidorina | 31m | 5% faster | 35m | 7h 30m | 41m | 2.35e40 |
| 310 | Nidorina becomes Nidoqueen | 33m | 10% faster | 38m | 7h 32m | 42m | 9.71e39 |
| 320 | Nidoran M joins | 41m | 2% faster | 46m | 8h 00m | 44m | 6.57e40 |
| 330 | Nidoran M becomes Nidorino | 46m | 11% faster | 1h 01m | 8h 30m | 46m | 1.61e41 |
| 340 | Nidorino becomes Nidoking | 52m | 9% faster | 1h 14m | 8h 30m | 50m | 5.08e41 |
| 350 | Clefairy joins | 1h 03m | same | 1h 27m | 9h 00m | 52m | 5.99e41 |
| 360 | Clefairy becomes Clefable | 1h 09m | 4% slower | 1h 29m | 9h 00m | 55m | 1.19e43 |
| 370 | Vulpix joins | 1h 10m | 2% slower | 1h 30m | 9h 00m | 58m | 2.42e43 |
| 380 | Vulpix becomes Ninetales | 1h 11m | 3% slower | 1h 30m | 9h 01m | 58m | 5.01e43 |
| 390 | Jigglypuff joins | 1h 12m | 2% slower | 1h 32m | 9h 30m | 59m | 5.51e44 |
| 400 | Jigglypuff becomes Wigglytuff | 1h 13m | same | 1h 33m | 9h 30m | 1h 00m | 1.22e45 |
| 410 | Zubat joins | 1h 15m | same | 1h 35m | 9h 32m | 1h 01m | 2.43e44 |
| 420 | Zubat becomes Golbat | 1h 17m | same | 1h 37m | 10h 00m | 1h 02m | 5.43e45 |
| 430 | Oddish joins | 1h 21m | 2% faster | 1h 40m | 10h 00m | 1h 04m | 1.22e45 |
| 440 | Oddish becomes Gloom | 1h 23m | same | 1h 42m | 10h 30m | 1h 05m | 1.83e46 |
| 450 | Gloom becomes Vileplume | 1h 26m | same | 1h 44m | 10h 30m | 1h 06m | 7.49e45 |
| 460 | Paras joins | 1h 28m | 2% faster | 1h 48m | 10h 32m | 1h 08m | 1.05e47 |
| 470 | Paras becomes Parasect | 1h 30m | 4% faster | 1h 51m | 11h 00m | 1h 09m | 3.47e46 |
| 480 | Venonat joins | 1h 32m | 5% faster | 1h 53m | 11h 00m | 1h 10m | 2.49e47 |
| 490 | Venonat becomes Venomoth | 1h 35m | 8% faster | 1h 55m | 11h 01m | 1h 12m | 9.43e46 |
| 500 | Diglett joins | 1h 37m | 8% faster | 1h 56m | 11h 02m | 1h 14m | 1.94e47 |
| 510 | Diglett becomes Dugtrio | 1h 43m | 4% faster | 1h 58m | 11h 04m | 1h 14m | 4.85e47 |
| 520 | Meowth joins | 1h 53m | same | 2h 09m | 11h 30m | 1h 17m | 1.83e48 |
| 530 | Meowth becomes Persian | 2h 03m | same | 2h 18m | 12h 00m | 1h 21m | 3.85e48 |
| 540 | Psyduck joins | 2h 18m | same | 2h 33m | 12h 30m | 1h 26m | 4.37e48 |
| 550 | Psyduck becomes Golduck | 2h 29m | 3% faster | 2h 53m | 12h 32m | 1h 31m | 8.57e48 |
| 560 | Mankey joins | 2h 36m | 5% faster | 2h 54m | 12h 34m | 1h 32m | 1.42e49 |
| 570 | Mankey becomes Primeape | 2h 42m | 7% faster | 3h 17m | 13h 00m | 1h 35m | 5.04e49 |
| 580 | Growlithe joins | 2h 47m | 6% faster | 3h 19m | 13h 01m | 1h 36m | 2.07e50 |
| 590 | Growlithe becomes Arcanine | 2h 53m | 7% faster | 3h 22m | 13h 30m | 1h 39m | 3.21e50 |
| 600 | Poliwag joins | 3h 24m | 16% faster | 4h 39m | 14h 00m | 1h 55m | 3.48e50 |
| 610 | Poliwag becomes Poliwhirl | 3h 34m | 17% faster | 5h 13m | 14h 30m | 2h 10m | 4.86e50 |
| 620 | Poliwhirl becomes Poliwrath | 4h 05m | 10% faster | 5h 52m | 15h 00m | 2h 15m | 3.06e51 |
| 630 | Abra joins | 4h 09m | 15% faster | 5h 54m | 15h 30m | 2h 16m | 6.19e51 |
| 640 | Abra becomes Kadabra | 4h 19m | 26% faster | 6h 38m | 16h 00m | 2h 19m | 4.21e51 |
| 650 | Kadabra becomes Alakazam | 4h 44m | 22% faster | 8h 00m | 17h 00m | 2h 24m | 8.86e51 |
| 660 | Machop joins | 5h 05m | 21% faster | 8h 06m | 17h 30m | 2h 36m | 1.83e52 |
| 670 | Machop becomes Machoke | 5h 40m | 27% faster | 8h 43m | 18h 00m | 2h 46m | 6.40e52 |
| 680 | Machoke becomes Machamp | 5h 56m | 35% faster | 9h 24m | 19h 30m | 2h 55m | 6.76e52 |
| 690 | Bellsprout joins | 7h 58m | 34% faster | 12h 16m | 21h 30m | 3h 32m | 1.23e53 |
| 700 | Bellsprout becomes Weepinbell | 8h 13m | 36% faster | 13h 14m | 22h 30m | 3h 37m | 2.60e53 |

The best player's badges: Brock at 15m, Misty at 1h 02m, Lt. Surge at 1h 43m, Erika at 7h 53m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 67 shinies out of Kanto's 63 when it beats the Champion there, and 566 of 540 by the end of the year. It went hunting on purpose for 566; the others came while farming. The casual player had 0 by zone 700.

It bought 14879 levels and 83 moves, and pressed skills 911 times.
