#!/usr/bin/env bash
# Run the ICP canister acceptance tests against a real PocketIC server.
#
# PocketIC is not vendored: this script downloads the pinned server binary and
# builds the kokonut_core + kokonut_ops Wasm artifacts into ignored paths under
# target/, then runs the Rust test suite. CI calls it; developers can run it
# directly.
#
# Requirements: cargo, curl, gzip, tar and either sha256sum or shasum. The
# script installs the pinned Binaryen 132 wasm-opt tool through
# scripts/install-binaryen.sh. No ICP CLI, dfx or Docker is needed.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

# Keep this in lockstep with the pocket-ic dev-dependency in
# rust/canisters/kokonut-core/Cargo.toml.
POCKET_IC_VERSION="${POCKET_IC_VERSION:-16.1.0}"
POCKET_IC_BIN="${POCKET_IC_BIN:-$PROJECT_DIR/target/pocket-ic-bin/pocket-ic}"
KOKONUT_CORE_WASM_RAW="${KOKONUT_CORE_WASM:-$PROJECT_DIR/target/wasm32-unknown-unknown/release/kokonut_core.wasm}"
KOKONUT_CORE_WASM_SHRINK="${KOKONUT_CORE_WASM_SHRINK:-${KOKONUT_CORE_WASM_RAW%.wasm}_shrunk.wasm}"
KOKONUT_CORE_WASM_MANIFEST="${KOKONUT_CORE_WASM_MANIFEST:-${KOKONUT_CORE_WASM_RAW%.wasm}_manifest.wasm}"
KOKONUT_CORE_CANDID_METADATA="$PROJECT_DIR/canisters/kokonut-core/kokonut_core.meta.did"
KOKONUT_OPS_WASM_RAW="${KOKONUT_OPS_WASM:-$PROJECT_DIR/target/wasm32-unknown-unknown/release/kokonut_ops_canister.wasm}"
KOKONUT_OPS_WASM_SHRINK="${KOKONUT_OPS_WASM_SHRINK:-${KOKONUT_OPS_WASM_RAW%.wasm}_shrunk.wasm}"
KOKONUT_OPS_WASM_MANIFEST="${KOKONUT_OPS_WASM_MANIFEST:-${KOKONUT_OPS_WASM_RAW%.wasm}_manifest.wasm}"
KOKONUT_OPS_CANDID="$PROJECT_DIR/canisters/kokonut-ops/kokonut_ops.did"
KOKONUT_FORMS_WASM_RAW="${KOKONUT_FORMS_WASM:-$PROJECT_DIR/target/wasm32-unknown-unknown/release/kokonut_forms_canister.wasm}"
KOKONUT_FORMS_WASM_SHRINK="${KOKONUT_FORMS_WASM_SHRINK:-${KOKONUT_FORMS_WASM_RAW%.wasm}_shrunk.wasm}"
KOKONUT_FORMS_WASM_MANIFEST="${KOKONUT_FORMS_WASM_MANIFEST:-${KOKONUT_FORMS_WASM_RAW%.wasm}_manifest.wasm}"
KOKONUT_FORMS_CANDID="$PROJECT_DIR/canisters/kokonut-forms/kokonut_forms.did"
KOKONUT_ANALYTICS_WASM_RAW="${KOKONUT_ANALYTICS_WASM:-$PROJECT_DIR/target/wasm32-unknown-unknown/release/kokonut_analytics_canister.wasm}"
KOKONUT_ANALYTICS_WASM_SHRINK="${KOKONUT_ANALYTICS_WASM_SHRINK:-${KOKONUT_ANALYTICS_WASM_RAW%.wasm}_shrunk.wasm}"
KOKONUT_ANALYTICS_WASM_MANIFEST="${KOKONUT_ANALYTICS_WASM_MANIFEST:-${KOKONUT_ANALYTICS_WASM_RAW%.wasm}_manifest.wasm}"
KOKONUT_ANALYTICS_CANDID="$PROJECT_DIR/canisters/kokonut-analytics/kokonut_analytics.did"
KOKONUT_STRATEGY_WASM_RAW="${KOKONUT_STRATEGY_WASM:-$PROJECT_DIR/target/wasm32-unknown-unknown/release/kokonut_strategy_canister.wasm}"
KOKONUT_STRATEGY_WASM_SHRINK="${KOKONUT_STRATEGY_WASM_SHRINK:-${KOKONUT_STRATEGY_WASM_RAW%.wasm}_shrunk.wasm}"
KOKONUT_STRATEGY_WASM_MANIFEST="${KOKONUT_STRATEGY_WASM_MANIFEST:-${KOKONUT_STRATEGY_WASM_RAW%.wasm}_manifest.wasm}"
KOKONUT_STRATEGY_CANDID="$PROJECT_DIR/canisters/kokonut-strategy/kokonut_strategy.did"
KOKONUT_FIELD_WASM_RAW="${KOKONUT_FIELD_WASM:-$PROJECT_DIR/target/wasm32-unknown-unknown/release/kokonut_field_canister.wasm}"
KOKONUT_FIELD_WASM_SHRINK="${KOKONUT_FIELD_WASM_SHRINK:-${KOKONUT_FIELD_WASM_RAW%.wasm}_shrunk.wasm}"
KOKONUT_FIELD_WASM_MANIFEST="${KOKONUT_FIELD_WASM_MANIFEST:-${KOKONUT_FIELD_WASM_RAW%.wasm}_manifest.wasm}"
KOKONUT_FIELD_CANDID="$PROJECT_DIR/canisters/kokonut-field/kokonut_field.did"
KOKONUT_IMPORT_WASM_RAW="${KOKONUT_IMPORT_WASM:-$PROJECT_DIR/target/wasm32-unknown-unknown/release/kokonut_import_canister.wasm}"
KOKONUT_IMPORT_WASM_SHRINK="${KOKONUT_IMPORT_WASM_SHRINK:-${KOKONUT_IMPORT_WASM_RAW%.wasm}_shrunk.wasm}"
KOKONUT_IMPORT_WASM_MANIFEST="${KOKONUT_IMPORT_WASM_MANIFEST:-${KOKONUT_IMPORT_WASM_RAW%.wasm}_manifest.wasm}"
KOKONUT_IMPORT_CANDID="$PROJECT_DIR/canisters/kokonut-import/kokonut_import.did"
KOKONUT_PROVIDER_WASM_RAW="${KOKONUT_PROVIDER_WASM:-$PROJECT_DIR/target/wasm32-unknown-unknown/release/kokonut_provider_canister.wasm}"
KOKONUT_PROVIDER_WASM_SHRINK="${KOKONUT_PROVIDER_WASM_SHRINK:-${KOKONUT_PROVIDER_WASM_RAW%.wasm}_shrunk.wasm}"
KOKONUT_PROVIDER_WASM_MANIFEST="${KOKONUT_PROVIDER_WASM_MANIFEST:-${KOKONUT_PROVIDER_WASM_RAW%.wasm}_manifest.wasm}"
KOKONUT_PROVIDER_CANDID="$PROJECT_DIR/canisters/kokonut-provider/kokonut_provider.did"
CARGO="${CARGO:-cargo}"

