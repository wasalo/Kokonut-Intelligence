"""Field/computation crosswalk fixture for legacy capital accounting vs Forms.

The fixture records source parity metadata only. It verifies that every legacy
column and every ICP Forms record field is explicitly accounted for with a
disposition, and that the observed legacy computation facts still exist in the
source files. It does not implement or invent formulas, scales, thresholds or
mappings.
"""

from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "tests/fixtures/icp/forms_capital_accounting_crosswalk.json"
SCHEMA = ROOT / "schemas/postgres/330_capital_accounting.sql"
FORMS_RUST = ROOT / "rust/crates/kokonut-forms/src/lib.rs"
FORMS_DID = ROOT / "canisters/kokonut-forms/kokonut_forms.did"
ALLOWED_DISPOSITIONS = {
    "mapped",
    "mapped-requires-owner-decision",
    "unmapped-owner-decision",
    "icp-only-owner-decision",
}


def _load_fixture() -> dict:
    return json.loads(FIXTURE.read_text(encoding="utf-8"))


def _table_columns(table: str) -> list[str]:
    source = SCHEMA.read_text(encoding="utf-8")
    match = re.search(
        rf"CREATE TABLE IF NOT EXISTS {re.escape(table)} \((.*?)\n\);",
        source,
        re.DOTALL,
    )
    assert match is not None, f"missing table {table}"
    columns: list[str] = []
    for line in match.group(1).splitlines():
        column = re.match(r"^\s*([a-z][a-z0-9_]*)\s+[A-Z]", line)
        if column:
            columns.append(column.group(1))
    return columns


def _rust_struct_fields(struct_name: str) -> list[str]:
    source = FORMS_RUST.read_text(encoding="utf-8")
    match = re.search(
        rf"pub struct {re.escape(struct_name)} \{{(.*?)\n\}}",
        source,
        re.DOTALL,
    )
    assert match is not None, f"missing Forms struct {struct_name}"
    return re.findall(r"^\s*pub ([a-z][a-z0-9_]*):", match.group(1), re.MULTILINE)


def _assert_crosswalk(table: str, spec: dict) -> None:
    legacy_fields = [entry["legacy"] for entry in spec["legacy_columns"]]
    assert legacy_fields == _table_columns(table), (
        f"{table} legacy columns differ from fixture"
    )
    icp_fields = _rust_struct_fields(spec["icp_record"])
    requested_targets = [
        entry["icp"] for entry in spec["legacy_columns"] if entry.get("icp") is not None
    ]
    icp_only_fields = [entry["icp"] for entry in spec["icp_only_fields"]]
    assert sorted(requested_targets + icp_only_fields) == sorted(icp_fields), (
        f"{table} ICP fields differ from fixture"
    )
    assert len(requested_targets + icp_only_fields) == len(set(requested_targets + icp_only_fields))
    for entry in spec["legacy_columns"] + spec["icp_only_fields"]:
        assert entry["disposition"] in ALLOWED_DISPOSITIONS
        assert entry.get("note")
    for name in icp_only_fields:
        assert name not in requested_targets
    assert isinstance(spec["lifecycle"]["legacy_statuses"], list)
    assert isinstance(spec["lifecycle"]["icp_status_field"], bool)
    assert spec["lifecycle"]["icp_lifecycle"]
    if table == "capital_capacity_assessment":
        assert "status" in legacy_fields
        assert "mobilization_pct" in legacy_fields
        assert "assessed_by" in legacy_fields
    if table == "capital_diversion_observation":
        assert "shock_flag" in legacy_fields
        assert "source" in legacy_fields
        assert "form" in icp_only_fields
    if table == "capital_capture_risk":
        assert "concentration_metric" in legacy_fields
        assert "leakage_signal" in legacy_fields
        assert "policy_scope" in legacy_fields
        assert "capture_risk_level" in legacy_fields


def test_all_capacity_diversion_and_capture_fields_are_accounted_for() -> None:
    fixture = _load_fixture()
    assert fixture["schema_version"] == 1
    assert fixture["fixture_kind"] == "field-crosswalk"
    assert set(fixture["tables"]) == {
        "capital_capacity_assessment",
        "capital_diversion_observation",
        "capital_capture_risk",
    }
    for table, spec in fixture["tables"].items():
        _assert_crosswalk(table, spec)


def test_observed_legacy_computation_facts_match_source_files() -> None:
    fixture = _load_fixture()
    for name, computation in fixture["legacy_computations"].items():
        source = (ROOT / computation["module"]).read_text(encoding="utf-8")
        for fact in computation["source_facts"]:
            assert fact in source, f"{name} fact missing from {computation['module']}: {fact}"
        assert computation["disposition"] == "owner-decision"
        assert computation["icp_parity"] in {"not_computed", "not_mapped"}
        assert computation["observed_behavior"]
        assert computation["note"]


def test_credit_ledger_is_recorded_as_intentionally_outside_forms_scope() -> None:
    fixture = _load_fixture()
    credit = fixture["credit_ledger"]
    assert credit["icp_status"] == "intentionally-not-ported"
    assert credit["source_fact"] in SCHEMA.read_text(encoding="utf-8")
    did = FORMS_DID.read_text(encoding="utf-8")
    assert "credit" not in did.lower()
    assert credit["rationale"]


def test_owner_decision_items_are_explicit_and_unresolved() -> None:
    fixture = _load_fixture()
    decisions = fixture["owner_decisions"]
    assert len(decisions) >= 4
    assert any("OD-05" in item for item in decisions)
    assert any("G2/G3" in item and "field" in item for item in decisions)
    assert any("computation parity" in item for item in decisions)
    assert any("intentionally outside" in item for item in decisions)
