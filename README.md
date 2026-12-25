# Erin's First Incremental

A Clicker Heroes style incremental game for phones, built with **Godot 4.7** and **Rust**.

1,025 creatures arrive in Pokédex order, one per 10 zones, with a Big timed version on every 10th zone. The 15 types are your "heroes": level the ones that are super effective against the creature in front of you.

Personal project, not for public release.

## Folders

- `rust/`: game rules in Rust (GDExtension via [godot-rust](https://godot-rust.github.io)), with tests and a pacing bot
- `godot/`: the Godot project: screens, animation, touch, saving to the phone
- `godot/pics/`: your own creature pictures (see `godot/pics/README.md`)
- `data/`: creature list, type chart, original names
- `docs/`: building, handover and roadmap
- `web/`: the earlier single-file web version, kept as a reference for features still to port

## Get it on a phone

See [docs/BUILDING.md](docs/BUILDING.md). Short version: every push builds an Android APK in GitHub Actions (Actions tab → Artifacts). iPhone builds need a Mac with Xcode.
