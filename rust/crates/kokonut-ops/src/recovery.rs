//! Controller custody, break-glass recovery, and ownership-transfer records.
//!
//! Records + independent approvals only. **No key custody, no private key,
//! no live controller transfer, no execution, no canister control.** High-risk
//! actions remain owner/controller-approved, expiring, revocable, scoped, and
//! auditable. The canister `RecoveryPolicy` in `kokonut-identity` remains the
//! evidence-access policy; this module models operational governance around it.

use candid::{CandidType, Principal};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum RecoveryAction {
    ReadEvidence,
    ReleaseEvidenceKey,
    TransferOwnership,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum RecoveryRequestStatus {
    Requested,
    Approved,
    Rejected,
    Revoked,
    Executed,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ControllerPolicy {
    pub policy_id: String,
    pub organization_id: String,
    pub controllers: Vec<Principal>,
    pub threshold: u8,
    pub recovery_principal: Principal,
    pub reason_digest: String,
    pub configured_by: Principal,
    pub configured_at_ns: u64,
    pub expires_at_ns: Option<u64>,
    pub revoked_at_ns: Option<u64>,
}

impl ControllerPolicy {
    pub fn checked(mut self) -> Result<Self, RecoveryError> {
        self.policy_id = id(&self.policy_id, "policy_id")?;
        self.organization_id = id(&self.organization_id, "organization_id")?;
        self.reason_digest = digest(&self.reason_digest, "reason_digest")?;
        if self.controllers.is_empty()
            || self.threshold == 0
            || usize::from(self.threshold) > self.controllers.len()
        {
            return Err(RecoveryError::InvalidInput(
                "controllers/threshold invalid".to_owned(),
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        for controller in &self.controllers {
            if controller == &Principal::anonymous() || !seen.insert(*controller) {
                return Err(RecoveryError::InvalidInput(
                    "duplicate or anonymous controller".to_owned(),
                ));
            }
        }
        if self.recovery_principal == Principal::anonymous()
            || self.configured_by == Principal::anonymous()
        {
            return Err(RecoveryError::InvalidInput(
                "recovery principal/configured_by must be real".to_owned(),
            ));
        }
        if self
            .expires_at_ns
            .is_some_and(|expires| expires <= self.configured_at_ns)
        {
            return Err(RecoveryError::InvalidInput(
                "expiry must be after configured_at".to_owned(),
            ));
        }
        if self.revoked_at_ns.is_some() {
            return Err(RecoveryError::InvalidInput(
                "new policy cannot be revoked".to_owned(),
            ));
        }
        Ok(self)
    }
    pub fn is_active_at(&self, now_ns: u64) -> bool {
        self.revoked_at_ns.is_none() && self.expires_at_ns.is_none_or(|expires| now_ns < expires)
    }
    pub fn can_approve(&self, principal: Principal, now_ns: u64) -> bool {
        self.is_active_at(now_ns) && self.controllers.contains(&principal)
    }
    pub fn revoke(&mut self, controller: Principal, now_ns: u64) -> Result<(), RecoveryError> {
        if !self.can_approve(controller, now_ns) {
            return Err(RecoveryError::Unauthorized);
        }
        self.revoked_at_ns = Some(now_ns);
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct BreakGlassRequest {
    pub request_id: String,
    pub organization_id: String,
    pub policy_id: String,
    pub case_digest: String,
    pub requested_by: Principal,
    pub approvals: Vec<Principal>,
    pub allowed_actions: Vec<RecoveryAction>,
    pub status: RecoveryRequestStatus,
    pub expires_at_ns: u64,
    pub created_at_ns: u64,
    pub decided_at_ns: Option<u64>,
    pub revoked_at_ns: Option<u64>,
}

impl BreakGlassRequest {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        request_id: String,
        organization_id: String,
        policy: &ControllerPolicy,
        case_digest: String,
        requested_by: Principal,
        allowed_actions: Vec<RecoveryAction>,
        expires_at_ns: u64,
        now_ns: u64,
    ) -> Result<Self, RecoveryError> {
        let request_id = id(&request_id, "request_id")?;
        let organization_id = id(&organization_id, "organization_id")?;
        let case_digest = digest(&case_digest, "case_digest")?;
        if requested_by == Principal::anonymous() {
            return Err(RecoveryError::Unauthorized);
        }
        if policy.organization_id != organization_id {
            return Err(RecoveryError::InvalidInput(
                "policy organization mismatch".to_owned(),
            ));
        }
        if allowed_actions.is_empty() {
            return Err(RecoveryError::InvalidInput(
                "allowed_actions must not be empty".to_owned(),
            ));
        }
        if expires_at_ns <= now_ns {
            return Err(RecoveryError::InvalidInput(
                "break-glass expiry must be in the future".to_owned(),
            ));
        }
        Ok(Self {
            request_id,
            organization_id,
            policy_id: policy.policy_id.clone(),
            case_digest,
            requested_by,
            approvals: Vec::new(),
            allowed_actions,
            status: RecoveryRequestStatus::Requested,
            expires_at_ns,
            created_at_ns: now_ns,
            decided_at_ns: None,
            revoked_at_ns: None,
        })
    }
    pub fn approve(
        &mut self,
        controller: Principal,
        policy: &ControllerPolicy,
        now_ns: u64,
    ) -> Result<(), RecoveryError> {
        if !policy.can_approve(controller, now_ns) || !self.is_active_at(now_ns) {
            return Err(RecoveryError::Unauthorized);
        }
        if controller == self.requested_by || self.approvals.contains(&controller) {
            return Err(RecoveryError::Unauthorized);
        }
        self.approvals.push(controller);
        if self.approvals.len() >= usize::from(policy.threshold) {
            self.status = RecoveryRequestStatus::Approved;
            self.decided_at_ns = Some(now_ns);
        }
        Ok(())
    }
    pub fn reject(
        &mut self,
        controller: Principal,
        policy: &ControllerPolicy,
        now_ns: u64,
    ) -> Result<(), RecoveryError> {
        if !policy.can_approve(controller, now_ns) || !self.is_active_at(now_ns) {
            return Err(RecoveryError::Unauthorized);
        }
        if controller == self.requested_by {
            return Err(RecoveryError::Unauthorized);
        }
        self.status = RecoveryRequestStatus::Rejected;
        self.decided_at_ns = Some(now_ns);
        Ok(())
    }
    pub fn revoke(
        &mut self,
        controller: Principal,
        policy: &ControllerPolicy,
        now_ns: u64,
    ) -> Result<(), RecoveryError> {
        if !policy.can_approve(controller, now_ns) {
            return Err(RecoveryError::Unauthorized);
        }
        self.status = RecoveryRequestStatus::Revoked;
        self.revoked_at_ns = Some(now_ns);
        Ok(())
    }
    pub fn is_active_at(&self, now_ns: u64) -> bool {
        self.status == RecoveryRequestStatus::Requested && now_ns < self.expires_at_ns
    }
    pub fn authorize(&self, action: RecoveryAction, now_ns: u64) -> Result<(), RecoveryError> {
        if self.status != RecoveryRequestStatus::Approved
            || !self.allowed_actions.contains(&action)
            || now_ns >= self.expires_at_ns
        {
            return Err(RecoveryError::Unauthorized);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct OwnershipTransferRequest {
    pub transfer_id: String,
    pub organization_id: String,
    pub current_owner: Principal,
    pub new_owner: Principal,
    pub reason_digest: String,
    pub requested_by: Principal,
    pub approvals: Vec<Principal>,
    pub status: RecoveryRequestStatus,
    pub expires_at_ns: u64,
    pub created_at_ns: u64,
    pub decided_at_ns: Option<u64>,
}

impl OwnershipTransferRequest {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        transfer_id: String,
        organization_id: String,
        current_owner: Principal,
        new_owner: Principal,
        reason_digest: String,
        requested_by: Principal,
        expires_at_ns: u64,
        now_ns: u64,
    ) -> Result<Self, RecoveryError> {
        if current_owner == Principal::anonymous()
            || new_owner == Principal::anonymous()
            || requested_by == Principal::anonymous()
            || current_owner == new_owner
        {
            return Err(RecoveryError::Unauthorized);
        }
        if expires_at_ns <= now_ns {
            return Err(RecoveryError::InvalidInput(
                "transfer expiry must be in the future".to_owned(),
            ));
        }
        Ok(Self {
            transfer_id: id(&transfer_id, "transfer_id")?,
            organization_id: id(&organization_id, "organization_id")?,
            current_owner,
            new_owner,
            reason_digest: digest(&reason_digest, "reason_digest")?,
            requested_by,
            approvals: Vec::new(),
            status: RecoveryRequestStatus::Requested,
            expires_at_ns,
            created_at_ns: now_ns,
            decided_at_ns: None,
        })
    }
    pub fn approve(
        &mut self,
        controller: Principal,
        policy: &ControllerPolicy,
        now_ns: u64,
    ) -> Result<(), RecoveryError> {
        if !policy.can_approve(controller, now_ns) || !self.is_active_at(now_ns) {
            return Err(RecoveryError::Unauthorized);
        }
        if controller == self.requested_by || self.approvals.contains(&controller) {
            return Err(RecoveryError::Unauthorized);
        }
        self.approvals.push(controller);
        if self.approvals.len() >= usize::from(policy.threshold) {
            self.status = RecoveryRequestStatus::Approved;
            self.decided_at_ns = Some(now_ns);
        }
        Ok(())
    }
    pub fn reject(
        &mut self,
        controller: Principal,
        policy: &ControllerPolicy,
        now_ns: u64,
    ) -> Result<(), RecoveryError> {
        if !policy.can_approve(controller, now_ns) || !self.is_active_at(now_ns) {
            return Err(RecoveryError::Unauthorized);
        }
        if controller == self.requested_by {
            return Err(RecoveryError::Unauthorized);
        }
        self.status = RecoveryRequestStatus::Rejected;
        self.decided_at_ns = Some(now_ns);
        Ok(())
    }
    pub fn is_active_at(&self, now_ns: u64) -> bool {
        self.status == RecoveryRequestStatus::Requested && now_ns < self.expires_at_ns
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RecoveryError {
    InvalidInput(String),
    Unauthorized,
}
impl RecoveryError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(m) => m.clone(),
            Self::Unauthorized => "recovery action unauthorized".to_owned(),
        }
    }
}
fn id(value: &str, field: &str) -> Result<String, RecoveryError> {
    let v = value.trim();
    if v.is_empty() || v.len() > 120 {
        return Err(RecoveryError::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn digest(value: &str, field: &str) -> Result<String, RecoveryError> {
    let v = value.trim();
    if v.len() != 64 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(RecoveryError::InvalidInput(format!(
            "{field} must be 64 hex characters"
        )));
    }
    Ok(v.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: u64 = 1_700_000_000_000_000_000;
    const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    fn principal(tag: u8) -> Principal {
        Principal::self_authenticating([tag])
    }
    fn policy_fixture() -> ControllerPolicy {
        ControllerPolicy {
            policy_id: "policy-1".into(),
            organization_id: "org-1".into(),
            controllers: vec![principal(1), principal(2), principal(3)],
            threshold: 2,
            recovery_principal: principal(9),
            reason_digest: HASH.into(),
            configured_by: principal(1),
            configured_at_ns: NOW,
            expires_at_ns: Some(NOW + 1_000),
            revoked_at_ns: None,
        }
        .checked()
        .unwrap()
    }
    #[test]
    fn controller_policy_threshold_expiry_revocation() {
        let mut policy = policy_fixture();
        assert!(policy.can_approve(principal(1), NOW + 1));
        assert!(!policy.can_approve(principal(8), NOW + 1));
        assert!(!policy.is_active_at(NOW + 1_000));
        policy.revoke(principal(2), NOW + 1).unwrap();
        assert!(!policy.is_active_at(NOW + 2));
        assert!(ControllerPolicy {
            threshold: 4,
            ..policy_fixture()
        }
        .checked()
        .is_err());
        assert!(ControllerPolicy {
            controllers: vec![principal(1), principal(1)],
            threshold: 1,
            ..policy_fixture()
        }
        .checked()
        .is_err());
    }
    #[test]
    fn break_glass_requires_threshold_independent_controllers_expiry_actions_and_revocation() {
        let policy = policy_fixture();
        let mut request = BreakGlassRequest::new(
            "request-1".into(),
            "org-1".into(),
            &policy,
            HASH.into(),
            principal(1),
            vec![
                RecoveryAction::ReadEvidence,
                RecoveryAction::ReleaseEvidenceKey,
            ],
            NOW + 100,
            NOW,
        )
        .unwrap();
        assert!(request
            .authorize(RecoveryAction::ReadEvidence, NOW + 1)
            .is_err());
        assert_eq!(
            request.approve(principal(1), &policy, NOW + 1),
            Err(RecoveryError::Unauthorized)
        );
        request.approve(principal(2), &policy, NOW + 1).unwrap();
        assert_eq!(request.status, RecoveryRequestStatus::Requested);
        request.approve(principal(3), &policy, NOW + 1).unwrap();
        assert_eq!(request.status, RecoveryRequestStatus::Approved);
        request
            .authorize(RecoveryAction::ReadEvidence, NOW + 2)
            .unwrap();
        assert_eq!(
            request.authorize(RecoveryAction::TransferOwnership, NOW + 2),
            Err(RecoveryError::Unauthorized)
        );
        assert_eq!(
            request.authorize(RecoveryAction::ReadEvidence, NOW + 100),
            Err(RecoveryError::Unauthorized)
        );
        let mut revoked = request.clone();
        revoked.revoke(principal(2), &policy, NOW + 3).unwrap();
        assert_eq!(
            revoked.authorize(RecoveryAction::ReadEvidence, NOW + 4),
            Err(RecoveryError::Unauthorized)
        );
    }
    #[test]
    fn ownership_transfer_requires_threshold_and_does_not_execute() {
        let policy = policy_fixture();
        let mut transfer = OwnershipTransferRequest::new(
            "transfer-1".into(),
            "org-1".into(),
            principal(4),
            principal(5),
            HASH.into(),
            principal(1),
            NOW + 100,
            NOW,
        )
        .unwrap();
        transfer.approve(principal(2), &policy, NOW + 1).unwrap();
        assert_eq!(transfer.status, RecoveryRequestStatus::Requested);
        transfer.approve(principal(3), &policy, NOW + 1).unwrap();
        assert_eq!(transfer.status, RecoveryRequestStatus::Approved);
        assert_eq!(transfer.decided_at_ns, Some(NOW + 1));
        assert_eq!(transfer.status, RecoveryRequestStatus::Approved);
    }
}
