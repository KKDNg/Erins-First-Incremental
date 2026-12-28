# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **Casual**: looks at the game every 30 minutes, spends its gold and fights.

## Problems

None found.

## Worth a look

- 4 creatures take more than 8 times as long as planned. The worst: Surskit (21h 34m), Bellossom (8h 41m), Kirlia (18h 21m), Clamperl (27h 11m).
- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 363.4 days of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended 13 times: day 0.1 at zone 650 for 21 points, day 0.1 at zone 660 for 21 points, day 0.2 at zone 960 for 42 points, day 0.8 at zone 1420 for 87 points, day 1.9 at zone 1820 for 174 points, day 4.2 at zone 2340 for 363 points, day 8.1 at zone 2830 for 711 points, day 15.5 at zone 3660 for 1420 points, day 31.3 at zone 4430 for 2839 points, day 54.6 at zone 5260 for 5679 points, day 102.5 at zone 6330 for 11360 points, day 194.6 at zone 8260 for 22720 points, day 347.4 at zone 9590 for 45438 points.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.0 | day 0.7 | day 1.2 | day 1.2 | day 1.2 | 33% faster | 3m | 3h 55m (Aerodactyl) |
| Johto | day 1.3 | day 4.7 | day 4.9 | day 5.1 | day 5.3 | 6% faster | 13m | 8h 41m (Bellossom) |
| Hoenn | day 5.4 | day 16.5 | day 17.0 | day 18.2 | day 18.8 | same | 34m | 27h 11m (Clamperl) |
| Sinnoh | day 18.8 | day 35.4 | day 39.8 | day 42.0 | day 43.5 | 8% slower | 1h 15m | 32h 47m (Cherrim) |
| Unova | day 45.7 | day 104.5 | day 105.1 | day 106.4 | day 106.4 | 19% slower | 4h 43m | 2.9 days (Frillish) |
| Kalos | day 106.4 | day 115.9 | day 118.3 | day 124.0 | day 124.7 | 4% slower | 2h 13m | 34h 12m (Sylveon) |
| Alola | day 125.5 | day 164.8 | day 171.4 | day 188.9 | day 190.1 | 7% slower | 5h 22m | 2.9 days (Toxapex) |
| Galar | day 191.2 | day 228.5 | day 248.6 | day 254.8 | day 256.4 | same | 7h 19m | 3.2 days (Sneasler) |
| Paldea | day 260.3 | day 350.5 | day 354.1 | day 362.0 | day 363.4 | 22% slower | 3h 14m | 6.6 days (Armarouge) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 4m | 5% faster | 30m | 6m | 61 |
| 20 | Bulbasaur becomes Ivysaur | 5m | 6% faster | 1h 00m | 7m | 48,694 |
| 30 | Ivysaur becomes Venusaur | 5m | 7% faster | 1h 00m | 7m | 6.24e6 |
| 40 | Charmander joins | 5m | 7% faster | 1h 00m | 7m | 9.49e7 |
| 50 | Charmander becomes Charmeleon | 5m | 7% faster | 1h 01m | 7m | 6.35e8 |
| 60 | Charmeleon becomes Charizard | 5m | 6% faster | 1h 30m | 7m | 1.25e10 |
| 70 | Squirtle joins | 5m | 6% faster | 1h 30m | 7m | 1.28e11 |
| 80 | Squirtle becomes Wartortle | 6m | 7% faster | 1h 30m | 7m | 7.10e11 |
| 90 | Wartortle becomes Blastoise | 6m | 7% faster | 1h 30m | 8m | 5.63e12 |
| 100 | Caterpie joins | 6m | 9% faster | 1h 31m | 8m | 4.52e13 |
| 110 | Caterpie becomes Metapod | 6m | 10% faster | 2h 01m | 8m | 5.75e14 |
| 120 | Metapod becomes Butterfree | 6m | 12% faster | 2h 01m | 8m | 5.95e15 |
| 130 | Weedle joins | 6m | 17% faster | 2h 01m | 8m | 4.82e16 |
| 140 | Weedle becomes Kakuna | 6m | 25% faster | 2h 01m | 8m | 5.03e17 |
| 150 | Kakuna becomes Beedrill | 6m | 34% faster | 2h 02m | 8m | 3.85e18 |
| 160 | Pidgey joins | 6m | 39% faster | 2h 30m | 8m | 1.90e19 |
| 170 | Pidgey becomes Pidgeotto | 7m | 44% faster | 2h 30m | 8m | 2.31e20 |
| 180 | Pidgeotto becomes Pidgeot | 7m | 46% faster | 2h 30m | 8m | 1.13e21 |
| 190 | Rattata joins | 7m | 48% faster | 2h 30m | 9m | 5.18e21 |
| 200 | Rattata becomes Raticate | 7m | 50% faster | 2h 31m | 9m | 2.34e22 |
| 210 | Spearow joins | 7m | 52% faster | 3h 00m | 9m | 2.47e23 |
| 220 | Spearow becomes Fearow | 7m | 55% faster | 3h 00m | 9m | 1.14e24 |
| 230 | Ekans joins | 7m | 59% faster | 3h 00m | 9m | 5.20e24 |
| 240 | Ekans becomes Arbok | 7m | 59% faster | 3h 00m | 9m | 2.28e25 |
| 250 | Pikachu joins | 7m | 60% faster | 3h 01m | 9m | 1.35e26 |
| 260 | Pikachu becomes Raichu | 7m | 62% faster | 3h 03m | 9m | 1.18e27 |
| 270 | Sandshrew joins | 8m | 63% faster | 3h 30m | 9m | 5.27e27 |
| 280 | Sandshrew becomes Sandslash | 8m | 65% faster | 3h 30m | 9m | 2.27e28 |
| 290 | Nidoran F joins | 8m | 67% faster | 3h 30m | 10m | 5.17e28 |
| 300 | Nidoran F becomes Nidorina | 8m | 68% faster | 3h 31m | 10m | 2.29e29 |
| 310 | Nidorina becomes Nidoqueen | 8m | 69% faster | 3h 34m | 10m | 1.94e30 |
| 320 | Nidoran M joins | 8m | 71% faster | 4h 01m | 10m | 4.16e30 |
| 330 | Nidoran M becomes Nidorino | 8m | 72% faster | 4h 01m | 10m | 1.80e31 |
| 340 | Nidorino becomes Nidoking | 9m | 73% faster | 4h 02m | 10m | 3.92e32 |
| 350 | Clefairy joins | 9m | 75% faster | 4h 30m | 10m | 3.53e33 |
| 360 | Clefairy becomes Clefable | 9m | 75% faster | 4h 30m | 11m | 8.09e33 |
| 370 | Vulpix joins | 9m | 75% faster | 4h 30m | 11m | 6.82e34 |
| 380 | Vulpix becomes Ninetales | 9m | 76% faster | 4h 31m | 11m | 2.85e35 |
| 390 | Jigglypuff joins | 10m | 77% faster | 5h 00m | 11m | 1.02e36 |
| 400 | Jigglypuff becomes Wigglytuff | 10m | 78% faster | 5h 00m | 11m | 7.66e36 |
| 410 | Zubat joins | 10m | 79% faster | 5h 01m | 12m | 3.07e37 |
| 420 | Zubat becomes Golbat | 10m | 80% faster | 5h 31m | 12m | 5.50e38 |
| 430 | Oddish joins | 10m | 82% faster | 5h 31m | 12m | 2.50e39 |
| 440 | Oddish becomes Gloom | 11m | 82% faster | 5h 31m | 12m | 8.56e40 |
| 450 | Gloom becomes Vileplume | 11m | 82% faster | 5h 33m | 13m | 9.18e40 |
| 460 | Paras joins | 11m | 82% faster | 6h 00m | 13m | 1.89e41 |
| 470 | Paras becomes Parasect | 11m | 82% faster | 6h 00m | 14m | 8.05e41 |
| 480 | Venonat joins | 12m | 82% faster | 6h 01m | 14m | 1.79e42 |
| 490 | Venonat becomes Venomoth | 12m | 82% faster | 6h 30m | 15m | 4.07e42 |
| 500 | Diglett joins | 14m | 80% faster | 6h 30m | 16m | 4.03e43 |
| 510 | Diglett becomes Dugtrio | 14m | 80% faster | 6h 31m | 17m | 2.91e44 |
| 520 | Meowth joins | 15m | 80% faster | 7h 01m | 19m | 6.15e44 |
| 530 | Meowth becomes Persian | 17m | 81% faster | 7h 01m | 21m | 1.09e46 |
| 540 | Psyduck joins | 18m | 81% faster | 7h 30m | 25m | 1.14e46 |
| 550 | Psyduck becomes Golduck | 27m | 74% faster | 8h 01m | 28m | 5.20e46 |
| 560 | Mankey joins | 30m | 73% faster | 8h 02m | 32m | 4.14e47 |
| 570 | Mankey becomes Primeape | 35m | 71% faster | 8h 30m | 40m | 1.69e48 |
| 580 | Growlithe joins | 43m | 66% faster | 8h 32m | 43m | 7.31e48 |
| 590 | Growlithe becomes Arcanine | 1h 16m | 43% faster | 9h 00m | 50m | 6.11e49 |
| 600 | Poliwag joins | 2h 11m | 38% faster | 10h 30m | 1h 07m | 2.60e50 |
| 610 | Poliwag becomes Poliwhirl | 3h 22m | 18% faster | 12h 00m | 1h 13m | 1.28e51 |
| 620 | Poliwhirl becomes Poliwrath | 5h 12m | 3% faster | 13h 30m | 1h 23m | 5.97e51 |
| 630 | Abra joins | 7h 53m | 42% slower | 15h 00m | 1h 29m | 1.98e52 |
| 640 | Abra becomes Kadabra | 12h 25m | 107% slower | 17h 30m | 1h 41m | 2.06e53 |
| 650 | Kadabra becomes Alakazam | 20h 21m | 182% slower | 24h 01m | 2h 41m | 1.06e54 |
| 660 | Machop joins | 29h 16m | 255% slower | 33h 31m | 3h 17m | 4.81e54 |
| 670 | Machop becomes Machoke | 37h 06m | 323% slower | 45h 00m | 3h 18m | 2.85e55 |
| 680 | Machoke becomes Machamp | 44h 50m | 364% slower | 2.2 days | 3h 21m | 5.79e55 |

The best player's badges: Brock at 7m, Misty at 9m, Lt. Surge at 14m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 66 shinies out of Kanto's 63 when it beats the Champion there, and 564 of 540 by the end of the year. It went hunting on purpose for 564; the others came while farming. The casual player had 0 by zone 700.

It bought 26335 levels and 120 moves.
