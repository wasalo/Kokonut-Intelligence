//! Phase 6 PR4 PocketIC acceptance. Disposable, append-only, no live chain.
use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    Batch, BatchInput, BatchPage, BatchStatus, BatchStatusDetail, CertificateStatus, CoreError,
    CustodyDetailsInput, CustodyStatus, GeoPoint, Membership, MembershipRole, Organization,
    Profile, ProvenanceStatus, QualityMeasurementsInput, QualityStatus, QuantityUnit,
    TraceabilityDetail, TraceabilityEvent, TraceabilityEventPage, TraceabilityEventType,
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
        origin_point: None,
        origin_farm_name: None,
        source_system: None,
        source_id: None,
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
        Some(CustodyDetailsInput {
            received_at_ns: Some(1_700_000_000_000_000_000),
            temperature_at_transfer_c_scaled: Some(425),
            gps_point: Some(GeoPoint::from_scaled(1_234_567, -7_654_321)),
            from_actor_name: Some("Owner Actor".into()),
            from_actor_type: Some("farmer".into()),
            to_actor_name: Some("Member Actor".into()),
            to_actor_type: Some("handler".into()),
            sequence_num: Some(3),
            source_system: Some("legacy-custody".into()),
            source_id: Some("custody-legacy-1".into()),
        }),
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
        matches!(&custody.detail,TraceabilityDetail::Custody(detail) if detail.from==owner && detail.to==member && detail.quantity==30 && detail.to_location=="storage" && detail.transfer_method.as_deref()==Some("refrigerated truck") && detail.vehicle_id.as_deref()==Some("TRK-9") && detail.notes.as_deref()==Some("custody notes") && detail.received_at_ns==Some(1_700_000_000_000_000_000) && detail.temperature_at_transfer_c_scaled==Some(425) && detail.gps_point==Some(GeoPoint::from_scaled(1_234_567, -7_654_321)) && detail.from_actor_name.as_deref()==Some("Owner Actor") && detail.from_actor_type.as_deref()==Some("farmer") && detail.to_actor_name.as_deref()==Some("Member Actor") && detail.to_actor_type.as_deref()==Some("handler") && detail.sequence_num==Some(3) && detail.source_system.as_deref()==Some("legacy-custody") && detail.source_id.as_deref()==Some("custody-legacy-1"))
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
            key("custody-too-much"),
            None::<CustodyDetailsInput>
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
                key("custody-bad-method"),
                None::<CustodyDetailsInput>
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
                key("custody-bad-vehicle"),
                None::<CustodyDetailsInput>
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
                key("custody-bad-notes"),
                None::<CustodyDetailsInput>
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
        None::<QualityMeasurementsInput>,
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
        None::<String>,
        Vec::<String>::new(),
        None::<String>,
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
        None::<String>,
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

