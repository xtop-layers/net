#!/usr/bin/env bash
# Local CI for the xtop-layer-net repository.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
./scripts/structure.sh
