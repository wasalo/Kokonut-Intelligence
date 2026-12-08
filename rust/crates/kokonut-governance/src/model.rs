//! Closed governance records and deterministic lifecycle transitions.
//!
//! This crate is deliberately independent of the canister runtime, stable
//! storage, RPC and UI. It owns the closed governance vocabulary, the typed
//! records and the pure transition functions that enforce lifecycle and
//! separation-of-duties invariants. Authorization decisions live in
//! `kokonut-policy`; this module decides what may transition and under which
//! conditions, not who is allowed to ask.

use candid::Principal;
use serde::{Deserialize, Serialize};

use crate::actor::ActorContext;
use crate::GovernanceError;

/// Upper bounds for governed identifiers and text. Mirrors the bounded-string
/// rules of the legacy SQL governance tables at the pure-kernel boundary.
pub const MAX_KEY_BYTES: usize = 120;
pub const MAX_NAME_BYTES: usize = 255;
pub const MAX_PURPOSE_BYTES: usize = 4_096;
pub const MAX_TEXT_BYTES: usize = 4_096;
pub const MAX_LIST_LIMIT: usize = 50;

fn bounded(
    value: &str,
    field: &'static str,
    max: usize,
    allow_empty: bool,
) -> Result<String, GovernanceError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        if allow_empty {
            return Ok(String::new());
        }
        return Err(GovernanceError::InvalidInput(format!(
            "{field} must be non-empty and bounded by {max} bytes"
        )));
    }
    if trimmed.len() > max || trimmed != value {
        return Err(GovernanceError::InvalidInput(format!(
            "{field} must be trimmed and bounded by {max} bytes"
        )));
    }
    Ok(trimmed.to_owned())
}

fn bounded_optional(
    value: Option<String>,
    field: &'static str,
    max: usize,
) -> Result<Option<String>, GovernanceError> {
    value
        .map(|value| bounded(&value, field, max, false))
        .transpose()
}

fn bounded_principal(value: Principal, field: &'static str) -> Result<Principal, GovernanceError> {
    if value == Principal::anonymous() {
        return Err(GovernanceError::InvalidInput(format!(
            "{field} must identify a real principal"
        )));
    }
    Ok(value)
}

fn assert_reason(reason: &str) -> Result<(), GovernanceError> {
    bounded(reason, "reason", MAX_TEXT_BYTES, false)?;
    Ok(())
}

/// The scope a governance record belongs to. Closed: a caller cannot nominate a
/// scope outside this vocabulary.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum ScopeType {
    Network,
    Organization,
    Location,
    Farm,
    Cooperative,
    ValueStream,
    Initiative,
    Decision,
}

impl ScopeType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Network => "network",
            Self::Organization => "organization",
            Self::Location => "location",
            Self::Farm => "farm",
            Self::Cooperative => "cooperative",
            Self::ValueStream => "value_stream",
            Self::Initiative => "initiative",
            Self::Decision => "decision",
        }
    }
}

/// Descriptive authority level. It is a closed vocabulary value in this phase,
/// not a capability: authority levels only become grants through a separately
/// reviewed capability/delegation change.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum AuthorityLevel {
    Observe,
    Recommend,
    Decide,
    Execute,
}

impl AuthorityLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Observe => "observe",
            Self::Recommend => "recommend",
            Self::Decide => "decide",
            Self::Execute => "execute",
        }
    }
}

/// Circle lifecycle: `Draft -> Submitted -> Active -> Suspended -> Retired`, with
/// `Rejected` available for rework.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum CircleStatus {
    Draft,
    Submitted,
    Active,
    Suspended,
    Retired,
    Rejected,
}

impl CircleStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Submitted => "submitted",
            Self::Active => "active",
            Self::Suspended => "suspended",
            Self::Retired => "retired",
            Self::Rejected => "rejected",
        }
    }
}

/// Role lifecycle: `Draft -> Submitted -> Approved -> Active -> Suspended ->
/// Retired`, with `Rejected` available for rework.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum RoleStatus {
    Draft,
    Submitted,
    Approved,
    Active,
    Suspended,
    Retired,
    Rejected,
}

impl RoleStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Submitted => "submitted",
            Self::Approved => "approved",
            Self::Active => "active",
            Self::Suspended => "suspended",
            Self::Retired => "retired",
            Self::Rejected => "rejected",
        }
    }
}

/// Assignment lifecycle: `Proposed -> Active -> Suspended -> Ended`, with
/// `Rejected` available for rework.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum AssignmentStatus {
    Proposed,
    Active,
    Suspended,
    Ended,
    Rejected,
}

impl AssignmentStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Proposed => "proposed",
            Self::Active => "active",
            Self::Suspended => "suspended",
            Self::Ended => "ended",
            Self::Rejected => "rejected",
        }
    }
}

/// How a principal holds a role. Closed vocabulary; free-form assignment types
/// are not authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum AssignmentType {
    Primary,
    Delegate,
    Representative,
    Interim,
}

impl AssignmentType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Delegate => "delegate",
            Self::Representative => "representative",
            Self::Interim => "interim",
        }
    }
}

/// Recusal state for an assignment. Closed: only explicit declarations or
/// recusals move an assignment away from a usable state.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum RecusalStatus {
    Clear,
    Declared,
    Recused,
}

impl RecusalStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Clear => "clear",
            Self::Declared => "declared",
            Self::Recused => "recused",
        }
    }
}

/// Authority-domain lifecycle: `Draft -> Active -> Retired`. The level itself is
/// descriptive in this phase; activating a domain records that the role has a
/// bounded authority level, not that it was granted a capability.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum AuthorityDomainStatus {
    Draft,
    Active,
    Retired,
}

