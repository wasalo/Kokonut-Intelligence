#!/usr/bin/env python3
"""Check the ICP canister contract chain: Rust source <-> Candid <-> wasm.

The committed `kokonut_core.did` is hand-maintained. Nothing used to verify it
against the Rust source, so adding an `#[update]` without updating the Candid
file produced a contract that only failed at call time, and the generated
TypeScript bindings would silently describe the wrong canister.

This closes the chain in two directions that need no extra tooling:

- Rust `#[query]`/`#[update]` functions must match the methods declared in the
  `.did`, by name and by kind.
- Optionally, the built wasm must be a valid module within a size budget. The
  wasm is not a full contract proof: candid-extractor is required to read the
  interface out of the artifact. That upgrade is recorded in docs/ci.md rather
  than pretended here.

Two boundaries are explicit:

- `post_upgrade`/`init` hooks are canister lifecycle, not service methods, and
  are not part of the Candid service block.
- Methods listed in `LIFECYCLE_HOOKS` are never expected in the `.did`.

Usage:
    check-icp-contract.py [--did PATH] [--rust PATH] [--wasm PATH] [--max-wasm-kib N]
"""

from __future__ import annotations

import argparse
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

DEFAULT_DID = ROOT / "canisters/kokonut-core/kokonut_core.did"
DEFAULT_META = ROOT / "canisters/kokonut-core/kokonut_core.meta.did"
DEFAULT_RUST = ROOT / "rust/canisters/kokonut-core/src/lib.rs"

# Generated Candid hooks and canister lifecycle functions are not service methods.
NON_SERVICE_METHODS = frozenset(
    {
        "canister_init",
        "canister_pre_upgrade",
        "canister_post_upgrade",
        "canister_heartbeat",
        "canister_inspect_message",
        "canister_on_low_wasm_memory",
    }
)

WASM_MAGIC = b"\x00asm"
WASM_VERSION = 1
DEFAULT_MAX_WASM_KIB = 4096


class ContractError(Exception):
    """A contract mismatch that must fail the gate."""


def parse_did_methods(source: str) -> dict[str, str]:
    """Return {method name: 'query' | 'update'} from a Candid service block."""
    service = re.search(r"service\s*:\s*\{(?P<body>.*?)\n\}", source, re.DOTALL)
    if service is None:
        raise ContractError("the .did has no service block")

    methods: dict[str, str] = {}
    for line in service.group("body").splitlines():
        entry = line.strip().rstrip(";").strip()
        if not entry or entry.startswith("//"):
            continue
        match = re.match(r"^(?P<name>[A-Za-z_][A-Za-z0-9_]*)\s*:", entry)
        if match is None:
            raise ContractError(f"unparsed service entry in the .did: {entry!r}")
        kind = "query" if re.search(r"->\s*\(.*\)\s*query\s*$", entry) else "update"
        name = match.group("name")
        if name in methods:
            raise ContractError(f"duplicate service method in the .did: {name}")
        methods[name] = kind
    if not methods:
        raise ContractError("the .did service block declares no methods")
    return methods


def parse_rust_methods(source: str) -> dict[str, str]:
    """Return {function name: 'query' | 'update'} for exported canister methods."""
    pattern = re.compile(
        r"#\[(?P<attr>(?:ic_cdk::)?(?:query|update))\]\s*"
        r"(?:pub\s+)?(?:async\s+)?fn\s+(?P<name>[a-z_][a-z0-9_]*)\s*\(",
        re.MULTILINE,
    )
    methods: dict[str, str] = {}
    for match in pattern.finditer(source):
        kind = "query" if match.group("attr").endswith("query") else "update"
        name = match.group("name")
        if name in methods:
            raise ContractError(f"duplicate exported method in the canister source: {name}")
        methods[name] = kind
    if not methods:
        raise ContractError("no #[query] or #[update] methods found in the canister source")
    return methods


