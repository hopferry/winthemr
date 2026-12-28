#!/usr/bin/env bash
# Builds stage.wasm for the studio, or with --check says whether it is current.
# The hash of the sources is kept next to it, because compilers differ.
set -euo pipefail
cd "$(dirname "$0")/../.."
# Only what decides behaviour; new fields elsewhere can wait for the next build.
sources() { find crates/stage-wasm/src crates/stage-wasm/Cargo.toml crates/theme/src/stage crates/theme/src/rules.rs crates/theme/src/scene.rs -type f ! -name '*tests.rs' | LC_ALL=C sort | xargs cat | tr -d '\r' | sha256sum | cut -d' ' -f1; }
if [ "${1:-}" = --check ]; then
  [ "$(sources)" = "$(cat crates/stage-wasm/stage.wasm.sources)" ] || { echo "crates/stage-wasm/stage.wasm is out of date: run crates/stage-wasm/build.sh" >&2; exit 1; }
  exit 0
fi
CARGO_INCREMENTAL=0 cargo build -q -p stage-wasm --profile wasm --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/wasm/stage_wasm.wasm crates/stage-wasm/stage.wasm
rm -rf target/wasm32-unknown-unknown target/wasm
sources > crates/stage-wasm/stage.wasm.sources
