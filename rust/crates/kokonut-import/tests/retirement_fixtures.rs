//! Exercise the real `kokonut-import` kernel against all ten synthetic
//! Adelphi retirement fixtures: plan, dry-run, reject/conflict, independent
//! approval, atomic store apply, replay, rollback/tombstones, and no-duplicate
//! checks. No live source, network, or production claim.

use std::path::PathBuf;

use kokonut_import::{
    ImportApproval, ImportApprovalStatus, ImportDryRun, ImportMapping, ImportPlan, ImportRecord,
    ImportRecordStatus, ImportSource, ImportStore,
};
use serde::Deserialize;

const NOW: u64 = 1_700_000_000_000_000_000;
const REQUESTER: &str = "synthetic-requester";
const REVIEWER: &str = "synthetic-reviewer";

const DOMAINS: [&str; 10] = [
    "farm-operations",
    "inventory-harvest",
    "traceability",
    "metrics",
    "true-cost",
    "forms-capital",
    "governance-strategy",
    "analytics-reporting",
    "workflows-providers",
    "supervised-agents",
];

#[derive(Debug, Deserialize)]
struct SourceFixture {
    source_id: String,
    source_version: u32,
    checksum: String,
    tenant_scope: String,
    row_count: u64,
    private: bool,
}

#[derive(Debug, Deserialize)]
struct MappingFixture {
    mapping_key: String,
    source_kind: String,
    source_id: String,
    target_kind: String,
    target_id: String,
}

#[derive(Debug, Deserialize)]
struct RecordFixture {
    record_key: String,
    source_kind: String,
    source_id: String,
    target_kind: String,
    payload_digest: String,
    source_version: u32,
}

#[derive(Debug, Deserialize)]
struct ExpectedFixture {
    accepted: u64,
    rejected: u64,
    conflicts: u64,
    tombstones: u64,
}

#[derive(Debug, Deserialize)]
struct ConflictCaseFixture {
    existing_target_ids: Vec<(String, String)>,
    accepted: u64,
    rejected: u64,
    conflicts: u64,
}

#[derive(Debug, Deserialize)]
struct RejectionCaseFixture {
    missing_mapping_key: String,
    accepted: u64,
    rejected: u64,
    conflicts: u64,
}

#[derive(Debug, Deserialize)]
struct RollbackFixture {
    reason: String,
    expected_tombstones: u64,
}

#[derive(Debug, Deserialize)]
struct Fixture {
    schema_version: u32,
    synthetic: bool,
    fixture_kind: String,
    domain: String,
    description: String,
    plan_key: String,
    source: SourceFixture,
    mappings: Vec<MappingFixture>,
    records: Vec<RecordFixture>,
    existing_target_ids: Vec<(String, String)>,
    expected: ExpectedFixture,
    conflict_case: ConflictCaseFixture,
    rejection_case: RejectionCaseFixture,
    rollback: RollbackFixture,
}

impl Fixture {
    fn source(&self) -> ImportSource {
        ImportSource {
            source_id: self.source.source_id.clone(),
            source_version: self.source.source_version,
            checksum: self.source.checksum.clone(),
            tenant_scope: self.source.tenant_scope.clone(),
            row_count: self.source.row_count,
            private: self.source.private,
        }
    }

    fn mappings(&self) -> Vec<ImportMapping> {
        self.mappings
            .iter()
            .map(|mapping| ImportMapping {
                mapping_key: mapping.mapping_key.clone(),
                source_kind: mapping.source_kind.clone(),
                source_id: mapping.source_id.clone(),
                target_kind: mapping.target_kind.clone(),
                target_id: mapping.target_id.clone(),
            })
            .collect()
    }

    fn records(&self) -> Vec<ImportRecord> {
        self.records
            .iter()
            .map(|record| ImportRecord {
                record_key: record.record_key.clone(),
                source_kind: record.source_kind.clone(),
                source_id: record.source_id.clone(),
                target_kind: record.target_kind.clone(),
                payload_digest: record.payload_digest.clone(),
                source_version: record.source_version,
            })
            .collect()
    }

    fn plan(&self, plan_key: &str, mappings: Vec<ImportMapping>) -> ImportPlan {
        ImportPlan::new(
            plan_key.to_owned(),
            self.source(),
            mappings,
            self.records(),
            REQUESTER.to_owned(),
            NOW,
        )
        .unwrap_or_else(|error| panic!("fixture {} plan failed: {}", self.domain, error.message()))
    }
}

fn fixture_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root is three levels above the crate")
        .join("tests/fixtures/icp-retirement/adelphi")
}

