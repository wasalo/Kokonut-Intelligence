"""Field/lifecycle/use-gate/draft-edit crosswalk for legacy farm activity.

Source parity metadata only. Verifies primary legacy columns/core fields,
secondary relationship/workflow tables, status vocabularies and observed
draft-edit/use-gate/role facts in source files without inventing semantics.
"""

from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "tests/fixtures/icp/farm_operations_crosswalk.json"
KERNEL_RUST = ROOT / "rust/crates/kokonut-farm/src/lib.rs"
CORE_RUST = ROOT / "rust/canisters/kokonut-core/src/lib.rs"
CORE_DID = ROOT / "canisters/kokonut-core/kokonut_core.did"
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


def _table_columns(fixture: dict, table: str) -> list[str]:
    columns: list[str] = []
    for path in fixture["sources"]["legacy_schemas"]:
        text = (ROOT / path).read_text(encoding="utf-8")
        for match in re.finditer(
            rf"CREATE TABLE (?:IF NOT EXISTS )?{re.escape(table)} \((.*?)\n\);",
            text,
            re.DOTALL,
        ):
            for line in match.group(1).splitlines():
                stripped = line.strip()
                if not stripped or stripped.startswith(("CONSTRAINT", "CHECK", "UNIQUE", "PRIMARY", "FOREIGN")):
                    continue
                column = re.match(
                    r"^([a-z][a-z0-9_]*)\s+(?:UUID|VARCHAR|NUMERIC|INTEGER|INT\b|BIGINT|BOOLEAN|TIMESTAMPTZ|JSONB|TEXT|DATE|lifecycle_status)\b",
                    stripped,
                    re.IGNORECASE,
                )
                if column:
                    columns.append(column.group(1))
        for match in re.finditer(
            rf"ALTER TABLE {re.escape(table)}\s+(.*?);",
            text,
            re.DOTALL,
        ):
            for name in re.findall(
                r"ADD COLUMN (?:IF NOT EXISTS )?([a-z][a-z0-9_]*)",
                match.group(1),
                re.IGNORECASE,
            ):
                columns.append(name)
    deduped: list[str] = []
    for column in columns:
        if column not in deduped:
            deduped.append(column)
    return deduped


def _rust_struct_fields(source_path: Path, name: str) -> list[str]:
    source = source_path.read_text(encoding="utf-8")
    match = re.search(rf"pub struct {re.escape(name)} \{{(.*?)\n\}}", source, re.DOTALL)
    assert match is not None, f"missing Rust struct {name} in {source_path}"
    return re.findall(r"^\s*pub ([a-z][a-z0-9_]*):", match.group(1), re.MULTILINE)


def _rust_enum_variants(source_path: Path, name: str) -> list[str]:
    source = source_path.read_text(encoding="utf-8")
    match = re.search(rf"pub enum {re.escape(name)} \{{(.*?)\n\}}", source, re.DOTALL)
    assert match is not None, f"missing Rust enum {name} in {source_path}"
    return re.findall(r"^\s*([A-Z][A-Za-z]+),", match.group(1), re.MULTILINE)


def test_primary_farm_activity_fields_and_secondary_tables_are_accounted_for() -> None:
    fixture = _load_fixture()
    assert fixture["schema_version"] == 1
    primary = fixture["tables"]["farm_activity"]
    assert list(primary["legacy_columns"]) == _table_columns(fixture, "farm_activity")
    core_fields = _rust_struct_fields(CORE_RUST, "FarmActivity")
    targets: list[str] = []
    for entry in primary["legacy_columns"].values():
        assert entry["disposition"] in ALLOWED_DISPOSITIONS
        assert entry["note"]
        if entry.get("icp") is not None:
            targets.append(entry["icp"].split(".")[0])
    for target, entry in primary["icp_only_fields"].items():
        assert entry["disposition"] in ALLOWED_DISPOSITIONS
        assert entry["note"]
        targets.append(target.split(".")[0])
    assert sorted(set(targets)) == sorted(core_fields), (
        f"core fields differ: {sorted(set(targets))} vs {sorted(core_fields)}"
    )
    for table, spec in fixture["secondary_tables"].items():
        assert spec["columns"] == _table_columns(fixture, table), f"{table} columns differ"
        assert spec["disposition"] in ALLOWED_DISPOSITIONS
        assert spec["target"]
        assert spec["note"]


def test_status_vocabularies_match_core_kernel_and_legacy_schemas() -> None:
    fixture = _load_fixture()
    vocab = fixture["status_vocabularies"]
    assert vocab["core_farm_activity_status"] == _rust_enum_variants(KERNEL_RUST, "FarmActivityStatus")
    legacy_schema = "\n".join(
        (ROOT / path).read_text(encoding="utf-8")
        for path in fixture["sources"]["legacy_schemas"]
    )
    for status in vocab["legacy_farm_activity_statuses"]:
        assert f"'{status}'" in legacy_schema
    for action in vocab["legacy_operator_event_actions"]:
        assert f"'{action}'" in legacy_schema
    for action in vocab["legacy_workflow_actions"]:
        assert f"'{action}'" in legacy_schema


def test_draft_edit_use_gate_and_role_facts_match_source() -> None:
    fixture = _load_fixture()
    draft = fixture["draft_edit"]
    draft_source = "\n".join((ROOT / path).read_text(encoding="utf-8") for path in draft["legacy_sources"])
    for fact in draft["legacy_facts"]:
        assert fact in draft_source, f"draft-edit fact missing: {fact}"
    did = CORE_DID.read_text(encoding="utf-8")
    assert "edit_farm_activity" in did
    assert "DraftEdited" in KERNEL_RUST.read_text(encoding="utf-8")
    assert "edit_draft" in KERNEL_RUST.read_text(encoding="utf-8")
    assert "edit_farm_activity" in draft["core_support"]
    assert "Draft-only" in draft["core_support"]
    assert "submitter/reviewer separation" in draft["core_support"]
    assert "FarmActivityDetails" in draft["core_support"]

    use_gate = fixture["use_gate"]
    gate_source = (ROOT / use_gate["legacy_source"]).read_text(encoding="utf-8")
    for fact in use_gate["legacy_facts"]:
        assert fact in gate_source, f"use-gate fact missing: {fact}"
    assert "no source_raw/use-gate" in use_gate["core_support"]

    roles = fixture["roles"]
    roles_source = (ROOT / roles["legacy_source"]).read_text(encoding="utf-8")
    for fact in roles["legacy_facts"]:
        assert fact in roles_source, f"role fact missing: {fact}"
    assert "no per-action role templates" in roles["core_support"]


def test_boundary_notes_and_owner_decisions_are_explicit() -> None:
    fixture = _load_fixture()
    assert len(fixture["boundary_notes"]) >= 5
    assert any("no farm_id" in note for note in fixture["boundary_notes"])
    assert any("no public projection" in note for note in fixture["boundary_notes"])
    decisions = fixture["owner_decisions"]
    assert len(decisions) >= 4
    assert all("OD-06" in decision for decision in decisions)
    assert any("draft edit" in decision for decision in decisions)
    assert any("consent/use-gate" in decision for decision in decisions)
    assert any("permissions/consumer" in decision for decision in decisions)
