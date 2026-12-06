//! Field observation and evidence lifecycle records.
//!
//! A draft is created, submitted, then verified or rejected by a *different*
//! reviewer. The digest is computed by the canister rather than accepted from
//! the client, so a stored record that has been tampered with is rejected when
//! it is read back.

use candid::{CandidType, Principal};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const MAX_SOURCE_BYTES: usize = 512;
pub const MAX_PUBLIC_SUMMARY_BYTES: usize = 512;
pub const MAX_REVIEW_REASON_BYTES: usize = 512;

/// Versioned domain separators for the encrypted-evidence prototype. The
/// key name is deliberately a test key: this is not a production key policy.
pub const OBSERVATION_PAYLOAD_CONTEXT: &[u8] = b"kokonut-observation-payload-v1";
pub const OBSERVATION_PAYLOAD_KEY_NAME: &str = "test_key_1";
pub const ENCRYPTED_OBSERVATION_ALGORITHM: &str = "vetkd-aes256-gcm-v1";
pub const MAX_ENCRYPTED_CIPHERTEXT_BYTES: usize = 2048;

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ObservationStatus {
    Draft,
    Submitted,
    Verified,
    Rejected,
    Rework,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ObservationInput {
    pub organization_id: String,
    pub location_id: String,
    pub farm_id: String,
    pub source: String,
    pub captured_at_ns: u64,
    pub public_consent: bool,
    pub public_summary: Option<String>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EncryptedObservationInput {
    pub organization_id: String,
    pub location_id: String,
    pub farm_id: String,
    pub captured_at_ns: u64,
    pub public_consent: bool,
    pub public_summary: Option<String>,
    pub payload_id: String,
    pub plaintext_digest: String,
    pub ciphertext: Vec<u8>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EncryptedObservationPayload {
    pub payload_id: String,
    pub algorithm: String,
    pub ciphertext: Vec<u8>,
    pub plaintext_digest: String,
    pub ciphertext_digest: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ObservationRework {
    pub organization_id: String,
    pub observation_id: String,
    pub reason: String,
    pub actor: Principal,
    pub occurred_at_ns: u64,
    pub previous_reviewer: Option<Principal>,
    pub previous_reviewed_at_ns: Option<u64>,
    pub previous_review_reason: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ObservationReworkReceipt {
    pub organization_id: String,
    pub observation_id: String,
    pub request_digest: String,
    pub reason: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Observation {
    pub id: String,
    pub organization_id: String,
    pub location_id: String,
    pub farm_id: String,
    pub source: String,
    pub captured_at_ns: u64,
    pub created_by: Principal,
    pub created_at_ns: u64,
    pub submitted_by: Option<Principal>,
    pub submitted_at_ns: Option<u64>,
    pub reviewed_by: Option<Principal>,
    pub reviewed_at_ns: Option<u64>,
    pub review_reason: Option<String>,
    pub status: ObservationStatus,
    pub evidence_digest: String,
    pub public_consent: bool,
    pub public_summary: Option<String>,
}

/// The only fields an unauthenticated public reader may see. Private source,
/// creator, reviewer, reason and consent data never appear here.
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PublicObservation {
    pub id: String,
    pub organization_id: String,
    pub location_id: String,
    pub farm_id: String,
    pub public_summary: String,
    pub evidence_digest: String,
    pub reviewed_at_ns: u64,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct ObservationPage {
    pub entries: Vec<Observation>,
    pub next_after_observation_id: Option<String>,
    pub scanned: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NewObservation {
    pub source: String,
    pub captured_at_ns: u64,
    pub public_consent: bool,
    pub public_summary: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObservationCreatedReceipt {
    /// Digest of the complete evidence request. A replay under the same key is
    /// accepted only when every canonical evidence field is unchanged.
    pub request_digest: String,
    pub observation_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObservationLifecycleReceipt {
    pub organization_id: String,
    pub observation_id: String,
    /// Present for verify/reject, absent for submit. This makes a changed
    /// review reason under a recycled key an idempotency conflict.
    pub review_reason: Option<String>,
}

pub fn observation_key(organization_id: &str, observation_id: &str) -> String {
    format!("{organization_id}/{observation_id}")
}

fn hex_digest(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

/// Canonical digest for the observation, independent of any client-supplied
/// hash. Scope, source, capture time, consent and the public summary are all
/// covered, so altering any evidence or projection field is detected on read.
/// Lifecycle attribution is audited separately and is not part of the evidence.
pub fn observation_digest(
    organization_id: &str,
    location_id: &str,
    farm_id: &str,
    source: &str,
    captured_at_ns: u64,
    public_consent: bool,
    public_summary: Option<&str>,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"kokonut-observation-v1");
    for value in [organization_id, location_id, farm_id, source] {
        hasher.update((value.len() as u64).to_be_bytes());
        hasher.update(value.as_bytes());
    }
    hasher.update(captured_at_ns.to_be_bytes());
    hasher.update([u8::from(public_consent)]);
    match public_summary {
        Some(summary) => {
            hasher.update([1]);
            hasher.update((summary.len() as u64).to_be_bytes());
            hasher.update(summary.as_bytes());
        }
        None => hasher.update([0]),
    }
    hex_digest(&hasher.finalize())
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex_digest(&hasher.finalize())
}

/// Deterministic vetKD input for one encrypted payload. The context is supplied
/// separately to the management canister and is already domain-separated.
pub fn observation_payload_key_input(organization_id: &str, payload_id: &str) -> Vec<u8> {
    format!("{organization_id}/{payload_id}").into_bytes()
}

/// Idempotency token for an encrypted create. The observation evidence digest
/// already binds the ciphertext digest and metadata; this adds the payload id
/// and the client-computed plaintext digest.
pub fn encrypted_observation_request_digest(
    evidence_digest: &str,
    payload_id: &str,
    plaintext_digest: &str,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"kokonut-encrypted-observation-request-v1");
    for value in [evidence_digest, payload_id, plaintext_digest] {
        hasher.update((value.len() as u64).to_be_bytes());
        hasher.update(value.as_bytes());
    }
    hex_digest(&hasher.finalize())
}
pub fn observation_rework_request_digest(evidence_digest: &str, reason: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"kokonut-observation-rework-v1");
    for value in [evidence_digest, reason] {
        hasher.update((value.len() as u64).to_be_bytes());
        hasher.update(value.as_bytes());
    }
    hex_digest(&hasher.finalize())
}
impl NewObservation {
    pub fn validate(
        source: &str,
        captured_at_ns: u64,
        public_consent: bool,
        public_summary: Option<&str>,
    ) -> Result<Self, ValidationError> {
        let source = source.trim().to_owned();
        if source.is_empty() {
            return Err(ValidationError::Empty("source"));
        }
        if source.len() > MAX_SOURCE_BYTES {
            return Err(ValidationError::TooLong("source"));
        }
        if captured_at_ns == 0 {
            return Err(ValidationError::ZeroTimestamp);
        }
        let public_summary = match public_summary {
            None => None,
            Some(summary) => {
                let summary = summary.trim().to_owned();
                if summary.is_empty() {
                    return Err(ValidationError::Empty("public_summary"));
                }
                if summary.len() > MAX_PUBLIC_SUMMARY_BYTES {
                    return Err(ValidationError::TooLong("public_summary"));
                }
                Some(summary)
            }
        };
        Ok(Self {
            source,
            captured_at_ns,
            public_consent,
            public_summary,
        })
    }
}

pub fn validate_review_reason(reason: &str) -> Result<String, ValidationError> {
    let reason = reason.trim().to_owned();
    if reason.is_empty() {
        return Err(ValidationError::Empty("review_reason"));
    }
    if reason.len() > MAX_REVIEW_REASON_BYTES {
        return Err(ValidationError::TooLong("review_reason"));
    }
    Ok(reason)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ValidationError {
    Empty(&'static str),
    TooLong(&'static str),
    ZeroTimestamp,
}

impl ValidationError {
    pub fn message(&self) -> String {
        match self {
            ValidationError::Empty(field) => format!("{field} must not be empty"),
            ValidationError::TooLong(field) => format!("{field} is too long"),
            ValidationError::ZeroTimestamp => "captured_at_ns must be greater than zero".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_digest_is_deterministic_and_sensitive_to_every_evidence_field() {
        let first = observation_digest(
            "org-1",
            "loc-1",
            "farm-1",
            "rain gauge",
            42,
            true,
            Some("approved"),
        );
        assert_eq!(
            first,
            observation_digest(
                "org-1",
                "loc-1",
                "farm-1",
                "rain gauge",
                42,
                true,
                Some("approved"),
            )
        );
        for changed in [
            observation_digest(
                "org-1",
                "loc-1",
                "farm-1",
                "rain gauge",
                43,
                true,
                Some("approved"),
            ),
            observation_digest(
                "org-2",
                "loc-1",
                "farm-1",
                "rain gauge",
                42,
                true,
                Some("approved"),
            ),
            observation_digest(
                "org-1",
                "loc-1",
                "farm-1",
                "rain gauge",
                42,
                false,
                Some("approved"),
            ),
            observation_digest("org-1", "loc-1", "farm-1", "rain gauge", 42, true, None),
        ] {
            assert_ne!(first, changed);
        }
        assert_eq!(first.len(), 64);
    }

    #[test]
    fn input_validation_trims_and_bounds_source_and_summary() {
        let valid = NewObservation::validate(" rain gauge ", 42, true, Some(" approved "))
            .expect("valid input");
        assert_eq!(valid.source, "rain gauge");
        assert_eq!(valid.public_summary.as_deref(), Some("approved"));
        assert!(NewObservation::validate(" ", 42, true, None).is_err());
        assert!(NewObservation::validate("rain", 0, true, None).is_err());
        assert!(NewObservation::validate("rain", 42, true, Some(" ")).is_err());
    }

    #[test]
    fn review_reason_is_required_and_bounded() {
        assert_eq!(
            validate_review_reason(" looks good ").unwrap(),
            "looks good"
        );
        assert!(validate_review_reason(" ").is_err());
        assert!(validate_review_reason(&"x".repeat(MAX_REVIEW_REASON_BYTES + 1)).is_err());
    }

    #[test]
    fn encrypted_payload_inputs_are_scoped_and_domain_separated() {
        assert_eq!(
            observation_payload_key_input("org-1", "payload-1"),
            b"org-1/payload-1".to_vec()
        );
        assert_ne!(
            observation_payload_key_input("org-1", "payload-1"),
            observation_payload_key_input("org-2", "payload-1")
        );
        let digest = encrypted_observation_request_digest("evidence", "payload-1", "plain");
        assert_eq!(digest.len(), 64);
        assert_ne!(
            digest,
            encrypted_observation_request_digest("evidence", "payload-2", "plain")
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
