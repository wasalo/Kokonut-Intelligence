//! Supervised agent identity registry, manifests + scoped delegation.
//!
//! Closed, bounded, deterministic. Agent identity is a cryptographic
//! principal, never a caller-supplied name. No arbitrary URLs, tools, code,
//! credentials, model-provider keys, prompts or secrets. No agent execution
//! here; PR13 supplies a deterministic local task adapter. No automatic
//! mapping from governance roles / authority levels to capability; no agent
//! verify/publish/attest/approve/spend; no agent self-grant / widening /
//! renewal.

use candid::Principal;
use serde::{Deserialize, Serialize};

pub const MAX_ID_BYTES: usize = 120;
pub const MAX_CAPABILITIES: usize = 32;
pub const MAX_SCHEMA_DIGEST_BYTES: usize = 120;
pub const MAX_MANIFEST_HASH_BYTES: usize = 120;
pub const MAX_RESOURCE_LIMIT: u64 = 10_000_000_000;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AgentError {
    InvalidInput(String),
    Unauthorized,
    NotFound,
    AlreadyExists,
    IdempotencyConflict,
    NotSubsetOfManifest,
    CapabilityNotGranted,
    Expired,
    Revoked,
    Inactive,
    SelfGrantDenied,
    SourceNotFound,
}

impl AgentError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(message) => message.clone(),
            Self::Unauthorized => "the caller is not authorized".to_owned(),
            Self::NotFound => "not found".to_owned(),
            Self::AlreadyExists => "already exists".to_owned(),
            Self::IdempotencyConflict => "idempotency conflict".to_owned(),
            Self::NotSubsetOfManifest => {
                "requested capability is not in the agent manifest".to_owned()
            }
            Self::CapabilityNotGranted => "no active matching delegation".to_owned(),
            Self::Expired => "delegation has expired".to_owned(),
            Self::Revoked => "delegation or registration has been revoked".to_owned(),
            Self::Inactive => "registration is not active".to_owned(),
            Self::SelfGrantDenied => {
                "an agent cannot grant, widen or renew its own capabilities".to_owned()
            }
            Self::SourceNotFound => "source not found".to_owned(),
        }
    }
}

fn checked(value: &str, field: &str, max: usize) -> Result<String, AgentError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AgentError::InvalidInput(format!(
            "{field} must not be empty"
        )));
    }
    if trimmed.len() > max {
        return Err(AgentError::InvalidInput(format!(
            "{field} must be at most {max} bytes"
        )));
    }
    Ok(trimmed.to_owned())
}

fn checked_principal(value: Principal, field: &str) -> Result<Principal, AgentError> {
    if value == Principal::anonymous() {
        return Err(AgentError::InvalidInput(format!(
            "{field} must identify a real principal"
        )));
    }
    Ok(value)
}

/// Closed agent capabilities. Specifically NOT `Verify`, `Publish`, `Attest`,
/// `Approve`, `Spend`, `VerifyGovernance`, `PublishGovernance`, `AttestEas`,
/// `Pay`, `Transfer`, `Execute`, `Admin`, arbitrary tools/URLs/code.
#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize, candid::CandidType,
)]
pub enum AgentCapability {
    /// Read an authorized, bounded governance snapshot for a task.
    GovernanceSnapshotRead,
    /// Produce a `draft` output for human review.
    GovernanceDraft,
    /// Submit a `draft` output for human review; not approval.
    GovernanceDraftSubmit,
}

impl AgentCapability {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::GovernanceSnapshotRead => "governance_snapshot_read",
            Self::GovernanceDraft => "governance_draft",
            Self::GovernanceDraftSubmit => "governance_draft_submit",
        }
    }
}

/// Closed schema reference. Bounded digest/name + version; no arbitrary JSON
/// schema injection in this phase.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct SchemaRef {
    pub name: String,
    pub version: u32,
    pub digest: String,
}

impl SchemaRef {
    pub fn checked(mut self) -> Result<Self, AgentError> {
        self.name = checked(&self.name, "schema.name", MAX_ID_BYTES)?;
        if self.version == 0 {
            return Err(AgentError::InvalidInput(
                "schema.version must be at least 1".to_owned(),
            ));
        }
        self.digest = checked(&self.digest, "schema.digest", MAX_SCHEMA_DIGEST_BYTES)?;
        Ok(self)
    }
}

