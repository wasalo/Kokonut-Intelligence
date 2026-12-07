use std::collections::BTreeMap;

use kokonut_metric::{MetricUnit, PERCENT_SCALE};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::error::AttestationError;
use crate::hex::{decode_hex, encode_hex, encode_hex_prefixed};

pub const CLAIM_DOMAIN: &str = "kokonut:icp:metric-attestation:v1";
pub const MAX_CLAIM_ID_BYTES: usize = 128;
pub const MAX_METRIC_KEY_BYTES: usize = 64;
pub const MAX_PUBLIC_SUMMARY_BYTES: usize = 512;

/// Untrusted, serializable input used by fixture generation and, later, the
/// canister boundary. `EligibleMetricClaim::new` is the only way to turn it
/// into the value the ABI encoder accepts.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MetricClaimInput {
    pub organization_id: String,
    pub location_id: String,
    pub value_id: String,
    pub metric_key: String,
    pub formula_version: u32,
    pub value: i64,
    pub unit: MetricUnit,
    pub scale: u8,
    pub period_start_ns: u64,
    pub period_end_ns: u64,
    pub input_digest: String,
    pub public_summary: String,
    pub reviewed_at_ns: u64,
}

/// A verified metric that has passed the source-side eligibility checks.
///
/// The type deliberately has no optional value or period: a null metric and a
/// metric without both period bounds cannot be constructed, so they cannot
/// reach the ABI encoder.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EligibleMetricClaim {
    organization_id: String,
    location_id: String,
    value_id: String,
    metric_key: String,
    formula_version: u32,
    value: i64,
    unit: MetricUnit,
    scale: u8,
    period_start_ns: u64,
    period_end_ns: u64,
    input_digest: [u8; 32],
    public_summary: String,
    reviewed_at_ns: u64,
}

impl EligibleMetricClaim {
    pub fn new(input: MetricClaimInput) -> Result<Self, AttestationError> {
        validate_id("organization_id", &input.organization_id)?;
        validate_id("location_id", &input.location_id)?;
        validate_id("value_id", &input.value_id)?;
        validate_metric_key(&input.metric_key)?;
        if input.formula_version == 0 {
            return Err(invalid("formula_version must be greater than zero"));
        }
        if input.unit != MetricUnit::Percent {
            return Err(invalid("this schema version supports percent only"));
        }
        if input.scale != PERCENT_SCALE {
            return Err(invalid("this schema version requires scale 2"));
        }
        if input.period_start_ns == 0 || input.period_end_ns == 0 {
            return Err(invalid(
                "metric period timestamps must be greater than zero",
            ));
        }
        if input.period_start_ns > input.period_end_ns {
            return Err(invalid("metric period start must not be after its end"));
        }
        if input.reviewed_at_ns == 0 {
            return Err(invalid("reviewed_at_ns must be greater than zero"));
        }
        let input_digest = decode_hex::<32>(&input.input_digest)?;
        let public_summary = input.public_summary.trim().to_owned();
        if public_summary.is_empty() {
            return Err(invalid("public_summary must not be empty"));
        }
        if public_summary.len() > MAX_PUBLIC_SUMMARY_BYTES {
            return Err(invalid("public_summary is too long"));
        }
        Ok(Self {
            organization_id: input.organization_id,
            location_id: input.location_id,
            value_id: input.value_id,
            metric_key: input.metric_key,
            formula_version: input.formula_version,
            value: input.value,
            unit: input.unit,
            scale: input.scale,
            period_start_ns: input.period_start_ns,
            period_end_ns: input.period_end_ns,
            input_digest,
            public_summary,
            reviewed_at_ns: input.reviewed_at_ns,
        })
    }

    pub fn organization_id(&self) -> &str {
        &self.organization_id
    }

    pub fn location_id(&self) -> &str {
        &self.location_id
    }

    pub fn value_id(&self) -> &str {
        &self.value_id
    }

    pub fn metric_key(&self) -> &str {
        &self.metric_key
    }

    pub fn formula_version(&self) -> u32 {
        self.formula_version
    }

    pub fn value(&self) -> i64 {
        self.value
    }

    pub fn unit(&self) -> MetricUnit {
        self.unit
    }

    pub fn scale(&self) -> u8 {
        self.scale
    }

    pub fn period_start_ns(&self) -> u64 {
        self.period_start_ns
    }

    pub fn period_end_ns(&self) -> u64 {
        self.period_end_ns
    }

    pub fn input_digest(&self) -> &[u8; 32] {
        &self.input_digest
    }

