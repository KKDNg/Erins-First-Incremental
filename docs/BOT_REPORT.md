# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 8 creatures take more than 8 times as long as planned. The worst: Landorus (8.4 days), Krabby (2h 41m), Meloetta (4.6 days), Tornadus (4.0 days), Tauros (3h 37m), Tapu Fini (5.5 days), Guzzlord (5.7 days), Pecharunt (8.8 days).
- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 329.6 days of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended 7 times: day 0.1 at zone 511 for 11 points, day 0.3 at zone 980 for 30 points, day 0.7 at zone 1280 for 45 points, day 1.6 at zone 1950 for 86 points, day 7.5 at zone 3130 for 175 points, day 43.9 at zone 5120 for 366 points, day 174.9 at zone 7990 for 714 points.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.0 | day 0.9 | day 1.1 | day 1.2 | day 1.3 | same | 4m | 3h 37m (Tauros) |
| Johto | day 1.3 | day 3.4 | day 4.5 | day 4.8 | day 5.4 | 29% slower | 8m | 10h 41m (Celebi) |
| Hoenn | day 5.6 | day 12.9 | day 17.3 | day 18.2 | day 19.5 | 10% slower | 21m | 23h 52m (Latias) |
| Sinnoh | day 19.6 | day 30.7 | day 35.5 | day 40.9 | day 43.6 | 14% slower | 38m | 31h 14m (Uxie) |
| Unova | day 43.9 | day 54.6 | day 85.2 | day 90.4 | day 94.9 | 7% slower | 1h 17m | 8.4 days (Landorus) |
| Kalos | day 96.0 | day 120.3 | day 127.3 | day 128.6 | day 131.2 | 7% slower | 2h 20m | 3.1 days (Hoopa) |
| Alola | day 131.4 | day 182.4 | day 195.3 | day 196.5 | day 198.2 | 14% slower | 3h 45m | 5.7 days (Guzzlord) |
| Galar | day 198.9 | day 223.2 | day 241.6 | day 241.6 | day 249.4 | same | 2h 47m | 6.7 days (Basculegion) |
| Paldea | day 249.4 | day 298.7 | day 321.7 | day 321.8 | day 329.6 | 9% faster | 6m | 8.8 days (Pecharunt) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | No skills | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 5m | same | 5m | 1h 00m | 8m | 407 |
| 20 | Bulbasaur becomes Ivysaur | 6m | 5% faster | 6m | 1h 01m | 9m | 7.84e5 |
| 30 | Ivysaur becomes Venusaur | 6m | 7% faster | 6m | 1h 30m | 9m | 2.68e8 |
| 40 | Charmander joins | 6m | 7% faster | 6m | 1h 30m | 9m | 3.16e9 |
| 50 | Charmander becomes Charmeleon | 6m | 7% faster | 6m | 2h 00m | 9m | 1.77e11 |
| 60 | Charmeleon becomes Charizard | 6m | 8% faster | 6m | 2h 00m | 9m | 4.46e12 |
| 70 | Squirtle joins | 6m | 8% faster | 7m | 2h 30m | 9m | 3.57e14 |
| 80 | Squirtle becomes Wartortle | 6m | 8% faster | 7m | 2h 30m | 9m | 9.49e15 |
| 90 | Wartortle becomes Blastoise | 6m | 8% faster | 7m | 3h 00m | 9m | 4.75e17 |
| 100 | Caterpie joins | 6m | 8% faster | 7m | 3h 00m | 10m | 1.01e19 |
| 110 | Caterpie becomes Metapod | 7m | 8% faster | 7m | 3h 30m | 10m | 1.32e20 |
| 120 | Metapod becomes Butterfree | 7m | 8% faster | 8m | 3h 30m | 10m | 4.81e21 |
| 130 | Weedle joins | 8m | 9% faster | 8m | 4h 00m | 11m | 1.65e23 |
| 140 | Weedle becomes Kakuna | 8m | 6% faster | 9m | 4h 30m | 11m | 3.27e24 |
| 150 | Kakuna becomes Beedrill | 10m | 4% faster | 11m | 5h 00m | 13m | 1.00e26 |
| 160 | Pidgey joins | 11m | 4% faster | 12m | 5h 30m | 15m | 8.28e27 |
| 170 | Pidgey becomes Pidgeotto | 14m | same | 15m | 6h 00m | 18m | 1.10e29 |
| 180 | Pidgeotto becomes Pidgeot | 15m | same | 16m | 6h 00m | 18m | 5.81e29 |
| 190 | Rattata joins | 16m | same | 17m | 6h 02m | 19m | 2.38e30 |
| 200 | Rattata becomes Raticate | 17m | same | 18m | 6h 04m | 19m | 1.29e31 |
| 210 | Spearow joins | 18m | 2% slower | 18m | 6h 30m | 20m | 6.51e30 |
| 220 | Spearow becomes Fearow | 19m | 4% slower | 19m | 6h 30m | 21m | 1.40e31 |
| 230 | Ekans joins | 19m | 4% slower | 20m | 6h 31m | 22m | 6.06e31 |
| 240 | Ekans becomes Arbok | 20m | 3% slower | 21m | 6h 33m | 23m | 1.22e32 |
| 250 | Pikachu joins | 21m | same | 22m | 6h 37m | 24m | 2.57e32 |
| 260 | Pikachu becomes Raichu | 22m | same | 23m | 7h 00m | 25m | 5.30e32 |
| 270 | Sandshrew joins | 22m | same | 23m | 7h 00m | 25m | 1.13e33 |
| 280 | Sandshrew becomes Sandslash | 23m | same | 24m | 7h 01m | 26m | 1.18e33 |
| 290 | Nidoran F joins | 25m | same | 26m | 7h 04m | 28m | 1.23e33 |
| 300 | Nidoran F becomes Nidorina | 27m | 3% faster | 28m | 7h 30m | 29m | 2.63e33 |
| 310 | Nidorina becomes Nidoqueen | 28m | 4% faster | 28m | 7h 30m | 30m | 1.02e34 |
| 320 | Nidoran M joins | 30m | 5% faster | 31m | 7h 34m | 32m | 1.11e34 |
| 330 | Nidoran M becomes Nidorino | 32m | 3% faster | 34m | 8h 00m | 34m | 2.53e34 |
| 340 | Nidorino becomes Nidoking | 33m | same | 35m | 8h 00m | 36m | 4.93e34 |
| 350 | Clefairy joins | 37m | 2% slower | 39m | 8h 03m | 37m | 2.63e35 |
| 360 | Clefairy becomes Clefable | 38m | same | 41m | 8h 30m | 38m | 5.47e35 |
| 370 | Vulpix joins | 39m | same | 41m | 8h 31m | 38m | 1.22e36 |
| 380 | Vulpix becomes Ninetales | 40m | same | 42m | 8h 32m | 39m | 1.24e36 |
| 390 | Jigglypuff joins | 42m | 4% slower | 44m | 9h 00m | 41m | 2.69e36 |
| 400 | Jigglypuff becomes Wigglytuff | 44m | 4% slower | 46m | 9h 01m | 43m | 2.68e36 |
| 410 | Zubat joins | 46m | 7% slower | 48m | 9h 03m | 45m | 5.90e36 |
| 420 | Zubat becomes Golbat | 48m | 7% slower | 51m | 9h 30m | 48m | 1.23e37 |
| 430 | Oddish joins | 53m | 11% slower | 56m | 9h 31m | 52m | 1.48e37 |
| 440 | Oddish becomes Gloom | 58m | 11% slower | 1h 05m | 9h 35m | 56m | 3.47e37 |
| 450 | Gloom becomes Vileplume | 1h 05m | 15% slower | 1h 09m | 10h 00m | 1h 01m | 6.67e37 |
| 460 | Paras joins | 1h 08m | 16% slower | 1h 14m | 10h 02m | 1h 05m | 2.44e38 |
| 470 | Paras becomes Parasect | 1h 14m | 18% slower | 1h 26m | 10h 30m | 1h 10m | 4.92e38 |
| 480 | Venonat joins | 1h 18m | 18% slower | 1h 29m | 10h 31m | 1h 13m | 6.09e38 |
| 490 | Venonat becomes Venomoth | 1h 24m | 19% slower | 1h 33m | 10h 34m | 1h 19m | 1.33e39 |
| 500 | Diglett joins | 1h 28m | 22% slower | 1h 36m | 10h 37m | 1h 22m | 2.57e39 |
| 510 | Diglett becomes Dugtrio | 1h 34m | 21% slower | 1h 45m | 11h 01m | 1h 27m | 5.26e39 |
| 520 | Meowth joins | 1h 44m | 19% slower | 2h 06m | 11h 30m | 1h 46m | 1.50e40 |
| 530 | Meowth becomes Persian | 1h 59m | 28% slower | 2h 21m | 12h 00m | 1h 47m | 3.09e40 |
| 540 | Psyduck joins | 2h 19m | 30% slower | 2h 49m | 12h 30m | 1h 50m | 7.28e40 |
| 550 | Psyduck becomes Golduck | 2h 34m | 23% slower | 3h 16m | 13h 00m | 1h 52m | 7.97e40 |
| 560 | Mankey joins | 2h 39m | 22% slower | 3h 18m | 13h 30m | 1h 53m | 3.05e41 |
| 570 | Mankey becomes Primeape | 2h 59m | 28% slower | 3h 33m | 14h 00m | 1h 55m | 6.31e41 |
| 580 | Growlithe joins | 3h 04m | 27% slower | 3h 35m | 14h 02m | 1h 56m | 1.24e42 |
| 590 | Growlithe becomes Arcanine | 3h 19m | 30% slower | 3h 59m | 14h 30m | 1h 57m | 2.55e42 |
| 600 | Poliwag joins | 4h 22m | 14% slower | 5h 25m | 15h 00m | 2h 04m | 3.37e42 |
| 610 | Poliwag becomes Poliwhirl | 4h 52m | 11% slower | 6h 28m | 15h 30m | 2h 08m | 6.79e42 |
| 620 | Poliwhirl becomes Poliwrath | 5h 34m | 14% slower | 7h 16m | 16h 30m | 2h 13m | 1.67e43 |
| 630 | Abra joins | 5h 40m | 14% slower | 7h 19m | 17h 00m | 2h 15m | 3.14e43 |
| 640 | Abra becomes Kadabra | 6h 11m | 9% slower | 8h 31m | 17h 30m | 2h 19m | 6.31e43 |
| 650 | Kadabra becomes Alakazam | 7h 08m | 11% slower | 9h 28m | 18h 30m | 2h 24m | 1.45e44 |
| 660 | Machop joins | 7h 56m | 10% slower | 10h 58m | 19h 30m | 2h 29m | 3.04e44 |
| 670 | Machop becomes Machoke | 9h 06m | 11% slower | 12h 25m | 20h 30m | 2h 34m | 6.35e44 |
| 680 | Machoke becomes Machamp | 10h 06m | 10% slower | 14h 43m | 22h 00m | 2h 40m | 1.40e45 |
| 690 | Bellsprout joins | 11h 45m | 11% slower | 16h 02m | 23h 30m | 2h 50m | 2.15e45 |
| 700 | Bellsprout becomes Weepinbell | 12h 48m | 20% slower | 18h 11m | 24h 30m | 2h 53m | 3.98e45 |

The best player's badges: Brock at 17m, Misty at 37m, Lt. Surge at 1h 39m, Erika at 11h 40m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 65 shinies out of Kanto's 63 when it beats the Champion there, and 560 of 540 by the end of the year. It went hunting on purpose for 560; the others came while farming. The casual player had 1 by zone 700.

It bought 13963 levels and 91 moves, and pressed skills 1339 times.
