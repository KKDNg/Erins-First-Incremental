# Building Erin's First Incremental

The game has two parts:

- `rust/`: the game rules (damage, gold, zones, upgrades, saving), built as a library Godot loads.
- `godot/`: the screens, animation and touch, in Godot 4.7 with GDScript.

Godot finds the Rust library through `godot/erins_first_incremental.gdextension`, which lists one file per platform in `godot/bin/`. Those files are build output and are not in git.

## The website (GitHub Pages)

Every push to `main` runs `.github/workflows/pages.yml`, which publishes https://kkdng.github.io/Erins-First-Incremental/:

1. Builds the Rust rules for the web (`wasm32-unknown-emscripten`, Rust nightly, Emscripten 4.0.11 to match Godot 4.7.1).
2. Checks the game starts without script errors.
3. Exports the Godot **Web** preset (no threads, so it works on GitHub Pages) and deploys it.

Web build gotchas, already handled in `rust/.cargo/config.toml` and `rust/Cargo.toml`:
- godot-rust is pinned to 0.5.0. Versions 0.5.1 to 0.5.6 fail to compile for 32-bit web (Variant alignment check).
- The web build uses `panic = abort` and no WebAssembly exceptions, because Godot's web player is built without them. If the page sticks on the Godot loading bar, open the browser console: a `__cpp_exception` error means this broke.
- Browsers cache the old `.wasm` for a few minutes after a deploy. Reload twice if a change doesn't show.

## Phone apps (on request)

`.github/workflows/build.yml` runs the Rust tests on every push. Its phone jobs run only when started by hand (Actions → Build → Run workflow):

1. **Android APK (debug)**: builds the Rust library for Android, checks the game starts, and exports `erins-first-incremental.apk`.
2. **iOS Rust library**: builds `liberins_first_incremental.ios.dylib` on a Mac runner.

Download results from the repo's **Actions** tab → latest run → **Artifacts**. Install the APK on an Android phone by opening it there (allow installs from that source when asked). The debug APK is signed with a throwaway debug key, which is fine for your own phone.

## On your own computer

You need [Rust](https://rustup.rs) and [Godot 4.7](https://godotengine.org/download).

### Play on desktop (fastest way to try changes)

    cd rust
    cargo build --release
    # Linux
    cp target/release/liberins_first_incremental.so ../godot/bin/liberins_first_incremental.linux.x86_64.so
    # macOS
    cp target/release/liberins_first_incremental.dylib ../godot/bin/liberins_first_incremental.macos.dylib
    # Windows
    copy target\release\erins_first_incremental.dll ..\godot\bin\erins_first_incremental.windows.x86_64.dll

Then open `godot/project.godot` in Godot and press Play. The window is phone-shaped; drag to resize.

### Android

1. In Godot: **Editor → Manage Export Templates → Download** (once).
2. Install Android Studio (for the Android SDK) and set its path in **Editor Settings → Export → Android**.
3. Build the Rust library for phones:

       rustup target add aarch64-linux-android
       cargo install cargo-ndk
       cd rust
       cargo ndk -t arm64-v8a build --release
       cp target/aarch64-linux-android/release/liberins_first_incremental.so ../godot/bin/liberins_first_incremental.android.arm64.so

4. With your phone plugged in and USB debugging on, use the Android button at the top right of the Godot editor to run it on the phone, or **Project → Export → Android**.

### iPhone (needs a Mac with Xcode and an Apple ID)

1. Build the library (or download it from the Actions artifacts):

       rustup target add aarch64-apple-ios
       cd rust
       cargo build --release --target aarch64-apple-ios
       cp target/aarch64-apple-ios/release/liberins_first_incremental.dylib ../godot/bin/liberins_first_incremental.ios.dylib

2. In Godot: **Project → Export → iOS**, fill in **App Store Team ID** (free Apple ID works for your own phone), and export. Open the Xcode project it makes and run it on your iPhone.

A free Apple ID lets the app run on your phone for 7 days before it needs reinstalling from Xcode. A paid Apple Developer account removes that limit.

## Your own creature pictures

All pictures live in `images/` (see `images/README.md`). `tools/sync_images.py` shrinks them and copies them into `godot/pics` and `godot/types`, which are not in git. GitHub does this on every build. On your own computer, run it before opening the project and after changing a picture:

    pip install pillow
    python3 tools/sync_images.py

Without it the game still runs, with drawn placeholders and letters in place of the pictures.

## Tests

    cd rust && cargo test --release          # rules
    cd rust && cargo run --release --example bot             # the bot plays the game and reports problems and times (under a minute)
    cd rust && cargo run --release --example bot -- --save   # the same, and saves the report as the one to compare with next time
    cd rust && cargo run --release --example tune            # find the HP again so the journey takes a year (once, at the end: see HANDOVER)
    cd rust && cargo run --release --example year            # when each region is reached and beaten
    cd godot && godot --path . --resolution 720x1280 --script res://tests/screenshots.gd -- /tmp   # screenshots

## The iPhone app (`app/`)

Needs Node 22, Python with Pillow, Rust with `rustup target add wasm32-unknown-unknown`, and `cargo install wasm-bindgen-cli --version 0.2.131 --locked`.

```sh
python3 tools/app_pics.py    # pictures and sounds, after changing images/
sh app/build-wasm.sh         # the rules, after changing rust/ or app/wasm/
cd app && npm ci
npm run dev                  # try it while changing it
npm run check                # find mistakes
npx vite build               # the finished app in app/dist
node tests/phone.mjs dist /tmp/phone 393 852
```

GitHub does all of this after every push and publishes it under `/app/`.
