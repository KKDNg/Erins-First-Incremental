# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 7 creatures take more than 8 times as long as planned. The worst: Celebi (3.3 days), Landorus (7.1 days), Deoxys (3.1 days), Blacephalon (5.8 days), Necrozma (5.5 days), Naganadel (5.3 days), Meloetta (4.3 days).
- Never more than 1% of the damage: Butterfree, Beedrill, Pidgeot, Raticate, Fearow, Arbok, Raichu, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff.

## The whole journey (Year)

It takes 363.9 days of perfect play. The plan is a year: creature number N in about N minutes.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.1 | day 6.5 | day 7.0 | day 7.7 | day 7.9 | same | 9m | 7h 59m (Pinsir) |
| Johto | day 7.9 | day 14.3 | day 20.4 | day 20.4 | day 21.4 | same | 12m | 3.3 days (Celebi) |
| Hoenn | day 22.9 | day 40.3 | day 48.4 | day 50.1 | day 51.5 | same | 17m | 3.1 days (Deoxys) |
| Sinnoh | day 52.2 | day 72.3 | day 81.2 | day 81.2 | day 84.4 | same | 3h 25m | 2.4 days (Arceus) |
| Unova | day 86.7 | day 113.5 | day 137.8 | day 142.3 | day 146.0 | same | 4h 02m | 7.1 days (Landorus) |
| Kalos | day 147.5 | day 168.9 | day 176.5 | day 177.0 | day 180.4 | same | 3h 34m | 3.7 days (Hoopa) |
| Alola | day 180.8 | day 208.0 | day 222.4 | day 222.4 | day 225.5 | same | 1h 37m | 5.8 days (Blacephalon) |
| Galar | day 226.7 | day 265.0 | day 278.1 | day 278.1 | day 284.2 | same | 5h 25m | 4.4 days (Basculegion) |
| Paldea | day 284.2 | day 335.2 | day 352.7 | day 355.4 | day 363.9 | same | 3h 19m | 4.7 days (Iron Valiant) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | No skills | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 5m | same | 5m | 1h 00m | 8m | 211 |
| 20 | Bulbasaur becomes Ivysaur | 7m | same | 8m | 1h 30m | 11m | 39,977 |
| 30 | Ivysaur becomes Venusaur | 8m | same | 8m | 2h 00m | 12m | 2.73e7 |
| 40 | Charmander joins | 8m | same | 8m | 2h 00m | 12m | 2.68e9 |
| 50 | Charmander becomes Charmeleon | 8m | same | 9m | 2h 30m | 12m | 7.46e10 |
| 60 | Charmeleon becomes Charizard | 9m | same | 9m | 2h 30m | 12m | 4.45e12 |
| 70 | Squirtle joins | 9m | same | 9m | 3h 00m | 13m | 4.59e14 |
| 80 | Squirtle becomes Wartortle | 9m | same | 10m | 3h 30m | 13m | 9.78e15 |
| 90 | Wartortle becomes Blastoise | 10m | same | 11m | 4h 00m | 14m | 3.48e17 |
| 100 | Caterpie joins | 12m | 2% slower | 13m | 4h 30m | 16m | 1.65e19 |
| 110 | Caterpie becomes Metapod | 14m | same | 15m | 5h 00m | 18m | 3.23e21 |
| 120 | Metapod becomes Butterfree | 17m | same | 19m | 5h 30m | 22m | 4.95e22 |
| 130 | Weedle joins | 24m | same | 27m | 6h 00m | 29m | 6.03e24 |
| 140 | Weedle becomes Kakuna | 39m | same | 45m | 7h 00m | 49m | 4.51e26 |
| 150 | Kakuna becomes Beedrill | 1h 01m | same | 1h 21m | 8h 30m | 1h 09m | 2.61e28 |
| 160 | Pidgey joins | 1h 49m | same | 2h 21m | 10h 00m | 1h 29m | 2.59e30 |
| 170 | Pidgey becomes Pidgeotto | 3h 40m | same | 5h 03m | 13h 00m | 2h 08m | 1.38e32 |
| 180 | Pidgeotto becomes Pidgeot | 4h 07m | same | 5h 43m | 13h 30m | 2h 13m | 3.10e32 |
| 190 | Rattata joins | 4h 32m | 3% slower | 6h 30m | 13h 34m | 2h 19m | 3.42e32 |
| 200 | Rattata becomes Raticate | 4h 44m | same | 6h 33m | 14h 00m | 2h 25m | 6.54e32 |
| 210 | Spearow joins | 5h 29m | same | 7h 47m | 14h 30m | 2h 33m | 1.37e33 |
| 220 | Spearow becomes Fearow | 6h 22m | same | 8h 50m | 15h 00m | 2h 46m | 3.01e33 |
| 230 | Ekans joins | 6h 27m | same | 8h 53m | 15h 30m | 2h 51m | 3.00e33 |
| 240 | Ekans becomes Arbok | 7h 11m | 2% faster | 10h 00m | 16h 00m | 3h 02m | 6.11e33 |
| 250 | Pikachu joins | 8h 16m | same | 11h 21m | 17h 00m | 3h 21m | 1.31e34 |
| 260 | Pikachu becomes Raichu | 8h 22m | same | 11h 25m | 17h 30m | 3h 43m | 1.31e34 |
| 270 | Sandshrew joins | 8h 28m | same | 11h 28m | 18h 00m | 3h 46m | 2.69e34 |
| 280 | Sandshrew becomes Sandslash | 9h 21m | same | 12h 56m | 18h 30m | 3h 50m | 5.48e34 |
| 290 | Nidoran F joins | 11h 40m | 4% slower | 15h 30m | 19h 31m | 4h 42m | 6.23e34 |
| 300 | Nidoran F becomes Nidorina | 12h 33m | 2% faster | 18h 14m | 21h 00m | 4h 47m | 1.23e35 |
| 310 | Nidorina becomes Nidoqueen | 12h 38m | 2% faster | 18h 16m | 21h 30m | 4h 52m | 2.52e35 |
| 320 | Nidoran M joins | 16h 51m | 2% faster | 23h 59m | 23h 30m | 6h 04m | 5.51e35 |
| 330 | Nidoran M becomes Nidorino | 16h 57m | 2% faster | 24h 55m | 25h 00m | 6h 09m | 5.55e35 |
| 340 | Nidorino becomes Nidoking | 17h 02m | 2% faster | 24h 58m | 25h 30m | 6h 14m | 1.13e36 |
| 350 | Clefairy joins | 22h 48m | same | 34h 40m | 31h 00m | 8h 02m | 2.48e36 |
| 360 | Clefairy becomes Clefable | 22h 54m | same | 34h 41m | 31h 30m | 8h 08m | 2.48e36 |
| 370 | Vulpix joins | 22h 59m | same | 34h 42m | 32h 00m | 8h 13m | 5.38e36 |
| 380 | Vulpix becomes Ninetales | 26h 50m | same | 34h 44m | 34h 31m | 9h 09m | 7.06e36 |
| 390 | Jigglypuff joins | 27h 10m | same | 36h 49m | 35h 00m | 9h 14m | 1.50e37 |
| 400 | Jigglypuff becomes Wigglytuff | 28h 39m | same | 38h 50m | 36h 00m | 9h 36m | 3.07e37 |
| 410 | Zubat joins | 28h 49m | same | 38h 53m | 36h 30m | 9h 41m | 3.26e37 |
| 420 | Zubat becomes Golbat | 30h 19m | same | 42h 51m | 38h 00m | 10h 09m | 6.67e37 |
| 430 | Oddish joins | 33h 55m | same | - | 42h 30m | 11h 33m | 9.68e37 |
| 440 | Oddish becomes Gloom | 36h 25m | same | - | 43h 00m | 11h 38m | 1.72e38 |
| 450 | Gloom becomes Vileplume | 39h 28m | 3% faster | - | 45h 30m | 12h 28m | 3.96e38 |
| 460 | Paras joins | 39h 39m | 3% faster | - | 46h 00m | 12h 34m | 4.54e38 |
| 470 | Paras becomes Parasect | 42h 20m | 3% faster | - | 2.0 days | 13h 27m | 8.18e38 |
| 480 | Venonat joins | 46h 21m | 6% slower | - | 2.1 days | 13h 32m | 1.74e39 |

The best player's badges: Brock at 3h 35m, Misty at 26h 50m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 62 shinies out of Kanto's 63 when it beats the Champion there, and 539 of 540 by the end of the year. It went hunting on purpose for 539; the others came while farming. The casual player had 0 by zone 700.

It bought 7895 levels and 47 moves, and pressed skills 4007 times.
