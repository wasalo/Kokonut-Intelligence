"""Contracts for the ICP canister interface check.

The committed Candid file is hand-maintained, so these tests exist to prove the
gate fails when the file and the canister source disagree, not merely that the
happy path passes.
"""

from __future__ import annotations

import struct
import subprocess
import sys
from pathlib import Path

import pytest

from scripts.check_icp_contract import (
    DEFAULT_DID,
    DEFAULT_MAX_WASM_KIB,
    DEFAULT_RUST,
    NON_SERVICE_METHODS,
    ContractError,
    check,
    check_wasm,
    compare_methods,
    parse_did_methods,
    parse_rust_methods,
)
from scripts.icp_candid_metadata import render_metadata

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts/check_icp_contract.py"


def write(tmp_path: Path, name: str, content: str) -> Path:
    path = tmp_path / name
    path.write_text(content, encoding="utf-8")
    return path


DID_HEADER = """
type ResultProfile = variant { Ok : Profile; Err : CoreError };
type Profile = record { principal_id : principal };
type CoreError = variant { NotFound };

service : {
"""


def test_metadata_minification_preserves_candid_tokens_and_quoted_names() -> None:
    source = """
// comment
type Example = record {
  "principal" : principal;
  values : vec text;
  maybe : opt nat64;
};
"""
    assert render_metadata(source) == (
        'type Example=record{\n'
        '"principal":principal;\n'
        'values:vec text;\n'
        'maybe:opt nat64;\n'
        '};\n'
    )


def test_the_repository_contract_is_consistent() -> None:
    assert check(DEFAULT_DID, DEFAULT_RUST) == []


