"""Pin the Binaryen 132 wasm-opt packaging pass across recipe and CI paths.

The Rust canister recipe is a checked-in copy of the official
`@dfinity/rust@v3.4.0` steps with a pinned `wasm-opt -Oz` pass. The manifest
build and the PocketIC acceptance script must both produce the same optimized
artifact under the current 5120 KiB budget.
"""

from __future__ import annotations

import re
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[1]
RECIPE = ROOT / "recipes" / "rust-wasm-opt.hbs"
INSTALL_SCRIPT = ROOT / "scripts" / "install-binaryen.sh"
POCKET_SCRIPT = ROOT / "scripts" / "ci-icp-pocket-ic.sh"
FRONTEND_MANIFEST = ROOT / "canisters" / "kokonut-frontend" / "canister.yaml"

RUST_CANISTERS = (
    "kokonut-core",
    "kokonut-ops",
    "kokonut-forms",
    "kokonut-analytics",
    "kokonut-strategy",
    "kokonut-field",
    "kokonut-import",
    "kokonut-provider",
)

WASM_OPT_FLAGS = {
    "--enable-bulk-memory",
    "--enable-sign-ext",
    "--enable-mutable-globals",
    "--enable-multivalue",
    "--enable-reference-types",
}

BINARYEN_CHECKSUMS = {
    "binaryen-version_132-x86_64-linux.tar.gz": "195ddc94f9bc89f45abdabb0b9eea86023d727ba90eac8b35b80f2544fc30572",
    "binaryen-version_132-arm64-macos.tar.gz": "98aad827847af7ef990ed7098d885725c8e5b5aae75073403635617ae4e259aa",
    "binaryen-version_132-x86_64-macos.tar.gz": "40c3de90bb3766bd0282a895e139a6f50253dba49b4f5bb89e66faca162d832e",
}

POCKET_ARTIFACT_VARS = (
    "KOKONUT_CORE_WASM_MANIFEST",
    "KOKONUT_OPS_WASM_MANIFEST",
    "KOKONUT_FORMS_WASM_MANIFEST",
    "KOKONUT_ANALYTICS_WASM_MANIFEST",
    "KOKONUT_STRATEGY_WASM_MANIFEST",
    "KOKONUT_FIELD_WASM_MANIFEST",
    "KOKONUT_IMPORT_WASM_MANIFEST",
    "KOKONUT_PROVIDER_WASM_MANIFEST",
)


def _manifest(directory: str) -> dict:
    path = ROOT / "canisters" / directory / "canister.yaml"
    return yaml.safe_load(path.read_text(encoding="utf-8"))


def test_every_rust_manifest_uses_the_pinned_local_recipe() -> None:
    for directory in RUST_CANISTERS:
        manifest = _manifest(directory)
        recipe = manifest["recipe"]
        assert recipe["type"] == "file://recipes/rust-wasm-opt.hbs", directory
        configuration = recipe["configuration"]
        assert configuration["shrink"] is True, directory
        assert configuration["candid"], directory
        candid = ROOT / "canisters" / directory / configuration["candid"]
        assert candid.is_file(), candid


def test_the_frontend_does_not_use_the_rust_recipe() -> None:
    manifest = yaml.safe_load(FRONTEND_MANIFEST.read_text(encoding="utf-8"))
    assert manifest["recipe"]["type"] == "@dfinity/static-site@v0.4.0"


def test_the_recipe_keeps_official_rust_steps_and_adds_pinned_wasm_opt() -> None:
    text = RECIPE.read_text(encoding="utf-8")
    assert "cargo build --package" in text
    assert "--target wasm32-unknown-unknown --release" in text
    assert "wasm32-unknown-unknown/release/" in text
    assert 'metadata "cargo:version"' in text
    assert 'metadata "template:type"' in text
    assert 'metadata "candid:service"' in text
    assert "shrink --keep-name-section" in text
    assert "wasm-opt not found" in text
    assert "wasm-opt version 132 (version_132)" in text
    assert (
        'wasm-opt "$ICP_WASM_OUTPUT_PATH" --inline-max-combined-binary-size=50000 -Oz'
        in text
    )
    assert WASM_OPT_FLAGS <= set(re.findall(r"--enable-[a-z-]+", text))
    assert 'mv "${ICP_WASM_OUTPUT_PATH}.wasm-opt" "$ICP_WASM_OUTPUT_PATH"' in text
    # The wasm-opt pass runs after Candid metadata and shrink so both stay on
    # the final artifact.
    assert text.index('metadata "candid:service"') < text.index("shrink --keep-name-section")
    assert text.index("shrink --keep-name-section") < text.index(
        'wasm-opt "$ICP_WASM_OUTPUT_PATH" --inline-max-combined-binary-size=50000 -Oz'
    )


def test_the_binaryen_installer_is_version_and_checksum_pinned() -> None:
    text = INSTALL_SCRIPT.read_text(encoding="utf-8")
    assert 'BINARYEN_VERSION="132"' in text
    assert "wasm-opt version 132 (version_132)" in text
    assert "https://github.com/WebAssembly/binaryen/releases/download/version_${BINARYEN_VERSION}" in text
    for asset, checksum in BINARYEN_CHECKSUMS.items():
        assert asset in text, asset
        assert checksum in text, asset
    assert "sha256sum -c -" in text
    assert "shasum -a 256 -c -" in text
    # stdout is consumed with command substitution to extend PATH.
    assert "printf '%s\\n' \"$bin_dir\"" in text


def test_the_pocket_ic_path_reproduces_the_optimized_manifest_artifact() -> None:
    text = POCKET_SCRIPT.read_text(encoding="utf-8")
    assert '"$SCRIPT_DIR/install-binaryen.sh"' in text
    assert 'wasm-opt "$wasm" --inline-max-combined-binary-size=50000 -Oz' in text
    assert WASM_OPT_FLAGS <= set(re.findall(r"--enable-[a-z-]+", text))
    for var in POCKET_ARTIFACT_VARS:
        assert f'wasm_opt "${var}"' in text, var
    # Every optimized artifact is endpoint-checked after optimization.
    for var in POCKET_ARTIFACT_VARS:
        call = text.index(f'wasm_opt "${var}"')
        check = text.index("check-endpoints", call)
        assert check > call, var
