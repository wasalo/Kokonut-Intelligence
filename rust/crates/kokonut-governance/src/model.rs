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

/// Closed proposal types. Free-form proposal categories are not authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum ProposalType {
    Process,
    Structure,
    Policy,
    Role,
    Technical,
    Resource,
    Other,
}

impl ProposalType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Process => "process",
            Self::Structure => "structure",
            Self::Policy => "policy",
            Self::Role => "role",
            Self::Technical => "technical",
            Self::Resource => "resource",
            Self::Other => "other",
        }
    }
}

/// Proposal lifecycle: `Draft -> Submitted -> InReview -> Approved ->
/// Implemented`, plus `Rejected`, `Superseded`, `Cancelled`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum ProposalStatus {
    Draft,
    Submitted,
    InReview,
    Approved,
    Implemented,
    Rejected,
    Superseded,
    Cancelled,
}

impl ProposalStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Submitted => "submitted",
            Self::InReview => "in_review",
            Self::Approved => "approved",
            Self::Implemented => "implemented",
            Self::Rejected => "rejected",
            Self::Superseded => "superseded",
            Self::Cancelled => "cancelled",
        }
    }
}

/// Closed objection types. Material, material-harm and consent objections
/// block approval while open.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum ObjectionType {
    Material,
    MaterialHarm,
    Consent,
    Process,
    Clarity,
    Other,
}

impl ObjectionType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Material => "material",
            Self::MaterialHarm => "material_harm",
            Self::Consent => "consent",
            Self::Process => "process",
            Self::Clarity => "clarity",
            Self::Other => "other",
        }
    }

    pub fn blocks_approval(self) -> bool {
        matches!(self, Self::Material | Self::MaterialHarm | Self::Consent)
    }
}

/// Closed objection states. `Resolved`/`Withdrawn` do not block; `Open` can.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum ObjectionStatus {
    Open,
    Resolved,
    Withdrawn,
    Rejected,
}

impl ObjectionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Resolved => "resolved",
            Self::Withdrawn => "withdrawn",
            Self::Rejected => "rejected",
        }
    }
}

/// Closed review types. `Harm` + `Minority` are independently required when
/// listed in `Proposal::required_reviews`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum ReviewType {
    Harm,
    Minority,
    Domain,
    Process,
    Other,
}

impl ReviewType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Harm => "harm",
            Self::Minority => "minority",
            Self::Domain => "domain",
            Self::Process => "process",
            Self::Other => "other",
        }
    }
}

/// Closed review outcome states.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum ReviewStatus {
    Pending,
    Satisfied,
    Rejected,
}

impl ReviewStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Satisfied => "satisfied",
            Self::Rejected => "rejected",
        }
    }
}

/// Closed decision-history kinds, append-only.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum ProposalDecisionType {
    Created,
    Submitted,
    ReviewStarted,
    Approved,
    Rejected,
    Implemented,
    Superseded,
    Cancelled,
    ObjectionRaised,
    ObjectionResolved,
    ObjectionWithdrawn,
    ReviewRecorded,
}

impl ProposalDecisionType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Submitted => "submitted",
            Self::ReviewStarted => "review_started",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Implemented => "implemented",
            Self::Superseded => "superseded",
            Self::Cancelled => "cancelled",
            Self::ObjectionRaised => "objection_raised",
            Self::ObjectionResolved => "objection_resolved",
            Self::ObjectionWithdrawn => "objection_withdrawn",
            Self::ReviewRecorded => "review_recorded",
        }
    }
}

/// Gate snapshot for `Proposal::approve` / `implement`. The canister computes
/// it from durable objections + reviews; the pure kernel re-checks it.
#[derive(Clone, Copy, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub struct ProposalApprovalGates {
    pub has_open_material_objection: bool,
    pub has_open_material_harm_objection: bool,
    pub has_open_consent_objection: bool,
    pub required_reviews_unresolved: bool,
}