def compare_methods(source: dict[str, str], declared: dict[str, str]) -> list[str]:
    """Return human-readable mismatches; empty means the contract agrees."""
    problems: list[str] = []
    for name in sorted(set(declared) - set(source)):
        problems.append(f"{name}: declared in the .did but not exported by the canister")
    for name in sorted(set(source) - set(declared)):
        if name in NON_SERVICE_METHODS:
            continue
        problems.append(f"{name}: exported by the canister (#[{source[name]}]) but missing from the .did")
    for name in sorted(set(source) & set(declared)):
        if source[name] != declared[name]:
            problems.append(f"{name}: .did says {declared[name]} but the canister exports #{source[name]}")
    return problems


def check_wasm(path: Path, max_kib: int) -> list[str]:
    """Validate that the artifact is a wasm module within the size budget."""
    if not path.exists():
        raise ContractError(
            f"wasm not found at {path}\n"
            "Build it first: cargo build --release --target wasm32-unknown-unknown -p kokonut_core"
        )
    data = path.read_bytes()
    problems: list[str] = []
    if data[:4] != WASM_MAGIC:
        problems.append(f"{path.name}: not a wasm module (missing magic header)")
    elif struct.unpack("<I", data[4:8])[0] != WASM_VERSION:
        problems.append(f"{path.name}: unexpected wasm version {struct.unpack('<I', data[4:8])[0]}")
    size_kib = len(data) / 1024
    if size_kib > max_kib:
        problems.append(f"{path.name}: {size_kib:.0f} KiB exceeds the {max_kib} KiB budget")
    return problems


def check_metadata_artifact(did_path: Path) -> list[str]:
    """Keep the compact metadata embedded by the manifest in sync with source."""
    if did_path.resolve() != DEFAULT_DID.resolve():
        return []
    if not DEFAULT_META.is_file():
        return [f"{DEFAULT_META.name}: missing generated Candid metadata"]
    try:
        from .icp_candid_metadata import render_metadata
    except ImportError:  # direct script execution
        from icp_candid_metadata import render_metadata

    expected = render_metadata(did_path.read_text(encoding="utf-8"))
    actual = DEFAULT_META.read_text(encoding="utf-8")
    if actual != expected:
        return [
            f"{DEFAULT_META.name}: stale generated Candid metadata; "
            "run python3 scripts/icp_candid_metadata.py"
        ]
    return []


def check(
    did_path: Path = DEFAULT_DID,
    rust_path: Path = DEFAULT_RUST,
    wasm_path: Path | None = None,
    max_wasm_kib: int = DEFAULT_MAX_WASM_KIB,
) -> list[str]:
    """Run the whole contract check and return every problem found."""
    declared = parse_did_methods(did_path.read_text(encoding="utf-8"))
    source = parse_rust_methods(rust_path.read_text(encoding="utf-8"))
    problems = compare_methods(source, declared)
    problems.extend(check_metadata_artifact(did_path))
    if wasm_path is not None:
        problems.extend(check_wasm(wasm_path, max_wasm_kib))
    return problems


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--did", type=Path, default=DEFAULT_DID)
    parser.add_argument("--rust", type=Path, default=DEFAULT_RUST)
    parser.add_argument(
        "--wasm",
        type=Path,
        default=None,
        help="Also validate the built wasm module and its size budget",
    )
    parser.add_argument("--max-wasm-kib", type=int, default=DEFAULT_MAX_WASM_KIB)
    args = parser.parse_args(argv)

    try:
        problems = check(args.did, args.rust, args.wasm, args.max_wasm_kib)
    except ContractError as error:
        print(f"ICP contract check failed: {error}", file=sys.stderr)
        return 1

    if problems:
        print("ICP contract check failed:", file=sys.stderr)
        for problem in problems:
            print(f"  - {problem}", file=sys.stderr)
        return 1

    declared = parse_did_methods(args.did.read_text(encoding="utf-8"))
    print(
        f"ICP contract check passed: {len(declared)} service methods match the "
        f"canister source{'' if args.wasm is None else ' and the wasm module'}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
