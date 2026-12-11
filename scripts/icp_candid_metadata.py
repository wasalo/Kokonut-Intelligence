#!/usr/bin/env python3
"""Generate the compact Candid metadata artifact embedded by `icp build`.

The readable `kokonut_core.did` remains the source of truth and the input to
`npm run generate:icp-bindings`. `canister.yaml` points at the generated
comment-free, whitespace-compacted `kokonut_core.meta.did` so the public
`candid:service` metadata does not consume the fixed Wasm budget with comments.

Usage:
    python3 scripts/icp_candid_metadata.py          # write the artifact
    python3 scripts/icp_candid_metadata.py --check  # fail if it is stale
"""

from __future__ import annotations

import argparse
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "canisters/kokonut-core/kokonut_core.did"
METADATA = ROOT / "canisters/kokonut-core/kokonut_core.meta.did"


def _compact_candid_line(line: str) -> str:
    """Compact one Candid line outside quoted strings."""
    punctuation = set("{}()=:[],;")
    out: list[str] = []
    pending_space = False
    in_string = False
    escape = False
    index = 0
    while index < len(line):
        char = line[index]
        if in_string:
            out.append(char)
            if escape:
                escape = False
            elif char == "\\":
                escape = True
            elif char == '"':
                in_string = False
            index += 1
            continue
        if char == '"':
            if pending_space and out and out[-1] not in punctuation:
                out.append(" ")
            pending_space = False
            out.append(char)
            in_string = True
            index += 1
            continue
        if char == "/" and index + 1 < len(line) and line[index + 1] == "/":
            break
        if char.isspace():
            pending_space = True
            index += 1
            continue
        if char in punctuation:
            pending_space = False
            out.append(char)
            index += 1
            continue
        if pending_space and out and out[-1] not in punctuation:
            out.append(" ")
        pending_space = False
        out.append(char)
        index += 1
    return "".join(out)


def render_metadata(source: str) -> str:
    """Strip comments and compact whitespace without changing Candid tokens.

    Whitespace is only required between word tokens such as `vec text`. It is
    optional around punctuation, so it is removed there. Source line boundaries
    are preserved for reviewability; quoted field names and string escapes are
    copied verbatim.
    """
    lines = [
        _compact_candid_line(line.strip())
        for line in source.splitlines()
        if line.strip() and not line.lstrip().startswith("//")
    ]
    return "\n".join(line for line in lines if line) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check",
        action="store_true",
        help="fail if the committed metadata artifact is stale",
    )
    args = parser.parse_args()

    expected = render_metadata(SOURCE.read_text())
    if args.check:
        actual = METADATA.read_text() if METADATA.is_file() else ""
        if actual != expected:
            print(
                "ICP Candid metadata is stale: run "
                "python3 scripts/icp_candid_metadata.py and commit "
                f"{METADATA.relative_to(ROOT)}",
                flush=True,
            )
            return 1
        print("ICP Candid metadata matches the readable source")
        return 0

    METADATA.write_text(expected)
    print(f"wrote {METADATA.relative_to(ROOT)} ({len(expected)} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())