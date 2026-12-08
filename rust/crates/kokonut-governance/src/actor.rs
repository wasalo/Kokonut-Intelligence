use candid::Principal;
use serde::{Deserialize, Serialize};

use crate::GovernanceError;

/// Closed actor type.
///
/// Authority is derived from the authenticated principal and from a separately
/// stored registry of circles, roles and assignments; a caller cannot supply its
/// own agent or authority marker. Agent callers are accepted here only so the
/// pure transition layer can reject agent-driven governance lifecycle and
/// decision transitions explicitly; the supervised-agent PR wires the local
/// task adapter that produces these contexts.
#[derive(Clone, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub enum ActorKind {
    Human,
    Agent,
}

/// The only actor context accepted by governance transition functions.
#[derive(Clone, Debug, Eq, PartialEq, candid::CandidType, Serialize, Deserialize)]
pub struct ActorContext {
    pub principal: Principal,
    pub kind: ActorKind,
}

impl ActorContext {
    pub fn human(principal: Principal) -> Result<Self, GovernanceError> {
        if principal == Principal::anonymous() {
            return Err(GovernanceError::Unauthorized);
        }
        Ok(Self {
            principal,
            kind: ActorKind::Human,
        })
    }

    pub fn agent(principal: Principal) -> Result<Self, GovernanceError> {
        if principal == Principal::anonymous() {
            return Err(GovernanceError::Unauthorized);
        }
        Ok(Self {
            principal,
            kind: ActorKind::Agent,
        })
    }

    /// Governance lifecycle transitions and human decisions are human-driven in
    /// this phase. An agent context fails closed here rather than silently
    /// becoming a governance actor.
    pub fn require_human(&self) -> Result<(), GovernanceError> {
        if self.kind != ActorKind::Human {
            return Err(GovernanceError::Unauthorized);
        }
        Ok(())
    }
}
