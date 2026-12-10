//! Cycle/resource budgets, alerts, and owner-gated top-up requests.
//!
//! Thresholds and limits are **inputs**, not invented defaults. No network,
//! no auto top-up, no cycles ledger, no canister control, no production.

pub mod recovery;
pub use recovery::*;

use candid::CandidType;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum ResourceKind {
    Cycles,
    StablePages,
    Instructions,
    StorageBytes,
}
impl ResourceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cycles => "cycles",
            Self::StablePages => "stable_pages",
            Self::Instructions => "instructions",
            Self::StorageBytes => "storage_bytes",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ResourceBudget {
    pub budget_id: String,
    pub resource: ResourceKind,
    pub warning_basis_points: u32,
    pub limit: u64,
    pub source_record: String,
    pub source_version: u32,
}
impl ResourceBudget {
    pub fn checked(mut self) -> Result<Self, OpsError> {
        self.budget_id = id(&self.budget_id, "budget_id")?;
        self.source_record = id(&self.source_record, "source_record")?;
        if self.warning_basis_points == 0 || self.warning_basis_points > 10_000 {
            return Err(OpsError::InvalidInput(
                "warning_basis_points must be 1..=10000".to_owned(),
            ));
        }
        if self.limit == 0 {
            return Err(OpsError::InvalidInput(
                "limit must be at least 1".to_owned(),
            ));
        }
        if self.source_version == 0 {
            return Err(OpsError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        Ok(self)
    }
    pub fn evaluate(&self, usage: u64) -> ResourceAlert {
        let warning =
            (self.limit as u128).saturating_mul(self.warning_basis_points as u128) / 10_000;
        let usage = usage as u128;
        let level = if usage >= self.limit as u128 {
            AlertLevel::Critical
        } else if usage >= warning {
            AlertLevel::Warning
        } else {
            AlertLevel::Ok
        };
        ResourceAlert {
            budget_id: self.budget_id.clone(),
            resource: self.resource,
            level,
            usage: usage as u64,
            limit: self.limit,
            warning_threshold: warning.min(u64::MAX as u128) as u64,
            source_record: self.source_record.clone(),
            source_version: self.source_version,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum AlertLevel {
    Ok,
    Warning,
    Critical,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ResourceAlert {
    pub budget_id: String,
    pub resource: ResourceKind,
    pub level: AlertLevel,
    pub usage: u64,
    pub limit: u64,
    pub warning_threshold: u64,
    pub source_record: String,
    pub source_version: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct WorkloadSample {
    pub sample_id: String,
    pub operations: u64,
    pub cycles: u64,
    pub instructions: u64,
    pub stable_pages_delta: u64,
    pub duration_ns: u64,
    pub source_record: String,
    pub source_version: u32,
}
impl WorkloadSample {
    pub fn checked(mut self) -> Result<Self, OpsError> {
        self.sample_id = id(&self.sample_id, "sample_id")?;
        self.source_record = id(&self.source_record, "source_record")?;
        if self.operations == 0 {
            return Err(OpsError::InvalidInput(
                "operations must be at least 1".to_owned(),
            ));
        }
        if self.duration_ns == 0 {
            return Err(OpsError::InvalidInput(
                "duration_ns must be at least 1".to_owned(),
            ));
        }
        if self.source_version == 0 {
            return Err(OpsError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        Ok(self)
    }
    pub fn cycles_per_operation(&self) -> u64 {
        self.cycles / self.operations
    }
    pub fn instructions_per_operation(&self) -> u64 {
        self.instructions / self.operations
    }
    pub fn stable_pages_per_operation(&self) -> u64 {
        self.stable_pages_delta / self.operations
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct TopUpPolicy {
    pub policy_id: String,
    pub allowed_canisters: Vec<String>,
    pub min_amount: u64,
    pub max_amount: u64,
    pub cooldown_ns: u64,
}
impl TopUpPolicy {
    pub fn checked(mut self) -> Result<Self, OpsError> {
        self.policy_id = id(&self.policy_id, "policy_id")?;
        if self.allowed_canisters.is_empty() {
            return Err(OpsError::InvalidInput(
                "allowed_canisters must not be empty".to_owned(),
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut canisters = Vec::new();
        for canister in self.allowed_canisters {
            let canister = id(&canister, "canister")?;
            if !seen.insert(canister.clone()) {
                return Err(OpsError::InvalidInput("duplicate canister".to_owned()));
            }
            canisters.push(canister);
        }
        self.allowed_canisters = canisters;
        if self.min_amount == 0 || self.max_amount < self.min_amount {
            return Err(OpsError::InvalidInput("invalid min/max amount".to_owned()));
        }
        Ok(self)
    }
    pub fn permits(
        &self,
        canister: &str,
        amount: u64,
        last_top_up_ns: Option<u64>,
        now_ns: u64,
    ) -> bool {
        self.allowed_canisters
            .iter()
            .any(|allowed| allowed == canister)
            && amount >= self.min_amount
            && amount <= self.max_amount
            && last_top_up_ns.is_none_or(|last| now_ns.saturating_sub(last) >= self.cooldown_ns)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum TopUpStatus {
    Requested,
    Approved,
    Rejected,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct TopUpRequest {
    pub request_id: String,
    pub canister: String,
    pub amount: u64,
    pub reason: String,
    pub requested_by: String,
    pub approved_by: Option<String>,
    pub status: TopUpStatus,
    pub idempotency_key: String,
    pub requested_at_ns: u64,
    pub decided_at_ns: Option<u64>,
}
impl TopUpRequest {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        request_id: String,
        canister: String,
        amount: u64,
        reason: String,
        requested_by: String,
        idempotency_key: String,
        now_ns: u64,
        policy: &TopUpPolicy,
        last_top_up_ns: Option<u64>,
    ) -> Result<Self, OpsError> {
        let request_id = id(&request_id, "request_id")?;
        let canister = id(&canister, "canister")?;
        let reason = text(&reason, "reason", 4096)?;
        let requested_by = id(&requested_by, "requested_by")?;
        let idempotency_key = id(&idempotency_key, "idempotency_key")?;
        if !policy.permits(&canister, amount, last_top_up_ns, now_ns) {
            return Err(OpsError::InvalidInput(
                "top-up policy rejects canister, amount, or cooldown".to_owned(),
            ));
        }
        Ok(Self {
            request_id,
            canister,
            amount,
            reason,
            requested_by,
            approved_by: None,
            status: TopUpStatus::Requested,
            idempotency_key,
            requested_at_ns: now_ns,
            decided_at_ns: None,
        })
    }
    pub fn approve(&mut self, reviewer: &str, now_ns: u64) -> Result<(), OpsError> {
        let reviewer = id(reviewer, "reviewer")?;
        if reviewer == self.requested_by {
            return Err(OpsError::SelfApproval);
        }
        if self.status != TopUpStatus::Requested {
            return Err(OpsError::InvalidTransition {
                from: format_status(self.status),
                to: "approved",
            });
        }
        self.status = TopUpStatus::Approved;
        self.approved_by = Some(reviewer);
        self.decided_at_ns = Some(now_ns);
        Ok(())
    }
    pub fn reject(&mut self, reviewer: &str, now_ns: u64) -> Result<(), OpsError> {
        let reviewer = id(reviewer, "reviewer")?;
        if reviewer == self.requested_by {
            return Err(OpsError::SelfApproval);
        }
        if self.status != TopUpStatus::Requested {
            return Err(OpsError::InvalidTransition {
                from: format_status(self.status),
                to: "rejected",
            });
        }
        self.status = TopUpStatus::Rejected;
        self.approved_by = Some(reviewer);
        self.decided_at_ns = Some(now_ns);
        Ok(())
    }
}
fn format_status(status: TopUpStatus) -> &'static str {
    match status {
        TopUpStatus::Requested => "requested",
        TopUpStatus::Approved => "approved",
        TopUpStatus::Rejected => "rejected",
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OpsError {
    InvalidInput(String),
    InvalidTransition {
        from: &'static str,
        to: &'static str,
    },
    SelfApproval,
}
impl OpsError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(m) => m.clone(),
            Self::InvalidTransition { from, to } => {
                format!("ops transition {from}->{to} is not allowed")
            }
            Self::SelfApproval => "requester cannot approve or reject own top-up".to_owned(),
        }
    }
}
fn id(value: &str, field: &str) -> Result<String, OpsError> {
    let v = value.trim();
    if v.is_empty() || v.len() > 120 {
        return Err(OpsError::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn text(value: &str, field: &str, max: usize) -> Result<String, OpsError> {
    let v = value.trim();
    if v.is_empty() || v.len() > max {
        return Err(OpsError::InvalidInput(format!(
            "{field} must contain 1–{max} UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: u64 = 1_700_000_000_000_000_000;
    fn budget() -> ResourceBudget {
        ResourceBudget {
            budget_id: "budget-1".into(),
            resource: ResourceKind::Cycles,
            warning_basis_points: 8_000,
            limit: 1_000_000,
            source_record: "phase-6-budgets".into(),
            source_version: 1,
        }
        .checked()
        .unwrap()
    }
    #[test]
    fn thresholds_are_inputs_and_alerts_cover_ok_warning_critical() {
        let budget = budget();
        assert_eq!(budget.evaluate(799_999).level, AlertLevel::Ok);
        assert_eq!(budget.evaluate(800_000).level, AlertLevel::Warning);
        assert_eq!(budget.evaluate(999_999).level, AlertLevel::Warning);
        assert_eq!(budget.evaluate(1_000_000).level, AlertLevel::Critical);
        assert_eq!(budget.evaluate(1_000_001).level, AlertLevel::Critical);
        assert!(ResourceBudget {
            warning_basis_points: 0,
            ..budget.clone()
        }
        .checked()
        .is_err());
        assert!(ResourceBudget {
            limit: 0,
            ..budget.clone()
        }
        .checked()
        .is_err());
        assert!(ResourceBudget {
            warning_basis_points: 10_001,
            ..budget
        }
        .checked()
        .is_err());
    }
    #[test]
    fn workload_sample_derives_per_operation_without_inventing_sla() {
        let sample = WorkloadSample {
            sample_id: "sample-1".into(),
            operations: 3,
            cycles: 30_000_000,
            instructions: 6_000_000,
            stable_pages_delta: 12,
            duration_ns: 1_000,
            source_record: "phase6-budget-probe".into(),
            source_version: 1,
        }
        .checked()
        .unwrap();
        assert_eq!(sample.cycles_per_operation(), 10_000_000);
        assert_eq!(sample.instructions_per_operation(), 2_000_000);
        assert_eq!(sample.stable_pages_per_operation(), 4);
        assert!(WorkloadSample {
            operations: 0,
            ..sample
        }
        .checked()
        .is_err());
    }
    #[test]
    fn top_up_policy_cooldown_and_independent_approval_no_execution() {
        let policy = TopUpPolicy {
            policy_id: "policy-1".into(),
            allowed_canisters: vec!["core".into()],
            min_amount: 100,
            max_amount: 1_000,
            cooldown_ns: 10,
        }
        .checked()
        .unwrap();
        assert!(policy.permits("core", 500, None, NOW));
        assert!(!policy.permits("core", 99, None, NOW));
        assert!(!policy.permits("other", 500, None, NOW));
        assert!(!policy.permits("core", 500, Some(NOW - 5), NOW));
        let mut request = TopUpRequest::new(
            "request-1".into(),
            "core".into(),
            500,
            "low water".into(),
            "requester".into(),
            "idem-1".into(),
            NOW,
            &policy,
            None,
        )
        .unwrap();
        assert!(matches!(
            request.approve("requester", NOW + 1),
            Err(OpsError::SelfApproval)
        ));
        assert!(matches!(
            request.reject("requester", NOW + 1),
            Err(OpsError::SelfApproval)
        ));
        request.approve("reviewer", NOW + 1).unwrap();
        assert_eq!(request.status, TopUpStatus::Approved);
        assert_eq!(request.approved_by.as_deref(), Some("reviewer"));
        let mut rejected = TopUpRequest::new(
            "request-2".into(),
            "core".into(),
            500,
            "low water".into(),
            "requester".into(),
            "idem-2".into(),
            NOW,
            &policy,
            None,
        )
        .unwrap();
        rejected.reject("reviewer", NOW + 1).unwrap();
        assert_eq!(rejected.status, TopUpStatus::Rejected);
        assert!(TopUpRequest::new(
            "request-3".into(),
            "core".into(),
            5000,
            "too much".into(),
            "requester".into(),
            "idem-3".into(),
            NOW,
            &policy,
            None
        )
        .is_err());
    }
}
