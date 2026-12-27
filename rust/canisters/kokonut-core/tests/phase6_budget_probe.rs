//! Phase 6 `budget-instrumentation` probe. `#[ignore]`; disposable PocketIC.
use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    BatchInput, CoreError, CostAllocationInput, FarmActivityInput, FarmActivityType, HarvestInput,
    InventoryItemInput, LedgerEntryKind, Membership, MembershipRole, MetricComputationRequest,
    MetricDefinition, MetricInput, MetricInputPayload, MetricUnit, MetricValue, Organization,
    Profile, QuantityUnit, SourceRecordRef, TrueCostEntry, TrueCostEntryInput, ValuationMethod,
};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;
use std::path::PathBuf;
type ApiResult<T> = Result<T, CoreError>;
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .unwrap()
        .to_path_buf()
}
fn wasm() -> Vec<u8> {
    let path = match std::env::var("KOKONUT_CORE_WASM") {
        Ok(path) => PathBuf::from(path),
        Err(_) => root().join("target/wasm32-unknown-unknown/release/kokonut_core.wasm"),
    };
    std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}
fn new_pic() -> PocketIc {
    let mut builder = PocketIcBuilder::new().with_application_subnet();
    let server = root().join("target/pocket-ic-bin/pocket-ic");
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
    format!("phase6-budget-{tag}")
}
fn setup(
    pic: &PocketIc,
    canister: Principal,
    tag: &[u8],
) -> (Principal, Organization, Location, Principal) {
    let owner = user(tag);
    let _ = update::<ApiResult<Profile>>(
        pic,
        canister,
        owner,
        "create_my_profile",
        encode_args(()).unwrap(),
    )
    .unwrap();
    let org = update::<ApiResult<Organization>>(
        pic,
        canister,
        owner,
        "create_organization",
        encode_args(("Kokonut Adelphi".to_owned(), key("org"))).unwrap(),
    )
    .unwrap();
    let input = LocationInput {
        organization_id: org.id.clone(),
        name: "Kokonut Adelphi".into(),
        slug: format!("kokonut-adelphi-{}", org.id),
        country: "Kenya".into(),
        region: "Western".into(),
        sub_region: None,
        timezone: "Africa/Nairobi".into(),
        latitude: 0.0,
        longitude: 0.0,
    };
    let location = update::<ApiResult<Location>>(
        pic,
        canister,
        owner,
        "create_my_location",
        encode_args((input, key("location"))).unwrap(),
    )
    .unwrap();
    let reviewer = user(b"phase6-budget-reviewer");
    update::<ApiResult<Membership>>(
        pic,
        canister,
        owner,
        "add_member",
        encode_args((
            org.id.clone(),
            reviewer,
            MembershipRole::Member,
            key("member"),
        ))
        .unwrap(),
    )
    .unwrap();
    (owner, org, location, reviewer)
}
fn controller(pic: &PocketIc, canister: Principal, tag: &[u8]) -> Principal {
    let current = pic.get_controllers(canister)[0];
    let controller = user(tag);
    pic.set_controllers(canister, Some(current), vec![controller])
        .unwrap();
    controller
}
#[test]
#[ignore]
fn phase6_budget_probe() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let (owner, organization, location, reviewer) = setup(&pic, canister, b"phase6-budget-owner");
    let controller = controller(&pic, canister, b"phase6-budget-controller");
    let before = pic.cycle_balance(canister);
    let mut cycle_mark = before;
    let farm = update::<ApiResult<kokonut_core::FarmActivity>>(
        &pic,
        canister,
        owner,
        "create_farm_activity",
        encode_args((
            FarmActivityInput {
                organization_id: organization.id.clone(),
                activity_key: "activity-1".into(),
                location_id: location.id.clone(),
                plot_id: None,
                crop_cycle_id: None,
                activity_type: FarmActivityType::Irrigation,
                activity_date: "2026-12-09".into(),
                description: Some("budget".into()),
                evidence_refs: vec!["evidence-1".into()],
                source_record: Some("source".into()),
                source_version: Some(1),
                details: kokonut_core::FarmActivityDetails::default(),
            },
            key("farm"),
        ))
        .unwrap(),
    )
    .unwrap();
    let _ = farm;
    let cycle_now = pic.cycle_balance(canister);
    println!(
        "phase6_budget label=farm_activity_cycles cycles_spent={}",
        cycle_mark.saturating_sub(cycle_now)
    );
    cycle_mark = cycle_now;
    let inventory = update::<ApiResult<kokonut_core::InventoryItem>>(
        &pic,
        canister,
        owner,
        "create_inventory_item",
        encode_args((
            InventoryItemInput {
                organization_id: organization.id.clone(),
                item_key: "maize".into(),
                name: "Maize".into(),
                location_id: location.id.clone(),
                unit: QuantityUnit::Kilogram,
                initial_on_hand: 100,
                evidence_refs: vec!["evidence-1".into()],
                source_record: Some("source".into()),
                source_version: Some(1),
                item_type: None,
                supplier: None,
                storage_location: None,
                notes: None,
                unit_cost_ten_thousandths: None,
                total_cost_hundredths: None,
                currency: None,
                schema_version: None,
                source_system: None,
                source_id: None,
            },
            key("inventory"),
        ))
        .unwrap(),
    )
    .unwrap();
    let _ = inventory;
    let cycle_now = pic.cycle_balance(canister);
    println!(
        "phase6_budget label=inventory_cycles cycles_spent={}",
        cycle_mark.saturating_sub(cycle_now)
    );
    cycle_mark = cycle_now;
    let harvest = update::<ApiResult<kokonut_core::Harvest>>(
        &pic,
        canister,
        owner,
        "record_harvest",
        encode_args((
            HarvestInput {
                organization_id: organization.id.clone(),
                harvest_key: "harvest-1".into(),
                location_id: location.id.clone(),
                plot_id: None,
                crop_cycle_id: None,
                harvest_date: "2026-12-09".into(),
                quantity: 100,
                unit: QuantityUnit::Kilogram,
                loss_quantity: Some(5),
                loss_reason: Some("loss".into()),
                quality_grade: Some("A".into()),
                destination: Some("storage".into()),
                evidence_refs: vec!["evidence-1".into()],
                source_record: Some("source".into()),
                source_version: Some(1),
                notes: None,
                evidence_hashes: Vec::new(),
                loss_estimated_value_hundredths: None,
                loss_unit: None,
                schema_version: None,
                source_system: None,
                source_id: None,
            },
            key("harvest"),
        ))
        .unwrap(),
    )
    .unwrap();
    let _ = harvest;
    let cycle_now = pic.cycle_balance(canister);
    println!(
        "phase6_budget label=harvest_cycles cycles_spent={}",
        cycle_mark.saturating_sub(cycle_now)
    );
    cycle_mark = cycle_now;
    let batch = update::<ApiResult<kokonut_core::Batch>>(
        &pic,
        canister,
        owner,
        "create_batch",
        encode_args((
            BatchInput {
                organization_id: organization.id.clone(),
                batch_key: "batch-1".into(),
                name: "Maize batch".into(),
                location_id: location.id.clone(),
                plot_id: None,
                crop_cycle_id: None,
                harvest_key: None,
                quantity: 100,
                unit: QuantityUnit::Kilogram,
                harvest_date: "2026-12-09".into(),
                crop_name: None,
                variety: None,
                organic: None,
                expiry_date: None,
                notes: None,
                origin_point: None,
                origin_farm_name: None,
                source_system: None,
                source_id: None,
                source_record: Some("source".into()),
                source_version: Some(1),
            },
            key("batch"),
        ))
        .unwrap(),
    )
    .unwrap();
    let _ = batch;
    let custody = update::<ApiResult<kokonut_core::TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transfer_custody",
        encode_args((
            organization.id.clone(),
            "batch-1".to_owned(),
            reviewer,
            "storage".to_owned(),
            30u64,
            "custody".to_owned(),
            None::<String>,
            None::<String>,
            None::<String>,
            vec!["evidence-1".to_owned()],
            key("custody"),
            None::<kokonut_core::CustodyDetailsInput>,
        ))
        .unwrap(),
    )
    .unwrap();
    let _ = custody;
    let cycle_now = pic.cycle_balance(canister);
    println!(
        "phase6_budget label=traceability_custody_cycles cycles_spent={}",
        cycle_mark.saturating_sub(cycle_now)
    );
    cycle_mark = cycle_now;
    let entry_input = TrueCostEntryInput {
        organization_id: organization.id.clone(),
        entry_key: "cost-1".into(),
        kind: LedgerEntryKind::MarketCost,
        amount: 1000,
        location_id: location.id.clone(),
        period_start_ns: 1,
        period_end_ns: 2,
        source_record: Some("source".into()),
        source_version: Some(1),
        evidence_refs: vec!["evidence-1".into()],
        cost_category: None,
        valuation_method: ValuationMethod::MarketPrice,
        description: Some("cost".into()),
        cost_subcategory: None,
        affected_population: None,
        uncertainty_level: None,
        source_system: None,
        source_id: None,
    };
    let entry = update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        owner,
        "record_true_cost_entry",
        encode_args((entry_input, key("entry"))).unwrap(),
    )
    .unwrap();
    let _ = entry;
    let cycle_now = pic.cycle_balance(canister);
    println!(
        "phase6_budget label=true_cost_entry_cycles cycles_spent={}",
        cycle_mark.saturating_sub(cycle_now)
    );
    cycle_mark = cycle_now;
    let verified = update::<ApiResult<TrueCostEntry>>(
        &pic,
        canister,
        reviewer,
        "verify_true_cost_entry",
        encode_args((
            organization.id.clone(),
            "cost-1".to_owned(),
            "verified".to_owned(),
            key("verify"),
        ))
        .unwrap(),
    )
    .unwrap();
    let _ = verified;
    let cycle_now = pic.cycle_balance(canister);
    println!(
        "phase6_budget label=true_cost_verify_cycles cycles_spent={}",
        cycle_mark.saturating_sub(cycle_now)
    );
    cycle_mark = cycle_now;
    let allocation = CostAllocationInput {
        organization_id: organization.id.clone(),
        allocation_key: "allocation-1".into(),
        source_entry_key: "cost-1".into(),
        target_entry_key: "cost-1".into(),
        amount: 400,
        reason: "allocate".into(),
        evidence_refs: vec!["evidence-1".into()],
    };
    let allocation = update::<ApiResult<kokonut_core::CostAllocation>>(
        &pic,
        canister,
        owner,
        "record_cost_allocation",
        encode_args((allocation, key("allocate"))).unwrap(),
    )
    .unwrap();
    let _ = allocation;
    let cycle_now = pic.cycle_balance(canister);
    println!(
        "phase6_budget label=true_cost_allocation_cycles cycles_spent={}",
        cycle_mark.saturating_sub(cycle_now)
    );
    cycle_mark = cycle_now;
    let definition = MetricDefinition {
        metric_key: "soil_carbon_delta".into(),
        version: 1,
        formula: kokonut_core::FormulaId::SoilCarbonDelta,
        display_name: "Soil Carbon Delta".into(),
        unit: MetricUnit::TonnesPerHectare,
        scale: 4,
        active: true,
    };
    let _ = update::<ApiResult<MetricDefinition>>(
        &pic,
        canister,
        controller,
        "register_metric_definition",
        encode_args((definition,)).unwrap(),
    )
    .unwrap();
    let request = MetricComputationRequest {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        metric_key: "soil_carbon_delta".into(),
        formula_version: 1,
        period_start_ns: Some(1),
        period_end_ns: Some(2),
        input: MetricInput {
            payload: MetricInputPayload::SoilCarbonDelta(
                kokonut_metric::model::SoilCarbonDeltaInput {
                    baseline_scaled: 10_000,
                    after_scaled: 11_250,
                },
            ),
            source_records: vec![
                SourceRecordRef {
                    kind: "soil_carbon_measurement".into(),
                    id: "baseline-1".into(),
                },
                SourceRecordRef {
                    kind: "soil_carbon_measurement".into(),
                    id: "after-1".into(),
                },
            ],
        },
        public_consent: false,
        public_summary: None,
    };
    let metric = update::<ApiResult<MetricValue>>(
        &pic,
        canister,
        owner,
        "compute_metric",
        encode_args((request, key("metric"))).unwrap(),
    )
    .unwrap();
    let metric = update::<ApiResult<MetricValue>>(
        &pic,
        canister,
        reviewer,
        "reject_metric_value",
        encode_args((
            organization.id.clone(),
            metric.id,
            "reject".to_owned(),
            key("metric-reject"),
        ))
        .unwrap(),
    )
    .unwrap();
    let _ = metric;
    let cycle_now = pic.cycle_balance(canister);
    println!(
        "phase6_budget label=metric_reject_cycles cycles_spent={}",
        cycle_mark.saturating_sub(cycle_now)
    );
    let after = pic.cycle_balance(canister);
    println!("phase6_budget label=probe_cycles cycles_before={before} cycles_after={after} cycles_spent={}",before.saturating_sub(after));
    let logs = pic.fetch_canister_logs(canister, controller).expect("logs");
    for record in logs {
        let content = String::from_utf8_lossy(&record.content);
        if content.contains("phase6_budget") {
            println!("{content}");
        }
    }
}