impl ProposalApprovalGates {
    pub fn blocks_approval(self) -> bool {
        self.has_open_material_objection
            || self.has_open_material_harm_objection
            || self.has_open_consent_objection
            || self.required_reviews_unresolved
    }
}

/// A bounded governance proposal.
#[derive(Clone, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub struct Proposal {
    pub proposal_key: String,
    pub title: String,
    pub description: Option<String>,
    pub proposal_type: ProposalType,
    pub status: ProposalStatus,
    pub proposed_by: Principal,
    pub circle_key: Option<String>,
    pub role_key: Option<String>,
    pub source_tension_key: Option<String>,
    /// Bounded required independent reviews (e.g. `Harm`, `Minority`); both
    /// harm and minority reviews are separate records when required.
    pub required_reviews: Vec<ReviewType>,
    pub approved_by: Option<Principal>,
    pub implementation_summary: Option<String>,
    pub implementation_reference: Option<String>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}

impl Proposal {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        proposal_key: impl Into<String>,
        title: impl Into<String>,
        description: Option<String>,
        proposal_type: ProposalType,
        proposed_by: Principal,
        circle_key: Option<String>,
        role_key: Option<String>,
        source_tension_key: Option<String>,
        required_reviews: Vec<ReviewType>,
        created_at_ns: u64,
    ) -> Result<Self, GovernanceError> {
        let proposal_key = bounded(&proposal_key.into(), "proposal_key", MAX_KEY_BYTES, false)?;
        let title = bounded(&title.into(), "title", MAX_NAME_BYTES, false)?;
        let description = bounded_optional(description, "description", MAX_TEXT_BYTES)?;
        let proposed_by = bounded_principal(proposed_by, "proposed_by")?;
        let circle_key = bounded_optional(circle_key, "circle_key", MAX_KEY_BYTES)?;
        let role_key = bounded_optional(role_key, "role_key", MAX_KEY_BYTES)?;
        let source_tension_key =
            bounded_optional(source_tension_key, "source_tension_key", MAX_KEY_BYTES)?;
        if required_reviews.len() > MAX_LIST_LIMIT {
            return Err(GovernanceError::InvalidInput(
                "too many required reviews".to_owned(),
            ));
        }
        let mut checked_reviews: Vec<ReviewType> = Vec::with_capacity(required_reviews.len());
        for review_type in required_reviews {
            if !checked_reviews.contains(&review_type) {
                checked_reviews.push(review_type);
            }
        }

        Ok(Self {
            proposal_key,
            title,
            description,
            proposal_type,
            status: ProposalStatus::Draft,
            proposed_by,
            circle_key,
            role_key,
            source_tension_key,
            required_reviews: checked_reviews,
            approved_by: None,
            implementation_summary: None,
            implementation_reference: None,
            created_at_ns,
            updated_at_ns: created_at_ns,
        })
    }

    pub fn status(&self) -> ProposalStatus {
        self.status
    }

    fn step(
        &mut self,
        to: ProposalStatus,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        actor.require_human()?;
        assert_reason(reason)?;
        let from = self.status;
        if !Proposal::transition_allowed(from, to) {
            return Err(GovernanceError::InvalidTransition {
                from: from.as_str(),
                to: to.as_str(),
            });
        }
        self.status = to;
        self.updated_at_ns = now_ns;
        Ok(())
    }

    fn transition_allowed(from: ProposalStatus, to: ProposalStatus) -> bool {
        use ProposalStatus::*;
        match to {
            Submitted => matches!(from, Draft),
            InReview => matches!(from, Submitted),
            Approved => matches!(from, InReview),
            Rejected => matches!(from, Submitted | InReview),
            Implemented => matches!(from, Approved),
            Superseded => matches!(from, Draft | Submitted | InReview | Approved),
            Cancelled => matches!(from, Draft | Submitted | InReview | Approved),
            _ => false,
        }
    }

    /// `Draft -> Submitted`.
    pub fn submit(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(ProposalStatus::Submitted, actor, now_ns, reason)
    }

    /// `Submitted -> InReview`. Creator/proposer cannot review own record.
    pub fn start_review(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        if actor.principal == self.proposed_by {
            return Err(GovernanceError::Unauthorized);
        }
        self.step(ProposalStatus::InReview, actor, now_ns, reason)
    }

    /// `InReview -> Approved`, gated on objections + required reviews +
    /// independent human approval. Creator/proposer cannot approve own record.
    pub fn approve(
        &mut self,
        actor: &ActorContext,
        gates: ProposalApprovalGates,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        if actor.principal == self.proposed_by {
            return Err(GovernanceError::Unauthorized);
        }
        if gates.has_open_material_objection {
            return Err(GovernanceError::InvalidInput(
                "a material objection remains open".to_owned(),
            ));
        }
        if gates.has_open_material_harm_objection {
            return Err(GovernanceError::InvalidInput(
                "a material-harm objection remains open".to_owned(),
            ));
        }
        if gates.has_open_consent_objection {
            return Err(GovernanceError::InvalidInput(
                "a consent objection remains open".to_owned(),
            ));
        }
        if gates.required_reviews_unresolved {
            return Err(GovernanceError::InvalidInput(
                "required harm or minority reviews are unresolved".to_owned(),
            ));
        }
        self.step(ProposalStatus::Approved, actor, now_ns, reason)?;
        self.approved_by = Some(actor.principal);
        Ok(())
    }

    /// `Submitted/InReview -> Rejected`.
    pub fn reject(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(ProposalStatus::Rejected, actor, now_ns, reason)
    }

    /// `Approved -> Implemented`; requires recorded human approval, a bounded
    /// implementation summary + reference, and re-checks objection/review
    /// gates. Creator/proposer cannot implement own approval; `implemented`
    /// requires an identified independent approver already recorded.
    pub fn implement(
        &mut self,
        actor: &ActorContext,
        gates: ProposalApprovalGates,
        implementation_summary: &str,
        implementation_reference: &str,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        let summary = bounded(
            implementation_summary,
            "implementation_summary",
            MAX_TEXT_BYTES,
            false,
        )?;
        let reference = bounded(
            implementation_reference,
            "implementation_reference",
            MAX_KEY_BYTES,
            false,
        )?;
        if self.approved_by.is_none() {
            return Err(GovernanceError::InvalidInput(
                "implemented proposals require a human approval".to_owned(),
            ));
        }
        if gates.blocks_approval() {
            return Err(GovernanceError::InvalidInput(
                "material objections or required reviews block implementation".to_owned(),
            ));
        }
        self.step(ProposalStatus::Implemented, actor, now_ns, reason)?;
        self.implementation_summary = Some(summary);
        self.implementation_reference = Some(reference);
        Ok(())
    }

    /// `Draft/Submitted/InReview/Approved -> Superseded`.
    pub fn supersede(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(ProposalStatus::Superseded, actor, now_ns, reason)
    }

    /// `Draft/Submitted/InReview/Approved -> Cancelled`.
    pub fn cancel(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        self.step(ProposalStatus::Cancelled, actor, now_ns, reason)
    }
}

