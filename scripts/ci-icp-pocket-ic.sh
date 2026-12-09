#!/usr/bin/env bash
# Run the ICP canister acceptance tests against a real PocketIC server.
#
# PocketIC is not vendored: this script downloads the pinned server binary and
# builds the kokonut_core Wasm into ignored paths under target/, then runs the
# Rust test suite. CI calls it; developers can run it directly.
#
# Requirements: cargo, curl, gzip. No ICP CLI, dfx or Docker is needed.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

# Keep this in lockstep with the pocket-ic dev-dependency in
# rust/canisters/kokonut-core/Cargo.toml.
POCKET_IC_VERSION="${POCKET_IC_VERSION:-16.1.0}"
POCKET_IC_BIN="${POCKET_IC_BIN:-$PROJECT_DIR/target/pocket-ic-bin/pocket-ic}"
KOKONUT_CORE_WASM_RAW="${KOKONUT_CORE_WASM:-$PROJECT_DIR/target/wasm32-unknown-unknown/release/kokonut_core.wasm}"
KOKONUT_CORE_WASM_SHRINK="${KOKONUT_CORE_WASM_SHRINK:-${KOKONUT_CORE_WASM_RAW%.wasm}_shrunk.wasm}"
CARGO="${CARGO:-cargo}"

die() {
    echo "ci-icp-pocket-ic: $*" >&2
    exit 1
}

log() {
    echo "ci-icp-pocket-ic: $*"
}

pocket_ic_asset() {
    local os arch
    case "$(uname -s)" in
        Darwin) os="darwin" ;;
        Linux) os="linux" ;;
        *) die "unsupported operating system: $(uname -s)" ;;
    esac
    case "$(uname -m)" in
        arm64 | aarch64) arch="arm64" ;;
        x86_64 | amd64) arch="x86_64" ;;
        *) die "unsupported architecture: $(uname -m)" ;;
    esac
    echo "pocket-ic-$arch-$os.gz"
}

ensure_pocket_ic() {
    if [ -x "$POCKET_IC_BIN" ]; then
        log "using existing PocketIC server at $POCKET_IC_BIN"
        return
    fi

    command -v curl >/dev/null 2>&1 || die "curl is required to download PocketIC"
    command -v gzip >/dev/null 2>&1 || die "gzip is required to unpack PocketIC"

    local asset url tmp_dir
    asset="$(pocket_ic_asset)"
    url="https://github.com/dfinity/pocketic/releases/download/$POCKET_IC_VERSION/$asset"
    tmp_dir="$(mktemp -d)"
    trap 'rm -rf "$tmp_dir"' RETURN

    log "downloading PocketIC $POCKET_IC_VERSION ($asset)"
    curl --fail --silent --show-error --location --max-time 900 \
        "$url" -o "$tmp_dir/pocket-ic.gz" ||
        die "failed to download $url"

    mkdir -p "$(dirname "$POCKET_IC_BIN")"
    gzip -dc "$tmp_dir/pocket-ic.gz" >"$POCKET_IC_BIN"
    chmod +x "$POCKET_IC_BIN"

    "$POCKET_IC_BIN" --version >/dev/null 2>&1 ||
        die "the downloaded PocketIC binary does not run on this host"
    log "PocketIC server ready at $POCKET_IC_BIN"
}

ensure_wasm() {
    log "building kokonut_core for wasm32-unknown-unknown (release)"
    command -v ic-wasm >/dev/null 2>&1 ||
        die "ic-wasm is required to validate the manifest's shrink:true artifact"
    "$CARGO" build --release --target wasm32-unknown-unknown --locked -p kokonut_core
    [ -f "$KOKONUT_CORE_WASM_RAW" ] ||
        die "expected wasm not found at $KOKONUT_CORE_WASM_RAW"
    ic-wasm "$KOKONUT_CORE_WASM_RAW" -o "$KOKONUT_CORE_WASM_SHRINK" shrink
    [ -f "$KOKONUT_CORE_WASM_SHRINK" ] ||
        die "expected shrunk wasm not found at $KOKONUT_CORE_WASM_SHRINK"
    KOKONUT_CORE_WASM="$KOKONUT_CORE_WASM_SHRINK"
    export KOKONUT_CORE_WASM
    log "wasm ready at $KOKONUT_CORE_WASM (manifest-equivalent shrink:true artifact)"
}

ensure_pocket_ic
ensure_wasm

# Validate the artifact itself: wasm magic, version and the size budget. The
# interface check above runs without the wasm so it can fail fast; this one runs
# only once there is an artifact to inspect.
if [ -x "$PROJECT_DIR/scripts/check_icp_contract.py" ] || [ -f "$PROJECT_DIR/scripts/check_icp_contract.py" ]; then
    log "validating the wasm artifact and contract chain"
    python3 "$PROJECT_DIR/scripts/check_icp_contract.py" --wasm "$KOKONUT_CORE_WASM"
fi

export POCKET_IC_BIN
export KOKONUT_CORE_WASM

log "running the Rust test suite (unit tests plus PocketIC acceptance tests)"
"$CARGO" test --workspace --locked "$@"
