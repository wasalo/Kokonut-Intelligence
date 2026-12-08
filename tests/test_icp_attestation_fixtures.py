"""The committed Rust attestation fixtures must come from the Python reference."""

import json
import runpy
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "tests" / "fixtures" / "icp_attestation" / "cases.json"
GENERATOR = ROOT / "scripts" / "generate_icp_attestation_fixtures.py"
TRANSACTION_FIXTURE = (
    ROOT / "tests" / "fixtures" / "icp_attestation" / "transaction_cases.json"
)
TRANSACTION_GENERATOR = (
    ROOT / "scripts" / "generate_icp_attestation_transaction_fixtures.py"
)


def test_committed_attestation_fixture_matches_the_python_generator():
    namespace = runpy.run_path(str(GENERATOR))
    expected = namespace["build_fixtures"]()
    actual = json.loads(FIXTURE.read_text(encoding="utf-8"))
    assert actual == expected


def test_attestation_fixture_covers_scale_unicode_signed_values_and_schema_uids():
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    names = {case["name"] for case in fixture["cases"]}
    assert {
        "loss_rate_twelve_point_34",
        "first_time_through_unicode_summary",
        "zero_loss_rate",
        "signed_value_encoding",
        "maximum_i64_value",
    } <= names
    assert any("🌱" in case["claim"]["public_summary"] for case in fixture["cases"])
    assert any(case["claim"]["value"] < 0 for case in fixture["cases"])
    assert {
        vector["name"] for vector in fixture["known_schema_uid_vectors"]
    } == {"legacy_kokonut_impact", "metric_v1_test_resolver"}


def test_legacy_impact_uid_matches_the_recorded_schema_vector():
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    vector = next(
        vector
        for vector in fixture["known_schema_uid_vectors"]
        if vector["name"] == "legacy_kokonut_impact"
    )
    assert vector["expected_uid"] == (
        "0xb99bb4b2a55218b8f4df1f0bd4c39400711809f13ef5d150d2903648c6590dfe"
    )

def test_committed_transaction_fixture_matches_the_eth_account_generator():
    namespace = runpy.run_path(str(TRANSACTION_GENERATOR))
    expected = namespace["build_fixtures"]()
    actual = json.loads(TRANSACTION_FIXTURE.read_text(encoding="utf-8"))
    assert actual == expected


def test_transaction_fixture_covers_eas_and_empty_payloads():
    fixture = json.loads(TRANSACTION_FIXTURE.read_text(encoding="utf-8"))
    names = {case["name"] for case in fixture["cases"]}
    assert names == {"eas_payload", "empty_payload"}
    for case in fixture["cases"]:
        assert case["raw_transaction"].startswith("0x02")
        assert len(case["signing_hash"]) == 66
        assert len(case["transaction_hash"]) == 66
        assert case["recovery_id"] in (0, 1)
