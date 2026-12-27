//! Pure workflow + outbox state machines.
//!
//! Closed, deterministic, replay-safe transitions with durable-attempt and
//! lease semantics. No canister timer, network, external provider, stable
//! memory or IO. Canister wiring (PR9/PR10) persists what these transitions
//! return; consumers stay idempotent on tenant-scoped event ID + idempotency
//! key. A crashed or replayed dispatcher cannot create a second business
//! effect on its own; external effects are reconciled, never assumed.

pub mod adapter;
pub mod provider;
pub mod provider_sandbox;

/// Maximum byte length for bounded identifiers, owners, keys, reasons and
/// payload digests. Collections themselves are bounded by callers; nothing
/// here is arbitrary-length.
pub const MAX_ID_BYTES: usize = 120;
pub const MAX_REASON_BYTES: usize = 4_096;

/// Stable workflow definition identifier.
pub type WorkflowDefinitionId = String;
/// Stable workflow run identifier.
pub type WorkflowRunId = String;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WorkflowError {
    InvalidInput(String),
    InvalidTransition {
        from: &'static str,
        to: &'static str,
    },
    Unauthorized,
    LeaseMismatch,
    LeaseHeld,
    LeaseExpired,
    NotDue,
    MaxAttemptsExceeded,
    Poisoned,
    DuplicateIdempotencyKey,
}

impl WorkflowError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(message) => message.clone(),
            Self::InvalidTransition { from, to } => {
                format!("workflow transition from {from} to {to} is not allowed")
            }
            Self::Unauthorized => {
                "the caller is not authorized for this workflow action".to_owned()
            }
            Self::LeaseMismatch => "the lease owner or token does not match".to_owned(),
            Self::LeaseHeld => "an unexpired lease is already held".to_owned(),
            Self::LeaseExpired => "the lease has expired".to_owned(),
            Self::NotDue => "the event is not yet due".to_owned(),
            Self::MaxAttemptsExceeded => "maximum attempts are exceeded".to_owned(),
            Self::Poisoned => "a poison event cannot be claimed".to_owned(),
            Self::DuplicateIdempotencyKey => {
                "a tenant-scoped event ID + idempotency key already exists".to_owned()
            }
        }
    }
}

impl std::fmt::Display for WorkflowError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message())
    }
}

impl std::error::Error for WorkflowError {}

fn checked_non_empty_bounded(
    value: &str,
    field: &str,
    max_bytes: usize,
) -> Result<String, WorkflowError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(WorkflowError::InvalidInput(format!(
            "{field} must not be empty"
        )));
    }
    if trimmed.len() > max_bytes {
        return Err(WorkflowError::InvalidInput(format!(
            "{field} must be at most {max_bytes} bytes"
        )));
    }
    Ok(trimmed.to_owned())
}

fn checked_bounded(
    value: &str,
    field: &str,
    max_bytes: usize,
    allow_empty: bool,
) -> Result<String, WorkflowError> {
    if !allow_empty && value.trim().is_empty() {
        return Err(WorkflowError::InvalidInput(format!(
            "{field} must not be empty"
        )));
    }
    if value.len() > max_bytes {
        return Err(WorkflowError::InvalidInput(format!(
            "{field} must be at most {max_bytes} bytes"
        )));
    }
    Ok(value.to_owned())
}

// ---------------------------------------------------------------------------
// Retry policy + bounded backoff
// ---------------------------------------------------------------------------

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, candid::CandidType,
)]
pub struct RetryPolicy {
    /// Total delivery attempts permitted per event (including the first).
    pub max_attempts: u32,
    /// Backoff after attempt 1, in nanoseconds; subsequent attempts double,
    /// capped at `max_backoff_ns`. Never exceeds `max_backoff_ns`.
    pub initial_backoff_ns: u64,
    pub max_backoff_ns: u64,
}

impl RetryPolicy {
    pub fn new(
        max_attempts: u32,
        initial_backoff_ns: u64,
        max_backoff_ns: u64,
    ) -> Result<Self, WorkflowError> {
        if max_attempts == 0 {
            return Err(WorkflowError::InvalidInput(
                "max_attempts must be at least 1".to_owned(),
            ));
        }
        if initial_backoff_ns == 0 {
            return Err(WorkflowError::InvalidInput(
                "initial_backoff_ns must be at least 1".to_owned(),
            ));
        }
        if max_backoff_ns < initial_backoff_ns {
            return Err(WorkflowError::InvalidInput(
                "max_backoff_ns must not precede initial_backoff_ns".to_owned(),
            ));
        }
        Ok(Self {
            max_attempts,
            initial_backoff_ns,
            max_backoff_ns,
        })
    }

    pub fn max_attempts(self) -> u32 {
        self.max_attempts
    }
}

/// Bounded exponential backoff: `initial * 2^attempt`, capped at `max`,
/// saturating instead of overflowing. `attempt` is zero-based.
pub fn retry_backoff_ns(attempt: u32, policy: RetryPolicy) -> u64 {
    let shift = attempt.min(63);
    let factor = 1u64.checked_shl(shift).unwrap_or(u64::MAX);
    policy
        .initial_backoff_ns
        .saturating_mul(factor)
        .min(policy.max_backoff_ns)
}

// ---------------------------------------------------------------------------
// Lease
// ---------------------------------------------------------------------------

