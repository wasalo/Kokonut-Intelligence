"""Field crosswalk fixture for legacy scheduler/outbox vs ICP workflow records.

The fixture is source parity metadata only. It verifies that every legacy
column and every core WorkflowRun/OutboxEvent field is explicitly accounted
for, that status vocabularies still match source, and that secondary legacy
tables are recorded without claiming a port or inventing semantics.
"""

from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "tests/fixtures/icp/workflows_outbox_crosswalk.json"
WORKFLOW_RUST = ROOT / "rust/crates/kokonut-workflow/src/lib.rs"
ALLOWED_DISPOSITIONS = {
    "mapped",
    "mapped-requires-owner-decision",
    "unmapped-owner-decision",
    "icp-only-owner-decision",
    "outside-current-target",
    "partially-mapped",
}


def _load_fixture() -> dict:
    return json.loads(FIXTURE.read_text(encoding="utf-8"))


def _schema_texts(fixture: dict) -> list[str]:
    return [(ROOT / path).read_text(encoding="utf-8") for path in fixture["sources"]["legacy_schemas"]]


def _table_columns(texts: list[str], table: str) -> list[str]:
    columns: list[str] = []
    for text in texts:
        for match in re.finditer(
            rf"CREATE TABLE IF NOT EXISTS (?:kokonut_security\.)?{re.escape(table)} \((.*?)\n\);",
            text,
            re.DOTALL,
        ):
            for line in match.group(1).splitlines():
                column = re.match(
                    r"^\s*([a-z][a-z0-9_]*)\s+(?:UUID|VARCHAR|INTEGER|BOOLEAN|TIMESTAMPTZ|JSONB|TEXT)",
                    line,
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
            ):
                columns.append(name)
    deduped: list[str] = []
    for column in columns:
        if column not in deduped:
            deduped.append(column)
    return deduped


def _rust_struct_fields(name: str) -> list[str]:
    source = WORKFLOW_RUST.read_text(encoding="utf-8")
    match = re.search(rf"pub struct {re.escape(name)} \{{(.*?)\n\}}", source, re.DOTALL)
    assert match is not None, f"missing Rust struct {name}"
    return re.findall(r"^\s*pub ([a-z][a-z0-9_]*):", match.group(1), re.MULTILINE)


def _rust_outbox_statuses() -> list[str]:
    source = WORKFLOW_RUST.read_text(encoding="utf-8")
    match = re.search(r"pub enum OutboxStatus \{(.*?)\n\}", source, re.DOTALL)
    assert match is not None, "missing OutboxStatus enum"
    return re.findall(r"^\s*([A-Z][A-Za-z]+),", match.group(1), re.MULTILINE)


def test_primary_tables_account_for_every_legacy_column_and_core_field() -> None:
    fixture = _load_fixture()
    texts = _schema_texts(fixture)
    assert fixture["schema_version"] == 1
    assert fixture["fixture_kind"] == "field-crosswalk"
    for table, spec in fixture["tables"].items():
        legacy_columns = _table_columns(texts, table)
        assert list(spec["legacy_columns"]) == legacy_columns, f"{table} legacy columns differ"
        core_fields = _rust_struct_fields(spec["target_record"])
        targets: list[str] = []
        for legacy, entry in spec["legacy_columns"].items():
            assert entry["disposition"] in ALLOWED_DISPOSITIONS
            assert entry["note"]
            target = entry.get("icp")
            if target is not None:
                targets.append(target)
        for target, entry in spec["icp_only_fields"].items():
            assert entry["disposition"] in ALLOWED_DISPOSITIONS
            assert entry["note"]
            targets.append(target)
        roots = [target.split(".")[0] for target in targets]
        assert sorted(set(roots)) == sorted(core_fields), (
            f"{table} core fields differ: {sorted(set(roots))} vs {sorted(core_fields)}"
        )
        lease_targets = {target for target in targets if target.startswith("lease.")}
        if lease_targets:
            expected_lease = {
                f"lease.{field}"
                for field in (
                    "owner",
                    "token",
                    "expires_at_ns",
                )
            }
            assert lease_targets == expected_lease, f"{table} lease field coverage differs"
        assert spec["lifecycle"]["icp_status_field"] is True
        assert spec["lifecycle"]["legacy_statuses"]
        assert spec["lifecycle"]["icp_status_vocabulary"].startswith("OutboxStatus")


def test_secondary_tables_are_recorded_without_claiming_a_port() -> None:
    fixture = _load_fixture()
    texts = _schema_texts(fixture)
    for table, spec in fixture["secondary_tables"].items():
        assert spec["columns"] == _table_columns(texts, table), f"{table} columns differ"
        assert spec["disposition"] in ALLOWED_DISPOSITIONS
        assert spec["note"]
        assert spec["target"]


def test_status_vocabularies_match_source() -> None:
    fixture = _load_fixture()
    vocab = fixture["status_vocabularies"]
    assert vocab["core_workflow_outbox_status"] == _rust_outbox_statuses()
    joined_schema = "\n".join(_schema_texts(fixture))
    for key in (
        "legacy_clickhouse_outbox_statuses",
        "legacy_notification_outbox_statuses",
        "legacy_task_run_statuses",
        "legacy_notification_attempt_statuses",
    ):
        for status in vocab[key]:
            assert f"'{status}'" in joined_schema, f"{key} status missing from schema: {status}"


def test_boundary_notes_and_owner_decisions_are_explicit() -> None:
    fixture = _load_fixture()
    assert len(fixture["boundary_notes"]) >= 4
    assert any("no standalone external worker identity model" in note for note in fixture["boundary_notes"])
    assert any("fixed source behavior" in note for note in fixture["boundary_notes"])
    decisions = fixture["owner_decisions"]
    assert len(decisions) >= 4
    assert sum("OD-12" in decision for decision in decisions) >= 2
    assert any("worker identity" in decision for decision in decisions)
    assert any("ClickHouse" in decision and "outside" in decision for decision in decisions)