fn load_fixture(domain: &str) -> Fixture {
    let path = fixture_directory().join(format!("{domain}.json"));
    let bytes = std::fs::read(&path)
        .unwrap_or_else(|error| panic!("cannot read fixture {}: {error}", path.display()));
    let fixture: Fixture = serde_json::from_slice(&bytes)
        .unwrap_or_else(|error| panic!("cannot parse fixture {}: {error}", path.display()));
    assert_eq!(fixture.schema_version, 1);
    assert!(fixture.synthetic, "fixture must be labelled synthetic");
    assert_eq!(fixture.fixture_kind, "synthetic-adelphi");
    assert_eq!(fixture.domain, domain);
    assert!(fixture.description.contains("Synthetic"));
    assert_eq!(fixture.source.checksum.len(), 64);
    assert_eq!(
        fixture.expected.tombstones,
        fixture.rollback.expected_tombstones
    );
    assert!(fixture
        .source
        .checksum
        .bytes()
        .all(|byte| byte.is_ascii_hexdigit()));
    fixture
}

fn approved(plan: &ImportPlan) -> ImportApproval {
    let mut approval = plan.approval.clone();
    assert_eq!(approval.status, ImportApprovalStatus::Requested);
    assert!(approval.approve(REQUESTER, "self", NOW + 1).is_err());
    approval
        .approve(REVIEWER, "independent synthetic approval", NOW + 1)
        .expect("reviewer approves");
    assert!(approval.is_approved());
    approval
}

