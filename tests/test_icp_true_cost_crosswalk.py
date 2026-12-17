"""Field/computation crosswalk fixture for legacy true cost vs ICP records.

Source parity metadata only. Verifies every legacy primary table column and
core LedgerEntry/CapitalFlow field is accounted for, secondary tables/views
remain explicit, status vocabularies match source, and observed statement facts
exist in both legacy analytics and core kernel sources.
"""

from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "tests/fixtures/icp/true_cost_crosswalk.json"
SCHEMA = ROOT / "schemas/postgres/062_true_cost_accounting.sql"
CORE_RUST = ROOT / "rust/crates/kokonut-true-cost/src/lib.rs"
LEGACY_ANALYTICS = ROOT / "services/analytics/true_cost_accounting.py"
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
    source = CORE_RUST.read_text(encoding="utf-8")
    match = re.search(rf"pub struct {re.escape(name)} \{{(.*?)\n\}}", source, re.DOTALL)
    assert match is not None, f"missing core struct {name}"
    return re.findall(r"^\s*pub ([a-z][a-z0-9_]*):", match.group(1), re.MULTILINE)


def _rust_enum_variants(name: str) -> list[str]:
    source = CORE_RUST.read_text(encoding="utf-8")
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
        target_roots: list[str] = []
        for entry in spec["legacy_columns"].values():
            assert entry["disposition"] in ALLOWED_DISPOSITIONS
            assert entry["note"]
            if entry.get("icp") is not None:
                target_roots.append(entry["icp"].split(".")[0])
        for target, entry in spec["icp_only_fields"].items():
            assert entry["disposition"] in ALLOWED_DISPOSITIONS
            assert entry["note"]
            target_roots.append(target.split(".")[0])
        assert sorted(set(target_roots)) == sorted(core_fields), (
            f"{table} core fields differ: {sorted(set(target_roots))} vs {sorted(core_fields)}"
        )
        assert spec["lifecycle"]["icp_status_field"] is True
        assert spec["lifecycle"]["note"]


def test_secondary_tables_and_views_are_explicit_without_claiming_a_port() -> None:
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


def test_status_and_vocabulary_snapshots_match_source() -> None:
    fixture = _load_fixture()
    vocab = fixture["status_vocabularies"]
    assert vocab["core_ledger_entry_status"] == _rust_enum_variants("LedgerEntryStatus")
    assert vocab["core_cost_categories"] == _rust_enum_variants("CostCategory")
    assert vocab["core_valuation_methods"] == _rust_enum_variants("ValuationMethod")
    assert vocab["core_capital_flow_types"] == _rust_enum_variants("CapitalFlowType")
    schema_text = SCHEMA.read_text(encoding="utf-8")
    for value in vocab["core_capital_flow_types"]:
        assert f"'{value.lower()}'" in schema_text, f"legacy flow_type value missing from schema: {value}"
    for key in (
        "legacy_ledger_statuses",
        "legacy_social_valuation_methods",
        "legacy_safety_statuses",
        "legacy_living_wage_statuses",
        "legacy_materiality_statuses",
    ):
        for value in vocab[key]:
            assert f"'{value}'" in schema_text, f"{key} value missing from schema: {value}"


def test_statement_computation_facts_match_legacy_and_core_sources() -> None:
    fixture = _load_fixture()
    computation = fixture["computations"]["true_cost_statement"]
    legacy_source = (ROOT / computation["legacy_source"]).read_text(encoding="utf-8")
    core_source = (ROOT / computation["core_source"]).read_text(encoding="utf-8")
    assert computation["legacy_source"] == "services/analytics/true_cost_accounting.py"
    assert computation["core_source"] == "rust/crates/kokonut-true-cost/src/lib.rs"
    for fact in computation["legacy_facts"]:
        assert fact in legacy_source, f"missing legacy fact: {fact}"
    for fact in computation["core_facts"]:
        assert fact in core_source, f"missing core fact: {fact}"
    assert computation["parity_status"] == "partial-owner-decision"
    assert computation["note"]


def test_boundary_notes_and_owner_decisions_are_explicit() -> None:
    fixture = _load_fixture()
    assert len(fixture["boundary_notes"]) >= 4
    decisions = fixture["owner_decisions"]
    assert len(decisions) >= 4
    assert all("OD-13" in decision for decision in decisions)
    assert any("worker safety" in decision for decision in decisions)
    assert any("reporting" in decision for decision in decisions)
    assert any("CapitalFlow" in decision for decision in decisions)
