#!/bin/sh
# Turns the game rules into WebAssembly for the app: app/src/wasm/. Needs the Rust target wasm32-unknown-unknown and
# `cargo install wasm-bindgen-cli --version 0.2.131 --locked`.
set -e
cd "$(dirname "$0")/wasm"
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir ../src/wasm target/wasm32-unknown-unknown/release/erin_web.wasm
ls -la ../src/wasm
