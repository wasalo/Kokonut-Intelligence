//! Phase 6 true-cost canister acceptance. Disposable, no production.
use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    CoreError, CostCategory, LedgerEntryKind, LedgerEntryStatus, Membership, MembershipRole,
    Organization, Profile, TrueCostEntry, TrueCostEntryInput, TrueCostEntryPage, TrueCostStatement,
    ValuationMethod,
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
fn query<T: CandidType + DeserializeOwned>(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    method: &str,
    args: Vec<u8>,
) -> T {
    let response = pic
        .query_call(canister, caller, method, args)
        .unwrap_or_else(|e| panic!("{method} rejected: {e:?}"));
    decode_one(&response).unwrap_or_else(|e| panic!("{method} decode: {e}"))
}
fn key(tag: &str) -> String {
    format!("true-cost-{tag}")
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
fn entry_input(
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
        source_record: Some("legacy-true-cost".into()),
        source_version: Some(1),
        evidence_refs: vec![format!("{entry_key}-evidence")],
        cost_category: category,
        valuation_method: ValuationMethod::MarketPrice,
        description: Some("true-cost row".into()),
        cost_subcategory: None,
        affected_population: None,
        uncertainty_level: None,
        source_system: None,
        source_id: None,
    }
}
#[test]
fn true_cost_ledger_verified_only_statement_allocation_budget_capital_flow_reserve_reconciliation_replay_paging_upgrade(
) {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"true-cost-owner");
    let reviewer = user(b"true-cost-reviewer");
    let foreign = user(b"true-cost-foreign");
    let organization = create_org(&pic, canister, owner, "Kokonut Adelphi", "org-a");
    let organization_id = organization.id.clone();
    let location = location(&pic, canister, owner, &organization_id);
    let _other = create_org(&pic, canister, foreign, "Foreign", "org-b");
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
    let cost_input = entry_input(
        &organization_id,
        &location.id,
        "cost-1",
        LedgerEntryKind::MarketCost,
        1_000,
    );
    let cost_idem = key("cost-create");
    let cost = update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        owner,
        "record_true_cost_entry",
        encode_args((cost_input.clone(), cost_idem.clone())).unwrap(),
    )
    .unwrap();
    assert_eq!(cost.amount, 1_000);
    assert_eq!(cost.status, LedgerEntryStatus::Draft);
    let replay = update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        owner,
        "record_true_cost_entry",
        encode_args((cost_input.clone(), cost_idem.clone())).unwrap(),
    )
    .unwrap();
    assert_eq!(replay, cost);
    let mut metadata_input = entry_input(
        &organization_id,
        &location.id,
        "meta-cost-1",
        LedgerEntryKind::HiddenCost,
        250,
    );
    metadata_input.cost_subcategory = Some("water_pollution".into());
    metadata_input.affected_population = Some("downstream community".into());
    metadata_input.uncertainty_level = Some("medium".into());
    metadata_input.source_system = Some("legacy-true-cost".into());
    metadata_input.source_id = Some("legacy-true-cost-1".into());
    let metadata_entry = update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        owner,
        "record_true_cost_entry",
        encode_args((metadata_input.clone(), key("meta-cost"))).unwrap(),
    )
    .unwrap();
    assert_eq!(
        metadata_entry.cost_subcategory.as_deref(),
        Some("water_pollution")
    );
    assert_eq!(
        metadata_entry.affected_population.as_deref(),
        Some("downstream community")
    );
    assert_eq!(metadata_entry.uncertainty_level.as_deref(), Some("medium"));
    assert_eq!(
        metadata_entry.source_system.as_deref(),
        Some("legacy-true-cost")
    );
    assert_eq!(
        metadata_entry.source_id.as_deref(),
        Some("legacy-true-cost-1")
    );
    assert_eq!(metadata_entry.updated_by, Some(owner));
    let verified_metadata = update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        reviewer,
        "verify_true_cost_entry",
        encode_args((
            organization_id.clone(),
            "meta-cost-1".to_owned(),
            "checked".to_owned(),
            key("meta-cost-verify"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        verified_metadata.cost_subcategory,
        metadata_entry.cost_subcategory
    );
    let rejected_metadata = update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        reviewer,
        "reject_true_cost_entry",
        encode_args((
            organization_id.clone(),
            "meta-cost-1".to_owned(),
            "metadata check complete".to_owned(),
            key("meta-cost-reject"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(rejected_metadata.status, LedgerEntryStatus::Rejected);
    assert_eq!(
        rejected_metadata.cost_subcategory,
        metadata_entry.cost_subcategory
    );
    assert_eq!(
        rejected_metadata.affected_population,
        metadata_entry.affected_population
    );
    assert_eq!(
        rejected_metadata.uncertainty_level,
        metadata_entry.uncertainty_level
    );
    let mut bad_subcategory = metadata_input.clone();
    bad_subcategory.entry_key = "meta-bad-subcategory".into();
    bad_subcategory.cost_subcategory = Some("not_a_legacy_subcategory".into());
    assert_eq!(
        update::<ApiResult<TrueCostEntry>>(
            &pic,
            canister,
            owner,
            "record_true_cost_entry",
            encode_args((bad_subcategory, key("meta-bad-subcategory"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "cost_subcategory must be one of the source-defined values".to_owned()
        )
    );
    let mut bad_uncertainty = metadata_input.clone();
    bad_uncertainty.entry_key = "meta-bad-uncertainty".into();
    bad_uncertainty.uncertainty_level = Some("extreme".into());
    assert_eq!(
        update::<ApiResult<TrueCostEntry>>(
            &pic,
            canister,
            owner,
            "record_true_cost_entry",
            encode_args((bad_uncertainty, key("meta-bad-uncertainty"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "uncertainty_level must be one of the source-defined values".to_owned()
        )
    );
    let mut changed = cost_input.clone();
    changed.amount = 1_001;
    assert_eq!(
        update::<ApiResult<TrueCostEntry>>(
            &pic,
            canister,
            owner,
            "record_true_cost_entry",
            encode_args((changed, cost_idem.clone())).unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<TrueCostEntry>>(
            &pic,
            canister,
            owner,
            "verify_true_cost_entry",
            encode_args((
                organization_id.clone(),
                "cost-1".to_owned(),
                "checked".to_owned(),
                key("cost-verify-self")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::InvalidInput("creator cannot verify or approve own record".to_owned())
    );
    let verified_cost = update::<ApiResult<TrueCostEntry>>(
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
    assert_eq!(verified_cost.status, LedgerEntryStatus::Verified);
    let verify_replay = update::<ApiResult<TrueCostEntry>>(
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
    assert_eq!(verify_replay, verified_cost);
    assert_eq!(
        update::<ApiResult<TrueCostEntry>>(
            &pic,
            canister,
            reviewer,
            "verify_true_cost_entry",
            encode_args((
                organization_id.clone(),
                "cost-1".to_owned(),
                "changed".to_owned(),
                key("cost-verify")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    let revenue_input = entry_input(
        &organization_id,
        &location.id,
        "revenue-1",
        LedgerEntryKind::MarketRevenue,
        1_500,
    );
    update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        owner,
        "record_true_cost_entry",
        encode_args((revenue_input, key("revenue-create"))).unwrap(),
    )
    .unwrap();
    update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        reviewer,
        "verify_true_cost_entry",
        encode_args((
            organization_id.clone(),
            "revenue-1".to_owned(),
            "checked".to_owned(),
            key("revenue-verify"),
        ))
        .unwrap(),
    )
    .unwrap();
    let hidden_input = entry_input(
        &organization_id,
        &location.id,
        "hidden-1",
        LedgerEntryKind::HiddenCost,
        450,
    );
    update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        owner,
        "record_true_cost_entry",
        encode_args((hidden_input, key("hidden-create"))).unwrap(),
    )
    .unwrap();
    update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        reviewer,
        "verify_true_cost_entry",
        encode_args((
            organization_id.clone(),
            "hidden-1".to_owned(),
            "checked".to_owned(),
            key("hidden-verify"),
        ))
        .unwrap(),
    )
    .unwrap();
    let natural_input = entry_input(
        &organization_id,
        &location.id,
        "natural-1",
        LedgerEntryKind::NaturalCapital,
        273_325,
    );
    update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        owner,
        "record_true_cost_entry",
        encode_args((natural_input, key("natural-create"))).unwrap(),
    )
    .unwrap();
    update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        reviewer,
        "verify_true_cost_entry",
        encode_args((
            organization_id.clone(),
            "natural-1".to_owned(),
            "checked".to_owned(),
            key("natural-verify"),
        ))
        .unwrap(),
    )
    .unwrap();
    let social_input = entry_input(
        &organization_id,
        &location.id,
        "social-1",
        LedgerEntryKind::SocialCapital,
        240_000,
    );
    update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        owner,
        "record_true_cost_entry",
        encode_args((social_input, key("social-create"))).unwrap(),
    )
    .unwrap();
    update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        reviewer,
        "verify_true_cost_entry",
        encode_args((
            organization_id.clone(),
            "social-1".to_owned(),
            "checked".to_owned(),
            key("social-verify"),
        ))
        .unwrap(),
    )
    .unwrap();
    let rejected_input = entry_input(
        &organization_id,
        &location.id,
        "rejected-1",
        LedgerEntryKind::HiddenCost,
        999_999,
    );
    update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        owner,
        "record_true_cost_entry",
        encode_args((rejected_input, key("rejected-create"))).unwrap(),
    )
    .unwrap();
    let rejected = update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        reviewer,
        "reject_true_cost_entry",
        encode_args((
            organization_id.clone(),
            "rejected-1".to_owned(),
            "unsupported".to_owned(),
            key("rejected-reject"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(rejected.status, LedgerEntryStatus::Rejected);
    let rework = update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        reviewer,
        "rework_true_cost_entry",
        encode_args((
            organization_id.clone(),
            "rejected-1".to_owned(),
            "fix".to_owned(),
            key("rejected-rework"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(rework.status, LedgerEntryStatus::Draft);
    let statement = query::<ApiResult<TrueCostStatement>>(
        &pic,
        canister,
        owner,
        "get_true_cost_statement",
        encode_args((
            organization_id.clone(),
            Some(location.id.clone()),
            Some(1u64),
            Some(2u64),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(statement.market_cost.0, 1_000);
    assert_eq!(statement.market_revenue.0, 1_500);
    assert_eq!(statement.market_profit.0, 500);
    assert_eq!(statement.hidden_costs.0, 450);
    assert_eq!(statement.natural_capital.0, 273_325);
    assert_eq!(statement.social_capital.0, 240_000);
    assert_eq!(statement.true_profit.0, 513_375);
    let mut entries = Vec::new();
    let mut after = None;
    loop {
        let page = query::<ApiResult<TrueCostEntryPage>>(
            &pic,
            canister,
            owner,
            "list_true_cost_entries",
            encode_args((organization_id.clone(), after, Some(1u16))).unwrap(),
        )
        .unwrap();
        assert!(page.entries.len() <= 1);
        entries.extend(page.entries.into_iter().map(|entry| entry.entry_key));
        match page.next_after_entry_key {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    let mut unique = entries.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), entries.len());
    assert!(entries.contains(&"cost-1".to_owned()));
    assert!(query::<ApiResult<TrueCostEntryPage>>(
        &pic,
        canister,
        foreign,
        "list_true_cost_entries",
        encode_args((organization_id.clone(), None::<String>, None::<u16>)).unwrap()
    )
    .is_err());
    let _ = foreign;
    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"true-cost-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    let statement_after = query::<ApiResult<TrueCostStatement>>(
        &pic,
        canister,
        owner,
        "get_true_cost_statement",
        encode_args((
            organization_id.clone(),
            Some(location.id.clone()),
            None::<u64>,
            None::<u64>,
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(statement_after, statement);
    let replay_after = update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        owner,
        "record_true_cost_entry",
        encode_args((cost_input, cost_idem)).unwrap(),
    )
    .unwrap();
    assert_eq!(replay_after, cost);
}
