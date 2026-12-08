use sha3::{Digest, Keccak256};

use crate::error::AttestationError;
use crate::model::{AttestationContext, ClaimDigest, EligibleMetricClaim, EvmAddress, SchemaUid};

pub const METRIC_SCHEMA_NAME: &str = "Kokonut Metric";
pub const METRIC_SCHEMA_VERSION: u32 = 1;
pub const METRIC_SCHEMA_TEXT: &str = "string metricKey,uint32 formulaVersion,int256 value,uint8 scale,string unit,uint64 periodStartNs,uint64 periodEndNs,bytes32 inputDigest,bytes32 claimDigest";
pub const METRIC_SCHEMA_REVOCABLE: bool = true;
pub const MAX_SCHEMA_TEXT_BYTES: usize = 4_096;

const ABI_HEAD_WORDS: usize = 9;
const ABI_WORD_BYTES: usize = 32;
const ABI_HEAD_BYTES: usize = ABI_HEAD_WORDS * ABI_WORD_BYTES;

/// EAS SchemaRegistry computes a UID as
/// `keccak256(abi.encodePacked(schema, resolver, revocable))`.
pub fn eas_schema_uid(
    schema_text: &str,
    resolver: EvmAddress,
    revocable: bool,
) -> Result<SchemaUid, AttestationError> {
    if schema_text.is_empty() || schema_text.len() > MAX_SCHEMA_TEXT_BYTES {
        return Err(AttestationError::InvalidInput(
            "schema text must be non-empty and bounded".to_owned(),
        ));
    }
    let mut packed = Vec::with_capacity(schema_text.len() + 20 + 1);
    packed.extend(schema_text.as_bytes());
    packed.extend(resolver.as_bytes());
    packed.push(u8::from(revocable));
    Ok(SchemaUid(Keccak256::digest(packed).into()))
}

pub fn keccak256(value: &[u8]) -> [u8; 32] {
    Keccak256::digest(value).into()
}

pub fn metric_schema_uid(resolver: EvmAddress) -> SchemaUid {
    // The closed constant is valid by construction. Keeping the fallible
    // helper separate lets tests validate the algorithm against known EAS
    // vectors without weakening the production schema.
    eas_schema_uid(METRIC_SCHEMA_TEXT, resolver, METRIC_SCHEMA_REVOCABLE)
        .expect("the closed metric schema is non-empty and bounded")
}

/// Encode exactly the fields declared by `METRIC_SCHEMA_TEXT`.
///
/// This is the standard ABI head/tail encoding for the closed tuple. The two
/// dynamic strings are the first and fifth fields, so their tails follow the
/// nine-word head in schema order. Keeping the encoder narrow avoids pulling a
/// general EVM dependency graph into the canister.
pub fn encode_metric_attestation(
    claim: &EligibleMetricClaim,
    claim_digest: &ClaimDigest,
) -> Result<Vec<u8>, AttestationError> {
    let metric_key = claim.metric_key().as_bytes();
    let unit = claim.unit().as_str().as_bytes();
    let metric_tail_bytes = dynamic_tail_len(metric_key.len())?;
    let unit_offset = ABI_HEAD_BYTES
        .checked_add(metric_tail_bytes)
        .ok_or(AttestationError::Serialization)?;
    let total_bytes = unit_offset
        .checked_add(dynamic_tail_len(unit.len())?)
        .ok_or(AttestationError::Serialization)?;

    let mut encoded = Vec::with_capacity(total_bytes);
    push_u64(&mut encoded, ABI_HEAD_BYTES as u64);
    push_u64(&mut encoded, u64::from(claim.formula_version()));
    push_i64_as_i256(&mut encoded, claim.value());
    push_u64(&mut encoded, u64::from(claim.scale()));
    push_u64(
        &mut encoded,
        u64::try_from(unit_offset).map_err(|_| AttestationError::Serialization)?,
    );
    push_u64(&mut encoded, claim.period_start_ns());
    push_u64(&mut encoded, claim.period_end_ns());
    encoded.extend(claim.input_digest());
    encoded.extend(claim_digest.0);
    push_dynamic_bytes(&mut encoded, metric_key)?;
    push_dynamic_bytes(&mut encoded, unit)?;
    debug_assert_eq!(encoded.len(), total_bytes);
    Ok(encoded)
}

