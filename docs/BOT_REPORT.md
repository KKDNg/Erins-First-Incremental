# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 2 creatures take more than 8 times as long as planned. The worst: Phione (3.0 days), Poltchageist (6.0 days).
- Never more than 1% of the damage: Beedrill, Raticate, Arbok, Sandslash, Nidoqueen, Nidoking, Clefable, Ninetales, Wigglytuff, Golbat, Vileplume, Parasect, Venomoth, Dugtrio, Persian, Golduck, Primeape.

## The whole journey (Year)

It takes 362.7 days of perfect play. The plan is a year: creature number N in about N minutes.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.1 | day 5.3 | day 7.1 | day 7.5 | day 7.9 | same | 13m | 8h 24m (Snorlax) |
| Johto | day 8.3 | day 15.6 | day 20.2 | day 20.8 | day 21.9 | same | 45m | 24h 42m (Tyranitar) |
| Hoenn | day 22.4 | day 47.6 | day 48.7 | day 49.4 | day 51.8 | 2% slower | 3h 08m | 27h 42m (Wailmer) |
| Sinnoh | day 51.8 | day 63.7 | day 79.5 | day 81.5 | day 84.3 | same | 54m | 3.0 days (Phione) |
| Unova | day 86.0 | day 122.5 | day 134.2 | day 142.2 | day 146.4 | same | 4h 12m | 3.3 days (Meloetta) |
| Kalos | day 146.4 | day 171.1 | day 176.6 | day 178.9 | day 180.3 | same | 5h 51m | 2.1 days (Hoopa) |
| Alola | day 181.4 | day 210.7 | day 222.5 | day 222.5 | day 227.5 | same | 7h 20m | 3.1 days (Meltan) |
| Galar | day 229.4 | day 275.9 | day 278.4 | day 281.9 | day 283.3 | same | 4h 32m | 3.2 days (Yamper) |
| Paldea | day 283.3 | day 337.3 | day 346.1 | day 352.1 | day 362.7 | same | 2h 54m | 6.0 days (Poltchageist) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | No skills | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 4m | 9% faster | 4m | 1h 00m | 8m | 211 |
| 20 | Bulbasaur becomes Ivysaur | 5m | 15% faster | 6m | 1h 30m | 9m | 3,505 |
| 30 | Ivysaur becomes Venusaur | 6m | 15% faster | 6m | 1h 30m | 10m | 88,587 |
| 40 | Charmander joins | 7m | 16% faster | 7m | 1h 31m | 11m | 1.40e6 |
| 50 | Charmander becomes Charmeleon | 8m | 16% faster | 8m | 2h 00m | 12m | 2.94e7 |
| 60 | Charmeleon becomes Charizard | 9m | 15% faster | 9m | 2h 30m | 13m | 3.19e8 |
| 70 | Squirtle joins | 9m | 20% faster | 9m | 2h 30m | 14m | 1.17e10 |
| 80 | Squirtle becomes Wartortle | 10m | 23% faster | 10m | 3h 00m | 15m | 2.88e11 |
| 90 | Wartortle becomes Blastoise | 10m | 29% faster | 12m | 3h 00m | 16m | 2.92e12 |
| 100 | Caterpie joins | 12m | 23% faster | 14m | 3h 30m | 19m | 6.51e12 |
| 110 | Caterpie becomes Metapod | 15m | 24% faster | 18m | 4h 00m | 23m | 1.22e14 |
| 120 | Metapod becomes Butterfree | 20m | 22% faster | 24m | 4h 01m | 28m | 2.57e15 |
| 130 | Weedle joins | 29m | 17% faster | 36m | 5h 00m | 37m | 3.38e16 |
| 140 | Weedle becomes Kakuna | 39m | 13% faster | 46m | 5h 30m | 50m | 7.85e17 |
| 150 | Kakuna becomes Beedrill | 49m | 14% faster | 59m | 6h 00m | 1h 04m | 8.87e18 |
| 160 | Pidgey joins | 1h 02m | 23% faster | 1h 19m | 7h 00m | 1h 40m | 7.75e19 |
| 170 | Pidgey becomes Pidgeotto | 1h 23m | 25% faster | 1h 53m | 8h 30m | 2h 10m | 1.27e21 |
| 180 | Pidgeotto becomes Pidgeot | 1h 33m | 19% faster | 1h 55m | 9h 00m | 2h 19m | 4.08e21 |
| 190 | Rattata joins | 1h 42m | 15% faster | 1h 59m | 9h 30m | 2h 26m | 7.19e21 |
| 200 | Rattata becomes Raticate | 1h 46m | 17% faster | 2h 05m | 10h 00m | 2h 29m | 1.31e22 |
| 210 | Spearow joins | 1h 49m | 17% faster | 2h 09m | 10h 00m | 2h 34m | 1.82e22 |
| 220 | Spearow becomes Fearow | 1h 54m | 18% faster | 2h 13m | 10h 30m | 2h 38m | 3.72e22 |
| 230 | Ekans joins | 1h 59m | 17% faster | 2h 20m | 10h 31m | 2h 43m | 1.59e23 |
| 240 | Ekans becomes Arbok | 2h 09m | 16% faster | 2h 28m | 11h 00m | 2h 46m | 3.41e23 |
| 250 | Pikachu joins | 2h 14m | 18% faster | 2h 38m | 11h 30m | 2h 51m | 7.37e23 |
| 260 | Pikachu becomes Raichu | 2h 19m | 18% faster | 3h 01m | 11h 32m | 2h 56m | 1.28e24 |
| 270 | Sandshrew joins | 2h 24m | 17% faster | 3h 03m | 12h 00m | 3h 02m | 2.15e24 |
| 280 | Sandshrew becomes Sandslash | 2h 29m | 15% faster | 3h 07m | 12h 01m | 3h 10m | 3.22e24 |
| 290 | Nidoran F joins | 2h 38m | 14% faster | 3h 15m | 12h 30m | 3h 21m | 7.59e24 |
| 300 | Nidoran F becomes Nidorina | 2h 42m | 14% faster | 3h 20m | 13h 00m | 3h 32m | 8.01e24 |
| 310 | Nidorina becomes Nidoqueen | 2h 44m | 15% faster | 3h 21m | 13h 03m | 3h 40m | 3.20e25 |
| 320 | Nidoran M joins | 2h 53m | 13% faster | 3h 30m | 13h 30m | 3h 53m | 3.45e25 |
| 330 | Nidoran M becomes Nidorino | 2h 59m | 16% faster | 3h 39m | 14h 00m | 4h 11m | 8.14e25 |
| 340 | Nidorino becomes Nidoking | 3h 03m | 17% faster | 3h 41m | 14h 30m | 4h 17m | 1.47e26 |
| 350 | Clefairy joins | 3h 14m | 18% faster | 4h 03m | 15h 30m | 4h 35m | 3.21e26 |
| 360 | Clefairy becomes Clefable | 3h 37m | 16% faster | 4h 08m | 16h 00m | 4h 44m | 8.09e26 |
| 370 | Vulpix joins | 3h 38m | 16% faster | 4h 09m | 16h 01m | 4h 45m | 1.77e27 |
| 380 | Vulpix becomes Ninetales | 3h 41m | 16% faster | 4h 12m | 16h 30m | 4h 49m | 1.79e27 |
| 390 | Jigglypuff joins | 3h 49m | 17% faster | 4h 23m | 17h 00m | 4h 56m | 3.91e27 |
| 400 | Jigglypuff becomes Wigglytuff | 3h 59m | 14% faster | 4h 34m | 17h 30m | 5h 07m | 8.94e27 |
| 410 | Zubat joins | 4h 04m | 18% faster | 4h 45m | 18h 00m | 5h 19m | 1.78e28 |
| 420 | Zubat becomes Golbat | 4h 24m | 13% faster | 5h 20m | 19h 00m | 5h 33m | 3.75e28 |
| 430 | Oddish joins | 4h 59m | 14% faster | 6h 38m | 20h 00m | 5h 51m | 5.92e28 |
| 440 | Oddish becomes Gloom | 5h 24m | 19% faster | 6h 59m | 22h 00m | 6h 17m | 1.20e29 |
| 450 | Gloom becomes Vileplume | 6h 20m | 7% faster | 8h 21m | 24h 30m | 6h 50m | 2.13e29 |
| 460 | Paras joins | 7h 19m | 2% faster | 9h 18m | 25h 00m | 7h 04m | 5.73e29 |
| 470 | Paras becomes Parasect | 8h 09m | same | 11h 38m | 26h 00m | 7h 28m | 8.12e29 |
| 480 | Venonat joins | 8h 59m | same | 11h 41m | 30h 30m | 8h 23m | 1.78e30 |
| 490 | Venonat becomes Venomoth | 9h 54m | same | 13h 04m | 33h 30m | 9h 08m | 3.59e30 |
| 500 | Diglett joins | 10h 04m | same | 13h 07m | 34h 00m | 9h 44m | 6.98e30 |
| 510 | Diglett becomes Dugtrio | 10h 39m | same | 13h 38m | 35h 30m | 9h 50m | 1.40e31 |
| 520 | Meowth joins | 12h 14m | same | 14h 51m | 44h 30m | 11h 04m | 4.31e31 |
| 530 | Meowth becomes Persian | 12h 36m | 7% faster | 15h 38m | 2.1 days | 11h 45m | 4.63e31 |
| 540 | Psyduck joins | 14h 15m | 10% faster | 18h 58m | 2.3 days | 12h 43m | 1.06e32 |
| 550 | Psyduck becomes Golduck | 16h 45m | 7% faster | 23h 48m | 3.1 days | 13h 51m | 2.17e32 |
| 560 | Mankey joins | 16h 55m | 6% faster | 23h 50m | 3.1 days | 13h 57m | 4.47e32 |
| 570 | Mankey becomes Primeape | 19h 39m | same | 26h 59m | 3.4 days | 15h 14m | 9.16e32 |
| 580 | Growlithe joins | 19h 44m | 2% faster | 27h 21m | 3.4 days | 15h 20m | 1.81e33 |
| 590 | Growlithe becomes Arcanine | 22h 34m | 11% slower | 27h 32m | 3.6 days | 17h 01m | 5.15e33 |
| 600 | Poliwag joins | 28h 01m | 13% slower | 35h 43m | 4.7 days | 20h 28m | 7.53e33 |
| 610 | Poliwag becomes Poliwhirl | 30h 37m | 14% slower | 39h 12m | 5.3 days | 22h 34m | 1.51e34 |
| 620 | Poliwhirl becomes Poliwrath | 32h 48m | 14% slower | 40h 52m | 6.0 days | 23h 03m | 3.28e34 |
| 630 | Abra joins | 32h 53m | 3% slower | - | 6.5 days | 25h 04m | 5.72e34 |
| 640 | Abra becomes Kadabra | 40h 05m | 10% slower | - | 7.2 days | 27h 27m | 7.83e34 |
| 650 | Kadabra becomes Alakazam | 46h 40m | 9% slower | - | 7.9 days | 28h 14m | 1.58e35 |

The best player's badges: Brock at 1h 29m, Misty at 3h 34m, Lt. Surge at 11h 43m.

## Shinies

Counting an average hunt of 4096 kills, the year player has 76 of Kanto's 78 families shiny when it beats the Champion there, and 540 of 540 by the end of the year. It went hunting on purpose for 421; the others came while farming. The casual player had 10 by zone 700.

It bought 11705 levels and 87 moves, and pressed skills 4840 times.
