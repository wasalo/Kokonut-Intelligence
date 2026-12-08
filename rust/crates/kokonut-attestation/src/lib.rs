//! Deterministic EAS attestation payloads for verified Kokonut metrics.
//!
//! This crate is deliberately independent of ICP, RPC and key management. It
//! turns an eligible public metric claim into a canonical claim digest and the
//! exact ABI bytes for the closed metric schema. Canister authorization and
//! threshold signing are separate, later concerns.

mod error;
mod hex;

pub use hex::{decode_hex_bytes, encode_hex as encode_hex_bytes};
mod model;
mod schema;
mod transaction;

pub use error::AttestationError;
pub use model::{
    AttestationContext, ClaimDigest, EligibleMetricClaim, EvmAddress, MetricClaimInput, SchemaUid,
    CLAIM_DOMAIN, MAX_CLAIM_ID_BYTES, MAX_METRIC_KEY_BYTES, MAX_PUBLIC_SUMMARY_BYTES,
};
pub use schema::{
    eas_schema_uid, encode_metric_attestation, keccak256, metric_schema_uid,
    PreparedMetricAttestation, METRIC_SCHEMA_NAME, METRIC_SCHEMA_REVOCABLE, METRIC_SCHEMA_TEXT,
    METRIC_SCHEMA_VERSION,
};
pub use transaction::{
    signature_hex, Eip1559Transaction, EIP1559_TRANSACTION_TYPE, MAX_TRANSACTION_DATA_BYTES,
    MAX_TRANSACTION_FEE_WEI, MAX_TRANSACTION_GAS_LIMIT,
};
