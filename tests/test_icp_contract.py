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
    DEFAULT_RUST,
    NON_SERVICE_METHODS,
    ContractError,
    check,
    check_wasm,
    compare_methods,
    parse_did_methods,
    parse_rust_methods,
)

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
        "verify_metric_value": "update",
        "get_public_metric_value": "query",
        "request_metric_attestation": "update",
        "get_my_attestation_intent": "update",
        "list_my_attestation_intents": "update",
        "configure_attestation_chain": "update",
        "get_attestation_chain_config": "query",
        "verify_attestation_chain": "update",
        "get_attestation_signer": "update",
        "sign_attestation_intent": "update",
        "get_my_attestation_signature": "update",
        "submit_attestation_intent": "update",
        "reconcile_attestation_intent": "update",
        "get_my_attestation_submission": "update",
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
    good = tmp_path / "good.wasm"
    good.write_bytes(b"\x00asm" + struct.pack("<I", 1) + b"\x00" * 64)
    assert check_wasm(good, max_kib=4096) == []

    bad_magic = tmp_path / "bad.wasm"
    bad_magic.write_bytes(b"not-wasm" + b"\x00" * 64)
    problems = check_wasm(bad_magic, max_kib=4096)
    assert any("magic header" in problem for problem in problems)

    oversized = tmp_path / "big.wasm"
    oversized.write_bytes(b"\x00asm" + struct.pack("<I", 1) + b"\x00" * (2048 * 1024))
    problems = check_wasm(oversized, max_kib=1024)
    assert any("budget" in problem for problem in problems)


def test_a_missing_wasm_is_reported_with_the_build_command(tmp_path: Path) -> None:
    with pytest.raises(ContractError, match="cargo build --release"):
        check_wasm(tmp_path / "absent.wasm", max_kib=4096)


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