/// A durable claim on an event. `token` distinguishes successive claims by the
/// same owner; stale tokens cannot complete or fail an event.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, candid::CandidType)]
pub struct Lease {
    pub owner: String,
    pub token: String,
    pub expires_at_ns: u64,
}

impl Lease {
    pub fn new(
        owner: impl Into<String>,
        token: impl Into<String>,
        expires_at_ns: u64,
    ) -> Result<Self, WorkflowError> {
        Ok(Self {
            owner: checked_non_empty_bounded(&owner.into(), "lease.owner", MAX_ID_BYTES)?,
            token: checked_non_empty_bounded(&token.into(), "lease.token", MAX_ID_BYTES)?,
            expires_at_ns,
        })
    }

    pub fn expired(&self, now_ns: u64) -> bool {
        self.expires_at_ns <= now_ns
    }

    pub fn held_by(&self, owner: &str, token: &str) -> bool {
        self.owner == owner && self.token == token
    }
}

// ---------------------------------------------------------------------------
// Outbox event
// ---------------------------------------------------------------------------

/// Closed event states.
#[derive(
    Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, candid::CandidType,
)]
pub enum OutboxStatus {
    Pending,
    Leased,
    RetryScheduled,
    Delivered,
    DeadLettered,
    Discarded,
}

impl OutboxStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Leased => "leased",
            Self::RetryScheduled => "retry_scheduled",
            Self::Delivered => "delivered",
            Self::DeadLettered => "dead_lettered",
            Self::Discarded => "discarded",
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Delivered | Self::DeadLettered | Self::Discarded)
    }
}

/// One durable outbox event. `event_id` + `tenant_scope` +
/// `idempotency_key` de-duplicate; consumers de-duplicate on tenant-scoped
/// event ID + idempotency key; replayed events do not repeat business effects.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, candid::CandidType)]
pub struct OutboxEvent {
    pub event_id: String,
    pub tenant_scope: String,
    pub idempotency_key: String,
    /// Event schema version; consumers reject unknown versions.
    pub schema_version: u16,
    /// Bounded digest of the typed payload; arbitrary JSON is not accepted.
    pub payload_digest: String,
    pub originating_workflow: Option<String>,
    pub status: OutboxStatus,
    /// Attempts made (claims); never reset except explicit `replay`.
    pub attempts: u32,
    pub retry_policy: RetryPolicy,
    /// Next eligible time; ignored for terminal states + `Leased`.
    pub due_at_ns: u64,
    pub lease: Option<Lease>,
    pub terminal_reason: Option<String>,
    pub last_error: Option<String>,
    /// Poison-event isolation: a poison event dead-letters; it cannot block
    /// or retry into other events; `replay` clears it only when authorized.
    pub poisoned: bool,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
    #[serde(default)]
    pub delivered_at_ns: Option<u64>,
    #[serde(default)]
    pub source_table: Option<String>,
    #[serde(default)]
    pub source_id: Option<String>,
}

