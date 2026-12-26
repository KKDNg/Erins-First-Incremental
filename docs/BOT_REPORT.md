# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 2 creatures take more than 8 times as long as planned. The worst: Poltchageist (6.0 days), Meloetta (3.7 days).
- Never more than 1% of the damage: Beedrill, Pidgeot, Raticate, Fearow, Arbok, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect.

## The whole journey (Year)

It takes 364.6 days of perfect play. The plan is a year: creature number N in about N minutes.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.1 | day 5.2 | day 7.1 | day 7.2 | day 7.9 | same | 13m | 9h 59m (Mew) |
| Johto | day 8.6 | day 15.9 | day 20.2 | day 21.0 | day 21.8 | same | 47m | 24h 53m (Tyranitar) |
| Hoenn | day 22.2 | day 47.6 | day 48.8 | day 50.0 | day 51.8 | same | 2h 56m | 33h 34m (Meditite) |
| Sinnoh | day 51.8 | day 62.4 | day 77.2 | day 80.8 | day 84.5 | same | 1h 17m | 45h 42m (Phione) |
| Unova | day 85.7 | day 126.9 | day 139.4 | day 143.8 | day 146.2 | same | 4h 09m | 3.7 days (Meloetta) |
| Kalos | day 146.2 | day 171.6 | day 177.2 | day 179.5 | day 180.5 | same | 1h 34m | 2.4 days (Sylveon) |
| Alola | day 181.5 | day 210.3 | day 221.2 | day 224.1 | day 227.4 | same | 7h 18m | 3.4 days (Type: Null) |
| Galar | day 228.8 | day 276.5 | day 279.0 | day 283.1 | day 284.5 | same | 8h 02m | 2.5 days (Silicobra) |
| Paldea | day 284.5 | day 339.9 | day 348.0 | day 354.6 | day 364.6 | same | 1h 25m | 6.0 days (Poltchageist) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | No skills | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 4m | same | 4m | 1h 00m | 8m | 211 |
| 20 | Bulbasaur becomes Ivysaur | 5m | same | 6m | 1h 30m | 9m | 3,505 |
| 30 | Ivysaur becomes Venusaur | 6m | same | 6m | 1h 30m | 10m | 88,587 |
| 40 | Charmander joins | 7m | same | 7m | 2h 00m | 11m | 1.40e6 |
| 50 | Charmander becomes Charmeleon | 8m | same | 8m | 2h 00m | 12m | 2.65e7 |
| 60 | Charmeleon becomes Charizard | 9m | same | 9m | 2h 30m | 13m | 3.17e8 |
| 70 | Squirtle joins | 9m | same | 9m | 2h 30m | 14m | 6.91e9 |
| 80 | Squirtle becomes Wartortle | 10m | same | 10m | 3h 00m | 15m | 2.85e11 |
| 90 | Wartortle becomes Blastoise | 10m | same | 12m | 3h 30m | 16m | 7.28e11 |
| 100 | Caterpie joins | 12m | same | 14m | 4h 00m | 19m | 6.46e12 |
| 110 | Caterpie becomes Metapod | 15m | same | 19m | 4h 30m | 23m | 1.07e14 |
| 120 | Metapod becomes Butterfree | 20m | same | 25m | 5h 00m | 28m | 2.20e15 |
| 130 | Weedle joins | 34m | 18% slower | 38m | 5h 30m | 36m | 2.31e16 |
| 140 | Weedle becomes Kakuna | 40m | same | 48m | 6h 00m | 49m | 3.67e17 |
| 150 | Kakuna becomes Beedrill | 55m | 12% slower | 1h 09m | 6h 30m | 1h 03m | 7.23e18 |
| 160 | Pidgey joins | 1h 26m | 39% slower | 1h 34m | 8h 00m | 1h 39m | 2.53e20 |
| 170 | Pidgey becomes Pidgeotto | 1h 50m | 34% slower | 2h 07m | 9h 00m | 2h 09m | 1.41e21 |
| 180 | Pidgeotto becomes Pidgeot | 1h 55m | 23% slower | 2h 13m | 9h 30m | 2h 19m | 2.37e21 |
| 190 | Rattata joins | 2h 02m | 20% slower | 2h 21m | 10h 00m | 2h 29m | 1.44e22 |
| 200 | Rattata becomes Raticate | 2h 07m | 20% slower | 2h 31m | 10h 30m | 2h 35m | 2.07e22 |
| 210 | Spearow joins | 2h 12m | 21% slower | 2h 35m | 10h 31m | 2h 42m | 3.27e22 |
| 220 | Spearow becomes Fearow | 2h 18m | 21% slower | 2h 45m | 11h 00m | 2h 48m | 6.80e22 |
| 230 | Ekans joins | 2h 26m | 22% slower | 2h 56m | 11h 30m | 2h 55m | 1.21e23 |
| 240 | Ekans becomes Arbok | 2h 36m | 21% slower | 3h 09m | 11h 31m | 3h 05m | 1.42e23 |
| 250 | Pikachu joins | 2h 46m | 24% slower | 3h 24m | 12h 00m | 3h 15m | 3.03e23 |
| 260 | Pikachu becomes Raichu | 2h 56m | 27% slower | 3h 58m | 12h 30m | 3h 27m | 6.76e23 |
| 270 | Sandshrew joins | 3h 06m | 29% slower | 4h 00m | 12h 31m | 3h 37m | 1.44e24 |
| 280 | Sandshrew becomes Sandslash | 3h 22m | 35% slower | 4h 03m | 13h 00m | 3h 59m | 2.49e24 |
| 290 | Nidoran F joins | 3h 42m | 40% slower | 4h 23m | 13h 30m | 4h 06m | 4.59e24 |
| 300 | Nidoran F becomes Nidorina | 3h 52m | 43% slower | 4h 33m | 13h 33m | 4h 13m | 1.13e25 |
| 310 | Nidorina becomes Nidoqueen | 4h 02m | 47% slower | 4h 36m | 14h 00m | 4h 17m | 3.43e25 |
| 320 | Nidoran M joins | 4h 19m | 50% slower | 4h 59m | 14h 30m | 4h 26m | 4.12e25 |
| 330 | Nidoran M becomes Nidorino | 4h 39m | 56% slower | 5h 27m | 15h 00m | 4h 32m | 8.55e25 |
| 340 | Nidorino becomes Nidoking | 4h 49m | 58% slower | 5h 30m | 15h 30m | 4h 38m | 1.77e26 |
| 350 | Clefairy joins | 5h 44m | 77% slower | 6h 48m | 16h 30m | 4h 53m | 3.86e26 |
| 360 | Clefairy becomes Clefable | 5h 54m | 63% slower | 6h 49m | 17h 30m | 5h 09m | 9.44e26 |
| 370 | Vulpix joins | 5h 59m | 64% slower | 6h 51m | 17h 31m | 5h 11m | 1.75e27 |
| 380 | Vulpix becomes Ninetales | 6h 04m | 65% slower | 6h 59m | 18h 00m | 5h 15m | 3.55e27 |
| 390 | Jigglypuff joins | 6h 23m | 67% slower | 7h 19m | 18h 30m | 5h 24m | 4.03e27 |
| 400 | Jigglypuff becomes Wigglytuff | 6h 43m | 69% slower | 7h 48m | 19h 01m | 5h 34m | 8.34e27 |
| 410 | Zubat joins | 7h 09m | 76% slower | 8h 22m | 19h 30m | 5h 40m | 1.84e28 |
| 420 | Zubat becomes Golbat | 7h 49m | 78% slower | 9h 36m | 20h 30m | 5h 54m | 3.75e28 |
| 430 | Oddish joins | 9h 14m | 85% slower | 12h 47m | 23h 00m | 6h 31m | 7.40e28 |
| 440 | Oddish becomes Gloom | 10h 05m | 86% slower | 14h 30m | 25h 30m | 6h 52m | 1.16e29 |
| 450 | Gloom becomes Vileplume | 11h 45m | 86% slower | 17h 10m | 28h 30m | 7h 04m | 2.37e29 |
| 460 | Paras joins | 12h 52m | 76% slower | 19h 21m | 29h 01m | 7h 20m | 7.38e29 |
| 470 | Paras becomes Parasect | 13h 40m | 67% slower | 23h 49m | 31h 30m | 7h 50m | 9.20e29 |
| 480 | Venonat joins | 16h 25m | 83% slower | 25h 17m | 34h 00m | 8h 25m | 1.82e30 |
| 490 | Venonat becomes Venomoth | 18h 45m | 89% slower | 27h 22m | 37h 00m | 9h 04m | 3.76e30 |
| 500 | Diglett joins | 20h 30m | 104% slower | 28h 08m | 39h 00m | 9h 40m | 7.01e30 |
| 510 | Diglett becomes Dugtrio | 21h 21m | 100% slower | 29h 34m | 41h 30m | 10h 18m | 1.41e31 |
| 520 | Meowth joins | 26h 14m | 114% slower | 35h 09m | 47h 30m | 11h 08m | 4.12e31 |
| 530 | Meowth becomes Persian | 28h 29m | 126% slower | 39h 47m | 2.2 days | 11h 47m | 8.40e31 |
| 540 | Psyduck joins | 33h 39m | 136% slower | 47h 59m | 2.8 days | 13h 43m | 1.28e32 |
| 550 | Psyduck becomes Golduck | 40h 29m | 142% slower | - | 3.5 days | 15h 05m | 2.63e32 |
| 560 | Mankey joins | 40h 39m | 140% slower | - | 3.5 days | 15h 10m | 4.76e32 |

The best player's badges: Brock at 1h 47m, Misty at 5h 50m, Lt. Surge at 23h 29m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 55 shinies out of Kanto's 63 when it beats the Champion there, and 538 of 540 by the end of the year. It went hunting on purpose for 470; the others came while farming. The casual player had 0 by zone 700.

It bought 9473 levels and 72 moves, and pressed skills 4570 times.