/// Bounded maximum resource limits. No arbitrary resources; no provider
/// credentials; no budget widening. Zeros are permitted for fields a later
/// budget PR will tighten; negatives impossible; caps checked.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct AgentResourceLimits {
    pub max_instructions: u64,
    pub max_cycles: u64,
    pub max_output_bytes: u32,
    pub max_tool_calls: u32,
}

impl AgentResourceLimits {
    pub fn checked(self) -> Result<Self, AgentError> {
        if self.max_instructions > MAX_RESOURCE_LIMIT
            || self.max_cycles > MAX_RESOURCE_LIMIT
            || u64::from(self.max_output_bytes) > MAX_RESOURCE_LIMIT
            || u64::from(self.max_tool_calls) > MAX_RESOURCE_LIMIT
        {
            return Err(AgentError::InvalidInput(
                "resource limit exceeds hard bound".to_owned(),
            ));
        }
        Ok(self)
    }
}

/// Closed agent manifest. `version`, `capabilities`, `input_schema`,
/// `output_schema`, `max_resource_limits`. No arbitrary URLs, tools, code,
/// credentials, model/provider keys, secrets, policy language, external
/// actions.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct AgentManifest {
    pub version: u32,
    pub capabilities: Vec<AgentCapability>,
    pub input_schema: SchemaRef,
    pub output_schema: SchemaRef,
    pub max_resource_limits: AgentResourceLimits,
}

impl AgentManifest {
    pub fn checked(mut self) -> Result<Self, AgentError> {
        if self.version == 0 {
            return Err(AgentError::InvalidInput(
                "version must be at least 1".to_owned(),
            ));
        }
        if self.capabilities.is_empty() || self.capabilities.len() > MAX_CAPABILITIES {
            return Err(AgentError::InvalidInput(
                "capabilities must be non-empty + bounded".to_owned(),
            ));
        }
        let mut seen = Vec::with_capacity(self.capabilities.len());
        for capability in &self.capabilities {
            if seen.contains(capability) {
                return Err(AgentError::InvalidInput("duplicate capability".to_owned()));
            }
            seen.push(*capability);
        }
        self.input_schema = self.input_schema.checked()?;
        self.output_schema = self.output_schema.checked()?;
        self.max_resource_limits = self.max_resource_limits.checked()?;
        Ok(self)
    }

    pub fn allows(&self, capability: AgentCapability) -> bool {
        self.capabilities.contains(&capability)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum AgentStatus {
    Active,
    Suspended,
    Revoked,
}

impl AgentStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Suspended => "suspended",
            Self::Revoked => "revoked",
        }
    }
}

/// Controller registration. `agent_principal`, `controller`, `manifest`,
/// `manifest_version`, `manifest_hash`, `status`, `created_at_ns`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct AgentRegistration {
    pub agent_principal: Principal,
    pub controller: Principal,
    pub manifest_version: u32,
    pub manifest_hash: String,
    pub manifest: AgentManifest,
    pub status: AgentStatus,
    pub created_at_ns: u64,
}

impl AgentRegistration {
    pub fn checked(mut self) -> Result<Self, AgentError> {
        self.agent_principal = checked_principal(self.agent_principal, "agent_principal")?;
        self.controller = checked_principal(self.controller, "controller")?;
        if self.agent_principal == self.controller {
            return Err(AgentError::InvalidInput(
                "agent principal cannot be its own controller registration".to_owned(),
            ));
        }
        if self.manifest_version != self.manifest.version {
            return Err(AgentError::InvalidInput(
                "manifest_version must match manifest.version".to_owned(),
            ));
        }
        self.manifest_hash = checked(
            &self.manifest_hash,
            "manifest_hash",
            MAX_MANIFEST_HASH_BYTES,
        )?;
        self.manifest = self.manifest.checked()?;
        Ok(self)
    }

    pub fn active(&self) -> bool {
        self.status == AgentStatus::Active
    }

    /// Controller-only registration + management check. Agents can't manage.
    pub fn controlled_by(&self, caller: Principal) -> bool {
        self.controller == caller && caller != self.agent_principal
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum DelegationStatus {
    Active,
    Revoked,
}

impl DelegationStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Revoked => "revoked",
        }
    }
}

