# Erin's First Incremental

A Clicker Heroes style incremental game built with **Godot 4.7** and **Rust**.

**Play it: https://kkdng.github.io/Erins-First-Incremental/** (works on computers and phones)

1,025 creatures arrive in Pokédex order, one per 10 zones, with a Big timed version on every 10th zone. The 15 types are your "heroes": level the ones that are super effective against the creature in front of you.

Personal project, not for public release.

## Folders

- `rust/`: game rules in Rust (GDExtension via [godot-rust](https://godot-rust.github.io)), with tests and a pacing bot
- `godot/`: the Godot project: screens, animation, touch, saving to the phone
- `godot/pics/`: your own creature pictures (see `godot/pics/README.md`)
- `data/`: creature list (real names), type chart, the original made-up names
- `godot/types/`: type icons (15 in use, Dark/Steel/Fairy/Stellar kept for later)
- `art/types/`: 512px PNG versions of the type icons
- `images/`: drop new pictures here for Claude to add to the game (see `images/README.md`)
- `docs/`: building, handover and roadmap
- `web/`: the earlier single-file web version, kept as a reference for features still to port

## How it gets to the website

Every push to `main` runs the **Website** workflow: it builds the Rust rules for the web, exports the Godot project, and publishes it to GitHub Pages. Phone apps can still be built by hand (Actions → Build → Run workflow). See [docs/BUILDING.md](docs/BUILDING.md).