def test_the_committed_contract_declares_the_expected_methods() -> None:
    declared = parse_did_methods(DEFAULT_DID.read_text(encoding="utf-8"))

    assert declared == {
        "whoami": "query",
        "create_my_profile": "update",
        "get_my_profile": "update",
        "create_organization": "update",
        "get_my_organization": "update",
        "get_my_membership": "update",
        "add_member": "update",
        "list_organization_members": "update",
        "revoke_membership": "update",
        "create_inventory_item": "update",
        "reserve_inventory": "update",
        "release_inventory": "update",
        "consume_inventory": "update",
        "consume_available_inventory": "update",
        "replenish_inventory": "update",
        "record_inventory_loss": "update",
        "reconcile_inventory": "update",
        "adjust_inventory": "update",
        "get_inventory_item": "query",
        "list_inventory_items": "query",
        "list_inventory_events": "query",
        "create_geo_polygon": "update",
        "get_geo_polygon": "query",
        "list_geo_polygons": "query",
        "geo_polygon_contains": "query",
        "geo_polygon_covers": "query",
        "get_geo_polygon_area": "query",
        "record_true_cost_entry": "update",
        "verify_true_cost_entry": "update",
        "reject_true_cost_entry": "update",
        "rework_true_cost_entry": "update",
        "publish_true_cost_entry": "update",
        "list_true_cost_entries": "query",
        "get_true_cost_statement": "query",
        "analytics_true_cost_statement_summary": "update",
        "record_cost_allocation": "update",
        "record_capital_flow": "update",
        "record_true_cost_budget": "update",
        "propose_true_cost_reserve": "update",
        "approve_true_cost_reserve": "update",
        "reject_true_cost_reserve": "update",
        "reconcile_true_cost": "update",
        "create_living_wage_benchmark": "update",
        "supersede_living_wage_benchmark": "update",
        "get_living_wage_benchmark": "query",
        "list_living_wage_benchmarks": "query",
        "create_worker_safety_observation": "update",
        "update_worker_safety_observation_status": "update",
        "get_worker_safety_observation": "query",
        "list_worker_safety_observations": "query",
        "create_materiality_assessment": "update",
        "publish_materiality_assessment": "update",
        "get_materiality_assessment": "query",
        "list_materiality_assessments": "query",
        "create_lca_assessment": "update",
        "update_lca_assessment_status": "update",
        "get_lca_assessment": "query",
        "list_lca_assessments": "query",
        "create_supplier_profile": "update",
        "get_supplier_profile": "query",
        "list_supplier_profiles": "query",
        "create_supplier_quality_assessment": "update",
        "get_supplier_quality_assessment": "query",
        "list_supplier_quality_assessments": "query",
        "create_solution": "update",
        "get_solution": "query",
        "list_solutions": "query",
        "record_solution_lifecycle_event": "update",
        "list_solution_lifecycle_events": "query",
        "create_bio_recipe": "update",
        "get_bio_recipe": "query",
        "list_bio_recipes": "query",
        "create_bio_factory_batch": "update",
        "get_bio_factory_batch": "query",
        "list_bio_factory_batches": "query",
        "create_bio_input_provenance": "update",
        "get_bio_input_provenance": "query",
        "list_bio_input_provenance": "query",
        "create_bio_factory_distribution": "update",
        "get_bio_factory_distribution": "query",
        "list_bio_factory_distributions": "query",
        "create_bio_factory_quality_test": "update",
        "get_bio_factory_quality_test": "query",
        "list_bio_factory_quality_tests": "query",
        "create_batch": "update",
        "transition_batch_status": "update",
        "transition_custody_status": "update",
        "transition_quality_status": "update",
        "transition_certificate_status": "update",
        "transition_provenance_status": "update",
        "transfer_custody": "update",
        "record_quality": "update",
        "record_certificate": "update",
        "record_shipment": "update",
        "add_provenance_link": "update",
        "get_batch": "query",
        "list_batches": "query",
        "list_traceability_events": "query",
        "record_harvest": "update",
        "submit_harvest": "update",
        "verify_harvest": "update",
        "reject_harvest": "update",
        "publish_harvest": "update",
        "get_harvest": "query",
        "list_harvest": "query",
        "analytics_harvest_loss_summary": "update",
        "analytics_traceability_summary": "update",
        "analytics_workflow_outbox_summary": "update",
        "create_harvest_handling_record": "update",
        "get_harvest_handling_record": "query",
        "list_harvest_handling_records": "query",
        "create_organic_certification_record": "update",
        "get_organic_certification_record": "query",
        "list_organic_certification_records": "query",
        "create_organic_transition_plan": "update",
        "get_organic_transition_plan": "query",
        "list_organic_transition_plans": "query",
        "create_organic_compliance_checklist": "update",
        "get_organic_compliance_checklist": "query",
        "list_organic_compliance_checklists": "query",
        "create_organic_readiness_assessment": "update",
        "get_organic_readiness_assessment": "query",
        "list_organic_readiness_assessments": "query",
        "create_prohibited_substance_record": "update",
        "get_prohibited_substance_record": "query",
        "list_prohibited_substance_records": "query",
        "create_buffer_zone": "update",
        "get_buffer_zone": "query",
        "list_buffer_zones": "query",
        "create_organic_input_audit": "update",
        "get_organic_input_audit": "query",
        "list_organic_input_audits": "query",
        "create_farm_activity": "update",
        "edit_farm_activity": "update",
        "submit_farm_activity": "update",
        "verify_farm_activity": "update",
        "reject_farm_activity": "update",
        "request_farm_activity_rework": "update",
        "publish_farm_activity": "update",
        "close_farm_activity_exception": "update",
        "get_farm_activity": "query",
        "list_farm_activity": "query",
        "create_my_location": "update",
        "get_my_location": "update",
        "create_my_farm": "update",
        "get_my_farm": "update",
        "create_my_location_with_farm": "update",
        "list_my_organizations": "update",
        "list_my_locations": "update",
        "list_my_farms": "update",
        "create_observation": "update",
        "create_encrypted_observation": "update",
        "rework_observation": "update",
        "rework_encrypted_observation": "update",
        "get_my_observation_rework": "update",
        "get_my_encrypted_observation_payload": "update",
        "get_vetkey_policy": "query",
        "configure_vetkey_policy": "update",
        "configure_recovery_policy": "update",
        "clear_recovery_policy": "update",
        "get_recovery_policy": "update",
        "list_recovery_observations": "update",
        "get_recovery_encrypted_payload": "update",
        "derive_recovery_payload_key": "update",
        "recover_organization_owner": "update",
        "get_observation_payload_public_key": "update",
        "derive_observation_payload_key_for_upload": "update",
        "derive_observation_payload_key": "update",
        "submit_observation": "update",
        "verify_observation": "update",
        "reject_observation": "update",
        "get_my_observation": "update",
        "list_my_observations": "update",
        "get_public_observation": "query",
        "list_organization_audit": "update",
        "list_my_audit": "update",
        "storage_state": "query",
        "list_metric_definitions": "query",
        "register_metric_definition": "update",
        "compute_metric": "update",
        "get_my_metric_value": "update",
        "list_my_metric_values": "update",
        "analytics_metric_values_summary": "update",
        "verify_metric_value": "update",
        "reject_metric_value": "update",
        "get_public_metric_value": "query",
        "configure_attestation_chain": "update",
        "get_attestation_signer": "update",
        "sign_attestation_intent": "update",
        "get_my_attestation_signature": "update",
        "submit_attestation_intent": "update",
        "reconcile_attestation_intent": "update",
        "get_my_attestation_submission": "update",
        "get_attestation_chain_config": "query",
        "verify_attestation_chain": "update",
        "request_metric_attestation": "update",
        "get_my_attestation_intent": "update",
        "list_my_attestation_intents": "update",
        "create_governance_circle": "update",
        "get_governance_circle": "query",
        "list_governance_circles": "query",
        "create_governance_role": "update",
        "get_governance_role": "query",
        "list_governance_roles": "query",
        "create_governance_assignment": "update",
        "get_governance_assignment": "query",
        "list_governance_assignments": "query",
        "activate_governance_assignment": "update",
        "create_governance_authority_domain": "update",
        "get_governance_authority_domain": "query",
        "list_governance_authority_domains": "query",
        "create_governance_tension": "update",
        "get_governance_tension": "query",
        "list_governance_tensions": "query",
        "submit_governance_tension": "update",
        "triage_governance_tension": "update",
        "create_governance_proposal": "update",
        "get_governance_proposal": "query",
        "list_governance_proposals": "query",
        "submit_governance_proposal": "update",
        "start_governance_proposal_review": "update",
        "approve_governance_proposal": "update",
        "reject_governance_proposal": "update",
        "implement_governance_proposal": "update",
        "supersede_governance_proposal": "update",
        "cancel_governance_proposal": "update",
        "raise_governance_objection": "update",
        "list_governance_objections": "query",
        "resolve_governance_objection": "update",
        "withdraw_governance_objection": "update",
        "record_governance_review": "update",
        "list_governance_reviews": "query",
        "list_governance_decisions": "query",
        "schedule_workflow_run": "update",
        "list_workflow_schedules": "query",
        "list_workflow_outbox": "query",
        "claim_workflow_outbox": "update",
        "mark_workflow_outbox_delivered": "update",
        "mark_workflow_outbox_failed": "update",
        "mark_workflow_outbox_poisoned": "update",
        "mark_workflow_outbox_requires_human": "update",
        "reclaim_workflow_outbox_lease": "update",
        "discard_workflow_outbox_event": "update",
        "replay_workflow_outbox_event": "update",
        "dispatch_workflow_outbox_once": "update",
        "register_agent": "update",
        "get_agent": "query",
        "list_agents": "query",
        "revoke_agent_registration": "update",
        "delegate_agent_capabilities": "update",
        "revoke_agent_delegation": "update",
        "list_agent_delegations": "query",
        "create_agent_task": "update",
        "get_agent_task": "query",
        "list_agent_tasks": "query",
        "submit_agent_task": "update",
        "accept_agent_task": "update",
        "reject_agent_task": "update",
        "list_agent_actions": "query",
        "configure_forms_canister": "update",
        "forms_authorize": "update",
        "configure_integration_canister": "update",
        "integration_authorize": "update",
        "integration_authorize_organization": "update",
    }


