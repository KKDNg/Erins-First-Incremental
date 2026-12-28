# Erin's First Incremental

A Clicker Heroes style incremental game with real Pokémon mechanics, for the iPhone. It plays by itself and works offline.

**Play it: https://kkdng.github.io/Erins-First-Incremental/app/** (Safari, Share, Add to Home Screen)

1,025 creatures arrive in Pokédex order, one per 10 zones, with a Big timed version on every 10th zone. Beat the Big one and it joins you; beat its evolution and yours evolves. Every generation is a region with 8 gyms, an Elite Four and a Champion.

Personal project, not for public release.

## Folders

- `app/`: the app (Svelte and TypeScript), its tests, and `app/wasm`, which lets it use the rules
- `rust/`: the rules, with tests and a bot that plays the game (its latest report: `docs/BOT_REPORT.md`)
- `data/`: creatures, moves, abilities, regions and the balance
- `images/`: every picture (see `images/README.md`)
- `site/`: the page at the short address, which leads to the app
- `tools/`: makes the data, the pictures and the sounds
- `docs/`: handover, roadmap, TODO, building

Every push to `main` tests the game and publishes it. See [docs/BUILDING.md](docs/BUILDING.md).