impl OutboxEvent {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        event_id: impl Into<String>,
        tenant_scope: impl Into<String>,
        idempotency_key: impl Into<String>,
        schema_version: u16,
        payload_digest: impl Into<String>,
        originating_workflow: Option<String>,
        retry_policy: RetryPolicy,
        due_at_ns: u64,
        created_at_ns: u64,
    ) -> Result<Self, WorkflowError> {
        let event_id = checked_non_empty_bounded(&event_id.into(), "event_id", MAX_ID_BYTES)?;
        let tenant_scope =
            checked_non_empty_bounded(&tenant_scope.into(), "tenant_scope", MAX_ID_BYTES)?;
        let idempotency_key =
            checked_non_empty_bounded(&idempotency_key.into(), "idempotency_key", MAX_ID_BYTES)?;
        let payload_digest =
            checked_non_empty_bounded(&payload_digest.into(), "payload_digest", MAX_ID_BYTES)?;
        let originating_workflow = originating_workflow
            .map(|value| checked_non_empty_bounded(&value, "originating_workflow", MAX_ID_BYTES))
            .transpose()?;
        if schema_version == 0 {
            return Err(WorkflowError::InvalidInput(
                "schema_version must be at least 1".to_owned(),
            ));
        }

        Ok(Self {
            event_id,
            tenant_scope,
            idempotency_key,
            schema_version,
            payload_digest,
            originating_workflow,
            status: OutboxStatus::Pending,
            attempts: 0,
            retry_policy,
            due_at_ns,
            lease: None,
            terminal_reason: None,
            last_error: None,
            poisoned: false,
            created_at_ns,
            updated_at_ns: created_at_ns,
            delivered_at_ns: None,
            source_table: None,
            source_id: None,
        })
    }

    /// Attach optional bounded source lineage without changing payload or
    /// delivery semantics. Both fields are optional, trimmed non-empty and
    /// at most `MAX_ID_BYTES` UTF-8 bytes.
    pub fn with_source_lineage(
        mut self,
        source_table: Option<String>,
        source_id: Option<String>,
    ) -> Result<Self, WorkflowError> {
        self.source_table = source_table
            .map(|value| checked_non_empty_bounded(&value, "source_table", MAX_ID_BYTES))
            .transpose()?;
        self.source_id = source_id
            .map(|value| checked_non_empty_bounded(&value, "source_id", MAX_ID_BYTES))
            .transpose()?;
        Ok(self)
    }

    /// Tenant-scoped event ID + idempotency key de-duplication handle.
    pub fn dedupe_key(&self) -> String {
        format!(
            "{}:{}:{}",
            self.tenant_scope, self.event_id, self.idempotency_key
        )
    }

    /// `Pending`/`RetryScheduled` due + `Leased` expired-lease reclaim ->
    /// `Leased`, with a fresh lease; attempts increment; max-attempt checks.
    pub fn claim(
        &mut self,
        owner: &str,
        token: &str,
        now_ns: u64,
        lease_duration_ns: u64,
    ) -> Result<(), WorkflowError> {
        checked_non_empty_bounded(owner, "owner", MAX_ID_BYTES)?;
        checked_non_empty_bounded(token, "token", MAX_ID_BYTES)?;
        if lease_duration_ns == 0 {
            return Err(WorkflowError::InvalidInput(
                "lease_duration_ns must be at least 1".to_owned(),
            ));
        }
        if self.poisoned {
            return Err(WorkflowError::Poisoned);
        }

        let from = self.status;
        match from {
            OutboxStatus::Pending | OutboxStatus::RetryScheduled => {
                if self.due_at_ns > now_ns {
                    return Err(WorkflowError::NotDue);
                }
            }
            OutboxStatus::Leased => {
                let expired = self
                    .lease
                    .as_ref()
                    .is_some_and(|lease| lease.expired(now_ns));
                if !expired {
                    return Err(WorkflowError::LeaseHeld);
                }
                // reclaim; consumer-side de-duplication remains authoritative
            }
            OutboxStatus::Delivered | OutboxStatus::DeadLettered | OutboxStatus::Discarded => {
                return Err(WorkflowError::InvalidTransition {
                    from: from.as_str(),
                    to: OutboxStatus::Leased.as_str(),
                });
            }
        }

        if self.attempts >= self.retry_policy.max_attempts {
            self.set_dead_lettered("maximum attempts are exceeded", now_ns);
            return Err(WorkflowError::MaxAttemptsExceeded);
        }

        let expires_at_ns = now_ns.saturating_add(lease_duration_ns);
        self.lease = Some(Lease {
            owner: owner.trim().to_owned(),
            token: token.trim().to_owned(),
            expires_at_ns,
        });
        self.attempts += 1;
        self.status = OutboxStatus::Leased;
        self.updated_at_ns = now_ns;
        Ok(())
    }

    fn check_lease(&self, owner: &str, token: &str) -> Result<(), WorkflowError> {
        if self.status != OutboxStatus::Leased {
            return Err(WorkflowError::InvalidTransition {
                from: self.status.as_str(),
                to: "complete",
            });
        }
        let lease = self.lease.as_ref().ok_or(WorkflowError::LeaseMismatch)?;
        if !lease.held_by(owner, token) {
            return Err(WorkflowError::LeaseMismatch);
        }
        Ok(())
    }

    fn invalid(from: OutboxStatus, to: &'static str) -> WorkflowError {
        WorkflowError::InvalidTransition {
            from: from.as_str(),
            to,
        }
    }

    fn set_dead_lettered(&mut self, reason: &str, now_ns: u64) {
        self.status = OutboxStatus::DeadLettered;
        self.lease = None;
        self.terminal_reason = Some(bounded_reason(reason));
        self.updated_at_ns = now_ns;
    }

    /// `Leased -> Delivered`, terminal. Bounded optional `note`. The lease
    /// owner + token must match; stale claims cannot complete.
    pub fn mark_delivered(
        &mut self,
        owner: &str,
        token: &str,
        now_ns: u64,
    ) -> Result<(), WorkflowError> {
        self.check_lease(owner, token)?;
        let from = self.status;
        if from != OutboxStatus::Leased {
            return Err(Self::invalid(from, OutboxStatus::Delivered.as_str()));
        }
        let lease = self.lease.as_ref().ok_or(WorkflowError::LeaseMismatch)?;
        if lease.expired(now_ns) {
            return Err(WorkflowError::LeaseExpired);
        }
        self.status = OutboxStatus::Delivered;
        self.lease = None;
        self.terminal_reason = None;
        self.last_error = None;
        self.updated_at_ns = now_ns;
        self.delivered_at_ns = Some(now_ns);
        Ok(())
    }

    /// `Leased -> RetryScheduled`, `Leased -> DeadLettered`. `reason` bounded
    /// failure; retry uses bounded backoff; max attempts dead-letter. Failed
    /// attempts are recorded. `poisoned` events are dead-lettered elsewhere.
    pub fn mark_failed(
        &mut self,
        owner: &str,
        token: &str,
        error: &str,
        now_ns: u64,
    ) -> Result<(), WorkflowError> {
        self.check_lease(owner, token)?;
        let error = checked_bounded(error, "error", MAX_REASON_BYTES, true)?;
        let from = self.status;
        if from != OutboxStatus::Leased {
            return Err(Self::invalid(from, OutboxStatus::RetryScheduled.as_str()));
        }
        self.lease = None;
        self.last_error = if error.is_empty() {
            None
        } else {
            Some(error.clone())
        };
        self.updated_at_ns = now_ns;

        if self.attempts >= self.retry_policy.max_attempts {
            self.set_dead_lettered(
                &format!("maximum attempts are exceeded; last error: {error}"),
                now_ns,
            );
            Ok(())
        } else {
            // attempts already incremented at claim; backoff for the attempt
            // that just failed: first failure uses `initial`.
            let backoff = retry_backoff_ns(self.attempts.saturating_sub(1), self.retry_policy);
            self.due_at_ns = now_ns.saturating_add(backoff);
            self.status = OutboxStatus::RetryScheduled;
            Ok(())
        }
    }

    /// `Leased -> DeadLettered`, terminal; **poison-event isolation**: a
    /// poison event cannot block others and cannot retry into existence;
    /// `replay` requires explicit authorization outside this pure kernel.
    pub fn mark_poisoned(
        &mut self,
        owner: &str,
        token: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), WorkflowError> {
        self.check_lease(owner, token)?;
        let reason = checked_non_empty_bounded(reason, "reason", MAX_REASON_BYTES)?;
        let from = self.status;
        if from != OutboxStatus::Leased {
            return Err(Self::invalid(from, OutboxStatus::DeadLettered.as_str()));
        }
        self.poisoned = true;
        self.set_dead_lettered(&format!("poison event isolated; {reason}"), now_ns);
        Ok(())
    }

    /// `Leased -> DeadLettered`, terminal; **ambiguous or irreversible
    /// outcomes require human intervention**: no automatic retry; explicit
    /// `replay` or `discard` required. Bounded `reason`. Lease matching.
    pub fn mark_requires_human(
        &mut self,
        owner: &str,
        token: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), WorkflowError> {
        self.check_lease(owner, token)?;
        let reason = checked_non_empty_bounded(reason, "reason", MAX_REASON_BYTES)?;
        let from = self.status;
        if from != OutboxStatus::Leased {
            return Err(Self::invalid(from, OutboxStatus::DeadLettered.as_str()));
        }
        self.lease = None;
        self.last_error = Some(reason.clone());
        self.set_dead_lettered(&format!("requires human intervention; {reason}"), now_ns);
        Ok(())
    }

    /// `Leased` with expired lease -> `RetryScheduled`, or `DeadLettered`
    /// when max attempts are exceeded. `Leased` unexpired returns `LeaseHeld`.
    /// Terminal states are untouched.
    pub fn reclaim_expired_lease(&mut self, now_ns: u64) -> Result<bool, WorkflowError> {
        match self.status {
            OutboxStatus::Leased => {}
            _ => return Ok(false),
        }
        let expired = self
            .lease
            .as_ref()
            .is_some_and(|lease| lease.expired(now_ns));
        if !expired {
            return Err(WorkflowError::LeaseHeld);
        }
        self.lease = None;
        self.updated_at_ns = now_ns;
        if self.attempts >= self.retry_policy.max_attempts {
            self.set_dead_lettered("maximum attempts are exceeded", now_ns);
        } else {
            self.due_at_ns = now_ns;
            self.status = OutboxStatus::RetryScheduled;
        }
        Ok(true)
    }

    /// Reclaim + return claim eligibility. `Pending`/`RetryScheduled` due;
    /// expired `Leased`; never terminal. Pure read; `claim` enforces.
    pub fn eligible_at(&self, now_ns: u64) -> bool {
        if self.poisoned || self.attempts >= self.retry_policy.max_attempts {
            return false;
        }
        match self.status {
            OutboxStatus::Pending | OutboxStatus::RetryScheduled => self.due_at_ns <= now_ns,
            OutboxStatus::Leased => self
                .lease
                .as_ref()
                .is_some_and(|lease| lease.expired(now_ns)),
            _ => false,
        }
    }

    /// `DeadLettered -> Discarded`, terminal, explicit discard. Reason bounded.
    pub fn discard(&mut self, reason: &str, now_ns: u64) -> Result<(), WorkflowError> {
        let reason = checked_non_empty_bounded(reason, "reason", MAX_REASON_BYTES)?;
        let from = self.status;
        if from != OutboxStatus::DeadLettered {
            return Err(Self::invalid(from, OutboxStatus::Discarded.as_str()));
        }
        self.status = OutboxStatus::Discarded;
        self.lease = None;
        self.terminal_reason = Some(reason);
        self.updated_at_ns = now_ns;
        Ok(())
    }

    /// `DeadLettered`/`Discarded -> Pending`, resetting attempts + poison +
    /// terminal + last-error for an explicitly authorized replay. `due=now`.
    pub fn replay(&mut self, now_ns: u64) -> Result<(), WorkflowError> {
        let from = self.status;
        match from {
            OutboxStatus::DeadLettered | OutboxStatus::Discarded => {}
            _ => return Err(Self::invalid(from, OutboxStatus::Pending.as_str())),
        }
        self.status = OutboxStatus::Pending;
        self.attempts = 0;
        self.lease = None;
        self.poisoned = false;
        self.terminal_reason = None;
        self.last_error = None;
        self.due_at_ns = now_ns;
        self.updated_at_ns = now_ns;
        self.delivered_at_ns = None;
        Ok(())
    }
}