fn dynamic_tail_len(byte_len: usize) -> Result<usize, AttestationError> {
    let padded = byte_len
        .checked_add(ABI_WORD_BYTES - 1)
        .ok_or(AttestationError::Serialization)?
        / ABI_WORD_BYTES
        * ABI_WORD_BYTES;
    ABI_WORD_BYTES
        .checked_add(padded)
        .ok_or(AttestationError::Serialization)
}

fn push_dynamic_bytes(output: &mut Vec<u8>, value: &[u8]) -> Result<(), AttestationError> {
    push_u64(
        output,
        u64::try_from(value.len()).map_err(|_| AttestationError::Serialization)?,
    );
    output.extend(value);
    let padding = (ABI_WORD_BYTES - value.len() % ABI_WORD_BYTES) % ABI_WORD_BYTES;
    output.resize(output.len() + padding, 0);
    Ok(())
}

fn push_u64(output: &mut Vec<u8>, value: u64) {
    output.extend([0_u8; ABI_WORD_BYTES - 8]);
    output.extend(value.to_be_bytes());
}

fn push_i64_as_i256(output: &mut Vec<u8>, value: i64) {
    // int256 is a 32-byte big-endian two's-complement integer. Sign-extend the
    // i64 into the upper 24 bytes; the lower eight bytes retain its exact
    // two's-complement representation.
    output.extend([if value < 0 { 0xff_u8 } else { 0_u8 }; ABI_WORD_BYTES - 8]);
    output.extend((value as u64).to_be_bytes());
}

/// The complete, deterministic payload that a later canister PR can approve.
/// It contains no RPC client, signer or private key.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreparedMetricAttestation {
    claim: EligibleMetricClaim,
    context: AttestationContext,
    claim_digest: ClaimDigest,
    eas_data: Vec<u8>,
}

impl PreparedMetricAttestation {
    pub fn new(
        claim: EligibleMetricClaim,
        context: AttestationContext,
    ) -> Result<Self, AttestationError> {
        let claim_digest = claim.claim_digest(&context)?;
        let eas_data = encode_metric_attestation(&claim, &claim_digest)?;
        Ok(Self {
            claim,
            context,
            claim_digest,
            eas_data,
        })
    }

    pub fn claim(&self) -> &EligibleMetricClaim {
        &self.claim
    }

    pub fn context(&self) -> &AttestationContext {
        &self.context
    }

    pub fn claim_digest(&self) -> ClaimDigest {
        self.claim_digest
    }

