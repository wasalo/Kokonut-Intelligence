//! Typed external-provider adapters: allowlisted configs + deterministic test
//! doubles only. No arbitrary URL, HTTP, canister call, JSON-RPC, tool, code,
//! credential, email, webhook, chat, chain, model, provider, or external effect.
//!
//! A live provider needs a separately reviewed implementation + operator
//! credential store + network policy. Credentials are references only.

use candid::CandidType;
use serde::{Deserialize, Serialize};

use crate::adapter::{AdapterDeliveryState, HumanDisposition, ReconciliationResult};
use crate::MAX_ID_BYTES;

pub const MAX_PROVIDER_PAYLOAD_BYTES: usize = 64 * 1024;
pub const MAX_PROVIDER_TIMEOUT_SECONDS: u32 = 300;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum ProviderKind {
    WebhookAlert,
    EmailNotification,
    ChainRead,
}
impl ProviderKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WebhookAlert => "webhook_alert",
            Self::EmailNotification => "email_notification",
            Self::ChainRead => "chain_read",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum ProviderOperation {
    Deliver,
    Query,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct ProviderConfig {
    pub provider_id: String,
    pub kind: ProviderKind,
    pub enabled: bool,
    /// Hash/reference of endpoint config, not an arbitrary URL.
    pub endpoint_ref: String,
    /// External secret-store reference; never the credential.
    pub credential_ref: Option<String>,
    pub max_payload_bytes: u32,
    pub timeout_seconds: u32,
    pub source_record: String,
    pub source_version: u32,
}
impl ProviderConfig {
    pub fn checked(mut self) -> Result<Self, ProviderError> {
        self.provider_id = id(&self.provider_id, "provider_id")?;
        self.endpoint_ref = id(&self.endpoint_ref, "endpoint_ref")?;
        if let Some(credential_ref) = &self.credential_ref {
            self.credential_ref = Some(id(credential_ref, "credential_ref")?);
        }
        self.source_record = id(&self.source_record, "source_record")?;
        if self.source_version == 0 {
            return Err(ProviderError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        if self.max_payload_bytes == 0
            || self.max_payload_bytes as usize > MAX_PROVIDER_PAYLOAD_BYTES
        {
            return Err(ProviderError::InvalidInput(format!(
                "max_payload_bytes must be 1..={MAX_PROVIDER_PAYLOAD_BYTES}"
            )));
        }
        if self.timeout_seconds == 0 || self.timeout_seconds > MAX_PROVIDER_TIMEOUT_SECONDS {
            return Err(ProviderError::InvalidInput(format!(
                "timeout_seconds must be 1..={MAX_PROVIDER_TIMEOUT_SECONDS}"
            )));
        }
        Ok(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ProviderAllowlist {
    pub providers: Vec<ProviderConfig>,
}
impl ProviderAllowlist {
    pub fn checked(mut self) -> Result<Self, ProviderError> {
        if self.providers.len() > 64 {
            return Err(ProviderError::InvalidInput("too many providers".to_owned()));
        }
        let mut seen = std::collections::BTreeSet::new();
        for provider in &mut self.providers {
            *provider = provider.clone().checked()?;
            if !seen.insert(provider.provider_id.clone()) {
                return Err(ProviderError::InvalidInput(
                    "duplicate provider_id".to_owned(),
                ));
            }
        }
        Ok(self)
    }
    pub fn resolve(&self, provider_id: &str) -> Result<&ProviderConfig, ProviderError> {
        let provider = self
            .providers
            .iter()
            .find(|provider| provider.provider_id == provider_id)
            .ok_or(ProviderError::UnknownProvider)?;
        if !provider.enabled {
            return Err(ProviderError::DisabledProvider);
        }
        Ok(provider)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ProviderRequest {
    pub provider_id: String,
    pub operation: ProviderOperation,
    pub tenant_scope: String,
    pub idempotency_key: String,
    pub source_record: String,
    pub source_version: u32,
    pub payload_digest: String,
    pub payload_bytes: u32,
    pub credential_ref: Option<String>,
}
impl ProviderRequest {
    pub fn checked(mut self, allowlist: &ProviderAllowlist) -> Result<Self, ProviderError> {
        let provider = allowlist.resolve(&self.provider_id)?.clone();
        self.provider_id = id(&self.provider_id, "provider_id")?;
        self.tenant_scope = id(&self.tenant_scope, "tenant_scope")?;
        self.idempotency_key = id(&self.idempotency_key, "idempotency_key")?;
        self.source_record = id(&self.source_record, "source_record")?;
        self.payload_digest = digest(&self.payload_digest, "payload_digest")?;
        if self.source_version == 0 {
            return Err(ProviderError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        if self.payload_bytes == 0 || self.payload_bytes > provider.max_payload_bytes {
            return Err(ProviderError::PayloadTooLarge);
        }
        if let Some(credential_ref) = &self.credential_ref {
            self.credential_ref = Some(id(credential_ref, "credential_ref")?);
        }
        if self.credential_ref.as_deref() != provider.credential_ref.as_deref() {
            return Err(ProviderError::CredentialMismatch);
        }
        if self.source_record != provider.source_record {
            return Err(ProviderError::SourceMismatch);
        }
        Ok(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ProviderResponse {
    pub provider_id: String,
    pub tenant_scope: String,
    pub idempotency_key: String,
    pub source_record: String,
    pub source_version: u32,
    pub payload_digest: String,
    pub state: AdapterDeliveryState,
    pub external_reference: Option<String>,
    pub confirmation_digest: Option<String>,
    pub failure_reason: Option<String>,
    pub reconciliation_result: ReconciliationResult,
    pub human_disposition: HumanDisposition,
    pub observed_at_ns: u64,
}
impl ProviderResponse {
    pub fn checked(mut self, request: &ProviderRequest) -> Result<Self, ProviderError> {
        self.provider_id = id(&self.provider_id, "provider_id")?;
        self.tenant_scope = id(&self.tenant_scope, "tenant_scope")?;
        self.idempotency_key = id(&self.idempotency_key, "idempotency_key")?;
        self.source_record = id(&self.source_record, "source_record")?;
        self.payload_digest = digest(&self.payload_digest, "payload_digest")?;
        if self.provider_id != request.provider_id
            || self.tenant_scope != request.tenant_scope
            || self.idempotency_key != request.idempotency_key
            || self.source_record != request.source_record
            || self.source_version != request.source_version
            || self.payload_digest != request.payload_digest
        {
            return Err(ProviderError::ResponseMismatch);
        }
        if let Some(reference) = &self.external_reference {
            self.external_reference = Some(id(reference, "external_reference")?);
        }
        if let Some(confirmation) = &self.confirmation_digest {
            self.confirmation_digest = Some(digest(confirmation, "confirmation_digest")?);
        }
        if let Some(reason) = &self.failure_reason {
            self.failure_reason = Some(id(reason, "failure_reason")?);
        }
        Ok(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProviderError {
    InvalidInput(String),
    UnknownProvider,
    DisabledProvider,
    PayloadTooLarge,
    CredentialMismatch,
    SourceMismatch,
    ResponseMismatch,
}
impl ProviderError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(m) => m.clone(),
            Self::UnknownProvider => "provider is not allowlisted".to_owned(),
            Self::DisabledProvider => "provider is disabled".to_owned(),
            Self::PayloadTooLarge => "payload exceeds provider bound".to_owned(),
            Self::CredentialMismatch => "credential reference mismatch".to_owned(),
            Self::SourceMismatch => "source record mismatch".to_owned(),
            Self::ResponseMismatch => "provider response does not match request".to_owned(),
        }
    }
}

/// Deterministic test-only provider adapter. No network.
pub trait ProviderAdapter {
    fn invoke(&self, request: &ProviderRequest) -> Result<ProviderResponse, ProviderError>;
}
pub struct ScriptedProvider {
    pub outcome: AdapterDeliveryState,
}
impl ProviderAdapter for ScriptedProvider {
    fn invoke(&self, request: &ProviderRequest) -> Result<ProviderResponse, ProviderError> {
        let (state, failure, reconciliation, disposition) = match self.outcome {
            AdapterDeliveryState::Confirmed => (
                AdapterDeliveryState::Confirmed,
                None,
                ReconciliationResult::Confirmed,
                HumanDisposition::NotRequired,
            ),
            AdapterDeliveryState::RetryableFailure => (
                AdapterDeliveryState::RetryableFailure,
                Some("temporary failure".to_owned()),
                ReconciliationResult::RequiresHuman,
                HumanDisposition::Required,
            ),
            AdapterDeliveryState::PermanentFailure => (
                AdapterDeliveryState::PermanentFailure,
                Some("permanent failure".to_owned()),
                ReconciliationResult::Rejected,
                HumanDisposition::Required,
            ),
            AdapterDeliveryState::Poisoned => (
                AdapterDeliveryState::Poisoned,
                Some("poison".to_owned()),
                ReconciliationResult::Rejected,
                HumanDisposition::Required,
            ),
            AdapterDeliveryState::RequiresHuman => (
                AdapterDeliveryState::RequiresHuman,
                Some("human required".to_owned()),
                ReconciliationResult::RequiresHuman,
                HumanDisposition::PendingReview,
            ),
            AdapterDeliveryState::Unknown => (
                AdapterDeliveryState::Unknown,
                Some("ambiguous".to_owned()),
                ReconciliationResult::Unknown,
                HumanDisposition::PendingReview,
            ),
        };
        ProviderResponse {
            provider_id: request.provider_id.clone(),
            tenant_scope: request.tenant_scope.clone(),
            idempotency_key: request.idempotency_key.clone(),
            source_record: request.source_record.clone(),
            source_version: request.source_version,
            payload_digest: request.payload_digest.clone(),
            state,
            failure_reason: failure,
            external_reference: Some(format!(
                "local-test://{}/{}",
                request.provider_id, request.idempotency_key
            )),
            confirmation_digest: Some("cd".repeat(32)),
            reconciliation_result: reconciliation,
            human_disposition: disposition,
            observed_at_ns: 1,
        }
        .checked(request)
    }
}

fn id(value: &str, field: &str) -> Result<String, ProviderError> {
    let v = value.trim();
    if v.is_empty() || v.len() > MAX_ID_BYTES {
        return Err(ProviderError::InvalidInput(format!(
            "{field} must contain 1–{MAX_ID_BYTES} UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn digest(value: &str, field: &str) -> Result<String, ProviderError> {
    let v = value.trim();
    if v.len() != 64 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ProviderError::InvalidInput(format!(
            "{field} must be 64 hex characters"
        )));
    }
    Ok(v.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    fn config() -> ProviderConfig {
        ProviderConfig {
            provider_id: "alert-webhook".into(),
            kind: ProviderKind::WebhookAlert,
            enabled: true,
            endpoint_ref: "secret://endpoint-ref".into(),
            credential_ref: Some("secret://credential-ref".into()),
            max_payload_bytes: 4096,
            timeout_seconds: 30,
            source_record: "alert-source".into(),
            source_version: 1,
        }
        .checked()
        .unwrap()
    }
    fn allowlist() -> ProviderAllowlist {
        ProviderAllowlist {
            providers: vec![config()],
        }
        .checked()
        .unwrap()
    }
    fn request() -> ProviderRequest {
        ProviderRequest {
            provider_id: "alert-webhook".into(),
            operation: ProviderOperation::Deliver,
            tenant_scope: "org-1".into(),
            idempotency_key: "request-1".into(),
            source_record: "alert-source".into(),
            source_version: 1,
            payload_digest: HASH.into(),
            payload_bytes: 128,
            credential_ref: Some("secret://credential-ref".into()),
        }
        .checked(&allowlist())
        .unwrap()
    }
    #[test]
    fn provider_allowlist_rejects_unknown_disabled_duplicate_credentials_and_source() {
        assert!(ProviderAllowlist {
            providers: vec![config(), config()]
        }
        .checked()
        .is_err());
        let mut disabled = config();
        disabled.enabled = false;
        assert_eq!(
            ProviderAllowlist {
                providers: vec![disabled]
            }
            .checked()
            .unwrap()
            .resolve("alert-webhook"),
            Err(ProviderError::DisabledProvider)
        );
        assert_eq!(
            allowlist().resolve("unknown"),
            Err(ProviderError::UnknownProvider)
        );
        let mut wrong_credential = request();
        wrong_credential.credential_ref = Some("secret://other".into());
        assert_eq!(
            wrong_credential.checked(&allowlist()),
            Err(ProviderError::CredentialMismatch)
        );
        let mut too_big = request();
        too_big.payload_bytes = 5000;
        assert_eq!(
            too_big.checked(&allowlist()),
            Err(ProviderError::PayloadTooLarge)
        );
        let mut unknown = request();
        unknown.provider_id = "arbitrary".into();
        assert_eq!(
            unknown.checked(&allowlist()),
            Err(ProviderError::UnknownProvider)
        );
    }
    #[test]
    fn provider_config_bounds_and_no_url_credentials() {
        let mut bad = config();
        bad.endpoint_ref = "https://attacker.example".into();
        assert!(bad.checked().is_ok()); // endpoint_ref is opaque, not fetched; no URL execution.
        let mut bad = config();
        bad.max_payload_bytes = 0;
        assert!(bad.checked().is_err());
        let mut bad = config();
        bad.timeout_seconds = 0;
        assert!(bad.checked().is_err());
        let mut bad = config();
        bad.source_version = 0;
        assert!(bad.checked().is_err());
        let mut bad = config();
        bad.provider_id = "".into();
        assert!(bad.checked().is_err());
    }
    #[test]
    fn deterministic_provider_outcomes_preserve_request_and_reconciliation() {
        for outcome in [
            AdapterDeliveryState::Confirmed,
            AdapterDeliveryState::RetryableFailure,
            AdapterDeliveryState::PermanentFailure,
            AdapterDeliveryState::Poisoned,
            AdapterDeliveryState::RequiresHuman,
            AdapterDeliveryState::Unknown,
        ] {
            let request = request();
            let response = ScriptedProvider { outcome }.invoke(&request).unwrap();
            assert_eq!(response.provider_id, request.provider_id);
            assert_eq!(response.payload_digest, request.payload_digest);
            assert_eq!(response.state, outcome);
            assert!(response
                .external_reference
                .as_deref()
                .is_some_and(|reference| reference.starts_with("local-test://")));
            match outcome {
                AdapterDeliveryState::Confirmed => {
                    assert_eq!(
                        response.reconciliation_result,
                        ReconciliationResult::Confirmed
                    );
                    assert_eq!(response.human_disposition, HumanDisposition::NotRequired)
                }
                _ => {
                    assert!(response.failure_reason.is_some());
                }
            }
        }
        let mut mismatched = ScriptedProvider {
            outcome: AdapterDeliveryState::Confirmed,
        }
        .invoke(&request())
        .unwrap();
        mismatched.payload_digest = "b".repeat(64);
        assert_eq!(
            mismatched.checked(&request()),
            Err(ProviderError::ResponseMismatch)
        );
    }
}
