# Building Erin's First Incremental

Every push to `main` runs `.github/workflows/pages.yml`: it tests the rules, lets the bot play the whole journey, builds the app, plays it in Chrome like a finger would, and only then publishes it at https://kkdng.github.io/Erins-First-Incremental/app/ .

## On your own computer

Needs Rust with `rustup target add wasm32-unknown-unknown`, `cargo install wasm-bindgen-cli --version 0.2.131 --locked`, Node 22, and Python with Pillow.

```sh
python3 tools/app_pics.py    # pictures, after changing images/
sh app/build-wasm.sh         # the rules, after changing rust/ or app/wasm/
cd app && npm ci
npm run dev                  # try it while changing it
npm run check                # find mistakes
npx vite build               # the finished app in app/dist
node tests/phone.mjs dist /tmp/phone 393 852     # also 375 667 and 430 932
```

## The rules

```sh
cd rust
cargo test --release                             # the tests
cargo run --release --example bot                # the bot plays and reports problems and times
cargo run --release --example bot -- --save      # the same, and keeps the report to compare with next time
cargo run --release --example spread -- 4 0      # whole journeys with other luck; more numbers are minutes away between visits
cargo run --release --example tune               # find the HP again so 24/7 play takes a year (about an hour, see HANDOVER)
cargo run --release --example dump ../app/tests/saves   # new test saves, after a retune
```

`tools/data/make_data.py` makes most of `data/` from the PokeAPI CSV files and the lists beside it. `tools/make_sounds.py` makes the sounds. `tools/flat_balls.py` made the ball pictures flat.

## The game data spreadsheet

```sh
node tools/game_data.mjs > /tmp/game.json                    # the built rules tell about themselves (after app/build-wasm.sh)
python3 tools/game_data.py /tmp/game.json "Game Data.xlsx"   # needs openpyxl
```

Bring the file into the [Sheet](https://claude.ai/artifact/Akvsm3kgqujyBGkieRDoUS) and delete the tabs it replaces. When the owner changed yellow cells there, read those first and put them into `data/` or the rules. The Journey tab's days are typed into `tools/game_data.py`.
