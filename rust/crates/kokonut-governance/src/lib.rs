//! Closed governance records and deterministic lifecycle transitions.
//!
//! This crate is deliberately independent of the canister runtime, stable
//! storage, RPC and UI. It owns the closed governance vocabulary, the typed
//! records and the pure transition functions that enforce lifecycle and
//! separation-of-duties invariants. Authorization decisions live in
//! `kokonut-policy`; this module decides what may transition and under which
//! conditions, not who is allowed to ask.

pub mod actor;
pub mod error;
pub mod model;
pub mod strategy;

pub use actor::{ActorContext, ActorKind};
pub use error::GovernanceError;
pub use model::{
    Assignment, AssignmentStatus, AssignmentType, AuthorityDomain, AuthorityDomainStatus,
    AuthorityLevel, Circle, CircleStatus, ObjectionStatus, ObjectionType, Proposal,
    ProposalApprovalGates, ProposalDecision, ProposalDecisionType, ProposalObjection,
    ProposalReview, ProposalStatus, ProposalType, RecusalStatus, ReviewStatus, ReviewType, Role,
    RoleStatus, ScopeType, Tension, TensionLink, TensionLinkKind, TensionStatus, TensionType,
};
pub use strategy::*;
