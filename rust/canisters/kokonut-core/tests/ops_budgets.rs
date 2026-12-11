//! PocketIC coverage for the controller-only `kokonut-ops` budget surface.
//!
//! Budgets are configuration records only. These tests do not execute a
//! top-up, move cycles, change controllers, or make a network call.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_core::{AlertLevel, AuditPage, CoreError, ResourceAlert, ResourceBudget, ResourceKind};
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
    let path = match std::env::var("KOKONUT_CORE_WASM") {
        Ok(path) => PathBuf::from(path),
        Err(_) => repo_root().join("target/wasm32-unknown-unknown/release/kokonut_core.wasm"),
    };
    std::fs::read(&path).unwrap_or_else(|error| {
        panic!(
            "cannot read the kokonut_core wasm at {}: {error}\n\
             Build it first with:\n  \
             cargo build --release --target wasm32-unknown-unknown -p kokonut_core",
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

fn audit(pic: &PocketIc, canister: Principal, caller: Principal) -> AuditPage {
    update::<ApiResult<AuditPage>>(
        pic,
        canister,
        caller,
        "list_my_audit",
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