    pub fn eas_data(&self) -> &[u8] {
        &self.eas_data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::MetricClaimInput;
    use kokonut_metric::{MetricUnit, PERCENT_SCALE};

    fn claim_input() -> MetricClaimInput {
        MetricClaimInput {
            organization_id: "org-0000000000000001".to_owned(),
            location_id: "loc-0000000000000001".to_owned(),
            value_id: "metric-0000000000000001".to_owned(),
            metric_key: "first_time_through_yield_pct".to_owned(),
            formula_version: 1,
            value: 8_765,
            unit: MetricUnit::Percent,
            scale: PERCENT_SCALE,
            period_start_ns: 1_700_000_000_000_000_000,
            period_end_ns: 1_700_086_400_000_000_000,
            input_digest: "cd".repeat(32),
            public_summary: "Adelphi first-time-through yield verified.".to_owned(),
            reviewed_at_ns: 1_700_086_400_000_000_001,
        }
    }

    fn prepared() -> PreparedMetricAttestation {
        let claim = EligibleMetricClaim::new(claim_input()).unwrap();
        let context =
            AttestationContext::new(42_220, EvmAddress([2_u8; 20]), EvmAddress([3_u8; 20]))
                .unwrap();
        PreparedMetricAttestation::new(claim, context).unwrap()
    }

    fn word(data: &[u8], index: usize) -> &[u8] {
        &data[index * ABI_WORD_BYTES..(index + 1) * ABI_WORD_BYTES]
    }

    fn word_u64(data: &[u8], index: usize) -> u64 {
        let word = word(data, index);
        assert_eq!(&word[..24], &[0_u8; 24]);
        u64::from_be_bytes(word[24..].try_into().unwrap())
    }

    #[test]
    fn schema_uid_matches_the_recorded_legacy_eas_vector() {
        let resolver = EvmAddress::from_hex("0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad").unwrap();
        let legacy_schema = "string locationId, string metric, int256 value, string unit, string period, string evidenceHash, string payloadCid";
        let uid = eas_schema_uid(legacy_schema, resolver, true).unwrap();
        assert_eq!(
            uid.to_hex(),
            "0xb99bb4b2a55218b8f4df1f0bd4c39400711809f13ef5d150d2903648c6590dfe"
        );
    }

    #[test]
    fn schema_uid_binds_schema_resolver_and_revocable_flag() {
        let resolver = EvmAddress([3_u8; 20]);
        let baseline = metric_schema_uid(resolver);
        assert_ne!(baseline, metric_schema_uid(EvmAddress([4_u8; 20])));
        assert_ne!(
            baseline,
            eas_schema_uid(METRIC_SCHEMA_TEXT, resolver, false).unwrap()
        );
        assert_ne!(
            baseline,
            eas_schema_uid(&format!("{METRIC_SCHEMA_TEXT} "), resolver, true).unwrap()
        );
    }

    #[test]
    fn abi_head_points_at_the_two_dynamic_tails() {
        let prepared = prepared();
        let data = prepared.eas_data();
        assert_eq!(word_u64(data, 0), ABI_HEAD_BYTES as u64);
        assert_eq!(word_u64(data, 1), 1);
        assert_eq!(word_u64(data, 2), 8_765);
        assert_eq!(word_u64(data, 3), u64::from(PERCENT_SCALE));
        assert_eq!(word_u64(data, 4), 352);
        assert_eq!(word_u64(data, 5), 1_700_000_000_000_000_000);
        assert_eq!(word_u64(data, 6), 1_700_086_400_000_000_000);
        assert_eq!(word(data, 7), &[0xcd_u8; 32]);
        assert_eq!(word(data, 8), &prepared.claim_digest().0);
        assert_eq!(word_u64(data, 9), 28);
        assert_eq!(&word(data, 10)[..28], b"first_time_through_yield_pct");
        assert_eq!(word_u64(data, 11), 7);
        assert_eq!(&word(data, 12)[..7], b"percent");
    }

    #[test]
    fn abi_encoding_is_deterministic_and_binds_the_claim_digest() {
        let first = prepared();
        let second = prepared();
        assert_eq!(first.eas_data(), second.eas_data());

        let mut changed = claim_input();
        changed.public_summary = "A different public summary".to_owned();
        let claim = EligibleMetricClaim::new(changed).unwrap();
        let changed = PreparedMetricAttestation::new(claim, first.context().clone()).unwrap();
        assert_ne!(first.claim_digest(), changed.claim_digest());
        assert_ne!(first.eas_data(), changed.eas_data());
    }

    #[test]
    fn signed_integer_encoding_covers_the_i64_boundary() {
        let mut input = claim_input();
        input.value = i64::MIN;
        let claim = EligibleMetricClaim::new(input).unwrap();
        let context =
            AttestationContext::new(42_220, EvmAddress([2_u8; 20]), EvmAddress([3_u8; 20]))
                .unwrap();
        let prepared = PreparedMetricAttestation::new(claim, context).unwrap();
        let value_word = word(prepared.eas_data(), 2);
        assert_eq!(&value_word[..24], &[0xff_u8; 24]);
        assert_eq!(&value_word[24..], &i64::MIN.to_be_bytes());
    }
}
