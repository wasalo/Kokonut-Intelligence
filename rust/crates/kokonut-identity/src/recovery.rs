//! Controller-attested recovery for organization evidence and ownership.
//!
//! This is deliberately separate from ordinary membership. A recovery
//! principal receives read/key-release access only while a controller-approved
//! policy is active; ownership transfer is a separate controller action with
//! its own reason digest and audit event.

use candid::{CandidType, Principal};
use serde::{Deserialize, Serialize};

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RecoveryPolicy {
    pub organization_id: String,
    pub recovery_principal: Principal,
    /// SHA-256 of an off-chain recovery case/reference. The private case file
    /// itself does not belong in replicated canister state.
    pub reason_digest: String,
    pub configured_by: Principal,
    pub configured_at_ns: u64,
}