impl AuthorityDomainStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Retired => "retired",
        }
    }
}

/// An operating or governance circle within a scope.
#[derive(Clone, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub struct Circle {
    pub circle_key: String,
    pub name: String,
    pub purpose: String,
    pub description: Option<String>,
    pub parent_circle_key: Option<String>,
    pub scope_type: ScopeType,
    pub scope_id: Option<String>,
    pub status: CircleStatus,
    pub created_by: Principal,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
    pub retired_at_ns: Option<u64>,
}

impl Circle {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        circle_key: impl Into<String>,
        name: impl Into<String>,
        purpose: impl Into<String>,
        description: Option<String>,
        parent_circle_key: Option<String>,
        scope_type: ScopeType,
        scope_id: Option<String>,
        created_by: Principal,
        created_at_ns: u64,
    ) -> Result<Self, GovernanceError> {
        let circle_key = bounded(&circle_key.into(), "circle_key", MAX_KEY_BYTES, false)?;
        let name = bounded(&name.into(), "name", MAX_NAME_BYTES, false)?;
        let purpose = bounded(&purpose.into(), "purpose", MAX_PURPOSE_BYTES, true)?;
        let description = bounded_optional(description, "description", MAX_TEXT_BYTES)?;
        let parent_circle_key =
            bounded_optional(parent_circle_key, "parent_circle_key", MAX_KEY_BYTES)?;
        let scope_id = bounded_optional(scope_id, "scope_id", MAX_KEY_BYTES)?;
        let created_by = bounded_principal(created_by, "created_by")?;

        Ok(Self {
            circle_key,
            name,
            purpose,
            description,
            parent_circle_key,
            scope_type,
            scope_id,
            status: CircleStatus::Draft,
            created_by,
            created_at_ns,
            updated_at_ns: created_at_ns,
            retired_at_ns: None,
        })
    }

    pub fn status(&self) -> CircleStatus {
        self.status
    }

    fn step(
        &mut self,
        to: CircleStatus,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        actor.require_human()?;
        assert_reason(reason)?;
        let from = self.status;
        if !Circle::transition_allowed(from, to) {
            return Err(GovernanceError::InvalidTransition {
                from: from.as_str(),
                to: to.as_str(),
            });
        }
        if to == CircleStatus::Active && self.purpose.trim().is_empty() {
            return Err(GovernanceError::InvalidInput(
                "an active circle requires a purpose".to_owned(),
            ));
        }
        self.status = to;
        self.updated_at_ns = now_ns;
        if to == CircleStatus::Retired {
            self.retired_at_ns = Some(now_ns);
        }
        Ok(())
    }

    fn transition_allowed(from: CircleStatus, to: CircleStatus) -> bool {
        matches!(
            (from, to),
            (CircleStatus::Draft, CircleStatus::Submitted)
                | (CircleStatus::Draft, CircleStatus::Rejected)
                | (CircleStatus::Submitted, CircleStatus::Active)
                | (CircleStatus::Submitted, CircleStatus::Rejected)
                | (CircleStatus::Active, CircleStatus::Suspended)
                | (CircleStatus::Suspended, CircleStatus::Retired)
        )
    }

    /// `Draft -> Submitted`, or `Draft/Submitted -> Rejected` for rework.
    pub fn submit(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(CircleStatus::Submitted, actor, now_ns, reason)
    }

    /// `Draft/Submitted -> Rejected` for rework.
    pub fn reject(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(CircleStatus::Rejected, actor, now_ns, reason)
    }

    /// `Submitted -> Active`, requiring a non-empty purpose.
    pub fn activate(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(CircleStatus::Active, actor, now_ns, reason)
    }

    /// `Active -> Suspended`.
    pub fn suspend(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(CircleStatus::Suspended, actor, now_ns, reason)
    }

    /// `Suspended -> Retired`, stamping retirement time.
    pub fn retire(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(CircleStatus::Retired, actor, now_ns, reason)
    }
}

/// A governance role within a circle.
#[derive(Clone, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub struct Role {
    pub role_key: String,
    pub name: String,
    pub purpose: String,
    pub circle_key: String,
    pub status: RoleStatus,
    pub effective_from_ns: Option<u64>,
    pub effective_until_ns: Option<u64>,
    pub created_by: Principal,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}

