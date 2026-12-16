"""Verify the owner-approved legacy inventory/harvest unit alias mapping.

The mapping is exact-alias only; no conversion factor or rounding policy is
invented. The closed ICP unit vocabulary remains the Rust `QuantityUnit` enum.
"""

from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "tests/fixtures/icp/inventory_unit_mapping.json"
FARM_RUST = ROOT / "rust/crates/kokonut-farm/src/lib.rs"
LEGACY_SCHEMA = ROOT / "schemas/postgres/003_operations.sql"


def _load_fixture() -> dict:
    return json.loads(FIXTURE.read_text(encoding="utf-8"))


def _quantity_units() -> dict[str, str]:
    source = FARM_RUST.read_text(encoding="utf-8")
    enum = re.search(r"pub enum QuantityUnit \{(.*?)\n\}", source, re.DOTALL)
    assert enum is not None, "QuantityUnit enum missing"
    variants = re.findall(r"^\s*([A-Z][A-Za-z]+),", enum.group(1), re.MULTILINE)
    as_str = source[source.index("impl QuantityUnit") : source.index("pub struct InventoryItem")]
    arms = dict(re.findall(r'Self::([A-Z][A-Za-z]+) => "([a-z]+)"', as_str))
    return {variant: arms[variant] for variant in variants}


def test_owner_approved_aliases_cover_exact_closed_unit_vocabulary() -> None:
    fixture = _load_fixture()
    assert fixture["schema_version"] == 1
    assert fixture["fixture_kind"] == "owner-approved-unit-mapping"
    assert fixture["decision_date"] == "2026-12-16"
    assert fixture["owner_decision"] == "OD-07"
    units = _quantity_units()
    aliases = fixture["aliases"]
    assert set(aliases) == set(units.values())
    for alias, entry in aliases.items():
        unit = entry["unit"]
        assert unit in units, f"unknown ICP unit {unit}"
        assert entry["code"] == units[unit], f"code mismatch for {alias}"
        assert alias == entry["code"], f"exact alias differs from closed code for {alias}"


def test_no_conversion_or_unknown_unit_default_is_invented() -> None:
    fixture = _load_fixture()
    assert fixture["loss_unit_same_mapping"] is True
    assert fixture["unknown_unit_policy"] == "reject-for-owner-review"
    assert "none" in fixture["conversion_policy"].lower()
    assert "no factor or rounding" in fixture["conversion_policy"].lower()
    schema = LEGACY_SCHEMA.read_text(encoding="utf-8")
    for token in ("kg, tonnes, bags, bunches, liters", "loss_unit VARCHAR"):
        assert token in schema
    assert "COALESCE" not in fixture["conversion_policy"]