/// An objection raised against a proposal. Bounded; append-only provenance.
#[derive(Clone, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub struct ProposalObjection {
    pub objection_key: String,
    pub proposal_key: String,
    pub objector: Principal,
    pub objection_type: ObjectionType,
    pub status: ObjectionStatus,
    pub reason: String,
    pub evidence: Vec<String>,
    pub resolution_summary: Option<String>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}

impl ProposalObjection {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        objection_key: impl Into<String>,
        proposal_key: impl Into<String>,
        objector: Principal,
        objection_type: ObjectionType,
        reason: impl Into<String>,
        evidence: Vec<String>,
        created_at_ns: u64,
    ) -> Result<Self, GovernanceError> {
        let objection_key = bounded(&objection_key.into(), "objection_key", MAX_KEY_BYTES, false)?;
        let proposal_key = bounded(&proposal_key.into(), "proposal_key", MAX_KEY_BYTES, false)?;
        let objector = bounded_principal(objector, "objector")?;
        let reason = bounded(&reason.into(), "reason", MAX_TEXT_BYTES, false)?;
        let evidence = checked_evidence(evidence)?;

        Ok(Self {
            objection_key,
            proposal_key,
            objector,
            objection_type,
            status: ObjectionStatus::Open,
            reason,
            evidence,
            resolution_summary: None,
            created_at_ns,
            updated_at_ns: created_at_ns,
        })
    }

    /// `Open -> Resolved`, with bounded resolution summary. The objector or
    /// an independent reviewer (authorized at canister) can resolve; the
    /// proposer cannot clear a material objection for themselves.
    pub fn resolve(
        &mut self,
        actor: &ActorContext,
        proposal_proposed_by: Principal,
        resolution_summary: &str,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        actor.require_human()?;
        assert_reason(reason)?;
        if actor.principal == proposal_proposed_by {
            return Err(GovernanceError::Unauthorized);
        }
        let summary = bounded(
            resolution_summary,
            "resolution_summary",
            MAX_TEXT_BYTES,
            false,
        )?;
        if self.status != ObjectionStatus::Open {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: ObjectionStatus::Resolved.as_str(),
            });
        }
        self.status = ObjectionStatus::Resolved;
        self.resolution_summary = Some(summary);
        self.updated_at_ns = now_ns;
        Ok(())
    }

    /// `Open -> Withdrawn`. Only the objector may withdraw their objection.
    pub fn withdraw(
        &mut self,
        actor: &ActorContext,
        now_ns: u64,
        reason: &str,
    ) -> Result<(), GovernanceError> {
        actor.require_human()?;
        assert_reason(reason)?;
        if actor.principal != self.objector {
            return Err(GovernanceError::Unauthorized);
        }
        if self.status != ObjectionStatus::Open {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: ObjectionStatus::Withdrawn.as_str(),
            });
        }
        self.status = ObjectionStatus::Withdrawn;
        self.updated_at_ns = now_ns;
        Ok(())
    }
}