    pub fn input_digest_hex(&self) -> String {
        encode_hex(&self.input_digest)
    }

    pub fn public_summary(&self) -> &str {
        &self.public_summary
    }

    pub fn reviewed_at_ns(&self) -> u64 {
        self.reviewed_at_ns
    }

    /// Canonical claim bytes are sorted compact JSON. Every 64-bit quantity is
    /// a decimal string so a JSON consumer cannot lose precision.
    pub fn canonical_json(&self, context: &AttestationContext) -> Result<String, AttestationError> {
        let mut root = BTreeMap::new();
        root.insert("chain_id", Value::String(context.chain_id.to_string()));
        root.insert("eas_address", Value::String(context.eas_address.to_hex()));
        root.insert("claim_domain", Value::String(CLAIM_DOMAIN.to_owned()));
        root.insert("formula_version", Value::from(self.formula_version));
        root.insert("input_digest", Value::String(self.input_digest_hex()));
        root.insert("location_id", Value::String(self.location_id.clone()));
        root.insert("metric_key", Value::String(self.metric_key.clone()));
        root.insert(
            "organization_id",
            Value::String(self.organization_id.clone()),
        );
        root.insert(
            "period_end_ns",
            Value::String(self.period_end_ns.to_string()),
        );
        root.insert(
            "period_start_ns",
            Value::String(self.period_start_ns.to_string()),
        );
        root.insert("public_summary", Value::String(self.public_summary.clone()));
        root.insert(
            "reviewed_at_ns",
            Value::String(self.reviewed_at_ns.to_string()),
        );
        root.insert("scale", Value::from(self.scale));
        root.insert("schema_uid", Value::String(context.schema_uid.to_hex()));
        root.insert("unit", Value::String(self.unit.as_str().to_owned()));
        root.insert("value", Value::String(self.value.to_string()));
        root.insert("value_id", Value::String(self.value_id.clone()));
        serde_json::to_string(&root).map_err(|_| AttestationError::Serialization)
    }

