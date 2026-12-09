//! Deterministic workflow adapters.
//!
//! Closed typed payloads + bounded responses for notification and
//! external-action intents. Adapters expose only required typed operations;
//! never arbitrary HTTP, canister calls, JSON-RPC, providers, tools, URLs,
//! code or credentials. No live provider in this phase. Every response
//! records source + version, exact requested action + payload digest,
//! external reference (when one exists), delivery/confirmation/failure,
//! reconciliation result + human disposition.

use serde::{Deserialize, Serialize};

use crate::{
    checked_non_empty_bounded, OutboxEvent, WorkflowError, MAX_ID_BYTES, MAX_REASON_BYTES,
};

/// Maximum length for bounded external references, confirmation digests and
/// human-disposition notes.
pub const MAX_ADAPTER_REFERENCE_BYTES: usize = MAX_ID_BYTES * 4;
pub const MAX_ADAPTER_DIGEST_BYTES: usize = MAX_ID_BYTES;

/// Closed adapter kinds. First integration is `GovernanceNotification`;
/// `GovernanceExternalAction` is a deterministic local test double.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum AdapterKind {
    GovernanceNotification,
    GovernanceExternalAction,
}

impl AdapterKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::GovernanceNotification => "governance_notification",
            Self::GovernanceExternalAction => "governance_external_action",
        }
    }
}

/// Closed delivery + confirmation + failure states.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum AdapterDeliveryState {
    Confirmed,
    RetryableFailure,
    PermanentFailure,
    Poisoned,
    RequiresHuman,
    /// External outcome ambiguous; canister `mark_requires_human`; never
    /// auto-retry; human reconciliation.
    Unknown,
}

impl AdapterDeliveryState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Confirmed => "confirmed",
            Self::RetryableFailure => "retryable_failure",
            Self::PermanentFailure => "permanent_failure",
            Self::Poisoned => "poisoned",
            Self::RequiresHuman => "requires_human",
            Self::Unknown => "unknown",
        }
    }
}

/// Reconciliation result. External effects are reconciled, not assumed
/// successful; ambiguous or irreversible outcomes require human disposition.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum ReconciliationResult {
    NotRequired,
    Confirmed,
    NotFound,
    Conflict,
    Unknown,
    RequiresHuman,
    Rejected,
}

impl ReconciliationResult {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotRequired => "not_required",
            Self::Confirmed => "confirmed",
            Self::NotFound => "not_found",
            Self::Conflict => "conflict",
            Self::Unknown => "unknown",
            Self::RequiresHuman => "requires_human",
            Self::Rejected => "rejected",
        }
    }
}

/// Human disposition. Supervised-agent / human review separation; no agent
/// can widen or self-approve; this phase records disposition only.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum HumanDisposition {
    NotRequired,
    PendingReview,
    Required,
    ApprovedReplay,
    Rejected,
    Discarded,
    HumanIntervention,
}

impl HumanDisposition {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotRequired => "not_required",
            Self::PendingReview => "pending_review",
            Self::Required => "required",
            Self::ApprovedReplay => "approved_replay",
            Self::Rejected => "rejected",
            Self::Discarded => "discarded",
            Self::HumanIntervention => "human_intervention",
        }
    }
}

/// Typed payload for the governance notification intent written with an
/// approved decision. Bounded; no free-form metadata JSON.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct GovernanceNotificationPayload {
    pub proposal_key: String,
    /// Closed kind label, e.g. `approved`; caller cannot nominate arbitrary
    /// external actions.
    pub notification_kind: String,
    /// Bounded human reason, not used as authority.
    pub reason: Option<String>,
}

/// Typed payload for a deterministic external-action intent. No arbitrary
/// HTTP/canister call; `target` + `requested_action` are bounded closed
/// references, not executable input. A live provider would require a separate
/// reviewed adapter; this one is a local test double.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct GovernanceExternalActionPayload {
    pub proposal_key: String,
    pub requested_action: String,
    pub target: String,
    pub payload_digest: String,
}