die() {
    echo "ci-icp-pocket-ic: $*" >&2
    exit 1
}

log() {
    echo "ci-icp-pocket-ic: $*"
}

wasm_opt() {
    local wasm="$1" optimized="${1}.wasm-opt"
    # Bound Binaryen inlining so a single function stays below the ICP 1,000,000
    # instruction complexity limit while keeping the pinned -Oz packaging pass.
    wasm-opt "$wasm" --inline-max-combined-binary-size=50000 -Oz \
        --enable-bulk-memory \
        --enable-sign-ext \
        --enable-mutable-globals \
        --enable-multivalue \
        --enable-reference-types \
        -o "$optimized"
    mv "$optimized" "$wasm"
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
    local binaryen_bin
    binaryen_bin="$("$SCRIPT_DIR/install-binaryen.sh")"
    export PATH="$binaryen_bin:$PATH"
    log "using $(wasm-opt --version) for manifest-equivalent optimization"

    log "building kokonut_core for wasm32-unknown-unknown (release)"
    command -v ic-wasm >/dev/null 2>&1 ||
        die "ic-wasm is required to validate the manifest's shrink:true artifact"
    "$CARGO" build --release --target wasm32-unknown-unknown --locked -p kokonut_core
    [ -f "$KOKONUT_CORE_WASM_RAW" ] ||
        die "expected wasm not found at $KOKONUT_CORE_WASM_RAW"
    ic-wasm "$KOKONUT_CORE_WASM_RAW" -o "$KOKONUT_CORE_WASM_SHRINK" shrink
    [ -f "$KOKONUT_CORE_WASM_SHRINK" ] ||
        die "expected shrunk wasm not found at $KOKONUT_CORE_WASM_SHRINK"

    # The Rust canister recipe embeds cargo:version, template:type and the
    # public candid:service metadata, shrinks with ic-wasm and then runs pinned
    # Binaryen 132 wasm-opt -Oz. Reproduce that artifact locally so the size
    # gate cannot pass a Wasm the manifest would reject.
    local metadata_stage1 metadata_stage2
    metadata_stage1="${KOKONUT_CORE_WASM_MANIFEST%.wasm}.meta1.wasm"
    metadata_stage2="${KOKONUT_CORE_WASM_MANIFEST%.wasm}.meta2.wasm"
    ic-wasm "$KOKONUT_CORE_WASM_SHRINK" -o "$metadata_stage1" \
        metadata cargo:version --data "$("$CARGO" --version)" --visibility private
    ic-wasm "$metadata_stage1" -o "$metadata_stage2" \
        metadata template:type --data "rust" --visibility private
    ic-wasm "$metadata_stage2" -o "$KOKONUT_CORE_WASM_MANIFEST" \
        metadata candid:service --file "$KOKONUT_CORE_CANDID_METADATA" --visibility public
    rm -f "$metadata_stage1" "$metadata_stage2"
    wasm_opt "$KOKONUT_CORE_WASM_MANIFEST"
    [ -f "$KOKONUT_CORE_WASM_MANIFEST" ] ||
        die "expected manifest-equivalent wasm not found at $KOKONUT_CORE_WASM_MANIFEST"
    local hidden_endpoints candid_file
    hidden_endpoints="$(mktemp)"
    printf '%s\n' canister_global_timer canister_post_upgrade >"$hidden_endpoints"
    for candid_file in \
        "$PROJECT_DIR/canisters/kokonut-core/kokonut_core.did" \
        "$KOKONUT_CORE_CANDID_METADATA"; do
        ic-wasm "$KOKONUT_CORE_WASM_MANIFEST" check-endpoints \
            --candid "$candid_file" \
            --hidden "$hidden_endpoints" ||
            die "the manifest artifact does not match $candid_file"
    done
    rm -f "$hidden_endpoints"
    KOKONUT_CORE_WASM="$KOKONUT_CORE_WASM_MANIFEST"
    export KOKONUT_CORE_WASM
    log "wasm ready at $KOKONUT_CORE_WASM (manifest-equivalent shrink:true + metadata artifact)"

    log "building kokonut_ops for wasm32-unknown-unknown (release)"
    "$CARGO" build --release --target wasm32-unknown-unknown --locked -p kokonut_ops_canister
    [ -f "$KOKONUT_OPS_WASM_RAW" ] ||
        die "expected wasm not found at $KOKONUT_OPS_WASM_RAW"
    ic-wasm "$KOKONUT_OPS_WASM_RAW" -o "$KOKONUT_OPS_WASM_SHRINK" shrink
    local ops_stage1 ops_stage2
    ops_stage1="${KOKONUT_OPS_WASM_MANIFEST%.wasm}.meta1.wasm"
    ops_stage2="${KOKONUT_OPS_WASM_MANIFEST%.wasm}.meta2.wasm"
    ic-wasm "$KOKONUT_OPS_WASM_SHRINK" -o "$ops_stage1" \
        metadata cargo:version --data "$("$CARGO" --version)" --visibility private
    ic-wasm "$ops_stage1" -o "$ops_stage2" \
        metadata template:type --data "rust" --visibility private
    ic-wasm "$ops_stage2" -o "$KOKONUT_OPS_WASM_MANIFEST" \
        metadata candid:service --file "$KOKONUT_OPS_CANDID" --visibility public
    rm -f "$ops_stage1" "$ops_stage2"
    wasm_opt "$KOKONUT_OPS_WASM_MANIFEST"
    [ -f "$KOKONUT_OPS_WASM_MANIFEST" ] ||
        die "expected ops wasm not found at $KOKONUT_OPS_WASM_MANIFEST"
    ic-wasm "$KOKONUT_OPS_WASM_MANIFEST" check-endpoints \
        --candid "$KOKONUT_OPS_CANDID" ||
        die "the ops manifest artifact does not match its Candid source"
    KOKONUT_OPS_WASM="$KOKONUT_OPS_WASM_MANIFEST"
    export KOKONUT_OPS_WASM
    log "wasm ready at $KOKONUT_OPS_WASM (manifest-equivalent shrink:true + metadata artifact)"

    log "building kokonut_forms for wasm32-unknown-unknown (release)"
    "$CARGO" build --release --target wasm32-unknown-unknown --locked -p kokonut_forms_canister
    [ -f "$KOKONUT_FORMS_WASM_RAW" ] ||
        die "expected wasm not found at $KOKONUT_FORMS_WASM_RAW"
    ic-wasm "$KOKONUT_FORMS_WASM_RAW" -o "$KOKONUT_FORMS_WASM_SHRINK" shrink
    local forms_stage1 forms_stage2
    forms_stage1="${KOKONUT_FORMS_WASM_MANIFEST%.wasm}.meta1.wasm"
    forms_stage2="${KOKONUT_FORMS_WASM_MANIFEST%.wasm}.meta2.wasm"
    ic-wasm "$KOKONUT_FORMS_WASM_SHRINK" -o "$forms_stage1" \
        metadata cargo:version --data "$("$CARGO" --version)" --visibility private
    ic-wasm "$forms_stage1" -o "$forms_stage2" \
        metadata template:type --data "rust" --visibility private
    ic-wasm "$forms_stage2" -o "$KOKONUT_FORMS_WASM_MANIFEST" \
        metadata candid:service --file "$KOKONUT_FORMS_CANDID" --visibility public
    rm -f "$forms_stage1" "$forms_stage2"
    wasm_opt "$KOKONUT_FORMS_WASM_MANIFEST"
    [ -f "$KOKONUT_FORMS_WASM_MANIFEST" ] ||
        die "expected forms wasm not found at $KOKONUT_FORMS_WASM_MANIFEST"
    ic-wasm "$KOKONUT_FORMS_WASM_MANIFEST" check-endpoints \
        --candid "$KOKONUT_FORMS_CANDID" ||
        die "the forms manifest artifact does not match its Candid source"
    KOKONUT_FORMS_WASM="$KOKONUT_FORMS_WASM_MANIFEST"
    export KOKONUT_FORMS_WASM
    log "wasm ready at $KOKONUT_FORMS_WASM (manifest-equivalent shrink:true + metadata artifact)"

    log "building kokonut_analytics for wasm32-unknown-unknown (release)"
    "$CARGO" build --release --target wasm32-unknown-unknown --locked -p kokonut_analytics_canister
    [ -f "$KOKONUT_ANALYTICS_WASM_RAW" ] ||
        die "expected analytics wasm not found at $KOKONUT_ANALYTICS_WASM_RAW"
    ic-wasm "$KOKONUT_ANALYTICS_WASM_RAW" -o "$KOKONUT_ANALYTICS_WASM_SHRINK" shrink
    local analytics_stage1 analytics_stage2
    analytics_stage1="${KOKONUT_ANALYTICS_WASM_MANIFEST%.wasm}.meta1.wasm"
    analytics_stage2="${KOKONUT_ANALYTICS_WASM_MANIFEST%.wasm}.meta2.wasm"
    ic-wasm "$KOKONUT_ANALYTICS_WASM_SHRINK" -o "$analytics_stage1" \
        metadata cargo:version --data "$("$CARGO" --version)" --visibility private
    ic-wasm "$analytics_stage1" -o "$analytics_stage2" \
        metadata template:type --data "rust" --visibility private
    ic-wasm "$analytics_stage2" -o "$KOKONUT_ANALYTICS_WASM_MANIFEST" \
        metadata candid:service --file "$KOKONUT_ANALYTICS_CANDID" --visibility public
    rm -f "$analytics_stage1" "$analytics_stage2"
    wasm_opt "$KOKONUT_ANALYTICS_WASM_MANIFEST"
    [ -f "$KOKONUT_ANALYTICS_WASM_MANIFEST" ] ||
        die "expected analytics wasm not found at $KOKONUT_ANALYTICS_WASM_MANIFEST"
    ic-wasm "$KOKONUT_ANALYTICS_WASM_MANIFEST" check-endpoints \
        --candid "$KOKONUT_ANALYTICS_CANDID" ||
        die "the analytics manifest artifact does not match its Candid source"
    KOKONUT_ANALYTICS_WASM="$KOKONUT_ANALYTICS_WASM_MANIFEST"
    export KOKONUT_ANALYTICS_WASM
    log "wasm ready at $KOKONUT_ANALYTICS_WASM (manifest-equivalent shrink:true + metadata artifact)"

    log "building kokonut_strategy for wasm32-unknown-unknown (release)"
    "$CARGO" build --release --target wasm32-unknown-unknown --locked -p kokonut_strategy_canister
    [ -f "$KOKONUT_STRATEGY_WASM_RAW" ] ||
        die "expected strategy wasm not found at $KOKONUT_STRATEGY_WASM_RAW"
    ic-wasm "$KOKONUT_STRATEGY_WASM_RAW" -o "$KOKONUT_STRATEGY_WASM_SHRINK" shrink
    local strategy_stage1 strategy_stage2
    strategy_stage1="${KOKONUT_STRATEGY_WASM_MANIFEST%.wasm}.meta1.wasm"
    strategy_stage2="${KOKONUT_STRATEGY_WASM_MANIFEST%.wasm}.meta2.wasm"
    ic-wasm "$KOKONUT_STRATEGY_WASM_SHRINK" -o "$strategy_stage1" \
        metadata cargo:version --data "$("$CARGO" --version)" --visibility private
    ic-wasm "$strategy_stage1" -o "$strategy_stage2" \
        metadata template:type --data "rust" --visibility private
    ic-wasm "$strategy_stage2" -o "$KOKONUT_STRATEGY_WASM_MANIFEST" \
        metadata candid:service --file "$KOKONUT_STRATEGY_CANDID" --visibility public
    rm -f "$strategy_stage1" "$strategy_stage2"
    wasm_opt "$KOKONUT_STRATEGY_WASM_MANIFEST"
    [ -f "$KOKONUT_STRATEGY_WASM_MANIFEST" ] ||
        die "expected strategy wasm not found at $KOKONUT_STRATEGY_WASM_MANIFEST"
    ic-wasm "$KOKONUT_STRATEGY_WASM_MANIFEST" check-endpoints \
        --candid "$KOKONUT_STRATEGY_CANDID" ||
        die "the strategy manifest artifact does not match its Candid source"
    KOKONUT_STRATEGY_WASM="$KOKONUT_STRATEGY_WASM_MANIFEST"
    export KOKONUT_STRATEGY_WASM
    log "wasm ready at $KOKONUT_STRATEGY_WASM (manifest-equivalent shrink:true + metadata artifact)"

    log "building kokonut_field for wasm32-unknown-unknown (release)"
    "$CARGO" build --release --target wasm32-unknown-unknown --locked -p kokonut_field_canister
    [ -f "$KOKONUT_FIELD_WASM_RAW" ] ||
        die "expected field wasm not found at $KOKONUT_FIELD_WASM_RAW"
    ic-wasm "$KOKONUT_FIELD_WASM_RAW" -o "$KOKONUT_FIELD_WASM_SHRINK" shrink
    local field_stage1 field_stage2
    field_stage1="${KOKONUT_FIELD_WASM_MANIFEST%.wasm}.meta1.wasm"
    field_stage2="${KOKONUT_FIELD_WASM_MANIFEST%.wasm}.meta2.wasm"
    ic-wasm "$KOKONUT_FIELD_WASM_SHRINK" -o "$field_stage1" \
        metadata cargo:version --data "$("$CARGO" --version)" --visibility private
    ic-wasm "$field_stage1" -o "$field_stage2" \
        metadata template:type --data "rust" --visibility private
    ic-wasm "$field_stage2" -o "$KOKONUT_FIELD_WASM_MANIFEST" \
        metadata candid:service --file "$KOKONUT_FIELD_CANDID" --visibility public
    rm -f "$field_stage1" "$field_stage2"
    wasm_opt "$KOKONUT_FIELD_WASM_MANIFEST"
    [ -f "$KOKONUT_FIELD_WASM_MANIFEST" ] ||
        die "expected field wasm not found at $KOKONUT_FIELD_WASM_MANIFEST"
    ic-wasm "$KOKONUT_FIELD_WASM_MANIFEST" check-endpoints \
        --candid "$KOKONUT_FIELD_CANDID" ||
        die "the field manifest artifact does not match its Candid source"
    KOKONUT_FIELD_WASM="$KOKONUT_FIELD_WASM_MANIFEST"
    export KOKONUT_FIELD_WASM
    log "wasm ready at $KOKONUT_FIELD_WASM (manifest-equivalent shrink:true + metadata artifact)"

    log "building kokonut_import for wasm32-unknown-unknown (release)"
    "$CARGO" build --release --target wasm32-unknown-unknown --locked -p kokonut_import_canister
    [ -f "$KOKONUT_IMPORT_WASM_RAW" ] ||
        die "expected import wasm not found at $KOKONUT_IMPORT_WASM_RAW"
    ic-wasm "$KOKONUT_IMPORT_WASM_RAW" -o "$KOKONUT_IMPORT_WASM_SHRINK" shrink
    local import_stage1 import_stage2
    import_stage1="${KOKONUT_IMPORT_WASM_MANIFEST%.wasm}.meta1.wasm"
    import_stage2="${KOKONUT_IMPORT_WASM_MANIFEST%.wasm}.meta2.wasm"
    ic-wasm "$KOKONUT_IMPORT_WASM_SHRINK" -o "$import_stage1" \
        metadata cargo:version --data "$("$CARGO" --version)" --visibility private
    ic-wasm "$import_stage1" -o "$import_stage2" \
        metadata template:type --data "rust" --visibility private
    ic-wasm "$import_stage2" -o "$KOKONUT_IMPORT_WASM_MANIFEST" \
        metadata candid:service --file "$KOKONUT_IMPORT_CANDID" --visibility public
    rm -f "$import_stage1" "$import_stage2"
    wasm_opt "$KOKONUT_IMPORT_WASM_MANIFEST"
    [ -f "$KOKONUT_IMPORT_WASM_MANIFEST" ] ||
        die "expected import wasm not found at $KOKONUT_IMPORT_WASM_MANIFEST"
    ic-wasm "$KOKONUT_IMPORT_WASM_MANIFEST" check-endpoints \
        --candid "$KOKONUT_IMPORT_CANDID" ||
        die "the import manifest artifact does not match its Candid source"
    KOKONUT_IMPORT_WASM="$KOKONUT_IMPORT_WASM_MANIFEST"
    export KOKONUT_IMPORT_WASM
    log "wasm ready at $KOKONUT_IMPORT_WASM (manifest-equivalent shrink:true + metadata artifact)"

    log "building kokonut_provider for wasm32-unknown-unknown (release)"
    "$CARGO" build --release --target wasm32-unknown-unknown --locked -p kokonut_provider_canister
    [ -f "$KOKONUT_PROVIDER_WASM_RAW" ] ||
        die "expected provider wasm not found at $KOKONUT_PROVIDER_WASM_RAW"
    ic-wasm "$KOKONUT_PROVIDER_WASM_RAW" -o "$KOKONUT_PROVIDER_WASM_SHRINK" shrink
    local provider_stage1 provider_stage2
    provider_stage1="${KOKONUT_PROVIDER_WASM_MANIFEST%.wasm}.meta1.wasm"
    provider_stage2="${KOKONUT_PROVIDER_WASM_MANIFEST%.wasm}.meta2.wasm"
    ic-wasm "$KOKONUT_PROVIDER_WASM_SHRINK" -o "$provider_stage1" \
        metadata cargo:version --data "$("$CARGO" --version)" --visibility private
    ic-wasm "$provider_stage1" -o "$provider_stage2" \
        metadata template:type --data "rust" --visibility private
    ic-wasm "$provider_stage2" -o "$KOKONUT_PROVIDER_WASM_MANIFEST" \
        metadata candid:service --file "$KOKONUT_PROVIDER_CANDID" --visibility public
    rm -f "$provider_stage1" "$provider_stage2"
    wasm_opt "$KOKONUT_PROVIDER_WASM_MANIFEST"
    [ -f "$KOKONUT_PROVIDER_WASM_MANIFEST" ] ||
        die "expected provider wasm not found at $KOKONUT_PROVIDER_WASM_MANIFEST"
    ic-wasm "$KOKONUT_PROVIDER_WASM_MANIFEST" check-endpoints \
        --candid "$KOKONUT_PROVIDER_CANDID" ||
        die "the provider manifest artifact does not match its Candid source"
    KOKONUT_PROVIDER_WASM="$KOKONUT_PROVIDER_WASM_MANIFEST"
    export KOKONUT_PROVIDER_WASM
    log "wasm ready at $KOKONUT_PROVIDER_WASM (manifest-equivalent shrink:true + metadata artifact)"
}

