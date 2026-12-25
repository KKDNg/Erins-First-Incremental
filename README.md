# Erin's First Incremental

A Clicker Heroes style incremental game. 1,025 creatures arrive in Pokédex order, one per 10 zones, with a Big timed version on every 10th zone. The 15 types are your "heroes": level the ones that are super effective against the creature in front of you.

Personal project, not for public release.

## Play

Open `index.html` in a browser. Everything is in that one file and the game saves in the browser.

## Folders

- `index.html`: the built game
- `src/`: the source (`template.html` plus the creature drawing code in `parts.js`)
- `data/`: creature list, type chart and the original names
- `tools/`: `build.py` rebuilds `index.html` from `src/`; `bot.py` and `func.py` are the pacing and logic tests (Playwright)
- `docs/`: handover and roadmap
- `pics/`: your own creature pictures (see `pics/README.md`)

## Rebuild after editing src

    python3 tools/build.py
