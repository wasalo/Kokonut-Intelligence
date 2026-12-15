"""Tests for the domain retirement evidence checker."""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

from scripts.check_icp_retirement_evidence import (
    DOMAIN_SLUGS,
    REQUIRED_IMPORT_FIELDS,
    RETIREMENT_DIR,
    ROOT,
    check_directory,
    validate_document,
)

SCRIPT = ROOT / "scripts" / "check_icp_retirement_evidence.py"
TEMPLATE = RETIREMENT_DIR / "TEMPLATE.md"


def _document(
    *,
    slug: str = "farm-operations",
    status: str = "draft",
    decision: str = "pending",
    head: str = "pending",
    fixture_path: str = "pending",
    blocking: str = "no",
    cutover: str = "pending",
    drop_heading: str | None = None,
) -> str:
    text = TEMPLATE.read_text(encoding="utf-8")
    text = text.replace("# Domain retirement evidence: <domain name>", f"# Domain retirement evidence: {slug}")
    text = text.replace("- Status: draft", f"- Status: {status}")
    text = text.replace("- Owner decision: pending", f"- Owner decision: {decision}")
    text = text.replace("- Last evidence head: pending", f"- Last evidence head: {head}")
    text = text.replace("- Fixture path: pending", f"- Fixture path: `{fixture_path}`")
    if status in {"evidence-ready", "owner-decision-pending"}:
        for label in REQUIRED_IMPORT_FIELDS:
            if label == "Fixture path":
                continue
            value = f"synthetic-{label.lower().replace(' ', '-')}"
            text = text.replace(f"- {label}: pending", f"- {label}: {value}")
    text = text.replace("| None recorded yet | no | pending | pending |", f"| None recorded yet | {blocking} | pending | pending |")
    text = text.replace("| pending | <owner-selected rollback path> |", f"| {cutover} | <owner-selected rollback path> |")
    if drop_heading:
        text = text.replace(f"## {drop_heading}\n", "")
    return text


def _write(tmp_path: Path, slug: str, content: str) -> Path:
    path = tmp_path / f"{slug}.md"
    path.write_text(content, encoding="utf-8")
    return path


def test_repository_retirement_evidence_is_valid() -> None:
    count, problems = check_directory(RETIREMENT_DIR, ROOT)
    assert problems == []
    assert count >= 0


def test_template_is_valid_draft_and_validates_as_domain(tmp_path: Path) -> None:
    document = _write(tmp_path, "farm-operations", _document())
    assert validate_document(document, root=tmp_path) == []


def test_missing_sections_and_fields_are_reported(tmp_path: Path) -> None:
    document = _write(tmp_path, "farm-operations", _document(drop_heading="Rollback proof"))
    problems = validate_document(document, root=tmp_path)
    assert any("missing required section: ## Rollback proof" in problem for problem in problems)

    bad_status = _write(
        tmp_path,
        "inventory-harvest",
        _document(slug="inventory-harvest", status="retired"),
    )
    problems = validate_document(bad_status, root=tmp_path)
    assert any("invalid status 'retired'" in problem for problem in problems)


def test_invalid_decision_head_and_cutover_action_are_reported(tmp_path: Path) -> None:
    document = _write(
        tmp_path,
        "farm-operations",
        _document(
            decision="approved-by-agent",
            head="not-a-sha",
            cutover="delete-now",
        ),
    )
    problems = validate_document(document, root=tmp_path)
    assert any("invalid owner decision" in problem for problem in problems)
    assert any("Last evidence head" in problem for problem in problems)
    assert any("invalid cutover action" in problem for problem in problems)


def test_evidence_ready_requires_head_fixture_and_no_blocking_gap(tmp_path: Path) -> None:
    fixture = tmp_path / "tests/fixtures/icp-retirement/adelphi/farm-operations.json"
    fixture.parent.mkdir(parents=True)
    fixture.write_text("{}", encoding="utf-8")
    ready = _write(
        tmp_path,
        "farm-operations",
        _document(
            status="evidence-ready",
            head="a" * 40,
            fixture_path="tests/fixtures/icp-retirement/adelphi/farm-operations.json",
        ),
    )
    assert validate_document(ready, root=tmp_path) == []

    missing_fixture = _write(
        tmp_path,
        "traceability",
        _document(
            slug="traceability",
            status="owner-decision-pending",
            head="b" * 40,
            fixture_path="tests/fixtures/icp-retirement/adelphi/missing.json",
        ),
    )
    problems = validate_document(missing_fixture, root=tmp_path)
    assert any("Fixture path does not exist" in problem for problem in problems)

    blocking_gap = _write(
        tmp_path,
        "inventory-harvest",
        _document(
            slug="inventory-harvest",
            status="evidence-ready",
            head="c" * 40,
            fixture_path="tests/fixtures/icp-retirement/adelphi/farm-operations.json",
            blocking="yes",
        ),
    )
    problems = validate_document(blocking_gap, root=tmp_path)
    assert any("blocking gap remains open at evidence-ready" in problem for problem in problems)


def test_require_all_requires_every_domain(tmp_path: Path) -> None:
    count, problems = check_directory(tmp_path, root=tmp_path, require_all=True)
    assert count == 0
    assert len(problems) == len(DOMAIN_SLUGS)
    assert all("missing domain evidence document" in problem for problem in problems)


def test_cli_passes_on_repository_setup() -> None:
    result = subprocess.run(
        [sys.executable, str(SCRIPT)],
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode == 0, result.stderr
    assert "ICP retirement evidence check passed" in result.stdout
