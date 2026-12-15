#!/usr/bin/env python3
"""Validate per-domain retirement evidence documents.

This is a structure and consistency gate, not a retirement claim. It checks
the required evidence sections, status fields, parity/consumer/gap table
shape, synthetic Adelphi import evidence fields, and fixture path existence at
`evidence-ready`/`owner-decision-pending`. `retired` is intentionally not an
accepted status for agent-authored evidence.

Usage:
    python3 scripts/check_icp_retirement_evidence.py
    python3 scripts/check_icp_retirement_evidence.py --require-all
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RETIREMENT_DIR = ROOT / "docs/refactor/icp/retirement"

DOMAIN_SLUGS = (
    "farm-operations",
    "inventory-harvest",
    "traceability",
    "metrics",
    "true-cost",
    "forms-capital",
    "governance-strategy",
    "analytics-reporting",
    "workflows-providers",
    "supervised-agents",
)

REQUIRED_SECTIONS = (
    "Status",
    "Scope and source lineage",
    "Parity matrix",
    "Consumer inventory",
    "Synthetic Adelphi import evidence",
    "Rollback proof",
    "Gap register",
    "Evidence",
    "Owner decision",
)

ALLOWED_STATUSES = frozenset(
    {"draft", "evidence-collection", "evidence-ready", "owner-decision-pending"}
)
ALLOWED_DECISIONS = frozenset({"pending", "proceed", "repeat-evidence", "defer", "stop"})
ALLOWED_CUTOVER_ACTIONS = frozenset(
    {"migrate", "redirect", "retain as reference", "owner decision", "pending"}
)

REQUIRED_IMPORT_FIELDS = (
    "Fixture path",
    "Synthetic source id",
    "Synthetic source version",
    "Synthetic checksum",
    "Row count",
    "Dry-run",
    "Rejects/conflicts",
    "Independent approval",
    "Apply/reconciliation",
    "Rollback/tombstone",
    "Replay/conflict",
    "No-duplicate proof",
)

PENDING_VALUES = frozenset({"", "pending", "tbd", "todo", "n/a", "none"})
HEAD_RE = re.compile(r"^[0-9a-f]{40}$")


def _strip_code(value: str) -> str:
    return value.strip().strip("`").strip()


def _sections(source: str) -> dict[str, str]:
    sections: dict[str, list[str]] = {}
    current: str | None = None
    for line in source.splitlines():
        match = re.match(r"^##\s+(.+?)\s*$", line)
        if match:
            current = match.group(1).strip()
            sections.setdefault(current, [])
            continue
        if current is not None:
            sections[current].append(line)
    return {name: "\n".join(lines) for name, lines in sections.items()}


def _field(section: str, label: str) -> str | None:
    pattern = re.compile(
        rf"^\s*-\s*(?:\*\*)?{re.escape(label)}(?:\*\*)?\s*:\s*(.*?)\s*$",
        re.MULTILINE | re.IGNORECASE,
    )
    match = pattern.search(section)
    return _strip_code(match.group(1)) if match else None


def _table(section: str, required_headers: tuple[str, ...]) -> tuple[list[dict[str, str]], list[str]]:
    problems: list[str] = []
    lines = [line.strip() for line in section.splitlines() if line.strip().startswith("|")]
    if len(lines) < 2:
        return [], [f"table must contain a header and at least one row ({', '.join(required_headers)})"]
    header_cells = [cell.strip() for cell in lines[0].strip("|").split("|")]
    missing = [header for header in required_headers if header not in header_cells]
    if missing:
        problems.append(f"table missing required columns: {', '.join(missing)}")
    rows: list[dict[str, str]] = []
    for line in lines[2:]:
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if len(cells) != len(header_cells):
            problems.append(f"table row has {len(cells)} cells, expected {len(header_cells)}: {line}")
            continue
        rows.append(dict(zip(header_cells, cells)))
    if not rows:
        problems.append("table has no data rows")
    return rows, problems


def validate_document(path: Path, root: Path = ROOT) -> list[str]:
    problems: list[str] = []
    try:
        source = path.read_text(encoding="utf-8")
    except OSError as error:
        return [f"cannot read {path}: {error}"]

    slug = path.stem
    if slug not in DOMAIN_SLUGS:
        problems.append(
            f"unknown domain slug {slug!r}; expected one of: {', '.join(DOMAIN_SLUGS)}"
        )

    sections = _sections(source)
    for heading in REQUIRED_SECTIONS:
        if heading not in sections:
            problems.append(f"missing required section: ## {heading}")
    if problems and any(p.startswith("missing required section") for p in problems):
        return problems

    status_section = sections["Status"]
    status = _field(status_section, "Status")
    decision = _field(status_section, "Owner decision")
    head = _field(status_section, "Last evidence head")
    if status is None:
        problems.append("Status section missing 'Status:' field")
    elif status not in ALLOWED_STATUSES:
        problems.append(
            f"invalid status {status!r}; allowed: {', '.join(sorted(ALLOWED_STATUSES))}"
        )
    if decision is None:
        problems.append("Status section missing 'Owner decision:' field")
    elif decision not in ALLOWED_DECISIONS:
        problems.append(
            f"invalid owner decision {decision!r}; allowed: {', '.join(sorted(ALLOWED_DECISIONS))}"
        )
    if head is None:
        problems.append("Status section missing 'Last evidence head:' field")
    elif head != "pending" and not HEAD_RE.fullmatch(head):
        problems.append("Last evidence head must be 'pending' or a 40-character lowercase commit SHA")

    evidence_ready = status in {"evidence-ready", "owner-decision-pending"}
    if evidence_ready and (head is None or not HEAD_RE.fullmatch(head)):
        problems.append("evidence-ready/owner-decision-pending requires an exact 40-character head")

    if len(sections["Scope and source lineage"].strip()) < 20:
        problems.append("Scope and source lineage section is empty or too short")
    if len(sections["Rollback proof"].strip()) < 20:
        problems.append("Rollback proof section is empty or too short")
    if len(sections["Owner decision"].strip()) < 10:
        problems.append("Owner decision section is empty or too short")

    parity_rows, parity_problems = _table(
        sections["Parity matrix"], ("Property", "Status", "Evidence", "Gap")
    )
    problems.extend(f"Parity matrix: {problem}" for problem in parity_problems)
    if not parity_rows and not parity_problems:
        problems.append("Parity matrix has no rows")

    consumer_rows, consumer_problems = _table(
        sections["Consumer inventory"],
        ("Consumer", "Current dependency", "ICP target", "Cutover action", "Rollback path"),
    )
    problems.extend(f"Consumer inventory: {problem}" for problem in consumer_problems)
    for index, row in enumerate(consumer_rows, start=1):
        action = row.get("Cutover action", "").strip().lower()
        if action not in ALLOWED_CUTOVER_ACTIONS:
            problems.append(
                f"Consumer inventory row {index}: invalid cutover action {row.get('Cutover action')!r}"
            )

    import_section = sections["Synthetic Adelphi import evidence"]
    for label in REQUIRED_IMPORT_FIELDS:
        value = _field(import_section, label)
        if value is None:
            problems.append(f"Synthetic Adelphi import evidence missing field: {label}")
            continue
        if evidence_ready and value.strip().lower() in PENDING_VALUES:
            problems.append(f"Synthetic Adelphi import evidence field is pending: {label}")
    fixture_path = _field(import_section, "Fixture path")
    if evidence_ready and fixture_path:
        if not fixture_path.strip():
            problems.append("Fixture path is empty")
        else:
            candidate = (root / fixture_path).resolve()
            try:
                candidate.relative_to(root.resolve())
            except ValueError:
                problems.append(f"Fixture path escapes repository root: {fixture_path}")
            else:
                if not candidate.is_file():
                    problems.append(f"Fixture path does not exist: {fixture_path}")

    gap_rows, gap_problems = _table(
        sections["Gap register"], ("Gap", "Blocking", "Status", "Link or owner decision")
    )
    problems.extend(f"Gap register: {problem}" for problem in gap_problems)
    for index, row in enumerate(gap_rows, start=1):
        blocking = row.get("Blocking", "").strip().lower()
        if blocking not in {"yes", "no"}:
            problems.append(f"Gap register row {index}: Blocking must be yes or no")
        if evidence_ready and blocking == "yes":
            problems.append(f"Gap register row {index}: blocking gap remains open at evidence-ready")

    if len(sections["Evidence"].strip()) < 20:
        problems.append("Evidence section is empty or too short")

    return problems


def check_directory(
    directory: Path = RETIREMENT_DIR,
    root: Path = ROOT,
    require_all: bool = False,
) -> tuple[int, list[str]]:
    problems: list[str] = []
    if not directory.is_dir():
        return 0, [f"retirement evidence directory does not exist: {directory}"]

    documents = sorted(
        path
        for path in directory.glob("*.md")
        if path.name
        not in {"README.md", "TEMPLATE.md", "candidate-acceptance-check-mapping.md"}
    )
    if require_all:
        present = {path.stem for path in documents}
        for slug in DOMAIN_SLUGS:
            if slug not in present:
                problems.append(f"missing domain evidence document: {slug}.md")

    for document in documents:
        for problem in validate_document(document, root=root):
            problems.append(f"{document.name}: {problem}")
    return len(documents), problems


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--directory",
        type=Path,
        default=RETIREMENT_DIR,
        help="directory containing domain evidence Markdown files",
    )
    parser.add_argument(
        "--root",
        type=Path,
        default=ROOT,
        help="repository root used to resolve fixture paths",
    )
    parser.add_argument(
        "--require-all",
        action="store_true",
        help="require all ten domain evidence documents to exist",
    )
    args = parser.parse_args(argv)
    count, problems = check_directory(args.directory, args.root, args.require_all)
    if problems:
        print("ICP retirement evidence check failed:", file=sys.stderr)
        for problem in problems:
            print(f"  - {problem}", file=sys.stderr)
        return 1
    print(f"ICP retirement evidence check passed: {count} domain document(s) valid")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
