#!/usr/bin/env python3
"""Load and validate synthetic Adelphi fixtures for retirement evidence.

These fixtures are deterministic, clearly labelled synthetic data. They are
not private pilot data and not source extracts. Validation checks the fixture
shape and the canonical synthetic checksum; the Rust import drill in
`rust/crates/kokonut-import/tests/retirement_fixtures.rs` exercises the real
`kokonut-import` plan/dry-run/approval/apply/rollback kernel against them.

Usage:
    python3 scripts/icp_retirement_fixtures.py --check
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path
from typing import Any

try:
    from scripts.check_icp_retirement_evidence import DOMAIN_SLUGS
except ImportError:  # direct script execution
    from check_icp_retirement_evidence import DOMAIN_SLUGS

ROOT = Path(__file__).resolve().parents[1]
FIXTURE_DIR = ROOT / "tests/fixtures/icp-retirement/adelphi"
FIXTURE_SCHEMA_VERSION = 1
SYNTHETIC_TENANT_SCOPE = "org-synthetic-adelphi"


def canonical_payload(fixture: dict[str, Any]) -> dict[str, Any]:
    """Return the deterministic fixture content covered by its synthetic checksum."""
    source = fixture["source"]
    return {
        "domain": fixture["domain"],
        "plan_key": fixture["plan_key"],
        "source": {
            "source_id": source["source_id"],
            "source_version": source["source_version"],
            "tenant_scope": source["tenant_scope"],
            "row_count": source["row_count"],
            "private": source["private"],
        },
        "mappings": fixture["mappings"],
        "records": fixture["records"],
        "existing_target_ids": fixture["existing_target_ids"],
        "expected": fixture["expected"],
        "conflict_case": fixture["conflict_case"],
        "rejection_case": fixture["rejection_case"],
        "rollback": fixture["rollback"],
    }


def canonical_checksum(fixture: dict[str, Any]) -> str:
    encoded = json.dumps(
        canonical_payload(fixture), sort_keys=True, separators=(",", ":"), ensure_ascii=True
    ).encode("utf-8")
    return hashlib.sha256(encoded).hexdigest()


def _short_text(value: Any) -> bool:
    return isinstance(value, str) and 0 < len(value.strip()) <= 120


def _digest(value: Any) -> bool:
    return (
        isinstance(value, str)
        and len(value) == 64
        and all(character in "0123456789abcdefABCDEF" for character in value)
    )


def validate_fixture(slug: str, fixture: dict[str, Any]) -> list[str]:
    problems: list[str] = []
    if slug not in DOMAIN_SLUGS:
        problems.append(f"unknown domain slug: {slug}")
    if fixture.get("schema_version") != FIXTURE_SCHEMA_VERSION:
        problems.append("schema_version must be 1")
    if fixture.get("synthetic") is not True:
        problems.append("synthetic must be true")
    if fixture.get("fixture_kind") != "synthetic-adelphi":
        problems.append("fixture_kind must be synthetic-adelphi")
    if fixture.get("domain") != slug:
        problems.append("domain must match filename slug")
    if not isinstance(fixture.get("description"), str) or "Synthetic" not in fixture["description"]:
        problems.append("description must identify the fixture as synthetic")

    source = fixture.get("source")
    if not isinstance(source, dict):
        return problems + ["source must be an object"]
    if not _short_text(source.get("source_id")) or not str(source["source_id"]).startswith(
        "synthetic-adelphi-"
    ):
        problems.append("source.source_id must start with synthetic-adelphi-")
    if source.get("tenant_scope") != SYNTHETIC_TENANT_SCOPE:
        problems.append(f"source.tenant_scope must be {SYNTHETIC_TENANT_SCOPE!r}")
    if not isinstance(source.get("source_version"), int) or source["source_version"] < 1:
        problems.append("source.source_version must be at least 1")
    if not isinstance(source.get("row_count"), int) or source["row_count"] < 1:
        problems.append("source.row_count must be at least 1")
    if not isinstance(source.get("private"), bool):
        problems.append("source.private must be boolean")
    if not _digest(source.get("checksum")):
        problems.append("source.checksum must be 64 hex characters")

    mappings = fixture.get("mappings")
    records = fixture.get("records")
    if not isinstance(mappings, list) or not mappings:
        problems.append("mappings must be a non-empty list")
        mappings = []
    if not isinstance(records, list) or not records:
        problems.append("records must be a non-empty list")
        records = []
    if isinstance(source.get("row_count"), int) and len(records) > source["row_count"]:
        problems.append("records exceed source.row_count")

    mapping_keys: set[str] = set()
    mapping_lookup: dict[tuple[str, str], dict[str, Any]] = {}
    for index, mapping in enumerate(mappings, start=1):
        if not isinstance(mapping, dict):
            problems.append(f"mapping {index} must be an object")
            continue
        for field in ("mapping_key", "source_kind", "source_id", "target_kind", "target_id"):
            if not _short_text(mapping.get(field)):
                problems.append(f"mapping {index} has invalid {field}")
        key = mapping.get("mapping_key")
        if isinstance(key, str):
            if key in mapping_keys:
                problems.append(f"duplicate mapping_key: {key}")
            mapping_keys.add(key)
        mapping_lookup[(str(mapping.get("source_kind")), str(mapping.get("source_id")))] = mapping

    record_keys: set[str] = set()
    source_ids: set[tuple[str, str]] = set()
    for index, record in enumerate(records, start=1):
        if not isinstance(record, dict):
            problems.append(f"record {index} must be an object")
            continue
        for field in ("record_key", "source_kind", "source_id", "target_kind"):
            if not _short_text(record.get(field)):
                problems.append(f"record {index} has invalid {field}")
        if not _digest(record.get("payload_digest")):
            problems.append(f"record {index} has invalid payload_digest")
        if not isinstance(record.get("source_version"), int) or record["source_version"] < 1:
            problems.append(f"record {index} has invalid source_version")
        elif isinstance(source.get("source_version"), int) and record["source_version"] != source["source_version"]:
            problems.append(f"record {index} source_version differs from source")
        key = record.get("record_key")
        if isinstance(key, str):
            if key in record_keys:
                problems.append(f"duplicate record_key: {key}")
            record_keys.add(key)
        identity = (str(record.get("source_kind")), str(record.get("source_id")))
        if identity in source_ids:
            problems.append(f"duplicate source identity: {identity}")
        source_ids.add(identity)
        mapping = mapping_lookup.get(identity)
        if mapping is None:
            problems.append(f"record {index} has no mapping")
        elif record.get("target_kind") != mapping.get("target_kind"):
            problems.append(f"record {index} target_kind does not match mapping")

    existing = fixture.get("existing_target_ids")
    if not isinstance(existing, list):
        problems.append("existing_target_ids must be a list")
    else:
        seen_existing: set[tuple[Any, Any]] = set()
        for entry in existing:
            if not (
                isinstance(entry, list)
                and len(entry) == 2
                and all(isinstance(item, str) and item for item in entry)
            ):
                problems.append("existing_target_ids entries must be [kind, id]")
                continue
            pair = (entry[0], entry[1])
            if pair in seen_existing:
                problems.append(f"duplicate existing target id: {pair}")
            seen_existing.add(pair)

    expected = fixture.get("expected")
    if not isinstance(expected, dict):
        problems.append("expected must be an object")
        expected = {}
    for field in ("accepted", "rejected", "conflicts", "tombstones"):
        if not isinstance(expected.get(field), int) or expected[field] < 0:
            problems.append(f"expected.{field} must be a non-negative integer")
    if all(isinstance(expected.get(field), int) for field in ("accepted", "rejected", "conflicts")):
        if expected["accepted"] + expected["rejected"] + expected["conflicts"] != len(records):
            problems.append("expected accepted+rejected+conflicts must equal record count")
    if isinstance(expected.get("accepted"), int) and expected.get("tombstones") != expected["accepted"]:
        problems.append("expected.tombstones must equal expected.accepted")

    conflict = fixture.get("conflict_case")
    if not isinstance(conflict, dict):
        problems.append("conflict_case must be an object")
    else:
        conflict_existing = conflict.get("existing_target_ids")
        if not isinstance(conflict_existing, list) or not conflict_existing:
            problems.append("conflict_case.existing_target_ids must be non-empty")
        for field in ("accepted", "rejected", "conflicts"):
            if not isinstance(conflict.get(field), int) or conflict[field] < 0:
                problems.append(f"conflict_case.{field} must be a non-negative integer")
        if all(isinstance(conflict.get(field), int) for field in ("accepted", "rejected", "conflicts")):
            if conflict["accepted"] + conflict["rejected"] + conflict["conflicts"] != len(records):
                problems.append("conflict_case counts must equal record count")
        if isinstance(conflict.get("conflicts"), int) and conflict["conflicts"] < 1:
            problems.append("conflict_case must produce at least one conflict")

    rejection = fixture.get("rejection_case")
    if not isinstance(rejection, dict):
        problems.append("rejection_case must be an object")
    else:
        if rejection.get("missing_mapping_key") not in mapping_keys:
            problems.append("rejection_case.missing_mapping_key must name an existing mapping")
        for field in ("accepted", "rejected", "conflicts"):
            if not isinstance(rejection.get(field), int) or rejection[field] < 0:
                problems.append(f"rejection_case.{field} must be a non-negative integer")
        if all(isinstance(rejection.get(field), int) for field in ("accepted", "rejected", "conflicts")):
            if rejection["accepted"] + rejection["rejected"] + rejection["conflicts"] != len(records):
                problems.append("rejection_case counts must equal record count")
        if isinstance(rejection.get("rejected"), int) and rejection["rejected"] < 1:
            problems.append("rejection_case must produce at least one rejected record")

    rollback = fixture.get("rollback")
    if not isinstance(rollback, dict):
        problems.append("rollback must be an object")
    else:
        if not isinstance(rollback.get("reason"), str) or not rollback["reason"].strip():
            problems.append("rollback.reason must be non-empty")
        if isinstance(expected.get("accepted"), int) and rollback.get("expected_tombstones") != expected["accepted"]:
            problems.append("rollback.expected_tombstones must equal expected.accepted")

    if not problems:
        expected_checksum = canonical_checksum(fixture)
        if source.get("checksum") != expected_checksum:
            problems.append(
                "source.checksum does not match canonical synthetic fixture checksum"
            )

    return problems


def load_fixtures(directory: Path = FIXTURE_DIR) -> tuple[dict[str, dict[str, Any]], list[str]]:
    fixtures: dict[str, dict[str, Any]] = {}
    problems: list[str] = []
    if not directory.is_dir():
        return {}, [f"fixture directory does not exist: {directory}"]
    for slug in DOMAIN_SLUGS:
        path = directory / f"{slug}.json"
        if not path.is_file():
            problems.append(f"missing fixture: {path.name}")
            continue
        try:
            fixture = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            problems.append(f"{path.name}: cannot parse JSON: {error}")
            continue
        document_problems = validate_fixture(slug, fixture)
        problems.extend(f"{path.name}: {problem}" for problem in document_problems)
        if not document_problems:
            fixtures[slug] = fixture
    return fixtures, problems


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--directory", type=Path, default=FIXTURE_DIR)
    parser.add_argument(
        "--check",
        action="store_true",
        help="validate fixtures only (default behavior)",
    )
    args = parser.parse_args(argv)
    fixtures, problems = load_fixtures(args.directory)
    if problems:
        print("ICP retirement fixture check failed:", file=sys.stderr)
        for problem in problems:
            print(f"  - {problem}", file=sys.stderr)
        return 1
    print(f"ICP retirement fixture check passed: {len(fixtures)} synthetic domain fixtures valid")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
