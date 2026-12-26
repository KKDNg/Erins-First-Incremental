# Erin's First Incremental

A Clicker Heroes style incremental game built with **Godot 4.7** and **Rust**.

**Play it: https://kkdng.github.io/Erins-First-Incremental/** (works on computers and phones)

1,025 creatures arrive in Pokédex order, one per 10 zones, with a Big timed version on every 10th zone. Beat the Big one and it joins you as a monster; beat its evolution and your monster evolves. Monsters learn real moves, and types are skills that boost your monsters of that type. Every generation is a region with 8 gyms, whose badges boost your team, and an Elite Four and Champion at the end.

Personal project, not for public release.

## Folders

- `images/`: every picture in the game: creatures, type icons, and space for skills and other art (see `images/README.md`)
- `rust/`: game rules in Rust (GDExtension via [godot-rust](https://godot-rust.github.io)), with tests and a bot that plays the game (its latest report: `docs/BOT_REPORT.md`)
- `godot/`: the Godot project: screens, animation, touch, saving to the phone
- `data/`: creature list (real names), type chart, the original made-up names
- `docs/`: building, handover and roadmap
- `web/`: the earlier single-file web version, kept as a reference for features still to port

## How it gets to the website

Every push to `main` runs the **Website** workflow: it builds the Rust rules for the web, exports the Godot project, and publishes it to GitHub Pages. Phone apps can still be built by hand (Actions → Build → Run workflow). See [docs/BUILDING.md](docs/BUILDING.md).
