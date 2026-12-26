# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 11 creatures take more than 8 times as long as planned. The worst: Reshiram (14.1 days), Breloom (24h 51m), Regigigas (3.0 days), Uxie (2.9 days), Drowzee (2h 44m), Ceruledge (10.0 days), Sylveon (5.3 days), Slowking (10h 03m).
- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 377.2 days of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended 9 times: day 0.4 at zone 960 for 51 points, day 0.6 at zone 1130 for 52 points, day 1.5 at zone 1670 for 120 points, day 2.7 at zone 1990 for 223 points, day 5.9 at zone 2680 for 447 points, day 13.6 at zone 3600 for 896 points, day 35.2 at zone 4870 for 1795 points, day 81.8 at zone 6430 for 3599 points, day 231.7 at zone 7880 for 7242 points.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.0 | day 0.8 | day 1.0 | day 1.2 | day 1.4 | 12% slower | 4m | 2h 44m (Drowzee) |
| Johto | day 1.4 | day 3.9 | day 4.3 | day 5.1 | day 5.6 | same | 8m | 10h 03m (Slowking) |
| Hoenn | day 5.9 | day 15.0 | day 15.7 | day 15.8 | day 16.7 | 21% faster | 11m | 24h 51m (Breloom) |
| Sinnoh | day 16.7 | day 29.2 | day 38.1 | day 39.3 | day 39.4 | 14% faster | 9m | 3.0 days (Regigigas) |
| Unova | day 40.0 | day 67.2 | day 103.1 | day 105.0 | day 114.3 | 20% slower | 1h 36m | 14.1 days (Reshiram) |
| Kalos | day 114.3 | day 168.7 | day 178.8 | day 194.1 | day 195.4 | 52% slower | 4m | 5.3 days (Sylveon) |
| Alola | day 197.3 | day 235.9 | day 238.3 | day 240.8 | day 241.8 | 32% slower | 7m | 3.4 days (Tapu Fini) |
| Galar | day 241.8 | day 276.3 | day 282.2 | day 282.2 | day 284.0 | 12% slower | 6m | 6.8 days (Applin) |
| Paldea | day 284.1 | day 362.5 | day 369.9 | day 369.9 | day 377.2 | same | 3m | 10.0 days (Ceruledge) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | No skills | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 4m | 13% faster | 4m | 31m | 6m | 152 |
| 20 | Bulbasaur becomes Ivysaur | 5m | 13% faster | 5m | 1h 00m | 7m | 3.27e6 |
| 30 | Ivysaur becomes Venusaur | 5m | 13% faster | 5m | 1h 00m | 7m | 1.94e9 |
| 40 | Charmander joins | 5m | 13% faster | 5m | 1h 30m | 7m | 2.23e11 |
| 50 | Charmander becomes Charmeleon | 5m | 13% faster | 6m | 1h 30m | 7m | 1.60e12 |
| 60 | Charmeleon becomes Charizard | 5m | 12% faster | 6m | 1h 30m | 8m | 7.79e13 |
| 70 | Squirtle joins | 5m | 12% faster | 6m | 2h 00m | 8m | 1.73e16 |
| 80 | Squirtle becomes Wartortle | 5m | 12% faster | 6m | 2h 00m | 8m | 8.86e17 |
| 90 | Wartortle becomes Blastoise | 5m | 12% faster | 6m | 2h 30m | 8m | 4.69e19 |
| 100 | Caterpie joins | 6m | 12% faster | 6m | 2h 30m | 8m | 1.52e21 |
| 110 | Caterpie becomes Metapod | 6m | 12% faster | 6m | 3h 00m | 8m | 8.84e22 |
| 120 | Metapod becomes Butterfree | 6m | 11% faster | 7m | 3h 01m | 8m | 2.07e24 |
| 130 | Weedle joins | 6m | 12% faster | 7m | 3h 30m | 9m | 6.02e25 |
| 140 | Weedle becomes Kakuna | 7m | 11% faster | 8m | 4h 00m | 10m | 3.03e27 |
| 150 | Kakuna becomes Beedrill | 8m | 12% faster | 9m | 4h 30m | 11m | 1.27e29 |
| 160 | Pidgey joins | 9m | 12% faster | 10m | 4h 30m | 12m | 8.84e30 |
| 170 | Pidgey becomes Pidgeotto | 10m | 7% faster | 11m | 5h 00m | 14m | 2.79e33 |
| 180 | Pidgeotto becomes Pidgeot | 10m | 7% faster | 12m | 5h 30m | 14m | 6.51e33 |
| 190 | Rattata joins | 11m | 7% faster | 12m | 5h 30m | 14m | 1.36e34 |
| 200 | Rattata becomes Raticate | 12m | 5% faster | 12m | 5h 30m | 14m | 2.88e34 |
| 210 | Spearow joins | 12m | 4% faster | 13m | 5h 31m | 15m | 6.32e34 |
| 220 | Spearow becomes Fearow | 14m | 2% faster | 13m | 5h 33m | 15m | 6.82e34 |
| 230 | Ekans joins | 15m | same | 14m | 6h 00m | 16m | 7.73e35 |
| 240 | Ekans becomes Arbok | 15m | 3% faster | 15m | 6h 00m | 17m | 2.90e36 |
| 250 | Pikachu joins | 16m | 2% slower | 15m | 6h 00m | 18m | 1.49e36 |
| 260 | Pikachu becomes Raichu | 18m | 4% slower | 17m | 6h 02m | 20m | 3.30e36 |
| 270 | Sandshrew joins | 18m | 2% slower | 17m | 6h 04m | 20m | 1.31e37 |
| 280 | Sandshrew becomes Sandslash | 19m | same | 18m | 6h 30m | 20m | 1.37e37 |
| 290 | Nidoran F joins | 20m | 3% slower | 19m | 6h 31m | 21m | 6.12e37 |
| 300 | Nidoran F becomes Nidorina | 22m | 4% slower | 22m | 6h 33m | 24m | 6.20e37 |
| 310 | Nidorina becomes Nidoqueen | 24m | 3% slower | 24m | 7h 00m | 26m | 1.24e38 |
| 320 | Nidoran M joins | 27m | 3% faster | 30m | 7h 00m | 32m | 6.05e38 |
| 330 | Nidoran M becomes Nidorino | 32m | 5% faster | 34m | 7h 01m | 38m | 1.15e39 |
| 340 | Nidorino becomes Nidoking | 35m | 6% faster | 36m | 7h 03m | 42m | 1.15e39 |
| 350 | Clefairy joins | 43m | same | 46m | 7h 30m | 43m | 3.00e39 |
| 360 | Clefairy becomes Clefable | 44m | same | 51m | 7h 31m | 43m | 1.39e40 |
| 370 | Vulpix joins | 46m | 2% slower | 52m | 7h 32m | 43m | 2.81e40 |
| 380 | Vulpix becomes Ninetales | 48m | 4% slower | 54m | 8h 00m | 43m | 4.59e41 |
| 390 | Jigglypuff joins | 52m | 2% slower | 58m | 8h 30m | 44m | 2.45e41 |
| 400 | Jigglypuff becomes Wigglytuff | 55m | 3% faster | 1h 06m | 8h 32m | 46m | 2.75e41 |
| 410 | Zubat joins | 1h 01m | 4% faster | 1h 11m | 9h 00m | 49m | 8.46e41 |
| 420 | Zubat becomes Golbat | 1h 03m | 16% faster | 1h 17m | 9h 01m | 51m | 1.74e42 |
| 430 | Oddish joins | 1h 09m | 19% faster | 1h 31m | 9h 30m | 57m | 1.88e42 |
| 440 | Oddish becomes Gloom | 1h 18m | 14% faster | 1h 38m | 10h 00m | 1h 01m | 5.97e42 |
| 450 | Gloom becomes Vileplume | 1h 23m | 13% faster | 1h 47m | 10h 01m | 1h 04m | 1.27e43 |
| 460 | Paras joins | 1h 31m | 10% faster | 2h 07m | 10h 30m | 1h 07m | 9.65e42 |
| 470 | Paras becomes Parasect | 1h 38m | 9% faster | 2h 10m | 10h 30m | 1h 10m | 4.33e43 |
| 480 | Venonat joins | 1h 42m | 9% faster | 2h 13m | 10h 31m | 1h 13m | 5.53e43 |
| 490 | Venonat becomes Venomoth | 1h 47m | 9% faster | 2h 27m | 10h 32m | 1h 16m | 1.13e44 |
| 500 | Diglett joins | 1h 53m | 7% faster | 2h 29m | 10h 33m | 1h 18m | 4.40e44 |
| 510 | Diglett becomes Dugtrio | 1h 58m | 9% faster | 2h 32m | 10h 36m | 1h 18m | 7.41e44 |
| 520 | Meowth joins | 2h 08m | 18% faster | 3h 12m | 11h 00m | 1h 22m | 3.90e44 |
| 530 | Meowth becomes Persian | 2h 13m | 17% faster | 3h 19m | 11h 30m | 1h 26m | 3.97e44 |
| 540 | Psyduck joins | 2h 28m | 12% faster | 4h 02m | 12h 00m | 1h 33m | 6.17e44 |
| 550 | Psyduck becomes Golduck | 2h 44m | 9% faster | 4h 43m | 12h 30m | 1h 37m | 6.44e44 |
| 560 | Mankey joins | 2h 51m | 6% faster | 4h 45m | 12h 31m | 1h 38m | 1.80e45 |
| 570 | Mankey becomes Primeape | 3h 04m | 5% faster | 4h 47m | 13h 00m | 1h 41m | 1.83e45 |
| 580 | Growlithe joins | 3h 14m | 4% faster | 4h 48m | 13h 02m | 1h 44m | 5.32e45 |
| 590 | Growlithe becomes Arcanine | 3h 24m | 2% faster | 4h 50m | 13h 06m | 1h 48m | 7.19e45 |
| 600 | Poliwag joins | 4h 22m | same | 6h 32m | 14h 00m | 2h 02m | 8.14e45 |
| 610 | Poliwag becomes Poliwhirl | 4h 37m | 2% faster | 7h 51m | 14h 30m | 2h 05m | 1.22e46 |
| 620 | Poliwhirl becomes Poliwrath | 5h 14m | 7% slower | 9h 10m | 15h 00m | 2h 09m | 3.60e46 |
| 630 | Abra joins | 5h 25m | 8% slower | 9h 13m | 15h 30m | 2h 11m | 5.25e46 |
| 640 | Abra becomes Kadabra | 5h 42m | 11% slower | 9h 15m | 16h 00m | 2h 14m | 5.40e46 |
| 650 | Kadabra becomes Alakazam | 5h 58m | 5% slower | 10h 29m | 16h 30m | 2h 17m | 7.97e46 |
| 660 | Machop joins | 6h 09m | 4% slower | 11h 04m | 17h 00m | 2h 21m | 1.66e47 |
| 670 | Machop becomes Machoke | 6h 19m | 3% slower | 11h 33m | 17h 30m | 2h 27m | 2.47e47 |
| 680 | Machoke becomes Machamp | 7h 11m | 14% slower | 13h 47m | 18h 30m | 2h 34m | 7.26e47 |
| 690 | Bellsprout joins | 8h 45m | 19% slower | 15h 44m | 19h 30m | 2h 56m | 7.29e47 |
| 700 | Bellsprout becomes Weepinbell | 9h 40m | 28% slower | 18h 18m | 20h 30m | 3h 00m | 1.05e48 |

The best player's badges: Brock at 15m, Misty at 43m, Lt. Surge at 1h 58m, Erika at 8h 40m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 64 shinies out of Kanto's 63 when it beats the Champion there, and 558 of 540 by the end of the year. It went hunting on purpose for 558; the others came while farming. The casual player had 0 by zone 700.

It bought 11995 levels and 73 moves, and pressed skills 1081 times.
