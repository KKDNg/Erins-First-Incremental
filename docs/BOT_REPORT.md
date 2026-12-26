# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 10 creatures take more than 8 times as long as planned. The worst: Slowpoke (3h 30m), Buneary (2.8 days), Chingling (2.7 days), Aipom (11h 26m), Okidogi (13.0 days), Miltank (17h 05m), Mewtwo (6h 16m), Audino (3.1 days).
- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 365.9 days of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended 10 times: day 0.3 at zone 790 for 37 points, day 0.5 at zone 1020 for 45 points, day 1.1 at zone 1500 for 90 points, day 2.2 at zone 1900 for 177 points, day 4.4 at zone 2410 for 352 points, day 10.1 at zone 3210 for 708 points, day 29.8 at zone 4330 for 1422 points, day 73.6 at zone 5720 for 2841 points, day 158.2 at zone 7830 for 5747 points, day 357.0 at zone 10250 for 11423 points.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.0 | day 0.9 | day 1.3 | day 1.3 | day 1.4 | 10% slower | 5m | 6h 16m (Mewtwo) |
| Johto | day 1.4 | day 5.1 | day 5.3 | day 5.5 | day 5.7 | 10% faster | 8m | 17h 05m (Miltank) |
| Hoenn | day 5.8 | day 13.7 | day 15.8 | day 16.3 | day 17.2 | 27% faster | 6m | 23h 08m (Wailord) |
| Sinnoh | day 17.5 | day 36.0 | day 38.2 | day 39.7 | day 40.5 | 9% faster | 8m | 2.8 days (Buneary) |
| Unova | day 41.7 | day 83.3 | day 87.5 | day 89.7 | day 91.9 | 9% faster | 1h 38m | 3.1 days (Audino) |
| Kalos | day 92.1 | day 112.4 | day 115.8 | day 120.1 | day 121.1 | 4% faster | 1h 24m | 45h 37m (Spritzee) |
| Alola | day 122.8 | day 164.3 | day 167.8 | day 169.0 | day 169.7 | 23% faster | 16m | 3.9 days (Hakamo-o) |
| Galar | day 169.9 | day 203.3 | day 212.5 | day 212.5 | day 220.3 | 36% faster | 11m | 3.9 days (Basculegion) |
| Paldea | day 220.3 | day 313.1 | day 335.8 | day 345.6 | day 365.9 | 34% faster | 4m | 13.0 days (Okidogi) |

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
| 90 | Wartortle becomes Blastoise | 5m | same | 6m | 2h 30m | 8m | 8.46e19 |
| 100 | Caterpie joins | 6m | same | 6m | 3h 00m | 8m | 5.29e21 |
| 110 | Caterpie becomes Metapod | 6m | same | 6m | 3h 00m | 8m | 4.61e23 |
| 120 | Metapod becomes Butterfree | 6m | same | 7m | 3h 30m | 9m | 8.15e24 |
| 130 | Weedle joins | 7m | same | 7m | 3h 31m | 9m | 2.91e26 |
| 140 | Weedle becomes Kakuna | 7m | same | 8m | 4h 00m | 11m | 2.81e28 |
| 150 | Kakuna becomes Beedrill | 9m | 3% faster | 10m | 4h 30m | 13m | 1.17e30 |
| 160 | Pidgey joins | 10m | same | 11m | 5h 00m | 14m | 6.06e32 |
| 170 | Pidgey becomes Pidgeotto | 10m | same | 12m | 5h 31m | 18m | 1.98e35 |
| 180 | Pidgeotto becomes Pidgeot | 11m | 6% faster | 13m | 6h 00m | 18m | 4.15e35 |
| 190 | Rattata joins | 11m | 10% faster | 14m | 6h 00m | 18m | 2.38e35 |
| 200 | Rattata becomes Raticate | 13m | 12% faster | 15m | 6h 01m | 18m | 5.05e35 |
| 210 | Spearow joins | 14m | 10% faster | 16m | 6h 30m | 18m | 1.05e36 |
| 220 | Spearow becomes Fearow | 15m | 6% faster | 17m | 6h 30m | 20m | 1.19e37 |
| 230 | Ekans joins | 17m | 10% faster | 18m | 6h 32m | 22m | 5.47e36 |
| 240 | Ekans becomes Arbok | 17m | 15% faster | 21m | 7h 00m | 25m | 4.53e38 |
| 250 | Pikachu joins | 18m | 16% faster | 23m | 7h 00m | 25m | 1.17e38 |
| 260 | Pikachu becomes Raichu | 19m | 13% faster | 25m | 7h 01m | 26m | 1.70e38 |
| 270 | Sandshrew joins | 20m | 9% faster | 27m | 7h 30m | 28m | 2.30e38 |
| 280 | Sandshrew becomes Sandslash | 22m | 6% faster | 30m | 7h 30m | 31m | 2.63e39 |
| 290 | Nidoran F joins | 27m | 6% slower | 36m | 7h 30m | 35m | 5.34e39 |
| 300 | Nidoran F becomes Nidorina | 32m | 23% slower | 40m | 8h 00m | 38m | 1.11e40 |
| 310 | Nidorina becomes Nidoqueen | 37m | 30% slower | 44m | 8h 00m | 40m | 6.89e40 |
| 320 | Nidoran M joins | 42m | 27% slower | 59m | 8h 30m | 48m | 5.10e40 |
| 330 | Nidoran M becomes Nidorino | 52m | 45% slower | 1h 10m | 8h 31m | 56m | 2.56e41 |
| 340 | Nidorino becomes Nidoking | 57m | 38% slower | 1h 24m | 9h 00m | 1h 03m | 4.37e41 |
| 350 | Clefairy joins | 1h 03m | 44% slower | 1h 44m | 9h 01m | 1h 18m | 8.29e41 |
| 360 | Clefairy becomes Clefable | 1h 07m | 45% slower | 1h 48m | 9h 30m | 1h 18m | 4.01e42 |
| 370 | Vulpix joins | 1h 08m | 45% slower | 1h 50m | 9h 30m | 1h 18m | 1.47e44 |
| 380 | Vulpix becomes Ninetales | 1h 09m | 33% slower | 1h 51m | 9h 30m | 1h 19m | 7.53e43 |
| 390 | Jigglypuff joins | 1h 11m | 24% slower | 1h 53m | 10h 00m | 1h 21m | 5.29e43 |
| 400 | Jigglypuff becomes Wigglytuff | 1h 13m | 19% slower | 1h 54m | 10h 00m | 1h 23m | 1.17e44 |
| 410 | Zubat joins | 1h 15m | 21% slower | 1h 55m | 10h 01m | 1h 26m | 5.03e44 |
| 420 | Zubat becomes Golbat | 1h 18m | 25% slower | 1h 57m | 10h 30m | 1h 29m | 1.02e45 |
| 430 | Oddish joins | 1h 22m | 30% slower | 2h 01m | 10h 31m | 1h 34m | 1.74e45 |
| 440 | Oddish becomes Gloom | 1h 24m | 28% slower | 2h 05m | 11h 00m | 1h 36m | 2.87e46 |
| 450 | Gloom becomes Vileplume | 1h 26m | 28% slower | 2h 10m | 11h 01m | 1h 40m | 7.64e45 |
| 460 | Paras joins | 1h 29m | 31% slower | 2h 14m | 11h 04m | 1h 44m | 1.56e46 |
| 470 | Paras becomes Parasect | 1h 34m | 32% slower | 2h 18m | 11h 30m | 1h 49m | 5.69e46 |
| 480 | Venonat joins | 1h 38m | 33% slower | 2h 20m | 11h 31m | 1h 53m | 4.60e46 |
| 490 | Venonat becomes Venomoth | 1h 43m | 38% slower | 2h 28m | 11h 34m | 1h 56m | 1.38e47 |
| 500 | Diglett joins | 1h 45m | 36% slower | 2h 31m | 11h 37m | 1h 58m | 1.43e48 |
| 510 | Diglett becomes Dugtrio | 1h 47m | 28% slower | 2h 52m | 12h 00m | 1h 58m | 5.65e47 |
| 520 | Meowth joins | 1h 53m | 28% slower | 3h 12m | 12h 30m | 2h 02m | 1.62e48 |
| 530 | Meowth becomes Persian | 2h 03m | 31% slower | 3h 16m | 13h 00m | 2h 06m | 3.48e48 |
| 540 | Psyduck joins | 2h 17m | 36% slower | 3h 44m | 13h 30m | 2h 14m | 3.69e48 |
| 550 | Psyduck becomes Golduck | 2h 34m | 47% slower | 4h 07m | 14h 00m | 2h 19m | 7.71e48 |
| 560 | Mankey joins | 2h 44m | 51% slower | 4h 10m | 14h 00m | 2h 22m | 2.34e49 |
| 570 | Mankey becomes Primeape | 2h 54m | 51% slower | 4h 31m | 14h 31m | 2h 28m | 6.16e49 |
| 580 | Growlithe joins | 2h 58m | 48% slower | 4h 34m | 14h 33m | 2h 31m | 1.26e50 |
| 590 | Growlithe becomes Arcanine | 3h 06m | 45% slower | 4h 58m | 15h 00m | 2h 35m | 1.29e50 |
| 600 | Poliwag joins | 4h 03m | 53% slower | 7h 52m | 15h 30m | 2h 50m | 4.19e50 |
| 610 | Poliwag becomes Poliwhirl | 4h 18m | 49% slower | 9h 05m | 17h 00m | 3h 03m | 5.84e50 |
| 620 | Poliwhirl becomes Poliwrath | 4h 31m | 37% slower | 10h 31m | 17h 30m | 3h 13m | 9.73e50 |
| 630 | Abra joins | 4h 52m | 35% slower | 10h 33m | 18h 00m | 3h 17m | 2.49e51 |
| 640 | Abra becomes Kadabra | 5h 51m | 51% slower | 10h 54m | 18h 30m | 3h 22m | 7.91e51 |
| 650 | Kadabra becomes Alakazam | 6h 04m | 43% slower | 13h 24m | 19h 30m | 3h 28m | 8.22e51 |
| 660 | Machop joins | 6h 24m | 20% slower | 14h 47m | 21h 00m | 3h 37m | 1.66e52 |
| 670 | Machop becomes Machoke | 7h 44m | 27% slower | 16h 56m | 21h 30m | 3h 55m | 6.98e52 |
| 680 | Machoke becomes Machamp | 9h 04m | 35% slower | 18h 26m | 22h 31m | 4h 13m | 7.55e52 |
| 690 | Bellsprout joins | 12h 09m | 51% slower | 21h 01m | 24h 00m | 4h 43m | 1.09e53 |
| 700 | Bellsprout becomes Weepinbell | 12h 50m | 40% slower | 22h 42m | 27h 00m | 4h 47m | 2.15e53 |

The best player's badges: Brock at 15m, Misty at 1h 01m, Lt. Surge at 1h 45m, Erika at 11h 39m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 69 shinies out of Kanto's 63 when it beats the Champion there, and 569 of 540 by the end of the year. It went hunting on purpose for 569; the others came while farming. The casual player had 0 by zone 700.

It bought 14463 levels and 82 moves, and pressed skills 1300 times.