/// An independent review record against a proposal.
#[derive(Clone, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub struct ProposalReview {
    pub review_key: String,
    pub proposal_key: String,
    pub reviewer: Principal,
    pub review_type: ReviewType,
    pub status: ReviewStatus,
    pub reason: String,
    pub evidence: Vec<String>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}

impl ProposalReview {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        review_key: impl Into<String>,
        proposal_key: impl Into<String>,
        reviewer: Principal,
        review_type: ReviewType,
        status: ReviewStatus,
        reason: impl Into<String>,
        evidence: Vec<String>,
        created_at_ns: u64,
    ) -> Result<Self, GovernanceError> {
        let review_key = bounded(&review_key.into(), "review_key", MAX_KEY_BYTES, false)?;
        let proposal_key = bounded(&proposal_key.into(), "proposal_key", MAX_KEY_BYTES, false)?;
        let reviewer = bounded_principal(reviewer, "reviewer")?;
        let reason = bounded(&reason.into(), "reason", MAX_TEXT_BYTES, false)?;
        let evidence = checked_evidence(evidence)?;

        Ok(Self {
            review_key,
            proposal_key,
            reviewer,
            review_type,
            status,
            reason,
            evidence,
            created_at_ns,
            updated_at_ns: created_at_ns,
        })
    }
}

fn checked_evidence(evidence: Vec<String>) -> Result<Vec<String>, GovernanceError> {
    if evidence.len() > MAX_LIST_LIMIT {
        return Err(GovernanceError::InvalidInput(
            "too many evidence references".to_owned(),
        ));
    }
    let mut checked = Vec::with_capacity(evidence.len());
    for item in evidence {
        checked.push(bounded(&item, "evidence", MAX_KEY_BYTES, false)?);
    }
    Ok(checked)
}