/// Organization-scoped capability delegation. `capabilities` subset of the
/// agent manifest; `expires_at_ns`; `revoked_at_ns`; `granted_by`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct AgentDelegation {
    pub delegation_key: String,
    pub organization_id: String,
    pub agent_principal: Principal,
    pub granted_by: Principal,
    pub capabilities: Vec<AgentCapability>,
    pub created_at_ns: u64,
    pub expires_at_ns: u64,
    pub revoked_at_ns: Option<u64>,
    pub status: DelegationStatus,
}

impl AgentDelegation {
    #[allow(clippy::too_many_arguments)]
    pub fn checked_against_manifest(
        mut self,
        registration: &AgentRegistration,
        now_ns: u64,
    ) -> Result<Self, AgentError> {
        self.delegation_key = checked(&self.delegation_key, "delegation_key", MAX_ID_BYTES)?;
        self.organization_id = checked(&self.organization_id, "organization_id", MAX_ID_BYTES)?;
        self.agent_principal = checked_principal(self.agent_principal, "agent_principal")?;
        self.granted_by = checked_principal(self.granted_by, "granted_by")?;
        if self.granted_by == self.agent_principal {
            return Err(AgentError::SelfGrantDenied);
        }
        if self.capabilities.is_empty() || self.capabilities.len() > MAX_CAPABILITIES {
            return Err(AgentError::InvalidInput(
                "capabilities must be non-empty + bounded".to_owned(),
            ));
        }
        let mut seen = Vec::with_capacity(self.capabilities.len());
        for capability in &self.capabilities {
            if seen.contains(capability) {
                return Err(AgentError::InvalidInput("duplicate capability".to_owned()));
            }
            if !registration.manifest.allows(*capability) {
                return Err(AgentError::NotSubsetOfManifest);
            }
            seen.push(*capability);
        }
        if self.expires_at_ns <= now_ns {
            return Err(AgentError::Expired);
        }
        if !registration.active() {
            return Err(AgentError::Inactive);
        }
        Ok(self)
    }

    pub fn revoked(mut self, now_ns: u64) -> Self {
        self.status = DelegationStatus::Revoked;
        self.revoked_at_ns = Some(now_ns);
        self
    }

    pub fn is_active_at(&self, now_ns: u64) -> bool {
        self.status == DelegationStatus::Active
            && self.revoked_at_ns.is_none()
            && self.expires_at_ns > now_ns
    }

    pub fn grants(&self, capability: AgentCapability) -> bool {
        self.capabilities.contains(&capability)
    }
}

