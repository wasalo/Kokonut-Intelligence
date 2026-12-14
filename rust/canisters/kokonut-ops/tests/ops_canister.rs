//! PocketIC coverage for the extracted controller-only `kokonut-ops` canister.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_chain_ops::{ChainFinality, ChainNetwork, ChainReadOperation};
use kokonut_ops_canister::{
    AlertLevel, BreakGlassInput, BreakGlassRecord, CanisterError as CoreError, ChainReadConfig,
    ChainReadObservation, ChainReadObservationInput, ChainReorgInput, ChainReorgRecord,
    ControllerPolicy, ControllerPolicyInput, OpsAuditPage, OwnershipTransferInput,
    OwnershipTransferRecord, RecoveryAction, RecoveryRequestStatus, ResourceAlert, ResourceBudget,
    ResourceKind, TopUpPolicy, TopUpRequestInput, TopUpRequestRecord, TopUpStatus,
};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;

type ApiResult<T> = Result<T, CoreError>;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root is three levels above the canister crate")
        .to_path_buf()
}

fn wasm() -> Vec<u8> {
    let path = match std::env::var("KOKONUT_OPS_WASM") {
        Ok(path) => PathBuf::from(path),
        Err(_) => {
            repo_root().join("target/wasm32-unknown-unknown/release/kokonut_ops_canister.wasm")
        }
    };
    std::fs::read(&path).unwrap_or_else(|error| {
        panic!(
            "cannot read the kokonut_ops_canister wasm at {}: {error}\n\
             Build it first with:\n  \
             cargo build --release --target wasm32-unknown-unknown -p kokonut_ops_canister",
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

fn install(pic: &PocketIc) -> Principal {
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    canister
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

fn audit(pic: &PocketIc, canister: Principal, caller: Principal) -> OpsAuditPage {
    update::<ApiResult<OpsAuditPage>>(
        pic,
        canister,
        caller,
        "ops_list_audit",
        encode_args((None::<u64>, None::<u16>)).unwrap(),
    )
    .expect("controller audit should be readable")
}

fn budget(budget_id: &str, warning_basis_points: u32, limit: u64) -> ResourceBudget {
    ResourceBudget {
        budget_id: budget_id.to_owned(),
        resource: ResourceKind::Cycles,
        warning_basis_points,
        limit,
        source_record: "phase-7-budget-doc".to_owned(),
        source_version: 1,
    }
}
fn top_up_policy(policy_id: &str) -> TopUpPolicy {
    TopUpPolicy {
        policy_id: policy_id.to_owned(),
        allowed_canisters: vec!["core".to_owned(), "forms".to_owned()],
        min_amount: 100,
        max_amount: 1_000,
        cooldown_ns: 60,
    }
}

fn top_up_input(request_id: &str, policy_id: &str, amount: u64, reason: &str) -> TopUpRequestInput {
    TopUpRequestInput {
        request_id: request_id.to_owned(),
        policy_id: policy_id.to_owned(),
        canister: "core".to_owned(),
        amount,
        reason: reason.to_owned(),
    }
}

#[test]
fn resource_budgets_are_controller_only_idempotent_paged_and_survive_upgrade() {
    let pic = new_pocket_ic();
    let canister = install(&pic);
    let current = pic.get_controllers(canister)[0];
    let controller = user(b"ops-budget-controller");
    pic.set_controllers(canister, Some(current), vec![controller])
        .expect("the budget test needs a non-anonymous controller");
    let outsider = user(b"ops-budget-outsider");

    let first = budget("budget-a", 8_000, 1_000);
    let created = update::<ApiResult<ResourceBudget>>(
        &pic,
        canister,
        controller,
        "ops_configure_resource_budget",
        encode_args((first.clone(), "budget-key-1".to_owned())).unwrap(),
    )
    .expect("controller must configure a budget");
    assert_eq!(created, first);

    let replay = update::<ApiResult<ResourceBudget>>(
        &pic,
        canister,
        controller,
        "ops_configure_resource_budget",
        encode_args((first.clone(), "budget-key-1".to_owned())).unwrap(),
    )
    .expect("exact replay returns the original budget");
    assert_eq!(replay, created);
    let audit_after_first = audit(&pic, canister, controller);
    assert_eq!(
        audit_after_first
            .entries
            .iter()
            .filter(|entry| entry.action == "ops_resource_budget_configured")
            .count(),
        1,
        "budget replay must not duplicate audit"
    );
    let mut changed = first.clone();
    changed.warning_basis_points = 7_000;
    assert!(matches!(
        update::<ApiResult<ResourceBudget>>(
            &pic,
            canister,
            controller,
            "ops_configure_resource_budget",
            encode_args((changed, "budget-key-1".to_owned())).unwrap(),
        ),
        Err(CoreError::IdempotencyConflict)
    ));
    assert!(matches!(
        update::<ApiResult<ResourceBudget>>(
            &pic,
            canister,
            controller,
            "ops_configure_resource_budget",
            encode_args((first.clone(), "budget-key-other".to_owned())).unwrap(),
        ),
        Err(CoreError::AlreadyExists)
    ));
    assert!(matches!(
        update::<ApiResult<ResourceBudget>>(
            &pic,
            canister,
            outsider,
            "ops_configure_resource_budget",
            encode_args((first.clone(), "budget-key-outsider".to_owned())).unwrap(),
        ),
        Err(CoreError::NotFound)
    ));
    assert!(matches!(
        query::<ApiResult<Vec<ResourceBudget>>>(
            &pic,
            canister,
            outsider,
            "ops_list_resource_budgets",
            encode_args((None::<String>, None::<u16>)).unwrap(),
        ),
        Err(CoreError::NotFound)
    ));

    let alert = |usage: u64| {
        query::<ApiResult<ResourceAlert>>(
            &pic,
            canister,
            controller,
            "ops_evaluate_resource_budget",
            encode_args(("budget-a".to_owned(), usage)).unwrap(),
        )
        .expect("controller evaluates budget")
    };
    assert_eq!(alert(799).level, AlertLevel::Ok);
    assert_eq!(alert(800).level, AlertLevel::Warning);
    assert_eq!(alert(1_000).level, AlertLevel::Critical);
    assert!(matches!(
        query::<ApiResult<ResourceAlert>>(
            &pic,
            canister,
            outsider,
            "ops_evaluate_resource_budget",
            encode_args(("budget-a".to_owned(), 1u64)).unwrap(),
        ),
        Err(CoreError::NotFound)
    ));

    let second = budget("budget-b", 5_000, 50);
    update::<ApiResult<ResourceBudget>>(
        &pic,
        canister,
        controller,
        "ops_configure_resource_budget",
        encode_args((second.clone(), "budget-key-2".to_owned())).unwrap(),
    )
    .expect("second budget");
    let first_page = query::<ApiResult<Vec<ResourceBudget>>>(
        &pic,
        canister,
        controller,
        "ops_list_resource_budgets",
        encode_args((None::<String>, Some(1u16))).unwrap(),
    )
    .expect("first budget page");
    assert_eq!(first_page, vec![first.clone()]);
    let next_after = first_page
        .last()
        .map(|budget| budget.budget_id.clone())
        .expect("a full page supplies the next cursor");
    let second_page = query::<ApiResult<Vec<ResourceBudget>>>(
        &pic,
        canister,
        controller,
        "ops_list_resource_budgets",
        encode_args((Some(next_after), Some(1u16))).unwrap(),
    )
    .expect("second budget page");
    assert_eq!(second_page, vec![second.clone()]);

    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .expect("ops state must survive upgrade");
    assert_eq!(
        query::<ApiResult<Vec<ResourceBudget>>>(
            &pic,
            canister,
            controller,
            "ops_list_resource_budgets",
            encode_args((Some("budget-a".to_owned()), Some(1u16))).unwrap(),
        )
        .expect("budget page after upgrade"),
        vec![second.clone()]
    );
    assert_eq!(
        update::<ApiResult<ResourceBudget>>(
            &pic,
            canister,
            controller,
            "ops_configure_resource_budget",
            encode_args((first.clone(), "budget-key-1".to_owned())).unwrap(),
        )
        .expect("budget replay after upgrade"),
        first
    );
    let all = query::<ApiResult<Vec<ResourceBudget>>>(
        &pic,
        canister,
        controller,
        "ops_list_resource_budgets",
        encode_args((None::<String>, None::<u16>)).unwrap(),
    )
    .expect("all budgets after upgrade");
    assert_eq!(all.len(), 2);
    let audit_after_upgrade = audit(&pic, canister, controller);
    assert_eq!(
        audit_after_upgrade
            .entries
            .iter()
            .filter(|entry| entry.action == "ops_resource_budget_configured")
            .count(),
        2,
        "two distinct budgets create two audit entries; replays add none"
    );
    assert_eq!(
        &audit_after_upgrade.entries[..audit_after_first.entries.len()],
        &audit_after_first.entries[..],
        "upgrade must preserve the existing audit history"
    );
    assert_eq!(alert(1_000).level, AlertLevel::Critical);

    // Ops audit is controller-wide, not actor-only: a successor controller can
    // read the predecessor's configuration history after rotation.
    let successor = user(b"ops-budget-successor-controller");
    pic.set_controllers(canister, Some(controller), vec![successor])
        .expect("controller rotation should be testable");
    let successor_audit = audit(&pic, canister, successor);
    assert_eq!(
        successor_audit
            .entries
            .iter()
            .filter(|entry| entry.action == "ops_resource_budget_configured")
            .count(),
        2,
        "a successor controller must read the predecessor ops audit"
    );
    assert!(successor_audit
        .entries
        .iter()
        .filter(|entry| entry.action == "ops_resource_budget_configured")
        .all(|entry| entry.subject_id.starts_with("ops/resource-budget/")));
}

#[test]
fn top_up_records_are_controller_only_idempotent_independent_and_survive_upgrade() {
    let pic = new_pocket_ic();
    let canister = install(&pic);
    let initial_controller = pic.get_controllers(canister)[0];
    let requester = user(b"ops-top-up-requester");
    let reviewer = user(b"ops-top-up-reviewer");
    pic.set_controllers(
        canister,
        Some(initial_controller),
        vec![requester, reviewer],
    )
    .expect("top-up review needs two independent controllers");
    let outsider = user(b"ops-top-up-outsider");

    let policy = top_up_policy("policy-a");
    let created = update::<ApiResult<TopUpPolicy>>(
        &pic,
        canister,
        requester,
        "ops_configure_top_up_policy",
        encode_args((policy.clone(), "policy-key-a".to_owned())).unwrap(),
    )
    .expect("a controller configures a top-up policy");
    assert_eq!(created, policy);
    assert_eq!(
        update::<ApiResult<TopUpPolicy>>(
            &pic,
            canister,
            requester,
            "ops_configure_top_up_policy",
            encode_args((policy.clone(), "policy-key-a".to_owned())).unwrap(),
        )
        .expect("exact policy replay returns the original"),
        policy
    );
    let mut changed_policy = policy.clone();
    changed_policy.max_amount = 999;
    assert!(matches!(
        update::<ApiResult<TopUpPolicy>>(
            &pic,
            canister,
            requester,
            "ops_configure_top_up_policy",
            encode_args((changed_policy, "policy-key-a".to_owned())).unwrap(),
        ),
        Err(CoreError::IdempotencyConflict)
    ));
    assert!(matches!(
        update::<ApiResult<TopUpPolicy>>(
            &pic,
            canister,
            requester,
            "ops_configure_top_up_policy",
            encode_args((policy.clone(), "policy-key-other".to_owned())).unwrap(),
        ),
        Err(CoreError::AlreadyExists)
    ));
    assert!(matches!(
        update::<ApiResult<TopUpPolicy>>(
            &pic,
            canister,
            outsider,
            "ops_configure_top_up_policy",
            encode_args((
                top_up_policy("policy-outsider"),
                "policy-key-out".to_owned()
            ))
            .unwrap(),
        ),
        Err(CoreError::NotFound)
    ));
    assert_eq!(
        query::<ApiResult<TopUpPolicy>>(
            &pic,
            canister,
            reviewer,
            "ops_get_top_up_policy",
            encode_args(("policy-a".to_owned(),)).unwrap(),
        )
        .expect("a second controller reads the policy"),
        policy
    );
    assert!(matches!(
        query::<ApiResult<TopUpPolicy>>(
            &pic,
            canister,
            outsider,
            "ops_get_top_up_policy",
            encode_args(("policy-a".to_owned(),)).unwrap(),
        ),
        Err(CoreError::NotFound)
    ));

    let second_policy = top_up_policy("policy-b");
    update::<ApiResult<TopUpPolicy>>(
        &pic,
        canister,
        requester,
        "ops_configure_top_up_policy",
        encode_args((second_policy.clone(), "policy-key-b".to_owned())).unwrap(),
    )
    .expect("second policy");
    assert_eq!(
        query::<ApiResult<Vec<TopUpPolicy>>>(
            &pic,
            canister,
            requester,
            "ops_list_top_up_policies",
            encode_args((None::<String>, Some(1u16))).unwrap(),
        )
        .expect("first policy page"),
        vec![policy.clone()]
    );
    assert_eq!(
        query::<ApiResult<Vec<TopUpPolicy>>>(
            &pic,
            canister,
            requester,
            "ops_list_top_up_policies",
            encode_args((Some("policy-a".to_owned()), Some(1u16))).unwrap(),
        )
        .expect("second policy page"),
        vec![second_policy.clone()]
    );

    let invalid = top_up_input("request-invalid", "policy-a", 99, "below policy minimum");
    assert!(matches!(
        update::<ApiResult<TopUpRequestRecord>>(
            &pic,
            canister,
            requester,
            "ops_request_top_up",
            encode_args((invalid, "request-key-invalid".to_owned())).unwrap(),
        ),
        Err(CoreError::InvalidInput(_))
    ));

    let input = top_up_input("request-a", "policy-a", 500, "  low water  ");
    let requested = update::<ApiResult<TopUpRequestRecord>>(
        &pic,
        canister,
        requester,
        "ops_request_top_up",
        encode_args((input.clone(), "request-key-a".to_owned())).unwrap(),
    )
    .expect("an allowed request is recorded");
    assert_eq!(requested.request.reason, "low water");
    assert_eq!(requested.request.status, TopUpStatus::Requested);
    assert_eq!(requested.request.requested_by, requester.to_text());
    assert_eq!(requested.policy, policy);
    assert_eq!(
        update::<ApiResult<TopUpRequestRecord>>(
            &pic,
            canister,
            requester,
            "ops_request_top_up",
            encode_args((input.clone(), "request-key-a".to_owned())).unwrap(),
        )
        .expect("exact request replay returns the original record"),
        requested
    );
    let mut changed_input = input.clone();
    changed_input.amount = 501;
    assert!(matches!(
        update::<ApiResult<TopUpRequestRecord>>(
            &pic,
            canister,
            requester,
            "ops_request_top_up",
            encode_args((changed_input, "request-key-a".to_owned())).unwrap(),
        ),
        Err(CoreError::IdempotencyConflict)
    ));
    assert!(matches!(
        update::<ApiResult<TopUpRequestRecord>>(
            &pic,
            canister,
            requester,
            "ops_request_top_up",
            encode_args((input.clone(), "request-key-other".to_owned())).unwrap(),
        ),
        Err(CoreError::AlreadyExists)
    ));
    let audit_after_request = audit(&pic, canister, requester);
    assert_eq!(
        audit_after_request
            .entries
            .iter()
            .filter(|entry| entry.action == "ops_top_up_requested")
            .count(),
        1,
        "request replay must not duplicate audit"
    );

    assert!(matches!(
        update::<ApiResult<TopUpRequestRecord>>(
            &pic,
            canister,
            requester,
            "ops_approve_top_up",
            encode_args(("request-a".to_owned(), "approve-key-self".to_owned())).unwrap(),
        ),
        Err(CoreError::InvalidInput(message)) if message.contains("cannot approve")
    ));
    assert!(matches!(
        update::<ApiResult<TopUpRequestRecord>>(
            &pic,
            canister,
            outsider,
            "ops_approve_top_up",
            encode_args(("request-a".to_owned(), "approve-key-outsider".to_owned())).unwrap(),
        ),
        Err(CoreError::NotFound)
    ));

    let approved = update::<ApiResult<TopUpRequestRecord>>(
        &pic,
        canister,
        reviewer,
        "ops_approve_top_up",
        encode_args(("request-a".to_owned(), "approve-key-a".to_owned())).unwrap(),
    )
    .expect("a different controller approves the request");
    assert_eq!(approved.request.status, TopUpStatus::Approved);
    assert_eq!(approved.request.approved_by, Some(reviewer.to_text()));
    assert_eq!(
        update::<ApiResult<TopUpRequestRecord>>(
            &pic,
            canister,
            reviewer,
            "ops_approve_top_up",
            encode_args(("request-a".to_owned(), "approve-key-a".to_owned())).unwrap(),
        )
        .expect("exact approval replay returns the recorded decision"),
        approved
    );
    assert!(matches!(
        update::<ApiResult<TopUpRequestRecord>>(
            &pic,
            canister,
            reviewer,
            "ops_reject_top_up",
            encode_args((
                "request-a".to_owned(),
                "reject-key-after-approval".to_owned()
            ))
            .unwrap(),
        ),
        Err(CoreError::InvalidInput(_))
    ));
    assert_eq!(
        query::<ApiResult<TopUpRequestRecord>>(
            &pic,
            canister,
            requester,
            "ops_get_top_up_request",
            encode_args(("request-a".to_owned(),)).unwrap(),
        )
        .expect("requester reads the decision"),
        approved
    );

    let second_input = top_up_input("request-b", "policy-b", 200, "second request");
    update::<ApiResult<TopUpRequestRecord>>(
        &pic,
        canister,
        requester,
        "ops_request_top_up",
        encode_args((second_input, "request-key-b".to_owned())).unwrap(),
    )
    .expect("second request");
    let rejected = update::<ApiResult<TopUpRequestRecord>>(
        &pic,
        canister,
        reviewer,
        "ops_reject_top_up",
        encode_args(("request-b".to_owned(), "reject-key-b".to_owned())).unwrap(),
    )
    .expect("a different controller rejects the second request");
    assert_eq!(rejected.request.status, TopUpStatus::Rejected);
    assert_eq!(rejected.request.approved_by, Some(reviewer.to_text()));

    assert_eq!(
        query::<ApiResult<Vec<TopUpRequestRecord>>>(
            &pic,
            canister,
            requester,
            "ops_list_top_up_requests",
            encode_args((None::<String>, Some(1u16))).unwrap(),
        )
        .expect("first request page"),
        vec![approved.clone()]
    );
    assert_eq!(
        query::<ApiResult<Vec<TopUpRequestRecord>>>(
            &pic,
            canister,
            requester,
            "ops_list_top_up_requests",
            encode_args((Some("request-a".to_owned()), Some(1u16))).unwrap(),
        )
        .expect("second request page"),
        vec![rejected.clone()]
    );

    // A third pending request lets a successor controller decide after the
    // requester is removed; controller authority is point-in-time.
    let third_input = top_up_input("request-c", "policy-a", 300, "successor review");
    update::<ApiResult<TopUpRequestRecord>>(
        &pic,
        canister,
        requester,
        "ops_request_top_up",
        encode_args((third_input, "request-key-c".to_owned())).unwrap(),
    )
    .expect("third request");

    let audit_before_upgrade = audit(&pic, canister, reviewer);
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(reviewer))
        .expect("top-up state must survive upgrade");
    assert_eq!(
        query::<ApiResult<TopUpRequestRecord>>(
            &pic,
            canister,
            requester,
            "ops_get_top_up_request",
            encode_args(("request-a".to_owned(),)).unwrap(),
        )
        .expect("request after upgrade"),
        approved
    );
    assert_eq!(
        query::<ApiResult<TopUpPolicy>>(
            &pic,
            canister,
            requester,
            "ops_get_top_up_policy",
            encode_args(("policy-a".to_owned(),)).unwrap(),
        )
        .expect("policy after upgrade"),
        policy
    );
    let audit_after_upgrade = audit(&pic, canister, reviewer);
    assert_eq!(audit_after_upgrade.entries, audit_before_upgrade.entries);
    assert_eq!(
        update::<ApiResult<TopUpRequestRecord>>(
            &pic,
            canister,
            requester,
            "ops_request_top_up",
            encode_args((input.clone(), "request-key-a".to_owned())).unwrap(),
        )
        .expect("request replay after upgrade"),
        requested
    );
    assert_eq!(
        update::<ApiResult<TopUpRequestRecord>>(
            &pic,
            canister,
            reviewer,
            "ops_approve_top_up",
            encode_args(("request-a".to_owned(), "approve-key-a".to_owned())).unwrap(),
        )
        .expect("decision replay after upgrade"),
        approved
    );
    assert_eq!(
        audit(&pic, canister, reviewer).entries,
        audit_after_upgrade.entries,
        "post-upgrade replays must not duplicate requests or audit"
    );

    let successor = user(b"ops-top-up-successor-controller");
    pic.set_controllers(canister, Some(reviewer), vec![successor])
        .expect("controller rotation should preserve top-up history");
    assert!(matches!(
        query::<ApiResult<TopUpRequestRecord>>(
            &pic,
            canister,
            requester,
            "ops_get_top_up_request",
            encode_args(("request-a".to_owned(),)).unwrap(),
        ),
        Err(CoreError::NotFound)
    ));
    assert_eq!(
        query::<ApiResult<TopUpRequestRecord>>(
            &pic,
            canister,
            successor,
            "ops_get_top_up_request",
            encode_args(("request-a".to_owned(),)).unwrap(),
        )
        .expect("successor reads prior controller decisions"),
        approved
    );
    let successor_decision = update::<ApiResult<TopUpRequestRecord>>(
        &pic,
        canister,
        successor,
        "ops_approve_top_up",
        encode_args(("request-c".to_owned(), "approve-key-c".to_owned())).unwrap(),
    )
    .expect("successor independently approves a pending request");
    assert_eq!(successor_decision.request.status, TopUpStatus::Approved);
    assert_eq!(
        successor_decision.request.approved_by,
        Some(successor.to_text())
    );
    assert!(matches!(
        update::<ApiResult<TopUpRequestRecord>>(
            &pic,
            canister,
            requester,
            "ops_request_top_up",
            encode_args((
                top_up_input("request-after-revocation", "policy-a", 100, "denied"),
                "request-key-revoked".to_owned()
            ))
            .unwrap(),
        ),
        Err(CoreError::NotFound)
    ));

    let final_audit = audit(&pic, canister, successor);
    for action in [
        "ops_top_up_policy_configured",
        "ops_top_up_requested",
        "ops_top_up_approved",
        "ops_top_up_rejected",
    ] {
        assert!(
            final_audit
                .entries
                .iter()
                .any(|entry| entry.action == action),
            "missing audit action {action}"
        );
    }
}

#[test]
fn controller_recovery_records_are_threshold_gated_and_survive_upgrade() {
    let pic = new_pocket_ic();
    let canister = install(&pic);
    let initial = pic.get_controllers(canister)[0];
    let controller_a = user(b"ops-recovery-controller-a");
    let controller_b = user(b"ops-recovery-controller-b");
    let controller_c = user(b"ops-recovery-controller-c");
    pic.set_controllers(
        canister,
        Some(initial),
        vec![controller_a, controller_b, controller_c],
    )
    .expect("recovery requires a controller set");
    let outsider = user(b"ops-recovery-outsider");
    let digest = "a".repeat(64);

    let policy_input = ControllerPolicyInput {
        policy_id: "policy-1".to_owned(),
        organization_id: "org-1".to_owned(),
        controllers: vec![controller_a, controller_b, controller_c],
        threshold: 2,
        recovery_principal: user(b"ops-recovery-principal"),
        reason_digest: digest.clone(),
        expires_at_ns: Some(u64::MAX),
    };
    let policy = update::<ApiResult<ControllerPolicy>>(
        &pic,
        canister,
        controller_a,
        "ops_create_controller_policy",
        encode_args((policy_input.clone(), "policy-key-1".to_owned())).unwrap(),
    )
    .expect("controller creates recovery policy");
    assert_eq!(policy.policy_id, "policy-1");
    assert_eq!(policy.configured_by, controller_a);
    assert_eq!(
        update::<ApiResult<ControllerPolicy>>(
            &pic,
            canister,
            controller_a,
            "ops_create_controller_policy",
            encode_args((policy_input.clone(), "policy-key-1".to_owned())).unwrap(),
        )
        .expect("policy replay"),
        policy
    );
    let mut changed_policy = policy_input.clone();
    changed_policy.threshold = 3;
    assert!(matches!(
        update::<ApiResult<ControllerPolicy>>(
            &pic,
            canister,
            controller_a,
            "ops_create_controller_policy",
            encode_args((changed_policy, "policy-key-1".to_owned())).unwrap(),
        ),
        Err(CoreError::IdempotencyConflict)
    ));
    assert!(matches!(
        update::<ApiResult<ControllerPolicy>>(
            &pic,
            canister,
            outsider,
            "ops_create_controller_policy",
            encode_args((policy_input.clone(), "policy-key-outsider".to_owned())).unwrap(),
        ),
        Err(CoreError::NotFound)
    ));
    assert_eq!(
        query::<ApiResult<Vec<ControllerPolicy>>>(
            &pic,
            canister,
            controller_b,
            "ops_list_controller_policies",
            encode_args((None::<String>, Some(10u16))).unwrap(),
        )
        .expect("controller lists policies"),
        vec![policy.clone()]
    );

    let break_glass_input = BreakGlassInput {
        request_id: "break-glass-1".to_owned(),
        organization_id: "org-1".to_owned(),
        policy_id: "policy-1".to_owned(),
        case_digest: digest.clone(),
        allowed_actions: vec![
            RecoveryAction::ReadEvidence,
            RecoveryAction::ReleaseEvidenceKey,
        ],
        expires_at_ns: u64::MAX,
    };
    let requested = update::<ApiResult<BreakGlassRecord>>(
        &pic,
        canister,
        controller_a,
        "ops_create_break_glass",
        encode_args((break_glass_input.clone(), "break-glass-key-1".to_owned())).unwrap(),
    )
    .expect("controller requests break glass");
    assert_eq!(requested.request.status, RecoveryRequestStatus::Requested);
    assert_eq!(requested.request.requested_by, controller_a);
    assert_eq!(
        update::<ApiResult<BreakGlassRecord>>(
            &pic,
            canister,
            controller_a,
            "ops_create_break_glass",
            encode_args((break_glass_input.clone(), "break-glass-key-1".to_owned())).unwrap(),
        )
        .expect("break-glass replay"),
        requested
    );
    assert!(matches!(
        update::<ApiResult<BreakGlassRecord>>(
            &pic,
            canister,
            controller_a,
            "ops_approve_break_glass",
            encode_args(("break-glass-1".to_owned(), "break-glass-self".to_owned())).unwrap(),
        ),
        Err(CoreError::InvalidInput(_))
    ));
    let first_approval = update::<ApiResult<BreakGlassRecord>>(
        &pic,
        canister,
        controller_b,
        "ops_approve_break_glass",
        encode_args((
            "break-glass-1".to_owned(),
            "break-glass-approve-b".to_owned(),
        ))
        .unwrap(),
    )
    .expect("first independent controller approves");
    assert_eq!(
        first_approval.request.status,
        RecoveryRequestStatus::Requested
    );
    assert_eq!(first_approval.request.approvals, vec![controller_b]);
    let approved = update::<ApiResult<BreakGlassRecord>>(
        &pic,
        canister,
        controller_c,
        "ops_approve_break_glass",
        encode_args((
            "break-glass-1".to_owned(),
            "break-glass-approve-c".to_owned(),
        ))
        .unwrap(),
    )
    .expect("threshold approval completes");
    assert_eq!(approved.request.status, RecoveryRequestStatus::Approved);
    assert_eq!(approved.request.approvals, vec![controller_b, controller_c]);
    assert_eq!(
        update::<ApiResult<BreakGlassRecord>>(
            &pic,
            canister,
            controller_c,
            "ops_approve_break_glass",
            encode_args((
                "break-glass-1".to_owned(),
                "break-glass-approve-c".to_owned()
            ))
            .unwrap(),
        )
        .expect("approval replay"),
        approved
    );
    assert_eq!(
        query::<ApiResult<Vec<BreakGlassRecord>>>(
            &pic,
            canister,
            controller_a,
            "ops_list_break_glass",
            encode_args((None::<String>, Some(10u16))).unwrap(),
        )
        .expect("controller lists break-glass requests"),
        vec![approved.clone()]
    );

    let transfer_input = OwnershipTransferInput {
        transfer_id: "transfer-1".to_owned(),
        organization_id: "org-1".to_owned(),
        policy_id: "policy-1".to_owned(),
        current_owner: controller_a,
        new_owner: outsider,
        reason_digest: digest.clone(),
        expires_at_ns: u64::MAX,
    };
    let transfer = update::<ApiResult<OwnershipTransferRecord>>(
        &pic,
        canister,
        controller_a,
        "ops_create_ownership_transfer",
        encode_args((transfer_input.clone(), "transfer-key-1".to_owned())).unwrap(),
    )
    .expect("controller requests ownership transfer record");
    assert_eq!(transfer.request.status, RecoveryRequestStatus::Requested);
    let transfer_first = update::<ApiResult<OwnershipTransferRecord>>(
        &pic,
        canister,
        controller_b,
        "ops_approve_ownership_transfer",
        encode_args(("transfer-1".to_owned(), "transfer-approve-b".to_owned())).unwrap(),
    )
    .expect("first independent controller approves transfer");
    assert_eq!(
        transfer_first.request.status,
        RecoveryRequestStatus::Requested
    );
    let transfer_approved = update::<ApiResult<OwnershipTransferRecord>>(
        &pic,
        canister,
        controller_c,
        "ops_approve_ownership_transfer",
        encode_args(("transfer-1".to_owned(), "transfer-approve-c".to_owned())).unwrap(),
    )
    .expect("threshold approval completes transfer record");
    assert_eq!(
        transfer_approved.request.status,
        RecoveryRequestStatus::Approved
    );
    assert_eq!(
        transfer_approved.request.approvals,
        vec![controller_b, controller_c]
    );
    assert!(matches!(
        update::<ApiResult<OwnershipTransferRecord>>(
            &pic,
            canister,
            outsider,
            "ops_create_ownership_transfer",
            encode_args((transfer_input.clone(), "transfer-key-out".to_owned())).unwrap(),
        ),
        Err(CoreError::NotFound)
    ));

    let audit_before = audit(&pic, canister, controller_a);
    for action in [
        "ops_controller_policy_created",
        "ops_break_glass_requested",
        "ops_break_glass_approved",
        "ops_ownership_transfer_requested",
        "ops_ownership_transfer_approved",
    ] {
        assert!(
            audit_before
                .entries
                .iter()
                .any(|entry| entry.action == action),
            "missing audit action {action}"
        );
    }

    pic.upgrade_canister(
        canister,
        wasm(),
        encode_args(()).unwrap(),
        Some(controller_a),
    )
    .expect("recovery records must survive upgrade");
    assert_eq!(
        query::<ApiResult<BreakGlassRecord>>(
            &pic,
            canister,
            controller_b,
            "ops_get_break_glass",
            encode_args(("break-glass-1".to_owned(),)).unwrap(),
        )
        .expect("break-glass record after upgrade"),
        approved
    );
    assert_eq!(
        query::<ApiResult<OwnershipTransferRecord>>(
            &pic,
            canister,
            controller_b,
            "ops_get_ownership_transfer",
            encode_args(("transfer-1".to_owned(),)).unwrap(),
        )
        .expect("transfer record after upgrade"),
        transfer_approved
    );
    assert_eq!(
        update::<ApiResult<BreakGlassRecord>>(
            &pic,
            canister,
            controller_c,
            "ops_approve_break_glass",
            encode_args((
                "break-glass-1".to_owned(),
                "break-glass-approve-c".to_owned()
            ))
            .unwrap(),
        )
        .expect("break-glass replay after upgrade"),
        approved
    );
}

#[test]
fn chain_observations_are_read_only_idempotent_and_survive_upgrade() {
    const HASH_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const HASH_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let pic = new_pocket_ic();
    let canister = install(&pic);
    let current = pic.get_controllers(canister)[0];
    let controller = user(b"ops-chain-controller");
    pic.set_controllers(canister, Some(current), vec![controller])
        .expect("the chain test needs a non-anonymous controller");
    let outsider = user(b"ops-chain-outsider");

    let config = ChainReadConfig {
        config_id: "celo-read".to_owned(),
        network: ChainNetwork::Celo,
        chain_id: 42_220,
        rpc_ref: "rpc-ref-celo".to_owned(),
        finality_confirmations: 2,
        enabled: true,
        source_record: "chain-doc".to_owned(),
        source_version: 1,
    };
    let created = update::<ApiResult<ChainReadConfig>>(
        &pic,
        canister,
        controller,
        "ops_configure_chain_read",
        encode_args((config.clone(), "chain-config-key-1".to_owned())).unwrap(),
    )
    .expect("controller records a read-only chain config");
    assert_eq!(created, config);
    assert_eq!(
        update::<ApiResult<ChainReadConfig>>(
            &pic,
            canister,
            controller,
            "ops_configure_chain_read",
            encode_args((config.clone(), "chain-config-key-1".to_owned())).unwrap(),
        )
        .expect("config replay"),
        config
    );
    let mut changed = config.clone();
    changed.finality_confirmations = 3;
    assert!(matches!(
        update::<ApiResult<ChainReadConfig>>(
            &pic,
            canister,
            controller,
            "ops_configure_chain_read",
            encode_args((changed, "chain-config-key-1".to_owned())).unwrap(),
        ),
        Err(CoreError::IdempotencyConflict)
    ));
    assert!(matches!(
        update::<ApiResult<ChainReadConfig>>(
            &pic,
            canister,
            outsider,
            "ops_configure_chain_read",
            encode_args((config.clone(), "chain-config-out".to_owned())).unwrap(),
        ),
        Err(CoreError::NotFound)
    ));
    assert_eq!(
        query::<ApiResult<Vec<ChainReadConfig>>>(
            &pic,
            canister,
            controller,
            "ops_list_chain_reads",
            encode_args((None::<String>, None::<u16>)).unwrap(),
        )
        .expect("controller lists chain configs"),
        vec![config.clone()]
    );

    let input = ChainReadObservationInput {
        config_id: "celo-read".to_owned(),
        request_id: "read-1".to_owned(),
        network: ChainNetwork::Celo,
        operation: ChainReadOperation::ReadAttestation,
        target: "attestation-uid".to_owned(),
        block_number: Some(100),
        idempotency_key: "read-idem-1".to_owned(),
        source_record: "eas".to_owned(),
        source_version: 1,
        observed_block_number: 100,
        block_hash: HASH_B.to_owned(),
        state_root: Some(HASH_A.to_owned()),
        confirmations: 2,
        response_digest: HASH_A.to_owned(),
    };
    let observation = update::<ApiResult<ChainReadObservation>>(
        &pic,
        canister,
        controller,
        "ops_record_chain_receipt",
        encode_args((input.clone(), "chain-receipt-key-1".to_owned())).unwrap(),
    )
    .expect("controller records a read receipt");
    assert_eq!(observation.finality, ChainFinality::Finalized);
    assert_eq!(observation.receipt.block_number, 100);
    assert_eq!(
        observation.receipt.observed_at_ns,
        observation.recorded_at_ns
    );
    assert_eq!(
        update::<ApiResult<ChainReadObservation>>(
            &pic,
            canister,
            controller,
            "ops_record_chain_receipt",
            encode_args((input.clone(), "chain-receipt-key-1".to_owned())).unwrap(),
        )
        .expect("receipt replay"),
        observation
    );
    let mut changed = input.clone();
    changed.response_digest = HASH_B.to_owned();
    assert!(matches!(
        update::<ApiResult<ChainReadObservation>>(
            &pic,
            canister,
            controller,
            "ops_record_chain_receipt",
            encode_args((changed, "chain-receipt-key-1".to_owned())).unwrap(),
        ),
        Err(CoreError::IdempotencyConflict)
    ));
    assert!(matches!(
        update::<ApiResult<ChainReadObservation>>(
            &pic,
            canister,
            controller,
            "ops_record_chain_receipt",
            encode_args((input.clone(), "chain-receipt-key-2".to_owned())).unwrap(),
        ),
        Err(CoreError::AlreadyExists)
    ));
    assert_eq!(
        query::<ApiResult<Vec<ChainReadObservation>>>(
            &pic,
            canister,
            controller,
            "ops_list_chain_receipts",
            encode_args((None::<String>, None::<u16>)).unwrap(),
        )
        .expect("controller lists receipts"),
        vec![observation.clone()]
    );

    let reorg = ChainReorgInput {
        network: ChainNetwork::Celo,
        block_number: 100,
        old_block_hash: HASH_A.to_owned(),
        new_block_hash: HASH_B.to_owned(),
        reason: "observed reorg".to_owned(),
    };
    let reorg_record = update::<ApiResult<ChainReorgRecord>>(
        &pic,
        canister,
        controller,
        "ops_record_chain_reorg",
        encode_args((reorg.clone(), "chain-reorg-key-1".to_owned())).unwrap(),
    )
    .expect("controller records reorg");
    assert_eq!(reorg_record.reorg.block_number, 100);
    assert_eq!(
        update::<ApiResult<ChainReorgRecord>>(
            &pic,
            canister,
            controller,
            "ops_record_chain_reorg",
            encode_args((reorg.clone(), "chain-reorg-key-1".to_owned())).unwrap(),
        )
        .expect("reorg replay"),
        reorg_record
    );
    let same_hash = ChainReorgInput {
        new_block_hash: HASH_A.to_owned(),
        ..reorg
    };
    assert!(matches!(
        update::<ApiResult<ChainReorgRecord>>(
            &pic,
            canister,
            controller,
            "ops_record_chain_reorg",
            encode_args((same_hash, "chain-reorg-bad-1".to_owned())).unwrap(),
        ),
        Err(CoreError::InvalidInput(_))
    ));
    assert_eq!(
        query::<ApiResult<Vec<ChainReorgRecord>>>(
            &pic,
            canister,
            controller,
            "ops_list_chain_reorgs",
            encode_args((None::<String>, None::<u16>)).unwrap(),
        )
        .expect("controller lists reorgs"),
        vec![reorg_record.clone()]
    );

    let audit = audit(&pic, canister, controller);
    for action in [
        "ops_chain_config_recorded",
        "ops_chain_receipt_recorded",
        "ops_chain_reorg_recorded",
    ] {
        assert!(
            audit.entries.iter().any(|entry| entry.action == action),
            "missing audit action {action}"
        );
    }

    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .expect("chain observations must survive upgrade");
    assert_eq!(
        query::<ApiResult<Vec<ChainReadObservation>>>(
            &pic,
            canister,
            controller,
            "ops_list_chain_receipts",
            encode_args((None::<String>, None::<u16>)).unwrap(),
        )
        .expect("receipts survive upgrade"),
        vec![observation]
    );
    assert_eq!(
        update::<ApiResult<ChainReadObservation>>(
            &pic,
            canister,
            controller,
            "ops_record_chain_receipt",
            encode_args((input, "chain-receipt-key-1".to_owned())).unwrap(),
        )
        .expect("receipt replay after upgrade")
        .finality,
        ChainFinality::Finalized
    );
}