impl Role {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        role_key: impl Into<String>,
        name: impl Into<String>,
        purpose: impl Into<String>,
        circle_key: impl Into<String>,
        effective_from_ns: Option<u64>,
        effective_until_ns: Option<u64>,
        created_by: Principal,
        created_at_ns: u64,
    ) -> Result<Self, GovernanceError> {
        let role_key = bounded(&role_key.into(), "role_key", MAX_KEY_BYTES, false)?;
        let name = bounded(&name.into(), "name", MAX_NAME_BYTES, false)?;
        let purpose = bounded(&purpose.into(), "purpose", MAX_PURPOSE_BYTES, true)?;
        let circle_key = bounded(&circle_key.into(), "circle_key", MAX_KEY_BYTES, false)?;
        let created_by = bounded_principal(created_by, "created_by")?;
        if let (Some(from), Some(until)) = (effective_from_ns, effective_until_ns) {
            if until < from {
                return Err(GovernanceError::InvalidInput(
                    "effective_until must not precede effective_from".to_owned(),
                ));
            }
        }

        Ok(Self {
            role_key,
            name,
            purpose,
            circle_key,
            status: RoleStatus::Draft,
            effective_from_ns,
            effective_until_ns,
            created_by,
            created_at_ns,
            updated_at_ns: created_at_ns,
        })
    }

    pub fn status(&self) -> RoleStatus {
        self.status
    }

    fn step(
        &mut self,
        to: RoleStatus,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        actor.require_human()?;
        assert_reason(reason)?;
        let from = self.status;
        if !Role::transition_allowed(from, to) {
            return Err(GovernanceError::InvalidTransition {
                from: from.as_str(),
                to: to.as_str(),
            });
        }
        if (to == RoleStatus::Approved || to == RoleStatus::Active)
            && self.purpose.trim().is_empty()
        {
            return Err(GovernanceError::InvalidInput(
                "an approved or active role requires a purpose".to_owned(),
            ));
        }
        if to == RoleStatus::Active {
            if let (Some(from_ns), Some(until_ns)) =
                (self.effective_from_ns, self.effective_until_ns)
            {
                if until_ns < from_ns {
                    return Err(GovernanceError::InvalidInput(
                        "effective_until must not precede effective_from".to_owned(),
                    ));
                }
            }
        }
        self.status = to;
        self.updated_at_ns = now_ns;
        Ok(())
    }

    fn transition_allowed(from: RoleStatus, to: RoleStatus) -> bool {
        matches!(
            (from, to),
            (RoleStatus::Draft, RoleStatus::Submitted)
                | (RoleStatus::Draft, RoleStatus::Rejected)
                | (RoleStatus::Submitted, RoleStatus::Approved)
                | (RoleStatus::Submitted, RoleStatus::Rejected)
                | (RoleStatus::Approved, RoleStatus::Active)
                | (RoleStatus::Active, RoleStatus::Suspended)
                | (RoleStatus::Suspended, RoleStatus::Retired)
        )
    }

    /// `Draft -> Submitted`, or `Draft/Submitted -> Rejected` for rework.
    pub fn submit(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(RoleStatus::Submitted, actor, now_ns, reason)
    }

    /// `Draft/Submitted -> Rejected` for rework.
    pub fn reject(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(RoleStatus::Rejected, actor, now_ns, reason)
    }

    /// `Submitted -> Approved`.
    pub fn approve(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(RoleStatus::Approved, actor, now_ns, reason)
    }

    /// `Approved -> Active`, requiring a purpose and a valid effective window.
    pub fn activate(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(RoleStatus::Active, actor, now_ns, reason)
    }

    /// `Active -> Suspended`.
    pub fn suspend(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(RoleStatus::Suspended, actor, now_ns, reason)
    }

    /// `Suspended -> Retired`.
    pub fn retire(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(RoleStatus::Retired, actor, now_ns, reason)
    }
}

/// A time-bounded assignment of a principal to a role, with human approval and
/// recusal state.
#[derive(Clone, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub struct Assignment {
    pub assignment_key: String,
    pub role_key: String,
    pub principal: Principal,
    pub assignment_type: AssignmentType,
    pub status: AssignmentStatus,
    pub assigned_by: Principal,
    pub approved_by: Option<Principal>,
    pub mandate: Option<String>,
    pub recusal_status: RecusalStatus,
    pub effective_from_ns: Option<u64>,
    pub effective_until_ns: Option<u64>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}

impl Assignment {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        assignment_key: impl Into<String>,
        role_key: impl Into<String>,
        principal: Principal,
        assignment_type: AssignmentType,
        assigned_by: Principal,
        mandate: Option<String>,
        effective_from_ns: Option<u64>,
        effective_until_ns: Option<u64>,
        created_at_ns: u64,
    ) -> Result<Self, GovernanceError> {
        let assignment_key = bounded(
            &assignment_key.into(),
            "assignment_key",
            MAX_KEY_BYTES,
            false,
        )?;
        let role_key = bounded(&role_key.into(), "role_key", MAX_KEY_BYTES, false)?;
        let mandate = mandate
            .map(|value| bounded(&value, "mandate", MAX_TEXT_BYTES, true))
            .transpose()?;
        if let (Some(from), Some(until)) = (effective_from_ns, effective_until_ns) {
            if until < from {
                return Err(GovernanceError::InvalidInput(
                    "effective_until must not precede effective_from".to_owned(),
                ));
            }
        }

        Ok(Self {
            assignment_key,
            role_key,
            principal,
            assignment_type,
            status: AssignmentStatus::Proposed,
            assigned_by,
            approved_by: None,
            mandate,
            recusal_status: RecusalStatus::Clear,
            effective_from_ns,
            effective_until_ns,
            created_at_ns,
            updated_at_ns: created_at_ns,
        })
    }

    pub fn status(&self) -> AssignmentStatus {
        self.status
    }

    fn step(
        &mut self,
        to: AssignmentStatus,
        actor: &ActorContext,
        role_status: RoleStatus,
        circle_status: CircleStatus,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        actor.require_human()?;
        assert_reason(reason)?;
        let from = self.status;
        if !Assignment::transition_allowed(from, to) {
            return Err(GovernanceError::InvalidTransition {
                from: from.as_str(),
                to: to.as_str(),
            });
        }
        if to == AssignmentStatus::Active {
            if actor.principal == self.principal {
                return Err(GovernanceError::SelfAssignmentApproval);
            }
            if self.recusal_status != RecusalStatus::Clear {
                return Err(GovernanceError::AssigneeRecused);
            }
            if role_status != RoleStatus::Active || circle_status != CircleStatus::Active {
                return Err(GovernanceError::InactiveRoleOrCircle);
            }
            if let (Some(from_ns), Some(until_ns)) =
                (self.effective_from_ns, self.effective_until_ns)
            {
                if until_ns < from_ns {
                    return Err(GovernanceError::InvalidInput(
                        "effective_until must not precede effective_from".to_owned(),
                    ));
                }
            }
        }
        self.status = to;
        self.updated_at_ns = now_ns;
        Ok(())
    }

    fn transition_allowed(from: AssignmentStatus, to: AssignmentStatus) -> bool {
        matches!(
            (from, to),
            (AssignmentStatus::Proposed, AssignmentStatus::Active)
                | (AssignmentStatus::Proposed, AssignmentStatus::Rejected)
                | (AssignmentStatus::Active, AssignmentStatus::Suspended)
                | (AssignmentStatus::Suspended, AssignmentStatus::Ended)
        )
    }

    /// `Proposed -> Active` under human approval, with separation-of-duties,
    /// recusal, effective-window and role/circle state checks.
    pub fn activate(
        &mut self,
        actor: &ActorContext,
        role_status: RoleStatus,
        circle_status: CircleStatus,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(
            AssignmentStatus::Active,
            actor,
            role_status,
            circle_status,
            now_ns,
            reason,
        )
    }
}

