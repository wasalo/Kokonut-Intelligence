"""Side-by-side parity fixture for the 8 Forms of Capital dictionary.

This test records the canonical Green Paper / `kokonut-forms` dictionary and
the legacy seed/schema dictionary without inventing a mapping between them.
The two sources currently diverge on two form keys, display names, and order;
that divergence stays an explicit owner decision.
"""

from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "tests/fixtures/icp/forms_capital_dictionary_parity.json"
RUST = ROOT / "rust/crates/kokonut-forms/src/lib.rs"
GREEN_PAPER = ROOT / "docs/green-paper.md"
SEED = ROOT / "schemas/seeds/023_impact_frameworks.sql"
SCHEMA = ROOT / "schemas/postgres/330_capital_accounting.sql"


def _load_fixture() -> dict:
    return json.loads(FIXTURE.read_text(encoding="utf-8"))


def _green_paper_keys() -> list[str]:
    match = re.search(
        r"^- \*\*8 Forms of Capital\*\* \(([^)]+)\)$",
        GREEN_PAPER.read_text(encoding="utf-8"),
        re.MULTILINE,
    )
    assert match is not None, "Green Paper 8 Forms of Capital line is missing"
    return [key.strip() for key in match.group(1).split(",")]


def _rust_forms() -> list[dict]:
    source = RUST.read_text(encoding="utf-8")
    all_match = re.search(
        r"pub const ALL: \[Self; 8\] = \[(.*?)\];",
        source,
        re.DOTALL,
    )
    assert all_match is not None, "CapitalForm::ALL is missing"
    variants = re.findall(r"Self::([A-Za-z]+)", all_match.group(1))
    assert len(variants) == 8 and len(set(variants)) == 8

    key_source = source[source.index("pub fn key") : source.index("pub fn display_name")]
    key_arms = dict(
        re.findall(r'Self::([A-Za-z]+) => "([a-z_]+)"', key_source)
    )
    name_arms = dict(
        re.findall(
            r'Self::([A-Za-z]+) => "([A-Za-z]+)"',
            source[source.index("pub fn display_name") : source.index("pub fn sort_order")],
        )
    )
    order_source = source[source.index("pub fn sort_order") : source.index("pub fn from_key")]
    order_arms = {
        variant: int(order)
        for variant, order in re.findall(
            r"Self::([A-Za-z]+) => (\d+)", order_source
        )
    }
    return [
        {
            "key": key_arms[variant],
            "name": name_arms[variant],
            "sort_order": order_arms[variant],
        }
        for variant in variants
    ]


def _legacy_seed_forms() -> list[dict]:
    source = SEED.read_text(encoding="utf-8")
    start = source.index("INSERT INTO form_of_capital")
    block = source[start : source.index("ON CONFLICT (capital_key)", start)]
    rows = re.findall(
        r"^\('([a-z_]+)', '([^']+)', '[^']*', '[^']*', ARRAY\[[^\]]*\], (\d+), TRUE, '",
        block,
        re.MULTILINE,
    )
    return [
        {"key": key, "name": name, "sort_order": int(order)}
        for key, name, order in rows
    ]


def _legacy_schema_key_lists() -> list[list[str]]:
    source = SCHEMA.read_text(encoding="utf-8")
    blocks = re.findall(
        r"CHECK \(capital_key IN \((.*?)\)\)",
        source,
        re.DOTALL,
    )
    return [
        re.findall(r"'([a-z_]+)'", block)
        for block in blocks
    ]


def test_canonical_forms_match_green_paper_and_rust_source() -> None:
    fixture = _load_fixture()
    assert fixture["schema_version"] == 1
    assert fixture["fixture_kind"] == "canonical-dictionary-parity"
    canonical = fixture["canonical"]
    assert [form["key"] for form in canonical] == _green_paper_keys()
    assert _rust_forms() == canonical
    assert [form["sort_order"] for form in canonical] == list(range(1, 9))
    assert len({form["key"] for form in canonical}) == 8
    assert len({form["name"] for form in canonical}) == 8


def test_legacy_seed_and_schema_forms_match_recorded_parity_fixture() -> None:
    fixture = _load_fixture()
    legacy_seed = _legacy_seed_forms()
    assert legacy_seed == fixture["legacy_seed"]
    schema_lists = _legacy_schema_key_lists()
    assert len(schema_lists) == 2
    assert schema_lists[0] == fixture["legacy_schema_keys"]
    assert schema_lists[1] == fixture["legacy_schema_keys"]
    assert schema_lists[0] == [form["key"] for form in legacy_seed]
    assert [form["sort_order"] for form in legacy_seed] == list(range(1, 9))


def test_divergences_are_recorded_without_inventing_a_mapping() -> None:
    fixture = _load_fixture()
    canonical = fixture["canonical"]
    legacy = fixture["legacy_seed"]
    observations = fixture["observations"]

    canonical_by_key = {form["key"]: form for form in canonical}
    legacy_by_key = {form["key"]: form for form in legacy}
    shared = [form["key"] for form in canonical if form["key"] in legacy_by_key]

    assert observations["shared_keys"] == shared
    assert observations["canonical_only_keys"] == [
        form["key"] for form in canonical if form["key"] not in legacy_by_key
    ]
    assert observations["legacy_only_keys"] == [
        form["key"] for form in legacy if form["key"] not in canonical_by_key
    ]
    assert observations["shared_order_differences"] == [
        {
            "key": key,
            "canonical_sort_order": canonical_by_key[key]["sort_order"],
            "legacy_sort_order": legacy_by_key[key]["sort_order"],
        }
        for key in shared
        if canonical_by_key[key]["sort_order"] != legacy_by_key[key]["sort_order"]
    ]
    assert observations["mapping_status"] == "owner-decided-canonical-authoritative"
    assert observations["legacy_only_keys_policy"] == "rejected-for-forms-import"
    assert "legacy-only material/health keys are rejected" in observations["mapping_note"]