/// Closed payload enum.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum WorkflowAdapterPayload {
    GovernanceNotification(GovernanceNotificationPayload),
    GovernanceExternalAction(GovernanceExternalActionPayload),
}

/// What an adapter is asked to do. Source + version, exact requested action,
/// payload digest, event/idempotency identity, tenant, typed payload.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct AdapterRequest {
    pub adapter_kind: AdapterKind,
    pub event_id: String,
    pub tenant_scope: String,
    pub idempotency_key: String,
    pub schema_version: u16,
    /// Source record + version inside `originating_workflow`/event.
    pub source_record: String,
    pub source_version: u32,
    /// Exact requested action; bounded; not caller-nominated provider input.
    pub requested_action: String,
    pub payload_digest: String,
    pub payload: WorkflowAdapterPayload,
}

impl AdapterRequest {
    pub fn checked(mut self) -> Result<Self, WorkflowError> {
        self.event_id = checked_non_empty_bounded(&self.event_id, "event_id", MAX_ID_BYTES)?;
        self.tenant_scope =
            checked_non_empty_bounded(&self.tenant_scope, "tenant_scope", MAX_ID_BYTES)?;
        self.idempotency_key =
            checked_non_empty_bounded(&self.idempotency_key, "idempotency_key", MAX_ID_BYTES)?;
        self.source_record =
            checked_non_empty_bounded(&self.source_record, "source_record", MAX_ID_BYTES)?;
        self.requested_action =
            checked_non_empty_bounded(&self.requested_action, "requested_action", MAX_ID_BYTES)?;
        self.payload_digest = checked_non_empty_bounded(
            &self.payload_digest,
            "payload_digest",
            MAX_ADAPTER_DIGEST_BYTES,
        )?;
        if self.schema_version == 0 || self.source_version == 0 {
            return Err(WorkflowError::InvalidInput(
                "schema_version + source_version must be at least 1".to_owned(),
            ));
        }
        match &mut self.payload {
            WorkflowAdapterPayload::GovernanceNotification(payload) => {
                payload.proposal_key =
                    checked_non_empty_bounded(&payload.proposal_key, "proposal_key", MAX_ID_BYTES)?;
                payload.notification_kind = checked_non_empty_bounded(
                    &payload.notification_kind,
                    "notification_kind",
                    MAX_ID_BYTES,
                )?;
                if let Some(reason) = &mut payload.reason {
                    if reason.len() > MAX_REASON_BYTES {
                        return Err(WorkflowError::InvalidInput("reason is too long".to_owned()));
                    }
                }
            }
            WorkflowAdapterPayload::GovernanceExternalAction(payload) => {
                payload.proposal_key =
                    checked_non_empty_bounded(&payload.proposal_key, "proposal_key", MAX_ID_BYTES)?;
                payload.requested_action = checked_non_empty_bounded(
                    &payload.requested_action,
                    "requested_action",
                    MAX_ID_BYTES,
                )?;
                payload.target =
                    checked_non_empty_bounded(&payload.target, "target", MAX_ID_BYTES)?;
                payload.payload_digest = checked_non_empty_bounded(
                    &payload.payload_digest,
                    "payload_digest",
                    MAX_ADAPTER_DIGEST_BYTES,
                )?;
            }
        }
        Ok(self)
    }
}

/// Durable adapter record attached to a response/attempt. Bounded.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct AdapterRecord {
    pub adapter_kind: AdapterKind,
    pub event_id: String,
    pub tenant_scope: String,
    pub idempotency_key: String,
    pub schema_version: u16,
    pub source_record: String,
    pub source_version: u32,
    pub requested_action: String,
    pub payload_digest: String,
    /// Present when an external reference exists; local test double returns a
    /// `local-test://...` reference, not a live external effect.
    pub external_reference: Option<String>,
    /// Confirmation digest returned by the adapter, when one exists.
    pub confirmation_digest: Option<String>,
    pub delivery_state: AdapterDeliveryState,
    /// Bounded failure reason, when failed/poisoned/requires-human.
    pub failure_reason: Option<String>,
    pub reconciliation_result: ReconciliationResult,
    pub human_disposition: HumanDisposition,
}

