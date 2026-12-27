#!/usr/bin/env bash
# Builds the WebAssembly module and puts it in wasm/js as hep_spectral.wasm.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build --locked --release --target wasm32-unknown-unknown -p ricemath-hep-spectral-wasm
cp target/wasm32-unknown-unknown/release/ricemath_hep_spectral_wasm.wasm wasm/js/hep_spectral.wasm
cp NOTICE LICENSE-MIT LICENSE-APACHE wasm/js/
