//! PocketIC coverage for candidate import planning, independent approval,
//! client-receipt apply/rollback, and upgrade persistence.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_identity::MembershipRole;
use kokonut_import::{
    ImportApprovalStatus, ImportMapping, ImportRecord, ImportRecordStatus, ImportSource,
};
use kokonut_import_canister::{
    ImportApplyInput, ImportAuditPage, ImportDecisionInput, ImportDryRunInput, ImportDryRunRecord,
    ImportErrorCanister, ImportExecutionRecord, ImportPlanInput, ImportPlanRecord,
    ImportRollbackInput, ImportTargetReceipt, ImportTombstone,
};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;

type ApiResult<T> = Result<T, ImportErrorCanister>;

const HASH_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const HASH_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root is three levels above the canister crate")
        .to_path_buf()
}

fn wasm_from(env_var: &str, default_name: &str) -> Vec<u8> {
    let path = match std::env::var(env_var) {
        Ok(path) => PathBuf::from(path),
        Err(_) => repo_root().join(format!(
            "target/wasm32-unknown-unknown/release/{default_name}"
        )),
    };
    std::fs::read(&path).unwrap_or_else(|error| {
        panic!(
            "cannot read the wasm at {}: {error}\nBuild it first with:\n  cargo build --release --target wasm32-unknown-unknown -p kokonut_core -p kokonut_import_canister",
            path.display()
        )
    })
}

fn new_pocket_ic() -> PocketIc {
    let mut builder = PocketIcBuilder::new().with_application_subnet();
    let server = std::env::var("POCKET_IC_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|_| repo_root().join("target/pocket-ic-bin/pocket-ic"));
    if server.exists() {
        builder = builder.with_server_binary(server);
    }
    builder.build()
}

fn install(pic: &PocketIc, wasm: Vec<u8>) -> Principal {
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm, encode_args(()).unwrap(), None);
    canister
}

fn set_controller(pic: &PocketIc, canister: Principal, controller: Principal) {
    let current = pic.get_controllers(canister)[0];
    pic.set_controllers(canister, Some(current), vec![controller])
        .expect("controller should be settable");
}

fn user(tag: &[u8]) -> Principal {
    Principal::self_authenticating(tag)
}

fn update<T: CandidType + DeserializeOwned>(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    method: &str,
    payload: Vec<u8>,
) -> T {
    let response = pic
        .update_call(canister, caller, method, payload)
        .unwrap_or_else(|reject| panic!("{method} was rejected: {reject:?}"));
    decode_one(&response)
        .unwrap_or_else(|error| panic!("{method} returned undecodable data: {error}"))
}

fn query<T: CandidType + DeserializeOwned>(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    method: &str,
    payload: Vec<u8>,
) -> T {
    let response = pic
        .query_call(canister, caller, method, payload)
        .unwrap_or_else(|reject| panic!("{method} was rejected: {reject:?}"));
    decode_one(&response)
        .unwrap_or_else(|error| panic!("{method} returned undecodable data: {error}"))
}

#[derive(candid::CandidType, serde::Deserialize)]
struct CoreProfile {
    principal_id: Principal,
    created_at_ns: u64,
}

#[derive(candid::CandidType, Debug, serde::Deserialize)]
enum CoreError {
    AnonymousCaller,
    InvalidInput(String),
    NotFound,
    AlreadyExists,
    IdempotencyConflict,
    StorageError,
    UnsupportedRecordVersion(u16),
}

#[derive(candid::CandidType, serde::Deserialize)]
struct CoreOrganization {
    id: String,
    name: String,
    owner: Principal,
    created_at_ns: u64,
}

#[derive(candid::CandidType, serde::Deserialize)]
struct CoreLocation {
    id: String,
    organization_id: String,
    name: String,
    slug: String,
    country: String,
    region: String,
    sub_region: Option<String>,
    timezone: String,
    latitude: f64,
    longitude: f64,
    created_at_ns: u64,
}

#[derive(candid::CandidType, serde::Deserialize)]
struct CoreMembership {
    organization_id: String,
    principal_id: Principal,
    role: MembershipRole,
    created_at_ns: u64,
}

#[allow(dead_code)]
#[derive(candid::CandidType)]
enum IntegrationDomain {
    Strategy,
    Analytics,
    Field,
    Import,
}