/// Check a capability *right now*. **Revocation + expiry + registration
/// status + organization + agent + subset checked before every
/// task/action.** No automatic mapping from governance roles/authority;
/// no agent self-elevation.
pub fn authorize_capability(
    registration: &AgentRegistration,
    delegation: &AgentDelegation,
    organization_id: &str,
    agent_principal: Principal,
    capability: AgentCapability,
    now_ns: u64,
) -> Result<(), AgentError> {
    if !registration.active() {
        if registration.status == AgentStatus::Revoked {
            return Err(AgentError::Revoked);
        }
        return Err(AgentError::Inactive);
    }
    if registration.agent_principal != agent_principal {
        return Err(AgentError::Unauthorized);
    }
    if delegation.agent_principal != agent_principal
        || delegation.organization_id != organization_id
    {
        return Err(AgentError::Unauthorized);
    }
    if delegation.status == DelegationStatus::Revoked || delegation.revoked_at_ns.is_some() {
        return Err(AgentError::Revoked);
    }
    if !delegation.is_active_at(now_ns) {
        return Err(AgentError::Expired);
    }
    if !registration.manifest.allows(capability) || !delegation.grants(capability) {
        return Err(AgentError::CapabilityNotGranted);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(tag: u8) -> Principal {
        Principal::from_slice(&[tag, 0x11, 0x22, 0x33])
    }

    fn manifest() -> AgentManifest {
        AgentManifest {
            version: 1,
            capabilities: vec![
                AgentCapability::GovernanceSnapshotRead,
                AgentCapability::GovernanceDraft,
                AgentCapability::GovernanceDraftSubmit,
            ],
            input_schema: SchemaRef {
                name: "governance_snapshot".to_owned(),
                version: 1,
                digest: "in-digest".to_owned(),
            },
            output_schema: SchemaRef {
                name: "governance_draft".to_owned(),
                version: 1,
                digest: "out-digest".to_owned(),
            },
            max_resource_limits: AgentResourceLimits {
                max_instructions: 1_000_000,
                max_cycles: 1_000_000,
                max_output_bytes: 65_536,
                max_tool_calls: 0,
            },
        }
        .checked()
        .unwrap()
    }

    fn registration() -> AgentRegistration {
        AgentRegistration {
            agent_principal: p(2),
            controller: p(1),
            manifest_version: 1,
            manifest_hash: "manifest-hash".to_owned(),
            manifest: manifest(),
            status: AgentStatus::Active,
            created_at_ns: 100,
        }
        .checked()
        .unwrap()
    }

    fn delegation(capabilities: Vec<AgentCapability>, expires_at_ns: u64) -> AgentDelegation {
        AgentDelegation {
            delegation_key: "delegation-1".to_owned(),
            organization_id: "org-1".to_owned(),
            agent_principal: p(2),
            granted_by: p(3),
            capabilities,
            created_at_ns: 100,
            expires_at_ns,
            revoked_at_ns: None,
            status: DelegationStatus::Active,
        }
    }

    #[test]
    fn manifest_is_closed_bounded_and_validated() {
        assert!(manifest().checked_is_ok());
        let mut m = manifest();
        m.capabilities = Vec::new();
        assert!(m.checked().is_err());
        let mut m = manifest();
        m.capabilities = vec![
            AgentCapability::GovernanceDraft,
            AgentCapability::GovernanceDraft,
        ];
        assert!(m.checked().is_err());
        let mut m = manifest();
        m.input_schema.digest = String::new();
        assert!(m.checked().is_err());
        let mut m = manifest();
        m.max_resource_limits.max_instructions = MAX_RESOURCE_LIMIT + 1;
        assert!(m.checked().is_err());
    }

    trait CheckedIsOk {
        fn checked_is_ok(&self) -> bool;
    }
    impl CheckedIsOk for AgentManifest {
        fn checked_is_ok(&self) -> bool {
            self.clone().checked().is_ok()
        }
    }

    #[test]
    fn registration_requires_cryptographic_distinct_principals_manifest_hash_version_status() {
        let registration = registration();
        assert_eq!(registration.agent_principal, p(2));
        assert_eq!(registration.controller, p(1));
        assert!(registration.controlled_by(p(1)));
        assert!(
            !registration.controlled_by(p(2)),
            "agent cannot control itself"
        );
        assert!(!registration.controlled_by(p(3)));
        assert_eq!(registration.manifest_version, 1);
        assert_eq!(registration.manifest_hash, "manifest-hash");
        assert_eq!(registration.status, AgentStatus::Active);
        assert!(registration.created_at_ns > 0);

        let mut invalid = registration.clone();
        invalid.agent_principal = Principal::anonymous();
        assert!(invalid.checked().is_err());
        let mut invalid = registration.clone();
        invalid.controller = invalid.agent_principal;
        assert!(invalid.checked().is_err());
        let mut invalid = registration.clone();
        invalid.manifest_hash = String::new();
        assert!(invalid.checked().is_err());
        let mut invalid = registration.clone();
        invalid.manifest_version = 99;
        assert!(invalid.checked().is_err());
    }

    #[test]
    fn delegation_is_subset_of_manifest_bounded_expiry_org_scope_revocable_and_not_self_granted() {
        let registration = registration();

        // Full manifest subset + partial subset + empty; changed widening rejected.
        let full = delegation(registration.manifest.capabilities.clone(), 1_000);
        assert!(full
            .clone()
            .checked_against_manifest(&registration, 100)
            .is_ok());
        let partial = delegation(vec![AgentCapability::GovernanceDraft], 1_000);
        assert!(partial
            .clone()
            .checked_against_manifest(&registration, 100)
            .is_ok());
        let empty = delegation(Vec::new(), 1_000);
        assert!(empty
            .clone()
            .checked_against_manifest(&registration, 100)
            .is_err());
        // No `Verify`/`Publish`/`Attest`/`Approve`/`Spend` variants exist;
        // a requested capability not in manifest rejects. We test by removing
        // one from manifest then requesting it.
        let mut restricted_registration = registration.clone();
        restricted_registration.manifest.capabilities = vec![AgentCapability::GovernanceDraft];
        let widen = delegation(vec![AgentCapability::GovernanceDraftSubmit], 1_000);
        assert!(matches!(
            widen.checked_against_manifest(&restricted_registration, 100),
            Err(AgentError::NotSubsetOfManifest)
        ));

        // Bounded expiry + revocation + org scope.
        let expired = delegation(vec![AgentCapability::GovernanceDraft], 99);
        assert!(matches!(
            expired.checked_against_manifest(&registration, 100),
            Err(AgentError::Expired)
        ));
        let active = delegation(vec![AgentCapability::GovernanceDraft], 1_000);
        assert!(active
            .clone()
            .checked_against_manifest(&registration, 100)
            .unwrap()
            .is_active_at(100));
        let revoked = active
            .clone()
            .checked_against_manifest(&registration, 100)
            .unwrap()
            .revoked(500);
        assert!(!revoked.is_active_at(600));
        assert_eq!(revoked.revoked_at_ns, Some(500));

        // Self-grant denied: agent can't grant own; `granted_by != agent`.
        let mut self_grant = delegation(vec![AgentCapability::GovernanceDraft], 1_000);
        self_grant.granted_by = self_grant.agent_principal;
        assert!(matches!(
            self_grant.checked_against_manifest(&registration, 100),
            Err(AgentError::SelfGrantDenied)
        ));
    }

    #[test]
    fn authorization_rechecks_expiry_revocation_registration_org_capability_each_time() {
        let registration = registration();
        let granted = delegation(vec![AgentCapability::GovernanceDraft], 1_000);
        let granted = granted
            .checked_against_manifest(&registration, 100)
            .unwrap();

        assert!(authorize_capability(
            &registration,
            &granted,
            "org-1",
            p(2),
            AgentCapability::GovernanceDraft,
            500
        )
        .is_ok());
        assert!(matches!(
            authorize_capability(
                &registration,
                &granted,
                "org-1",
                p(2),
                AgentCapability::GovernanceDraft,
                1_000
            ),
            Err(AgentError::Expired)
        ));
        assert!(matches!(
            authorize_capability(
                &registration,
                &granted,
                "org-1",
                p(2),
                AgentCapability::GovernanceDraftSubmit,
                500
            ),
            Err(AgentError::CapabilityNotGranted)
        ));
        assert!(matches!(
            authorize_capability(
                &registration,
                &granted,
                "org-2",
                p(2),
                AgentCapability::GovernanceDraft,
                500
            ),
            Err(AgentError::Unauthorized)
        ));
        assert!(matches!(
            authorize_capability(
                &registration,
                &granted,
                "org-1",
                p(3),
                AgentCapability::GovernanceDraft,
                500
            ),
            Err(AgentError::Unauthorized)
        ));

        let revoked = granted.clone().revoked(400);
        assert!(matches!(
            authorize_capability(
                &registration,
                &revoked,
                "org-1",
                p(2),
                AgentCapability::GovernanceDraft,
                500
            ),
            Err(AgentError::Revoked)
        ));
        let mut revoked_registration = registration.clone();
        revoked_registration.status = AgentStatus::Revoked;
        assert!(matches!(
            authorize_capability(
                &revoked_registration,
                &granted,
                "org-1",
                p(2),
                AgentCapability::GovernanceDraft,
                500
            ),
            Err(AgentError::Revoked)
        ));
    }
}

// ---------------------------------------------------------------------------
// PR13: deterministic local agent tasks, actions + human gates.
// ---------------------------------------------------------------------------

/// Closed task outputs. `GovernanceDraft`, `Submitted` outputs only; no
/// verification, publication, attestation, approval, payment, chain action,
/// arbitrary tool result, external model output-as-authority. Bounded.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum AgentTaskStatus {
    Draft,
    Submitted,
    Accepted,
    Rejected,
}

