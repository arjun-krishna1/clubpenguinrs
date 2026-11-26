#!/usr/bin/env bash
# Builds the game to WebAssembly and drops it next to web/index.html.
set -euo pipefail
cd "$(dirname "$0")"
rustup target add wasm32-unknown-unknown >/dev/null 2>&1 || true
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/waddle_cove.wasm web/game.wasm
echo "Built web/game.wasm — serve with: python3 -m http.server -d web 8080"