fn create_profile(pic: &PocketIc, core: Principal, caller: Principal) {
    let _: CoreProfile = update::<Result<CoreProfile, CoreError>>(
        pic,
        core,
        caller,
        "create_my_profile",
        encode_args(()).unwrap(),
    )
    .expect("profile");
}

fn create_organization(
    pic: &PocketIc,
    core: Principal,
    caller: Principal,
    name: &str,
    key: &str,
) -> CoreOrganization {
    update::<Result<CoreOrganization, CoreError>>(
        pic,
        core,
        caller,
        "create_organization",
        encode_args((name.to_owned(), key.to_owned())).unwrap(),
    )
    .expect("organization")
}

fn create_location(
    pic: &PocketIc,
    core: Principal,
    caller: Principal,
    organization_id: &str,
    name: &str,
    slug: &str,
    key: &str,
) -> CoreLocation {
    let input = kokonut_identity::registry::LocationInput {
        organization_id: organization_id.to_owned(),
        name: name.to_owned(),
        slug: slug.to_owned(),
        country: "Kenya".to_owned(),
        region: "Western".to_owned(),
        sub_region: None,
        timezone: "Africa/Nairobi".to_owned(),
        latitude: 0.0,
        longitude: 0.0,
    };
    update::<Result<CoreLocation, CoreError>>(
        pic,
        core,
        caller,
        "create_my_location",
        encode_args((input, key.to_owned())).unwrap(),
    )
    .expect("location")
}

fn add_member(
    pic: &PocketIc,
    core: Principal,
    owner: Principal,
    organization_id: &str,
    member: Principal,
    key: &str,
) {
    let _: CoreMembership = update::<Result<CoreMembership, CoreError>>(
        pic,
        core,
        owner,
        "add_member",
        encode_args((
            organization_id.to_owned(),
            member,
            MembershipRole::Member,
            key.to_owned(),
        ))
        .unwrap(),
    )
    .expect("member");
}

fn plan_input(organization_id: &str, location_id: &str) -> ImportPlanInput {
    ImportPlanInput {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        plan_key: "plan-1".to_owned(),
        source: ImportSource {
            source_id: "legacy-pg".to_owned(),
            source_version: 1,
            checksum: HASH_A.to_owned(),
            tenant_scope: organization_id.to_owned(),
            row_count: 10,
            private: true,
        },
        mappings: vec![ImportMapping {
            mapping_key: "mapping-1".to_owned(),
            source_kind: "farm_activity".to_owned(),
            source_id: "source-1".to_owned(),
            target_kind: "farm_activity".to_owned(),
            target_id: "target-1".to_owned(),
        }],
        records: vec![ImportRecord {
            record_key: "record-1".to_owned(),
            source_kind: "farm_activity".to_owned(),
            source_id: "source-1".to_owned(),
            target_kind: "farm_activity".to_owned(),
            payload_digest: HASH_B.to_owned(),
            source_version: 1,
        }],
    }
}

fn target_receipt() -> ImportTargetReceipt {
    ImportTargetReceipt {
        record_key: "record-1".to_owned(),
        target_kind: "farm_activity".to_owned(),
        target_id: "target-1".to_owned(),
        payload_digest: HASH_B.to_owned(),
        idempotency_key: "target-apply-1".to_owned(),
    }
}

