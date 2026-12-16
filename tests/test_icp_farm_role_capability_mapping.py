"""Verify the OD-06 farm activity role-to-capability mapping records every scope."""

from __future__ import annotations

import re
from pathlib import Path

from services.gateway.farm_activity_roles import FARM_ACTIVITY_ROLE_SCOPES

ROOT = Path(__file__).resolve().parents[1]
MAPPING = ROOT / "docs/refactor/icp/farm-role-capability-mapping.md"
POLICY = ROOT / "rust/crates/kokonut-policy/src/lib.rs"
CORE = ROOT / "rust/canisters/kokonut-core/src/lib.rs"


def test_every_legacy_role_and_scope_is_accounted_for() -> None:
    text = MAPPING.read_text(encoding="utf-8")
    for role, scopes in FARM_ACTIVITY_ROLE_SCOPES.items():
        assert f"`{role}`" in text, f"legacy role {role} missing from mapping"
        for resource, action in scopes:
            # Scope names are recorded either with their resource prefix or as
            # the action name in the role row's scope list.
            if resource == "farm_activity":
                assert f"`farm_activity.{action}`" in text or f"`{action}`" in text, (
                    f"legacy scope {resource}.{action} missing from mapping"
                )
            else:
                assert f"{resource}.{action}" in text or action in text, (
                    f"legacy scope {resource}.{action} missing from mapping"
                )


def test_mapping_matches_existing_policy_capabilities() -> None:
    mapping = MAPPING.read_text(encoding="utf-8")
    policy = POLICY.read_text(encoding="utf-8")
    core = CORE.read_text(encoding="utf-8")
    assert "MembershipRole::Owner => &[" in policy
    assert "MembershipRole::Member => &[" in policy
    assert "ManageRegistry" in policy and "ReviewEvidence" in policy
    assert "ReadRegistry" in policy
    assert "ManageRegistry" in mapping
    assert "ReviewEvidence" in mapping
    assert "ReadRegistry" in mapping
    assert "owner only" in mapping and "owner or member" in mapping
    # Core authoring and review gates remain the existing capabilities.
    assert "may_manage_registry" in core or "Capability::ManageRegistry" in core
    assert "may_review_evidence" in core or "Capability::ReviewEvidence" in core
    assert "no published-only field filter" in mapping
    assert "remain legacy reference until owner cutover" in mapping
    assert "no domain retirement" in mapping.lower()
