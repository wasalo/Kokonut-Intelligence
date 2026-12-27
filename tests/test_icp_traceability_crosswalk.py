"""Field/lifecycle crosswalk fixture for legacy traceability vs ICP records.

Source parity metadata only. Verifies legacy columns/core record fields are
accounted for, secondary reference/food-safety tables and views remain
explicit, status vocabularies match source, and no lifecycle/field/port is
invented.
"""

from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "tests/fixtures/icp/traceability_crosswalk.json"
SCHEMA = ROOT / "schemas/postgres/143_traceability.sql"
CORE = ROOT / "rust/canisters/kokonut-core/src/lib.rs"
ALLOWED_DISPOSITIONS = {
    "mapped",
    "mapped-requires-owner-decision",
    "unmapped-owner-decision",
    "icp-only-owner-decision",
    "partially-mapped",
    "owner-decision",
}


def _load_fixture() -> dict:
    return json.loads(FIXTURE.read_text(encoding="utf-8"))


def _table_columns(table: str) -> list[str]:
    text = SCHEMA.read_text(encoding="utf-8")
    match = re.search(
        rf"CREATE TABLE IF NOT EXISTS {re.escape(table)} \((.*?)\n\);",
        text,
        re.DOTALL,
    )
    assert match is not None, f"missing legacy table {table}"
    columns: list[str] = []
    for line in match.group(1).splitlines():
        stripped = line.strip()
        if not stripped or stripped.startswith(("CONSTRAINT", "CHECK", "UNIQUE", "PRIMARY", "FOREIGN")):
            continue
        column = re.match(
            r"^([a-z][a-z0-9_]*)\s+(?:UUID|VARCHAR|NUMERIC|INTEGER|INT\b|BOOLEAN|TIMESTAMPTZ|JSONB|TEXT|DATE)\b",
            stripped,
            re.IGNORECASE,
        )
        if column:
            columns.append(column.group(1))
    return columns


def _rust_struct_fields(name: str) -> list[str]:
    source = CORE.read_text(encoding="utf-8")
    match = re.search(rf"pub struct {re.escape(name)} \{{(.*?)\n\}}", source, re.DOTALL)
    assert match is not None, f"missing core struct {name}"
    return re.findall(r"^\s*pub ([a-z][a-z0-9_]*):", match.group(1), re.MULTILINE)


def _rust_enum_variants(name: str) -> list[str]:
    source = CORE.read_text(encoding="utf-8")
    match = re.search(rf"pub enum {re.escape(name)} \{{(.*?)\n\}}", source, re.DOTALL)
    assert match is not None, f"missing core enum {name}"
    return re.findall(r"^\s*([A-Z][A-Za-z]+),", match.group(1), re.MULTILINE)


def test_primary_tables_account_for_every_legacy_column_and_core_field() -> None:
    fixture = _load_fixture()
    assert fixture["schema_version"] == 1
    assert fixture["fixture_kind"] == "field-crosswalk"
    for table, spec in fixture["tables"].items():
        assert list(spec["legacy_columns"]) == _table_columns(table), (
            f"{table} legacy columns differ"
        )
        core_fields = _rust_struct_fields(spec["target_record"])
        targets: list[str] = []
        for entry in spec["legacy_columns"].values():
            assert entry["disposition"] in ALLOWED_DISPOSITIONS
            assert entry["note"]
            if entry.get("icp") is not None:
                targets.append(entry["icp"].split(".")[0])
        for target, entry in spec["icp_only_fields"].items():
            assert entry["disposition"] in ALLOWED_DISPOSITIONS
            assert entry["note"]
            targets.append(target.split(".")[0])
        assert sorted(set(targets)) == sorted(core_fields), (
            f"{table} core fields differ: {sorted(set(targets))} vs {sorted(core_fields)}"
        )
        assert spec["lifecycle"]["icp_status_field"] is True
        assert spec["lifecycle"]["note"]


def test_secondary_tables_and_views_are_explicit_without_inventing_models() -> None:
    fixture = _load_fixture()
    schema_text = SCHEMA.read_text(encoding="utf-8")
    for table, spec in fixture["secondary_tables"].items():
        assert spec["columns"] == _table_columns(table), f"{table} columns differ"
        assert spec["disposition"] in ALLOWED_DISPOSITIONS
        assert spec["target"]
        assert spec["note"]
    views = fixture["views"]
    assert {entry["view"] for entry in views} == set(
        re.findall(r"CREATE OR REPLACE VIEW ([a-z_]+)", schema_text)
    )
    for entry in views:
        assert entry["disposition"] in ALLOWED_DISPOSITIONS
        assert entry["note"]


def test_status_vocabularies_match_source() -> None:
    fixture = _load_fixture()
    vocab = fixture["status_vocabularies"]
    assert vocab["core_traceability_event_types"] == _rust_enum_variants("TraceabilityEventType")
    assert vocab["core_custody_statuses"] == _rust_enum_variants("CustodyStatus")
    assert vocab["core_quality_statuses"] == _rust_enum_variants("QualityStatus")
    assert vocab["core_certificate_statuses"] == _rust_enum_variants("CertificateStatus")
    assert vocab["core_provenance_statuses"] == _rust_enum_variants("ProvenanceStatus")
    schema_text = SCHEMA.read_text(encoding="utf-8")
    for key in (
        "legacy_batch_statuses",
        "legacy_custody_statuses",
        "legacy_quality_statuses",
        "legacy_certificate_statuses",
        "legacy_provenance_statuses",
        "legacy_food_safety_statuses",
    ):
        for value in vocab[key]:
            assert f"'{value}'" in schema_text, f"{key} status missing from schema: {value}"


def test_boundary_notes_and_owner_decisions_are_explicit() -> None:
    fixture = _load_fixture()
    assert len(fixture["boundary_notes"]) >= 5
    assert any("append-only" in note and "status events" in note for note in fixture["boundary_notes"])
    assert any("no public traceability projection" in note for note in fixture["boundary_notes"])
    assert any("Chain metadata" in note for note in fixture["boundary_notes"])
    decisions = fixture["owner_decisions"]
    assert len(decisions) >= 4
    assert all("OD-14" in decision for decision in decisions)
    assert any("lifecycle" in decision for decision in decisions)
    assert any("secondary records" in decision for decision in decisions)
    assert any("Permissions" in decision for decision in decisions)
