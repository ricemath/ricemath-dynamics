#!/usr/bin/env bash
# Builds the npm package contents of wasm/js/: the WebAssembly module and the licence files.
# Run from anywhere. The copied files are git-ignored; never commit a built .wasm.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml"
cp "$root/target/wasm32-unknown-unknown/release/ricemath_dynamics_wasm.wasm" "$root/wasm/js/dynamics.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$root/$f" "$root/wasm/js/$f"; done
echo "wasm/js/: dynamics.wasm LICENSE-MIT LICENSE-APACHE NOTICE"
