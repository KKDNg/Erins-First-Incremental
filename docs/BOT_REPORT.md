# Bot report

Made by `cargo run --release --example bot` (in `rust/`). The bots play the real game rules.

- **Year**: plays the whole journey well, skipping ahead while farming.
- **Best**: plays every hit up to zone 700. Tries every plan it knows every few minutes and keeps the best.
- **No skills**: the best player, but never presses a type skill.
- **Casual**: looks at the game every 30 minutes, spends its gold, fights and presses its skills.

## Problems

None found.

## Worth a look

- 4 creatures take more than 8 times as long as planned. The worst: Gourgeist (4.5 days), Manaphy (3.0 days), Hariyama (42h 24m), Shaymin (2.9 days).
- Never more than 1% of the damage: Clefable, Ninetales, Wigglytuff, Dugtrio, Golduck, Primeape, Arcanine.

## The whole journey (Year)

It takes 362.6 days of perfect play. The plan is a year: creature number N in about N minutes.

| Region | First gym badge | Eighth badge | Last creature | First Elite Four member | Champion | Since last time | Typical creature | Longest creature |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kanto | day 0.1 | day 6.4 | day 7.0 | day 7.3 | day 7.7 | new | 13m | 6h 49m (Ditto) |
| Johto | day 7.9 | day 17.1 | day 20.2 | day 20.2 | day 21.2 | new | 43m | 29h 50m (Ho-Oh) |
| Hoenn | day 22.9 | day 48.4 | day 48.8 | day 50.2 | day 51.4 | new | 1h 19m | 42h 24m (Hariyama) |
| Sinnoh | day 51.4 | day 63.5 | day 78.0 | day 79.8 | day 84.0 | new | 31m | 3.0 days (Manaphy) |
| Unova | day 89.2 | day 127.2 | day 134.6 | day 138.0 | day 141.5 | new | 1h 47m | 2.5 days (Mandibuzz) |
| Kalos | day 141.5 | day 171.9 | day 176.9 | day 177.7 | day 180.6 | new | 3h 04m | 4.5 days (Gourgeist) |
| Alola | day 181.2 | day 220.1 | day 222.6 | day 225.7 | day 227.1 | new | 14m | 3.9 days (Nihilego) |
| Galar | day 227.3 | day 273.5 | day 277.8 | day 278.2 | day 284.5 | new | 46m | 3.9 days (Sinistea) |
| Paldea | day 285.0 | day 344.6 | day 352.2 | day 353.7 | day 362.6 | new | 1h 38m | 4.5 days (Bombirdier) |

## The start, hit by hit

