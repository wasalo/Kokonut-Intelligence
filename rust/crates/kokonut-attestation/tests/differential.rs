use std::fs;
use std::path::PathBuf;

use kokonut_attestation::{
    eas_schema_uid, AttestationContext, EligibleMetricClaim, EvmAddress, MetricClaimInput,
    PreparedMetricAttestation, METRIC_SCHEMA_NAME, METRIC_SCHEMA_REVOCABLE, METRIC_SCHEMA_TEXT,
    METRIC_SCHEMA_VERSION,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Fixture {
    schema: SchemaFixture,
    known_schema_uid_vectors: Vec<SchemaUidVector>,
    cases: Vec<Case>,
}

#[derive(Debug, Deserialize)]
struct SchemaFixture {
    name: String,
    version: u32,
    text: String,
    revocable: bool,
}

#[derive(Debug, Deserialize)]
struct SchemaUidVector {
    name: String,
    schema: String,
    resolver: String,
    revocable: bool,
    expected_uid: String,
}

#[derive(Debug, Deserialize)]
struct Case {
    name: String,
    claim: MetricClaimInput,
    context: ContextFixture,
    schema_uid: String,
    canonical_json: String,
    claim_digest: String,
    abi_data: String,
}

#[derive(Debug, Deserialize)]
struct ContextFixture {
    chain_id: u64,
    eas_address: String,
    resolver: String,
}

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../tests/fixtures/icp_attestation/cases.json")
}

fn load_fixture() -> Fixture {
    let bytes = fs::read(fixture_path()).expect("committed attestation fixture is readable");
    serde_json::from_slice(&bytes).expect("committed attestation fixture is valid JSON")
}

fn hex(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2 + 2);
    output.push_str("0x");
    for byte in bytes {
        use std::fmt::Write;
        write!(output, "{byte:02x}").unwrap();
    }
    output
}

#[test]
fn committed_python_fixtures_match_the_rust_kernel_exactly() {
    let fixture = load_fixture();
    assert_eq!(fixture.schema.name, METRIC_SCHEMA_NAME);
    assert_eq!(fixture.schema.version, METRIC_SCHEMA_VERSION);
    assert_eq!(fixture.schema.text, METRIC_SCHEMA_TEXT);
    assert_eq!(fixture.schema.revocable, METRIC_SCHEMA_REVOCABLE);

    for case in fixture.cases {
        let claim = EligibleMetricClaim::new(case.claim)
            .unwrap_or_else(|error| panic!("{} is invalid: {error}", case.name));
        let context = AttestationContext::new(
            case.context.chain_id,
            EvmAddress::from_hex(&case.context.eas_address).unwrap(),
            EvmAddress::from_hex(&case.context.resolver).unwrap(),
        )
        .unwrap_or_else(|error| panic!("{} context is invalid: {error}", case.name));
        assert_eq!(
            context.schema_uid().to_hex(),
            case.schema_uid,
            "{} schema UID",
            case.name
        );
        assert_eq!(
            claim.canonical_json(&context).unwrap(),
            case.canonical_json,
            "{} canonical claim",
            case.name
        );

        let prepared = PreparedMetricAttestation::new(claim, context).unwrap();
        assert_eq!(
            prepared.claim_digest().to_hex(),
            case.claim_digest,
            "{} claim digest",
            case.name
        );
        assert_eq!(
            hex(prepared.eas_data()),
            case.abi_data,
            "{} ABI payload",
            case.name
        );
    }
}

#[test]
fn known_schema_uid_vectors_match_eas_packed_encoding() {
    let fixture = load_fixture();
    for vector in fixture.known_schema_uid_vectors {
        let resolver = EvmAddress::from_hex(&vector.resolver).unwrap();
        let uid = eas_schema_uid(&vector.schema, resolver, vector.revocable).unwrap();
        assert_eq!(uid.to_hex(), vector.expected_uid, "{}", vector.name);
    }
}

#[test]
fn the_fixture_covers_scale_unicode_signed_values_and_both_formula_keys() {
    let fixture = load_fixture();
    let names: std::collections::BTreeSet<_> = fixture
        .cases
        .iter()
        .map(|case| case.name.as_str())
        .collect();
    for required in [
        "loss_rate_twelve_point_34",
        "first_time_through_unicode_summary",
        "zero_loss_rate",
        "signed_value_encoding",
        "maximum_i64_value",
    ] {
        assert!(names.contains(required), "missing {required}");
    }
    assert!(
        fixture
            .cases
            .iter()
            .any(|case| case.claim.public_summary.contains('🌱')),
        "the canonical encoding must cover non-ASCII summaries"
    );
    assert!(
        fixture.cases.iter().any(|case| case.claim.value < 0),
        "the ABI schema is int256 and must exercise a negative value"
    );
}
