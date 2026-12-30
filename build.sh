#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"
(cd crate && cargo test --locked)
(cd crate && cargo clippy --tests -- -D warnings)
(cd crate && cargo clippy --target wasm32-unknown-unknown -- -D warnings)
(cd crate && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/plate_layout.wasm -o plate-layout/plate-layout.wasm
solidcraft-cli plugin check plate-layout
solidcraft-cli plugin test plate-layout --require-cases
node scripts/check-docs.mjs
node scripts/check-dialogs.mjs plate-layout