| Zone | Big creature | Best | Since last time | No skills | Casual | Year | Best player's DPS |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 10 | Bulbasaur joins | 5m | 7% faster | 5m | 1h 00m | 9m | 153 |
| 20 | Bulbasaur becomes Ivysaur | 7m | 14% faster | 8m | 1h 02m | 12m | 2,017 |
| 30 | Ivysaur becomes Venusaur | 9m | 9% faster | 9m | 1h 30m | 14m | 19,905 |
| 40 | Charmander joins | 10m | 7% faster | 10m | 2h 00m | 15m | 2.27e5 |
| 50 | Charmander becomes Charmeleon | 11m | 8% faster | 12m | 2h 01m | 17m | 1.37e6 |
| 60 | Charmeleon becomes Charizard | 13m | same | 15m | 2h 30m | 20m | 1.19e7 |
| 70 | Squirtle joins | 15m | 2% slower | 16m | 2h 31m | 21m | 1.17e8 |
| 80 | Squirtle becomes Wartortle | 16m | 3% slower | 17m | 3h 00m | 22m | 1.13e9 |
| 90 | Wartortle becomes Blastoise | 17m | same | 19m | 3h 02m | 24m | 5.81e9 |
| 100 | Caterpie joins | 20m | 7% faster | 22m | 3h 30m | 28m | 2.54e10 |
| 110 | Caterpie becomes Metapod | 24m | 25% faster | 26m | 4h 00m | 32m | 2.51e11 |
| 120 | Metapod becomes Butterfree | 29m | 51% faster | 33m | 4h 30m | 37m | 1.45e12 |
| 130 | Weedle joins | 36m | 70% faster | 43m | 5h 00m | 45m | 1.29e13 |
| 140 | Weedle becomes Kakuna | 49m | 87% faster | 57m | 5h 30m | 55m | 1.29e14 |
| 150 | Kakuna becomes Beedrill | 1h 01m | 87% faster | 1h 14m | 6h 00m | 1h 11m | 1.05e15 |
| 160 | Pidgey joins | 1h 23m | new | 1h 41m | 7h 01m | 1h 40m | 7.29e15 |
| 170 | Pidgey becomes Pidgeotto | 1h 48m | new | 2h 08m | 8h 30m | 2h 10m | 9.80e16 |
| 180 | Pidgeotto becomes Pidgeot | 1h 58m | new | 2h 15m | 9h 00m | 2h 17m | 2.03e17 |
| 190 | Rattata joins | 2h 04m | new | 2h 33m | 9h 30m | 2h 26m | 3.16e17 |
| 200 | Rattata becomes Raticate | 2h 14m | new | 2h 43m | 10h 00m | 2h 36m | 4.96e17 |
| 210 | Spearow joins | 2h 23m | new | 2h 59m | 10h 03m | 2h 48m | 7.36e17 |
| 220 | Spearow becomes Fearow | 2h 38m | new | 3h 08m | 10h 30m | 3h 01m | 1.46e18 |
| 230 | Ekans joins | 2h 53m | new | 3h 16m | 10h 33m | 3h 16m | 4.56e18 |
| 240 | Ekans becomes Arbok | 3h 00m | new | 3h 31m | 11h 00m | 3h 26m | 8.54e18 |
| 250 | Pikachu joins | 3h 09m | new | 3h 43m | 11h 30m | 3h 38m | 1.85e19 |
| 260 | Pikachu becomes Raichu | 3h 19m | new | 3h 58m | 12h 00m | 3h 47m | 2.23e19 |
| 270 | Sandshrew joins | 3h 29m | new | 4h 06m | 12h 02m | 3h 57m | 4.72e19 |
| 280 | Sandshrew becomes Sandslash | 3h 39m | new | 4h 09m | 12h 06m | 4h 20m | 5.81e19 |
| 290 | Nidoran F joins | 4h 05m | new | 4h 24m | 12h 30m | 4h 31m | 1.32e20 |
| 300 | Nidoran F becomes Nidorina | 4h 20m | new | 4h 50m | 13h 00m | 4h 43m | 2.66e20 |
| 310 | Nidorina becomes Nidoqueen | 4h 25m | new | 4h 53m | 13h 30m | 4h 48m | 5.73e20 |
| 320 | Nidoran M joins | 4h 45m | new | 5h 13m | 14h 00m | 5h 04m | 8.00e20 |
| 330 | Nidoran M becomes Nidorino | 5h 10m | new | 5h 43m | 14h 30m | 5h 22m | 2.22e21 |
| 340 | Nidorino becomes Nidoking | 5h 20m | new | 5h 46m | 15h 01m | 5h 30m | 4.44e21 |
| 350 | Clefairy joins | 5h 45m | new | 6h 32m | 15h 30m | 5h 58m | 1.14e22 |
| 360 | Clefairy becomes Clefable | 5h 51m | new | 6h 39m | 16h 00m | 6h 04m | 1.17e22 |
| 370 | Vulpix joins | 5h 56m | new | 6h 47m | 16h 30m | 6h 09m | 2.63e22 |
| 380 | Vulpix becomes Ninetales | 6h 04m | new | 6h 54m | 16h 31m | 6h 26m | 2.89e22 |
| 390 | Jigglypuff joins | 6h 24m | new | 7h 00m | 16h 34m | 6h 31m | 6.91e22 |
| 400 | Jigglypuff becomes Wigglytuff | 6h 29m | new | 7h 09m | 17h 00m | 6h 38m | 1.55e23 |
| 410 | Zubat joins | 6h 44m | new | 7h 19m | 17h 30m | 6h 46m | 3.31e23 |
| 420 | Zubat becomes Golbat | 6h 54m | new | 7h 30m | 18h 00m | 6h 57m | 6.66e23 |
| 430 | Oddish joins | 7h 09m | new | 8h 07m | 18h 30m | 7h 15m | 9.22e23 |
| 440 | Oddish becomes Gloom | 7h 20m | new | 9h 10m | 19h 00m | 7h 25m | 1.28e24 |
| 450 | Gloom becomes Vileplume | 7h 49m | new | 9h 34m | 19h 30m | 7h 48m | 2.63e24 |
| 460 | Paras joins | 7h 59m | new | 9h 53m | 20h 00m | 8h 02m | 4.12e24 |
| 470 | Paras becomes Parasect | 8h 45m | new | 10h 48m | 20h 30m | 8h 32m | 1.19e25 |
| 480 | Venonat joins | 9h 10m | new | 11h 10m | 21h 00m | 8h 51m | 1.68e25 |
| 490 | Venonat becomes Venomoth | 9h 45m | new | 12h 04m | 21h 30m | 9h 19m | 2.93e25 |
| 500 | Diglett joins | 9h 52m | new | 12h 07m | 22h 00m | 9h 41m | 5.13e25 |
| 510 | Diglett becomes Dugtrio | 10h 25m | new | 12h 35m | 22h 30m | 9h 48m | 1.17e26 |
| 520 | Meowth joins | 11h 15m | new | 13h 47m | 24h 00m | 10h 37m | 3.03e26 |
| 530 | Meowth becomes Persian | 11h 25m | new | 14h 13m | 25h 30m | 11h 05m | 3.29e26 |
| 540 | Psyduck joins | 13h 20m | new | 17h 49m | 28h 30m | 12h 05m | 6.49e26 |
| 550 | Psyduck becomes Golduck | 14h 24m | new | 20h 20m | 32h 00m | 13h 16m | 1.24e27 |
| 560 | Mankey joins | 14h 44m | new | 20h 56m | 32h 30m | 13h 21m | 2.25e27 |
| 570 | Mankey becomes Primeape | 16h 43m | new | 23h 20m | 34h 00m | 14h 52m | 4.42e27 |
| 580 | Growlithe joins | 17h 35m | new | 23h 22m | 34h 30m | 14h 57m | 7.63e27 |
| 590 | Growlithe becomes Arcanine | 18h 10m | new | 23h 55m | 35h 30m | 15h 57m | 1.45e28 |
| 600 | Poliwag joins | 22h 10m | new | 28h 45m | 46h 00m | 18h 16m | 2.92e28 |
| 610 | Poliwag becomes Poliwhirl | 23h 48m | new | 35h 35m | 2.1 days | 19h 24m | 5.00e28 |
| 620 | Poliwhirl becomes Poliwrath | 25h 23m | new | 37h 39m | 2.3 days | 21h 38m | 1.03e29 |
| 630 | Abra joins | 29h 15m | new | 42h 14m | 2.4 days | 21h 51m | 2.26e29 |
| 640 | Abra becomes Kadabra | 32h 19m | new | - | 2.5 days | 24h 57m | 4.22e29 |
| 650 | Kadabra becomes Alakazam | 36h 40m | new | - | 2.7 days | 28h 22m | 8.70e29 |
| 660 | Machop joins | 39h 05m | new | - | 3.0 days | 31h 54m | 1.19e30 |
| 670 | Machop becomes Machoke | 46h 19m | new | - | 3.1 days | 32h 53m | 2.54e30 |
| 680 | Machoke becomes Machamp | 46h 54m | new | - | 3.4 days | 37h 38m | 2.82e30 |

The best player's badges: Brock at 1h 44m, Misty at 5h 40m, Lt. Surge at 11h 00m.
It bought 10923 levels and 83 moves, and pressed skills 5189 times.