ensure_pocket_ic
ensure_wasm

# Validate the artifact itself: wasm magic, version and the size budget. The
# interface check above runs without the wasm so it can fail fast; this one runs
# only once there is an artifact to inspect.
if [ -x "$PROJECT_DIR/scripts/check_icp_contract.py" ] || [ -f "$PROJECT_DIR/scripts/check_icp_contract.py" ]; then
    log "validating the wasm artifact and contract chain"
    python3 "$PROJECT_DIR/scripts/check_icp_contract.py" --wasm "$KOKONUT_CORE_WASM"
    python3 "$PROJECT_DIR/scripts/check_icp_contract.py" \
        --did "$PROJECT_DIR/canisters/kokonut-ops/kokonut_ops.did" \
        --rust "$PROJECT_DIR/rust/canisters/kokonut-ops/src/lib.rs" \
        --wasm "$KOKONUT_OPS_WASM"
    python3 "$PROJECT_DIR/scripts/check_icp_contract.py" \
        --did "$PROJECT_DIR/canisters/kokonut-forms/kokonut_forms.did" \
        --rust "$PROJECT_DIR/rust/canisters/kokonut-forms/src/lib.rs" \
        --wasm "$KOKONUT_FORMS_WASM"
    python3 "$PROJECT_DIR/scripts/check_icp_contract.py" \
        --did "$PROJECT_DIR/canisters/kokonut-analytics/kokonut_analytics.did" \
        --rust "$PROJECT_DIR/rust/canisters/kokonut-analytics/src/lib.rs" \
        --wasm "$KOKONUT_ANALYTICS_WASM"
    python3 "$PROJECT_DIR/scripts/check_icp_contract.py" \
        --did "$PROJECT_DIR/canisters/kokonut-strategy/kokonut_strategy.did" \
        --rust "$PROJECT_DIR/rust/canisters/kokonut-strategy/src/lib.rs" \
        --wasm "$KOKONUT_STRATEGY_WASM"
    python3 "$PROJECT_DIR/scripts/check_icp_contract.py" \
        --did "$PROJECT_DIR/canisters/kokonut-field/kokonut_field.did" \
        --rust "$PROJECT_DIR/rust/canisters/kokonut-field/src/lib.rs" \
        --wasm "$KOKONUT_FIELD_WASM"
    python3 "$PROJECT_DIR/scripts/check_icp_contract.py" \
        --did "$PROJECT_DIR/canisters/kokonut-import/kokonut_import.did" \
        --rust "$PROJECT_DIR/rust/canisters/kokonut-import/src/lib.rs" \
        --wasm "$KOKONUT_IMPORT_WASM"
    python3 "$PROJECT_DIR/scripts/check_icp_contract.py" \
        --did "$PROJECT_DIR/canisters/kokonut-provider/kokonut_provider.did" \
        --rust "$PROJECT_DIR/rust/canisters/kokonut-provider/src/lib.rs" \
        --wasm "$KOKONUT_PROVIDER_WASM"
fi

export POCKET_IC_BIN
export KOKONUT_CORE_WASM
export KOKONUT_OPS_WASM
export KOKONUT_FORMS_WASM
export KOKONUT_ANALYTICS_WASM
export KOKONUT_STRATEGY_WASM
export KOKONUT_FIELD_WASM
export KOKONUT_IMPORT_WASM
export KOKONUT_PROVIDER_WASM

log "running the Rust test suite (unit tests plus PocketIC acceptance tests)"
"$CARGO" test --workspace --locked "$@"