    pub fn claim_digest(
        &self,
        context: &AttestationContext,
    ) -> Result<ClaimDigest, AttestationError> {
        let canonical = self.canonical_json(context)?;
        Ok(ClaimDigest(Sha256::digest(canonical.as_bytes()).into()))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClaimDigest(pub [u8; 32]);

impl ClaimDigest {
    pub fn to_hex(self) -> String {
        encode_hex(&self.0)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EvmAddress(pub [u8; 20]);

impl EvmAddress {
    pub fn from_hex(value: &str) -> Result<Self, AttestationError> {
        Ok(Self(decode_hex::<20>(value)?))
    }

    pub fn as_bytes(self) -> [u8; 20] {
        self.0
    }

    pub fn is_zero(self) -> bool {
        self.0 == [0_u8; 20]
    }

    pub fn to_hex(self) -> String {
        encode_hex_prefixed(&self.0)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SchemaUid(pub [u8; 32]);

impl SchemaUid {
    pub fn from_hex(value: &str) -> Result<Self, AttestationError> {
        Ok(Self(decode_hex::<32>(value)?))
    }

    pub fn to_hex(self) -> String {
        encode_hex_prefixed(&self.0)
    }
}

/// Chain and schema context is part of the claim commitment. A claim approved
/// for one chain/schema cannot be replayed under another configuration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttestationContext {
    chain_id: u64,
    eas_address: EvmAddress,
    resolver: EvmAddress,
    schema_uid: SchemaUid,
}

impl AttestationContext {
    pub fn new(
        chain_id: u64,
        eas_address: EvmAddress,
        resolver: EvmAddress,
    ) -> Result<Self, AttestationError> {
        if chain_id == 0 {
            return Err(invalid("chain_id must be greater than zero"));
        }
        if eas_address.is_zero() {
            return Err(invalid("EAS address must not be zero"));
        }
        if resolver.is_zero() {
            return Err(invalid("resolver address must not be zero"));
        }
        Ok(Self {
            chain_id,
            eas_address,
            resolver,
            schema_uid: crate::schema::metric_schema_uid(resolver),
        })
    }

    pub fn chain_id(&self) -> u64 {
        self.chain_id
    }

    pub fn eas_address(&self) -> EvmAddress {
        self.eas_address
    }

    pub fn resolver(&self) -> EvmAddress {
        self.resolver
    }

    pub fn schema_uid(&self) -> SchemaUid {
        self.schema_uid
    }
}

fn validate_id(field: &str, value: &str) -> Result<(), AttestationError> {
    if value.is_empty()
        || value.len() > MAX_CLAIM_ID_BYTES
        || value.trim() != value
        || value.chars().any(char::is_whitespace)
    {
        return Err(invalid(format!(
            "{field} must be non-empty, trimmed, bounded and contain no whitespace"
        )));
    }
    Ok(())
}

fn validate_metric_key(value: &str) -> Result<(), AttestationError> {
    if value.is_empty()
        || value.len() > MAX_METRIC_KEY_BYTES
        || value.trim() != value
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
    {
        return Err(invalid(
            "metric_key must be lowercase ASCII letters, digits or underscores",
        ));
    }
    Ok(())
}

fn invalid(message: impl Into<String>) -> AttestationError {
    AttestationError::InvalidInput(message.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claim_input() -> MetricClaimInput {
        MetricClaimInput {
            organization_id: "org-0000000000000001".to_owned(),
            location_id: "loc-0000000000000001".to_owned(),
            value_id: "metric-0000000000000001".to_owned(),
            metric_key: "loss_rate_pct".to_owned(),
            formula_version: 1,
            value: 1_234,
            unit: MetricUnit::Percent,
            scale: PERCENT_SCALE,
            period_start_ns: 1_700_000_000_000_000_000,
            period_end_ns: 1_700_086_400_000_000_000,
            input_digest: "ab".repeat(32),
            public_summary: "  Adelphi loss rate verified.  ".to_owned(),
            reviewed_at_ns: 1_700_086_400_000_000_001,
        }
    }

    fn context() -> AttestationContext {
        AttestationContext::new(42_220, EvmAddress([2_u8; 20]), EvmAddress([3_u8; 20])).unwrap()
    }

    #[test]
    fn valid_input_is_normalized_and_digest_is_stable() {
        let claim = EligibleMetricClaim::new(claim_input()).unwrap();
        assert_eq!(claim.public_summary(), "Adelphi loss rate verified.");
        assert_eq!(claim.input_digest(), &[0xab_u8; 32]);

        let first = claim.claim_digest(&context()).unwrap();
        let second = claim.claim_digest(&context()).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.to_hex().len(), 64);
    }

    #[test]
    fn invalid_eligibility_is_rejected_before_encoding() {
        let mut missing_period = claim_input();
        missing_period.period_start_ns = 0;
        assert!(EligibleMetricClaim::new(missing_period).is_err());

        let mut reversed_period = claim_input();
        reversed_period.period_end_ns = reversed_period.period_start_ns - 1;
        assert!(EligibleMetricClaim::new(reversed_period).is_err());

        let mut wrong_scale = claim_input();
        wrong_scale.scale = 3;
        assert!(EligibleMetricClaim::new(wrong_scale).is_err());

        let mut blank_summary = claim_input();
        blank_summary.public_summary = "   ".to_owned();
        assert!(EligibleMetricClaim::new(blank_summary).is_err());

        let mut bad_digest = claim_input();
        bad_digest.input_digest = "xyz".to_owned();
        assert!(EligibleMetricClaim::new(bad_digest).is_err());
    }

    #[test]
    fn claim_digest_binds_chain_schema_summary_and_value() {
        let claim = EligibleMetricClaim::new(claim_input()).unwrap();
        let baseline = claim.claim_digest(&context()).unwrap();

        let other_context =
            AttestationContext::new(44_787, EvmAddress([2_u8; 20]), EvmAddress([3_u8; 20]))
                .unwrap();
        assert_ne!(baseline, claim.claim_digest(&other_context).unwrap());

        let mut changed = claim_input();
        changed.public_summary = "Different summary".to_owned();
        let changed = EligibleMetricClaim::new(changed).unwrap();
        assert_ne!(baseline, changed.claim_digest(&context()).unwrap());

        let mut changed = claim_input();
        changed.value = 1_235;
        let changed = EligibleMetricClaim::new(changed).unwrap();
        assert_ne!(baseline, changed.claim_digest(&context()).unwrap());
    }

    #[test]
    fn address_and_schema_uid_parsing_is_exact() {
        assert!(EvmAddress::from_hex("0x1234").is_err());
        assert!(EvmAddress::from_hex(&format!("0x{}", "gg".repeat(20))).is_err());
        assert_eq!(
            EvmAddress::from_hex(&format!("0x{}", "11".repeat(20)))
                .unwrap()
                .to_hex(),
            format!("0x{}", "11".repeat(20))
        );
        assert!(SchemaUid::from_hex(&"ab".repeat(31)).is_err());
    }
}
