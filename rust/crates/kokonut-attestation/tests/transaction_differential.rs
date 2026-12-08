use std::fs;
use std::path::PathBuf;

use kokonut_attestation::{decode_hex_bytes, encode_hex_bytes, Eip1559Transaction, EvmAddress};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Fixture {
    cases: Vec<Case>,
}

#[derive(Debug, Deserialize)]
struct Case {
    name: String,
    transaction: TransactionFixture,
    signing_hash: String,
    signature: String,
    recovery_id: u8,
    raw_transaction: String,
    transaction_hash: String,
}

#[derive(Debug, Deserialize)]
struct TransactionFixture {
    chain_id: u64,
    nonce: u64,
    max_priority_fee_per_gas: u64,
    max_fee_per_gas: u64,
    gas_limit: u64,
    destination: String,
    value: u64,
    data: String,
}

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../tests/fixtures/icp_attestation/transaction_cases.json")
}

fn load_fixture() -> Fixture {
    let bytes = fs::read(fixture_path()).expect("transaction fixture is readable");
    serde_json::from_slice(&bytes).expect("transaction fixture is valid JSON")
}

fn hex(bytes: &[u8]) -> String {
    format!("0x{}", encode_hex_bytes(bytes))
}

#[test]
fn eth_account_transaction_vectors_match_exactly() {
    for case in load_fixture().cases {
        let transaction = Eip1559Transaction::new(
            case.transaction.chain_id,
            case.transaction.nonce,
            case.transaction.max_priority_fee_per_gas,
            case.transaction.max_fee_per_gas,
            case.transaction.gas_limit,
            EvmAddress::from_hex(&case.transaction.destination).unwrap(),
            case.transaction.value,
            decode_hex_bytes(&case.transaction.data).unwrap(),
        )
        .unwrap();
        assert_eq!(
            hex(&transaction.signing_hash()),
            case.signing_hash,
            "{} signing hash",
            case.name
        );

        let signature_bytes = decode_hex_bytes(&case.signature).unwrap();
        let signature: [u8; 64] = signature_bytes.try_into().unwrap();
        let raw = transaction
            .signed_payload(&signature, case.recovery_id)
            .unwrap();
        assert_eq!(
            hex(&raw),
            case.raw_transaction,
            "{} raw transaction",
            case.name
        );
        assert_eq!(
            hex(&transaction.transaction_hash(&raw)),
            case.transaction_hash,
            "{} transaction hash",
            case.name
        );
    }
}

#[test]
fn the_fixture_covers_long_eas_data_and_empty_data() {
    let fixture = load_fixture();
    let names: std::collections::BTreeSet<_> = fixture
        .cases
        .iter()
        .map(|case| case.name.as_str())
        .collect();
    assert!(names.contains("eas_payload"));
    assert!(names.contains("empty_payload"));
    assert!(fixture
        .cases
        .iter()
        .any(|case| case.transaction.data.len() > 300));
    assert!(fixture
        .cases
        .iter()
        .any(|case| case.transaction.data == "0x"));
}
