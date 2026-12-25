#!/bin/sh
# Builds the game and puts it beside the page: struthio.wasm is committed,
# because the site is static files with no build step where it is served.
set -e
cd "$(dirname "$0")/.."
cargo build --lib --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/struthio.wasm struthio.wasm
ls -l struthio.wasm