fn bounded_reason(value: &str) -> String {
    if value.len() <= MAX_REASON_BYTES {
        value.to_owned()
    } else {
        value.chars().take(MAX_REASON_BYTES).collect()
    }
}

// ---------------------------------------------------------------------------
// Workflow definitions + runs (identifiers, schedule, attempts, lease state
// shared with outbox; no arbitrary workflow language; no canister in PR8).
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, candid::CandidType)]
pub struct WorkflowDefinition {
    pub definition_id: WorkflowDefinitionId,
    pub tenant_scope: String,
    pub name: String,
    pub version: u32,
    pub enabled: bool,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}

impl WorkflowDefinition {
    pub fn new(
        definition_id: impl Into<String>,
        tenant_scope: impl Into<String>,
        name: impl Into<String>,
        version: u32,
        created_at_ns: u64,
    ) -> Result<Self, WorkflowError> {
        let definition_id =
            checked_non_empty_bounded(&definition_id.into(), "definition_id", MAX_ID_BYTES)?;
        let tenant_scope =
            checked_non_empty_bounded(&tenant_scope.into(), "tenant_scope", MAX_ID_BYTES)?;
        let name = checked_non_empty_bounded(&name.into(), "name", MAX_ID_BYTES)?;
        if version == 0 {
            return Err(WorkflowError::InvalidInput(
                "version must be at least 1".to_owned(),
            ));
        }
        Ok(Self {
            definition_id,
            tenant_scope,
            name,
            version,
            enabled: true,
            created_at_ns,
            updated_at_ns: created_at_ns,
        })
    }
}