/// Adapter response; `record`; no arbitrary output.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct AdapterResponse {
    pub record: AdapterRecord,
}

/// Closed scripted outcomes for deterministic local test doubles. No live
/// provider; tests cover delivery, retry, permanent failure, poison,
/// reconciliation + human disposition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScriptedOutcome {
    Confirm,
    RetryableFailure,
    PermanentFailure,
    Poisoned,
    RequiresHuman,
    UnknownAmbiguous,
    ReconciliationConflict,
}

fn checked_response_field(
    value: Option<String>,
    field: &str,
    max: usize,
) -> Result<Option<String>, WorkflowError> {
    match value {
        Some(value) => Ok(Some(checked_non_empty_bounded(&value, field, max)?)),
        None => Ok(None),
    }
}

fn bounded_truncate(value: &str, max: usize) -> String {
    if value.len() <= max {
        value.to_owned()
    } else {
        let mut end = max;
        while end > 0 && !value.is_char_boundary(end) {
            end -= 1;
        }
        value[..end].to_owned()
    }
}

/// Deterministic local test double. `Confirm` produces a local reference +
/// confirmation digest + confirmed reconciliation; no email/webhook/chat/
/// HTTP/chain call; external reference uses `local-test://`, clearly not a
/// live external effect. Source + version + action + digest preserved.
pub fn dispatch_deterministic_governance_notification(
    request: &AdapterRequest,
) -> Result<AdapterResponse, WorkflowError> {
    dispatch_scripted(request, ScriptedOutcome::Confirm)
}

