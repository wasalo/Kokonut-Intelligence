#!/usr/bin/env bash
# Build the feature-instrumented canister and run the attestation budget probe.
# The production/default Wasm does not contain the instrumentation.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

POCKET_IC_BIN="${POCKET_IC_BIN:-$ROOT/target/pocket-ic-bin/pocket-ic}"
if [[ ! -x "$POCKET_IC_BIN" ]]; then
  echo "PocketIC server not found at $POCKET_IC_BIN" >&2
  echo "Run scripts/ci-icp-pocket-ic.sh once to provision it." >&2
  exit 1
fi

TARGET_DIR="$ROOT/target/budget"
cargo build \
  --release \
  --target wasm32-unknown-unknown \
  --target-dir "$TARGET_DIR" \
  -p kokonut_core \
  --features budget-instrumentation

KOKONUT_CORE_WASM="$TARGET_DIR/wasm32-unknown-unknown/release/kokonut_core.wasm" \
POCKET_IC_BIN="$POCKET_IC_BIN" \
  cargo test -p kokonut_core --test upgrade_persistence attestation_budget_probe \
  -- --ignored --nocapture