#[test]
fn synthetic_adelphi_fixtures_drive_import_plan_reconcile_rollback_and_conflicts() {
    let mut seen = 0usize;
    for domain in DOMAINS {
        let fixture = load_fixture(domain);
        seen += 1;
        let mappings = fixture.mappings();
        let plan = fixture.plan(&fixture.plan_key, mappings.clone());
        let dry_run = ImportDryRun::execute(&plan, &fixture.existing_target_ids)
            .unwrap_or_else(|error| panic!("{} dry-run failed: {}", domain, error.message()));
        assert_eq!(
            dry_run.accepted, fixture.expected.accepted,
            "{domain} accepted"
        );
        assert_eq!(
            dry_run.rejected, fixture.expected.rejected,
            "{domain} rejected"
        );
        assert_eq!(
            dry_run.conflicts, fixture.expected.conflicts,
            "{domain} conflicts"
        );
        assert_eq!(
            dry_run.results.len(),
            fixture.records.len(),
            "{domain} result count"
        );
        assert!(
            dry_run
                .results
                .iter()
                .all(|result| result.status == ImportRecordStatus::Pending),
            "{domain} baseline results must be pending"
        );
        assert!(
            !dry_run.can_apply(&plan.approval),
            "{domain} unapproved dry-run"
        );
        let replay = ImportDryRun::execute(&plan, &fixture.existing_target_ids)
            .unwrap_or_else(|error| panic!("{} replay failed: {}", domain, error.message()));
        assert_eq!(replay, dry_run, "{domain} deterministic dry-run replay");

        let approval = approved(&plan);
        assert!(dry_run.can_apply(&approval), "{domain} approved dry-run");
        let mut store = ImportStore::new();
        let reconciliation = store
            .apply(&dry_run, &approval, NOW + 2)
            .unwrap_or_else(|error| panic!("{} apply failed: {}", domain, error.message()));
        assert_eq!(reconciliation.applied, fixture.expected.accepted);
        assert_eq!(reconciliation.rolled_back, 0);
        assert!(reconciliation.reconciles(), "{domain} reconciliation");
        assert_eq!(store.records.len() as u64, fixture.expected.accepted);
        assert!(store.executions.contains_key(&fixture.plan_key));

        assert!(
            store.apply(&dry_run, &approval, NOW + 3).is_err(),
            "{domain} duplicate apply must be rejected"
        );
        assert!(
            store
                .rollback(
                    &fixture.plan_key,
                    REQUESTER,
                    &fixture.rollback.reason,
                    NOW + 4
                )
                .is_err(),
            "{domain} requester rollback must be rejected"
        );
        let rolled_back = store
            .rollback(
                &fixture.plan_key,
                REVIEWER,
                &fixture.rollback.reason,
                NOW + 5,
            )
            .unwrap_or_else(|error| panic!("{} rollback failed: {}", domain, error.message()));
        assert_eq!(
            rolled_back.rolled_back, fixture.rollback.expected_tombstones,
            "{domain} rollback tombstones"
        );
        assert_eq!(rolled_back.applied, 0, "{domain} applied after rollback");
        assert!(rolled_back.reconciles(), "{domain} rollback reconciliation");
        assert_eq!(store.records.len(), 0, "{domain} records after rollback");
        assert_eq!(
            store.tombstones.len() as u64,
            fixture.rollback.expected_tombstones,
            "{domain} stored tombstone count"
        );
        assert!(
            store
                .rollback(&fixture.plan_key, REVIEWER, "twice", NOW + 6)
                .is_err(),
            "{domain} double rollback must be rejected"
        );

        // A target that already exists on the apply path must reject atomically.
        let duplicate_plan =
            fixture.plan(&format!("{}-duplicate", fixture.plan_key), mappings.clone());
        let duplicate_dry = ImportDryRun::execute(&duplicate_plan, &fixture.existing_target_ids)
            .expect("duplicate dry-run");
        let duplicate_approval = approved(&duplicate_plan);
        let mut duplicate_store = ImportStore::new();
        duplicate_store
            .apply(&dry_run, &approval, NOW + 7)
            .expect("seed target");
        let error = duplicate_store
            .apply(&duplicate_dry, &duplicate_approval, NOW + 8)
            .expect_err("apply-time target conflict must fail");
        assert!(
            error.message().contains("target conflict"),
            "{domain} apply-time conflict"
        );
        assert_eq!(
            duplicate_store.records.len() as u64,
            fixture.expected.accepted,
            "{domain} conflict must not partially write"
        );
        assert!(!duplicate_store
            .executions
            .contains_key(&duplicate_plan.plan_key));

        // Dry-run conflict case from the fixture.
        let conflict_dry = ImportDryRun::execute(&plan, &fixture.conflict_case.existing_target_ids)
            .unwrap_or_else(|error| {
                panic!("{} conflict dry-run failed: {}", domain, error.message())
            });
        assert_eq!(
            conflict_dry.accepted, fixture.conflict_case.accepted,
            "{domain} conflict accepted"
        );
        assert_eq!(
            conflict_dry.rejected, fixture.conflict_case.rejected,
            "{domain} conflict rejected"
        );
        assert_eq!(
            conflict_dry.conflicts, fixture.conflict_case.conflicts,
            "{domain} conflicts"
        );
        assert!(
            conflict_dry
                .results
                .iter()
                .any(|result| result.status == ImportRecordStatus::Conflict),
            "{domain} conflict status"
        );
        assert!(!conflict_dry.can_apply(&approval));
        let mut conflict_store = ImportStore::new();
        assert!(
            conflict_store
                .apply(&conflict_dry, &approval, NOW + 9)
                .is_err(),
            "{domain} conflicted dry-run cannot apply"
        );
        assert!(conflict_store.records.is_empty());
        assert!(conflict_store.executions.is_empty());

        // Dry-run rejection case: remove the named mapping; one record rejects.
        let missing = &fixture.rejection_case.missing_mapping_key;
        let remaining_mappings: Vec<ImportMapping> = mappings
            .iter()
            .filter(|mapping| mapping.mapping_key != *missing)
            .cloned()
            .collect();
        let rejected_plan = fixture.plan(
            &format!("{}-rejected", fixture.plan_key),
            remaining_mappings,
        );
        let rejected_dry = ImportDryRun::execute(&rejected_plan, &fixture.existing_target_ids)
            .unwrap_or_else(|error| {
                panic!("{} rejection dry-run failed: {}", domain, error.message())
            });
        assert_eq!(
            rejected_dry.accepted, fixture.rejection_case.accepted,
            "{domain} rejection accepted"
        );
        assert_eq!(
            rejected_dry.rejected, fixture.rejection_case.rejected,
            "{domain} rejection rejected"
        );
        assert_eq!(
            rejected_dry.conflicts, fixture.rejection_case.conflicts,
            "{domain} rejection conflicts"
        );
        assert!(
            rejected_dry
                .results
                .iter()
                .any(|result| result.status == ImportRecordStatus::Rejected
                    && result.reason.as_deref() == Some("missing mapping")),
            "{domain} missing mapping status"
        );
        let rejected_approval = approved(&rejected_plan);
        assert!(!rejected_dry.can_apply(&rejected_approval));
        let mut rejected_store = ImportStore::new();
        assert!(
            rejected_store
                .apply(&rejected_dry, &rejected_approval, NOW + 10)
                .is_err(),
            "{domain} rejected dry-run cannot apply"
        );
        assert!(rejected_store.records.is_empty());

        // Changed payload under the same source/plan changes replay identity.
        let mut changed_records = fixture.records();
        changed_records[0].payload_digest = "f".repeat(64);
        let changed_plan = ImportPlan::new(
            fixture.plan_key.clone(),
            fixture.source(),
            mappings,
            changed_records,
            REQUESTER.to_owned(),
            NOW,
        )
        .expect("changed plan");
        let changed_dry = ImportDryRun::execute(&changed_plan, &fixture.existing_target_ids)
            .expect("changed dry-run");
        assert_ne!(
            changed_dry.replay_keys[0], dry_run.replay_keys[0],
            "{domain} changed payload must change replay key"
        );
    }
    assert_eq!(seen, DOMAINS.len());
}