/// An authority domain attached to a role. Descriptive in this phase; capability
/// grants are a later, separately reviewed change.
#[derive(Clone, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub struct AuthorityDomain {
    pub domain_key: String,
    pub role_key: String,
    pub domain_type: String,
    pub authority_level: AuthorityLevel,
    pub requires_human_approval: bool,
    pub status: AuthorityDomainStatus,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}

impl AuthorityDomain {
    pub fn new(
        domain_key: impl Into<String>,
        role_key: impl Into<String>,
        domain_type: impl Into<String>,
        authority_level: AuthorityLevel,
        requires_human_approval: bool,
        created_at_ns: u64,
    ) -> Result<Self, GovernanceError> {
        let domain_key = bounded(&domain_key.into(), "domain_key", MAX_KEY_BYTES, false)?;
        let role_key = bounded(&role_key.into(), "role_key", MAX_KEY_BYTES, false)?;
        let domain_type = bounded(&domain_type.into(), "domain_type", MAX_KEY_BYTES, false)?;

        Ok(Self {
            domain_key,
            role_key,
            domain_type,
            authority_level,
            requires_human_approval,
            status: AuthorityDomainStatus::Draft,
            created_at_ns,
            updated_at_ns: created_at_ns,
        })
    }

    pub fn status(&self) -> AuthorityDomainStatus {
        self.status
    }

    fn step(
        &mut self,
        to: AuthorityDomainStatus,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        actor.require_human()?;
        assert_reason(reason)?;
        let from = self.status;
        if !AuthorityDomain::transition_allowed(from, to) {
            return Err(GovernanceError::InvalidTransition {
                from: from.as_str(),
                to: to.as_str(),
            });
        }
        self.status = to;
        self.updated_at_ns = now_ns;
        Ok(())
    }

    fn transition_allowed(from: AuthorityDomainStatus, to: AuthorityDomainStatus) -> bool {
        matches!(
            (from, to),
            (AuthorityDomainStatus::Draft, AuthorityDomainStatus::Active)
                | (
                    AuthorityDomainStatus::Active,
                    AuthorityDomainStatus::Retired
                )
        )
    }

    /// `Draft -> Active`.
    pub fn activate(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(AuthorityDomainStatus::Active, actor, now_ns, reason)
    }

    /// `Active -> Retired`.
    pub fn retire(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(AuthorityDomainStatus::Retired, actor, now_ns, reason)
    }
}

/// Closed tension types. Free-form tension labels are not authority; this
/// vocabulary keeps governance triage bounded and deterministic.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum TensionType {
    Operational,
    Governance,
    Technical,
    Interpersonal,
    Resource,
    Other,
}

impl TensionType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Operational => "operational",
            Self::Governance => "governance",
            Self::Technical => "technical",
            Self::Interpersonal => "interpersonal",
            Self::Resource => "resource",
            Self::Other => "other",
        }
    }
}

/// Closed link kinds. Tension links are bounded child records; a link's `id`
/// references an existing governance record key inside the same organization
/// where one exists, but creation does not require proposal kinds not yet in
/// scope.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum TensionLinkKind {
    Circle,
    Role,
    Assignment,
    AuthorityDomain,
    Tension,
    Other,
}

impl TensionLinkKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Circle => "circle",
            Self::Role => "role",
            Self::Assignment => "assignment",
            Self::AuthorityDomain => "authority_domain",
            Self::Tension => "tension",
            Self::Other => "other",
        }
    }
}

/// One bounded link from a tension to a related record or context.
#[derive(Clone, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub struct TensionLink {
    pub kind: TensionLinkKind,
    pub id: String,
}

/// Tension lifecycle: `Draft -> Submitted -> Triaged -> InProgress ->
/// Resolved/Closed`, plus `Deferred` and `Rejected`. `Resolved`/`Closed`
/// require a resolution summary; `Deferred` requires `deferred_until_ns`;
/// active work requires an identified owner.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum TensionStatus {
    Draft,
    Submitted,
    Triaged,
    InProgress,
    Resolved,
    Closed,
    Deferred,
    Rejected,
}

impl TensionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Submitted => "submitted",
            Self::Triaged => "triaged",
            Self::InProgress => "in_progress",
            Self::Resolved => "resolved",
            Self::Closed => "closed",
            Self::Deferred => "deferred",
            Self::Rejected => "rejected",
        }
    }
}

