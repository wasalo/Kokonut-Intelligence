//! Phase 6 true-cost controls PocketIC. Disposable, no production/credit.
use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    Budget, BudgetInput, CapitalFlow, CapitalFlowInput, CoreError, CostAllocation,
    CostAllocationInput, CostCategory, LedgerEntryKind, Membership, MembershipRole, Organization,
    Profile, Reconciliation, ReconciliationInput, Reserve, ReserveInput, ReserveStatus,
    TrueCostEntry, TrueCostEntryInput, ValuationMethod,
};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;
use std::path::PathBuf;
type ApiResult<T> = Result<T, CoreError>;
fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .unwrap()
        .to_path_buf()
}
fn wasm() -> Vec<u8> {
    let path = match std::env::var("KOKONUT_CORE_WASM") {
        Ok(path) => PathBuf::from(path),
        Err(_) => repo_root().join("target/wasm32-unknown-unknown/release/kokonut_core.wasm"),
    };
    std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}
fn new_pic() -> PocketIc {
    let mut builder = PocketIcBuilder::new().with_application_subnet();
    let server = repo_root().join("target/pocket-ic-bin/pocket-ic");
    if let Ok(path) = std::env::var("POCKET_IC_BIN") {
        builder = builder.with_server_binary(PathBuf::from(path));
    } else if server.exists() {
        builder = builder.with_server_binary(server);
    }
    builder.build()
}
fn user(tag: &[u8]) -> Principal {
    Principal::self_authenticating(tag)
}
fn update<T: CandidType + DeserializeOwned>(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    method: &str,
    args: Vec<u8>,
) -> T {
    let response = pic
        .update_call(canister, caller, method, args)
        .unwrap_or_else(|e| panic!("{method} rejected: {e:?}"));
    decode_one(&response).unwrap_or_else(|e| panic!("{method} decode: {e}"))
}
fn key(tag: &str) -> String {
    format!("true-cost-controls-{tag}")
}
fn create_org(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    name: &str,
    idem: &str,
) -> Organization {
    update::<ApiResult<Profile>>(
        pic,
        canister,
        caller,
        "create_my_profile",
        encode_args(()).unwrap(),
    )
    .unwrap();
    update::<ApiResult<Organization>>(
        pic,
        canister,
        caller,
        "create_organization",
        encode_args((name.to_owned(), key(idem))).unwrap(),
    )
    .unwrap()
}
fn location(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
) -> Location {
    let input = LocationInput {
        organization_id: organization_id.to_owned(),
        name: "Kokonut Adelphi".into(),
        slug: format!("kokonut-adelphi-{organization_id}"),
        country: "Kenya".into(),
        region: "Western".into(),
        sub_region: None,
        timezone: "Africa/Nairobi".into(),
        latitude: 0.0,
        longitude: 0.0,
    };
    update::<ApiResult<Location>>(
        pic,
        canister,
        caller,
        "create_my_location",
        encode_args((input, key("location"))).unwrap(),
    )
    .unwrap()
}
fn entry(
    organization_id: &str,
    location_id: &str,
    entry_key: &str,
    kind: LedgerEntryKind,
    amount: i64,
) -> TrueCostEntryInput {
    let category = if matches!(
        kind,
        LedgerEntryKind::MarketCost | LedgerEntryKind::MarketRevenue
    ) {
        None
    } else {
        Some(CostCategory::Environmental)
    };
    TrueCostEntryInput {
        organization_id: organization_id.to_owned(),
        entry_key: entry_key.to_owned(),
        kind,
        amount,
        location_id: location_id.to_owned(),
        period_start_ns: 1,
        period_end_ns: 2,
        source_record: Some("source".into()),
        source_version: Some(1),
        evidence_refs: vec!["e".into()],
        cost_category: category,
        valuation_method: ValuationMethod::MarketPrice,
        description: Some("row".into()),
        cost_subcategory: None,
        affected_population: None,
        uncertainty_level: None,
    }
}
#[test]
fn true_cost_allocation_budget_flow_reserve_reconciliation_replay_independent_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"controls-owner");
    let reviewer = user(b"controls-reviewer");
    let org = create_org(&pic, canister, owner, "Kokonut Adelphi", "org");
    let organization_id = org.id.clone();
    let location = location(&pic, canister, owner, &organization_id);
    update::<ApiResult<Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization_id.clone(),
            reviewer,
            MembershipRole::Member,
            key("member"),
        ))
        .unwrap(),
    )
    .unwrap();
    update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        owner,
        "record_true_cost_entry",
        encode_args((
            entry(
                &organization_id,
                &location.id,
                "cost-1",
                LedgerEntryKind::MarketCost,
                1000,
            ),
            key("cost-create"),
        ))
        .unwrap(),
    )
    .unwrap();
    update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        reviewer,
        "verify_true_cost_entry",
        encode_args((
            organization_id.clone(),
            "cost-1".to_owned(),
            "checked".to_owned(),
            key("cost-verify"),
        ))
        .unwrap(),
    )
    .unwrap();
    update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        owner,
        "record_true_cost_entry",
        encode_args((
            entry(
                &organization_id,
                &location.id,
                "hidden-1",
                LedgerEntryKind::HiddenCost,
                450,
            ),
            key("hidden-create"),
        ))
        .unwrap(),
    )
    .unwrap();
    let allocation_input = CostAllocationInput {
        organization_id: organization_id.clone(),
        allocation_key: "allocation-1".into(),
        source_entry_key: "cost-1".into(),
        target_entry_key: "hidden-1".into(),
        amount: 400,
        reason: "allocate".into(),
        evidence_refs: vec!["allocation-evidence".into()],
    };
    let allocation = update::<ApiResult<CostAllocation>>(
        &pic,
        canister,
        owner,
        "record_cost_allocation",
        encode_args((allocation_input.clone(), key("allocation"))).unwrap(),
    )
    .unwrap();
    assert_eq!(allocation.amount.0, 400);
    let allocation_replay = update::<ApiResult<CostAllocation>>(
        &pic,
        canister,
        owner,
        "record_cost_allocation",
        encode_args((allocation_input.clone(), key("allocation"))).unwrap(),
    )
    .unwrap();
    assert_eq!(allocation_replay, allocation);
    let mut over = allocation_input.clone();
    over.allocation_key = "over".into();
    over.amount = 700;
    assert!(update::<ApiResult<CostAllocation>>(
        &pic,
        canister,
        owner,
        "record_cost_allocation",
        encode_args((over, key("over"))).unwrap()
    )
    .is_err());
    let budget_input = BudgetInput {
        organization_id: organization_id.clone(),
        budget_key: "budget-1".into(),
        period_start_ns: 1,
        period_end_ns: 2,
        planned: 1000,
        actual: 1250,
        reason: "season".into(),
    };
    let budget = update::<ApiResult<Budget>>(
        &pic,
        canister,
        reviewer,
        "record_true_cost_budget",
        encode_args((budget_input.clone(), key("budget"))).unwrap(),
    )
    .unwrap();
    assert_eq!(budget.variance().unwrap().0, 250);
    let budget_replay = update::<ApiResult<Budget>>(
        &pic,
        canister,
        reviewer,
        "record_true_cost_budget",
        encode_args((budget_input, key("budget"))).unwrap(),
    )
    .unwrap();
    assert_eq!(budget_replay, budget);
    let flow_input = CapitalFlowInput {
        organization_id: organization_id.clone(),
        flow_key: "flow-1".into(),
        from: "financial".into(),
        to: "natural".into(),
        amount: 100,
        reason: "reinvest".into(),
        evidence_refs: vec!["flow-evidence".into()],
    };
    let flow = update::<ApiResult<CapitalFlow>>(
        &pic,
        canister,
        reviewer,
        "record_capital_flow",
        encode_args((flow_input.clone(), key("flow"))).unwrap(),
    )
    .unwrap();
    assert_eq!(flow.amount.0, 100);
    let flow_replay = update::<ApiResult<CapitalFlow>>(
        &pic,
        canister,
        reviewer,
        "record_capital_flow",
        encode_args((flow_input, key("flow"))).unwrap(),
    )
    .unwrap();
    assert_eq!(flow_replay, flow);
    let reserve_input = ReserveInput {
        organization_id: organization_id.clone(),
        reserve_key: "reserve-1".into(),
        amount: 500,
        reason: "reserve".into(),
    };
    let reserve = update::<ApiResult<Reserve>>(
        &pic,
        canister,
        owner,
        "propose_true_cost_reserve",
        encode_args((reserve_input.clone(), key("reserve-propose"))).unwrap(),
    )
    .unwrap();
    assert_eq!(reserve.status, ReserveStatus::Proposed);
    assert!(update::<ApiResult<Reserve>>(
        &pic,
        canister,
        owner,
        "approve_true_cost_reserve",
        encode_args((
            organization_id.clone(),
            "reserve-1".to_owned(),
            "self".to_owned(),
            key("reserve-self")
        ))
        .unwrap()
    )
    .is_err());
    let approved = update::<ApiResult<Reserve>>(
        &pic,
        canister,
        reviewer,
        "approve_true_cost_reserve",
        encode_args((
            organization_id.clone(),
            "reserve-1".to_owned(),
            "approve".to_owned(),
            key("reserve-approve"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(approved.status, ReserveStatus::Approved);
    assert_eq!(
        approved.approved_by.as_deref(),
        Some(reviewer.to_text().as_str())
    );
    let approve_replay = update::<ApiResult<Reserve>>(
        &pic,
        canister,
        reviewer,
        "approve_true_cost_reserve",
        encode_args((
            organization_id.clone(),
            "reserve-1".to_owned(),
            "approve".to_owned(),
            key("reserve-approve"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(approve_replay, approved);
    let reject_reserve_input = ReserveInput {
        organization_id: organization_id.clone(),
        reserve_key: "reserve-2".into(),
        amount: 500,
        reason: "reserve".into(),
    };
    update::<ApiResult<Reserve>>(
        &pic,
        canister,
        owner,
        "propose_true_cost_reserve",
        encode_args((reject_reserve_input, key("reserve-2-propose"))).unwrap(),
    )
    .unwrap();
    let rejected = update::<ApiResult<Reserve>>(
        &pic,
        canister,
        reviewer,
        "reject_true_cost_reserve",
        encode_args((
            organization_id.clone(),
            "reserve-2".to_owned(),
            "reject".to_owned(),
            key("reserve-2-reject"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(rejected.status, ReserveStatus::Rejected);
    let reconciliation_input = ReconciliationInput {
        organization_id: organization_id.clone(),
        reconciliation_key: "reconciliation-1".into(),
        expected: 1000,
        actual: 1000,
        reason: "reconciled".into(),
    };
    let reconciliation = update::<ApiResult<Reconciliation>>(
        &pic,
        canister,
        reviewer,
        "reconcile_true_cost",
        encode_args((reconciliation_input, key("reconcile"))).unwrap(),
    )
    .unwrap();
    assert!(reconciliation.balanced());
    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"controls-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    let allocation_after = update::<ApiResult<CostAllocation>>(
        &pic,
        canister,
        owner,
        "record_cost_allocation",
        encode_args((allocation_input, key("allocation"))).unwrap(),
    )
    .unwrap();
    assert_eq!(allocation_after, allocation);
}