def test_the_canister_exports_exactly_what_the_did_declares() -> None:
    source = parse_rust_methods(DEFAULT_RUST.read_text(encoding="utf-8"))
    declared = parse_did_methods(DEFAULT_DID.read_text(encoding="utf-8"))

    assert set(source) == set(declared)


def test_a_method_declared_in_the_did_but_missing_from_the_canister_fails(
    tmp_path: Path,
) -> None:
    did = write(
        tmp_path,
        "extra.did",
        DID_HEADER + "  whoami : () -> (principal) query;\n  phantom : () -> (nat64);\n}\n",
    )
    rust = write(
        tmp_path,
        "lib.rs",
        "#[query]\nfn whoami() -> Principal { todo!() }\n",
    )

    problems = check(did, rust)

    assert len(problems) == 1
    assert "phantom" in problems[0]
    assert "declared in the .did but not exported" in problems[0]


def test_a_method_exported_but_missing_from_the_did_fails(tmp_path: Path) -> None:
    did = write(tmp_path, "missing.did", DID_HEADER + "  whoami : () -> (principal) query;\n}\n")
    rust = write(
        tmp_path,
        "lib.rs",
        "#[query]\nfn whoami() -> Principal { todo!() }\n#[update]\nfn brand_new() -> u64 { 1 }\n",
    )

    problems = check(did, rust)

    assert len(problems) == 1
    assert "brand_new" in problems[0]
    assert "missing from the .did" in problems[0]


def test_async_canister_methods_are_part_of_the_contract(tmp_path: Path) -> None:
    did = write(
        tmp_path,
        "async.did",
        DID_HEADER + "  whoami : () -> (principal) query;\n  derive_key : (blob) -> (blob);\n}\n",
    )
    rust = write(
        tmp_path,
        "lib.rs",
        "#[query]\nfn whoami() -> Principal { todo!() }\n"
        "#[update]\nasync fn derive_key(input: Vec<u8>) -> Vec<u8> { input }\n",
    )

    assert check(did, rust) == []
    assert parse_rust_methods(rust.read_text()) == {"whoami": "query", "derive_key": "update"}