impl AgentTaskStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Submitted => "submitted",
            Self::Accepted => "accepted",
            Self::Rejected => "rejected",
        }
    }
}

/// Bounded output of the deterministic local draft generator.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct AgentDraftOutput {
    pub title: String,
    pub body: String,
}

/// Bounded provenance. `input_digest`, `output_digest`, `source_records`,
/// `snapshot_digest`, `task_id`, `agent_identity`, `originating_workflow`,
/// `created_at_ns`, `source_version`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct AgentProvenance {
    pub task_id: String,
    pub agent_identity: Principal,
    pub originating_workflow: String,
    pub source_records: Vec<String>,
    pub source_version: u32,
    pub snapshot_digest: String,
    pub created_at_ns: u64,
}

/// A supervised agent task. `task_id`, `organization_id`, `agent_identity`
/// (`agent_principal`), `task_definition`, `originating_workflow`, `status`,
/// `input_digest`, `output_digest`, `output`, `provenance`, `created_at_ns`,
/// `updated_at_ns`, human review.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct AgentTask {
    pub task_id: String,
    pub organization_id: String,
    pub agent_identity: Principal,
    pub task_definition: String,
    pub originating_workflow: String,
    pub status: AgentTaskStatus,
    pub input_digest: String,
    pub output_digest: String,
    pub output: AgentDraftOutput,
    pub provenance: AgentProvenance,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
    pub human_review: Option<AgentHumanReview>,
}

