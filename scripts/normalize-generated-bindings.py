#!/usr/bin/env python3
"""Normalize generated frontend bindings so CI and local generation match.

`icp-bindgen` currently emits trailing spaces in some generated files. The
repository's diff gate rejects them, while CI regenerates and compares the
files byte-for-byte. Normalize line endings/trailing whitespace after every
generation so both paths agree.
"""

from __future__ import annotations

import sys
from pathlib import Path


def main(argv: list[str]) -> int:
    if not argv:
        print("usage: normalize-generated-bindings.py DIRECTORY [DIRECTORY ...]", file=sys.stderr)
        return 2
    for root in argv:
        root_path = Path(root)
        paths = [root_path] if root_path.is_file() else list(root_path.rglob("*"))
        for path in paths:
            if not path.is_file():
                continue
            text = path.read_text(encoding="utf-8")
            had_final_newline = text.endswith(("\n", "\r"))
            normalized = "\n".join(line.rstrip() for line in text.splitlines())
            if had_final_newline:
                normalized += "\n"
            if text != normalized:
                path.write_text(normalized, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))