/// A bounded governance tension.
#[derive(Clone, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub struct Tension {
    pub tension_key: String,
    pub title: String,
    pub description: Option<String>,
    pub tension_type: TensionType,
    /// Bounded severity, 1–5.
    pub severity: u8,
    /// Bounded urgency, 1–5.
    pub urgency: u8,
    pub status: TensionStatus,
    pub owner_principal: Option<Principal>,
    pub owner_role_key: Option<String>,
    pub links: Vec<TensionLink>,
    pub deferred_until_ns: Option<u64>,
    pub resolution_summary: Option<String>,
    pub created_by: Principal,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}

impl Tension {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tension_key: impl Into<String>,
        title: impl Into<String>,
        description: Option<String>,
        tension_type: TensionType,
        severity: u8,
        urgency: u8,
        owner_principal: Option<Principal>,
        owner_role_key: Option<String>,
        created_by: Principal,
        created_at_ns: u64,
        links: Vec<TensionLink>,
    ) -> Result<Self, GovernanceError> {
        let tension_key = bounded(&tension_key.into(), "tension_key", MAX_KEY_BYTES, false)?;
        let title = bounded(&title.into(), "title", MAX_NAME_BYTES, false)?;
        let description = bounded_optional(description, "description", MAX_TEXT_BYTES)?;
        if !(1..=5).contains(&severity) {
            return Err(GovernanceError::InvalidInput(
                "severity must be between 1 and 5".to_owned(),
            ));
        }
        if !(1..=5).contains(&urgency) {
            return Err(GovernanceError::InvalidInput(
                "urgency must be between 1 and 5".to_owned(),
            ));
        }
        let owner_principal = owner_principal
            .map(|principal| bounded_principal(principal, "owner_principal"))
            .transpose()?;
        let owner_role_key = bounded_optional(owner_role_key, "owner_role_key", MAX_KEY_BYTES)?;
        let created_by = bounded_principal(created_by, "created_by")?;
        if links.len() > MAX_LIST_LIMIT {
            return Err(GovernanceError::InvalidInput(
                "too many tension links".to_owned(),
            ));
        }
        let mut checked_links = Vec::with_capacity(links.len());
        for link in links {
            checked_links.push(TensionLink {
                kind: link.kind,
                id: bounded(&link.id, "link id", MAX_KEY_BYTES, false)?,
            });
        }

        Ok(Self {
            tension_key,
            title,
            description,
            tension_type,
            severity,
            urgency,
            status: TensionStatus::Draft,
            owner_principal,
            owner_role_key,
            links: checked_links,
            deferred_until_ns: None,
            resolution_summary: None,
            created_by,
            created_at_ns,
            updated_at_ns: created_at_ns,
        })
    }

    pub fn status(&self) -> TensionStatus {
        self.status
    }

    /// An active tension requires an identified owner: a principal or a
    /// (non-empty) role key.
    pub fn has_owner(&self) -> bool {
        self.owner_principal.is_some()
            || self
                .owner_role_key
                .as_deref()
                .is_some_and(|value| !value.is_empty())
    }

    fn step(
        &mut self,
        to: TensionStatus,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        actor.require_human()?;
        assert_reason(reason)?;
        let from = self.status;
        if !Tension::transition_allowed(from, to) {
            return Err(GovernanceError::InvalidTransition {
                from: from.as_str(),
                to: to.as_str(),
            });
        }
        // Ownership invariant: anything past `Draft`/`Rejected` needs a
        // recorded owner; nothing can act on an ownerless active tension.
        if !matches!(to, TensionStatus::Rejected) && !self.has_owner() {
            return Err(GovernanceError::InvalidInput(
                "active tension ownership requires a role or principal owner".to_owned(),
            ));
        }
        self.status = to;
        self.updated_at_ns = now_ns;
        Ok(())
    }

    fn transition_allowed(from: TensionStatus, to: TensionStatus) -> bool {
        matches!(
            (from, to),
            (TensionStatus::Draft, TensionStatus::Submitted)
                | (TensionStatus::Submitted, TensionStatus::Triaged)
                | (TensionStatus::Submitted, TensionStatus::Deferred)
                | (TensionStatus::Submitted, TensionStatus::Rejected)
                | (TensionStatus::Triaged, TensionStatus::InProgress)
                | (TensionStatus::Triaged, TensionStatus::Deferred)
                | (TensionStatus::Triaged, TensionStatus::Rejected)
                | (TensionStatus::InProgress, TensionStatus::Resolved)
                | (TensionStatus::InProgress, TensionStatus::Closed)
                | (TensionStatus::InProgress, TensionStatus::Deferred)
                | (TensionStatus::InProgress, TensionStatus::Rejected)
                | (TensionStatus::Deferred, TensionStatus::Triaged)
                | (TensionStatus::Deferred, TensionStatus::InProgress)
                | (TensionStatus::Deferred, TensionStatus::Rejected)
        )
    }

    /// `Draft -> Submitted`.
    pub fn submit(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(TensionStatus::Submitted, actor, now_ns, reason)
    }

    /// `Submitted -> Triaged`.
    pub fn triage(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(TensionStatus::Triaged, actor, now_ns, reason)
    }

    /// `Triaged -> InProgress`.
    pub fn start(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(TensionStatus::InProgress, actor, now_ns, reason)
    }

    /// `InProgress -> Resolved`, with a bounded resolution summary.
    pub fn resolve(
        &mut self,
        actor: &ActorContext,
        resolution_summary: &str,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        let summary = bounded(
            resolution_summary,
            "resolution_summary",
            MAX_TEXT_BYTES,
            false,
        )?;
        self.step(TensionStatus::Resolved, actor, now_ns, reason)?;
        self.resolution_summary = Some(summary);
        Ok(())
    }

    /// `InProgress -> Closed`, with a bounded resolution summary.
    pub fn close(
        &mut self,
        actor: &ActorContext,
        resolution_summary: &str,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        let summary = bounded(
            resolution_summary,
            "resolution_summary",
            MAX_TEXT_BYTES,
            false,
        )?;
        self.step(TensionStatus::Closed, actor, now_ns, reason)?;
        self.resolution_summary = Some(summary);
        Ok(())
    }

    /// `{Submitted, Triaged, InProgress} -> Deferred`, with `deferred_until`.
    pub fn defer(
        &mut self,
        actor: &ActorContext,
        deferred_until_ns: u64,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        if deferred_until_ns <= now_ns {
            return Err(GovernanceError::InvalidInput(
                "deferred_until must be in the future".to_owned(),
            ));
        }
        self.step(TensionStatus::Deferred, actor, now_ns, reason)?;
        self.deferred_until_ns = Some(deferred_until_ns);
        Ok(())
    }

    /// `Deferred -> Triaged`, provided the deferred-until time has passed.
    pub fn undefer(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        if let Some(deferred_until_ns) = self.deferred_until_ns {
            if deferred_until_ns > now_ns {
                return Err(GovernanceError::InvalidInput(
                    "deferred-until time has not passed".to_owned(),
                ));
            }
        }
        self.step(TensionStatus::Triaged, actor, now_ns, reason)?;
        self.deferred_until_ns = None;
        Ok(())
    }

    /// `-> Rejected`.
    pub fn reject(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(TensionStatus::Rejected, actor, now_ns, reason)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use candid::Principal;

    fn human(principal: u8) -> ActorContext {
        ActorContext::human(Principal::from_slice(&[principal, 0x11, 0x22, 0x33])).unwrap()
    }

    fn agent(principal: u8) -> ActorContext {
        ActorContext::agent(Principal::from_slice(&[principal, 0x11, 0x22, 0x33])).unwrap()
    }

    fn now() -> u64 {
        1_700_000_000_000_000_000
    }

    fn owner() -> Principal {
        Principal::from_slice(&[1, 0x11, 0x22, 0x33])
    }

    fn new_circle() -> Circle {
        Circle::new(
            "circle-0000000000000001",
            "Adelphi coordination",
            "Coordinate Adelphi harvests.",
            None,
            None,
            ScopeType::Organization,
            Some("org-0000000000000001".to_owned()),
            owner(),
            now(),
        )
        .unwrap()
    }

    #[test]
    fn circle_lifecycle_transitions_are_deterministic() {
        let mut circle = new_circle();
        assert_eq!(circle.status(), CircleStatus::Draft);

        circle.submit(&human(1), now(), "submit circle").unwrap();
        assert_eq!(circle.status(), CircleStatus::Submitted);

        circle
            .activate(&human(1), now(), "activate circle")
            .unwrap();
        assert_eq!(circle.status(), CircleStatus::Active);

        circle.suspend(&human(1), now(), "suspend circle").unwrap();
        assert_eq!(circle.status(), CircleStatus::Suspended);

        circle.retire(&human(1), now(), "retire circle").unwrap();
        assert_eq!(circle.status(), CircleStatus::Retired);
        assert_eq!(circle.retired_at_ns, Some(now()));
    }

    #[test]
    fn circle_rework_rejection_is_allowed_from_draft_or_submitted() {
        let mut circle = new_circle();
        circle.reject(&human(1), now(), "reject circle").unwrap();
        assert_eq!(circle.status(), CircleStatus::Rejected);

        let mut rework_circle = new_circle();
        rework_circle
            .submit(&human(1), now(), "submit circle")
            .unwrap();
        rework_circle
            .reject(&human(1), now(), "reject circle")
            .unwrap();
        assert_eq!(rework_circle.status(), CircleStatus::Rejected);
    }

    #[test]
    fn circle_activation_requires_a_purpose() {
        let mut circle = Circle::new(
            "circle-0000000000000002",
            "Empty circle",
            "  ",
            None,
            None,
            ScopeType::Location,
            None,
            owner(),
            now(),
        )
        .unwrap();
        circle.status = CircleStatus::Submitted;
        assert!(circle.activate(&human(1), now(), "activate").is_err());
    }

    #[test]
    fn circle_rejects_transitions_that_are_not_in_the_lifecycle() {
        let mut circle = new_circle();
        circle.submit(&human(1), now(), "submit circle").unwrap();
        circle.activate(&human(1), now(), "activate").unwrap();
        assert!(circle.retire(&human(1), now(), "retire").is_err());
    }

    #[test]
    fn agent_cannot_drive_governance_lifecycle() {
        let mut circle = new_circle();
        assert!(circle
            .submit(&agent(9), now(), "agent submits circle")
            .is_err());
    }

    #[test]
    fn bounded_strings_are_trimmed_and_capped() {
        assert!(Circle::new(
            "  circle  ",
            "Name",
            "Purpose",
            None,
            None,
            ScopeType::Network,
            None,
            owner(),
            now(),
        )
        .is_err());

        assert!(Circle::new(
            "a".repeat(MAX_KEY_BYTES + 1),
            "Name",
            "Purpose",
            None,
            None,
            ScopeType::Network,
            None,
            owner(),
            now(),
        )
        .is_err());
    }

    #[test]
    fn assignment_requires_human_approval_and_active_role() {
        let mut assignment = Assignment::new(
            "assignment-000000000000001",
            "role-0000000000000001",
            Principal::from_slice(&[2, 0x11, 0x22, 0x33]),
            AssignmentType::Primary,
            owner(),
            Some("Coordinate harvests.".to_owned()),
            Some(now()),
            Some(now() + 86_400_000_000_000),
            now(),
        )
        .unwrap();

        // Self-approval is rejected before any state change.
        assert_eq!(
            assignment.activate(
                &human(2),
                RoleStatus::Active,
                CircleStatus::Active,
                now(),
                "ok"
            ),
            Err(GovernanceError::SelfAssignmentApproval)
        );

        assignment.approved_by = Some(owner());
        assert!(assignment
            .activate(
                &human(1),
                RoleStatus::Draft,
                CircleStatus::Draft,
                now(),
                "ok"
            )
            .is_err());

        assert!(assignment
            .activate(
                &human(1),
                RoleStatus::Active,
                CircleStatus::Active,
                now(),
                "ok"
            )
            .is_ok());
        assert_eq!(assignment.status(), AssignmentStatus::Active);

        assignment.recusal_status = RecusalStatus::Recused;
        assert!(assignment
            .activate(
                &human(1),
                RoleStatus::Active,
                CircleStatus::Active,
                now(),
                "ok"
            )
            .is_err());

        assignment.recusal_status = RecusalStatus::Clear;
        assignment.status = AssignmentStatus::Proposed;
        assignment.effective_from_ns = Some(now());
        assignment.effective_until_ns = Some(now() + 86_400_000_000_000);
        assert!(assignment
            .activate(
                &human(1),
                RoleStatus::Active,
                CircleStatus::Active,
                now(),
                "ok"
            )
            .is_ok());
        assert_eq!(assignment.status(), AssignmentStatus::Active);
    }

    #[test]
    fn authority_domain_lifecycle_is_draft_active_retired() {
        let mut domain = AuthorityDomain::new(
            "domain-0000000000000001",
            "role-0000000000000001",
            "treasury",
            AuthorityLevel::Decide,
            true,
            now(),
        )
        .unwrap();

        domain
            .activate(&human(1), now(), "activate domain")
            .unwrap();
        assert_eq!(domain.status(), AuthorityDomainStatus::Active);

        domain.retire(&human(1), now(), "retire domain").unwrap();
        assert_eq!(domain.status(), AuthorityDomainStatus::Retired);
    }

    // --- Tension -------------------------------------------------------------

    fn tension_fixture(
        owner_principal: Option<Principal>,
        owner_role_key: Option<String>,
    ) -> Tension {
        Tension::new(
            "tension-0000000000001",
            "Circle purpose is stale",
            Some("The stated purpose no longer matches practice.".to_owned()),
            TensionType::Governance,
            3,
            4,
            owner_principal,
            owner_role_key,
            Principal::from_slice(&[9]),
            now(),
            vec![TensionLink {
                kind: TensionLinkKind::Circle,
                id: "circle-0000000000001".to_owned(),
            }],
        )
        .unwrap()
    }

    #[test]
    fn tension_validation_bounds_severity_urgency_keys_and_links() {
        let created_by = Principal::from_slice(&[1]);
        let base = || {
            Tension::new(
                "t1",
                "title",
                None,
                TensionType::Operational,
                3,
                3,
                None,
                None,
                created_by,
                now(),
                Vec::new(),
            )
        };
        assert!(base().is_ok());
        assert!(matches!(
            Tension::new(
                "t1",
                "title",
                None,
                TensionType::Operational,
                0,
                3,
                None,
                None,
                created_by,
                now(),
                Vec::new()
            ),
            Err(GovernanceError::InvalidInput(_))
        ));
        assert!(matches!(
            Tension::new(
                "t1",
                "title",
                None,
                TensionType::Operational,
                3,
                6,
                None,
                None,
                created_by,
                now(),
                Vec::new()
            ),
            Err(GovernanceError::InvalidInput(_))
        ));
        assert!(matches!(
            Tension::new(
                "",
                "title",
                None,
                TensionType::Operational,
                3,
                3,
                None,
                None,
                created_by,
                now(),
                Vec::new()
            ),
            Err(GovernanceError::InvalidInput(_))
        ));
        assert!(matches!(
            Tension::new(
                "t1",
                "",
                None,
                TensionType::Operational,
                3,
                3,
                None,
                None,
                created_by,
                now(),
                Vec::new()
            ),
            Err(GovernanceError::InvalidInput(_))
        ));
        let mut too_many_links = Vec::new();
        for _ in 0..MAX_LIST_LIMIT + 1 {
            too_many_links.push(TensionLink {
                kind: TensionLinkKind::Other,
                id: "x".to_owned(),
            });
        }
        assert!(matches!(
            Tension::new(
                "t1",
                "title",
                None,
                TensionType::Operational,
                3,
                3,
                None,
                None,
                created_by,
                now(),
                too_many_links
            ),
            Err(GovernanceError::InvalidInput(_))
        ));
    }

    #[test]
    fn tension_lifecycle_happy_path_and_transition_refusals() {
        let actor = human(1);
        let mut tension = tension_fixture(Some(Principal::from_slice(&[2])), None);

        assert_eq!(tension.status(), TensionStatus::Draft);
        // Illegal jumps are refused without state change.
        let before = tension.clone();
        assert!(matches!(
            tension.triage(&actor, now(), "skip submission"),
            Err(GovernanceError::InvalidTransition { .. })
        ));
        assert_eq!(tension, before);

        tension.submit(&actor, now(), "submit").unwrap();
        assert_eq!(tension.status(), TensionStatus::Submitted);
        tension.triage(&actor, now(), "triage").unwrap();
        assert_eq!(tension.status(), TensionStatus::Triaged);
        tension.start(&actor, now(), "start").unwrap();
        assert_eq!(tension.status(), TensionStatus::InProgress);
        tension
            .resolve(&actor, "Purpose clarified and adopted.", now(), "resolve")
            .unwrap();
        assert_eq!(tension.status(), TensionStatus::Resolved);
        assert_eq!(
            tension.resolution_summary.as_deref(),
            Some("Purpose clarified and adopted.")
        );
        // Terminal states do not move.
        assert!(tension.submit(&actor, now(), "reopen").is_err());
    }

    #[test]
    fn active_tension_ownership_requires_a_role_or_principal_owner() {
        let actor = human(1);

        // No owner at all: cannot advance.
        let mut no_owner = tension_fixture(None, None);
        assert!(!no_owner.has_owner());
        assert!(matches!(
            no_owner.submit(&actor, now(), "submit"),
            Err(GovernanceError::InvalidInput(_))
        ));

        // Empty role key is not an owner. (Construction rejects it; this
        // exercises `has_owner`'s own guard.)
        let mut empty_role = tension_fixture(None, None);
        empty_role.owner_role_key = Some(String::new());
        assert!(!empty_role.has_owner());
        assert!(empty_role.submit(&actor, now(), "submit").is_err());

        // A role owner alone suffices.
        let mut role_owner = tension_fixture(None, Some("steward".to_owned()));
        assert!(role_owner.has_owner());
        role_owner.submit(&actor, now(), "submit").unwrap();

        // A principal owner alone suffices.
        let mut principal_owner = tension_fixture(Some(Principal::from_slice(&[3])), None);
        assert!(principal_owner.has_owner());
        principal_owner.submit(&actor, now(), "submit").unwrap();

        // Anonymous cannot be an owner.
        assert!(matches!(
            Tension::new(
                "t1",
                "title",
                None,
                TensionType::Operational,
                3,
                3,
                Some(Principal::anonymous()),
                None,
                Principal::from_slice(&[1]),
                now(),
                Vec::new(),
            ),
            Err(GovernanceError::InvalidInput(_))
        ));
    }

    #[test]
    fn deferral_requires_a_deferred_until_time_and_blocks_until_it_passes() {
        let actor = human(1);
        let mut tension = tension_fixture(Some(Principal::from_slice(&[2])), None);
        let created = now();

        tension.submit(&actor, created, "submit").unwrap();
        tension.triage(&actor, created, "triage").unwrap();

        // deferred_until must be in the future.
        assert!(matches!(
            tension.defer(&actor, created, created, "defer"),
            Err(GovernanceError::InvalidInput(_))
        ));
        assert!(matches!(
            tension.defer(&actor, created + 1, created + 5, "defer with past until"),
            Err(GovernanceError::InvalidInput(_))
        ));
        // Failed attempts leave the tension un-deferred.
        assert_eq!(tension.status(), TensionStatus::Triaged);
        assert_eq!(tension.deferred_until_ns, None);

        let deferred_until = created + 1_000;
        tension
            .defer(&actor, deferred_until, created + 1, "defer")
            .unwrap();
        assert_eq!(tension.status(), TensionStatus::Deferred);
        assert_eq!(tension.deferred_until_ns, Some(deferred_until));

        // Cannot un-defer before the deferred-until time.
        assert!(matches!(
            tension.undefer(&actor, created + 500, "too early"),
            Err(GovernanceError::InvalidInput(_))
        ));
        tension.undefer(&actor, deferred_until + 1, "due").unwrap();
        assert_eq!(tension.status(), TensionStatus::Triaged);
        assert_eq!(tension.deferred_until_ns, None);
    }

    #[test]
    fn resolved_and_closed_require_a_resolution_summary() {
        let actor = human(1);

        let mut resolved = tension_fixture(Some(Principal::from_slice(&[2])), None);
        resolved.submit(&actor, now(), "submit").unwrap();
        resolved.triage(&actor, now(), "triage").unwrap();
        resolved.start(&actor, now(), "start").unwrap();
        assert!(matches!(
            resolved.resolve(&actor, "", now(), "resolve"),
            Err(GovernanceError::InvalidInput(_))
        ));
        assert_eq!(resolved.status(), TensionStatus::InProgress);
        assert_eq!(resolved.resolution_summary, None);

        let mut closed = tension_fixture(Some(Principal::from_slice(&[2])), None);
        closed.submit(&actor, now(), "submit").unwrap();
        closed.triage(&actor, now(), "triage").unwrap();
        closed.start(&actor, now(), "start").unwrap();
        assert!(matches!(
            closed.close(&actor, "", now(), "close"),
            Err(GovernanceError::InvalidInput(_))
        ));
        assert_eq!(closed.status(), TensionStatus::InProgress);

        closed
            .close(&actor, "No change needed.", now(), "close")
            .unwrap();
        assert_eq!(closed.status(), TensionStatus::Closed);
        assert_eq!(
            closed.resolution_summary.as_deref(),
            Some("No change needed.")
        );
    }

    #[test]
    fn rejection_requires_a_reason_and_a_legal_transition() {
        let actor = human(1);

        let mut tension = tension_fixture(Some(Principal::from_slice(&[2])), None);
        tension.submit(&actor, now(), "submit").unwrap();
        assert!(matches!(
            tension.reject(&actor, now(), ""),
            Err(GovernanceError::InvalidInput(_))
        ));
        assert_eq!(tension.status(), TensionStatus::Submitted);
        tension.reject(&actor, now(), "not actionable").unwrap();
        assert_eq!(tension.status(), TensionStatus::Rejected);

        // Rejected does not require an owner on its own, but the transition
        // into it from `Draft` is not on the lifecycle table.
        let mut unsubmitted = tension_fixture(None, None);
        assert!(matches!(
            unsubmitted.reject(&actor, now(), "drop"),
            Err(GovernanceError::InvalidTransition { .. })
        ));
    }
}
