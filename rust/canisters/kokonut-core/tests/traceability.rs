//! Phase 6 PR4 PocketIC acceptance. Disposable, append-only, no live chain.
use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    Batch, BatchInput, BatchPage, BatchStatus, BatchStatusDetail, CoreError, Membership,
    MembershipRole, Organization, Profile, QuantityUnit, TraceabilityDetail, TraceabilityEvent,
    TraceabilityEventPage, TraceabilityEventType,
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
    format!("traceability-{tag}")
}
fn org(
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
fn batch_input(organization_id: &str, location_id: &str, batch_key: &str) -> BatchInput {
    BatchInput {
        organization_id: organization_id.to_owned(),
        batch_key: batch_key.to_owned(),
        name: "Maize batch".into(),
        location_id: location_id.to_owned(),
        plot_id: None,
        crop_cycle_id: Some("cycle-1".into()),
        harvest_key: None,
        quantity: 100,
        unit: QuantityUnit::Kilogram,
        harvest_date: "2026-12-09".into(),
        crop_name: Some("Maize".into()),
        variety: Some("Yellow".into()),
        organic: Some(true),
        expiry_date: Some("2027-01-01".into()),
        notes: Some("bounded batch note".into()),
        source_record: Some("legacy-produce-batch".into()),
        source_version: Some(1),
    }
}

#[test]
fn traceability_batch_custody_quality_certificate_shipment_provenance_replay_append_only_paging_isolation_upgrade(
) {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"trace-owner");
    let member = user(b"trace-member");
    let foreign = user(b"trace-foreign");
    let organization = org(&pic, canister, owner, "Kokonut Adelphi", "org-a");
    let organization_id = organization.id.clone();
    let location = location(&pic, canister, owner, &organization_id);
    let _other = org(&pic, canister, foreign, "Foreign", "org-b");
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
    let input = batch_input(&organization_id, &location.id, "batch-1");
    let create_idem = key("batch-create");
    let created = update::<ApiResult<Batch>>(
        &pic,
        canister,
        owner,
        "create_batch",
        encode_args((input.clone(), create_idem.clone())).unwrap(),
    )
    .unwrap();
    assert_eq!(created.batch_key, "batch-1");
    assert_eq!(created.status, BatchStatus::Active);
    assert_eq!(created.quantity, 100);
    assert_eq!(created.unit, QuantityUnit::Kilogram);
    assert_eq!(created.location_id, location.id);
    assert_eq!(created.crop_name.as_deref(), Some("Maize"));
    assert_eq!(created.variety.as_deref(), Some("Yellow"));
    assert_eq!(created.organic, Some(true));
    assert_eq!(created.expiry_date.as_deref(), Some("2027-01-01"));
    assert_eq!(created.notes.as_deref(), Some("bounded batch note"));
    assert_eq!(
        created.source_record.as_deref(),
        Some("legacy-produce-batch")
    );
    assert_eq!(created.source_version, Some(1));
    let replay = update::<ApiResult<Batch>>(
        &pic,
        canister,
        owner,
        "create_batch",
        encode_args((input.clone(), create_idem.clone())).unwrap(),
    )
    .unwrap();
    assert_eq!(replay, created);
    let mut changed = input.clone();
    changed.quantity = 99;
    assert_eq!(
        update::<ApiResult<Batch>>(
            &pic,
            canister,
            owner,
            "create_batch",
            encode_args((changed, create_idem.clone())).unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    let mut bad = input.clone();
    bad.batch_key = "bad".into();
    bad.location_id = "nope".into();
    assert_eq!(
        update::<ApiResult<Batch>>(
            &pic,
            canister,
            owner,
            "create_batch",
            encode_args((bad, key("bad"))).unwrap()
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        update::<ApiResult<Batch>>(
            &pic,
            canister,
            member,
            "create_batch",
            encode_args((input.clone(), key("member-create"))).unwrap()
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        query::<ApiResult<BatchPage>>(
            &pic,
            canister,
            foreign,
            "list_batches",
            encode_args((organization_id.clone(), None::<String>, None::<u16>)).unwrap()
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let mut bad_crop = batch_input(&organization_id, &location.id, "bad-crop");
    bad_crop.crop_name = Some("x".repeat(201));
    assert!(matches!(
        update::<ApiResult<Batch>>(
            &pic,
            canister,
            owner,
            "create_batch",
            encode_args((bad_crop, key("bad-crop"))).unwrap()
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_expiry = batch_input(&organization_id, &location.id, "bad-expiry");
    bad_expiry.expiry_date = Some("2027-1-1".into());
    assert_eq!(
        update::<ApiResult<Batch>>(
            &pic,
            canister,
            owner,
            "create_batch",
            encode_args((bad_expiry, key("bad-expiry"))).unwrap()
        )
        .unwrap_err(),
        CoreError::InvalidInput("expiry_date must be YYYY-MM-DD".to_owned())
    );
    let mut bad_notes = batch_input(&organization_id, &location.id, "bad-notes");
    bad_notes.notes = Some(" ".into());
    assert!(matches!(
        update::<ApiResult<Batch>>(
            &pic,
            canister,
            owner,
            "create_batch",
            encode_args((bad_notes, key("bad-notes"))).unwrap()
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut minimal = batch_input(&organization_id, &location.id, "batch-minimal");
    minimal.crop_name = None;
    minimal.variety = None;
    minimal.organic = None;
    minimal.expiry_date = None;
    minimal.notes = None;
    let minimal_batch = update::<ApiResult<Batch>>(
        &pic,
        canister,
        owner,
        "create_batch",
        encode_args((minimal, key("batch-minimal"))).unwrap(),
    )
    .unwrap();
    assert_eq!(minimal_batch.crop_name, None);
    assert_eq!(minimal_batch.variety, None);
    assert_eq!(minimal_batch.organic, None);
    assert_eq!(minimal_batch.expiry_date, None);
    assert_eq!(minimal_batch.notes, None);
    let batch2 = update::<ApiResult<Batch>>(
        &pic,
        canister,
        owner,
        "create_batch",
        encode_args((
            batch_input(&organization_id, &location.id, "batch-2"),
            key("batch-2-create"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(batch2.status, BatchStatus::Active);
    let status_idem = key("batch-2-status-1");
    let status_args = (
        organization_id.clone(),
        "batch-2".to_owned(),
        BatchStatus::InTransit,
        "dispatch".to_owned(),
        vec!["status-evidence".to_owned()],
        status_idem.clone(),
    );
    let status_event = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transition_batch_status",
        encode_args(status_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(status_event.kind, TraceabilityEventType::BatchStatus);
    assert!(matches!(
        &status_event.detail,
        TraceabilityDetail::BatchStatus(BatchStatusDetail {
            from: BatchStatus::Active,
            to: BatchStatus::InTransit
        })
    ));
    assert_eq!(status_event.actor, owner);
    assert_eq!(status_event.reason.as_deref(), Some("dispatch"));
    assert_eq!(
        query::<ApiResult<Batch>>(
            &pic,
            canister,
            owner,
            "get_batch",
            encode_args((organization_id.clone(), "batch-2".to_owned())).unwrap(),
        )
        .unwrap()
        .status,
        BatchStatus::InTransit
    );
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_batch_status",
            encode_args(status_args.clone()).unwrap(),
        )
        .unwrap(),
        status_event
    );
    let mut changed_status = status_args.clone();
    changed_status.3 = "changed".to_owned();
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_batch_status",
            encode_args(changed_status).unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            member,
            "transition_batch_status",
            encode_args((
                organization_id.clone(),
                "batch-2".to_owned(),
                BatchStatus::Delivered,
                "denied".to_owned(),
                Vec::<String>::new(),
                key("batch-2-status-member"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_batch_status",
            encode_args((
                organization_id.clone(),
                "batch-2".to_owned(),
                BatchStatus::Consumed,
                "not allowed".to_owned(),
                Vec::<String>::new(),
                key("batch-2-status-invalid"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "batch status transition from in_transit to consumed is not allowed".to_owned()
        )
    );
    let delivered_event = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transition_batch_status",
        encode_args((
            organization_id.clone(),
            "batch-2".to_owned(),
            BatchStatus::Delivered,
            "delivered".to_owned(),
            vec!["delivery-evidence".to_owned()],
            key("batch-2-status-2"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert!(matches!(
        &delivered_event.detail,
        TraceabilityDetail::BatchStatus(BatchStatusDetail {
            from: BatchStatus::InTransit,
            to: BatchStatus::Delivered
        })
    ));
    let expired_event = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transition_batch_status",
        encode_args((
            organization_id.clone(),
            "batch-2".to_owned(),
            BatchStatus::Expired,
            "expired".to_owned(),
            Vec::<String>::new(),
            key("batch-2-status-3"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert!(matches!(
        &expired_event.detail,
        TraceabilityDetail::BatchStatus(BatchStatusDetail {
            from: BatchStatus::Delivered,
            to: BatchStatus::Expired
        })
    ));
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_batch_status",
            encode_args((
                organization_id.clone(),
                "batch-2".to_owned(),
                BatchStatus::Active,
                "terminal".to_owned(),
                Vec::<String>::new(),
                key("batch-2-status-terminal"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "batch status transition from expired to active is not allowed".to_owned()
        )
    );

    let custody_idem = key("custody-1");
    let custody_args = (
        organization_id.clone(),
        "batch-1".to_owned(),
        member,
        "storage".to_owned(),
        30u64,
        "custody transfer".to_owned(),
        Some("refrigerated truck".to_owned()),
        Some("TRK-9".to_owned()),
        Some("custody notes".to_owned()),
        vec!["custody-evidence".to_owned()],
        custody_idem.clone(),
    );
    let custody = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transfer_custody",
        encode_args(custody_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(custody.kind, TraceabilityEventType::Custody);
    assert!(
        matches!(&custody.detail,TraceabilityDetail::Custody(detail) if detail.from==owner && detail.to==member && detail.quantity==30 && detail.to_location=="storage" && detail.transfer_method.as_deref()==Some("refrigerated truck") && detail.vehicle_id.as_deref()==Some("TRK-9") && detail.notes.as_deref()==Some("custody notes"))
    );
    assert_eq!(custody.reason.as_deref(), Some("custody transfer"));
    let custody_replay = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transfer_custody",
        encode_args(custody_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(custody_replay, custody);
    let mut changed_custody = custody_args.clone();
    changed_custody.3 = "elsewhere".into();
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transfer_custody",
            encode_args(changed_custody).unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transfer_custody",
        encode_args((
            organization_id.clone(),
            "batch-1".to_owned(),
            member,
            "x".to_owned(),
            101u64,
            "too much".to_owned(),
            None::<String>,
            None::<String>,
            None::<String>,
            Vec::<String>::new(),
            key("custody-too-much")
        ))
        .unwrap()
    )
    .is_err());
    assert!(matches!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transfer_custody",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                member,
                "storage".to_owned(),
                10u64,
                "invalid method".to_owned(),
                Some("x".repeat(101)),
                None::<String>,
                None::<String>,
                Vec::<String>::new(),
                key("custody-bad-method")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(matches!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transfer_custody",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                member,
                "storage".to_owned(),
                10u64,
                "invalid vehicle".to_owned(),
                None::<String>,
                Some("v".repeat(101)),
                None::<String>,
                Vec::<String>::new(),
                key("custody-bad-vehicle")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(matches!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transfer_custody",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                member,
                "storage".to_owned(),
                10u64,
                "invalid notes".to_owned(),
                None::<String>,
                None::<String>,
                Some(" ".to_owned()),
                Vec::<String>::new(),
                key("custody-bad-notes")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));

    let quality_idem = key("quality-1");
    let quality_args = (
        organization_id.clone(),
        "batch-1".to_owned(),
        "harvest".to_owned(),
        true,
        Some("A".to_owned()),
        Some("checked".to_owned()),
        vec!["quality-evidence".to_owned()],
        quality_idem.clone(),
    );
    let quality = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        member,
        "record_quality",
        encode_args(quality_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(quality.kind, TraceabilityEventType::Quality);
    assert!(
        matches!(&quality.detail,TraceabilityDetail::Quality(detail) if detail.passed && detail.grade.as_deref()==Some("A") && detail.inspection_point=="harvest")
    );
    let quality_replay = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        member,
        "record_quality",
        encode_args(quality_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(quality_replay, quality);
    let mut changed_quality = quality_args.clone();
    changed_quality.3 = false;
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            member,
            "record_quality",
            encode_args(changed_quality).unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    let certificate_idem = key("certificate-1");
    let certificate_args = (
        organization_id.clone(),
        "batch-1".to_owned(),
        "organic-1".to_owned(),
        "Organic".to_owned(),
        "Kokonut".to_owned(),
        Some("CERT-1".to_owned()),
        "2026-12-01".to_owned(),
        Some("2027-12-01".to_owned()),
        vec!["certificate-evidence".to_owned()],
        certificate_idem.clone(),
    );
    let certificate = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        member,
        "record_certificate",
        encode_args(certificate_args.clone()).unwrap(),
    )
    .unwrap();
    assert!(
        matches!(&certificate.detail,TraceabilityDetail::Certificate(detail) if detail.certificate_key=="organic-1" && detail.issuing_body=="Kokonut" && detail.certificate_number.as_deref()==Some("CERT-1") && detail.issued_date=="2026-12-01" && detail.expiry_date.as_deref()==Some("2027-12-01") && detail.created_by==member)
    );
    let certificate_replay = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        member,
        "record_certificate",
        encode_args(certificate_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(certificate_replay, certificate);
    let mut changed_certificate = certificate_args.clone();
    changed_certificate.4 = "Other".into();
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            member,
            "record_certificate",
            encode_args(changed_certificate).unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    let shipment_idem = key("shipment-1");
    let shipment_args = (
        organization_id.clone(),
        "batch-1".to_owned(),
        "shipment-1".to_owned(),
        "market".to_owned(),
        30u64,
        100u64,
        Some(120u64),
        vec!["shipment-evidence".to_owned()],
        shipment_idem.clone(),
    );
    let shipment = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "record_shipment",
        encode_args(shipment_args.clone()).unwrap(),
    )
    .unwrap();
    assert!(
        matches!(&shipment.detail,TraceabilityDetail::Shipment(detail) if detail.shipment_key=="shipment-1" && detail.quantity==30 && detail.destination=="market" && detail.received_at_ns==Some(120))
    );
    let shipment_replay = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "record_shipment",
        encode_args(shipment_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(shipment_replay, shipment);
    let mut changed_shipment = shipment_args.clone();
    changed_shipment.3 = "other".into();
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "record_shipment",
            encode_args(changed_shipment).unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    let provenance_idem = key("provenance-1");
    let provenance_args = (
        organization_id.clone(),
        "batch-1".to_owned(),
        "provenance-1".to_owned(),
        "batch-2".to_owned(),
        "split".to_owned(),
        Some("split from".to_owned()),
        vec!["provenance-evidence".to_owned()],
        provenance_idem.clone(),
    );
    let provenance = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "add_provenance_link",
        encode_args(provenance_args.clone()).unwrap(),
    )
    .unwrap();
    assert!(
        matches!(&provenance.detail,TraceabilityDetail::Provenance(detail) if detail.linked_batch_key=="batch-2" && detail.relationship=="split")
    );
    let provenance_replay = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "add_provenance_link",
        encode_args(provenance_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(provenance_replay, provenance);
    let mut changed_provenance = provenance_args.clone();
    changed_provenance.4 = "other".into();
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "add_provenance_link",
            encode_args(changed_provenance).unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );

    let history_before_replay = query::<ApiResult<TraceabilityEventPage>>(
        &pic,
        canister,
        owner,
        "list_traceability_events",
        encode_args((
            organization_id.clone(),
            Some("batch-1".to_owned()),
            None::<String>,
            Some(100u16),
        ))
        .unwrap(),
    )
    .unwrap()
    .entries;
    assert!(history_before_replay
        .iter()
        .any(|event| matches!(event.detail, TraceabilityDetail::Custody(_))));
    assert!(history_before_replay
        .iter()
        .any(|event| matches!(event.detail, TraceabilityDetail::Quality(_))));
    assert!(history_before_replay
        .iter()
        .any(|event| matches!(event.detail, TraceabilityDetail::Certificate(_))));
    assert!(history_before_replay
        .iter()
        .any(|event| matches!(event.detail, TraceabilityDetail::Shipment(_))));
    assert!(history_before_replay
        .iter()
        .any(|event| matches!(event.detail, TraceabilityDetail::Provenance(_))));
    let mut keys = history_before_replay
        .iter()
        .map(|event| event.event_key.clone())
        .collect::<Vec<_>>();
    let mut unique = keys.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), keys.len());
    keys.sort();
    assert!(!keys.is_empty());
    let mut items = Vec::new();
    let mut after = None;
    loop {
        let page = query::<ApiResult<BatchPage>>(
            &pic,
            canister,
            owner,
            "list_batches",
            encode_args((organization_id.clone(), after, Some(1u16))).unwrap(),
        )
        .unwrap();
        assert!(page.entries.len() <= 1);
        items.extend(page.entries.into_iter().map(|entry| entry.batch_key));
        match page.next_after_batch_key {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    let mut unique = items.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), items.len());
    let mut event_items = Vec::new();
    let mut after = None;
    loop {
        let page = query::<ApiResult<TraceabilityEventPage>>(
            &pic,
            canister,
            owner,
            "list_traceability_events",
            encode_args((
                organization_id.clone(),
                Some("batch-1".to_owned()),
                after,
                Some(1u16),
            ))
            .unwrap(),
        )
        .unwrap();
        assert!(page.entries.len() <= 1);
        event_items.extend(page.entries.into_iter().map(|entry| entry.event_key));
        match page.next_after_event_key {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    let mut unique = event_items.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), event_items.len());
    assert_eq!(event_items.len(), history_before_replay.len());
    assert!(query::<ApiResult<TraceabilityEventPage>>(
        &pic,
        canister,
        foreign,
        "list_traceability_events",
        encode_args((
            organization_id.clone(),
            None::<String>,
            None::<String>,
            None::<u16>
        ))
        .unwrap()
    )
    .is_err());

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"trace-upgrade-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    let persisted = query::<ApiResult<Batch>>(
        &pic,
        canister,
        owner,
        "get_batch",
        encode_args((organization_id.clone(), "batch-1".to_owned())).unwrap(),
    )
    .unwrap();
    assert_eq!(persisted, created);
    assert_eq!(
        query::<ApiResult<Batch>>(
            &pic,
            canister,
            owner,
            "get_batch",
            encode_args((organization_id.clone(), "batch-2".to_owned())).unwrap(),
        )
        .unwrap()
        .status,
        BatchStatus::Expired
    );
    let history_after_upgrade = query::<ApiResult<TraceabilityEventPage>>(
        &pic,
        canister,
        owner,
        "list_traceability_events",
        encode_args((
            organization_id.clone(),
            Some("batch-1".to_owned()),
            None::<String>,
            Some(100u16),
        ))
        .unwrap(),
    )
    .unwrap()
    .entries;
    assert_eq!(history_after_upgrade.len(), history_before_replay.len());
    let replay_after_upgrade = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transfer_custody",
        encode_args(custody_args).unwrap(),
    )
    .unwrap();
    assert_eq!(replay_after_upgrade, custody);
    let history_after_replay = query::<ApiResult<TraceabilityEventPage>>(
        &pic,
        canister,
        owner,
        "list_traceability_events",
        encode_args((
            organization_id.clone(),
            Some("batch-1".to_owned()),
            None::<String>,
            Some(100u16),
        ))
        .unwrap(),
    )
    .unwrap()
    .entries;
    assert_eq!(history_after_replay.len(), history_before_replay.len());
}