/// One append-only decision-history record: actor, reason, evidence,
/// timestamp. Never mutated or removed.
#[derive(Clone, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub struct ProposalDecision {
    pub decision_key: String,
    pub proposal_key: String,
    pub decision_type: ProposalDecisionType,
    pub actor: Principal,
    pub reason: String,
    pub evidence: Vec<String>,
    pub occurred_at_ns: u64,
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

    // --- Proposals -------------------------------------------------------------

    fn proposal_fixture(required_reviews: Vec<ReviewType>) -> Proposal {
        Proposal::new(
            "proposal-0000000000001",
            "Clarify circle purpose",
            Some("Clarify the stated purpose.".to_owned()),
            ProposalType::Structure,
            human(1).principal,
            Some("agri-circle".to_owned()),
            Some("steward".to_owned()),
            Some("tension-0000000000001".to_owned()),
            required_reviews,
            now(),
        )
        .unwrap()
    }

    fn clear_gates() -> ProposalApprovalGates {
        ProposalApprovalGates {
            has_open_material_objection: false,
            has_open_material_harm_objection: false,
            has_open_consent_objection: false,
            required_reviews_unresolved: false,
        }
    }

    fn proposal_to_in_review(required_reviews: Vec<ReviewType>, reviewer: u8) -> Proposal {
        let mut proposal = proposal_fixture(required_reviews);
        let actor = human(1); // proposer
        proposal.submit(&actor, now(), "submit").unwrap();
        let reviewer = human(reviewer);
        proposal.start_review(&reviewer, now(), "review").unwrap();
        proposal
    }

    #[test]
    fn proposal_lifecycle_draft_submitted_in_review_approved_implemented() {
        let mut proposal = proposal_to_in_review(vec![ReviewType::Harm, ReviewType::Minority], 2);
        let approver = human(2);
        proposal
            .approve(&approver, clear_gates(), now(), "approve")
            .unwrap();
        assert_eq!(proposal.status(), ProposalStatus::Approved);
        assert_eq!(proposal.approved_by, Some(approver.principal));
        proposal
            .implement(
                &approver,
                clear_gates(),
                "Circle purpose updated.",
                "circle-purpose-v2",
                now(),
                "implement",
            )
            .unwrap();
        assert_eq!(proposal.status(), ProposalStatus::Implemented);
        assert_eq!(
            proposal.implementation_summary.as_deref(),
            Some("Circle purpose updated.")
        );
        assert_eq!(
            proposal.implementation_reference.as_deref(),
            Some("circle-purpose-v2")
        );
        // Terminal.
        assert!(proposal.cancel(&approver, now(), "too late").is_err());
    }

    #[test]
    fn proposer_cannot_review_or_approve_the_same_record() {
        let mut proposal = proposal_fixture(Vec::new());
        let proposer = human(1);
        proposal.submit(&proposer, now(), "submit").unwrap();
        assert!(matches!(
            proposal.start_review(&proposer, now(), "self review"),
            Err(GovernanceError::Unauthorized)
        ));
        // Move into review by an independent reviewer.
        let reviewer = human(2);
        proposal.start_review(&reviewer, now(), "review").unwrap();
        assert!(matches!(
            proposal.approve(&proposer, clear_gates(), now(), "self approval"),
            Err(GovernanceError::Unauthorized)
        ));
    }

    #[test]
    fn material_objections_block_approval() {
        let mut proposal = proposal_to_in_review(Vec::new(), 2);
        let reviewer = human(2);
        let blocked = ProposalApprovalGates {
            has_open_material_objection: true,
            ..clear_gates()
        };
        assert!(matches!(
            proposal.approve(&reviewer, blocked, now(), "approve"),
            Err(GovernanceError::InvalidInput(msg)) if msg.contains("material objection")
        ));
        assert_eq!(proposal.status(), ProposalStatus::InReview);
    }

    #[test]
    fn material_harm_and_consent_objections_block_approval() {
        let mut proposal = proposal_to_in_review(Vec::new(), 2);
        let reviewer = human(2);
        let harm = ProposalApprovalGates {
            has_open_material_harm_objection: true,
            ..clear_gates()
        };
        assert!(matches!(
            proposal.approve(&reviewer, harm, now(), "approve"),
            Err(GovernanceError::InvalidInput(msg)) if msg.contains("material-harm")
        ));
        let consent = ProposalApprovalGates {
            has_open_consent_objection: true,
            ..clear_gates()
        };
        assert!(matches!(
            proposal.approve(&reviewer, consent, now(), "approve"),
            Err(GovernanceError::InvalidInput(msg)) if msg.contains("consent")
        ));
    }

    #[test]
    fn required_harm_and_minority_reviews_block_approval() {
        let mut proposal = proposal_to_in_review(vec![ReviewType::Harm, ReviewType::Minority], 2);
        let reviewer = human(2);
        let unresolved = ProposalApprovalGates {
            required_reviews_unresolved: true,
            ..clear_gates()
        };
        assert!(matches!(
            proposal.approve(&reviewer, unresolved, now(), "approve"),
            Err(GovernanceError::InvalidInput(msg)) if msg.contains("harm or minority reviews")
        ));
        // Required reviews listed are checked; unknown review types in a full
        // proposal list would need satisfaction. Canister computes the flag.
    }

    #[test]
    fn implemented_requires_human_approval_summary_and_reference() {
        let mut proposal = proposal_to_in_review(Vec::new(), 2);
        let reviewer = human(2);
        proposal
            .approve(&reviewer, clear_gates(), now(), "approve")
            .unwrap();
        assert!(matches!(
            proposal.implement(&reviewer, clear_gates(), "", "ref", now(), "implement"),
            Err(GovernanceError::InvalidInput(_))
        ));
        assert!(matches!(
            proposal.implement(&reviewer, clear_gates(), "summary", "", now(), "implement"),
            Err(GovernanceError::InvalidInput(_))
        ));
        let blocked = ProposalApprovalGates {
            has_open_consent_objection: true,
            ..clear_gates()
        };
        assert!(matches!(
            proposal.implement(&reviewer, blocked, "summary", "ref", now(), "implement"),
            Err(GovernanceError::InvalidInput(_))
        ));
        assert_eq!(proposal.status(), ProposalStatus::Approved);
    }

    #[test]
    fn implemented_requires_human_approval_recorded() {
        // Construct an Approved proposal without an approver recorded (not
        // reachable through `approve`, which always records it); `implement`
        // still refuses.
        let mut proposal = proposal_to_in_review(Vec::new(), 2);
        let reviewer = human(2);
        proposal
            .approve(&reviewer, clear_gates(), now(), "approve")
            .unwrap();
        proposal.approved_by = None;
        assert!(matches!(
            proposal.implement(&reviewer, clear_gates(), "summary", "ref", now(), "implement"),
            Err(GovernanceError::InvalidInput(msg)) if msg.contains("human approval")
        ));
    }

    #[test]
    fn proposal_rejected_superseded_and_cancelled() {
        let reviewer = human(2);

        let mut rejected = proposal_fixture(Vec::new());
        rejected.submit(&human(1), now(), "submit").unwrap();
        rejected.start_review(&reviewer, now(), "review").unwrap();
        rejected.reject(&reviewer, now(), "not aligned").unwrap();
        assert_eq!(rejected.status(), ProposalStatus::Rejected);

        let mut superseded = proposal_fixture(Vec::new());
        superseded
            .supersede(&human(1), now(), "superseded by newer")
            .unwrap();
        assert_eq!(superseded.status(), ProposalStatus::Superseded);

        let mut cancelled = proposal_fixture(Vec::new());
        cancelled.cancel(&human(1), now(), "withdrawn").unwrap();
        assert_eq!(cancelled.status(), ProposalStatus::Cancelled);
    }

    #[test]
    fn proposal_validation_and_objection_types() {
        let created_by = human(1).principal;
        assert!(Proposal::new(
            "",
            "title",
            None,
            ProposalType::Process,
            created_by,
            None,
            None,
            None,
            Vec::new(),
            now()
        )
        .is_err());
        assert!(Proposal::new(
            "p1",
            "",
            None,
            ProposalType::Process,
            created_by,
            None,
            None,
            None,
            Vec::new(),
            now()
        )
        .is_err());
        // Duplicate required reviews are de-duplicated.
        let proposal = Proposal::new(
            "p1",
            "title",
            None,
            ProposalType::Process,
            created_by,
            None,
            None,
            None,
            vec![ReviewType::Harm, ReviewType::Harm, ReviewType::Minority],
            now(),
        )
        .unwrap();
        assert_eq!(
            proposal.required_reviews,
            vec![ReviewType::Harm, ReviewType::Minority]
        );

        assert!(ObjectionType::Material.blocks_approval());
        assert!(ObjectionType::MaterialHarm.blocks_approval());
        assert!(ObjectionType::Consent.blocks_approval());
        assert!(!ObjectionType::Process.blocks_approval());
    }

    #[test]
    fn objection_creation_validation() {
        let objector = human(2).principal;
        assert!(ProposalObjection::new(
            "o1",
            "p1",
            objector,
            ObjectionType::MaterialHarm,
            "harm",
            vec!["evidence-1".to_owned()],
            now(),
        )
        .is_ok());
        assert!(matches!(
            ProposalObjection::new(
                "o1",
                "p1",
                objector,
                ObjectionType::Consent,
                "",
                Vec::new(),
                now()
            ),
            Err(GovernanceError::InvalidInput(_))
        ));
    }

    #[test]
    fn objection_resolve_requires_reason_summary_and_independent_actor() {
        let mut objection = ProposalObjection::new(
            "o1",
            "p1",
            human(2).principal,
            ObjectionType::Material,
            "material issue",
            Vec::new(),
            now(),
        )
        .unwrap();
        let proposer = human(1);
        let independent = human(3);
        let proposer_principal = human(1).principal;
        assert!(matches!(
            objection.resolve(&independent, proposer_principal, "fixed", now(), ""),
            Err(GovernanceError::InvalidInput(_))
        ));
        assert!(matches!(
            objection.resolve(&independent, proposer_principal, "", now(), "reason"),
            Err(GovernanceError::InvalidInput(_))
        ));
        // The proposer cannot clear objections on their own proposal.
        assert!(matches!(
            objection.resolve(&proposer, proposer_principal, "fixed", now(), "reason"),
            Err(GovernanceError::Unauthorized)
        ));
        objection
            .resolve(&independent, proposer_principal, "fixed", now(), "reason")
            .unwrap();
        assert_eq!(objection.status, ObjectionStatus::Resolved);
        assert_eq!(objection.resolution_summary.as_deref(), Some("fixed"));
    }

    #[test]
    fn objection_withdraw_requires_the_objector() {
        let objector = human(2);
        let mut objection = ProposalObjection::new(
            "o1",
            "p1",
            objector.principal,
            ObjectionType::Clarity,
            "unclear",
            Vec::new(),
            now(),
        )
        .unwrap();
        assert!(matches!(
            objection.withdraw(&human(3), now(), "withdraw"),
            Err(GovernanceError::Unauthorized)
        ));
        objection.withdraw(&objector, now(), "withdrawn").unwrap();
        assert_eq!(objection.status, ObjectionStatus::Withdrawn);
    }

    #[test]
    fn review_creation_and_types() {
        let review = ProposalReview::new(
            "review-1",
            "p1",
            human(2).principal,
            ReviewType::Harm,
            ReviewStatus::Satisfied,
            "no harm found",
            vec!["assessment-1".to_owned()],
            now(),
        )
        .unwrap();
        assert_eq!(review.review_type, ReviewType::Harm);
        assert_eq!(review.status, ReviewStatus::Satisfied);
        assert_eq!(review.reviewer, human(2).principal);
    }
}