#[test]
fn candidate_import_is_authorized_approved_reconciled_and_survives_upgrade() {
    let pic = new_pocket_ic();
    let core = install(&pic, wasm_from("KOKONUT_CORE_WASM", "kokonut_core.wasm"));
    let import = install(
        &pic,
        wasm_from("KOKONUT_IMPORT_WASM", "kokonut_import_canister.wasm"),
    );
    let owner = user(b"import-owner");
    let member = user(b"import-member");
    let outsider = user(b"import-outsider");
    set_controller(&pic, core, owner);
    set_controller(&pic, import, owner);

    update::<Result<Principal, CoreError>>(
        &pic,
        core,
        owner,
        "configure_integration_canister",
        encode_args((IntegrationDomain::Import, import)).unwrap(),
    )
    .expect("core trusts import");
    update::<ApiResult<Principal>>(
        &pic,
        import,
        owner,
        "import_configure_core_canister",
        encode_args((core,)).unwrap(),
    )
    .expect("import trusts core");
    create_profile(&pic, core, owner);
    let organization = create_organization(&pic, core, owner, "Kokonut Adelphi", "import-org-1");
    let location = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "Adelphi North",
        "adelphi-north",
        "import-location-1",
    );
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "import-member-1",
    );

    let plan = update::<ApiResult<ImportPlanRecord>>(
        &pic,
        import,
        owner,
        "import_create_plan",
        encode_args((
            plan_input(&organization.id, &location.id),
            "plan-key-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner creates plan");
    assert_eq!(plan.plan.approval.status, ImportApprovalStatus::Requested);
    assert_eq!(
        update::<ApiResult<ImportPlanRecord>>(
            &pic,
            import,
            owner,
            "import_create_plan",
            encode_args((
                plan_input(&organization.id, &location.id),
                "plan-key-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("plan replay"),
        plan
    );
    let mut changed = plan_input(&organization.id, &location.id);
    changed.source.source_id = "changed-source".to_owned();
    assert!(matches!(
        update::<ApiResult<ImportPlanRecord>>(
            &pic,
            import,
            owner,
            "import_create_plan",
            encode_args((changed, "plan-key-1".to_owned())).unwrap(),
        ),
        Err(ImportErrorCanister::IdempotencyConflict)
    ));
    assert!(matches!(
        update::<ApiResult<ImportPlanRecord>>(
            &pic,
            import,
            outsider,
            "import_get_plan",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "plan-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(ImportErrorCanister::NotFound)
    ));
    assert_eq!(
        update::<ApiResult<Vec<ImportPlanRecord>>>(
            &pic,
            import,
            member,
            "import_list_plans",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                None::<u16>
            ))
            .unwrap(),
        )
        .expect("member reads plan")[0],
        plan
    );

    let dry_run = update::<ApiResult<ImportDryRunRecord>>(
        &pic,
        import,
        owner,
        "import_dry_run",
        encode_args((
            ImportDryRunInput {
                organization_id: organization.id.clone(),
                location_id: location.id.clone(),
                plan_key: "plan-1".to_owned(),
                existing_target_ids: vec![],
            },
            "dry-run-key-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("dry run");
    assert_eq!(dry_run.dry_run.accepted, 1);
    assert_eq!(dry_run.dry_run.rejected, 0);
    assert_eq!(dry_run.dry_run.conflicts, 0);

    assert!(matches!(
        update::<ApiResult<ImportPlanRecord>>(
            &pic,
            import,
            owner,
            "import_approve_plan",
            encode_args((
                ImportDecisionInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    plan_key: "plan-1".to_owned(),
                    reason: "self approval".to_owned(),
                },
                "approve-self-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(ImportErrorCanister::InvalidInput(_))
    ));
    let approved = update::<ApiResult<ImportPlanRecord>>(
        &pic,
        import,
        member,
        "import_approve_plan",
        encode_args((
            ImportDecisionInput {
                organization_id: organization.id.clone(),
                location_id: location.id.clone(),
                plan_key: "plan-1".to_owned(),
                reason: "independent approval".to_owned(),
            },
            "approve-key-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member independently approves");
    assert_eq!(
        approved.plan.approval.status,
        ImportApprovalStatus::Approved
    );
    assert_eq!(
        approved.plan.approval.approved_by.as_deref(),
        Some(member.to_text().as_str())
    );

    assert!(matches!(
        update::<ApiResult<ImportExecutionRecord>>(
            &pic,
            import,
            owner,
            "import_apply",
            encode_args((
                ImportApplyInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    plan_key: "plan-1".to_owned(),
                    target_receipts: vec![ImportTargetReceipt {
                        payload_digest: HASH_A.to_owned(),
                        ..target_receipt()
                    }],
                },
                "apply-bad-receipt-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(ImportErrorCanister::InvalidInput(_))
    ));
    let execution = update::<ApiResult<ImportExecutionRecord>>(
        &pic,
        import,
        owner,
        "import_apply",
        encode_args((
            ImportApplyInput {
                organization_id: organization.id.clone(),
                location_id: location.id.clone(),
                plan_key: "plan-1".to_owned(),
                target_receipts: vec![target_receipt()],
            },
            "apply-key-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("complete target receipts record apply");
    assert_eq!(execution.reconciliation.applied, 1);
    assert!(execution.reconciliation.reconciles());
    assert_eq!(
        update::<ApiResult<ImportExecutionRecord>>(
            &pic,
            import,
            owner,
            "import_get_execution",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "plan-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("read execution"),
        execution
    );

    assert!(matches!(
        update::<ApiResult<ImportExecutionRecord>>(
            &pic,
            import,
            owner,
            "import_rollback",
            encode_args((
                ImportRollbackInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    plan_key: "plan-1".to_owned(),
                    reason: "not original approver".to_owned(),
                    target_receipts: vec![target_receipt()],
                },
                "rollback-owner-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(ImportErrorCanister::InvalidInput(_))
    ));
    let rolled_back = update::<ApiResult<ImportExecutionRecord>>(
        &pic,
        import,
        member,
        "import_rollback",
        encode_args((
            ImportRollbackInput {
                organization_id: organization.id.clone(),
                location_id: location.id.clone(),
                plan_key: "plan-1".to_owned(),
                reason: "source rollback".to_owned(),
                target_receipts: vec![target_receipt()],
            },
            "rollback-key-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("original approver records rollback");
    assert_eq!(rolled_back.reconciliation.rolled_back, 1);
    assert_eq!(rolled_back.reconciliation.applied, 0);
    let tombstone = update::<ApiResult<ImportTombstone>>(
        &pic,
        import,
        member,
        "import_get_tombstone",
        encode_args((
            organization.id.clone(),
            location.id.clone(),
            "plan-1".to_owned(),
            "record-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("tombstone read");
    assert_eq!(tombstone.target_id, "target-1");
    assert_eq!(tombstone.reason, "source rollback");
    assert!(matches!(
        update::<ApiResult<ImportExecutionRecord>>(
            &pic,
            import,
            member,
            "import_rollback",
            encode_args((
                ImportRollbackInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    plan_key: "plan-1".to_owned(),
                    reason: "double rollback".to_owned(),
                    target_receipts: vec![target_receipt()],
                },
                "rollback-double-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(ImportErrorCanister::InvalidInput(_))
    ));

    let audit = query::<ApiResult<ImportAuditPage>>(
        &pic,
        import,
        owner,
        "import_list_audit",
        encode_args((None::<u64>, None::<u16>)).unwrap(),
    )
    .expect("controller reads audit");
    for action in [
        "import_plan_created",
        "import_dry_run_recorded",
        "import_plan_approved",
        "import_apply_recorded",
        "import_rollback_recorded",
    ] {
        assert!(
            audit.entries.iter().any(|entry| entry.action == action),
            "missing audit action {action}"
        );
    }

    pic.upgrade_canister(
        import,
        wasm_from("KOKONUT_IMPORT_WASM", "kokonut_import_canister.wasm"),
        encode_args(()).unwrap(),
        Some(owner),
    )
    .expect("import state must survive upgrade");
    assert_eq!(
        update::<ApiResult<ImportPlanRecord>>(
            &pic,
            import,
            owner,
            "import_create_plan",
            encode_args((
                plan_input(&organization.id, &location.id),
                "plan-key-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("plan receipt survives upgrade"),
        plan
    );
    assert_eq!(
        update::<ApiResult<ImportExecutionRecord>>(
            &pic,
            import,
            owner,
            "import_get_execution",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "plan-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("execution survives upgrade")
        .reconciliation
        .rolled_back,
        1
    );

    let _: CoreMembership = update::<Result<CoreMembership, CoreError>>(
        &pic,
        core,
        owner,
        "revoke_membership",
        encode_args((
            organization.id.clone(),
            member,
            "import-member-revoke-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner revokes member");
    assert!(matches!(
        update::<ApiResult<ImportPlanRecord>>(
            &pic,
            import,
            member,
            "import_get_plan",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "plan-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(ImportErrorCanister::NotFound)
    ));
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "import-member-readd-1",
    );
    assert_eq!(
        update::<ApiResult<ImportPlanRecord>>(
            &pic,
            import,
            member,
            "import_approve_plan",
            encode_args((
                ImportDecisionInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    plan_key: "plan-1".to_owned(),
                    reason: "independent approval".to_owned(),
                },
                "approve-key-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("re-authorized approver replays original approval")
        .plan
        .approval
        .approved_by
        .as_deref(),
        Some(member.to_text().as_str())
    );
    assert_eq!(
        dry_run.dry_run.results[0].status,
        ImportRecordStatus::Pending
    );
}
