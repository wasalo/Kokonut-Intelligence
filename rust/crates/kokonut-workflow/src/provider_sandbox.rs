//! Provider sandbox adapter: typed request descriptors, deterministic transport
//! double, response verification, retry/human decisions. No network, no live
//! provider, no arbitrary URL/headers/credentials, no secrets.

use candid::CandidType;
use serde::{Deserialize, Serialize};

use crate::adapter::{AdapterDeliveryState, HumanDisposition, ReconciliationResult};
use crate::provider::{ProviderError, ProviderRequest, ProviderResponse};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum HttpMethod {
    Get,
    Post,
}
impl HttpMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ProviderRequestSpec {
    pub method: HttpMethod,
    pub path: String,
    pub header_names: Vec<String>,
    pub body_digest: String,
}
impl ProviderRequestSpec {
    pub fn checked(mut self) -> Result<Self, ProviderError> {
        self.path = id(&self.path, "path")?;
        if !self.path.starts_with('/')
            || self.path.contains("://")
            || self.path.contains("..")
            || self.path.contains('?')
            || self.path.contains('#')
        {
            return Err(ProviderError::InvalidInput(
                "path must be a relative allowlisted API path without query/fragment/traversal"
                    .to_owned(),
            ));
        }
        if self.header_names.len() > 32 {
            return Err(ProviderError::InvalidInput("too many headers".to_owned()));
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut headers = Vec::new();
        for name in self.header_names {
            let name = id(&name, "header_name")?;
            if !seen.insert(name.clone()) {
                return Err(ProviderError::InvalidInput("duplicate header".to_owned()));
            }
            headers.push(name);
        }
        self.header_names = headers;
        self.body_digest = digest(&self.body_digest, "body_digest")?;
        Ok(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct SandboxResponse {
    pub http_status: u16,
    pub body_digest: String,
    pub provider_response: ProviderResponse,
}
impl SandboxResponse {
    pub fn verify(
        &self,
        request: &ProviderRequest,
        spec: &ProviderRequestSpec,
    ) -> Result<(), ProviderError> {
        if self.http_status < 100 || self.http_status > 599 {
            return Err(ProviderError::InvalidInput(
                "http_status out of range".to_owned(),
            ));
        }
        let body_digest = digest(&self.body_digest, "body_digest")?;
        if body_digest != spec.body_digest {
            return Err(ProviderError::ResponseMismatch);
        }
        self.provider_response.clone().checked(request)?;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum ProviderRetryDecision {
    Retry,
    NoRetry,
    Human,
}
impl ProviderRetryDecision {
    pub fn for_state(state: AdapterDeliveryState) -> Self {
        match state {
            AdapterDeliveryState::Confirmed => Self::NoRetry,
            AdapterDeliveryState::RetryableFailure => Self::Retry,
            _ => Self::Human,
        }
    }
}

pub trait SandboxProviderTransport {
    fn execute(
        &self,
        request: &ProviderRequest,
        spec: &ProviderRequestSpec,
    ) -> Result<SandboxResponse, ProviderError>;
}

pub struct DeterministicSandbox {
    pub outcome: AdapterDeliveryState,
}
impl SandboxProviderTransport for DeterministicSandbox {
    fn execute(
        &self,
        request: &ProviderRequest,
        spec: &ProviderRequestSpec,
    ) -> Result<SandboxResponse, ProviderError> {
        let spec = spec.clone().checked()?;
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
        let provider_response = ProviderResponse {
            provider_id: request.provider_id.clone(),
            tenant_scope: request.tenant_scope.clone(),
            idempotency_key: request.idempotency_key.clone(),
            source_record: request.source_record.clone(),
            source_version: request.source_version,
            payload_digest: request.payload_digest.clone(),
            state,
            failure_reason: failure,
            external_reference: Some(format!(
                "sandbox://{}/{}",
                request.provider_id, request.idempotency_key
            )),
            confirmation_digest: Some("cd".repeat(32)),
            reconciliation_result: reconciliation,
            human_disposition: disposition,
            observed_at_ns: 1,
        }
        .checked(request)?;
        Ok(SandboxResponse {
            http_status: if state == AdapterDeliveryState::Confirmed {
                200
            } else {
                500
            },
            body_digest: spec.body_digest.clone(),
            provider_response,
        })
    }
}

fn id(value: &str, field: &str) -> Result<String, ProviderError> {
    let v = value.trim();
    if v.is_empty() || v.len() > 120 {
        return Err(ProviderError::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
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
    use crate::provider::{ProviderAllowlist, ProviderConfig, ProviderKind, ProviderOperation};
    const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    fn spec() -> ProviderRequestSpec {
        ProviderRequestSpec {
            method: HttpMethod::Post,
            path: "/v1/alerts".into(),
            header_names: vec!["content-type".into(), "x-request-id".into()],
            body_digest: HASH.into(),
        }
        .checked()
        .unwrap()
    }
    fn config() -> ProviderConfig {
        ProviderConfig {
            provider_id: "provider-1".into(),
            kind: ProviderKind::WebhookAlert,
            enabled: true,
            endpoint_ref: "endpoint-ref".into(),
            credential_ref: Some("credential-ref".into()),
            max_payload_bytes: 4096,
            timeout_seconds: 30,
            source_record: "source".into(),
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
            provider_id: "provider-1".into(),
            operation: ProviderOperation::Deliver,
            tenant_scope: "org-1".into(),
            idempotency_key: "request-1".into(),
            source_record: "source".into(),
            source_version: 1,
            payload_digest: HASH.into(),
            payload_bytes: 128,
            credential_ref: Some("credential-ref".into()),
        }
        .checked(&allowlist())
        .unwrap()
    }
    #[test]
    fn request_specs_are_relative_bounded_and_no_arbitrary_url() {
        assert!(ProviderRequestSpec {
            path: "https://attacker.example".into(),
            ..spec()
        }
        .checked()
        .is_err());
        assert!(ProviderRequestSpec {
            path: "/../admin".into(),
            ..spec()
        }
        .checked()
        .is_err());
        assert!(ProviderRequestSpec {
            path: "/v1/alerts?x=1".into(),
            ..spec()
        }
        .checked()
        .is_err());
        assert!(ProviderRequestSpec {
            header_names: vec!["x".into(), "x".into()],
            ..spec()
        }
        .checked()
        .is_err());
        assert!(ProviderRequestSpec {
            body_digest: "bad".into(),
            ..spec()
        }
        .checked()
        .is_err());
        let spec = spec();
        assert_eq!(spec.method, HttpMethod::Post);
        assert_eq!(spec.path, "/v1/alerts");
        assert_eq!(spec.header_names.len(), 2);
    }
    #[test]
    fn sandbox_outcomes_verify_response_and_retry_decisions() {
        for outcome in [
            AdapterDeliveryState::Confirmed,
            AdapterDeliveryState::RetryableFailure,
            AdapterDeliveryState::PermanentFailure,
            AdapterDeliveryState::Poisoned,
            AdapterDeliveryState::RequiresHuman,
            AdapterDeliveryState::Unknown,
        ] {
            let request = request();
            let spec = spec();
            let response = DeterministicSandbox { outcome }
                .execute(&request, &spec)
                .unwrap();
            response.verify(&request, &spec).unwrap();
            assert_eq!(response.provider_response.state, outcome);
            assert!(response
                .provider_response
                .external_reference
                .as_deref()
                .is_some_and(|reference| reference.starts_with("sandbox://")));
            let decision = ProviderRetryDecision::for_state(outcome);
            match outcome {
                AdapterDeliveryState::Confirmed => {
                    assert_eq!(decision, ProviderRetryDecision::NoRetry)
                }
                AdapterDeliveryState::RetryableFailure => {
                    assert_eq!(decision, ProviderRetryDecision::Retry)
                }
                _ => assert_eq!(decision, ProviderRetryDecision::Human),
            }
        }
    }
}