/// One scheduled run of a definition. `due_at_ns`; `attempts`; `lease`;
/// terminal `outcome`. Durable persistence + transitions land in PR9/PR10;
/// PR8 fixes identifiers, validation and schedule invariants.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize, candid::CandidType)]
pub struct WorkflowRun {
    pub run_id: WorkflowRunId,
    pub definition_id: WorkflowDefinitionId,
    pub tenant_scope: String,
    pub due_at_ns: u64,
    pub attempts: u32,
    pub lease: Option<Lease>,
    pub status: OutboxStatus, // reuse closed leased/retry/terminal vocabulary
    pub terminal_outcome: Option<String>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}

impl WorkflowRun {
    pub fn scheduled(
        run_id: impl Into<String>,
        definition_id: impl Into<String>,
        tenant_scope: impl Into<String>,
        due_at_ns: u64,
        created_at_ns: u64,
    ) -> Result<Self, WorkflowError> {
        Ok(Self {
            run_id: checked_non_empty_bounded(&run_id.into(), "run_id", MAX_ID_BYTES)?,
            definition_id: checked_non_empty_bounded(
                &definition_id.into(),
                "definition_id",
                MAX_ID_BYTES,
            )?,
            tenant_scope: checked_non_empty_bounded(
                &tenant_scope.into(),
                "tenant_scope",
                MAX_ID_BYTES,
            )?,
            due_at_ns,
            attempts: 0,
            lease: None,
            status: OutboxStatus::Pending,
            terminal_outcome: None,
            created_at_ns,
            updated_at_ns: created_at_ns,
        })
    }

    pub fn due_at(&self, now_ns: u64) -> bool {
        !self.status.is_terminal() && self.due_at_ns <= now_ns
    }
}

