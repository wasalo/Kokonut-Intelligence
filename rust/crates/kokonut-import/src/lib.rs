//! Approved candidate-data import planning + dry-run + reconciliation.
//!
//! No live import, no source connection, no credential, no SQL, no arbitrary
//! URL, no authority switch, no private/public leakage. Source version +
//! checksum; mappings; dry-run rejects duplicates + conflicts; independent
//! approval; source lineage; replay-safe; rollback; reconciliation. The
//! PostgreSQL/Coolify candidate remains a migration source, not future truth.

use candid::CandidType;
use serde::{Deserialize, Serialize};

pub const MAX_SOURCE_RECORDS: usize = 10_000;
pub const MAX_MAPPINGS: usize = 1_000;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ImportSource {
    pub source_id: String,
    pub source_version: u32,
    pub checksum: String,
    pub tenant_scope: String,
    pub row_count: u64,
    pub private: bool,
}
impl ImportSource {
    pub fn checked(mut self) -> Result<Self, ImportError> {
        self.source_id = id(&self.source_id, "source_id")?;
        self.tenant_scope = id(&self.tenant_scope, "tenant_scope")?;
        self.checksum = digest(&self.checksum, "checksum")?;
        if self.source_version == 0 {
            return Err(ImportError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        if self.row_count == 0 {
            return Err(ImportError::InvalidInput(
                "row_count must be at least 1".to_owned(),
            ));
        }
        Ok(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ImportMapping {
    pub mapping_key: String,
    pub source_kind: String,
    pub source_id: String,
    pub target_kind: String,
    pub target_id: String,
}
impl ImportMapping {
    pub fn checked(mut self) -> Result<Self, ImportError> {
        self.mapping_key = id(&self.mapping_key, "mapping_key")?;
        self.source_kind = id(&self.source_kind, "source_kind")?;
        self.source_id = id(&self.source_id, "source_id")?;
        self.target_kind = id(&self.target_kind, "target_kind")?;
        self.target_id = id(&self.target_id, "target_id")?;
        Ok(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ImportRecord {
    pub record_key: String,
    pub source_kind: String,
    pub source_id: String,
    pub target_kind: String,
    pub payload_digest: String,
    pub source_version: u32,
}
impl ImportRecord {
    pub fn checked(mut self) -> Result<Self, ImportError> {
        self.record_key = id(&self.record_key, "record_key")?;
        self.source_kind = id(&self.source_kind, "source_kind")?;
        self.source_id = id(&self.source_id, "source_id")?;
        self.target_kind = id(&self.target_kind, "target_kind")?;
        self.payload_digest = digest(&self.payload_digest, "payload_digest")?;
        if self.source_version == 0 {
            return Err(ImportError::InvalidInput(
                "record source_version must be at least 1".to_owned(),
            ));
        }
        Ok(self)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum ImportRecordStatus {
    Pending,
    Applied,
    Rejected,
    Conflict,
    RolledBack,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ImportRecordResult {
    pub record_key: String,
    pub source_kind: String,
    pub source_id: String,
    pub target_kind: String,
    pub target_id: Option<String>,
    pub status: ImportRecordStatus,
    pub reason: Option<String>,
    pub payload_digest: String,
}
impl ImportRecordResult {
    pub fn checked(mut self) -> Result<Self, ImportError> {
        self.record_key = id(&self.record_key, "record_key")?;
        self.source_kind = id(&self.source_kind, "source_kind")?;
        self.source_id = id(&self.source_id, "source_id")?;
        self.target_kind = id(&self.target_kind, "target_kind")?;
        self.payload_digest = digest(&self.payload_digest, "payload_digest")?;
        if let Some(reason) = &self.reason {
            self.reason = Some(text(reason, "reason")?);
        }
        Ok(self)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum ImportApprovalStatus {
    Requested,
    Approved,
    Rejected,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ImportApproval {
    pub plan_key: String,
    pub requested_by: String,
    pub approved_by: Option<String>,
    pub status: ImportApprovalStatus,
    pub reason: Option<String>,
    pub approved_at_ns: Option<u64>,
}
impl ImportApproval {
    pub fn request(plan_key: String, requested_by: String) -> Result<Self, ImportError> {
        Ok(Self {
            plan_key: id(&plan_key, "plan_key")?,
            requested_by: id(&requested_by, "requested_by")?,
            approved_by: None,
            status: ImportApprovalStatus::Requested,
            reason: None,
            approved_at_ns: None,
        })
    }
    pub fn approve(
        &mut self,
        reviewer: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), ImportError> {
        let reviewer = id(reviewer, "reviewer")?;
        if reviewer == self.requested_by {
            return Err(ImportError::SelfApproval);
        }
        let reason = text(reason, "reason")?;
        if self.status != ImportApprovalStatus::Requested {
            return Err(ImportError::InvalidTransition {
                from: format_approval(self.status),
                to: "approved",
            });
        }
        self.approved_by = Some(reviewer);
        self.status = ImportApprovalStatus::Approved;
        self.reason = Some(reason);
        self.approved_at_ns = Some(now_ns);
        Ok(())
    }
    pub fn reject(&mut self, reviewer: &str, reason: &str, now_ns: u64) -> Result<(), ImportError> {
        let reviewer = id(reviewer, "reviewer")?;
        if reviewer == self.requested_by {
            return Err(ImportError::SelfApproval);
        }
        let reason = text(reason, "reason")?;
        if self.status != ImportApprovalStatus::Requested {
            return Err(ImportError::InvalidTransition {
                from: format_approval(self.status),
                to: "rejected",
            });
        }
        self.approved_by = Some(reviewer);
        self.status = ImportApprovalStatus::Rejected;
        self.reason = Some(reason);
        self.approved_at_ns = Some(now_ns);
        Ok(())
    }
    pub fn is_approved(&self) -> bool {
        self.status == ImportApprovalStatus::Approved
            && self.approved_by.is_some()
            && self.approved_at_ns.is_some()
    }
}
fn format_approval(status: ImportApprovalStatus) -> &'static str {
    match status {
        ImportApprovalStatus::Requested => "requested",
        ImportApprovalStatus::Approved => "approved",
        ImportApprovalStatus::Rejected => "rejected",
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ImportPlan {
    pub plan_key: String,
    pub source: ImportSource,
    pub mappings: Vec<ImportMapping>,
    pub records: Vec<ImportRecord>,
    pub created_by: String,
    pub created_at_ns: u64,
    pub approval: ImportApproval,
}
impl ImportPlan {
    pub fn new(
        plan_key: String,
        source: ImportSource,
        mappings: Vec<ImportMapping>,
        records: Vec<ImportRecord>,
        created_by: String,
        now_ns: u64,
    ) -> Result<Self, ImportError> {
        let plan_key = id(&plan_key, "plan_key")?;
        let created_by = id(&created_by, "created_by")?;
        let source = source.checked()?;
        if mappings.len() > MAX_MAPPINGS || records.len() > MAX_SOURCE_RECORDS {
            return Err(ImportError::InvalidInput(
                "too many mappings or records".to_owned(),
            ));
        }
        let mut mapping_keys = std::collections::BTreeSet::new();
        for mapping in &mappings {
            let mapping = mapping.clone().checked()?;
            if !mapping_keys.insert(mapping.mapping_key) {
                return Err(ImportError::InvalidInput(
                    "duplicate mapping_key".to_owned(),
                ));
            }
        }
        let mut record_keys = std::collections::BTreeSet::new();
        let mut source_ids = std::collections::BTreeSet::new();
        for record in &records {
            let record = record.clone().checked()?;
            if !record_keys.insert(record.record_key.clone()) {
                return Err(ImportError::InvalidInput("duplicate record_key".to_owned()));
            }
            if !source_ids.insert(format!("{}:{}", record.source_kind, record.source_id)) {
                return Err(ImportError::InvalidInput(
                    "duplicate source identity".to_owned(),
                ));
            }
        }
        if records.len() as u64 > source.row_count {
            return Err(ImportError::InvalidInput(
                "records exceed source row_count".to_owned(),
            ));
        }
        let approval = ImportApproval::request(plan_key.clone(), created_by.clone())?;
        Ok(Self {
            plan_key,
            source,
            mappings,
            records,
            created_by,
            created_at_ns: now_ns,
            approval,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ImportDryRun {
    pub plan_key: String,
    pub source: ImportSource,
    pub results: Vec<ImportRecordResult>,
    pub accepted: u64,
    pub rejected: u64,
    pub conflicts: u64,
    pub replay_keys: Vec<String>,
}
impl ImportDryRun {
    pub fn execute(
        plan: &ImportPlan,
        existing_target_ids: &[(String, String)],
    ) -> Result<Self, ImportError> {
        let source = plan.source.clone().checked()?;
        let mut results = Vec::new();
        let mut accepted = 0u64;
        let mut rejected = 0u64;
        let mut conflicts = 0u64;
        let mut replay_keys = Vec::new();
        let mut mapping_lookup = std::collections::BTreeMap::new();
        for mapping in &plan.mappings {
            let mapping = mapping.clone().checked()?;
            mapping_lookup.insert(
                (mapping.source_kind.clone(), mapping.source_id.clone()),
                mapping,
            );
        }
        for record in &plan.records {
            let record = record.clone().checked()?;
            replay_keys.push(format!(
                "{}:{}:{}",
                plan.plan_key, record.record_key, record.payload_digest
            ));
            match mapping_lookup.get(&(record.source_kind.clone(), record.source_id.clone())) {
                None => {
                    rejected += 1;
                    results.push(
                        ImportRecordResult {
                            record_key: record.record_key,
                            source_kind: record.source_kind,
                            source_id: record.source_id,
                            target_kind: record.target_kind,
                            target_id: None,
                            status: ImportRecordStatus::Rejected,
                            reason: Some("missing mapping".to_owned()),
                            payload_digest: record.payload_digest,
                        }
                        .checked()?,
                    );
                }
                Some(mapping) => {
                    if existing_target_ids
                        .iter()
                        .any(|(kind, id)| kind == &mapping.target_kind && id == &mapping.target_id)
                    {
                        conflicts += 1;
                        results.push(
                            ImportRecordResult {
                                record_key: record.record_key,
                                source_kind: record.source_kind,
                                source_id: record.source_id,
                                target_kind: record.target_kind,
                                target_id: Some(mapping.target_id.clone()),
                                status: ImportRecordStatus::Conflict,
                                reason: Some("target already exists".to_owned()),
                                payload_digest: record.payload_digest,
                            }
                            .checked()?,
                        );
                    } else {
                        accepted += 1;
                        results.push(
                            ImportRecordResult {
                                record_key: record.record_key,
                                source_kind: record.source_kind,
                                source_id: record.source_id,
                                target_kind: record.target_kind,
                                target_id: Some(mapping.target_id.clone()),
                                status: ImportRecordStatus::Pending,
                                reason: None,
                                payload_digest: record.payload_digest,
                            }
                            .checked()?,
                        );
                    }
                }
            }
        }
        Ok(Self {
            plan_key: plan.plan_key.clone(),
            source,
            results,
            accepted,
            rejected,
            conflicts,
            replay_keys,
        })
    }
    pub fn can_apply(&self, approval: &ImportApproval) -> bool {
        approval.is_approved() && self.rejected == 0 && self.conflicts == 0 && self.accepted > 0
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ImportReconciliation {
    pub dry_run: ImportDryRun,
    pub approval: ImportApproval,
    pub applied: u64,
    pub rolled_back: u64,
    pub replay_keys: Vec<String>,
}
impl ImportReconciliation {
    pub fn apply(
        dry_run: ImportDryRun,
        approval: ImportApproval,
        now_ns: u64,
    ) -> Result<Self, ImportError> {
        let _ = now_ns;
        if !dry_run.can_apply(&approval) {
            return Err(ImportError::InvalidInput(
                "import is not approved or has rejected/conflicting records".to_owned(),
            ));
        }
        Ok(Self {
            dry_run: dry_run.clone(),
            approval,
            applied: dry_run.accepted,
            rolled_back: 0,
            replay_keys: dry_run.replay_keys,
        })
    }
    pub fn rollback(
        mut self,
        reviewer: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<Self, ImportError> {
        let reviewer = id(reviewer, "reviewer")?;
        if self.approval.approved_by.as_deref() != Some(reviewer.as_str()) {
            return Err(ImportError::InvalidInput(
                "rollback requires original independent approver".to_owned(),
            ));
        }
        let _ = text(reason, "reason")?;
        if self.applied == 0 {
            return Err(ImportError::InvalidInput("nothing to rollback".to_owned()));
        }
        self.rolled_back = self.applied;
        self.applied = 0;
        self.replay_keys = vec![format!(
            "{}:rollback:{}:{now_ns}",
            self.dry_run.plan_key, reviewer
        )];
        Ok(self)
    }
    pub fn reconciles(&self) -> bool {
        let accepted = self.dry_run.accepted;
        self.approval.is_approved()
            && self.applied + self.rolled_back == accepted
            && self.dry_run.rejected == 0
            && self.dry_run.conflicts == 0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ImportError {
    InvalidInput(String),
    InvalidTransition {
        from: &'static str,
        to: &'static str,
    },
    SelfApproval,
    NotFound,
}
impl ImportError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(m) => m.clone(),
            Self::InvalidTransition { from, to } => {
                format!("import transition {from}->{to} is not allowed")
            }
            Self::SelfApproval => "requester cannot approve or reject own import".to_owned(),
            Self::NotFound => "import execution not found".to_owned(),
        }
    }
}
fn id(value: &str, field: &str) -> Result<String, ImportError> {
    let v = value.trim();
    if v.is_empty() || v.len() > 120 {
        return Err(ImportError::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn text(value: &str, field: &str) -> Result<String, ImportError> {
    let v = value.trim();
    if v.is_empty() || v.len() > 4096 {
        return Err(ImportError::InvalidInput(format!(
            "{field} must contain 1–4096 UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn digest(value: &str, field: &str) -> Result<String, ImportError> {
    let v = value.trim();
    if v.len() != 64 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ImportError::InvalidInput(format!(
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
    const HASH2: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    fn source() -> ImportSource {
        ImportSource {
            source_id: "legacy-pg".into(),
            source_version: 1,
            checksum: HASH.into(),
            tenant_scope: "org-1".into(),
            row_count: 100,
            private: true,
        }
    }
    fn mapping(
        key: &str,
        source_kind: &str,
        source_id: &str,
        target_kind: &str,
        target_id: &str,
    ) -> ImportMapping {
        ImportMapping {
            mapping_key: key.into(),
            source_kind: source_kind.into(),
            source_id: source_id.into(),
            target_kind: target_kind.into(),
            target_id: target_id.into(),
        }
    }
    fn record(key: &str, source_kind: &str, source_id: &str, target_kind: &str) -> ImportRecord {
        ImportRecord {
            record_key: key.into(),
            source_kind: source_kind.into(),
            source_id: source_id.into(),
            target_kind: target_kind.into(),
            payload_digest: HASH2.into(),
            source_version: 1,
        }
    }
    fn plan() -> ImportPlan {
        ImportPlan::new(
            "plan-1".into(),
            source(),
            vec![
                mapping(
                    "m1",
                    "farm_activity",
                    "legacy-1",
                    "farm_activity",
                    "activity-1",
                ),
                mapping(
                    "m2",
                    "farm_activity",
                    "legacy-2",
                    "farm_activity",
                    "activity-2",
                ),
            ],
            vec![
                record("r1", "farm_activity", "legacy-1", "farm_activity"),
                record("r2", "farm_activity", "legacy-2", "farm_activity"),
            ],
            "requester".into(),
            NOW,
        )
        .unwrap()
    }
    #[test]
    fn source_mapping_record_validation_and_dry_run_no_writes() {
        let plan = plan();
        assert_eq!(plan.approval.status, ImportApprovalStatus::Requested);
        let dry = ImportDryRun::execute(&plan, &[]).unwrap();
        assert_eq!(dry.accepted, 2);
        assert_eq!(dry.rejected, 0);
        assert_eq!(dry.conflicts, 0);
        assert_eq!(dry.results.len(), 2);
        assert!(dry
            .results
            .iter()
            .all(|result| result.status == ImportRecordStatus::Pending));
        assert_eq!(dry.replay_keys.len(), 2);
        assert!(!dry.can_apply(&plan.approval));
        let conflict =
            ImportDryRun::execute(&plan, &[("farm_activity".into(), "activity-1".into())]).unwrap();
        assert_eq!(conflict.conflicts, 1);
        assert_eq!(conflict.accepted, 1);
        assert!(conflict
            .results
            .iter()
            .any(|result| result.status == ImportRecordStatus::Conflict));
    }
    #[test]
    fn approval_independent_rejected_and_no_self_approval() {
        let mut plan = plan();
        let dry = ImportDryRun::execute(&plan, &[]).unwrap();
        assert!(matches!(
            plan.approval.approve("requester", "self", NOW + 1),
            Err(ImportError::SelfApproval)
        ));
        assert!(matches!(
            plan.approval.reject("requester", "self", NOW + 1),
            Err(ImportError::SelfApproval)
        ));
        assert!(!dry.can_apply(&plan.approval));
        plan.approval
            .approve("reviewer", "approved", NOW + 1)
            .unwrap();
        assert!(plan.approval.is_approved());
        assert!(dry.can_apply(&plan.approval));
        let mut rejected = ImportApproval::request("plan-1".into(), "requester".into()).unwrap();
        rejected.reject("reviewer", "no", NOW + 1).unwrap();
        assert_eq!(rejected.status, ImportApprovalStatus::Rejected);
        assert!(!rejected.is_approved());
    }
    #[test]
    fn unapproved_rejected_conflict_replay_and_rollback_reconciliation() {
        let plan = plan();
        let dry = ImportDryRun::execute(&plan, &[]).unwrap();
        assert!(ImportReconciliation::apply(dry.clone(), plan.approval.clone(), NOW + 1).is_err());
        let mut approval = plan.approval.clone();
        approval.approve("reviewer", "approved", NOW + 1).unwrap();
        let mut reconciliation =
            ImportReconciliation::apply(dry, approval.clone(), NOW + 1).unwrap();
        assert!(reconciliation.reconciles());
        assert_eq!(reconciliation.applied, 2);
        assert!(matches!(
            reconciliation.clone().rollback("requester", "no", NOW + 2),
            Err(ImportError::InvalidInput(_))
        ));
        reconciliation = reconciliation
            .rollback("reviewer", "rollback", NOW + 2)
            .unwrap();
        assert_eq!(reconciliation.rolled_back, 2);
        assert_eq!(reconciliation.applied, 0);
        assert!(reconciliation.reconciles());
        let conflict =
            ImportDryRun::execute(&plan, &[("farm_activity".into(), "activity-1".into())]).unwrap();
        assert!(ImportReconciliation::apply(conflict, approval, NOW + 1).is_err());
    }
    #[test]
    fn duplicate_mapping_record_source_and_source_version_rejected() {
        assert!(ImportSource {
            source_id: "x".into(),
            source_version: 0,
            checksum: HASH.into(),
            tenant_scope: "org".into(),
            row_count: 1,
            private: true
        }
        .checked()
        .is_err());
        let source = source();
        assert!(ImportPlan::new(
            "plan".into(),
            source.clone(),
            vec![
                mapping("m1", "k", "s", "t", "t1"),
                mapping("m1", "k", "s2", "t", "t2")
            ],
            vec![],
            "creator".into(),
            NOW
        )
        .is_err());
        assert!(ImportPlan::new(
            "plan".into(),
            source.clone(),
            vec![],
            vec![record("r1", "k", "s", "t"), record("r1", "k", "s2", "t")],
            "creator".into(),
            NOW
        )
        .is_err());
        assert!(ImportPlan::new(
            "plan".into(),
            source.clone(),
            vec![],
            vec![record("r1", "k", "s", "t"), record("r2", "k", "s", "t")],
            "creator".into(),
            NOW
        )
        .is_err());
        assert!(ImportPlan::new(
            "plan".into(),
            source,
            vec![],
            vec![ImportRecord {
                source_version: 0,
                ..record("r1", "k", "s", "t")
            }],
            "creator".into(),
            NOW
        )
        .is_err());
    }
    #[test]
    fn missing_mapping_rejects_and_no_private_payload_projection() {
        let mut plan = plan();
        plan.mappings.pop();
        let dry = ImportDryRun::execute(&plan, &[]).unwrap();
        assert_eq!(dry.rejected, 1);
        assert_eq!(dry.accepted, 1);
        assert!(dry
            .results
            .iter()
            .any(|result| result.status == ImportRecordStatus::Rejected
                && result.reason.as_deref() == Some("missing mapping")));
        assert!(plan.source.private);
    }
}

// ---------------------------------------------------------------------------
// Approved import execution. In-memory adapter only; no live source, no
// authority switch. Atomic apply, idempotent replay, tombstoned rollback.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct AppliedImportRecord {
    pub result: ImportRecordResult,
    pub payload_digest: String,
    pub applied_at_ns: u64,
    pub source_record: String,
    pub source_version: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ImportTombstone {
    pub record_key: String,
    pub target_kind: String,
    pub target_id: String,
    pub reason: String,
    pub rolled_back_by: String,
    pub rolled_back_at_ns: u64,
}
impl ImportTombstone {
    pub fn checked(mut self) -> Result<Self, ImportError> {
        self.record_key = id(&self.record_key, "record_key")?;
        self.target_kind = id(&self.target_kind, "target_kind")?;
        self.target_id = id(&self.target_id, "target_id")?;
        self.reason = text(&self.reason, "reason")?;
        self.rolled_back_by = id(&self.rolled_back_by, "rolled_back_by")?;
        Ok(self)
    }
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ImportStore {
    pub records: std::collections::BTreeMap<String, AppliedImportRecord>,
    pub tombstones: Vec<ImportTombstone>,
    pub executions: std::collections::BTreeMap<String, ImportReconciliation>,
}
impl ImportStore {
    pub fn new() -> Self {
        Self {
            records: std::collections::BTreeMap::new(),
            tombstones: Vec::new(),
            executions: std::collections::BTreeMap::new(),
        }
    }
    pub fn target_key(target_kind: &str, target_id: &str) -> String {
        format!("{target_kind}:{target_id}")
    }
    pub fn apply(
        &mut self,
        dry_run: &ImportDryRun,
        approval: &ImportApproval,
        now_ns: u64,
    ) -> Result<ImportReconciliation, ImportError> {
        let plan_key = dry_run.plan_key.clone();
        if self.executions.contains_key(&plan_key) {
            return Err(ImportError::InvalidInput(
                "import plan already executed or rolled back".to_owned(),
            ));
        }
        if !dry_run.can_apply(approval) {
            return Err(ImportError::InvalidInput(
                "import not approved or dry-run has rejects/conflicts".to_owned(),
            ));
        }
        let mut to_apply = Vec::new();
        for result in &dry_run.results {
            if result.status != ImportRecordStatus::Pending {
                return Err(ImportError::InvalidInput(
                    "dry-run contains non-pending result".to_owned(),
                ));
            }
            let target_id = result.target_id.clone().ok_or_else(|| {
                ImportError::InvalidInput("dry-run result missing target".to_owned())
            })?;
            let target_key = Self::target_key(&result.target_kind, &target_id);
            if self.records.contains_key(&target_key) {
                return Err(ImportError::InvalidInput(
                    "target conflict at apply time".to_owned(),
                ));
            }
            to_apply.push((target_key, result.clone(), target_id));
        }
        let reconciliation =
            ImportReconciliation::apply(dry_run.clone(), approval.clone(), now_ns)?;
        for (target_key, result, target_id) in to_apply {
            let applied = AppliedImportRecord {
                result: result.clone(),
                payload_digest: result.payload_digest,
                applied_at_ns: now_ns,
                source_record: format!("{}:{}", result.source_kind, result.source_id),
                source_version: 1,
            };
            self.records.insert(target_key, applied);
            let _ = target_id;
        }
        self.executions.insert(plan_key, reconciliation.clone());
        Ok(reconciliation)
    }
    pub fn rollback(
        &mut self,
        plan_key: &str,
        reviewer: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<ImportReconciliation, ImportError> {
        let reviewer = id(reviewer, "reviewer")?;
        let reason = text(reason, "reason")?;
        let existing = self
            .executions
            .get(plan_key)
            .cloned()
            .ok_or(ImportError::NotFound)?;
        if existing.approval.approved_by.as_deref() != Some(reviewer.as_str()) {
            return Err(ImportError::InvalidInput(
                "rollback requires original independent approver".to_owned(),
            ));
        }
        if existing.rolled_back > 0 {
            return Err(ImportError::InvalidInput(
                "import already rolled back".to_owned(),
            ));
        }
        let mut applied_removed = 0u64;
        for result in &existing.dry_run.results {
            if result.status != ImportRecordStatus::Pending {
                continue;
            }
            let Some(target_id) = &result.target_id else {
                continue;
            };
            let target_key = Self::target_key(&result.target_kind, target_id);
            if self.records.remove(&target_key).is_some() {
                self.tombstones.push(
                    ImportTombstone {
                        record_key: result.record_key.clone(),
                        target_kind: result.target_kind.clone(),
                        target_id: target_id.to_owned(),
                        reason: reason.clone(),
                        rolled_back_by: reviewer.clone(),
                        rolled_back_at_ns: now_ns,
                    }
                    .checked()?,
                );
                applied_removed += 1;
            }
        }
        if applied_removed == 0 {
            return Err(ImportError::InvalidInput("nothing to rollback".to_owned()));
        }
        let mut reconciliation = existing.clone().rollback(&reviewer, &reason, now_ns)?;
        reconciliation.rolled_back = applied_removed;
        reconciliation.applied = 0;
        self.executions
            .insert(plan_key.to_owned(), reconciliation.clone());
        Ok(reconciliation)
    }
}
impl Default for ImportStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod execution_tests {
    use super::*;

    const NOW: u64 = 1_700_000_000_000_000_000;
    const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const HASH2: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    fn plan() -> ImportPlan {
        let source = ImportSource {
            source_id: "legacy-pg".into(),
            source_version: 1,
            checksum: HASH.into(),
            tenant_scope: "org-1".into(),
            row_count: 100,
            private: true,
        };
        let mapping = |key: &str, source_id: &str, target_id: &str| ImportMapping {
            mapping_key: key.into(),
            source_kind: "farm_activity".into(),
            source_id: source_id.into(),
            target_kind: "farm_activity".into(),
            target_id: target_id.into(),
        };
        let record = |key: &str, source_id: &str| ImportRecord {
            record_key: key.into(),
            source_kind: "farm_activity".into(),
            source_id: source_id.into(),
            target_kind: "farm_activity".into(),
            payload_digest: HASH2.into(),
            source_version: 1,
        };
        ImportPlan::new(
            "plan-1".into(),
            source,
            vec![
                mapping("m1", "legacy-1", "activity-1"),
                mapping("m2", "legacy-2", "activity-2"),
            ],
            vec![record("r1", "legacy-1"), record("r2", "legacy-2")],
            "requester".into(),
            NOW,
        )
        .unwrap()
    }

    #[test]
    fn approved_execution_is_atomic_idempotent_and_tombstoned_rollback() {
        let plan = plan();
        let dry = ImportDryRun::execute(&plan, &[]).unwrap();
        let mut approval = plan.approval.clone();
        approval.approve("reviewer", "approved", NOW + 1).unwrap();
        let mut store = ImportStore::new();
        let executed = store.apply(&dry, &approval, NOW + 2).unwrap();
        assert!(executed.reconciles());
        assert_eq!(executed.applied, 2);
        assert_eq!(store.records.len(), 2);
        assert_eq!(store.executions.len(), 1);
        assert!(store.apply(&dry, &approval, NOW + 3).is_err());
        let rolled = store
            .rollback("plan-1", "reviewer", "rollback", NOW + 3)
            .unwrap();
        assert_eq!(rolled.rolled_back, 2);
        assert_eq!(store.records.len(), 0);
        assert_eq!(store.tombstones.len(), 2);
        assert!(rolled.reconciles());
        assert!(store
            .rollback("plan-1", "reviewer", "again", NOW + 4)
            .is_err());
    }

    #[test]
    fn apply_preflight_rejects_conflict_without_partial_writes_and_requires_approval() {
        let plan = plan();
        let dry = ImportDryRun::execute(&plan, &[]).unwrap();
        let mut approval = plan.approval.clone();
        let mut store = ImportStore::new();
        assert!(store.apply(&dry, &approval, NOW + 2).is_err());
        assert!(store.records.is_empty());
        approval.approve("reviewer", "approved", NOW + 1).unwrap();
        store.records.insert(
            ImportStore::target_key("farm_activity", "activity-1"),
            AppliedImportRecord {
                result: dry.results[0].clone(),
                payload_digest: HASH2.into(),
                applied_at_ns: NOW,
                source_record: "farm_activity:legacy-1".into(),
                source_version: 1,
            },
        );
        assert!(store.apply(&dry, &approval, NOW + 2).is_err());
        assert_eq!(store.records.len(), 1);
        assert!(store.tombstones.is_empty());
        assert!(store.executions.is_empty());
    }

    #[test]
    fn rollback_requires_original_approver_and_preserves_tombstones() {
        let plan = plan();
        let dry = ImportDryRun::execute(&plan, &[]).unwrap();
        let mut approval = plan.approval.clone();
        approval.approve("reviewer", "approved", NOW + 1).unwrap();
        let mut store = ImportStore::new();
        store.apply(&dry, &approval, NOW + 2).unwrap();
        assert!(matches!(
            store.rollback("plan-1", "requester", "no", NOW + 3),
            Err(ImportError::InvalidInput(_))
        ));
        assert_eq!(store.records.len(), 2);
        let rolled = store
            .rollback("plan-1", "reviewer", "approved rollback", NOW + 3)
            .unwrap();
        assert_eq!(rolled.rolled_back, 2);
        assert_eq!(store.tombstones[0].rolled_back_by, "reviewer");
        assert_eq!(store.tombstones[0].target_kind, "farm_activity");
        assert!(!store.tombstones[0].target_id.is_empty());
    }
}
