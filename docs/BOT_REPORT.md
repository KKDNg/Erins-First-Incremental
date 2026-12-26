# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 3 creatures take more than 8 times as long as planned. The worst: Genesect (5.1 days), Meloetta (4.0 days), Enamorus (7.2 days).
- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 197.8 days of perfect play. The plan is a year, quick at first and slower and slower: Pokémon number N in about 0.09 x N x N seconds. It ascended 8 times: day 0.2 at zone 790 for 29 points, day 0.3 at zone 844 for 31 points, day 0.7 at zone 1450 for 63 points, day 1.6 at zone 2050 for 125 points, day 7.0 at zone 3240 for 252 points, day 21.8 at zone 4700 for 505 points, day 68.4 at zone 6610 for 1026 points, day 180.0 at zone 9840 for 2039 points.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.0 | day 0.6 | day 0.9 | day 1.1 | day 1.2 | 11% faster | 4m | 3h 44m (Zapdos) |
| Johto | day 1.2 | day 3.0 | day 3.9 | day 4.2 | day 4.5 | 17% faster | 8m | 8h 35m (Celebi) |
| Hoenn | day 4.7 | day 10.9 | day 14.1 | day 14.9 | day 15.8 | 19% faster | 17m | 18h 39m (Torkoal) |
| Sinnoh | day 16.0 | day 23.8 | day 25.1 | day 26.3 | day 26.8 | 38% faster | 33m | 41h 48m (Leafeon) |
| Unova | day 26.9 | day 35.5 | day 63.7 | day 64.2 | day 67.6 | 29% faster | 1h 01m | 5.1 days (Genesect) |
| Kalos | day 68.4 | day 72.6 | day 73.6 | day 73.9 | day 74.3 | 43% faster | 8m | 22h 35m (Fletchling) |
| Alola | day 74.3 | day 84.9 | day 96.8 | day 98.5 | day 100.2 | 49% faster | 17m | 3.0 days (Necrozma) |
| Galar | day 100.9 | day 126.7 | day 146.5 | day 146.5 | day 155.3 | 38% faster | 4h 50m | 7.2 days (Enamorus) |
| Paldea | day 155.3 | day 190.1 | day 196.4 | day 196.4 | day 197.8 | 40% faster | 6m | 3.8 days (Great Tusk) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | No skills | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 5m | same | 5m | 1h 00m | 8m | 407 |
| 20 | Bulbasaur becomes Ivysaur | 6m | same | 6m | 1h 01m | 9m | 7.84e5 |
| 30 | Ivysaur becomes Venusaur | 6m | same | 6m | 1h 30m | 9m | 2.68e8 |
| 40 | Charmander joins | 6m | same | 6m | 1h 30m | 9m | 3.16e9 |
| 50 | Charmander becomes Charmeleon | 6m | same | 6m | 2h 00m | 9m | 1.77e11 |
| 60 | Charmeleon becomes Charizard | 6m | same | 6m | 2h 00m | 9m | 4.46e12 |
| 70 | Squirtle joins | 6m | same | 7m | 2h 30m | 9m | 3.29e14 |
| 80 | Squirtle becomes Wartortle | 6m | same | 7m | 2h 30m | 9m | 9.39e15 |
| 90 | Wartortle becomes Blastoise | 6m | same | 7m | 3h 00m | 9m | 4.72e17 |
| 100 | Caterpie joins | 6m | same | 7m | 3h 00m | 10m | 9.37e18 |
| 110 | Caterpie becomes Metapod | 7m | same | 7m | 3h 30m | 10m | 1.32e20 |
| 120 | Metapod becomes Butterfree | 7m | same | 8m | 3h 30m | 10m | 4.78e21 |
| 130 | Weedle joins | 8m | same | 8m | 4h 00m | 11m | 1.66e23 |
| 140 | Weedle becomes Kakuna | 8m | same | 9m | 4h 30m | 11m | 3.29e24 |
| 150 | Kakuna becomes Beedrill | 10m | same | 11m | 5h 00m | 13m | 1.00e26 |
| 160 | Pidgey joins | 11m | same | 12m | 5h 30m | 15m | 8.28e27 |
| 170 | Pidgey becomes Pidgeotto | 14m | same | 15m | 6h 00m | 18m | 1.10e29 |
| 180 | Pidgeotto becomes Pidgeot | 15m | same | 16m | 6h 00m | 18m | 5.81e29 |
| 190 | Rattata joins | 16m | same | 17m | 6h 02m | 19m | 2.38e30 |
| 200 | Rattata becomes Raticate | 17m | same | 18m | 6h 04m | 19m | 1.29e31 |
| 210 | Spearow joins | 18m | same | 18m | 6h 30m | 20m | 6.51e30 |
| 220 | Spearow becomes Fearow | 19m | same | 19m | 6h 30m | 21m | 1.44e31 |
| 230 | Ekans joins | 20m | same | 20m | 6h 31m | 22m | 6.06e31 |
| 240 | Ekans becomes Arbok | 20m | same | 21m | 6h 33m | 23m | 1.22e32 |
| 250 | Pikachu joins | 21m | same | 22m | 6h 37m | 24m | 2.58e32 |
| 260 | Pikachu becomes Raichu | 22m | same | 23m | 7h 00m | 25m | 5.30e32 |
| 270 | Sandshrew joins | 22m | same | 23m | 7h 00m | 25m | 1.13e33 |
| 280 | Sandshrew becomes Sandslash | 23m | same | 24m | 7h 01m | 26m | 1.18e33 |
| 290 | Nidoran F joins | 25m | same | 26m | 7h 04m | 27m | 1.23e33 |
| 300 | Nidoran F becomes Nidorina | 26m | same | 28m | 7h 30m | 29m | 2.63e33 |
| 310 | Nidorina becomes Nidoqueen | 27m | same | 29m | 7h 30m | 30m | 5.21e33 |
| 320 | Nidoran M joins | 30m | same | 32m | 7h 32m | 32m | 1.11e34 |
| 330 | Nidoran M becomes Nidorino | 32m | same | 35m | 7h 35m | 34m | 2.53e34 |
| 340 | Nidorino becomes Nidoking | 33m | same | 36m | 7h 38m | 36m | 4.84e34 |
| 350 | Clefairy joins | 37m | same | 39m | 8h 00m | 37m | 2.63e35 |
| 360 | Clefairy becomes Clefable | 38m | same | 41m | 8h 01m | 38m | 5.45e35 |
| 370 | Vulpix joins | 38m | same | 42m | 8h 03m | 38m | 1.23e36 |
| 380 | Vulpix becomes Ninetales | 39m | same | 43m | 8h 05m | 39m | 1.24e36 |
| 390 | Jigglypuff joins | 42m | same | 45m | 8h 30m | 41m | 2.70e36 |
| 400 | Jigglypuff becomes Wigglytuff | 44m | same | 47m | 8h 32m | 43m | 2.68e36 |
| 410 | Zubat joins | 46m | same | 48m | 9h 00m | 45m | 5.90e36 |
| 420 | Zubat becomes Golbat | 48m | same | 51m | 9h 01m | 48m | 2.50e37 |
| 430 | Oddish joins | 53m | same | 58m | 9h 30m | 52m | 2.99e37 |
| 440 | Oddish becomes Gloom | 57m | same | 1h 03m | 9h 31m | 56m | 3.02e37 |
| 450 | Gloom becomes Vileplume | 1h 01m | 5% faster | 1h 08m | 9h 35m | 1h 01m | 6.58e37 |
| 460 | Paras joins | 1h 07m | 2% faster | 1h 15m | 10h 00m | 1h 05m | 1.55e38 |
| 470 | Paras becomes Parasect | 1h 11m | 4% faster | 1h 26m | 10h 02m | 1h 10m | 4.90e38 |
| 480 | Venonat joins | 1h 14m | 4% faster | 1h 29m | 10h 05m | 1h 13m | 6.19e38 |
| 490 | Venonat becomes Venomoth | 1h 21m | 3% faster | 1h 33m | 10h 30m | 1h 19m | 1.33e39 |
| 500 | Diglett joins | 1h 25m | 4% faster | 1h 36m | 10h 31m | 1h 21m | 2.58e39 |
| 510 | Diglett becomes Dugtrio | 1h 30m | 4% faster | 1h 45m | 10h 34m | 1h 27m | 5.31e39 |
| 520 | Meowth joins | 1h 40m | 4% faster | 2h 05m | 11h 01m | 1h 31m | 1.47e40 |
| 530 | Meowth becomes Persian | 1h 50m | 8% faster | 2h 21m | 11h 30m | 1h 32m | 3.07e40 |
| 540 | Psyduck joins | 2h 12m | 5% faster | 2h 49m | 12h 00m | 1h 32m | 6.98e40 |
| 550 | Psyduck becomes Golduck | 2h 28m | 4% faster | 3h 09m | 12h 30m | 1h 32m | 1.44e41 |
| 560 | Mankey joins | 2h 33m | 4% faster | 3h 11m | 13h 00m | 1h 32m | 3.05e41 |
| 570 | Mankey becomes Primeape | 2h 48m | 6% faster | 3h 27m | 13h 30m | 1h 32m | 6.16e41 |
| 580 | Growlithe joins | 2h 53m | 6% faster | 3h 29m | 13h 32m | 1h 32m | 1.23e42 |
| 590 | Growlithe becomes Arcanine | 3h 13m | 3% faster | 3h 53m | 14h 00m | 1h 32m | 2.61e42 |
| 600 | Poliwag joins | 4h 11m | 4% faster | 4h 59m | 14h 30m | 1h 33m | 3.16e42 |
| 610 | Poliwag becomes Poliwhirl | 4h 47m | same | 5h 49m | 15h 01m | 1h 34m | 6.80e42 |
| 620 | Poliwhirl becomes Poliwrath | 5h 30m | same | 6h 46m | 16h 00m | 1h 36m | 1.67e43 |
| 630 | Abra joins | 5h 35m | same | 6h 49m | 16h 30m | 1h 38m | 3.14e43 |
| 640 | Abra becomes Kadabra | 6h 07m | same | 7h 46m | 17h 00m | 1h 42m | 6.31e43 |
| 650 | Kadabra becomes Alakazam | 7h 03m | same | 8h 41m | 18h 00m | 1h 45m | 1.45e44 |
| 660 | Machop joins | 7h 51m | same | 10h 03m | 19h 00m | 1h 52m | 3.04e44 |
| 670 | Machop becomes Machoke | 9h 02m | same | 11h 23m | 20h 00m | 2h 06m | 6.35e44 |
| 680 | Machoke becomes Machamp | 9h 55m | same | 13h 13m | 21h 30m | 2h 11m | 1.39e45 |
| 690 | Bellsprout joins | 11h 36m | same | 14h 37m | 23h 30m | 2h 32m | 2.15e45 |
| 700 | Bellsprout becomes Weepinbell | 12h 34m | same | 16h 55m | 24h 00m | 2h 38m | 3.96e45 |

The best player's badges: Brock at 17m, Misty at 37m, Lt. Surge at 1h 35m, Erika at 11h 31m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 65 shinies out of Kanto's 63 when it beats the Champion there, and 560 of 540 by the end of the year. It went hunting on purpose for 560; the others came while farming. The casual player had 0 by zone 700.

It bought 13889 levels and 91 moves, and pressed skills 1291 times.
