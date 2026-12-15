"""Ensure the candidate acceptance-check mapping covers all 30 inventory checks."""

from __future__ import annotations

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INVENTORY = ROOT / "docs/refactor/icp/repository-transition-inventory.md"
MAPPING = ROOT / "docs/refactor/icp/retirement/candidate-acceptance-check-mapping.md"
ALLOWED_DISPOSITIONS = {
    "mapped-existing",
    "partially-mapped",
    "port-needed",
    "owner-decision",
}


def _inventory_checks() -> list[str]:
    checks: list[str] = []
    for line in INVENTORY.read_text(encoding="utf-8").splitlines():
        match = re.match(r"^\|\s*`(check-[^`]+\.py)`\s*\|", line)
        if match:
            checks.append(match.group(1))
    return checks


def _mapping_rows() -> dict[str, str]:
    rows: dict[str, str] = {}
    for line in MAPPING.read_text(encoding="utf-8").splitlines():
        match = re.match(
            r"^\|\s*`scripts/(check-[^`]+\.py)`\s*\|\s*.*?\|\s*([a-z-]+)\s*\|",
            line,
        )
        if match:
            rows[match.group(1)] = match.group(2)
    return rows


def test_mapping_covers_all_inventory_checks_with_valid_dispositions() -> None:
    inventory = _inventory_checks()
    mapping = _mapping_rows()
    assert len(inventory) == 30
    assert set(inventory) == set(mapping)
    assert all(disposition in ALLOWED_DISPOSITIONS for disposition in mapping.values())


def test_mapping_marks_non_claims_and_no_deletion() -> None:
    text = MAPPING.read_text(encoding="utf-8")
    assert "does **not** delete" in text
    assert "all **30** candidate disposable acceptance checks" in text