def test_a_query_update_kind_mismatch_fails(tmp_path: Path) -> None:
    did = write(tmp_path, "kind.did", DID_HEADER + "  whoami : () -> (principal) query;\n}\n")
    rust = write(
        tmp_path,
        "lib.rs",
        "#[update]\nfn whoami() -> Principal { todo!() }\n",
    )

    problems = check(did, rust)

    assert len(problems) == 1
    assert ".did says query but the canister exports #update" in problems[0]


def test_canister_lifecycle_hooks_are_not_service_methods(tmp_path: Path) -> None:
    did = write(tmp_path, "hooks.did", DID_HEADER + "  whoami : () -> (principal) query;\n}\n")
    hooks = "".join(f"#[ic_cdk::update]\nfn {name}() {{ }}\n" for name in NON_SERVICE_METHODS)
    rust = write(tmp_path, "lib.rs", "#[query]\nfn whoami() -> Principal { todo!() }\n" + hooks)

    assert compare_methods(parse_rust_methods(rust.read_text()), parse_did_methods(did.read_text())) == []


def test_a_post_upgrade_hook_is_not_treated_as_an_exported_method() -> None:
    source = parse_rust_methods(DEFAULT_RUST.read_text(encoding="utf-8"))

    assert "post_upgrade" not in source
    assert "storage_state" in source


def test_a_did_without_a_service_block_is_rejected(tmp_path: Path) -> None:
    did = write(tmp_path, "broken.did", "type Profile = record { a : nat };\n")

    with pytest.raises(ContractError, match="no service block"):
        parse_did_methods(did.read_text(encoding="utf-8"))


def test_a_canister_without_exported_methods_is_rejected(tmp_path: Path) -> None:
    rust = write(tmp_path, "empty.rs", "fn helper() {}\n")

    with pytest.raises(ContractError, match="no #\\[query\\] or #\\[update\\]"):
        parse_rust_methods(rust.read_text(encoding="utf-8"))


def test_wasm_magic_and_size_budget_are_enforced(tmp_path: Path) -> None:
    assert DEFAULT_MAX_WASM_KIB == 8192
    good = tmp_path / "good.wasm"
    good.write_bytes(b"\x00asm" + struct.pack("<I", 1) + b"\x00" * 64)
    assert check_wasm(good, max_kib=DEFAULT_MAX_WASM_KIB) == []

    bad_magic = tmp_path / "bad.wasm"
    bad_magic.write_bytes(b"not-wasm" + b"\x00" * 64)
    problems = check_wasm(bad_magic, max_kib=DEFAULT_MAX_WASM_KIB)
    assert any("magic header" in problem for problem in problems)

    oversized = tmp_path / "big.wasm"
    oversized.write_bytes(b"\x00asm" + struct.pack("<I", 1) + b"\x00" * (2048 * 1024))
    problems = check_wasm(oversized, max_kib=1024)
    assert any("budget" in problem for problem in problems)


def test_a_missing_wasm_is_reported_with_the_build_command(tmp_path: Path) -> None:
    with pytest.raises(ContractError, match="cargo build --release"):
        check_wasm(tmp_path / "absent.wasm", max_kib=DEFAULT_MAX_WASM_KIB)


def test_the_cli_exits_non_zero_on_a_contract_mismatch(tmp_path: Path) -> None:
    did = write(tmp_path, "drift.did", DID_HEADER + "  whoami : () -> (principal) query;\n  ghost : () -> (nat);\n}\n")
    rust = write(tmp_path, "lib.rs", "#[query]\nfn whoami() -> Principal { todo!() }\n")

    result = subprocess.run(
        [sys.executable, str(SCRIPT), "--did", str(did), "--rust", str(rust)],
        check=False,
        capture_output=True,
        text=True,
    )

    assert result.returncode == 1
    assert "ghost" in result.stderr
    assert "ICP contract check failed" in result.stderr


def test_the_cli_passes_on_the_real_contract() -> None:
    result = subprocess.run(
        [sys.executable, str(SCRIPT)],
        check=False,
        capture_output=True,
        text=True,
        cwd=ROOT,
    )

    assert result.returncode == 0, result.stderr
    assert "ICP contract check passed" in result.stdout
    # stdout is read by humans and CI logs only; keep it to one line.
    assert len(result.stdout.strip().splitlines()) == 1
