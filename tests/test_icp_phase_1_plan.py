"""Phase 1 has two exit criteria that are true only because the feature is absent.

- *Account linking cannot be performed without proving both principals or approved
  recovery* — linking does not exist, so it cannot be performed at all.
- *No private profile payload is persisted unencrypted* — `Profile` carries no
  private payload, so there is nothing to encrypt.

Both are the correct state today and both would flip to false the moment someone
adds the feature without its control. Nothing currently catches that, which is the
defect these tests close: the absences are pinned so that adding
`create_account_link`, or a `display_name` field, fails a test and forces the
decision instead of silently voiding a criterion.

They are assertions about absence, which is a weak shape — so each one names what
to do when it fails rather than only that it failed.
"""

from __future__ import annotations

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PLAN = ROOT / "docs" / "refactor" / "icp" / "phase-1-plan.md"
README = ROOT / "docs" / "refactor" / "icp" / "README.md"
DID = ROOT / "canisters" / "kokonut-core" / "kokonut_core.did"
ADRS = ROOT / "docs" / "refactor" / "icp" / "architecture-decisions.md"

# Linking and recovery are not implemented in Phase 1. If one of these appears in
# the service block, criterion 4 needs the proof flow in the same change.
LINKING = {"link_account", "create_account_link", "recover_account", "add_recovery"}

# `Profile` is public-only in Phase 1. Any other field is a private payload and
# needs ADR-ICP-005 encryption in the same change.
PROFILE_FIELDS = {"principal_id", "created_at_ns"}


def _plan() -> str:
    return PLAN.read_text(encoding="utf-8")


def _did() -> str:
    return DID.read_text(encoding="utf-8")


def _service_methods() -> set[str]:
    block = _did().split("service : {", 1)[1].split("\n}", 1)[0]
    return set(re.findall(r"^\s*([a-z_]+)\s*:", block, re.MULTILINE))


def _profile_fields() -> set[str]:
    block = re.search(r"type Profile = record \{(.*?)\}", _did(), re.DOTALL)
    assert block, "the .did no longer declares a Profile record"
    return set(re.findall(r"^\s*([a-z_]+)\s*:", block.group(1), re.MULTILINE))


def test_the_plan_exists_and_is_reachable_from_the_readme() -> None:
    assert PLAN.is_file()
    assert "phase-1-plan.md" in README.read_text(encoding="utf-8")


def test_the_plan_records_which_criteria_are_vacuously_met() -> None:
    text = _plan()
    assert "Vacuously met" in text
    for criterion in (
        "Account linking cannot be performed",
        "No private profile payload is persisted unencrypted",
    ):
        assert criterion in text, f"the plan must name the criterion: {criterion}"
    # A vet-or-vacuity distinction that is not explained is a euphemism.
    assert "Vacuously met is not a euphemism for met" in text


def test_the_plan_records_the_three_delegated_decisions() -> None:
    text = _plan()
    for decision in ("Point-only", "ADR-ICP-010", "ADR-ICP-005", "No."):
        assert decision in text, decision
    assert "delegated decision is still a decision" in text, (
        "a decision taken on delegated authority still carries its reasoning"
    )


def test_the_plan_corrects_the_live_system_premise() -> None:
    """The plan once treated the candidate as live. It is not, and that is recorded."""
    text = _plan()
    assert "never\nproduction ready" in text or "never production ready" in text
    assert "no deployed system" in text


def test_the_plan_names_every_increment_with_the_criterion_it_moves() -> None:
    text = _plan()
    rows = re.findall(r"^\| \*\*(\d)\*\* \| (.+?) \| (.+?) \| (.+?) \|$", text, re.MULTILINE)
    assert len(rows) == 8, f"expected eight numbered increments, found {len(rows)}"
    for number, _work, moves, _depends in rows:
        assert moves.strip(), f"increment {number} names no criterion it moves"


def test_account_linking_is_absent_and_pinned() -> None:
    """Adding linking without proof-of-both-principals must fail here first."""
    present = _service_methods() & LINKING
    assert not present, (
        f"the canister now exports {sorted(present)}. Criterion 4 becomes false unless "
        "the change also proves both principals or records an approved recovery path. "
        "Update the Phase 1 exit-criteria table in the same pull request."
    )


def test_the_profile_has_no_private_payload_and_is_pinned() -> None:
    """Adding a private field without encryption must fail here first."""
    fields = _profile_fields()
    assert fields == PROFILE_FIELDS, (
        f"Profile field set changed to {sorted(fields)}. Any field beyond "
        f"{sorted(PROFILE_FIELDS)} is a private payload and criterion 6 becomes false "
        "unless ADR-ICP-005 encryption lands in the same change."
    )


def test_the_geospatial_adr_is_still_deferred_or_the_plan_says_otherwise() -> None:
    """Boundary work is gated on a measurement, so the gate must not drift silently."""
    adrs = ADRS.read_text(encoding="utf-8")
    status = re.search(r"## ADR-ICP-010 — Geospatial implementation\s+\*\*Status:\*\* (.+)", adrs)
    assert status, "ADR-ICP-010 lost its status line"
    plan = _plan()
    if "Deferred" in status.group(1):
        assert "gated on the increment 5 spike" in plan or "gated on increment 5" in plan
    else:
        assert "ADR-ICP-010" in plan, (
            "ADR-ICP-010 is no longer Deferred, so the plan must stop calling boundary work gated on it"
        )


def test_the_plan_does_not_claim_what_phase_1_omits() -> None:
    text = _plan()
    omitted = text.split("## What Phase 1 will not claim", 1)
    assert len(omitted) == 2, "the omissions section must exist"
    for claim in ("boundary geometry", "encryption", "account linking", "mainnet"):
        assert claim in omitted[1].lower(), claim