/// Validate + return a trimmed identifier. Shared check for canister wiring;
/// caller-supplied `party_id`/names are not authority.
pub fn checked_id(value: &str, field: &str) -> Result<String, WorkflowError> {
    checked_non_empty_bounded(value, field, MAX_ID_BYTES)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_700_000_000_000_000_000;

    fn policy() -> RetryPolicy {
        RetryPolicy::new(3, 1_000_000_000, 60_000_000_000).unwrap() // 1s, 60s max
    }

    fn mk_event(max_attempts: u32, due_at_ns: u64) -> OutboxEvent {
        let policy = RetryPolicy::new(max_attempts, 1_000_000_000, 60_000_000_000).unwrap();
        OutboxEvent::new(
            "event-0001",
            "org-1",
            "idem-0001",
            1,
            "sha256-digest",
            Some("workflow-1".to_owned()),
            policy,
            due_at_ns,
            NOW,
        )
        .unwrap()
    }

    // --- retry policy + bounded backoff -----------------------------------

    #[test]
    fn retry_policy_validation() {
        assert!(RetryPolicy::new(0, 1, 1).is_err());
        assert!(RetryPolicy::new(1, 0, 1).is_err());
        assert!(RetryPolicy::new(1, 10, 5).is_err());
        assert!(RetryPolicy::new(1, 1, 1).is_ok());
        assert!(RetryPolicy::new(5, 1, 1).is_ok());
    }

    #[test]
    fn retry_backoff_is_exponential_and_capped_and_saturating() {
        let p = policy(); // initial 1s max 60s
        assert_eq!(retry_backoff_ns(0, p), 1_000_000_000);
        assert_eq!(retry_backoff_ns(1, p), 2_000_000_000);
        assert_eq!(retry_backoff_ns(2, p), 4_000_000_000);
        assert_eq!(retry_backoff_ns(5, p), 32_000_000_000);
        assert_eq!(retry_backoff_ns(6, p), 60_000_000_000); // cap
        assert_eq!(retry_backoff_ns(1000, p), 60_000_000_000); // saturate + cap
                                                               // No overflow panic on huge attempt.
        assert_eq!(retry_backoff_ns(u32::MAX, p), 60_000_000_000);
    }

    // --- construction ------------------------------------------------------

    #[test]
    fn event_construction_validation() {
        let p = policy();
        let mk = |event_id: &str, tenant: &str, idem: &str, schema: u16, digest: &str| {
            OutboxEvent::new(event_id, tenant, idem, schema, digest, None, p, NOW, NOW)
        };
        assert!(mk("e1", "org-1", "k1", 1, "digest").is_ok());
        assert!(mk("", "org-1", "k1", 1, "digest").is_err());
        assert!(mk("e1", "", "k1", 1, "digest").is_err());
        assert!(mk("e1", "org-1", "", 1, "digest").is_err());
        assert!(mk("e1", "org-1", "k1", 0, "digest").is_err());
        assert!(mk("e1", "org-1", "k1", 1, "").is_err());
        assert!(mk("e1", "org-1", "k1", 1, "digest").unwrap().status == OutboxStatus::Pending);
    }

    #[test]
    fn event_defaults_and_dedupe_key() {
        let event = mk_event(3, NOW);
        assert_eq!(event.status, OutboxStatus::Pending);
        assert_eq!(event.attempts, 0);
        assert_eq!(event.lease, None);
        assert!(!event.poisoned);
        assert_eq!(event.terminal_reason, None);
        assert_eq!(
            event.dedupe_key(),
            "org-1:event-0001:idem-0001",
            "tenant-scoped event ID + idempotency key"
        );
    }

    // --- claim ------------------------------------------------------------

    #[test]
    fn claim_requires_due_and_sets_lease_and_increments_attempts() {
        let mut event = mk_event(3, NOW + 10);
        assert_eq!(
            event.claim("worker-1", "token-1", NOW, 1_000),
            Err(WorkflowError::NotDue)
        );
        event.due_at_ns = NOW; // schedule due
        event
            .claim("worker-1", "token-1", NOW, 1_000_000_000)
            .unwrap();
        assert_eq!(event.status, OutboxStatus::Leased);
        assert_eq!(event.attempts, 1);
        let lease = event.lease.as_ref().unwrap();
        assert_eq!(lease.owner, "worker-1");
        assert_eq!(lease.token, "token-1");
        assert_eq!(lease.expires_at_ns, NOW + 1_000_000_000);

        // Unexpired leased cannot be reclaimed.
        assert_eq!(
            event.claim("worker-2", "token-2", NOW + 1, 1_000_000_000),
            Err(WorkflowError::LeaseHeld)
        );
        // Same owner different token also can't steal.
        assert_eq!(
            event.claim("worker-1", "token-2", NOW + 1, 1_000_000_000),
            Err(WorkflowError::LeaseHeld)
        );
    }

    #[test]
    fn claim_rejects_empty_owner_token_and_bad_lease_duration() {
        let mut event = mk_event(3, NOW);
        assert!(event.claim("", "t", NOW, 1_000).is_err());
        assert!(event.claim("w", "", NOW, 1_000).is_err());
        assert!(event.claim("w", "t", NOW, 0).is_err());
    }

    // --- lease expiry + reclaim -------------------------------------------

    #[test]
    fn expired_lease_can_be_reclaimed_by_another_dispatcher() {
        let mut event = mk_event(3, NOW);
        event
            .claim("worker-1", "token-1", NOW, 1_000_000_000)
            .unwrap();
        let after_expiry = NOW + 1_000_000_001;

        event
            .claim("worker-2", "token-2", after_expiry, 1_000_000_000)
            .unwrap();
        assert_eq!(event.attempts, 2);
        let lease = event.lease.as_ref().unwrap();
        assert_eq!(lease.owner, "worker-2");
        assert_eq!(lease.token, "token-2");

        // Stale worker-1 can no longer complete or fail.
        assert_eq!(
            event.mark_delivered("worker-1", "token-1", after_expiry + 1),
            Err(WorkflowError::LeaseMismatch)
        );
        assert_eq!(
            event.mark_failed("worker-1", "token-1", "x", after_expiry + 1),
            Err(WorkflowError::LeaseMismatch)
        );
    }

    #[test]
    fn mark_requires_human_dead_letters_without_automatic_retry() {
        let mut event = mk_event(3, NOW);
        event.claim("w", "t", NOW, 1_000_000_000).unwrap();
        event
            .mark_requires_human("w", "t", "ambiguous external outcome", NOW + 1)
            .unwrap();
        assert_eq!(event.status, OutboxStatus::DeadLettered);
        assert!(!event.poisoned);
        assert!(event
            .terminal_reason
            .as_deref()
            .unwrap()
            .contains("requires human intervention"));
        assert!(event
            .last_error
            .as_deref()
            .unwrap()
            .contains("ambiguous external outcome"));
        // No automatic retry; cannot claim; explicit replay possible.
        assert!(event.claim("w", "t2", NOW + 2, 1_000).is_err());
        event.replay(NOW + 3).unwrap();
        assert_eq!(event.status, OutboxStatus::Pending);
    }

    #[test]
    fn reclaim_expired_lease_returns_retry_scheduled_or_dead_lettered() {
        let mut event = mk_event(1, NOW);
        event.claim("w", "t", NOW, 1_000).unwrap();
        assert_eq!(
            event.reclaim_expired_lease(NOW + 500),
            Err(WorkflowError::LeaseHeld)
        );
        let expired = NOW + 1_001;
        assert_eq!(event.reclaim_expired_lease(expired), Ok(true));
        // attempts(1) >= max_attempts(1) -> DeadLettered
        assert_eq!(event.status, OutboxStatus::DeadLettered);
        assert_eq!(event.lease, None);

        let mut event = mk_event(3, NOW);
        event.claim("w", "t", NOW, 1_000).unwrap();
        let expired = NOW + 1_001;
        assert_eq!(event.reclaim_expired_lease(expired), Ok(true));
        assert_eq!(event.status, OutboxStatus::RetryScheduled);
        assert_eq!(event.due_at_ns, expired);
    }

    #[test]
    fn reclaim_does_not_touch_terminal_or_unleased_states() {
        let mut event = mk_event(3, NOW);
        assert_eq!(event.reclaim_expired_lease(NOW + 10_000), Ok(false));
    }

    // --- delivered / failed ------------------------------------------------

    #[test]
    fn mark_delivered_requires_matching_live_lease_and_is_terminal() {
        let mut event = mk_event(3, NOW);
        event.claim("w", "t", NOW, 1_000_000_000).unwrap();
        assert_eq!(
            event.mark_delivered("w", "wrong", NOW + 1),
            Err(WorkflowError::LeaseMismatch)
        );
        event.mark_delivered("w", "t", NOW + 1).unwrap();
        assert_eq!(event.status, OutboxStatus::Delivered);
        assert_eq!(event.lease, None);
        assert!(event.status.is_terminal());
        // Cannot claim or re-complete terminal.
        assert!(event.claim("w", "t2", NOW + 2, 1_000).is_err());
        assert!(event.mark_delivered("w", "t", NOW + 2).is_err());
        assert!(event.mark_failed("w", "t", "x", NOW + 2).is_err());
    }

    #[test]
    fn mark_delivered_rejects_expired_lease() {
        let mut event = mk_event(3, NOW);
        event.claim("w", "t", NOW, 1_000).unwrap();
        assert_eq!(
            event.mark_delivered("w", "t", NOW + 1_001),
            Err(WorkflowError::LeaseExpired)
        );
    }

    #[test]
    fn mark_failed_schedules_bounded_retry_with_backoff() {
        let mut event = mk_event(3, NOW);
        event.claim("w", "t1", NOW, 1_000_000_000).unwrap();
        event.mark_failed("w", "t1", "transient", NOW + 1).unwrap();
        assert_eq!(event.status, OutboxStatus::RetryScheduled);
        assert_eq!(event.attempts, 1);
        assert_eq!(event.last_error.as_deref(), Some("transient"));
        // first failure -> initial backoff
        assert_eq!(event.due_at_ns, NOW + 1 + 1_000_000_000);
        assert!(!event.poisoned);

        // Not claimable before due.
        assert_eq!(
            event.claim("w", "t2", event.due_at_ns - 1, 1_000_000_000),
            Err(WorkflowError::NotDue)
        );
        // Second failure -> doubled backoff.
        let claim_at = event.due_at_ns;
        event.claim("w", "t2", claim_at, 1_000_000_000).unwrap();
        event
            .mark_failed("w", "t2", "transient", claim_at + 1)
            .unwrap();
        assert_eq!(event.attempts, 2);
        assert_eq!(event.due_at_ns, claim_at + 1 + 2_000_000_000); // 2s
    }

    #[test]
    fn max_attempts_dead_letters_and_cannot_claim_again() {
        let mut event = mk_event(2, NOW);
        event.claim("w", "t1", NOW, 1_000_000_000).unwrap();
        event.mark_failed("w", "t1", "x", NOW + 1).unwrap();
        assert_eq!(event.status, OutboxStatus::RetryScheduled);
        let claim_at = event.due_at_ns;
        event.claim("w", "t2", claim_at, 1_000_000_000).unwrap();
        event.mark_failed("w", "t2", "x", claim_at + 1).unwrap();
        assert_eq!(event.status, OutboxStatus::DeadLettered);
        assert_eq!(event.attempts, 2);
        assert!(event
            .terminal_reason
            .as_deref()
            .unwrap()
            .contains("maximum attempts"));
        assert!(event.last_error.as_deref() == Some("x"));
        assert!(event.claim("w", "t3", NOW + 100, 1_000).is_err());
        assert!(event
            .terminal_reason
            .as_deref()
            .unwrap()
            .contains("maximum attempts"));
    }

    // --- poison isolation --------------------------------------------------

    #[test]
    fn poison_event_is_isolated_dead_lettered_and_cannot_be_claimed() {
        let mut event = mk_event(3, NOW);
        event.claim("w", "t", NOW, 1_000_000_000).unwrap();
        event
            .mark_poisoned("w", "t", "unparseable payload", NOW + 1)
            .unwrap();
        assert_eq!(event.status, OutboxStatus::DeadLettered);
        assert!(event.poisoned);
        assert!(event
            .terminal_reason
            .as_deref()
            .unwrap()
            .contains("poison event isolated"));
        assert_eq!(
            event.claim("w", "t2", NOW + 10_000, 1_000),
            Err(WorkflowError::Poisoned)
        );
        // `eligible_at` excludes poisoned.
        assert!(!event.eligible_at(NOW + 10_000));
    }

    // --- discard + replay --------------------------------------------------

    #[test]
    fn discard_and_replay_are_explicit_separate_transitions() {
        let mut event = mk_event(1, NOW);
        event.claim("w", "t1", NOW, 1_000_000_000).unwrap();
        event.mark_failed("w", "t1", "x", NOW + 1).unwrap();
        assert_eq!(event.status, OutboxStatus::DeadLettered);

        event.discard("not actionable", NOW + 2).unwrap();
        assert_eq!(event.status, OutboxStatus::Discarded);
        assert_eq!(event.terminal_reason.as_deref(), Some("not actionable"));
        // Discard requires DeadLettered.
        assert!(event.discard("x", NOW + 3).is_err());

        event.replay(NOW + 4).unwrap();
        assert_eq!(event.status, OutboxStatus::Pending);
        assert_eq!(event.attempts, 0);
        assert!(!event.poisoned);
        assert_eq!(event.terminal_reason, None);
        assert_eq!(event.last_error, None);
        assert_eq!(event.due_at_ns, NOW + 4);
        assert!(event.eligible_at(NOW + 4));
    }

    #[test]
    fn replayed_events_do_not_reset_while_active_and_replay_resets_only_terminal() {
        let mut event = mk_event(3, NOW);
        event.claim("w", "t", NOW, 1_000_000_000).unwrap();
        let snapshot = event.clone();
        assert!(event.replay(NOW + 1).is_err());
        assert_eq!(event, snapshot);
    }

    // --- eligible ----------------------------------------------------------

    #[test]
    fn eligible_at_covers_due_pending_retry_expired_lease_and_excludes_terminal() {
        let mut event = mk_event(3, NOW);
        assert!(event.eligible_at(NOW));
        assert!(!event.eligible_at(NOW - 1));
        event.claim("w", "t", NOW, 1_000).unwrap();
        assert!(!event.eligible_at(NOW + 1));
        assert!(event.eligible_at(NOW + 1_001));
    }

    // --- workflow definition + run -----------------------------------------

    #[test]
    fn workflow_definition_and_run_identifiers_schedule_attempts_leases_outcome() {
        let def =
            WorkflowDefinition::new("wf-1", "org-1", "Governance notification", 1, NOW).unwrap();
        assert_eq!(def.definition_id, "wf-1");
        assert!(def.enabled);
        assert!(WorkflowDefinition::new("", "org-1", "x", 1, NOW).is_err());
        assert!(WorkflowDefinition::new("wf-1", "org-1", "x", 0, NOW).is_err());

        let run = WorkflowRun::scheduled("run-1", "wf-1", "org-1", NOW + 5, NOW).unwrap();
        assert_eq!(run.run_id, "run-1");
        assert_eq!(run.definition_id, "wf-1");
        assert_eq!(run.attempts, 0);
        assert_eq!(run.lease, None);
        assert_eq!(run.status, OutboxStatus::Pending);
        assert_eq!(run.terminal_outcome, None);
        assert!(!run.due_at(NOW));
        assert!(run.due_at(NOW + 5));
        assert!(WorkflowRun::scheduled("", "wf-1", "org-1", NOW, NOW).is_err());

        assert!(checked_id("run-1", "run_id").is_ok());
        assert!(checked_id("", "run_id").is_err());
    }

    #[test]
    fn checked_id_trims_and_bounds() {
        assert_eq!(checked_id("  run-1  ", "run_id").unwrap(), "run-1");
        let too_long = "x".repeat(MAX_ID_BYTES + 1);
        assert!(checked_id(&too_long, "run_id").is_err());
    }
    #[test]
    fn delivered_at_ns_is_set_only_by_delivery_and_preserved_on_delivered_replay() {
        let mut event = mk_event(3, NOW);
        assert_eq!(event.delivered_at_ns, None);
        event.claim("w", "t", NOW, 100).unwrap();
        event.mark_delivered("w", "t", NOW + 5).unwrap();
        assert_eq!(event.status, OutboxStatus::Delivered);
        assert_eq!(event.delivered_at_ns, Some(NOW + 5));
        assert!(event.mark_delivered("w", "t", NOW + 6).is_err());
        assert_eq!(event.delivered_at_ns, Some(NOW + 5));

        let mut failed = mk_event(1, NOW);
        failed.claim("w", "t", NOW, 100).unwrap();
        failed.mark_failed("w", "t", "boom", NOW + 7).unwrap();
        assert_eq!(failed.status, OutboxStatus::DeadLettered);
        assert_eq!(failed.delivered_at_ns, None);
        failed.replay(NOW + 8).unwrap();
        assert_eq!(failed.delivered_at_ns, None);
    }

    #[test]
    fn source_lineage_is_optional_bounded_and_preserved_on_replay() {
        let event = mk_event(1, NOW);
        assert_eq!(event.source_table, None);
        assert_eq!(event.source_id, None);
        let mut event = event
            .with_source_lineage(
                Some("workflow_schedule".to_owned()),
                Some("run-1".to_owned()),
            )
            .unwrap();
        assert_eq!(event.source_table.as_deref(), Some("workflow_schedule"));
        assert_eq!(event.source_id.as_deref(), Some("run-1"));
        event.claim("w", "t", NOW, 100).unwrap();
        event.mark_failed("w", "t", "boom", NOW + 7).unwrap();
        event.replay(NOW + 8).unwrap();
        assert_eq!(event.source_table.as_deref(), Some("workflow_schedule"));
        assert_eq!(event.source_id.as_deref(), Some("run-1"));
        let base = mk_event(1, NOW);
        assert!(base
            .clone()
            .with_source_lineage(Some(" ".to_owned()), None)
            .is_err());
        assert!(base
            .with_source_lineage(None, Some("x".repeat(121)))
            .is_err());
    }
}