/// Scripted deterministic adapter covering delivery + failure + reconciliation
/// + human-disposition paths. Bounded output.
pub fn dispatch_scripted(
    request: &AdapterRequest,
    outcome: ScriptedOutcome,
) -> Result<AdapterResponse, WorkflowError> {
    let request = request.clone().checked()?;
    let base_record = AdapterRecord {
        adapter_kind: request.adapter_kind,
        event_id: request.event_id.clone(),
        tenant_scope: request.tenant_scope.clone(),
        idempotency_key: request.idempotency_key.clone(),
        schema_version: request.schema_version,
        source_record: request.source_record.clone(),
        source_version: request.source_version,
        requested_action: request.requested_action.clone(),
        payload_digest: request.payload_digest.clone(),
        external_reference: None,
        confirmation_digest: None,
        delivery_state: AdapterDeliveryState::Confirmed,
        failure_reason: None,
        reconciliation_result: ReconciliationResult::NotRequired,
        human_disposition: HumanDisposition::NotRequired,
    };

    let record = match outcome {
        ScriptedOutcome::Confirm => {
            let external_reference = format!(
                "local-test://{}/{}",
                request.adapter_kind.as_str(),
                request.event_id
            );
            let confirmation_digest = format!(
                "local-confirmation:{}:{}",
                request.event_id, request.payload_digest
            );
            AdapterRecord {
                external_reference: checked_response_field(
                    Some(bounded_truncate(
                        &external_reference,
                        MAX_ADAPTER_REFERENCE_BYTES,
                    )),
                    "external_reference",
                    MAX_ADAPTER_REFERENCE_BYTES,
                )?,
                confirmation_digest: checked_response_field(
                    Some(bounded_truncate(
                        &confirmation_digest,
                        MAX_ADAPTER_DIGEST_BYTES,
                    )),
                    "confirmation_digest",
                    MAX_ADAPTER_DIGEST_BYTES,
                )?,
                delivery_state: AdapterDeliveryState::Confirmed,
                reconciliation_result: ReconciliationResult::Confirmed,
                human_disposition: HumanDisposition::NotRequired,
                ..base_record
            }
        }
        ScriptedOutcome::RetryableFailure => AdapterRecord {
            delivery_state: AdapterDeliveryState::RetryableFailure,
            failure_reason: Some(bounded_truncate(
                "transient local test-double failure",
                MAX_REASON_BYTES,
            )),
            reconciliation_result: ReconciliationResult::NotFound,
            human_disposition: HumanDisposition::PendingReview,
            ..base_record
        },
        ScriptedOutcome::PermanentFailure => AdapterRecord {
            delivery_state: AdapterDeliveryState::PermanentFailure,
            failure_reason: Some(bounded_truncate(
                "permanent local test-double failure",
                MAX_REASON_BYTES,
            )),
            reconciliation_result: ReconciliationResult::Rejected,
            human_disposition: HumanDisposition::Required,
            ..base_record
        },
        ScriptedOutcome::Poisoned => AdapterRecord {
            delivery_state: AdapterDeliveryState::Poisoned,
            failure_reason: Some(bounded_truncate(
                "poison payload isolated",
                MAX_REASON_BYTES,
            )),
            reconciliation_result: ReconciliationResult::Rejected,
            human_disposition: HumanDisposition::Required,
            ..base_record
        },
        ScriptedOutcome::RequiresHuman => AdapterRecord {
            delivery_state: AdapterDeliveryState::RequiresHuman,
            failure_reason: Some(bounded_truncate(
                "requires human intervention",
                MAX_REASON_BYTES,
            )),
            reconciliation_result: ReconciliationResult::RequiresHuman,
            human_disposition: HumanDisposition::HumanIntervention,
            ..base_record
        },
        ScriptedOutcome::UnknownAmbiguous => AdapterRecord {
            delivery_state: AdapterDeliveryState::Unknown,
            failure_reason: Some(bounded_truncate(
                "ambiguous outcome; reconcile",
                MAX_REASON_BYTES,
            )),
            reconciliation_result: ReconciliationResult::Unknown,
            human_disposition: HumanDisposition::Required,
            ..base_record
        },
        ScriptedOutcome::ReconciliationConflict => AdapterRecord {
            // External effect possibly happened but doesn't match; canister
            // cannot assume; human must reconcile; no auto retry.
            delivery_state: AdapterDeliveryState::Unknown,
            external_reference: checked_response_field(
                Some(bounded_truncate(
                    &format!(
                        "local-test://{}/{}",
                        request.adapter_kind.as_str(),
                        request.event_id
                    ),
                    MAX_ADAPTER_REFERENCE_BYTES,
                )),
                "external_reference",
                MAX_ADAPTER_REFERENCE_BYTES,
            )?,
            failure_reason: Some(bounded_truncate(
                "reconciliation conflict",
                MAX_REASON_BYTES,
            )),
            reconciliation_result: ReconciliationResult::Conflict,
            human_disposition: HumanDisposition::HumanIntervention,
            ..base_record
        },
    };

    Ok(AdapterResponse { record })
}

/// Build a checked `AdapterRequest` from an `OutboxEvent` + typed payload.
pub fn request_from_outbox(
    event: &OutboxEvent,
    adapter_kind: AdapterKind,
    requested_action: impl Into<String>,
    payload: WorkflowAdapterPayload,
    source_record: Option<String>,
    source_version: Option<u32>,
) -> Result<AdapterRequest, WorkflowError> {
    AdapterRequest {
        adapter_kind,
        event_id: event.event_id.clone(),
        tenant_scope: event.tenant_scope.clone(),
        idempotency_key: event.idempotency_key.clone(),
        schema_version: event.schema_version,
        source_record: source_record
            .or_else(|| event.originating_workflow.clone())
            .unwrap_or_else(|| "workflow".to_owned()),
        source_version: source_version.unwrap_or(u32::from(event.schema_version)),
        requested_action: requested_action.into(),
        payload_digest: event.payload_digest.clone(),
        payload,
    }
    .checked()
}