#[test]
fn traceability_r3_quality_measurements_validate_replay_isolation_and_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"trace-r3-owner");
    let member = user(b"trace-r3-member");
    let foreign = user(b"trace-r3-foreign");
    let organization = org(&pic, canister, owner, "Kokonut Adelphi", "r3-org");
    let organization_id = organization.id.clone();
    let foreign_org = org(&pic, canister, foreign, "Foreign", "r3-foreign-org");
    let location = location(&pic, canister, owner, &organization_id);
    update::<ApiResult<Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization_id.clone(),
            member,
            MembershipRole::Member,
            key("r3-member"),
        ))
        .unwrap(),
    )
    .unwrap();
    let input = batch_input(&organization_id, &location.id, "batch-1");
    let created = update::<ApiResult<Batch>>(
        &pic,
        canister,
        owner,
        "create_batch",
        encode_args((input, key("r3-batch"))).unwrap(),
    )
    .unwrap();
    assert_eq!(created.batch_key, "batch-1");

    let measurements = QualityMeasurementsInput {
        inspector_name: Some("Inspector Ada".into()),
        inspector_org: Some("Organic Org".into()),
        score_scaled: Some(8_750),
        moisture_pct_scaled: Some(1_250),
        foreign_material_pct_scaled: Some(-150),
        temperature_c_scaled: Some(425),
        appearance_score_scaled: Some(9_000),
        freshness_score_scaled: Some(8_500),
        size_uniformity_scaled: Some(8_995),
        defect_count: Some(2),
        defect_notes: Some("minor blemishes".into()),
        corrective_action: Some("re-sort".into()),
        notes: Some("bounded quality note".into()),
    };
    let quality_args = (
        organization_id.clone(),
        "batch-1".to_owned(),
        "harvest".to_owned(),
        true,
        Some("A".to_owned()),
        Some("checked".to_owned()),
        Some(measurements.clone()),
        vec!["quality-evidence".to_owned()],
        key("quality-r3-1"),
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
    match &quality.detail {
        TraceabilityDetail::Quality(detail) => {
            assert_eq!(detail.inspection_point, "harvest");
            assert!(detail.passed);
            assert_eq!(detail.grade.as_deref(), Some("A"));
            assert_eq!(detail.inspector_name.as_deref(), Some("Inspector Ada"));
            assert_eq!(detail.inspector_org.as_deref(), Some("Organic Org"));
            assert_eq!(detail.score_scaled, Some(8_750));
            assert_eq!(detail.moisture_pct_scaled, Some(1_250));
            assert_eq!(detail.foreign_material_pct_scaled, Some(-150));
            assert_eq!(detail.temperature_c_scaled, Some(425));
            assert_eq!(detail.appearance_score_scaled, Some(9_000));
            assert_eq!(detail.freshness_score_scaled, Some(8_500));
            assert_eq!(detail.size_uniformity_scaled, Some(8_995));
            assert_eq!(detail.defect_count, Some(2));
            assert_eq!(detail.defect_notes.as_deref(), Some("minor blemishes"));
            assert_eq!(detail.corrective_action.as_deref(), Some("re-sort"));
            assert_eq!(detail.notes.as_deref(), Some("bounded quality note"));
        }
        other => panic!("unexpected detail: {other:?}"),
    }
    let replay = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        member,
        "record_quality",
        encode_args(quality_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(replay, quality);
    let mut changed = quality_args.clone();
    changed.6.as_mut().unwrap().score_scaled = Some(8_751);
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            member,
            "record_quality",
            encode_args(changed).unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            foreign,
            "record_quality",
            encode_args((
                foreign_org.id.clone(),
                "batch-1".to_owned(),
                "harvest".to_owned(),
                true,
                Some("A".to_owned()),
                Some("foreign".to_owned()),
                Some(measurements.clone()),
                vec!["quality-evidence".to_owned()],
                key("quality-r3-foreign"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let record_invalid = |bad: QualityMeasurementsInput, idem: &str| {
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            member,
            "record_quality",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                "harvest".to_owned(),
                true,
                Some("A".to_owned()),
                Some("checked".to_owned()),
                Some(bad),
                vec!["quality-evidence".to_owned()],
                key(idem),
            ))
            .unwrap(),
        )
    };
    let mut bad = measurements.clone();
    bad.inspector_name = Some("x".repeat(251));
    assert!(matches!(
        record_invalid(bad, "bad-inspector-name").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad = measurements.clone();
    bad.inspector_org = Some(" ".into());
    assert!(matches!(
        record_invalid(bad, "bad-inspector-org").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad = measurements.clone();
    bad.score_scaled = Some(10_001);
    assert_eq!(
        record_invalid(bad, "bad-score").unwrap_err(),
        CoreError::InvalidInput("score_scaled must be between 0 and 10000".to_owned())
    );
    let mut bad = measurements.clone();
    bad.moisture_pct_scaled = Some(-100_000);
    assert_eq!(
        record_invalid(bad, "bad-moisture").unwrap_err(),
        CoreError::InvalidInput("moisture_pct_scaled must be between -99999 and 99999".to_owned())
    );
    let mut bad = measurements.clone();
    bad.foreign_material_pct_scaled = Some(100_000);
    assert_eq!(
        record_invalid(bad, "bad-foreign").unwrap_err(),
        CoreError::InvalidInput(
            "foreign_material_pct_scaled must be between -99999 and 99999".to_owned()
        )
    );
    let mut bad = measurements.clone();
    bad.temperature_c_scaled = Some(100_000);
    assert_eq!(
        record_invalid(bad, "bad-temperature").unwrap_err(),
        CoreError::InvalidInput("temperature_c_scaled must be between 0 and 99999".to_owned())
    );
    let mut bad = measurements.clone();
    bad.appearance_score_scaled = Some(-100_000);
    assert_eq!(
        record_invalid(bad, "bad-appearance").unwrap_err(),
        CoreError::InvalidInput(
            "appearance_score_scaled must be between -99999 and 99999".to_owned()
        )
    );
    let mut bad = measurements.clone();
    bad.freshness_score_scaled = Some(100_000);
    assert_eq!(
        record_invalid(bad, "bad-freshness").unwrap_err(),
        CoreError::InvalidInput(
            "freshness_score_scaled must be between -99999 and 99999".to_owned()
        )
    );
    let mut bad = measurements.clone();
    bad.size_uniformity_scaled = Some(-100_000);
    assert_eq!(
        record_invalid(bad, "bad-size").unwrap_err(),
        CoreError::InvalidInput(
            "size_uniformity_scaled must be between -99999 and 99999".to_owned()
        )
    );
    let mut bad = measurements.clone();
    bad.defect_notes = Some("x".repeat(4097));
    assert!(matches!(
        record_invalid(bad, "bad-defect-notes").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad = measurements.clone();
    bad.corrective_action = Some(" ".into());
    assert!(matches!(
        record_invalid(bad, "bad-corrective-action").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad = measurements;
    bad.notes = Some("x".repeat(4097));
    assert!(matches!(
        record_invalid(bad, "bad-notes").unwrap_err(),
        CoreError::InvalidInput(_)
    ));

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"trace-r3-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            member,
            "record_quality",
            encode_args(quality_args).unwrap(),
        )
        .unwrap(),
        quality
    );
    let events = query::<ApiResult<TraceabilityEventPage>>(
        &pic,
        canister,
        owner,
        "list_traceability_events",
        encode_args((
            organization_id,
            Some("batch-1".to_owned()),
            None::<String>,
            Some(100u16),
        ))
        .unwrap(),
    )
    .unwrap()
    .entries;
    assert!(events.iter().any(|event| {
        matches!(
            &event.detail,
            TraceabilityDetail::Quality(detail)
                if detail.score_scaled == Some(8_750)
                    && detail.inspector_name.as_deref() == Some("Inspector Ada")
                    && detail.defect_count == Some(2)
                    && detail.notes.as_deref() == Some("bounded quality note")
        )
    }));
}

#[test]
fn traceability_r4_certificate_scope_notes_validate_replay_isolation_and_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"trace-r4-owner");
    let member = user(b"trace-r4-member");
    let foreign = user(b"trace-r4-foreign");
    let organization = org(&pic, canister, owner, "Kokonut Adelphi", "r4-org");
    let organization_id = organization.id.clone();
    let foreign_org = org(&pic, canister, foreign, "Foreign", "r4-foreign-org");
    let location = location(&pic, canister, owner, &organization_id);
    update::<ApiResult<Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization_id.clone(),
            member,
            MembershipRole::Member,
            key("r4-member"),
        ))
        .unwrap(),
    )
    .unwrap();
    let input = batch_input(&organization_id, &location.id, "batch-1");
    let created = update::<ApiResult<Batch>>(
        &pic,
        canister,
        owner,
        "create_batch",
        encode_args((input, key("r4-batch"))).unwrap(),
    )
    .unwrap();
    assert_eq!(created.batch_key, "batch-1");

    let cert_args = (
        organization_id.clone(),
        "batch-1".to_owned(),
        "cert-1".to_owned(),
        "Organic".to_owned(),
        "Kokonut".to_owned(),
        Some("CERT-1".to_owned()),
        "2026-12-01".to_owned(),
        Some("2027-12-01".to_owned()),
        Some("Kenya organic".to_owned()),
        vec!["field-1".to_owned(), "storage-2".to_owned()],
        Some("bounded certificate note".to_owned()),
        vec!["certificate-evidence".to_owned()],
        key("cert-r4-1"),
    );
    let certificate = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        member,
        "record_certificate",
        encode_args(cert_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(certificate.kind, TraceabilityEventType::Certificate);
    match &certificate.detail {
        TraceabilityDetail::Certificate(detail) => {
            assert_eq!(detail.certificate_key, "cert-1");
            assert_eq!(detail.name, "Organic");
            assert_eq!(detail.issuing_body, "Kokonut");
            assert_eq!(detail.certificate_number.as_deref(), Some("CERT-1"));
            assert_eq!(detail.issued_date, "2026-12-01");
            assert_eq!(detail.expiry_date.as_deref(), Some("2027-12-01"));
            assert_eq!(detail.scope.as_deref(), Some("Kenya organic"));
            assert_eq!(
                detail.scope_areas,
                vec!["field-1".to_owned(), "storage-2".to_owned()]
            );
            assert_eq!(detail.notes.as_deref(), Some("bounded certificate note"));
            assert_eq!(detail.created_by, member);
        }
        other => panic!("unexpected detail: {other:?}"),
    }
    let replay = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        member,
        "record_certificate",
        encode_args(cert_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(replay, certificate);
    let mut changed = cert_args.clone();
    changed.8 = Some("Changed scope".to_owned());
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            member,
            "record_certificate",
            encode_args(changed).unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            foreign,
            "record_certificate",
            encode_args((
                foreign_org.id.clone(),
                "batch-1".to_owned(),
                "cert-foreign".to_owned(),
                "Organic".to_owned(),
                "Kokonut".to_owned(),
                Some("CERT-F".to_owned()),
                "2026-12-01".to_owned(),
                None::<String>,
                Some("scope".to_owned()),
                vec!["area".to_owned()],
                None::<String>,
                vec!["certificate-evidence".to_owned()],
                key("cert-r4-foreign"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let record_invalid =
        |scope: Option<String>, scope_areas: Vec<String>, notes: Option<String>, idem: &str| {
            update::<ApiResult<TraceabilityEvent>>(
                &pic,
                canister,
                member,
                "record_certificate",
                encode_args((
                    organization_id.clone(),
                    "batch-1".to_owned(),
                    "cert-invalid".to_owned(),
                    "Organic".to_owned(),
                    "Kokonut".to_owned(),
                    Some("CERT-I".to_owned()),
                    "2026-12-01".to_owned(),
                    None::<String>,
                    scope,
                    scope_areas,
                    notes,
                    vec!["certificate-evidence".to_owned()],
                    key(idem),
                ))
                .unwrap(),
            )
        };
    assert!(matches!(
        record_invalid(Some("x".repeat(101)), Vec::new(), None, "bad-scope").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(matches!(
        record_invalid(None, vec!["a".to_owned(); 33], None, "too-many-scope-areas").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(matches!(
        record_invalid(None, vec![" ".to_owned()], None, "blank-scope-area").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(matches!(
        record_invalid(None, vec!["a".repeat(121)], None, "long-scope-area").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(matches!(
        record_invalid(None, Vec::new(), Some(" ".to_owned()), "blank-notes").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(matches!(
        record_invalid(None, Vec::new(), Some("x".repeat(4097)), "long-notes").unwrap_err(),
        CoreError::InvalidInput(_)
    ));

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"trace-r4-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            member,
            "record_certificate",
            encode_args(cert_args).unwrap(),
        )
        .unwrap(),
        certificate
    );
    let events = query::<ApiResult<TraceabilityEventPage>>(
        &pic,
        canister,
        owner,
        "list_traceability_events",
        encode_args((
            organization_id,
            Some("batch-1".to_owned()),
            None::<String>,
            Some(100u16),
        ))
        .unwrap(),
    )
    .unwrap()
    .entries;
    assert!(events.iter().any(|event| {
        matches!(
            &event.detail,
            TraceabilityDetail::Certificate(detail)
                if detail.scope.as_deref() == Some("Kenya organic")
                    && detail.scope_areas == vec!["field-1".to_owned(), "storage-2".to_owned()]
                    && detail.notes.as_deref() == Some("bounded certificate note")
        )
    }));
}

#[test]
fn traceability_r5_provenance_location_name_validate_replay_isolation_and_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"trace-r5-owner");
    let foreign = user(b"trace-r5-foreign");
    let organization = org(&pic, canister, owner, "Kokonut Adelphi", "r5-org");
    let organization_id = organization.id.clone();
    let foreign_org = org(&pic, canister, foreign, "Foreign", "r5-foreign-org");
    let location = location(&pic, canister, owner, &organization_id);
    for batch_key in ["batch-1", "batch-2"] {
        let input = batch_input(&organization_id, &location.id, batch_key);
        let created = update::<ApiResult<Batch>>(
            &pic,
            canister,
            owner,
            "create_batch",
            encode_args((input, key(&format!("r5-{batch_key}")))).unwrap(),
        )
        .unwrap();
        assert_eq!(created.batch_key, batch_key);
    }
    let prov_args = (
        organization_id.clone(),
        "batch-1".to_owned(),
        "prov-1".to_owned(),
        "batch-2".to_owned(),
        "derived_from".to_owned(),
        Some("linked provenance description".to_owned()),
        Some("Kokonut Adelphi Farm".to_owned()),
        vec!["prov-evidence".to_owned()],
        key("prov-r5-1"),
    );
    let event = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "add_provenance_link",
        encode_args(prov_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(event.kind, TraceabilityEventType::Provenance);
    assert_eq!(event.actor, owner);
    assert!(event.occurred_at_ns > 0);
    match &event.detail {
        TraceabilityDetail::Provenance(detail) => {
            assert_eq!(detail.provenance_key, "prov-1");
            assert_eq!(detail.linked_batch_key, "batch-2");
            assert_eq!(detail.relationship, "derived_from");
            assert_eq!(
                detail.reason.as_deref(),
                Some("linked provenance description")
            );
            assert_eq!(
                detail.location_name.as_deref(),
                Some("Kokonut Adelphi Farm")
            );
            assert_eq!(detail.evidence_refs, vec!["prov-evidence".to_owned()]);
        }
        other => panic!("unexpected detail: {other:?}"),
    }
    let replay = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "add_provenance_link",
        encode_args(prov_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(replay, event);
    let mut changed = prov_args.clone();
    changed.6 = Some("Other Farm".to_owned());
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "add_provenance_link",
            encode_args(changed).unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            foreign,
            "add_provenance_link",
            encode_args((
                foreign_org.id.clone(),
                "batch-1".to_owned(),
                "prov-foreign".to_owned(),
                "batch-2".to_owned(),
                "split".to_owned(),
                None::<String>,
                Some("Foreign Farm".to_owned()),
                Vec::<String>::new(),
                key("prov-r5-foreign"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    for (location_name, idem) in [
        (Some(" ".to_owned()), "prov-blank-location"),
        (Some("x".repeat(251)), "prov-long-location"),
    ] {
        assert!(matches!(
            update::<ApiResult<TraceabilityEvent>>(
                &pic,
                canister,
                owner,
                "add_provenance_link",
                encode_args((
                    organization_id.clone(),
                    "batch-1".to_owned(),
                    "prov-invalid".to_owned(),
                    "batch-2".to_owned(),
                    "split".to_owned(),
                    None::<String>,
                    location_name,
                    Vec::<String>::new(),
                    key(idem),
                ))
                .unwrap(),
            )
            .unwrap_err(),
            CoreError::InvalidInput(_)
        ));
    }

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"trace-r5-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "add_provenance_link",
            encode_args(prov_args).unwrap(),
        )
        .unwrap(),
        event
    );
    let events = query::<ApiResult<TraceabilityEventPage>>(
        &pic,
        canister,
        owner,
        "list_traceability_events",
        encode_args((
            organization_id,
            Some("batch-1".to_owned()),
            None::<String>,
            Some(100u16),
        ))
        .unwrap(),
    )
    .unwrap()
    .entries;
    assert!(events.iter().any(|event| {
        matches!(
            &event.detail,
            TraceabilityDetail::Provenance(detail)
                if detail.location_name.as_deref() == Some("Kokonut Adelphi Farm")
                    && detail.relationship == "derived_from"
                    && detail.reason.as_deref() == Some("linked provenance description")
        )
    }));
}

#[test]
fn traceability_r1b_r2b_fields_validate_replay_isolation_and_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"trace-r1b-r2b-owner");
    let member = user(b"trace-r1b-r2b-member");
    let foreign = user(b"trace-r1b-r2b-foreign");
    let organization = org(&pic, canister, owner, "Kokonut Adelphi", "r1b-r2b-org");
    let organization_id = organization.id.clone();
    let foreign_org = org(&pic, canister, foreign, "Foreign", "r1b-r2b-foreign-org");
    let location = location(&pic, canister, owner, &organization_id);
    update::<ApiResult<Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization_id.clone(),
            member,
            MembershipRole::Member,
            key("r1b-r2b-member"),
        ))
        .unwrap(),
    )
    .unwrap();

    let point = GeoPoint::from_scaled(1_234_567, -7_654_321);
    let mut input = batch_input(&organization_id, &location.id, "batch-r1b");
    input.origin_point = Some(point);
    input.origin_farm_name = Some("Kokonut Adelphi".into());
    input.source_system = Some("legacy-produce".into());
    input.source_id = Some("batch-legacy-1".into());
    let create_idem = key("r1b-batch-create");
    let created = update::<ApiResult<Batch>>(
        &pic,
        canister,
        owner,
        "create_batch",
        encode_args((input.clone(), create_idem.clone())).unwrap(),
    )
    .unwrap();
    assert_eq!(created.origin_point, Some(point));
    assert_eq!(created.origin_farm_name.as_deref(), Some("Kokonut Adelphi"));
    assert_eq!(created.source_system.as_deref(), Some("legacy-produce"));
    assert_eq!(created.source_id.as_deref(), Some("batch-legacy-1"));
    assert_eq!(
        created.source_record.as_deref(),
        Some("legacy-produce-batch")
    );
    assert_eq!(created.source_version, Some(1));
    assert_eq!(created.updated_by, Some(owner));
    assert_eq!(
        update::<ApiResult<Batch>>(
            &pic,
            canister,
            owner,
            "create_batch",
            encode_args((input.clone(), create_idem.clone())).unwrap(),
        )
        .unwrap(),
        created
    );
    let mut variants = Vec::new();
    let mut variant = input.clone();
    variant.origin_point = Some(GeoPoint::from_scaled(1, 2));
    variants.push(variant);
    let mut variant = input.clone();
    variant.origin_farm_name = Some("Other Farm".into());
    variants.push(variant);
    let mut variant = input.clone();
    variant.source_system = Some("other-system".into());
    variants.push(variant);
    let mut variant = input.clone();
    variant.source_id = Some("batch-legacy-2".into());
    variants.push(variant);
    for variant in variants {
        assert_eq!(
            update::<ApiResult<Batch>>(
                &pic,
                canister,
                owner,
                "create_batch",
                encode_args((variant, create_idem.clone())).unwrap(),
            )
            .unwrap_err(),
            CoreError::IdempotencyConflict
        );
    }
    for (batch_key, origin_farm_name, source_system, source_id, idem) in [
        (
            "bad-origin-farm-blank",
            Some(" ".to_owned()),
            None,
            None,
            "bad-origin-farm-blank",
        ),
        (
            "bad-origin-farm-long",
            Some("x".repeat(251)),
            None,
            None,
            "bad-origin-farm-long",
        ),
        (
            "bad-source-system-blank",
            None,
            Some(" ".to_owned()),
            None,
            "bad-source-system-blank",
        ),
        (
            "bad-source-system-long",
            None,
            Some("x".repeat(101)),
            None,
            "bad-source-system-long",
        ),
        (
            "bad-source-id-blank",
            None,
            None,
            Some(" ".to_owned()),
            "bad-source-id-blank",
        ),
        (
            "bad-source-id-long",
            None,
            None,
            Some("x".repeat(256)),
            "bad-source-id-long",
        ),
    ] {
        let mut bad = batch_input(&organization_id, &location.id, batch_key);
        bad.origin_farm_name = origin_farm_name;
        bad.source_system = source_system;
        bad.source_id = source_id;
        assert!(matches!(
            update::<ApiResult<Batch>>(
                &pic,
                canister,
                owner,
                "create_batch",
                encode_args((bad, key(idem))).unwrap(),
            )
            .unwrap_err(),
            CoreError::InvalidInput(_)
        ));
    }
    let mut minimal = batch_input(&organization_id, &location.id, "batch-r1b-minimal");
    minimal.origin_point = None;
    minimal.origin_farm_name = None;
    minimal.source_system = None;
    minimal.source_id = None;
    let minimal_batch = update::<ApiResult<Batch>>(
        &pic,
        canister,
        owner,
        "create_batch",
        encode_args((minimal, key("r1b-minimal"))).unwrap(),
    )
    .unwrap();
    assert_eq!(minimal_batch.origin_point, None);
    assert_eq!(minimal_batch.origin_farm_name, None);
    assert_eq!(minimal_batch.source_system, None);
    assert_eq!(minimal_batch.source_id, None);
    assert_eq!(minimal_batch.updated_by, Some(owner));
    update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transition_batch_status",
        encode_args((
            organization_id.clone(),
            "batch-r1b-minimal".to_owned(),
            BatchStatus::InTransit,
            "dispatch".to_owned(),
            vec!["status-evidence".to_owned()],
            key("r1b-minimal-status"),
        ))
        .unwrap(),
    )
    .unwrap();
    let transitioned = query::<ApiResult<Batch>>(
        &pic,
        canister,
        owner,
        "get_batch",
        encode_args((organization_id.clone(), "batch-r1b-minimal".to_owned())).unwrap(),
    )
    .unwrap();
    assert_eq!(transitioned.status, BatchStatus::InTransit);
    assert_eq!(transitioned.updated_by, Some(owner));

    let details = CustodyDetailsInput {
        received_at_ns: Some(1_700_000_000_000_000_000),
        temperature_at_transfer_c_scaled: Some(425),
        gps_point: Some(point),
        from_actor_name: Some("Owner Actor".into()),
        from_actor_type: Some("farmer".into()),
        to_actor_name: Some("Member Actor".into()),
        to_actor_type: Some("handler".into()),
        sequence_num: Some(3),
        source_system: Some("legacy-custody".into()),
        source_id: Some("custody-legacy-1".into()),
    };
    let custody_idem = key("r2b-custody");
    let custody_args = (
        organization_id.clone(),
        "batch-r1b".to_owned(),
        member,
        "storage".to_owned(),
        30u64,
        "custody transfer".to_owned(),
        Some("refrigerated truck".to_owned()),
        Some("TRK-9".to_owned()),
        Some("custody notes".to_owned()),
        vec!["custody-evidence".to_owned()],
        custody_idem.clone(),
        Some(details.clone()),
    );
    let custody = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transfer_custody",
        encode_args(custody_args.clone()).unwrap(),
    )
    .unwrap();
    match &custody.detail {
        TraceabilityDetail::Custody(detail) => {
            assert_eq!(detail.received_at_ns, Some(1_700_000_000_000_000_000));
            assert_eq!(detail.temperature_at_transfer_c_scaled, Some(425));
            assert_eq!(detail.gps_point, Some(point));
            assert_eq!(detail.from_actor_name.as_deref(), Some("Owner Actor"));
            assert_eq!(detail.from_actor_type.as_deref(), Some("farmer"));
            assert_eq!(detail.to_actor_name.as_deref(), Some("Member Actor"));
            assert_eq!(detail.to_actor_type.as_deref(), Some("handler"));
            assert_eq!(detail.sequence_num, Some(3));
            assert_eq!(detail.source_system.as_deref(), Some("legacy-custody"));
            assert_eq!(detail.source_id.as_deref(), Some("custody-legacy-1"));
        }
        other => panic!("unexpected detail: {other:?}"),
    }
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transfer_custody",
            encode_args(custody_args.clone()).unwrap(),
        )
        .unwrap(),
        custody
    );
    let mut custody_variants = Vec::new();
    let mut variant = custody_args.clone();
    variant.11.as_mut().unwrap().received_at_ns = Some(1);
    custody_variants.push(variant);
    let mut variant = custody_args.clone();
    variant
        .11
        .as_mut()
        .unwrap()
        .temperature_at_transfer_c_scaled = Some(426);
    custody_variants.push(variant);
    let mut variant = custody_args.clone();
    variant.11.as_mut().unwrap().gps_point = Some(GeoPoint::from_scaled(1, 2));
    custody_variants.push(variant);
    let mut variant = custody_args.clone();
    variant.11.as_mut().unwrap().from_actor_name = Some("Other Actor".into());
    custody_variants.push(variant);
    let mut variant = custody_args.clone();
    variant.11.as_mut().unwrap().from_actor_type = Some("other".into());
    custody_variants.push(variant);
    let mut variant = custody_args.clone();
    variant.11.as_mut().unwrap().to_actor_name = Some("Other Actor".into());
    custody_variants.push(variant);
    let mut variant = custody_args.clone();
    variant.11.as_mut().unwrap().to_actor_type = Some("other".into());
    custody_variants.push(variant);
    let mut variant = custody_args.clone();
    variant.11.as_mut().unwrap().sequence_num = Some(4);
    custody_variants.push(variant);
    let mut variant = custody_args.clone();
    variant.11.as_mut().unwrap().source_system = Some("other-system".into());
    custody_variants.push(variant);
    let mut variant = custody_args.clone();
    variant.11.as_mut().unwrap().source_id = Some("custody-legacy-2".into());
    custody_variants.push(variant);
    for variant in custody_variants {
        assert_eq!(
            update::<ApiResult<TraceabilityEvent>>(
                &pic,
                canister,
                owner,
                "transfer_custody",
                encode_args(variant).unwrap(),
            )
            .unwrap_err(),
            CoreError::IdempotencyConflict
        );
    }
    let custody_with_details = |details: Option<CustodyDetailsInput>, idem: &str| {
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transfer_custody",
            encode_args((
                organization_id.clone(),
                "batch-r1b".to_owned(),
                member,
                "storage".to_owned(),
                1u64,
                "custody bounds".to_owned(),
                None::<String>,
                None::<String>,
                None::<String>,
                Vec::<String>::new(),
                key(idem),
                details,
            ))
            .unwrap(),
        )
    };
    let invalid_details = [
        (
            CustodyDetailsInput {
                temperature_at_transfer_c_scaled: Some(100_000),
                ..CustodyDetailsInput::default()
            },
            "bad-temperature",
        ),
        (
            CustodyDetailsInput {
                from_actor_name: Some(" ".into()),
                ..CustodyDetailsInput::default()
            },
            "bad-from-name-blank",
        ),
        (
            CustodyDetailsInput {
                from_actor_name: Some("x".repeat(251)),
                ..CustodyDetailsInput::default()
            },
            "bad-from-name-long",
        ),
        (
            CustodyDetailsInput {
                from_actor_type: Some("x".repeat(101)),
                ..CustodyDetailsInput::default()
            },
            "bad-from-type-long",
        ),
        (
            CustodyDetailsInput {
                to_actor_name: Some("x".repeat(251)),
                ..CustodyDetailsInput::default()
            },
            "bad-to-name-long",
        ),
        (
            CustodyDetailsInput {
                to_actor_type: Some("x".repeat(101)),
                ..CustodyDetailsInput::default()
            },
            "bad-to-type-long",
        ),
        (
            CustodyDetailsInput {
                source_system: Some(" ".into()),
                ..CustodyDetailsInput::default()
            },
            "bad-source-system-blank",
        ),
        (
            CustodyDetailsInput {
                source_system: Some("x".repeat(101)),
                ..CustodyDetailsInput::default()
            },
            "bad-source-system-long",
        ),
        (
            CustodyDetailsInput {
                source_id: Some("x".repeat(256)),
                ..CustodyDetailsInput::default()
            },
            "bad-source-id-long",
        ),
    ];
    for (details, idem) in invalid_details {
        assert!(matches!(
            custody_with_details(Some(details), idem).unwrap_err(),
            CoreError::InvalidInput(_)
        ));
    }
    let zero_details = CustodyDetailsInput {
        received_at_ns: Some(0),
        temperature_at_transfer_c_scaled: Some(0),
        gps_point: Some(GeoPoint::from_scaled(0, 0)),
        from_actor_name: Some("Zero Actor".into()),
        from_actor_type: Some("farmer".into()),
        to_actor_name: Some("Zero Receiver".into()),
        to_actor_type: Some("handler".into()),
        sequence_num: Some(0),
        source_system: Some("legacy-custody".into()),
        source_id: Some("custody-zero".into()),
    };
    let zero_event = custody_with_details(Some(zero_details), "zero-details").unwrap();
    match &zero_event.detail {
        TraceabilityDetail::Custody(detail) => {
            assert_eq!(detail.received_at_ns, Some(0));
            assert_eq!(detail.temperature_at_transfer_c_scaled, Some(0));
            assert_eq!(detail.gps_point, Some(GeoPoint::from_scaled(0, 0)));
            assert_eq!(detail.sequence_num, Some(0));
        }
        other => panic!("unexpected detail: {other:?}"),
    }
    assert_eq!(
        custody_with_details(
            Some(CustodyDetailsInput {
                received_at_ns: Some(0),
                temperature_at_transfer_c_scaled: Some(0),
                gps_point: Some(GeoPoint::from_scaled(0, 0)),
                from_actor_name: Some("Zero Actor".into()),
                from_actor_type: Some("farmer".into()),
                to_actor_name: Some("Zero Receiver".into()),
                to_actor_type: Some("handler".into()),
                sequence_num: Some(0),
                source_system: Some("legacy-custody".into()),
                source_id: Some("custody-zero".into()),
            }),
            "zero-details",
        )
        .unwrap(),
        zero_event
    );
    assert_eq!(
        update::<ApiResult<Batch>>(
            &pic,
            canister,
            foreign,
            "create_batch",
            encode_args((
                {
                    let mut foreign_input =
                        batch_input(&foreign_org.id, "missing-location", "foreign-batch");
                    foreign_input.origin_point = Some(point);
                    foreign_input.origin_farm_name = Some("Foreign Farm".into());
                    foreign_input.source_system = Some("foreign".into());
                    foreign_input.source_id = Some("foreign-1".into());
                    foreign_input
                },
                key("r1b-foreign"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"trace-r1b-r2b-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        query::<ApiResult<Batch>>(
            &pic,
            canister,
            owner,
            "get_batch",
            encode_args((organization_id.clone(), "batch-r1b".to_owned())).unwrap(),
        )
        .unwrap(),
        created
    );
    assert_eq!(
        update::<ApiResult<Batch>>(
            &pic,
            canister,
            owner,
            "create_batch",
            encode_args((input, create_idem)).unwrap(),
        )
        .unwrap(),
        created
    );
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transfer_custody",
            encode_args(custody_args).unwrap(),
        )
        .unwrap(),
        custody
    );
    let events = query::<ApiResult<TraceabilityEventPage>>(
        &pic,
        canister,
        owner,
        "list_traceability_events",
        encode_args((
            organization_id,
            Some("batch-r1b".to_owned()),
            None::<String>,
            Some(100u16),
        ))
        .unwrap(),
    )
    .unwrap()
    .entries;
    assert!(events.iter().any(|event| {
        matches!(
            &event.detail,
            TraceabilityDetail::Custody(detail)
                if detail.received_at_ns == Some(1_700_000_000_000_000_000)
                    && detail.temperature_at_transfer_c_scaled == Some(425)
                    && detail.gps_point == Some(point)
                    && detail.from_actor_name.as_deref() == Some("Owner Actor")
                    && detail.from_actor_type.as_deref() == Some("farmer")
                    && detail.to_actor_name.as_deref() == Some("Member Actor")
                    && detail.to_actor_type.as_deref() == Some("handler")
                    && detail.sequence_num == Some(3)
                    && detail.source_system.as_deref() == Some("legacy-custody")
                    && detail.source_id.as_deref() == Some("custody-legacy-1")
        )
    }));
}

#[test]
fn traceability_r6b_status_lifecycles_validate_transitions_replay_isolation_and_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"trace-r6b-owner");
    let member = user(b"trace-r6b-member");
    let foreign = user(b"trace-r6b-foreign");
    let organization = org(&pic, canister, owner, "Kokonut Adelphi", "r6b-org");
    let organization_id = organization.id.clone();
    let foreign_org = org(&pic, canister, foreign, "Foreign", "r6b-foreign-org");
    let location = location(&pic, canister, owner, &organization_id);
    update::<ApiResult<Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization_id.clone(),
            member,
            MembershipRole::Member,
            key("r6b-member"),
        ))
        .unwrap(),
    )
    .unwrap();
    for (batch_key, idem) in [("batch-1", "r6b-batch-1"), ("batch-2", "r6b-batch-2")] {
        update::<ApiResult<Batch>>(
            &pic,
            canister,
            owner,
            "create_batch",
            encode_args((
                batch_input(&organization_id, &location.id, batch_key),
                key(idem),
            ))
            .unwrap(),
        )
        .unwrap();
    }

    let custody_create_idem = key("r6b-custody-create");
    let custody = update::<ApiResult<TraceabilityEvent>>(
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
            "custody".to_owned(),
            None::<String>,
            None::<String>,
            None::<String>,
            vec!["custody-evidence".to_owned()],
            custody_create_idem.clone(),
            None::<CustodyDetailsInput>,
        ))
        .unwrap(),
    )
    .unwrap();
    let custody_key = match &custody.detail {
        TraceabilityDetail::Custody(detail) => {
            assert_eq!(detail.status, CustodyStatus::Pending);
            detail.custody_key.clone()
        }
        other => panic!("unexpected detail: {other:?}"),
    };
    let quality_create_idem = key("r6b-quality-create");
    let quality = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "record_quality",
        encode_args((
            organization_id.clone(),
            "batch-1".to_owned(),
            "harvest".to_owned(),
            true,
            Some("A".to_owned()),
            Some("checked".to_owned()),
            None::<QualityMeasurementsInput>,
            vec!["quality-evidence".to_owned()],
            quality_create_idem.clone(),
        ))
        .unwrap(),
    )
    .unwrap();
    let quality_key = match &quality.detail {
        TraceabilityDetail::Quality(detail) => {
            assert_eq!(detail.status, QualityStatus::Recorded);
            detail.quality_key.clone()
        }
        other => panic!("unexpected detail: {other:?}"),
    };
    let certificate_create_idem = key("r6b-certificate-create");
    let certificate = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "record_certificate",
        encode_args((
            organization_id.clone(),
            "batch-1".to_owned(),
            "certificate-r6b".to_owned(),
            "Organic".to_owned(),
            "Kokonut".to_owned(),
            Some("CERT-R6B".to_owned()),
            "2026-12-01".to_owned(),
            Some("2027-12-01".to_owned()),
            None::<String>,
            Vec::<String>::new(),
            None::<String>,
            vec!["certificate-evidence".to_owned()],
            certificate_create_idem.clone(),
        ))
        .unwrap(),
    )
    .unwrap();
    let certificate_key = match &certificate.detail {
        TraceabilityDetail::Certificate(detail) => {
            assert_eq!(detail.status, CertificateStatus::Pending);
            detail.certificate_key.clone()
        }
        other => panic!("unexpected detail: {other:?}"),
    };
    let provenance_create_idem = key("r6b-provenance-create");
    let provenance = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "add_provenance_link",
        encode_args((
            organization_id.clone(),
            "batch-1".to_owned(),
            "provenance-r6b".to_owned(),
            "batch-2".to_owned(),
            "derived_from".to_owned(),
            Some("linked".to_owned()),
            None::<String>,
            vec!["provenance-evidence".to_owned()],
            provenance_create_idem.clone(),
        ))
        .unwrap(),
    )
    .unwrap();
    let provenance_key = match &provenance.detail {
        TraceabilityDetail::Provenance(detail) => {
            assert_eq!(detail.status, ProvenanceStatus::Recorded);
            detail.provenance_key.clone()
        }
        other => panic!("unexpected detail: {other:?}"),
    };

    // Custody: Pending -> InTransit -> Received; Received is terminal.
    let custody_t1_idem = key("r6b-custody-t1");
    let custody_t1_args = (
        organization_id.clone(),
        "batch-1".to_owned(),
        custody_key.clone(),
        CustodyStatus::InTransit,
        "dispatch".to_owned(),
        vec!["custody-status-evidence".to_owned()],
        custody_t1_idem.clone(),
    );
    let custody_t1 = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transition_custody_status",
        encode_args(custody_t1_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(custody_t1.kind, TraceabilityEventType::CustodyStatus);
    assert_eq!(custody_t1.actor, owner);
    assert_eq!(custody_t1.reason.as_deref(), Some("dispatch"));
    assert_eq!(custody_t1.evidence_refs, vec!["custody-status-evidence"]);
    match &custody_t1.detail {
        TraceabilityDetail::CustodyStatus(detail) => {
            assert_eq!(detail.custody_key, custody_key);
            assert_eq!(detail.from, CustodyStatus::Pending);
            assert_eq!(detail.to, CustodyStatus::InTransit);
        }
        other => panic!("unexpected detail: {other:?}"),
    }
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_custody_status",
            encode_args(custody_t1_args.clone()).unwrap(),
        )
        .unwrap(),
        custody_t1
    );
    let mut changed = custody_t1_args.clone();
    changed.3 = CustodyStatus::Cancelled;
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_custody_status",
            encode_args(changed).unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    let mut changed = custody_t1_args.clone();
    changed.4 = "changed".to_owned();
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_custody_status",
            encode_args(changed).unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_custody_status",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                custody_key.clone(),
                CustodyStatus::Received,
                "received".to_owned(),
                vec!["custody-received-evidence".to_owned()],
                key("r6b-custody-t2"),
            ))
            .unwrap(),
        )
        .unwrap()
        .kind,
        TraceabilityEventType::CustodyStatus
    );
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_custody_status",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                custody_key.clone(),
                CustodyStatus::InTransit,
                "reopen".to_owned(),
                Vec::<String>::new(),
                key("r6b-custody-terminal"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "custody status transition from received to in_transit is not allowed".to_owned()
        )
    );
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            member,
            "transition_custody_status",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                custody_key.clone(),
                CustodyStatus::Cancelled,
                "member".to_owned(),
                Vec::<String>::new(),
                key("r6b-custody-member"),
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
            "transition_custody_status",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                "missing-custody".to_owned(),
                CustodyStatus::InTransit,
                "missing".to_owned(),
                Vec::<String>::new(),
                key("r6b-custody-missing"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert!(matches!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_custody_status",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                custody_key.clone(),
                CustodyStatus::Cancelled,
                " ".to_owned(),
                Vec::<String>::new(),
                key("r6b-custody-blank-reason"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));

    // Quality: Recorded -> Reviewed -> Escalated -> Closed; Closed is terminal.
    let quality_t1 = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transition_quality_status",
        encode_args((
            organization_id.clone(),
            "batch-1".to_owned(),
            quality_key.clone(),
            QualityStatus::Reviewed,
            "review".to_owned(),
            vec!["quality-status-evidence".to_owned()],
            key("r6b-quality-t1"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(quality_t1.kind, TraceabilityEventType::QualityStatus);
    match &quality_t1.detail {
        TraceabilityDetail::QualityStatus(detail) => {
            assert_eq!(detail.quality_key, quality_key);
            assert_eq!(detail.from, QualityStatus::Recorded);
            assert_eq!(detail.to, QualityStatus::Reviewed);
        }
        other => panic!("unexpected detail: {other:?}"),
    }
    update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transition_quality_status",
        encode_args((
            organization_id.clone(),
            "batch-1".to_owned(),
            quality_key.clone(),
            QualityStatus::Escalated,
            "escalate".to_owned(),
            Vec::<String>::new(),
            key("r6b-quality-t2"),
        ))
        .unwrap(),
    )
    .unwrap();
    update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transition_quality_status",
        encode_args((
            organization_id.clone(),
            "batch-1".to_owned(),
            quality_key.clone(),
            QualityStatus::Closed,
            "close".to_owned(),
            Vec::<String>::new(),
            key("r6b-quality-t3"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_quality_status",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                quality_key.clone(),
                QualityStatus::Reviewed,
                "reopen".to_owned(),
                Vec::<String>::new(),
                key("r6b-quality-terminal"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "quality status transition from closed to reviewed is not allowed".to_owned()
        )
    );

    // Certificate: Pending -> Verified -> Suspended -> Verified -> Expired; Expired is terminal.
    let certificate_t1 = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transition_certificate_status",
        encode_args((
            organization_id.clone(),
            "batch-1".to_owned(),
            certificate_key.clone(),
            CertificateStatus::Verified,
            "verify".to_owned(),
            vec!["certificate-status-evidence".to_owned()],
            key("r6b-certificate-t1"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        certificate_t1.kind,
        TraceabilityEventType::CertificateStatus
    );
    match &certificate_t1.detail {
        TraceabilityDetail::CertificateStatus(detail) => {
            assert_eq!(detail.certificate_key, certificate_key);
            assert_eq!(detail.from, CertificateStatus::Pending);
            assert_eq!(detail.to, CertificateStatus::Verified);
        }
        other => panic!("unexpected detail: {other:?}"),
    }
    for (to, reason, idem) in [
        (
            CertificateStatus::Suspended,
            "suspend",
            "r6b-certificate-t2",
        ),
        (
            CertificateStatus::Verified,
            "reinstate",
            "r6b-certificate-t3",
        ),
        (CertificateStatus::Expired, "expire", "r6b-certificate-t4"),
    ] {
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_certificate_status",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                certificate_key.clone(),
                to,
                reason.to_owned(),
                Vec::<String>::new(),
                key(idem),
            ))
            .unwrap(),
        )
        .unwrap();
    }
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_certificate_status",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                certificate_key.clone(),
                CertificateStatus::Revoked,
                "revoke-expired".to_owned(),
                Vec::<String>::new(),
                key("r6b-certificate-terminal"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "certificate status transition from expired to revoked is not allowed".to_owned()
        )
    );

    // Provenance: Recorded -> Verified -> Disputed -> (after upgrade) Verified.
    let provenance_t1 = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transition_provenance_status",
        encode_args((
            organization_id.clone(),
            "batch-1".to_owned(),
            provenance_key.clone(),
            ProvenanceStatus::Verified,
            "verify".to_owned(),
            vec!["provenance-status-evidence".to_owned()],
            key("r6b-provenance-t1"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(provenance_t1.kind, TraceabilityEventType::ProvenanceStatus);
    match &provenance_t1.detail {
        TraceabilityDetail::ProvenanceStatus(detail) => {
            assert_eq!(detail.provenance_key, provenance_key);
            assert_eq!(detail.from, ProvenanceStatus::Recorded);
            assert_eq!(detail.to, ProvenanceStatus::Verified);
        }
        other => panic!("unexpected detail: {other:?}"),
    }
    let provenance_t2_args = (
        organization_id.clone(),
        "batch-1".to_owned(),
        provenance_key.clone(),
        ProvenanceStatus::Disputed,
        "dispute".to_owned(),
        vec!["provenance-dispute-evidence".to_owned()],
        key("r6b-provenance-t2"),
    );
    let provenance_t2 = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transition_provenance_status",
        encode_args(provenance_t2_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_provenance_status",
            encode_args(provenance_t2_args.clone()).unwrap(),
        )
        .unwrap(),
        provenance_t2
    );
    let mut changed = provenance_t2_args.clone();
    changed.3 = ProvenanceStatus::Verified;
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_provenance_status",
            encode_args(changed).unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            foreign,
            "transition_provenance_status",
            encode_args((
                foreign_org.id.clone(),
                "batch-1".to_owned(),
                provenance_key.clone(),
                ProvenanceStatus::Verified,
                "foreign".to_owned(),
                Vec::<String>::new(),
                key("r6b-provenance-foreign"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    // A colon-extended batch key must not make pre-upgrade scan match another
    // batch's record with the same key.
    update::<ApiResult<Batch>>(
        &pic,
        canister,
        owner,
        "create_batch",
        encode_args((
            batch_input(&organization_id, &location.id, "batch-1:colon"),
            key("r6b-batch-colon"),
        ))
        .unwrap(),
    )
    .unwrap();
    update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "record_certificate",
        encode_args((
            organization_id.clone(),
            "batch-1:colon".to_owned(),
            "cert-prefix".to_owned(),
            "Organic".to_owned(),
            "Kokonut".to_owned(),
            Some("CERT-PREFIX".to_owned()),
            "2026-12-01".to_owned(),
            None::<String>,
            None::<String>,
            Vec::<String>::new(),
            None::<String>,
            Vec::<String>::new(),
            key("r6b-cert-prefix"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_certificate_status",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                "cert-prefix".to_owned(),
                CertificateStatus::Verified,
                "wrong-batch".to_owned(),
                Vec::<String>::new(),
                key("r6b-cert-prefix-wrong-batch"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    // Upgrade persists append-only events, detail status fields and lifecycle state.
    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"trace-r6b-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "transition_provenance_status",
            encode_args(provenance_t2_args).unwrap(),
        )
        .unwrap(),
        provenance_t2
    );
    let provenance_t3 = update::<ApiResult<TraceabilityEvent>>(
        &pic,
        canister,
        owner,
        "transition_provenance_status",
        encode_args((
            organization_id.clone(),
            "batch-1".to_owned(),
            provenance_key.clone(),
            ProvenanceStatus::Verified,
            "reverify".to_owned(),
            Vec::<String>::new(),
            key("r6b-provenance-t3"),
        ))
        .unwrap(),
    )
    .unwrap();
    match &provenance_t3.detail {
        TraceabilityDetail::ProvenanceStatus(detail) => {
            assert_eq!(detail.from, ProvenanceStatus::Disputed);
            assert_eq!(detail.to, ProvenanceStatus::Verified);
        }
        other => panic!("unexpected detail: {other:?}"),
    }
    // Original create replays still match after status transitions and upgrade.
    assert_eq!(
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
                "custody".to_owned(),
                None::<String>,
                None::<String>,
                None::<String>,
                vec!["custody-evidence".to_owned()],
                custody_create_idem,
                None::<CustodyDetailsInput>,
            ))
            .unwrap(),
        )
        .unwrap(),
        custody
    );
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "record_quality",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                "harvest".to_owned(),
                true,
                Some("A".to_owned()),
                Some("checked".to_owned()),
                None::<QualityMeasurementsInput>,
                vec!["quality-evidence".to_owned()],
                quality_create_idem,
            ))
            .unwrap(),
        )
        .unwrap(),
        quality
    );
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "record_certificate",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                "certificate-r6b".to_owned(),
                "Organic".to_owned(),
                "Kokonut".to_owned(),
                Some("CERT-R6B".to_owned()),
                "2026-12-01".to_owned(),
                Some("2027-12-01".to_owned()),
                None::<String>,
                Vec::<String>::new(),
                None::<String>,
                vec!["certificate-evidence".to_owned()],
                certificate_create_idem,
            ))
            .unwrap(),
        )
        .unwrap(),
        certificate
    );
    assert_eq!(
        update::<ApiResult<TraceabilityEvent>>(
            &pic,
            canister,
            owner,
            "add_provenance_link",
            encode_args((
                organization_id.clone(),
                "batch-1".to_owned(),
                "provenance-r6b".to_owned(),
                "batch-2".to_owned(),
                "derived_from".to_owned(),
                Some("linked".to_owned()),
                None::<String>,
                vec!["provenance-evidence".to_owned()],
                provenance_create_idem,
            ))
            .unwrap(),
        )
        .unwrap(),
        provenance
    );
    let mut events = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let page = query::<ApiResult<TraceabilityEventPage>>(
            &pic,
            canister,
            owner,
            "list_traceability_events",
            encode_args((
                organization_id.clone(),
                Some("batch-1".to_owned()),
                after.clone(),
                Some(5u16),
            ))
            .unwrap(),
        )
        .unwrap();
        let next = page.next_after_event_key.clone();
        events.extend(page.entries);
        match next {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    let status_events = events
        .iter()
        .filter(|event| {
            matches!(
                event.kind,
                TraceabilityEventType::CustodyStatus
                    | TraceabilityEventType::QualityStatus
                    | TraceabilityEventType::CertificateStatus
                    | TraceabilityEventType::ProvenanceStatus
            )
        })
        .count();
    assert_eq!(status_events, 12);
}
