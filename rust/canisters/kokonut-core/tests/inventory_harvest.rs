//! Phase 6 PR3 PocketIC acceptance. Disposable, no external effects/production.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    BufferZone, BufferZoneConditionStatus, BufferZoneInput, BufferZonePage, BufferZoneType,
    CoreError, Harvest, HarvestContaminationRisk, HarvestHandlingRecord,
    HarvestHandlingRecordInput, HarvestHandlingRecordPage, HarvestHandlingType, HarvestInput,
    HarvestPage, HarvestStatus, InventoryAdjustmentDirection, InventoryEvent, InventoryEventPage,
    InventoryEventType, InventoryItem, InventoryItemInput, InventoryItemPage, InventoryItemType,
    Membership, MembershipRole, OrganicCertificationRecord, OrganicCertificationRecordInput,
    OrganicCertificationRecordPage, OrganicCertificationScope, OrganicCertificationStatus,
    OrganicCertificationType, OrganicChecklistResult, OrganicComplianceChecklist,
    OrganicComplianceChecklistInput, OrganicComplianceChecklistPage, OrganicInputAudit,
    OrganicInputAuditInput, OrganicInputAuditPage, OrganicInputCategory, OrganicInputSource,
    OrganicInspectionType, OrganicReadinessAssessment, OrganicReadinessAssessmentInput,
    OrganicReadinessAssessmentPage, OrganicTransitionPlan, OrganicTransitionPlanInput,
    OrganicTransitionPlanPage, OrganicTransitionStatus, Organization, Profile,
    ProhibitedSubstanceCategory, ProhibitedSubstanceComplianceStatus, ProhibitedSubstanceRecord,
    ProhibitedSubstanceRecordInput, ProhibitedSubstanceRecordPage, QuantityUnit,
};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;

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
    format!("inventory-harvest-{tag}")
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
fn create_location(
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
fn inventory_input(organization_id: &str, location_id: &str, item_key: &str) -> InventoryItemInput {
    InventoryItemInput {
        organization_id: organization_id.to_owned(),
        item_key: item_key.to_owned(),
        name: "Maize".into(),
        location_id: location_id.to_owned(),
        unit: QuantityUnit::Kilogram,
        initial_on_hand: 100,
        evidence_refs: vec!["inventory-evidence-1".into()],
        source_record: Some("legacy-inventory".into()),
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
    }
}
fn harvest_input(organization_id: &str, location_id: &str, harvest_key: &str) -> HarvestInput {
    HarvestInput {
        organization_id: organization_id.to_owned(),
        harvest_key: harvest_key.to_owned(),
        location_id: location_id.to_owned(),
        plot_id: None,
        crop_cycle_id: Some("cycle-1".into()),
        harvest_date: "2026-12-09".into(),
        quantity: 100,
        unit: QuantityUnit::Kilogram,
        loss_quantity: Some(5),
        loss_reason: Some("damage".into()),
        quality_grade: Some("A".into()),
        destination: Some("storage".into()),
        evidence_refs: vec!["harvest-evidence-1".into()],
        source_record: Some("legacy-harvest".into()),
        source_version: Some(1),
        notes: None,
        evidence_hashes: Vec::new(),
        loss_estimated_value_hundredths: None,
        loss_unit: None,
        schema_version: None,
        source_system: None,
        source_id: None,
    }
}
fn inventory(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    item_key: &str,
) -> InventoryItem {
    query::<ApiResult<InventoryItem>>(
        pic,
        canister,
        caller,
        "get_inventory_item",
        encode_args((organization_id.to_owned(), item_key.to_owned())).unwrap(),
    )
    .unwrap()
}
fn events(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    item_key: Option<String>,
) -> Vec<InventoryEvent> {
    let mut result = Vec::new();
    let mut after = None;
    loop {
        let page = query::<ApiResult<InventoryEventPage>>(
            pic,
            canister,
            caller,
            "list_inventory_events",
            encode_args((
                organization_id.to_owned(),
                item_key.clone(),
                after,
                Some(100u16),
            ))
            .unwrap(),
        )
        .unwrap();
        let next = page.next_after_event_key;
        result.extend(page.entries);
        match next {
            Some(value) => after = Some(value),
            None => break,
        }
    }
    result
}

#[test]
fn inventory_harvest_append_only_replay_reconciliation_loss_reservation_verification_paging_isolation_upgrade(
) {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"inv-owner");
    let member = user(b"inv-member");
    let foreign = user(b"inv-foreign");
    let org = create_org(&pic, canister, owner, "Kokonut Adelphi", "org-a");
    let organization_id = org.id.clone();
    let location = create_location(&pic, canister, owner, &organization_id);
    let _other = create_org(&pic, canister, foreign, "Foreign", "org-b");
    update::<ApiResult<Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization_id.clone(),
            member,
            MembershipRole::Member,
            key("member"),
        ))
        .unwrap(),
    )
    .unwrap();
    let create_input = inventory_input(&organization_id, &location.id, "maize");
    let create_idem = key("create-maize");
    assert_eq!(
        update::<ApiResult<InventoryItem>>(
            &pic,
            canister,
            member,
            "create_inventory_item",
            encode_args((create_input.clone(), key("member-create"))).unwrap()
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        query::<ApiResult<InventoryItemPage>>(
            &pic,
            canister,
            foreign,
            "list_inventory_items",
            encode_args((organization_id.clone(), None::<String>, None::<u16>)).unwrap()
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let created = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "create_inventory_item",
        encode_args((create_input.clone(), create_idem.clone())).unwrap(),
    )
    .unwrap();
    assert_eq!(created.on_hand, 100);
    assert_eq!(created.reserved, 0);
    assert_eq!(created.unit, QuantityUnit::Kilogram);
    assert_eq!(created.evidence_refs, vec!["inventory-evidence-1"]);
    assert_eq!(created.source_record.as_deref(), Some("legacy-inventory"));
    assert_eq!(created.source_version, Some(1));
    assert_eq!(created.location_id, location.id);
    assert_eq!(created.created_by, owner);
    assert!(created.reserved <= created.on_hand);
    let replay = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "create_inventory_item",
        encode_args((create_input.clone(), create_idem.clone())).unwrap(),
    )
    .unwrap();
    assert_eq!(replay, created);
    let mut changed = create_input.clone();
    changed.initial_on_hand = 101;
    assert_eq!(
        update::<ApiResult<InventoryItem>>(
            &pic,
            canister,
            owner,
            "create_inventory_item",
            encode_args((changed, create_idem.clone())).unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<InventoryItem>>(
            &pic,
            canister,
            owner,
            "create_inventory_item",
            encode_args((create_input.clone(), key("create-maize-dup"))).unwrap()
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );
    let mut bad_location = create_input.clone();
    bad_location.item_key = "bad".into();
    bad_location.location_id = "nope".into();
    assert_eq!(
        update::<ApiResult<InventoryItem>>(
            &pic,
            canister,
            owner,
            "create_inventory_item",
            encode_args((bad_location, key("bad-location"))).unwrap()
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let reserve_idem = key("reserve-30");
    let reserve_args = (
        organization_id.clone(),
        "maize".to_owned(),
        30u64,
        Some("reserved for planting".to_owned()),
        vec!["reserve-evidence".to_owned()],
        reserve_idem.clone(),
    );
    let reserved = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "reserve_inventory",
        encode_args(reserve_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!((reserved.on_hand, reserved.reserved), (100, 30));
    assert_eq!(reserved.on_hand - reserved.reserved, 70);
    let reserve_replay = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "reserve_inventory",
        encode_args(reserve_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(reserve_replay, reserved);
    let mut changed_reserve = reserve_args.clone();
    changed_reserve.3 = Some("changed".into());
    assert_eq!(
        update::<ApiResult<InventoryItem>>(
            &pic,
            canister,
            owner,
            "reserve_inventory",
            encode_args(changed_reserve).unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    let before_failed = inventory(&pic, canister, owner, &organization_id, "maize");
    assert!(update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "reserve_inventory",
        encode_args((
            organization_id.clone(),
            "maize".to_owned(),
            71u64,
            None::<String>,
            Vec::<String>::new(),
            key("over-reserve")
        ))
        .unwrap()
    )
    .is_err());
    assert!(update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "reserve_inventory",
        encode_args((
            organization_id.clone(),
            "maize".to_owned(),
            0u64,
            None::<String>,
            Vec::<String>::new(),
            key("zero")
        ))
        .unwrap()
    )
    .is_err());
    assert_eq!(
        inventory(&pic, canister, owner, &organization_id, "maize"),
        before_failed
    );

    let released = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "release_inventory",
        encode_args((
            organization_id.clone(),
            "maize".to_owned(),
            10u64,
            Some("release".to_owned()),
            Vec::<String>::new(),
            key("release-10"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!((released.on_hand, released.reserved), (100, 20));
    let consumed = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "consume_inventory",
        encode_args((
            organization_id.clone(),
            "maize".to_owned(),
            20u64,
            Some("used".to_owned()),
            vec!["consume-evidence".to_owned()],
            key("consume-reserved-20"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!((consumed.on_hand, consumed.reserved), (80, 0));
    let consumed_available = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "consume_available_inventory",
        encode_args((
            organization_id.clone(),
            "maize".to_owned(),
            30u64,
            Some("used".to_owned()),
            Vec::<String>::new(),
            key("consume-available-30"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        (consumed_available.on_hand, consumed_available.reserved),
        (50, 0)
    );
    let lost = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "record_inventory_loss",
        encode_args((
            organization_id.clone(),
            "maize".to_owned(),
            10u64,
            "damage".to_owned(),
            vec!["loss-evidence".to_owned()],
            key("loss-10"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(lost.on_hand, 40);
    let replenished = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "replenish_inventory",
        encode_args((
            organization_id.clone(),
            "maize".to_owned(),
            20u64,
            Some("harvest".to_owned()),
            Vec::<String>::new(),
            key("replenish-20"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(replenished.on_hand, 60);

    let reconciled = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "reconcile_inventory",
        encode_args((
            organization_id.clone(),
            "maize".to_owned(),
            55u64,
            "physical count".to_owned(),
            vec!["count-evidence".to_owned()],
            key("reconcile-55"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(reconciled.on_hand, 55);
    let adjust_key = key("adjust-increase");
    let adjusted_increase = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "adjust_inventory",
        encode_args((
            organization_id.clone(),
            "maize".to_owned(),
            InventoryAdjustmentDirection::Increase,
            5u64,
            "correct shortage".to_owned(),
            vec!["adjust-evidence".to_owned()],
            None::<String>,
            adjust_key.clone(),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(adjusted_increase.on_hand, 60);
    let original_event_key = format!("maize:inventory_adjusted_increase:{adjust_key}");
    let adjusted_decrease = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "adjust_inventory",
        encode_args((
            organization_id.clone(),
            "maize".to_owned(),
            InventoryAdjustmentDirection::Decrease,
            5u64,
            "reverse prior adjustment".to_owned(),
            vec!["reverse-evidence".to_owned()],
            Some(original_event_key.clone()),
            key("adjust-reverse"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(adjusted_decrease.on_hand, 55);
    let adjusted_replay = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "adjust_inventory",
        encode_args((
            organization_id.clone(),
            "maize".to_owned(),
            InventoryAdjustmentDirection::Increase,
            5u64,
            "correct shortage".to_owned(),
            vec!["adjust-evidence".to_owned()],
            None::<String>,
            adjust_key.clone(),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(adjusted_replay, adjusted_increase);
    let direction_conflict = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "adjust_inventory",
        encode_args((
            organization_id.clone(),
            "maize".to_owned(),
            InventoryAdjustmentDirection::Decrease,
            5u64,
            "correct shortage".to_owned(),
            vec!["adjust-evidence".to_owned()],
            None::<String>,
            adjust_key.clone(),
        ))
        .unwrap(),
    )
    .unwrap_err();
    assert_eq!(direction_conflict, CoreError::IdempotencyConflict);
    let history = events(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("maize".into()),
    );
    let original = history
        .iter()
        .find(|event| event.event_key == original_event_key)
        .unwrap();
    assert_eq!(original.kind, InventoryEventType::AdjustedIncrease);
    assert!(history
        .iter()
        .any(|event| event.kind == InventoryEventType::AdjustedDecrease
            && event.corrects_event_key.as_deref() == Some(original_event_key.as_str())));
    assert!(history
        .iter()
        .any(|event| event.kind == InventoryEventType::Loss
            && event.reason.as_deref() == Some("damage")));
    assert!(history
        .iter()
        .any(|event| event.kind == InventoryEventType::ReconciliationDecrease));
    let mut keys = history
        .iter()
        .map(|event| event.event_key.clone())
        .collect::<Vec<_>>();
    let mut unique = keys.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(keys.len(), unique.len());
    keys.sort();
    assert!(!keys.is_empty());
    let conservation = inventory(&pic, canister, owner, &organization_id, "maize");
    assert!(conservation.reserved <= conservation.on_hand);
    assert_eq!(conservation.on_hand, 55);
    assert_eq!(conservation.reserved, 0);

    // Bounded cursor paging for items + append-only events + no cross-tenant.
    update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "create_inventory_item",
        encode_args((
            inventory_input(&organization_id, &location.id, "maize-2"),
            key("maize-2"),
        ))
        .unwrap(),
    )
    .unwrap();
    let mut items = Vec::new();
    let mut after = None;
    loop {
        let page = query::<ApiResult<InventoryItemPage>>(
            &pic,
            canister,
            owner,
            "list_inventory_items",
            encode_args((organization_id.clone(), after, Some(1u16))).unwrap(),
        )
        .unwrap();
        assert!(page.entries.len() <= 1);
        items.extend(page.entries.into_iter().map(|entry| entry.item_key));
        match page.next_after_item_key {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    let mut unique = items.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), items.len());
    assert!(items.contains(&"maize".to_owned()));
    assert!(items.contains(&"maize-2".to_owned()));
    let event_page = query::<ApiResult<InventoryEventPage>>(
        &pic,
        canister,
        owner,
        "list_inventory_events",
        encode_args((
            organization_id.clone(),
            Some("maize".to_owned()),
            None::<String>,
            Some(1u16),
        ))
        .unwrap(),
    )
    .unwrap();
    assert!(event_page.entries.len() <= 1);
    assert!(event_page.next_after_event_key.is_some());
    assert!(query::<ApiResult<InventoryEventPage>>(
        &pic,
        canister,
        foreign,
        "list_inventory_events",
        encode_args((
            organization_id.clone(),
            None::<String>,
            None::<String>,
            None::<u16>
        ))
        .unwrap()
    )
    .is_err());
}

#[test]
fn harvest_provenance_lifecycle_independent_verification_replay_rejection_paging_isolation_upgrade()
{
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"harvest-owner");
    let member = user(b"harvest-member");
    let foreign = user(b"harvest-foreign");
    let org = create_org(&pic, canister, owner, "Kokonut Adelphi", "harvest-org");
    let organization_id = org.id.clone();
    let location = create_location(&pic, canister, owner, &organization_id);
    let _other = create_org(&pic, canister, foreign, "Foreign", "harvest-org-b");
    update::<ApiResult<Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization_id.clone(),
            member,
            MembershipRole::Member,
            key("harvest-member"),
        ))
        .unwrap(),
    )
    .unwrap();
    let input = harvest_input(&organization_id, &location.id, "harvest-1");
    let create_idem = key("harvest-create");
    let created = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        owner,
        "record_harvest",
        encode_args((input.clone(), create_idem.clone())).unwrap(),
    )
    .unwrap();
    assert_eq!(created.status, HarvestStatus::Draft);
    assert_eq!(created.quantity, 100);
    assert_eq!(created.unit, QuantityUnit::Kilogram);
    assert_eq!(created.loss_quantity, Some(5));
    assert_eq!(created.loss_reason.as_deref(), Some("damage"));
    assert_eq!(created.quality_grade.as_deref(), Some("A"));
    assert_eq!(created.destination.as_deref(), Some("storage"));
    assert_eq!(created.evidence_refs, vec!["harvest-evidence-1"]);
    assert_eq!(created.source_record.as_deref(), Some("legacy-harvest"));
    assert_eq!(created.source_version, Some(1));
    assert_eq!(created.crop_cycle_id.as_deref(), Some("cycle-1"));
    assert_eq!(created.created_by, owner);
    let replay = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        owner,
        "record_harvest",
        encode_args((input.clone(), create_idem.clone())).unwrap(),
    )
    .unwrap();
    assert_eq!(replay, created);
    let mut changed = input.clone();
    changed.quantity = 101;
    assert_eq!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            owner,
            "record_harvest",
            encode_args((changed, create_idem.clone())).unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    let mut invalid = input.clone();
    invalid.harvest_key = "invalid".into();
    invalid.source_version = Some(0);
    assert_eq!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            owner,
            "record_harvest",
            encode_args((invalid, key("harvest-invalid"))).unwrap()
        )
        .unwrap_err(),
        CoreError::InvalidInput("source_version must be at least 1".to_owned())
    );
    assert_eq!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            owner,
            "verify_harvest",
            encode_args((
                organization_id.clone(),
                "harvest-1".to_owned(),
                None::<String>,
                key("verify-early")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::InvalidInput("harvest verify requires Submitted".to_owned())
    );
    assert_eq!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            member,
            "publish_harvest",
            encode_args((
                organization_id.clone(),
                "harvest-1".to_owned(),
                None::<String>,
                key("publish-early")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::InvalidInput("harvest publish requires Verified".to_owned())
    );
    let submitted = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        owner,
        "submit_harvest",
        encode_args((
            organization_id.clone(),
            "harvest-1".to_owned(),
            Some("ready".to_owned()),
            key("harvest-submit"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(submitted.status, HarvestStatus::Submitted);
    let submit_replay = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        owner,
        "submit_harvest",
        encode_args((
            organization_id.clone(),
            "harvest-1".to_owned(),
            Some("ready".to_owned()),
            key("harvest-submit"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(submit_replay, submitted);
    assert_eq!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            owner,
            "submit_harvest",
            encode_args((
                organization_id.clone(),
                "harvest-1".to_owned(),
                Some("changed".to_owned()),
                key("harvest-submit")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(update::<ApiResult<Harvest>>(
        &pic,
        canister,
        owner,
        "verify_harvest",
        encode_args((
            organization_id.clone(),
            "harvest-1".to_owned(),
            None::<String>,
            key("verify-self-created")
        ))
        .unwrap()
    )
    .is_err());
    let verified = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        member,
        "verify_harvest",
        encode_args((
            organization_id.clone(),
            "harvest-1".to_owned(),
            Some("checked".to_owned()),
            key("harvest-verify"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(verified.status, HarvestStatus::Verified);
    assert_eq!(verified.reviewed_by, Some(member));
    assert_eq!(verified.review_reason.as_deref(), Some("checked"));
    let verify_replay = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        member,
        "verify_harvest",
        encode_args((
            organization_id.clone(),
            "harvest-1".to_owned(),
            Some("checked".to_owned()),
            key("harvest-verify"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(verify_replay, verified);
    assert_eq!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            member,
            "verify_harvest",
            encode_args((
                organization_id.clone(),
                "harvest-1".to_owned(),
                Some("changed".to_owned()),
                key("harvest-verify")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(matches!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            owner,
            "publish_harvest",
            encode_args((
                organization_id.clone(),
                "harvest-1".to_owned(),
                Some("publish self".to_owned()),
                key("publish-self-created")
            ))
            .unwrap()
        ),
        Err(CoreError::InvalidInput(_))
    ));
    let published = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        member,
        "publish_harvest",
        encode_args((
            organization_id.clone(),
            "harvest-1".to_owned(),
            Some("published".to_owned()),
            key("harvest-publish"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(published.status, HarvestStatus::Published);
    assert_eq!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            member,
            "publish_harvest",
            encode_args((
                organization_id.clone(),
                "harvest-1".to_owned(),
                Some("published".to_owned()),
                key("harvest-publish"),
            ))
            .unwrap(),
        )
        .unwrap(),
        published
    );
    assert_eq!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            member,
            "publish_harvest",
            encode_args((
                organization_id.clone(),
                "harvest-1".to_owned(),
                Some("changed".to_owned()),
                key("harvest-publish")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            member,
            "reject_harvest",
            encode_args((
                organization_id.clone(),
                "harvest-1".to_owned(),
                "too late".to_owned(),
                key("reject-published")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::InvalidInput("harvest reject requires Draft, Submitted, or Verified".to_owned())
    );
    let rejected_input = harvest_input(&organization_id, &location.id, "harvest-rejected");
    update::<ApiResult<Harvest>>(
        &pic,
        canister,
        owner,
        "record_harvest",
        encode_args((rejected_input, key("harvest-rejected-create"))).unwrap(),
    )
    .unwrap();
    update::<ApiResult<Harvest>>(
        &pic,
        canister,
        owner,
        "submit_harvest",
        encode_args((
            organization_id.clone(),
            "harvest-rejected".to_owned(),
            None::<String>,
            key("harvest-rejected-submit"),
        ))
        .unwrap(),
    )
    .unwrap();
    let rejected = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        member,
        "reject_harvest",
        encode_args((
            organization_id.clone(),
            "harvest-rejected".to_owned(),
            "not accurate".to_owned(),
            key("harvest-rejected-reject"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(rejected.status, HarvestStatus::Rejected);
    let reject_replay = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        member,
        "reject_harvest",
        encode_args((
            organization_id.clone(),
            "harvest-rejected".to_owned(),
            "not accurate".to_owned(),
            key("harvest-rejected-reject"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(reject_replay, rejected);
    let draft_rejected_input =
        harvest_input(&organization_id, &location.id, "harvest-draft-rejected");
    update::<ApiResult<Harvest>>(
        &pic,
        canister,
        owner,
        "record_harvest",
        encode_args((draft_rejected_input, key("harvest-draft-rejected-create"))).unwrap(),
    )
    .unwrap();
    assert!(matches!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            owner,
            "reject_harvest",
            encode_args((
                organization_id.clone(),
                "harvest-draft-rejected".to_owned(),
                "withdraw own draft".to_owned(),
                key("harvest-draft-reject-self")
            ))
            .unwrap()
        ),
        Err(CoreError::InvalidInput(_))
    ));
    let draft_rejected = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        member,
        "reject_harvest",
        encode_args((
            organization_id.clone(),
            "harvest-draft-rejected".to_owned(),
            "withdrawn before submission".to_owned(),
            key("harvest-draft-rejected-reject"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(draft_rejected.status, HarvestStatus::Rejected);
    assert_eq!(
        draft_rejected.review_reason.as_deref(),
        Some("withdrawn before submission")
    );
    let mut harvests = Vec::new();
    let mut after = None;
    loop {
        let page = query::<ApiResult<HarvestPage>>(
            &pic,
            canister,
            owner,
            "list_harvest",
            encode_args((organization_id.clone(), after, Some(1u16))).unwrap(),
        )
        .unwrap();
        assert!(page.entries.len() <= 1);
        harvests.extend(page.entries.into_iter().map(|entry| entry.harvest_key));
        match page.next_after_harvest_key {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    let mut unique = harvests.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), harvests.len());
    assert!(harvests.contains(&"harvest-1".to_owned()));
    assert!(query::<ApiResult<HarvestPage>>(
        &pic,
        canister,
        foreign,
        "list_harvest",
        encode_args((organization_id.clone(), None::<String>, None::<u16>)).unwrap()
    )
    .is_err());
    let _ = foreign;
    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"harvest-upgrade-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    let persisted = query::<ApiResult<Harvest>>(
        &pic,
        canister,
        owner,
        "get_harvest",
        encode_args((organization_id.clone(), "harvest-1".to_owned())).unwrap(),
    )
    .unwrap();
    assert_eq!(persisted, published);
    let replay_after_upgrade = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        owner,
        "record_harvest",
        encode_args((input, create_idem)).unwrap(),
    )
    .unwrap();
    assert_eq!(replay_after_upgrade, created);
    let verify_replay_after_upgrade = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        member,
        "verify_harvest",
        encode_args((
            organization_id.clone(),
            "harvest-1".to_owned(),
            Some("checked".to_owned()),
            key("harvest-verify"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(verify_replay_after_upgrade, verified);
    assert_eq!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            member,
            "publish_harvest",
            encode_args((
                organization_id.clone(),
                "harvest-1".to_owned(),
                Some("published".to_owned()),
                key("harvest-publish"),
            ))
            .unwrap(),
        )
        .unwrap(),
        published
    );
}

#[test]
fn inventory_ih1_business_attributes_validate_replay_isolation_and_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"inv-ih1-owner");
    let member = user(b"inv-ih1-member");
    let foreign = user(b"inv-ih1-foreign");
    let organization = create_org(&pic, canister, owner, "Kokonut Adelphi", "ih1-org");
    let organization_id = organization.id.clone();
    let _foreign_org = create_org(&pic, canister, foreign, "Foreign", "ih1-foreign-org");
    let location = create_location(&pic, canister, owner, &organization_id);
    update::<ApiResult<Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization_id.clone(),
            member,
            MembershipRole::Member,
            key("ih1-member"),
        ))
        .unwrap(),
    )
    .unwrap();
    let mut input = inventory_input(&organization_id, &location.id, "item-1");
    input.item_type = Some(InventoryItemType::Seed);
    input.supplier = Some("Kokonut Seeds Ltd".into());
    input.storage_location = Some("Dry store A".into());
    input.notes = Some("bounded inventory note".into());
    input.unit_cost_ten_thousandths = Some(1_250);
    input.total_cost_hundredths = Some(2_500);
    input.currency = Some("USD".into());
    input.schema_version = Some("common-data-schema-v1".into());
    input.source_system = Some("legacy-inventory".into());
    input.source_id = Some("legacy-inventory-1".into());
    let created = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "create_inventory_item",
        encode_args((input.clone(), key("ih1-create"))).unwrap(),
    )
    .unwrap();
    assert_eq!(created.item_key, "item-1");
    assert_eq!(created.item_type, Some(InventoryItemType::Seed));
    assert_eq!(created.supplier.as_deref(), Some("Kokonut Seeds Ltd"));
    assert_eq!(created.storage_location.as_deref(), Some("Dry store A"));
    assert_eq!(created.notes.as_deref(), Some("bounded inventory note"));
    assert_eq!(created.unit_cost_ten_thousandths, Some(1_250));
    assert_eq!(created.total_cost_hundredths, Some(2_500));
    assert_eq!(created.currency.as_deref(), Some("USD"));
    assert_eq!(
        created.schema_version.as_deref(),
        Some("common-data-schema-v1")
    );
    assert_eq!(created.source_system.as_deref(), Some("legacy-inventory"));
    assert_eq!(created.source_id.as_deref(), Some("legacy-inventory-1"));
    assert_eq!(created.on_hand, 100);
    let replay = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "create_inventory_item",
        encode_args((input.clone(), key("ih1-create"))).unwrap(),
    )
    .unwrap();
    assert_eq!(replay, created);
    let mut changed = input.clone();
    changed.supplier = Some("Other supplier".into());
    assert_eq!(
        update::<ApiResult<InventoryItem>>(
            &pic,
            canister,
            owner,
            "create_inventory_item",
            encode_args((changed, key("ih1-create"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<InventoryItem>>(
            &pic,
            canister,
            owner,
            "create_inventory_item",
            encode_args((input.clone(), key("ih1-create-dup"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );
    assert_eq!(
        update::<ApiResult<InventoryItem>>(
            &pic,
            canister,
            member,
            "create_inventory_item",
            encode_args((
                inventory_input(&organization_id, &location.id, "item-member"),
                key("ih1-member-create"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        update::<ApiResult<InventoryItem>>(
            &pic,
            canister,
            foreign,
            "create_inventory_item",
            encode_args((
                inventory_input(&organization_id, &location.id, "item-foreign"),
                key("ih1-foreign-create"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    for (field, mutate, expected) in [
        (
            "supplier",
            (|input: &mut InventoryItemInput| input.supplier = Some("x".repeat(256)))
                as fn(&mut InventoryItemInput),
            "supplier must contain 1–255 UTF-8 bytes",
        ),
        (
            "storage_location",
            (|input: &mut InventoryItemInput| {
                input.storage_location = Some("x".repeat(256));
            }) as fn(&mut InventoryItemInput),
            "storage_location must contain 1–255 UTF-8 bytes",
        ),
        (
            "notes",
            (|input: &mut InventoryItemInput| {
                input.notes = Some("x".repeat(4097));
            }) as fn(&mut InventoryItemInput),
            "notes must contain 1–4096 UTF-8 bytes",
        ),
        (
            "currency",
            (|input: &mut InventoryItemInput| input.currency = Some("x".repeat(11)))
                as fn(&mut InventoryItemInput),
            "currency must contain 1–10 UTF-8 bytes",
        ),
        (
            "schema_version",
            (|input: &mut InventoryItemInput| input.schema_version = Some("x".repeat(51)))
                as fn(&mut InventoryItemInput),
            "schema_version must contain 1–50 UTF-8 bytes",
        ),
        (
            "source_system",
            (|input: &mut InventoryItemInput| input.source_system = Some("x".repeat(101)))
                as fn(&mut InventoryItemInput),
            "source_system must contain 1–100 UTF-8 bytes",
        ),
        (
            "source_id",
            (|input: &mut InventoryItemInput| input.source_id = Some("x".repeat(256)))
                as fn(&mut InventoryItemInput),
            "source_id must contain 1–255 UTF-8 bytes",
        ),
        (
            "blank_supplier",
            (|input: &mut InventoryItemInput| {
                input.supplier = Some(" ".into());
            }) as fn(&mut InventoryItemInput),
            "supplier must contain 1–255 UTF-8 bytes",
        ),
    ] {
        let mut bad = inventory_input(&organization_id, &location.id, "item-bad");
        mutate(&mut bad);
        assert_eq!(
            update::<ApiResult<InventoryItem>>(
                &pic,
                canister,
                owner,
                "create_inventory_item",
                encode_args((bad, key(&format!("ih1-bad-{field}")))).unwrap(),
            )
            .unwrap_err(),
            CoreError::InvalidInput(expected.to_owned())
        );
    }
    let optional = inventory_input(&organization_id, &location.id, "item-optional");
    let created_optional = update::<ApiResult<InventoryItem>>(
        &pic,
        canister,
        owner,
        "create_inventory_item",
        encode_args((optional, key("ih1-optional"))).unwrap(),
    )
    .unwrap();
    assert_eq!(created_optional.item_type, None);
    assert_eq!(created_optional.supplier, None);
    assert_eq!(created_optional.storage_location, None);
    assert_eq!(created_optional.notes, None);
    assert_eq!(created_optional.unit_cost_ten_thousandths, None);
    assert_eq!(created_optional.total_cost_hundredths, None);
    assert_eq!(created_optional.currency, None);
    assert_eq!(created_optional.schema_version, None);
    assert_eq!(created_optional.source_system, None);
    assert_eq!(created_optional.source_id, None);
    assert_eq!(
        query::<ApiResult<InventoryItem>>(
            &pic,
            canister,
            member,
            "get_inventory_item",
            encode_args((organization_id.clone(), "item-1".to_owned())).unwrap(),
        )
        .unwrap(),
        created
    );
    assert_eq!(
        query::<ApiResult<InventoryItem>>(
            &pic,
            canister,
            foreign,
            "get_inventory_item",
            encode_args((organization_id.clone(), "item-1".to_owned())).unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"inv-ih1-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        query::<ApiResult<InventoryItem>>(
            &pic,
            canister,
            owner,
            "get_inventory_item",
            encode_args((organization_id.clone(), "item-1".to_owned())).unwrap(),
        )
        .unwrap(),
        created
    );
    assert_eq!(
        update::<ApiResult<InventoryItem>>(
            &pic,
            canister,
            owner,
            "create_inventory_item",
            encode_args((input, key("ih1-create"))).unwrap(),
        )
        .unwrap(),
        created
    );
    let events = query::<ApiResult<InventoryEventPage>>(
        &pic,
        canister,
        owner,
        "list_inventory_events",
        encode_args((
            organization_id,
            Some("item-1".to_owned()),
            None::<String>,
            Some(100u16),
        ))
        .unwrap(),
    )
    .unwrap()
    .entries;
    assert!(events
        .iter()
        .any(|event| event.kind == InventoryEventType::Created && event.item_key == "item-1"));
}

#[test]
fn harvest_ih2_notes_evidence_hashes_validate_replay_isolation_and_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"har-ih2-owner");
    let member = user(b"har-ih2-member");
    let foreign = user(b"har-ih2-foreign");
    let organization = create_org(&pic, canister, owner, "Kokonut Adelphi", "ih2-org");
    let organization_id = organization.id.clone();
    let _foreign_org = create_org(&pic, canister, foreign, "Foreign", "ih2-foreign-org");
    let location = create_location(&pic, canister, owner, &organization_id);
    update::<ApiResult<Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization_id.clone(),
            member,
            MembershipRole::Member,
            key("ih2-member"),
        ))
        .unwrap(),
    )
    .unwrap();
    let mut input = harvest_input(&organization_id, &location.id, "harvest-1");
    input.notes = Some("bounded harvest note".into());
    input.evidence_hashes = vec!["a".repeat(64), "hash-2".into()];
    input.loss_estimated_value_hundredths = Some(4_500);
    input.loss_unit = Some(QuantityUnit::Kilogram);
    input.schema_version = Some("common-data-schema-v1".into());
    input.source_system = Some("legacy-harvest".into());
    input.source_id = Some("legacy-harvest-1".into());
    let created = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        owner,
        "record_harvest",
        encode_args((input.clone(), key("ih2-create"))).unwrap(),
    )
    .unwrap();
    assert_eq!(created.harvest_key, "harvest-1");
    assert_eq!(created.notes.as_deref(), Some("bounded harvest note"));
    assert_eq!(
        created.evidence_hashes,
        vec!["a".repeat(64), "hash-2".into()]
    );
    assert_eq!(created.status, HarvestStatus::Draft);
    assert_eq!(created.loss_estimated_value_hundredths, Some(4_500));
    assert_eq!(created.loss_unit, Some(QuantityUnit::Kilogram));
    assert_eq!(
        created.schema_version.as_deref(),
        Some("common-data-schema-v1")
    );
    assert_eq!(created.source_system.as_deref(), Some("legacy-harvest"));
    assert_eq!(created.source_id.as_deref(), Some("legacy-harvest-1"));
    let replay = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        owner,
        "record_harvest",
        encode_args((input.clone(), key("ih2-create"))).unwrap(),
    )
    .unwrap();
    assert_eq!(replay, created);
    let mut changed = input.clone();
    changed.notes = Some("changed harvest note".into());
    assert_eq!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            owner,
            "record_harvest",
            encode_args((changed, key("ih2-create"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            member,
            "record_harvest",
            encode_args((
                harvest_input(&organization_id, &location.id, "harvest-member"),
                key("ih2-member-create"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            foreign,
            "record_harvest",
            encode_args((
                harvest_input(&organization_id, &location.id, "harvest-foreign"),
                key("ih2-foreign-create"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    for (field, mutate, expected) in [
        (
            "blank-notes",
            (|input: &mut HarvestInput| input.notes = Some(" ".into())) as fn(&mut HarvestInput),
            "notes must contain 1–4096 UTF-8 bytes",
        ),
        (
            "long-notes",
            (|input: &mut HarvestInput| input.notes = Some("x".repeat(4097)))
                as fn(&mut HarvestInput),
            "notes must contain 1–4096 UTF-8 bytes",
        ),
        (
            "too-many-hashes",
            (|input: &mut HarvestInput| input.evidence_hashes = vec!["h".into(); 33])
                as fn(&mut HarvestInput),
            "too many evidence_hashes",
        ),
        (
            "blank-hash",
            (|input: &mut HarvestInput| input.evidence_hashes = vec![" ".into()])
                as fn(&mut HarvestInput),
            "evidence_hash must contain 1–120 UTF-8 bytes",
        ),
        (
            "long-hash",
            (|input: &mut HarvestInput| input.evidence_hashes = vec!["h".repeat(121)])
                as fn(&mut HarvestInput),
            "evidence_hash must contain 1–120 UTF-8 bytes",
        ),
        (
            "schema_version",
            (|input: &mut HarvestInput| input.schema_version = Some("x".repeat(51)))
                as fn(&mut HarvestInput),
            "schema_version must contain 1–50 UTF-8 bytes",
        ),
        (
            "source_system",
            (|input: &mut HarvestInput| input.source_system = Some("x".repeat(101)))
                as fn(&mut HarvestInput),
            "source_system must contain 1–100 UTF-8 bytes",
        ),
        (
            "source_id",
            (|input: &mut HarvestInput| input.source_id = Some("x".repeat(256)))
                as fn(&mut HarvestInput),
            "source_id must contain 1–255 UTF-8 bytes",
        ),
    ] {
        let mut bad = harvest_input(&organization_id, &location.id, "harvest-bad");
        mutate(&mut bad);
        assert_eq!(
            update::<ApiResult<Harvest>>(
                &pic,
                canister,
                owner,
                "record_harvest",
                encode_args((bad, key(&format!("ih2-bad-{field}")))).unwrap(),
            )
            .unwrap_err(),
            CoreError::InvalidInput(expected.to_owned())
        );
    }
    let optional = harvest_input(&organization_id, &location.id, "harvest-optional");
    let created_optional = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        owner,
        "record_harvest",
        encode_args((optional, key("ih2-optional"))).unwrap(),
    )
    .unwrap();
    assert_eq!(created_optional.notes, None);
    assert!(created_optional.evidence_hashes.is_empty());
    assert_eq!(created_optional.loss_estimated_value_hundredths, None);
    assert_eq!(created_optional.loss_unit, None);
    assert_eq!(created_optional.schema_version, None);
    assert_eq!(created_optional.source_system, None);
    assert_eq!(created_optional.source_id, None);
    assert_eq!(
        query::<ApiResult<Harvest>>(
            &pic,
            canister,
            member,
            "get_harvest",
            encode_args((organization_id.clone(), "harvest-1".to_owned())).unwrap(),
        )
        .unwrap(),
        created
    );
    assert_eq!(
        query::<ApiResult<Harvest>>(
            &pic,
            canister,
            foreign,
            "get_harvest",
            encode_args((organization_id.clone(), "harvest-1".to_owned())).unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"har-ih2-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        query::<ApiResult<Harvest>>(
            &pic,
            canister,
            owner,
            "get_harvest",
            encode_args((organization_id.clone(), "harvest-1".to_owned())).unwrap(),
        )
        .unwrap(),
        created
    );
    assert_eq!(
        update::<ApiResult<Harvest>>(
            &pic,
            canister,
            owner,
            "record_harvest",
            encode_args((input, key("ih2-create"))).unwrap(),
        )
        .unwrap(),
        created
    );
    let listed = query::<ApiResult<HarvestPage>>(
        &pic,
        canister,
        owner,
        "list_harvest",
        encode_args((organization_id, None::<String>, Some(100u16))).unwrap(),
    )
    .unwrap();
    assert!(listed
        .entries
        .iter()
        .any(|entry| entry.harvest_key == "harvest-1"
            && entry.notes.as_deref() == Some("bounded harvest note")
            && entry.evidence_hashes.len() == 2));
}

#[test]
fn harvest_ih3_handling_record_validate_replay_isolation_paging_and_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"har-ih3-owner");
    let member = user(b"har-ih3-member");
    let foreign = user(b"har-ih3-foreign");
    let organization = create_org(&pic, canister, owner, "Kokonut Adelphi", "ih3-org");
    let organization_id = organization.id.clone();
    let _foreign_org = create_org(&pic, canister, foreign, "Foreign", "ih3-foreign-org");
    let location = create_location(&pic, canister, owner, &organization_id);
    update::<ApiResult<Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization_id.clone(),
            member,
            MembershipRole::Member,
            key("ih3-member"),
        ))
        .unwrap(),
    )
    .unwrap();
    let harvest = harvest_input(&organization_id, &location.id, "harvest-1");
    let created_harvest = update::<ApiResult<Harvest>>(
        &pic,
        canister,
        owner,
        "record_harvest",
        encode_args((harvest, key("ih3-harvest"))).unwrap(),
    )
    .unwrap();
    assert_eq!(created_harvest.harvest_key, "harvest-1");

    let handling_input = |handling_key: &str| HarvestHandlingRecordInput {
        organization_id: organization_id.clone(),
        handling_key: handling_key.to_owned(),
        location_id: location.id.clone(),
        harvest_key: "harvest-1".to_owned(),
        handling_date: "2026-12-10".into(),
        handling_type: HarvestHandlingType::Packaging,
        organic_segregated: Some(true),
        equipment_cleaned: Some(true),
        temperature_controlled: Some(false),
        buyer_requirements_met: Some(true),
        contamination_risk: Some(HarvestContaminationRisk::Low),
        storage_conditions: Some("Dry store".into()),
        transport_conditions: Some("Refrigerated".into()),
        organic_lot_number: Some("LOT-1".into()),
        notes: Some("bounded handling note".into()),
        evidence_refs: vec!["handling-evidence".into()],
    };
    let input = handling_input("handling-1");
    let created = update::<ApiResult<HarvestHandlingRecord>>(
        &pic,
        canister,
        owner,
        "create_harvest_handling_record",
        encode_args((input.clone(), key("ih3-create"))).unwrap(),
    )
    .unwrap();
    assert_eq!(created.organization_id, organization_id);
    assert_eq!(created.handling_key, "handling-1");
    assert_eq!(created.location_id, location.id);
    assert_eq!(created.harvest_key, "harvest-1");
    assert_eq!(created.handling_date, "2026-12-10");
    assert_eq!(created.handling_type, HarvestHandlingType::Packaging);
    assert_eq!(created.organic_segregated, Some(true));
    assert_eq!(created.equipment_cleaned, Some(true));
    assert_eq!(created.temperature_controlled, Some(false));
    assert_eq!(created.buyer_requirements_met, Some(true));
    assert_eq!(
        created.contamination_risk,
        Some(HarvestContaminationRisk::Low)
    );
    assert_eq!(created.storage_conditions.as_deref(), Some("Dry store"));
    assert_eq!(
        created.transport_conditions.as_deref(),
        Some("Refrigerated")
    );
    assert_eq!(created.organic_lot_number.as_deref(), Some("LOT-1"));
    assert_eq!(created.notes.as_deref(), Some("bounded handling note"));
    assert_eq!(created.evidence_refs, vec!["handling-evidence".to_owned()]);
    assert_eq!(created.created_by, owner);
    assert!(created.created_at_ns > 0);
    let replay = update::<ApiResult<HarvestHandlingRecord>>(
        &pic,
        canister,
        owner,
        "create_harvest_handling_record",
        encode_args((input.clone(), key("ih3-create"))).unwrap(),
    )
    .unwrap();
    assert_eq!(replay, created);
    let mut changed = input.clone();
    changed.notes = Some("changed handling note".into());
    assert_eq!(
        update::<ApiResult<HarvestHandlingRecord>>(
            &pic,
            canister,
            owner,
            "create_harvest_handling_record",
            encode_args((changed, key("ih3-create"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<HarvestHandlingRecord>>(
            &pic,
            canister,
            owner,
            "create_harvest_handling_record",
            encode_args((input.clone(), key("ih3-create-dup"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );
    for (caller, idem) in [
        (member, "ih3-member-create"),
        (foreign, "ih3-foreign-create"),
    ] {
        assert_eq!(
            update::<ApiResult<HarvestHandlingRecord>>(
                &pic,
                canister,
                caller,
                "create_harvest_handling_record",
                encode_args((handling_input("handling-denied"), key(idem),)).unwrap(),
            )
            .unwrap_err(),
            CoreError::NotFound
        );
    }
    let bad_cases: Vec<(HarvestHandlingRecordInput, &str, &str)> = vec![
        (
            {
                let mut value = handling_input("bad-date");
                value.handling_date = "2026-1-1".into();
                value
            },
            "bad-date",
            "handling_date must be YYYY-MM-DD",
        ),
        (
            {
                let mut value = handling_input("bad-storage");
                value.storage_conditions = Some("x".repeat(201));
                value
            },
            "bad-storage",
            "storage_conditions must contain 1–200 UTF-8 bytes",
        ),
        (
            {
                let mut value = handling_input("bad-transport");
                value.transport_conditions = Some(" ".into());
                value
            },
            "bad-transport",
            "transport_conditions must contain 1–200 UTF-8 bytes",
        ),
        (
            {
                let mut value = handling_input("bad-lot");
                value.organic_lot_number = Some("x".repeat(101));
                value
            },
            "bad-lot",
            "organic_lot_number must contain 1–100 UTF-8 bytes",
        ),
        (
            {
                let mut value = handling_input("bad-notes");
                value.notes = Some("x".repeat(4097));
                value
            },
            "bad-notes",
            "notes must contain 1–4096 UTF-8 bytes",
        ),
        (
            {
                let mut value = handling_input("bad-refs");
                value.evidence_refs = vec!["e".into(); 33];
                value
            },
            "bad-refs",
            "too many evidence refs",
        ),
        (
            {
                let mut value = handling_input("bad-ref");
                value.evidence_refs = vec![" ".into()];
                value
            },
            "bad-ref",
            "evidence_ref must contain 1–120 UTF-8 bytes",
        ),
    ];
    for (bad, suffix, message) in bad_cases {
        assert_eq!(
            update::<ApiResult<HarvestHandlingRecord>>(
                &pic,
                canister,
                owner,
                "create_harvest_handling_record",
                encode_args((bad, key(&format!("ih3-{suffix}")))).unwrap(),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }
    let mut bad_harvest = handling_input("handling-bad-harvest");
    bad_harvest.harvest_key = "missing-harvest".into();
    assert_eq!(
        update::<ApiResult<HarvestHandlingRecord>>(
            &pic,
            canister,
            owner,
            "create_harvest_handling_record",
            encode_args((bad_harvest, key("ih3-bad-harvest"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let mut bad_location = handling_input("handling-bad-location");
    bad_location.location_id = "missing-location".into();
    assert_eq!(
        update::<ApiResult<HarvestHandlingRecord>>(
            &pic,
            canister,
            owner,
            "create_harvest_handling_record",
            encode_args((bad_location, key("ih3-bad-location"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let optional = HarvestHandlingRecordInput {
        organization_id: organization_id.clone(),
        handling_key: "handling-2".to_owned(),
        location_id: location.id.clone(),
        harvest_key: "harvest-1".to_owned(),
        handling_date: "2026-12-11".into(),
        handling_type: HarvestHandlingType::Storage,
        organic_segregated: None,
        equipment_cleaned: None,
        temperature_controlled: None,
        buyer_requirements_met: None,
        contamination_risk: None,
        storage_conditions: None,
        transport_conditions: None,
        organic_lot_number: None,
        notes: None,
        evidence_refs: Vec::new(),
    };
    let created_optional = update::<ApiResult<HarvestHandlingRecord>>(
        &pic,
        canister,
        owner,
        "create_harvest_handling_record",
        encode_args((optional, key("ih3-optional"))).unwrap(),
    )
    .unwrap();
    assert_eq!(created_optional.organic_segregated, None);
    assert_eq!(created_optional.equipment_cleaned, None);
    assert_eq!(created_optional.temperature_controlled, None);
    assert_eq!(created_optional.buyer_requirements_met, None);
    assert_eq!(created_optional.contamination_risk, None);
    assert_eq!(created_optional.storage_conditions, None);
    assert_eq!(created_optional.transport_conditions, None);
    assert_eq!(created_optional.organic_lot_number, None);
    assert_eq!(created_optional.notes, None);
    assert!(created_optional.evidence_refs.is_empty());

    let page_one = query::<ApiResult<HarvestHandlingRecordPage>>(
        &pic,
        canister,
        member,
        "list_harvest_handling_records",
        encode_args((organization_id.clone(), None::<String>, Some(1u16))).unwrap(),
    )
    .unwrap();
    assert_eq!(page_one.entries.len(), 1);
    assert_eq!(page_one.entries[0].handling_key, "handling-1");
    assert_eq!(
        page_one.next_after_handling_key.as_deref(),
        Some("handling-1")
    );
    assert_eq!(page_one.scanned, 2);
    let page_two = query::<ApiResult<HarvestHandlingRecordPage>>(
        &pic,
        canister,
        owner,
        "list_harvest_handling_records",
        encode_args((
            organization_id.clone(),
            Some("handling-1".to_owned()),
            Some(1u16),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(page_two.entries.len(), 1);
    assert_eq!(page_two.entries[0].handling_key, "handling-2");
    assert_eq!(page_two.next_after_handling_key, None);
    assert!(matches!(
        query::<ApiResult<HarvestHandlingRecordPage>>(
            &pic,
            canister,
            owner,
            "list_harvest_handling_records",
            encode_args((organization_id.clone(), None::<String>, Some(0u16))).unwrap(),
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert_eq!(
        query::<ApiResult<HarvestHandlingRecord>>(
            &pic,
            canister,
            member,
            "get_harvest_handling_record",
            encode_args((organization_id.clone(), "handling-1".to_owned())).unwrap(),
        )
        .unwrap(),
        created
    );
    assert_eq!(
        query::<ApiResult<HarvestHandlingRecord>>(
            &pic,
            canister,
            foreign,
            "get_harvest_handling_record",
            encode_args((organization_id.clone(), "handling-1".to_owned())).unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        query::<ApiResult<HarvestHandlingRecordPage>>(
            &pic,
            canister,
            foreign,
            "list_harvest_handling_records",
            encode_args((organization_id.clone(), None::<String>, None::<u16>)).unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"har-ih3-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        query::<ApiResult<HarvestHandlingRecord>>(
            &pic,
            canister,
            owner,
            "get_harvest_handling_record",
            encode_args((organization_id.clone(), "handling-1".to_owned())).unwrap(),
        )
        .unwrap(),
        created
    );
    assert_eq!(
        update::<ApiResult<HarvestHandlingRecord>>(
            &pic,
            canister,
            owner,
            "create_harvest_handling_record",
            encode_args((input, key("ih3-create"))).unwrap(),
        )
        .unwrap(),
        created
    );
    let after_upgrade = query::<ApiResult<HarvestHandlingRecordPage>>(
        &pic,
        canister,
        owner,
        "list_harvest_handling_records",
        encode_args((organization_id, None::<String>, Some(100u16))).unwrap(),
    )
    .unwrap();
    assert_eq!(after_upgrade.entries.len(), 2);
    assert_eq!(after_upgrade.entries[0].handling_key, "handling-1");
    assert_eq!(after_upgrade.entries[1].handling_key, "handling-2");
}

#[test]
fn inventory_ih3b1_organic_records_validate_replay_isolation_paging_and_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"ih3b1-owner");
    let member = user(b"ih3b1-member");
    let foreign = user(b"ih3b1-foreign");
    let organization = create_org(&pic, canister, owner, "Kokonut Adelphi", "ih3b1-org");
    let organization_id = organization.id.clone();
    let foreign_org = create_org(&pic, canister, foreign, "Foreign", "ih3b1-foreign-org");
    let location = create_location(&pic, canister, owner, &organization_id);
    update::<ApiResult<Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization_id.clone(),
            member,
            MembershipRole::Member,
            key("ih3b1-member"),
        ))
        .unwrap(),
    )
    .unwrap();

    let certification_input = OrganicCertificationRecordInput {
        organization_id: organization_id.clone(),
        certification_key: "cert-1".into(),
        location_id: location.id.clone(),
        standard: "IFOAM".into(),
        certification_type: OrganicCertificationType::Initial,
        certification_body: Some("Kokonut Certifier".into()),
        application_date: Some("2026-01-01".into()),
        inspection_date: Some("2026-02-01".into()),
        certification_date: Some("2026-03-01".into()),
        expiration_date: Some("2027-03-01".into()),
        certificate_number: Some("CERT-1".into()),
        status: OrganicCertificationStatus::Certified,
        scope: Some(OrganicCertificationScope::Full),
        scope_areas: vec!["field-1".into()],
        notes: Some("bounded certification note".into()),
        evidence_refs: vec!["cert-evidence".into()],
    };
    let certification = update::<ApiResult<OrganicCertificationRecord>>(
        &pic,
        canister,
        owner,
        "create_organic_certification_record",
        encode_args((certification_input.clone(), key("ih3b1-cert"))).unwrap(),
    )
    .unwrap();
    assert_eq!(certification.standard, "IFOAM");
    assert_eq!(
        certification.certification_type,
        OrganicCertificationType::Initial
    );
    assert_eq!(certification.status, OrganicCertificationStatus::Certified);
    assert_eq!(certification.scope, Some(OrganicCertificationScope::Full));
    assert_eq!(certification.scope_areas, vec!["field-1"]);
    assert_eq!(certification.created_by, owner);
    assert_eq!(
        update::<ApiResult<OrganicCertificationRecord>>(
            &pic,
            canister,
            owner,
            "create_organic_certification_record",
            encode_args((certification_input.clone(), key("ih3b1-cert"))).unwrap(),
        )
        .unwrap(),
        certification
    );
    let mut changed = certification_input.clone();
    changed.status = OrganicCertificationStatus::Suspended;
    assert_eq!(
        update::<ApiResult<OrganicCertificationRecord>>(
            &pic,
            canister,
            owner,
            "create_organic_certification_record",
            encode_args((changed, key("ih3b1-cert"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<OrganicCertificationRecord>>(
            &pic,
            canister,
            owner,
            "create_organic_certification_record",
            encode_args((certification_input.clone(), key("ih3b1-cert-dup"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );
    let mut certification_minimal = certification_input.clone();
    certification_minimal.certification_key = "cert-2".into();
    certification_minimal.certification_body = None;
    certification_minimal.application_date = None;
    certification_minimal.inspection_date = None;
    certification_minimal.certification_date = None;
    certification_minimal.expiration_date = None;
    certification_minimal.certificate_number = None;
    certification_minimal.scope = None;
    certification_minimal.scope_areas = Vec::new();
    certification_minimal.notes = None;
    certification_minimal.evidence_refs = Vec::new();
    let certification_2 = update::<ApiResult<OrganicCertificationRecord>>(
        &pic,
        canister,
        owner,
        "create_organic_certification_record",
        encode_args((certification_minimal.clone(), key("ih3b1-cert-2"))).unwrap(),
    )
    .unwrap();
    assert_eq!(certification_2.scope, None);
    assert_eq!(certification_2.notes, None);
    assert!(certification_2.scope_areas.is_empty());
    for (mut bad, idem) in [
        (certification_input.clone(), "ih3b1-cert-bad-date"),
        (
            certification_input.clone(),
            "ih3b1-cert-invalid-calendar-date",
        ),
        (certification_input.clone(), "ih3b1-cert-bad-standard"),
        (certification_input.clone(), "ih3b1-cert-bad-scope-ref"),
        (certification_input.clone(), "ih3b1-cert-bad-scope-ref-long"),
    ] {
        match idem {
            "ih3b1-cert-bad-date" => bad.expiration_date = Some("2027-3-1".into()),
            "ih3b1-cert-invalid-calendar-date" => bad.expiration_date = Some("2027-99-99".into()),
            "ih3b1-cert-bad-standard" => bad.standard = "x".repeat(101),
            "ih3b1-cert-bad-scope-ref" => bad.scope_areas = vec!["a".into(); 33],
            _ => bad.scope_areas = vec!["a".repeat(121)],
        }
        bad.certification_key = format!("bad-{idem}");
        assert!(matches!(
            update::<ApiResult<OrganicCertificationRecord>>(
                &pic,
                canister,
                owner,
                "create_organic_certification_record",
                encode_args((bad, key(idem))).unwrap(),
            )
            .unwrap_err(),
            CoreError::InvalidInput(_)
        ));
    }
    assert_eq!(
        update::<ApiResult<OrganicCertificationRecord>>(
            &pic,
            canister,
            member,
            "create_organic_certification_record",
            encode_args((certification_input.clone(), key("ih3b1-cert-member"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        update::<ApiResult<OrganicCertificationRecord>>(
            &pic,
            canister,
            owner,
            "create_organic_certification_record",
            encode_args((
                {
                    let mut bad = certification_input.clone();
                    bad.certification_key = "cert-missing-location".into();
                    bad.location_id = "missing".into();
                    bad
                },
                key("ih3b1-cert-location"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let transition_input = OrganicTransitionPlanInput {
        organization_id: organization_id.clone(),
        plan_key: "plan-1".into(),
        location_id: location.id.clone(),
        plot_id: None,
        standard: "IFOAM".into(),
        transition_start_date: "2026-01-01".into(),
        expected_certification_date: Some("2029-01-01".into()),
        current_year: 2,
        total_years_required: 3,
        status: OrganicTransitionStatus::Active,
        prohibited_substance_free_date: Some("2026-02-01".into()),
        buffer_zone_established_date: Some("2026-03-01".into()),
        record_keeping_ready_date: Some("2026-04-01".into()),
        training_completed_date: Some("2026-05-01".into()),
        organic_management_plan_date: Some("2026-06-01".into()),
        readiness_score_hundredths: Some(4_250),
        barriers: vec!["barrier-1".into()],
        notes: Some("bounded transition note".into()),
        evidence_refs: vec!["transition-evidence".into()],
    };
    let plan = update::<ApiResult<OrganicTransitionPlan>>(
        &pic,
        canister,
        owner,
        "create_organic_transition_plan",
        encode_args((transition_input.clone(), key("ih3b1-plan"))).unwrap(),
    )
    .unwrap();
    assert_eq!(plan.current_year, 2);
    assert_eq!(plan.total_years_required, 3);
    assert_eq!(plan.status, OrganicTransitionStatus::Active);
    assert_eq!(plan.readiness_score_hundredths, Some(4_250));
    assert_eq!(plan.barriers, vec!["barrier-1"]);
    assert_eq!(
        update::<ApiResult<OrganicTransitionPlan>>(
            &pic,
            canister,
            owner,
            "create_organic_transition_plan",
            encode_args((transition_input.clone(), key("ih3b1-plan"))).unwrap(),
        )
        .unwrap(),
        plan
    );
    let mut plan_changed = transition_input.clone();
    plan_changed.readiness_score_hundredths = Some(4_251);
    assert_eq!(
        update::<ApiResult<OrganicTransitionPlan>>(
            &pic,
            canister,
            owner,
            "create_organic_transition_plan",
            encode_args((plan_changed, key("ih3b1-plan"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    for (field, idem) in [
        ("current_year", "ih3b1-plan-bad-year"),
        ("total_years", "ih3b1-plan-bad-total"),
        ("score", "ih3b1-plan-bad-score"),
        ("plot", "ih3b1-plan-bad-plot"),
    ] {
        let mut bad = transition_input.clone();
        bad.plan_key = format!("bad-{idem}");
        match field {
            "current_year" => bad.current_year = 6,
            "total_years" => bad.total_years_required = 1,
            "score" => bad.readiness_score_hundredths = Some(10_001),
            _ => bad.plot_id = Some("missing-plot".into()),
        }
        let result = update::<ApiResult<OrganicTransitionPlan>>(
            &pic,
            canister,
            owner,
            "create_organic_transition_plan",
            encode_args((bad, key(idem))).unwrap(),
        );
        assert!(result.is_err(), "{idem} should fail");
    }
    let mut plan_optional = transition_input.clone();
    plan_optional.plan_key = "plan-2".into();
    plan_optional.expected_certification_date = None;
    plan_optional.prohibited_substance_free_date = None;
    plan_optional.buffer_zone_established_date = None;
    plan_optional.record_keeping_ready_date = None;
    plan_optional.training_completed_date = None;
    plan_optional.organic_management_plan_date = None;
    plan_optional.readiness_score_hundredths = Some(0);
    plan_optional.barriers = Vec::new();
    plan_optional.notes = None;
    plan_optional.evidence_refs = Vec::new();
    let plan_2 = update::<ApiResult<OrganicTransitionPlan>>(
        &pic,
        canister,
        owner,
        "create_organic_transition_plan",
        encode_args((plan_optional, key("ih3b1-plan-2"))).unwrap(),
    )
    .unwrap();
    assert_eq!(plan_2.readiness_score_hundredths, Some(0));
    assert_eq!(plan_2.expected_certification_date, None);
    assert!(plan_2.barriers.is_empty());

    let checklist_input = OrganicComplianceChecklistInput {
        organization_id: organization_id.clone(),
        checklist_key: "checklist-1".into(),
        location_id: location.id.clone(),
        certification_record_key: Some("cert-1".into()),
        inspection_date: "2026-06-01".into(),
        inspector_name: Some("Inspector Ada".into()),
        inspector_organization: Some("Organic Org".into()),
        inspection_type: OrganicInspectionType::Initial,
        checklist_items: vec!["item-1".into()],
        findings: Some("bounded findings".into()),
        non_conformances: vec!["nc-1".into()],
        corrective_actions_required: vec!["ca-1".into()],
        follow_up_date: Some("2026-07-01".into()),
        overall_result: OrganicChecklistResult::Conditional,
        notes: Some("bounded checklist note".into()),
        evidence_refs: vec!["checklist-evidence".into()],
    };
    let checklist = update::<ApiResult<OrganicComplianceChecklist>>(
        &pic,
        canister,
        owner,
        "create_organic_compliance_checklist",
        encode_args((checklist_input.clone(), key("ih3b1-checklist"))).unwrap(),
    )
    .unwrap();
    assert_eq!(
        checklist.certification_record_key.as_deref(),
        Some("cert-1")
    );
    assert_eq!(
        checklist.overall_result,
        OrganicChecklistResult::Conditional
    );
    assert_eq!(checklist.non_conformances, vec!["nc-1"]);
    assert_eq!(
        update::<ApiResult<OrganicComplianceChecklist>>(
            &pic,
            canister,
            owner,
            "create_organic_compliance_checklist",
            encode_args((checklist_input.clone(), key("ih3b1-checklist"))).unwrap(),
        )
        .unwrap(),
        checklist
    );
    let mut checklist_bad = checklist_input.clone();
    checklist_bad.checklist_key = "checklist-bad-ref".into();
    checklist_bad.certification_record_key = Some("missing-cert".into());
    assert_eq!(
        update::<ApiResult<OrganicComplianceChecklist>>(
            &pic,
            canister,
            owner,
            "create_organic_compliance_checklist",
            encode_args((checklist_bad, key("ih3b1-checklist-bad-ref"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let mut checklist_2_input = checklist_input.clone();
    checklist_2_input.checklist_key = "checklist-2".into();
    checklist_2_input.certification_record_key = None;
    checklist_2_input.inspector_name = None;
    checklist_2_input.inspector_organization = None;
    checklist_2_input.checklist_items = Vec::new();
    checklist_2_input.findings = None;
    checklist_2_input.non_conformances = Vec::new();
    checklist_2_input.corrective_actions_required = Vec::new();
    checklist_2_input.follow_up_date = None;
    checklist_2_input.notes = None;
    checklist_2_input.evidence_refs = Vec::new();
    let checklist_2 = update::<ApiResult<OrganicComplianceChecklist>>(
        &pic,
        canister,
        owner,
        "create_organic_compliance_checklist",
        encode_args((checklist_2_input, key("ih3b1-checklist-2"))).unwrap(),
    )
    .unwrap();
    assert_eq!(checklist_2.certification_record_key, None);
    assert_eq!(checklist_2.inspector_name, None);
    assert!(checklist_2.checklist_items.is_empty());

    let readiness_input = OrganicReadinessAssessmentInput {
        organization_id: organization_id.clone(),
        assessment_key: "assessment-1".into(),
        location_id: location.id.clone(),
        assessment_date: "2026-06-01".into(),
        standard: "IFOAM".into(),
        overall_score_hundredths: Some(7_500),
        transition_progress_pct_hundredths: Some(4_000),
        soil_health_score_hundredths: Some(8_000),
        input_compliance_pct_hundredths: Some(9_000),
        pest_management_score_hundredths: Some(7_000),
        biodiversity_score_hundredths: Some(6_000),
        buffer_zone_score_hundredths: Some(10_000),
        record_completeness_pct_hundredths: Some(0),
        training_completion_pct_hundredths: Some(5_000),
        harvest_segregation_score_hundredths: Some(8_500),
        barriers: vec!["barrier-1".into()],
        recommendations: vec!["rec-1".into()],
        assessor: Some("Assessor Ada".into()),
        notes: Some("bounded readiness note".into()),
    };
    let readiness = update::<ApiResult<OrganicReadinessAssessment>>(
        &pic,
        canister,
        owner,
        "create_organic_readiness_assessment",
        encode_args((readiness_input.clone(), key("ih3b1-readiness"))).unwrap(),
    )
    .unwrap();
    assert_eq!(readiness.overall_score_hundredths, Some(7_500));
    assert_eq!(readiness.record_completeness_pct_hundredths, Some(0));
    assert_eq!(readiness.buffer_zone_score_hundredths, Some(10_000));
    assert_eq!(readiness.recommendations, vec!["rec-1"]);
    assert_eq!(
        update::<ApiResult<OrganicReadinessAssessment>>(
            &pic,
            canister,
            owner,
            "create_organic_readiness_assessment",
            encode_args((readiness_input.clone(), key("ih3b1-readiness"))).unwrap(),
        )
        .unwrap(),
        readiness
    );
    let mut readiness_bad = readiness_input.clone();
    readiness_bad.assessment_key = "assessment-bad".into();
    readiness_bad.overall_score_hundredths = Some(10_001);
    assert!(matches!(
        update::<ApiResult<OrganicReadinessAssessment>>(
            &pic,
            canister,
            owner,
            "create_organic_readiness_assessment",
            encode_args((readiness_bad, key("ih3b1-readiness-bad"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut readiness_2_input = readiness_input.clone();
    readiness_2_input.assessment_key = "assessment-2".into();
    readiness_2_input.overall_score_hundredths = None;
    readiness_2_input.transition_progress_pct_hundredths = None;
    readiness_2_input.soil_health_score_hundredths = None;
    readiness_2_input.input_compliance_pct_hundredths = None;
    readiness_2_input.pest_management_score_hundredths = None;
    readiness_2_input.biodiversity_score_hundredths = None;
    readiness_2_input.buffer_zone_score_hundredths = None;
    readiness_2_input.record_completeness_pct_hundredths = None;
    readiness_2_input.training_completion_pct_hundredths = None;
    readiness_2_input.harvest_segregation_score_hundredths = None;
    readiness_2_input.barriers = Vec::new();
    readiness_2_input.recommendations = Vec::new();
    readiness_2_input.assessor = None;
    readiness_2_input.notes = None;
    let readiness_2 = update::<ApiResult<OrganicReadinessAssessment>>(
        &pic,
        canister,
        owner,
        "create_organic_readiness_assessment",
        encode_args((readiness_2_input, key("ih3b1-readiness-2"))).unwrap(),
    )
    .unwrap();
    assert_eq!(readiness_2.overall_score_hundredths, None);
    assert_eq!(readiness_2.assessor, None);
    assert!(readiness_2.recommendations.is_empty());

    // Positive reads/paging and cross-tenant/denial.
    let cert_page = query::<ApiResult<OrganicCertificationRecordPage>>(
        &pic,
        canister,
        member,
        "list_organic_certification_records",
        encode_args((organization_id.clone(), None::<String>, Some(1u16))).unwrap(),
    )
    .unwrap();
    assert_eq!(cert_page.entries.len(), 1);
    assert_eq!(
        cert_page.next_after_certification_key.as_deref(),
        Some("cert-1")
    );
    assert_eq!(cert_page.scanned, 2);
    let cert_page_2 = query::<ApiResult<OrganicCertificationRecordPage>>(
        &pic,
        canister,
        owner,
        "list_organic_certification_records",
        encode_args((
            organization_id.clone(),
            Some("cert-1".to_owned()),
            Some(1u16),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(cert_page_2.entries[0].certification_key, "cert-2");
    assert_eq!(cert_page_2.next_after_certification_key, None);
    let plan_page = query::<ApiResult<OrganicTransitionPlanPage>>(
        &pic,
        canister,
        owner,
        "list_organic_transition_plans",
        encode_args((organization_id.clone(), None::<String>, Some(1u16))).unwrap(),
    )
    .unwrap();
    assert_eq!(plan_page.entries.len(), 1);
    assert_eq!(plan_page.next_after_plan_key.as_deref(), Some("plan-1"));
    let checklist_page = query::<ApiResult<OrganicComplianceChecklistPage>>(
        &pic,
        canister,
        owner,
        "list_organic_compliance_checklists",
        encode_args((organization_id.clone(), None::<String>, Some(1u16))).unwrap(),
    )
    .unwrap();
    assert_eq!(checklist_page.entries.len(), 1);
    assert_eq!(
        checklist_page.next_after_checklist_key.as_deref(),
        Some("checklist-1")
    );
    let readiness_page = query::<ApiResult<OrganicReadinessAssessmentPage>>(
        &pic,
        canister,
        owner,
        "list_organic_readiness_assessments",
        encode_args((organization_id.clone(), None::<String>, Some(1u16))).unwrap(),
    )
    .unwrap();
    assert_eq!(readiness_page.entries.len(), 1);
    assert_eq!(
        readiness_page.next_after_assessment_key.as_deref(),
        Some("assessment-1")
    );
    assert_eq!(
        query::<ApiResult<OrganicCertificationRecord>>(
            &pic,
            canister,
            member,
            "get_organic_certification_record",
            encode_args((organization_id.clone(), "cert-1".to_owned())).unwrap(),
        )
        .unwrap(),
        certification
    );
    assert_eq!(
        query::<ApiResult<OrganicTransitionPlan>>(
            &pic,
            canister,
            member,
            "get_organic_transition_plan",
            encode_args((organization_id.clone(), "plan-1".to_owned())).unwrap(),
        )
        .unwrap(),
        plan
    );
    assert_eq!(
        query::<ApiResult<OrganicComplianceChecklist>>(
            &pic,
            canister,
            member,
            "get_organic_compliance_checklist",
            encode_args((organization_id.clone(), "checklist-1".to_owned())).unwrap(),
        )
        .unwrap(),
        checklist
    );
    assert_eq!(
        query::<ApiResult<OrganicReadinessAssessment>>(
            &pic,
            canister,
            member,
            "get_organic_readiness_assessment",
            encode_args((organization_id.clone(), "assessment-1".to_owned())).unwrap(),
        )
        .unwrap(),
        readiness
    );
    for (method, key_value) in [
        ("get_organic_certification_record", "cert-1"),
        ("get_organic_transition_plan", "plan-1"),
        ("get_organic_compliance_checklist", "checklist-1"),
        ("get_organic_readiness_assessment", "assessment-1"),
    ] {
        assert!(query::<ApiResult<OrganicCertificationRecord>>(
            &pic,
            canister,
            foreign,
            method,
            encode_args((foreign_org.id.clone(), key_value.to_owned())).unwrap(),
        )
        .is_err());
        assert!(query::<ApiResult<OrganicCertificationRecord>>(
            &pic,
            canister,
            foreign,
            method,
            encode_args((organization_id.clone(), key_value.to_owned())).unwrap(),
        )
        .is_err());
    }
    assert!(matches!(
        query::<ApiResult<OrganicCertificationRecordPage>>(
            &pic,
            canister,
            owner,
            "list_organic_certification_records",
            encode_args((organization_id.clone(), None::<String>, Some(0u16))).unwrap(),
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"ih3b1-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        query::<ApiResult<OrganicCertificationRecord>>(
            &pic,
            canister,
            owner,
            "get_organic_certification_record",
            encode_args((organization_id.clone(), "cert-1".to_owned())).unwrap(),
        )
        .unwrap(),
        certification
    );
    assert_eq!(
        query::<ApiResult<OrganicTransitionPlan>>(
            &pic,
            canister,
            owner,
            "get_organic_transition_plan",
            encode_args((organization_id.clone(), "plan-1".to_owned())).unwrap(),
        )
        .unwrap(),
        plan
    );
    assert_eq!(
        query::<ApiResult<OrganicComplianceChecklist>>(
            &pic,
            canister,
            owner,
            "get_organic_compliance_checklist",
            encode_args((organization_id.clone(), "checklist-1".to_owned())).unwrap(),
        )
        .unwrap(),
        checklist
    );
    assert_eq!(
        query::<ApiResult<OrganicReadinessAssessment>>(
            &pic,
            canister,
            owner,
            "get_organic_readiness_assessment",
            encode_args((organization_id.clone(), "assessment-1".to_owned())).unwrap(),
        )
        .unwrap(),
        readiness
    );
    assert_eq!(
        update::<ApiResult<OrganicCertificationRecord>>(
            &pic,
            canister,
            owner,
            "create_organic_certification_record",
            encode_args((certification_input, key("ih3b1-cert"))).unwrap(),
        )
        .unwrap(),
        certification
    );
    assert_eq!(
        update::<ApiResult<OrganicReadinessAssessment>>(
            &pic,
            canister,
            owner,
            "create_organic_readiness_assessment",
            encode_args((readiness_input, key("ih3b1-readiness"))).unwrap(),
        )
        .unwrap(),
        readiness
    );
}

#[test]
fn inventory_ih3b2_organic_compliance_records_validate_replay_isolation_paging_and_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"ih3b2-owner");
    let member = user(b"ih3b2-member");
    let foreign = user(b"ih3b2-foreign");
    let organization = create_org(&pic, canister, owner, "Kokonut Adelphi", "ih3b2-org");
    let organization_id = organization.id.clone();
    let foreign_org = create_org(&pic, canister, foreign, "Foreign", "ih3b2-foreign-org");
    let location = create_location(&pic, canister, owner, &organization_id);
    update::<ApiResult<Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization_id.clone(),
            member,
            MembershipRole::Member,
            key("ih3b2-member"),
        ))
        .unwrap(),
    )
    .unwrap();

    let prohibited_input = ProhibitedSubstanceRecordInput {
        organization_id: organization_id.clone(),
        prohibited_substance_key: "prohibited-1".into(),
        location_id: location.id.clone(),
        plot_id: None,
        substance_name: "Atrazine".into(),
        substance_category: ProhibitedSubstanceCategory::SyntheticPesticide,
        cas_number: Some("1912-24-9".into()),
        date_used: "2026-04-01".into(),
        quantity_hundredths: Some(1_250),
        unit: Some(QuantityUnit::Kilogram),
        withdrawal_period_days: Some(30),
        withdrawal_end_date: Some("2026-05-01".into()),
        compliance_status: ProhibitedSubstanceComplianceStatus::UnderReview,
        notes: Some("bounded prohibited note".into()),
        evidence_refs: vec!["prohibited-evidence".into()],
    };
    let prohibited = update::<ApiResult<ProhibitedSubstanceRecord>>(
        &pic,
        canister,
        owner,
        "create_prohibited_substance_record",
        encode_args((prohibited_input.clone(), key("ih3b2-prohibited"))).unwrap(),
    )
    .unwrap();
    assert_eq!(prohibited.substance_name, "Atrazine");
    assert_eq!(
        prohibited.substance_category,
        ProhibitedSubstanceCategory::SyntheticPesticide
    );
    assert_eq!(prohibited.quantity_hundredths, Some(1_250));
    assert_eq!(prohibited.unit, Some(QuantityUnit::Kilogram));
    assert_eq!(prohibited.withdrawal_period_days, Some(30));
    assert_eq!(
        prohibited.compliance_status,
        ProhibitedSubstanceComplianceStatus::UnderReview
    );
    assert_eq!(
        update::<ApiResult<ProhibitedSubstanceRecord>>(
            &pic,
            canister,
            owner,
            "create_prohibited_substance_record",
            encode_args((prohibited_input.clone(), key("ih3b2-prohibited"))).unwrap(),
        )
        .unwrap(),
        prohibited
    );
    let mut changed = prohibited_input.clone();
    changed.compliance_status = ProhibitedSubstanceComplianceStatus::Cleared;
    assert_eq!(
        update::<ApiResult<ProhibitedSubstanceRecord>>(
            &pic,
            canister,
            owner,
            "create_prohibited_substance_record",
            encode_args((changed, key("ih3b2-prohibited"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<ProhibitedSubstanceRecord>>(
            &pic,
            canister,
            owner,
            "create_prohibited_substance_record",
            encode_args((prohibited_input.clone(), key("ih3b2-prohibited-dup"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );
    let mut prohibited_minimal = prohibited_input.clone();
    prohibited_minimal.prohibited_substance_key = "prohibited-2".into();
    prohibited_minimal.cas_number = None;
    prohibited_minimal.quantity_hundredths = None;
    prohibited_minimal.unit = None;
    prohibited_minimal.withdrawal_period_days = None;
    prohibited_minimal.withdrawal_end_date = None;
    prohibited_minimal.notes = None;
    prohibited_minimal.evidence_refs = Vec::new();
    let prohibited_2 = update::<ApiResult<ProhibitedSubstanceRecord>>(
        &pic,
        canister,
        owner,
        "create_prohibited_substance_record",
        encode_args((prohibited_minimal.clone(), key("ih3b2-prohibited-2"))).unwrap(),
    )
    .unwrap();
    assert_eq!(prohibited_2.quantity_hundredths, None);
    assert_eq!(prohibited_2.withdrawal_period_days, None);
    assert_eq!(prohibited_2.unit, None);
    for (which, idem) in [
        ("date", "ih3b2-prohibited-bad-date"),
        ("name", "ih3b2-prohibited-bad-name"),
        ("quantity", "ih3b2-prohibited-bad-quantity"),
        ("plot", "ih3b2-prohibited-bad-plot"),
    ] {
        let mut bad = prohibited_input.clone();
        bad.prohibited_substance_key = format!("bad-{idem}");
        match which {
            "date" => bad.date_used = "2026-4-1".into(),
            "name" => bad.substance_name = "x".repeat(201),
            "quantity" => bad.quantity_hundredths = Some(10_000_000_000),
            _ => bad.plot_id = Some("missing-plot".into()),
        }
        assert!(update::<ApiResult<ProhibitedSubstanceRecord>>(
            &pic,
            canister,
            owner,
            "create_prohibited_substance_record",
            encode_args((bad, key(idem))).unwrap(),
        )
        .is_err());
    }
    assert_eq!(
        update::<ApiResult<ProhibitedSubstanceRecord>>(
            &pic,
            canister,
            member,
            "create_prohibited_substance_record",
            encode_args((prohibited_input.clone(), key("ih3b2-prohibited-member"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let buffer_input = BufferZoneInput {
        organization_id: organization_id.clone(),
        buffer_zone_key: "buffer-1".into(),
        location_id: location.id.clone(),
        plot_id: None,
        buffer_name: "North hedge".into(),
        buffer_type: BufferZoneType::Hedgerow,
        width_m_hundredths: 150,
        length_m_hundredths: Some(25_000),
        area_m2_hundredths: Some(375_000),
        condition_status: BufferZoneConditionStatus::NeedsRepair,
        last_inspection_date: Some("2026-06-01".into()),
        notes: Some("bounded buffer note".into()),
        evidence_refs: vec!["buffer-evidence".into()],
    };
    let buffer = update::<ApiResult<BufferZone>>(
        &pic,
        canister,
        owner,
        "create_buffer_zone",
        encode_args((buffer_input.clone(), key("ih3b2-buffer"))).unwrap(),
    )
    .unwrap();
    assert_eq!(buffer.width_m_hundredths, 150);
    assert_eq!(buffer.length_m_hundredths, Some(25_000));
    assert_eq!(buffer.area_m2_hundredths, Some(375_000));
    assert_eq!(
        buffer.condition_status,
        BufferZoneConditionStatus::NeedsRepair
    );
    assert_eq!(
        update::<ApiResult<BufferZone>>(
            &pic,
            canister,
            owner,
            "create_buffer_zone",
            encode_args((buffer_input.clone(), key("ih3b2-buffer"))).unwrap(),
        )
        .unwrap(),
        buffer
    );
    let mut changed = buffer_input.clone();
    changed.width_m_hundredths = 151;
    assert_eq!(
        update::<ApiResult<BufferZone>>(
            &pic,
            canister,
            owner,
            "create_buffer_zone",
            encode_args((changed, key("ih3b2-buffer"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<BufferZone>>(
            &pic,
            canister,
            owner,
            "create_buffer_zone",
            encode_args((buffer_input.clone(), key("ih3b2-buffer-dup"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );
    for (which, idem) in [
        ("width-zero", "ih3b2-buffer-width-zero"),
        ("width-max", "ih3b2-buffer-width-max"),
        ("length-max", "ih3b2-buffer-length-max"),
        ("area-max", "ih3b2-buffer-area-max"),
        ("date", "ih3b2-buffer-bad-date"),
    ] {
        let mut bad = buffer_input.clone();
        bad.buffer_zone_key = format!("bad-{idem}");
        match which {
            "width-zero" => bad.width_m_hundredths = 0,
            "width-max" => bad.width_m_hundredths = 1_000_000,
            "length-max" => bad.length_m_hundredths = Some(100_000_000),
            "area-max" => bad.area_m2_hundredths = Some(10_000_000_000),
            _ => bad.last_inspection_date = Some("bad-date".into()),
        }
        assert!(update::<ApiResult<BufferZone>>(
            &pic,
            canister,
            owner,
            "create_buffer_zone",
            encode_args((bad, key(idem))).unwrap(),
        )
        .is_err());
    }
    let mut buffer_minimal = buffer_input.clone();
    buffer_minimal.buffer_zone_key = "buffer-2".into();
    buffer_minimal.plot_id = None;
    buffer_minimal.width_m_hundredths = 1;
    buffer_minimal.length_m_hundredths = None;
    buffer_minimal.area_m2_hundredths = None;
    buffer_minimal.last_inspection_date = None;
    buffer_minimal.notes = None;
    buffer_minimal.evidence_refs = Vec::new();
    let buffer_2 = update::<ApiResult<BufferZone>>(
        &pic,
        canister,
        owner,
        "create_buffer_zone",
        encode_args((buffer_minimal, key("ih3b2-buffer-2"))).unwrap(),
    )
    .unwrap();
    assert_eq!(buffer_2.width_m_hundredths, 1);
    assert_eq!(buffer_2.length_m_hundredths, None);

    let audit_input = OrganicInputAuditInput {
        organization_id: organization_id.clone(),
        input_audit_key: "input-1".into(),
        location_id: location.id.clone(),
        plot_id: None,
        crop_cycle_id: Some("cycle-1".into()),
        application_date: "2026-05-01".into(),
        input_category: OrganicInputCategory::Fertilizer,
        input_name: "Compost".into(),
        input_source: OrganicInputSource::OnFarm,
        organic_certified: Some(true),
        supplier_name: Some("Kokonut supplier".into()),
        quantity_hundredths: 2_500,
        unit: QuantityUnit::Kilogram,
        notes: Some("bounded input note".into()),
        evidence_refs: vec!["input-evidence".into()],
    };
    let audit = update::<ApiResult<OrganicInputAudit>>(
        &pic,
        canister,
        owner,
        "create_organic_input_audit",
        encode_args((audit_input.clone(), key("ih3b2-audit"))).unwrap(),
    )
    .unwrap();
    assert_eq!(audit.organic_certified, Some(true));
    assert_eq!(audit.quantity_hundredths, 2_500);
    assert_eq!(audit.unit, QuantityUnit::Kilogram);
    assert_eq!(
        update::<ApiResult<OrganicInputAudit>>(
            &pic,
            canister,
            owner,
            "create_organic_input_audit",
            encode_args((audit_input.clone(), key("ih3b2-audit"))).unwrap(),
        )
        .unwrap(),
        audit
    );
    let mut changed = audit_input.clone();
    changed.organic_certified = Some(false);
    assert_eq!(
        update::<ApiResult<OrganicInputAudit>>(
            &pic,
            canister,
            owner,
            "create_organic_input_audit",
            encode_args((changed, key("ih3b2-audit"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<OrganicInputAudit>>(
            &pic,
            canister,
            owner,
            "create_organic_input_audit",
            encode_args((audit_input.clone(), key("ih3b2-audit-dup"))).unwrap(),
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );
    for (which, idem) in [
        ("date", "ih3b2-audit-bad-date"),
        ("name", "ih3b2-audit-bad-name"),
        ("quantity", "ih3b2-audit-bad-quantity"),
        ("plot", "ih3b2-audit-bad-plot"),
    ] {
        let mut bad = audit_input.clone();
        bad.input_audit_key = format!("bad-{idem}");
        match which {
            "date" => bad.application_date = "bad".into(),
            "name" => bad.input_name = "x".repeat(201),
            "quantity" => bad.quantity_hundredths = 10_000_000_000,
            _ => bad.plot_id = Some("missing-plot".into()),
        }
        assert!(update::<ApiResult<OrganicInputAudit>>(
            &pic,
            canister,
            owner,
            "create_organic_input_audit",
            encode_args((bad, key(idem))).unwrap(),
        )
        .is_err());
    }
    let mut audit_2_input = audit_input.clone();
    audit_2_input.input_audit_key = "input-2".into();
    audit_2_input.organic_certified = None;
    audit_2_input.supplier_name = None;
    audit_2_input.quantity_hundredths = 0;
    audit_2_input.unit = QuantityUnit::Unit;
    audit_2_input.notes = None;
    audit_2_input.evidence_refs = Vec::new();
    let audit_2 = update::<ApiResult<OrganicInputAudit>>(
        &pic,
        canister,
        owner,
        "create_organic_input_audit",
        encode_args((audit_2_input, key("ih3b2-audit-2"))).unwrap(),
    )
    .unwrap();
    assert_eq!(audit_2.organic_certified, None);
    assert_eq!(audit_2.quantity_hundredths, 0);
    assert_eq!(audit_2.unit, QuantityUnit::Unit);

    // Positive reads, paging, denials and cross-tenant isolation.
    let prohibited_page = query::<ApiResult<ProhibitedSubstanceRecordPage>>(
        &pic,
        canister,
        member,
        "list_prohibited_substance_records",
        encode_args((organization_id.clone(), None::<String>, Some(1u16))).unwrap(),
    )
    .unwrap();
    assert_eq!(prohibited_page.entries.len(), 1);
    assert_eq!(
        prohibited_page
            .next_after_prohibited_substance_key
            .as_deref(),
        Some("prohibited-1")
    );
    let prohibited_page_2 = query::<ApiResult<ProhibitedSubstanceRecordPage>>(
        &pic,
        canister,
        owner,
        "list_prohibited_substance_records",
        encode_args((
            organization_id.clone(),
            Some("prohibited-1".to_owned()),
            Some(1u16),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        prohibited_page_2.entries[0].prohibited_substance_key,
        "prohibited-2"
    );
    let buffer_page = query::<ApiResult<BufferZonePage>>(
        &pic,
        canister,
        owner,
        "list_buffer_zones",
        encode_args((organization_id.clone(), None::<String>, Some(1u16))).unwrap(),
    )
    .unwrap();
    assert_eq!(buffer_page.entries.len(), 1);
    assert_eq!(
        buffer_page.next_after_buffer_zone_key.as_deref(),
        Some("buffer-1")
    );
    let audit_page = query::<ApiResult<OrganicInputAuditPage>>(
        &pic,
        canister,
        owner,
        "list_organic_input_audits",
        encode_args((organization_id.clone(), None::<String>, Some(1u16))).unwrap(),
    )
    .unwrap();
    assert_eq!(audit_page.entries.len(), 1);
    assert_eq!(
        audit_page.next_after_input_audit_key.as_deref(),
        Some("input-1")
    );
    assert_eq!(
        query::<ApiResult<ProhibitedSubstanceRecord>>(
            &pic,
            canister,
            member,
            "get_prohibited_substance_record",
            encode_args((organization_id.clone(), "prohibited-1".to_owned())).unwrap(),
        )
        .unwrap(),
        prohibited
    );
    assert_eq!(
        query::<ApiResult<BufferZone>>(
            &pic,
            canister,
            member,
            "get_buffer_zone",
            encode_args((organization_id.clone(), "buffer-1".to_owned())).unwrap(),
        )
        .unwrap(),
        buffer
    );
    assert_eq!(
        query::<ApiResult<OrganicInputAudit>>(
            &pic,
            canister,
            member,
            "get_organic_input_audit",
            encode_args((organization_id.clone(), "input-1".to_owned())).unwrap(),
        )
        .unwrap(),
        audit
    );
    assert!(query::<ApiResult<ProhibitedSubstanceRecord>>(
        &pic,
        canister,
        foreign,
        "get_prohibited_substance_record",
        encode_args((organization_id.clone(), "prohibited-1".to_owned())).unwrap(),
    )
    .is_err());
    assert!(query::<ApiResult<BufferZone>>(
        &pic,
        canister,
        foreign,
        "get_buffer_zone",
        encode_args((organization_id.clone(), "buffer-1".to_owned())).unwrap(),
    )
    .is_err());
    assert!(query::<ApiResult<OrganicInputAudit>>(
        &pic,
        canister,
        foreign,
        "get_organic_input_audit",
        encode_args((organization_id.clone(), "input-1".to_owned())).unwrap(),
    )
    .is_err());
    assert!(query::<ApiResult<BufferZonePage>>(
        &pic,
        canister,
        owner,
        "list_buffer_zones",
        encode_args((foreign_org.id.clone(), None::<String>, None::<u16>)).unwrap(),
    )
    .is_err());

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"ih3b2-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        query::<ApiResult<ProhibitedSubstanceRecord>>(
            &pic,
            canister,
            owner,
            "get_prohibited_substance_record",
            encode_args((organization_id.clone(), "prohibited-1".to_owned())).unwrap(),
        )
        .unwrap(),
        prohibited
    );
    assert_eq!(
        query::<ApiResult<BufferZone>>(
            &pic,
            canister,
            owner,
            "get_buffer_zone",
            encode_args((organization_id.clone(), "buffer-1".to_owned())).unwrap(),
        )
        .unwrap(),
        buffer
    );
    assert_eq!(
        query::<ApiResult<OrganicInputAudit>>(
            &pic,
            canister,
            owner,
            "get_organic_input_audit",
            encode_args((organization_id.clone(), "input-1".to_owned())).unwrap(),
        )
        .unwrap(),
        audit
    );
    assert_eq!(
        update::<ApiResult<BufferZone>>(
            &pic,
            canister,
            owner,
            "create_buffer_zone",
            encode_args((buffer_input, key("ih3b2-buffer"))).unwrap(),
        )
        .unwrap(),
        buffer
    );
    assert_eq!(
        update::<ApiResult<OrganicInputAudit>>(
            &pic,
            canister,
            owner,
            "create_organic_input_audit",
            encode_args((audit_input, key("ih3b2-audit"))).unwrap(),
        )
        .unwrap(),
        audit
    );
}