/// Closed convenience for the PR9 approved-proposal notification intent.
pub fn governance_notification_request_from_outbox(
    event: &OutboxEvent,
    proposal_key: impl Into<String>,
    notification_kind: impl Into<String>,
    reason: Option<String>,
) -> Result<AdapterRequest, WorkflowError> {
    let proposal_key = proposal_key.into();
    let notification_kind = notification_kind.into();
    request_from_outbox(
        event,
        AdapterKind::GovernanceNotification,
        notification_kind.clone(),
        WorkflowAdapterPayload::GovernanceNotification(GovernanceNotificationPayload {
            proposal_key,
            notification_kind,
            reason,
        }),
        Some("governance_proposal".to_owned()),
        Some(1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RetryPolicy;

    const NOW: u64 = 1_700_000_000_000_000_000;

    fn event() -> OutboxEvent {
        OutboxEvent::new(
            "event-0001",
            "org-1",
            "idem-0001",
            1,
            "sha256-payload-digest",
            Some("governance_proposal:proposal-1".to_owned()),
            RetryPolicy::new(3, 1_000_000_000, 60_000_000_000).unwrap(),
            NOW,
            NOW,
        )
        .unwrap()
    }

    fn request(outcome_check: bool) -> AdapterRequest {
        let _ = outcome_check;
        governance_notification_request_from_outbox(
            &event(),
            "proposal-1",
            "approved",
            Some("approved reason".to_owned()),
        )
        .unwrap()
    }

    #[test]
    fn confirmed_delivery_records_all_required_adapter_fields_and_is_local_test_double() {
        let response = dispatch_deterministic_governance_notification(&request(true)).unwrap();
        let record = response.record;
        assert_eq!(record.adapter_kind, AdapterKind::GovernanceNotification);
        assert_eq!(record.event_id, "event-0001");
        assert_eq!(record.tenant_scope, "org-1");
        assert_eq!(record.idempotency_key, "idem-0001");
        assert_eq!(record.schema_version, 1);
        assert_eq!(record.source_record, "governance_proposal");
        assert_eq!(record.source_version, 1);
        assert_eq!(record.requested_action, "approved");
        assert_eq!(record.payload_digest, "sha256-payload-digest");
        let external_reference = record.external_reference.as_deref().unwrap();
        assert!(external_reference.starts_with("local-test://"));
        assert!(!external_reference.starts_with("http://"));
        assert!(!external_reference.starts_with("https://"));
        assert!(record
            .confirmation_digest
            .as_deref()
            .unwrap()
            .contains("event-0001"));
        assert_eq!(record.delivery_state, AdapterDeliveryState::Confirmed);
        assert_eq!(record.failure_reason, None);
        assert_eq!(
            record.reconciliation_result,
            ReconciliationResult::Confirmed
        );
        assert_eq!(record.human_disposition, HumanDisposition::NotRequired);
    }

    #[test]
    fn scripted_retryable_permanent_poison_requires_human_and_ambiguous_paths() {
        let req = request(false);
        let retryable = dispatch_scripted(&req, ScriptedOutcome::RetryableFailure)
            .unwrap()
            .record;
        assert_eq!(
            retryable.delivery_state,
            AdapterDeliveryState::RetryableFailure
        );
        assert!(retryable.failure_reason.is_some());
        assert_eq!(
            retryable.reconciliation_result,
            ReconciliationResult::NotFound
        );
        assert_eq!(retryable.human_disposition, HumanDisposition::PendingReview);
        assert!(retryable.external_reference.is_none());

        let permanent = dispatch_scripted(&req, ScriptedOutcome::PermanentFailure)
            .unwrap()
            .record;
        assert_eq!(
            permanent.delivery_state,
            AdapterDeliveryState::PermanentFailure
        );
        assert_eq!(
            permanent.reconciliation_result,
            ReconciliationResult::Rejected
        );
        assert_eq!(permanent.human_disposition, HumanDisposition::Required);

        let poisoned = dispatch_scripted(&req, ScriptedOutcome::Poisoned)
            .unwrap()
            .record;
        assert_eq!(poisoned.delivery_state, AdapterDeliveryState::Poisoned);
        assert!(poisoned
            .failure_reason
            .as_deref()
            .unwrap()
            .contains("poison"));
        assert_eq!(poisoned.human_disposition, HumanDisposition::Required);

        let requires_human = dispatch_scripted(&req, ScriptedOutcome::RequiresHuman)
            .unwrap()
            .record;
        assert_eq!(
            requires_human.delivery_state,
            AdapterDeliveryState::RequiresHuman
        );
        assert_eq!(
            requires_human.reconciliation_result,
            ReconciliationResult::RequiresHuman
        );
        assert_eq!(
            requires_human.human_disposition,
            HumanDisposition::HumanIntervention
        );

        let unknown = dispatch_scripted(&req, ScriptedOutcome::UnknownAmbiguous)
            .unwrap()
            .record;
        assert_eq!(unknown.delivery_state, AdapterDeliveryState::Unknown);
        assert_eq!(unknown.reconciliation_result, ReconciliationResult::Unknown);
        assert_eq!(unknown.human_disposition, HumanDisposition::Required);

        let conflict = dispatch_scripted(&req, ScriptedOutcome::ReconciliationConflict)
            .unwrap()
            .record;
        assert_eq!(conflict.delivery_state, AdapterDeliveryState::Unknown);
        assert_eq!(
            conflict.reconciliation_result,
            ReconciliationResult::Conflict
        );
        assert!(conflict.external_reference.is_some());
        assert_eq!(
            conflict.human_disposition,
            HumanDisposition::HumanIntervention
        );
    }

    #[test]
    fn request_validation_rejects_empty_unbounded_and_zero_version() {
        let mut req = request(false);
        req.event_id = String::new();
        assert!(req.clone().checked().is_err());
        let mut req = request(false);
        req.source_record = "x".repeat(MAX_ID_BYTES + 1);
        assert!(req.clone().checked().is_err());
        let mut req = request(false);
        req.source_version = 0;
        assert!(req.clone().checked().is_err());
        let mut req = request(false);
        req.schema_version = 0;
        assert!(req.clone().checked().is_err());
        let mut req = request(false);
        req.requested_action = String::new();
        assert!(req.clone().checked().is_err());
        let mut req = request(false);
        req.payload_digest = String::new();
        assert!(req.clone().checked().is_err());
    }

    #[test]
    fn external_action_payload_is_typed_bounded_not_arbitrary_proxy() {
        let payload =
            WorkflowAdapterPayload::GovernanceExternalAction(GovernanceExternalActionPayload {
                proposal_key: "proposal-1".to_owned(),
                requested_action: "record_local_note".to_owned(),
                target: "local-test-target".to_owned(),
                payload_digest: "digest".to_owned(),
            });
        let request = request_from_outbox(
            &event(),
            AdapterKind::GovernanceExternalAction,
            "record_local_note",
            payload,
            None,
            None,
        )
        .unwrap();
        assert_eq!(request.adapter_kind, AdapterKind::GovernanceExternalAction);
        // `source_record` falls back to `originating_workflow`; `source_version`
        // to `schema_version`. No URL/HTTP/JSON-RPC fields.
        assert_eq!(request.source_record, "governance_proposal:proposal-1");
        assert_eq!(request.source_version, 1);
    }

    #[test]
    fn bounded_truncate_never_splits_a_utf8_boundary() {
        let value = "é".repeat(100); // 2-byte chars
        let truncated = bounded_truncate(&value, 5);
        assert!(truncated.len() <= 5);
        assert!(truncated.chars().all(|c| c == 'é'));
    }
}
