#!/usr/bin/env bash
# Install the pinned Binaryen 132 release used by the Rust canister recipe and
# the PocketIC acceptance path. Prints the bin directory on stdout; logs go to
# stderr so command substitution captures only the path.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

BINARYEN_VERSION="132"
EXPECTED_WASM_OPT_VERSION="wasm-opt version 132 (version_132)"

log() {
    printf 'install-binaryen: %s\n' "$*" >&2
}

die() {
    printf 'install-binaryen: %s\n' "$*" >&2
    exit 1
}

case "$(uname -s)-$(uname -m)" in
    Linux-x86_64 | Linux-amd64)
        asset="binaryen-version_132-x86_64-linux.tar.gz"
        sha256="195ddc94f9bc89f45abdabb0b9eea86023d727ba90eac8b35b80f2544fc30572"
        ;;
    Darwin-arm64)
        asset="binaryen-version_132-arm64-macos.tar.gz"
        sha256="98aad827847af7ef990ed7098d885725c8e5b5aae75073403635617ae4e259aa"
        ;;
    Darwin-x86_64)
        asset="binaryen-version_132-x86_64-macos.tar.gz"
        sha256="40c3de90bb3766bd0282a895e139a6f50253dba49b4f5bb89e66faca162d832e"
        ;;
    *)
        die "unsupported platform $(uname -s) $(uname -m); pinned Binaryen $BINARYEN_VERSION archives are verified for Linux x86_64, Darwin arm64 and Darwin x86_64"
        ;;
esac

install_root="$PROJECT_DIR/target"
install_dir="$install_root/binaryen-version_${BINARYEN_VERSION}"
bin_dir="$install_dir/bin"

verify_binary() {
    [ -x "$bin_dir/wasm-opt" ] || return 1
    [ "$("$bin_dir/wasm-opt" --version 2>/dev/null || true)" = "$EXPECTED_WASM_OPT_VERSION" ]
}

if verify_binary; then
    printf '%s\n' "$bin_dir"
    exit 0
fi

command -v curl >/dev/null 2>&1 || die "curl is required to download Binaryen $BINARYEN_VERSION"
command -v tar >/dev/null 2>&1 || die "tar is required to unpack Binaryen $BINARYEN_VERSION"
if command -v sha256sum >/dev/null 2>&1; then
    checksum_cmd="sha256sum"
elif command -v shasum >/dev/null 2>&1; then
    checksum_cmd="shasum"
else
    die "sha256sum or shasum is required to verify the Binaryen archive"
fi

mkdir -p "$install_root"
tmp_dir="$(mktemp -d "$install_root/.binaryen-download.XXXXXX")"
trap 'rm -rf "$tmp_dir"' EXIT

url="https://github.com/WebAssembly/binaryen/releases/download/version_${BINARYEN_VERSION}/${asset}"
log "downloading $asset"
curl --fail --silent --show-error --location --max-time 900 "$url" -o "$tmp_dir/$asset" ||
    die "failed to download $url"

if [ "$checksum_cmd" = "sha256sum" ]; then
    printf '%s  %s\n' "$sha256" "$tmp_dir/$asset" | sha256sum -c - >/dev/null ||
        die "checksum mismatch for $asset"
else
    printf '%s  %s\n' "$sha256" "$tmp_dir/$asset" | shasum -a 256 -c - >/dev/null ||
        die "checksum mismatch for $asset"
fi

tar -xzf "$tmp_dir/$asset" -C "$tmp_dir"
extracted="$tmp_dir/binaryen-version_${BINARYEN_VERSION}"
[ -x "$extracted/bin/wasm-opt" ] || die "archive did not contain bin/wasm-opt"
rm -rf "$install_dir"
mv "$extracted" "$install_dir"

[ "$("$bin_dir/wasm-opt" --version)" = "$EXPECTED_WASM_OPT_VERSION" ] ||
    die "extracted wasm-opt is not Binaryen $BINARYEN_VERSION"
log "installed Binaryen $BINARYEN_VERSION at $install_dir"
printf '%s\n' "$bin_dir"
