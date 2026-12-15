"""Tests for the synthetic Adelphi retirement fixture loader."""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

from scripts.check_icp_retirement_evidence import DOMAIN_SLUGS
from scripts.icp_retirement_fixtures import (
    FIXTURE_DIR,
    canonical_checksum,
    load_fixtures,
    validate_fixture,
)

SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "icp_retirement_fixtures.py"


def test_all_ten_synthetic_domain_fixtures_load() -> None:
    fixtures, problems = load_fixtures(FIXTURE_DIR)
    assert problems == []
    assert set(fixtures) == set(DOMAIN_SLUGS)
    for slug, fixture in fixtures.items():
        assert fixture["domain"] == slug
        assert fixture["synthetic"] is True
        assert fixture["source"]["tenant_scope"] == "org-synthetic-adelphi"
        assert fixture["source"]["checksum"] == canonical_checksum(fixture)


def test_checksum_tamper_is_rejected() -> None:
    fixture = json.loads((FIXTURE_DIR / "farm-operations.json").read_text(encoding="utf-8"))
    fixture["records"][0]["payload_digest"] = "0" * 64
    problems = validate_fixture("farm-operations", fixture)
    assert any("canonical synthetic fixture checksum" in problem for problem in problems)


def test_validation_rejects_missing_mapping_and_bad_counts() -> None:
    fixture = json.loads((FIXTURE_DIR / "inventory-harvest.json").read_text(encoding="utf-8"))
    fixture["mappings"] = fixture["mappings"][1:]
    fixture["expected"]["accepted"] = 99
    fixture["source"]["checksum"] = "a" * 64
    problems = validate_fixture("inventory-harvest", fixture)
    assert any("record 1 has no mapping" in problem for problem in problems)
    assert any("accepted+rejected+conflicts" in problem for problem in problems)


def test_cli_passes_on_committed_fixtures() -> None:
    result = subprocess.run(
        [sys.executable, str(SCRIPT), "--check"],
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode == 0, result.stderr
    assert "10 synthetic domain fixtures valid" in result.stdout