/// Human `ReviewGovernance` accept/reject; `actor`, `reason`, `timestamp`.
/// Separate `ReviewGovernance`; human != agent; not `ManageGovernance`
/// verification/publication.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct AgentHumanReview {
    pub accepted: bool,
    pub actor: Principal,
    pub reason: String,
    pub timestamp_ns: u64,
}

/// Closed append-only action kinds.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum AgentActionType {
    TaskCreated,
    DraftGenerated,
    Submitted,
    HumanAccepted,
    HumanRejected,
}

impl AgentActionType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TaskCreated => "task_created",
            Self::DraftGenerated => "draft_generated",
            Self::Submitted => "submitted",
            Self::HumanAccepted => "human_accepted",
            Self::HumanRejected => "human_rejected",
        }
    }
}

/// Append-only per-task action history. `action_key`, `task_id`, `actor`,
/// `kind`, `reason`, `input_digest`, `output_digest`, `occurred_at_ns`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct AgentAction {
    pub action_key: String,
    pub task_id: String,
    pub actor: Principal,
    pub kind: AgentActionType,
    pub reason: Option<String>,
    pub input_digest: Option<String>,
    pub output_digest: Option<String>,
    pub occurred_at_ns: u64,
}

/// Validate + return.
pub fn checked_agent_task_text(value: &str, field: &str, max: usize) -> Result<String, AgentError> {
    checked(value, field, max)
}

pub fn checked_task_id(value: &str) -> Result<String, AgentError> {
    checked(value, "task_id", MAX_ID_BYTES)
}

pub fn checked_task_definition(value: &str) -> Result<String, AgentError> {
    checked(value, "task_definition", 4_096)
}

pub fn checked_reason(value: &str) -> Result<String, AgentError> {
    checked(value, "reason", 4_096)
}

/// Pure `Draft -> Submitted`, `Draft -> Rejected`? Agent may submit; only
/// human rejection uses `reject`. Agents can't approve.
pub fn submit_draft(
    task: &mut AgentTask,
    actor: Principal,
    now_ns: u64,
    reason: &str,
) -> Result<(), AgentError> {
    let _reason = checked_reason(reason)?;
    if actor != task.agent_identity {
        return Err(AgentError::Unauthorized);
    }
    if task.status != AgentTaskStatus::Draft {
        return Err(AgentError::InvalidInput(
            "only a draft can be submitted".to_owned(),
        ));
    }
    task.status = AgentTaskStatus::Submitted;
    task.updated_at_ns = now_ns;
    Ok(())
}

pub fn human_accept(
    task: &mut AgentTask,
    human: Principal,
    now_ns: u64,
    reason: &str,
) -> Result<(), AgentError> {
    human_review(task, human, now_ns, reason, true)
}

pub fn human_reject(
    task: &mut AgentTask,
    human: Principal,
    now_ns: u64,
    reason: &str,
) -> Result<(), AgentError> {
    human_review(task, human, now_ns, reason, false)
}

fn human_review(
    task: &mut AgentTask,
    human: Principal,
    now_ns: u64,
    reason: &str,
    accepted: bool,
) -> Result<(), AgentError> {
    let reason = checked_reason(reason)?;
    if human == Principal::anonymous() || human == task.agent_identity {
        return Err(AgentError::SelfGrantDenied);
    }
    if task.status != AgentTaskStatus::Submitted {
        return Err(AgentError::InvalidInput(
            "only a submitted task can receive human review".to_owned(),
        ));
    }
    task.status = if accepted {
        AgentTaskStatus::Accepted
    } else {
        AgentTaskStatus::Rejected
    };
    task.updated_at_ns = now_ns;
    task.human_review = Some(AgentHumanReview {
        accepted,
        actor: human,
        reason,
        timestamp_ns: now_ns,
    });
    Ok(())
}
