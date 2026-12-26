# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 3 creatures take more than 8 times as long as planned. The worst: Makuhita (44h 11m), Shaymin (3.0 days), Manaphy (2.9 days).
- Never more than 1% of the damage: Clefable, Ninetales, Wigglytuff, Dugtrio, Persian, Golduck, Primeape.

## The whole journey (Year)

It takes 361.5 days of perfect play. The plan is a year: creature number N in about N minutes.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.1 | day 6.5 | day 7.1 | day 7.5 | day 7.8 | same | 12m | 9h 04m (Cubone) |
| Johto | day 7.9 | day 17.5 | day 20.3 | day 20.3 | day 21.8 | 3% slower | 41m | 23h 44m (Ho-Oh) |
| Hoenn | day 23.4 | day 48.3 | day 48.8 | day 49.3 | day 50.6 | same | 1h 25m | 44h 11m (Makuhita) |
| Sinnoh | day 50.6 | day 65.3 | day 79.8 | day 80.5 | day 83.7 | same | 36m | 3.0 days (Shaymin) |
| Unova | day 89.1 | day 131.9 | day 136.7 | day 140.0 | day 144.0 | same | 5h 39m | 2.1 days (Dwebble) |
| Kalos | day 144.0 | day 170.7 | day 175.8 | day 178.7 | day 180.6 | same | 2h 14m | 3.2 days (Sliggoo) |
| Alola | day 180.8 | day 214.8 | day 221.4 | day 224.0 | day 226.3 | same | 2h 04m | 3.0 days (Tapu Lele) |
| Galar | day 226.8 | day 275.7 | day 277.6 | day 279.0 | day 282.8 | same | 13m | 4.4 days (Sizzlipede) |
| Paldea | day 283.1 | day 334.1 | day 345.6 | day 348.2 | day 361.5 | same | 1h 26m | 4.1 days (Palafin) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | No skills | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 5m | 10% faster | 5m | 1h 00m | 8m | 211 |
| 20 | Bulbasaur becomes Ivysaur | 6m | 14% faster | 6m | 1h 30m | 10m | 6,420 |
| 30 | Ivysaur becomes Venusaur | 7m | 16% faster | 7m | 1h 31m | 12m | 2.12e5 |
| 40 | Charmander joins | 8m | 18% faster | 8m | 2h 00m | 13m | 3.46e6 |
| 50 | Charmander becomes Charmeleon | 9m | 19% faster | 9m | 2h 30m | 14m | 7.98e7 |
| 60 | Charmeleon becomes Charizard | 10m | 24% faster | 11m | 2h 32m | 15m | 3.52e9 |
| 70 | Squirtle joins | 11m | 23% faster | 12m | 3h 00m | 16m | 2.06e10 |
| 80 | Squirtle becomes Wartortle | 13m | 20% faster | 13m | 3h 30m | 18m | 2.81e11 |
| 90 | Wartortle becomes Blastoise | 14m | 17% faster | 14m | 4h 00m | 20m | 9.79e12 |
| 100 | Caterpie joins | 16m | 19% faster | 17m | 4h 02m | 23m | 6.01e13 |
| 110 | Caterpie becomes Metapod | 20m | 17% faster | 22m | 4h 30m | 27m | 2.30e15 |
| 120 | Metapod becomes Butterfree | 25m | 11% faster | 30m | 5h 00m | 33m | 3.20e16 |
| 130 | Weedle joins | 35m | 3% faster | 38m | 5h 30m | 42m | 5.35e17 |
| 140 | Weedle becomes Kakuna | 45m | 9% faster | 49m | 6h 01m | 52m | 7.18e18 |
| 150 | Kakuna becomes Beedrill | 57m | 6% faster | 1h 03m | 7h 00m | 1h 08m | 1.58e20 |
| 160 | Pidgey joins | 1h 21m | 3% faster | 1h 40m | 8h 00m | 1h 28m | 3.76e21 |
| 170 | Pidgey becomes Pidgeotto | 1h 50m | same | 2h 02m | 9h 30m | 2h 10m | 5.83e22 |
| 180 | Pidgeotto becomes Pidgeot | 1h 55m | 3% faster | 2h 09m | 9h 33m | 2h 15m | 1.21e23 |
| 190 | Rattata joins | 1h 59m | 4% faster | 2h 13m | 10h 00m | 2h 20m | 5.03e23 |
| 200 | Rattata becomes Raticate | 2h 07m | 5% faster | 2h 21m | 10h 03m | 2h 26m | 3.84e23 |
| 210 | Spearow joins | 2h 11m | 8% faster | 2h 27m | 10h 30m | 2h 31m | 5.58e23 |
| 220 | Spearow becomes Fearow | 2h 19m | 12% faster | 2h 37m | 10h 32m | 2h 37m | 2.41e24 |
| 230 | Ekans joins | 2h 24m | 17% faster | 2h 44m | 11h 00m | 2h 45m | 3.88e24 |
| 240 | Ekans becomes Arbok | 2h 34m | 14% faster | 2h 56m | 11h 30m | 2h 53m | 8.01e24 |
| 250 | Pikachu joins | 2h 44m | 13% faster | 3h 05m | 11h 32m | 3h 02m | 1.14e25 |
| 260 | Pikachu becomes Raichu | 2h 50m | 15% faster | 3h 11m | 12h 00m | 3h 13m | 8.72e24 |
| 270 | Sandshrew joins | 2h 53m | 17% faster | 3h 13m | 12h 01m | 3h 21m | 3.02e25 |
| 280 | Sandshrew becomes Sandslash | 2h 55m | 20% faster | 3h 16m | 12h 03m | 3h 25m | 3.07e25 |
| 290 | Nidoran F joins | 3h 04m | 25% faster | 3h 24m | 12h 30m | 3h 33m | 6.38e25 |
| 300 | Nidoran F becomes Nidorina | 3h 09m | 27% faster | 3h 40m | 13h 00m | 3h 41m | 1.51e26 |
| 310 | Nidorina becomes Nidoqueen | 3h 13m | 27% faster | 3h 43m | 13h 02m | 3h 46m | 1.32e26 |
| 320 | Nidoran M joins | 3h 19m | 30% faster | 3h 57m | 13h 30m | 3h 55m | 2.98e26 |
| 330 | Nidoran M becomes Nidorino | 3h 34m | 31% faster | 4h 24m | 14h 00m | 4h 06m | 6.12e26 |
| 340 | Nidorino becomes Nidoking | 3h 39m | 31% faster | 4h 27m | 14h 02m | 4h 11m | 1.19e27 |
| 350 | Clefairy joins | 3h 57m | 31% faster | 4h 41m | 14h 31m | 4h 25m | 1.32e27 |
| 360 | Clefairy becomes Clefable | 4h 18m | 27% faster | 5h 18m | 14h 34m | 4h 43m | 3.17e27 |
| 370 | Vulpix joins | 4h 21m | 27% faster | 5h 19m | 14h 37m | 4h 51m | 6.26e27 |
| 380 | Vulpix becomes Ninetales | 4h 24m | 28% faster | 5h 21m | 15h 00m | 4h 54m | 1.25e28 |
| 390 | Jigglypuff joins | 4h 34m | 28% faster | 5h 31m | 15h 03m | 5h 01m | 1.39e28 |
| 400 | Jigglypuff becomes Wigglytuff | 4h 39m | 28% faster | 5h 43m | 15h 30m | 5h 11m | 3.00e28 |
| 410 | Zubat joins | 4h 58m | 26% faster | 5h 50m | 16h 00m | 5h 25m | 3.36e28 |
| 420 | Zubat becomes Golbat | 5h 04m | 27% faster | 6h 25m | 16h 03m | 5h 32m | 7.26e28 |
| 430 | Oddish joins | 5h 50m | 19% faster | 7h 19m | 16h 30m | 6h 04m | 1.40e29 |
| 440 | Oddish becomes Gloom | 6h 39m | 9% faster | 8h 17m | 17h 30m | 6h 25m | 2.38e29 |
| 450 | Gloom becomes Vileplume | 6h 49m | 13% faster | 9h 53m | 18h 30m | 6h 56m | 3.03e29 |
| 460 | Paras joins | 7h 30m | 6% faster | 10h 00m | 19h 00m | 7h 05m | 5.20e29 |
| 470 | Paras becomes Parasect | 8h 06m | 7% faster | 12h 06m | 20h 00m | 7h 47m | 1.00e30 |
| 480 | Venonat joins | 8h 52m | 3% faster | 13h 15m | 21h 00m | 8h 29m | 1.60e30 |
| 490 | Venonat becomes Venomoth | 9h 44m | same | 13h 43m | 22h 00m | 9h 21m | 2.90e30 |
| 500 | Diglett joins | 9h 54m | same | 13h 47m | 22h 04m | 9h 24m | 5.39e30 |
| 510 | Diglett becomes Dugtrio | 10h 39m | 2% slower | 14h 39m | 22h 30m | 9h 31m | 1.09e31 |
| 520 | Meowth joins | 12h 14m | 9% slower | 16h 02m | 24h 30m | 10h 30m | 1.71e31 |
| 530 | Meowth becomes Persian | 13h 34m | 19% slower | 17h 18m | 25h 00m | 10h 37m | 4.07e31 |
| 540 | Psyduck joins | 15h 44m | 18% slower | 20h 24m | 32h 00m | 12h 38m | 5.44e31 |
| 550 | Psyduck becomes Golduck | 17h 58m | 25% slower | 22h 14m | 32h 30m | 14h 05m | 1.04e32 |
| 560 | Mankey joins | 18h 04m | 23% slower | 24h 47m | 33h 00m | 14h 08m | 1.93e32 |
| 570 | Mankey becomes Primeape | 19h 34m | 17% slower | 26h 40m | 34h 30m | 14h 14m | 2.30e32 |
| 580 | Growlithe joins | 20h 14m | 15% slower | 27h 00m | 35h 00m | 14h 19m | 7.08e32 |
| 590 | Growlithe becomes Arcanine | 20h 24m | 12% slower | 28h 09m | 36h 00m | 15h 19m | 7.15e32 |
| 600 | Poliwag joins | 24h 54m | 12% slower | 33h 40m | 46h 00m | 17h 49m | 1.21e33 |
| 610 | Poliwag becomes Poliwhirl | 26h 54m | 13% slower | 36h 54m | 2.0 days | 18h 31m | 2.15e33 |
| 620 | Poliwhirl becomes Poliwrath | 28h 50m | 14% slower | 42h 53m | 2.2 days | 20h 19m | 3.65e33 |
| 630 | Abra joins | 31h 59m | 9% slower | 43h 26m | 2.4 days | 22h 46m | 6.71e33 |
| 640 | Abra becomes Kadabra | 36h 25m | 13% slower | - | 2.6 days | 26h 26m | 1.16e34 |
| 650 | Kadabra becomes Alakazam | 42h 49m | 17% slower | - | 2.6 days | 26h 40m | 2.79e34 |
| 660 | Machop joins | 43h 05m | 10% slower | - | 2.8 days | 30h 23m | 3.49e34 |

The best player's badges: Brock at 1h 49m, Misty at 4h 18m, Lt. Surge at 12h 09m.
It bought 10534 levels and 76 moves, and pressed skills 5081 times.
