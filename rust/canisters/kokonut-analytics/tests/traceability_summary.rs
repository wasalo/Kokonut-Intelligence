//! PocketIC coverage for the bounded Traceability batch/certificate summary
//! reporting slice: canonical digests, status/date filtering, strict stored
//! date validation, certificate lifecycle status, Private-only visibility,
//! replay/metadata gates, audit and upgrade persistence.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_analytics::{
    ExportFormat, ExportManifest, Projection, ProjectionKind, ProjectionStatus,
    ProjectionVisibility, PublicProjection, ReportSnapshot,
};
use kokonut_analytics_canister::{
    AnalyticsAuditPage, AnalyticsCanisterError, ExportManifestInput, ProjectionInput,
    SnapshotInput, TraceabilitySummaryInput,
};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    Batch, BatchInput, BatchStatus, CertificateStatus, CoreError, Membership, MembershipRole,
    Organization, Profile, QuantityUnit, TraceabilityDetail, TraceabilityEvent,
};
use kokonut_identity::observation::sha256_hex;
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;

type ApiResult<T> = Result<T, AnalyticsCanisterError>;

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
            "cannot read the wasm at {}: {error}\nBuild it first with:\n  cargo build --release --target wasm32-unknown-unknown -p kokonut_core -p kokonut_analytics_canister",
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

#[allow(dead_code)]
#[derive(candid::CandidType)]
enum IntegrationDomain {
    Strategy,
    Analytics,
    Field,
    Import,
}

fn create_profile(pic: &PocketIc, core: Principal, caller: Principal) {
    let _: Result<Profile, CoreError> = update(
        pic,
        core,
        caller,
        "create_my_profile",
        encode_args(()).unwrap(),
    );
}

fn create_organization(
    pic: &PocketIc,
    core: Principal,
    caller: Principal,
    name: &str,
    key: &str,
) -> Organization {
    update::<Result<Organization, CoreError>>(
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
    slug: &str,
    key: &str,
) -> Location {
    let input = LocationInput {
        organization_id: organization_id.to_owned(),
        name: "Adelphi North".to_owned(),
        slug: slug.to_owned(),
        country: "Kenya".to_owned(),
        region: "Western".to_owned(),
        sub_region: None,
        timezone: "Africa/Nairobi".to_owned(),
        latitude: 0.0,
        longitude: 0.0,
    };
    update::<Result<Location, CoreError>>(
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
    let _: Result<Membership, CoreError> = update(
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
    );
}

fn batch_input(
    organization_id: &str,
    location_id: &str,
    batch_key: &str,
    name: &str,
    harvest_date: &str,
) -> BatchInput {
    BatchInput {
        organization_id: organization_id.to_owned(),
        batch_key: batch_key.to_owned(),
        name: name.to_owned(),
        location_id: location_id.to_owned(),
        plot_id: None,
        crop_cycle_id: None,
        harvest_key: None,
        quantity: 100,
        unit: QuantityUnit::Kilogram,
        harvest_date: harvest_date.to_owned(),
        crop_name: None,
        variety: None,
        organic: None,
        expiry_date: None,
        notes: Some("private batch note".to_owned()),
        origin_point: None,
        origin_farm_name: None,
        source_system: Some("legacy".to_owned()),
        source_id: Some("legacy-id".to_owned()),
        source_record: Some("legacy-produce-batch".to_owned()),
        source_version: Some(1),
    }
}

fn record_batch(
    pic: &PocketIc,
    core: Principal,
    owner: Principal,
    input: BatchInput,
    key: &str,
) -> Batch {
    update::<Result<Batch, CoreError>>(
        pic,
        core,
        owner,
        "create_batch",
        encode_args((input, key.to_owned())).unwrap(),
    )
    .expect("create batch")
}

fn transition_batch(
    pic: &PocketIc,
    core: Principal,
    owner: Principal,
    organization_id: &str,
    batch_key: &str,
    to: BatchStatus,
    key: &str,
) {
    update::<Result<TraceabilityEvent, CoreError>>(
        pic,
        core,
        owner,
        "transition_batch_status",
        encode_args((
            organization_id.to_owned(),
            batch_key.to_owned(),
            to,
            "status transition".to_owned(),
            vec!["evidence-ref".to_owned()],
            key.to_owned(),
        ))
        .unwrap(),
    )
    .expect("transition batch status");
}

#[allow(clippy::too_many_arguments)]
fn record_certificate(
    pic: &PocketIc,
    core: Principal,
    caller: Principal,
    organization_id: &str,
    batch_key: &str,
    certificate_key: &str,
    name: &str,
    issuing_body: &str,
    certificate_number: Option<&str>,
    issued_date: &str,
    expiry_date: Option<&str>,
    scope: Option<&str>,
    scope_areas: Vec<&str>,
    key: &str,
) -> TraceabilityEvent {
    update::<Result<TraceabilityEvent, CoreError>>(
        pic,
        core,
        caller,
        "record_certificate",
        encode_args((
            organization_id.to_owned(),
            batch_key.to_owned(),
            certificate_key.to_owned(),
            name.to_owned(),
            issuing_body.to_owned(),
            certificate_number.map(str::to_owned),
            issued_date.to_owned(),
            expiry_date.map(str::to_owned),
            scope.map(str::to_owned),
            scope_areas
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>(),
            Some("private certificate notes".to_owned()),
            vec!["evidence-ref".to_owned()],
            key.to_owned(),
        ))
        .unwrap(),
    )
    .expect("record certificate")
}

#[allow(clippy::too_many_arguments)]
fn transition_certificate(
    pic: &PocketIc,
    core: Principal,
    owner: Principal,
    organization_id: &str,
    batch_key: &str,
    certificate_key: &str,
    to: CertificateStatus,
    key: &str,
) {
    update::<Result<TraceabilityEvent, CoreError>>(
        pic,
        core,
        owner,
        "transition_certificate_status",
        encode_args((
            organization_id.to_owned(),
            batch_key.to_owned(),
            certificate_key.to_owned(),
            to,
            "certificate review".to_owned(),
            vec!["evidence-ref".to_owned()],
            key.to_owned(),
        ))
        .unwrap(),
    )
    .expect("transition certificate status");
}

fn batch_entry_json(record: &Batch) -> String {
    let opt = |value: &Option<String>| match value {
        Some(value) => format!("\"{value}\""),
        None => "null".to_owned(),
    };
    let organic = match record.organic {
        Some(true) => "true",
        Some(false) => "false",
        None => "null",
    };
    format!(
        "{{\"batch_key\":\"{}\",\"name\":\"{}\",\"plot_id\":{},\"crop_cycle_id\":{},\"harvest_key\":{},\"quantity\":\"{}\",\"unit\":\"{}\",\"harvest_date\":\"{}\",\"crop_name\":{},\"variety\":{},\"organic\":{},\"expiry_date\":{},\"origin_farm_name\":{},\"status\":\"{}\"}}",
        record.batch_key,
        record.name,
        opt(&record.plot_id),
        opt(&record.crop_cycle_id),
        opt(&record.harvest_key),
        record.quantity,
        record.unit.as_str(),
        record.harvest_date,
        opt(&record.crop_name),
        opt(&record.variety),
        organic,
        opt(&record.expiry_date),
        opt(&record.origin_farm_name),
        record.status.as_str()
    )
}

fn certificate_entry_json(event: &TraceabilityEvent, status: &str) -> String {
    let TraceabilityDetail::Certificate(detail) = &event.detail else {
        panic!("not a certificate event");
    };
    let opt = |value: &Option<String>| match value {
        Some(value) => format!("\"{value}\""),
        None => "null".to_owned(),
    };
    let areas = detail
        .scope_areas
        .iter()
        .map(|area| format!("\"{area}\""))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"event_key\":\"{}\",\"batch_key\":\"{}\",\"certificate_key\":\"{}\",\"name\":\"{}\",\"issuing_body\":\"{}\",\"certificate_number\":{},\"issued_date\":\"{}\",\"expiry_date\":{},\"scope\":{},\"scope_areas\":[{}],\"status\":\"{}\"}}",
        event.event_key,
        event.batch_key,
        detail.certificate_key,
        detail.name,
        detail.issuing_body,
        opt(&detail.certificate_number),
        detail.issued_date,
        opt(&detail.expiry_date),
        opt(&detail.scope),
        areas,
        status
    )
}

fn expected_digests(
    organization_id: &str,
    location_id: &str,
    from: Option<&str>,
    to: Option<&str>,
    batches: &[String],
    certificates: &[String],
) -> (String, String) {
    let from = from
        .map(|value| format!("\"{value}\""))
        .unwrap_or_else(|| "null".to_owned());
    let to = to
        .map(|value| format!("\"{value}\""))
        .unwrap_or_else(|| "null".to_owned());
    let batches = batches.join(",");
    let certificates = certificates.join(",");
    let payload = format!(
        "{{\"schema\":\"traceability_summary.v1\",\"organization_id\":\"{organization_id}\",\"location_id\":\"{location_id}\",\"harvest_date_from\":{from},\"harvest_date_to\":{to},\"source_entry_limit\":512,\"batches\":[{batches}],\"certificates\":[{certificates}]}}"
    );
    let source = format!(
        "{{\"schema\":\"traceability_summary_source.v1\",\"organization_id\":\"{organization_id}\",\"location_id\":\"{location_id}\",\"harvest_date_from\":{from},\"harvest_date_to\":{to},\"source_method\":\"analytics_traceability_summary\",\"source_entry_limit\":512,\"batches\":[{batches}],\"certificates\":[{certificates}]}}"
    );
    (
        sha256_hex(payload.as_bytes()),
        sha256_hex(source.as_bytes()),
    )
}

#[test]
fn traceability_summary_reporting_enforces_scope_visibility_metadata_replay_and_upgrade() {
    let pic = new_pocket_ic();
    let core = install(&pic, wasm_from("KOKONUT_CORE_WASM", "kokonut_core.wasm"));
    let analytics = install(
        &pic,
        wasm_from("KOKONUT_ANALYTICS_WASM", "kokonut_analytics_canister.wasm"),
    );
    let owner = user(b"traceability-summary-owner");
    let member = user(b"traceability-summary-member");
    let outsider = user(b"traceability-summary-outsider");
    set_controller(&pic, core, owner);
    set_controller(&pic, analytics, owner);
    update::<Result<Principal, CoreError>>(
        &pic,
        core,
        owner,
        "configure_integration_canister",
        encode_args((IntegrationDomain::Analytics, analytics)).unwrap(),
    )
    .expect("core trusts analytics");
    update::<ApiResult<Principal>>(
        &pic,
        analytics,
        owner,
        "analytics_configure_core_canister",
        encode_args((core,)).unwrap(),
    )
    .expect("analytics trusts core");
    create_profile(&pic, core, owner);
    create_profile(&pic, core, member);
    create_profile(&pic, core, outsider);
    let organization = create_organization(&pic, core, owner, "Kokonut Adelphi", "trace-org-1");
    let other_organization =
        create_organization(&pic, core, outsider, "Foreign Farm", "trace-org-2");
    let location = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "adelphi-north",
        "trace-location-1",
    );
    let south = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "adelphi-south",
        "trace-location-2",
    );
    let west = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "adelphi-west",
        "trace-location-3",
    );
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "trace-member-1",
    );

    let mut batch_one_input = batch_input(
        &organization.id,
        &location.id,
        "batch-1",
        "Adelphi lot 1",
        "2026-02-01",
    );
    batch_one_input.crop_cycle_id = Some("cycle-1".to_owned());
    batch_one_input.crop_name = Some("maize".to_owned());
    batch_one_input.organic = Some(true);
    let batch_one = record_batch(&pic, core, owner, batch_one_input, "trace-batch-1-create");
    let mut batch_two_input = batch_input(
        &organization.id,
        &location.id,
        "batch-2",
        "Adelphi lot 2",
        "2026-03-15",
    );
    batch_two_input.variety = Some("white".to_owned());
    batch_two_input.organic = Some(false);
    batch_two_input.expiry_date = Some("2026-06-30".to_owned());
    batch_two_input.origin_farm_name = Some("Adelphi Farm".to_owned());
    let _batch_two = record_batch(&pic, core, owner, batch_two_input, "trace-batch-2-create");
    transition_batch(
        &pic,
        core,
        owner,
        &organization.id,
        "batch-2",
        BatchStatus::InTransit,
        "trace-batch-2-transit",
    );
    let batch_two = update::<Result<Batch, CoreError>>(
        &pic,
        core,
        member,
        "get_batch",
        encode_args((organization.id.clone(), "batch-2".to_owned())).unwrap(),
    )
    .expect("batch-2 current status");
    let _batch_south = record_batch(
        &pic,
        core,
        owner,
        batch_input(
            &organization.id,
            &south.id,
            "batch-south",
            "South lot",
            "2026-02-01",
        ),
        "trace-batch-south-create",
    );
    let _batch_april = record_batch(
        &pic,
        core,
        owner,
        batch_input(
            &organization.id,
            &location.id,
            "batch-nextyear",
            "Next year lot",
            "2027-01-01",
        ),
        "trace-batch-nextyear-create",
    );

    let cert_one = record_certificate(
        &pic,
        core,
        owner,
        &organization.id,
        "batch-1",
        "cert-1",
        "Organic cert",
        "KCB",
        None,
        "2026-01-15",
        None,
        None,
        vec![],
        "trace-cert-1",
    );
    transition_certificate(
        &pic,
        core,
        owner,
        &organization.id,
        "batch-1",
        "cert-1",
        CertificateStatus::Verified,
        "trace-cert-1-verify",
    );
    let cert_two = record_certificate(
        &pic,
        core,
        owner,
        &organization.id,
        "batch-2",
        "cert-2",
        "Export cert",
        "KEBS",
        Some("KE-42"),
        "2026-02-01",
        Some("2026-12-31"),
        Some("export"),
        vec!["north", "south"],
        "trace-cert-2",
    );
    let _cert_south = record_certificate(
        &pic,
        core,
        owner,
        &organization.id,
        "batch-south",
        "cert-south",
        "South cert",
        "KCB",
        None,
        "2026-01-20",
        None,
        None,
        vec![],
        "trace-cert-south",
    );

    assert!(matches!(
        update::<Result<kokonut_core::TraceabilityBatchCertificateSummarySnapshot, CoreError>>(
            &pic,
            core,
            owner,
            "analytics_traceability_summary",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                Some("2026-01-01".to_owned()),
                Some("2026-12-31".to_owned()),
                owner,
            ))
            .unwrap(),
        ),
        Err(CoreError::NotFound)
    ));
    assert!(matches!(
        update::<Result<kokonut_core::TraceabilityBatchCertificateSummarySnapshot, CoreError>>(
            &pic,
            core,
            analytics,
            "analytics_traceability_summary",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                Some("2026-01-01".to_owned()),
                Some("2026-12-31".to_owned()),
                outsider,
            ))
            .unwrap(),
        ),
        Err(CoreError::NotFound)
    ));

    let all_input = TraceabilitySummaryInput {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        harvest_date_from: Some("2026-01-01".to_owned()),
        harvest_date_to: Some("2026-12-31".to_owned()),
        visibility: Some(ProjectionVisibility::Private),
        public_summary: None,
        public_consent: Some(false),
    };
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_traceability_summary",
            encode_args((
                TraceabilitySummaryInput {
                    visibility: Some(ProjectionVisibility::Public),
                    public_summary: Some("missing consent".to_owned()),
                    public_consent: Some(false),
                    ..all_input.clone()
                },
                "trace-summary-visibility-bad-public".to_owned()
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_create_traceability_summary",
            encode_args((all_input.clone(), "trace-summary-member".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            outsider,
            "analytics_create_traceability_summary",
            encode_args((all_input.clone(), "trace-summary-outsider".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    for (from, to, idem) in [
        (Some("2027-02-29"), None, "trace-summary-bad-leap"),
        (Some("0000-01-01"), None, "trace-summary-bad-year"),
        (
            Some("2026-12-31"),
            Some("2026-01-01"),
            "trace-summary-bad-order",
        ),
    ] {
        assert!(matches!(
            update::<ApiResult<Projection>>(
                &pic,
                analytics,
                owner,
                "analytics_create_traceability_summary",
                encode_args((
                    TraceabilitySummaryInput {
                        organization_id: organization.id.clone(),
                        location_id: location.id.clone(),
                        harvest_date_from: from.map(str::to_owned),
                        harvest_date_to: to.map(str::to_owned),
                        visibility: Some(ProjectionVisibility::Private),
                        public_summary: None,
                        public_consent: Some(false),
                    },
                    idem.to_owned(),
                ))
                .unwrap(),
            ),
            Err(AnalyticsCanisterError::InvalidInput(_))
        ));
    }
    let scope_json = format!(
        "{{\"schema\":\"traceability_summary_scope.v1\",\"organization_id\":\"{}\",\"location_id\":\"{}\",\"harvest_date_from\":\"2026-01-01\",\"harvest_date_to\":\"2026-12-31\"}}",
        organization.id, location.id
    );
    let expected_key = format!(
        "traceability-summary-v1:{}",
        sha256_hex(scope_json.as_bytes())
    );
    assert_eq!(expected_key.len(), 88);
    let projection = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_traceability_summary",
        encode_args((all_input.clone(), "trace-summary-create-1".to_owned())).unwrap(),
    )
    .expect("owner creates traceability summary");
    assert_eq!(projection.projection_key, expected_key);
    assert_eq!(
        projection.kind,
        ProjectionKind::TraceabilityBatchCertificateSummary
    );
    assert_eq!(projection.visibility, ProjectionVisibility::Private);
    assert_eq!(projection.status, ProjectionStatus::Draft);
    assert_eq!(projection.public_summary, None);
    assert!(!projection.public_consent);
    let batch_one_entry = batch_entry_json(&batch_one);
    let batch_two_entry = batch_entry_json(&batch_two);
    let cert_one_entry = certificate_entry_json(&cert_one, "verified");
    let cert_two_entry = certificate_entry_json(&cert_two, "pending");
    let (payload_digest, source_digest) = expected_digests(
        &organization.id,
        &location.id,
        Some("2026-01-01"),
        Some("2026-12-31"),
        &[batch_one_entry.clone(), batch_two_entry.clone()],
        &[cert_one_entry.clone(), cert_two_entry.clone()],
    );
    assert_eq!(projection.payload_digest, payload_digest);
    assert_eq!(projection.source_digest, source_digest);
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_traceability_summary",
            encode_args((all_input.clone(), "trace-summary-create-1".to_owned())).unwrap(),
        )
        .expect("exact replay"),
        projection
    );
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_traceability_summary",
            encode_args((
                TraceabilitySummaryInput {
                    harvest_date_from: Some("2026-01-01".to_owned()),
                    harvest_date_to: Some("2026-06-30".to_owned()),
                    visibility: Some(ProjectionVisibility::Private),
                    public_summary: None,
                    public_consent: Some(false),
                    ..all_input.clone()
                },
                "trace-summary-create-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::IdempotencyConflict)
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_traceability_summary",
            encode_args((all_input.clone(), "trace-summary-duplicate".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::AlreadyExists)
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_projection",
            encode_args((
                ProjectionInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    projection_key: "generic-traceability-summary-forbidden".to_owned(),
                    kind: ProjectionKind::TraceabilityBatchCertificateSummary,
                    visibility: ProjectionVisibility::Private,
                    source_digest: projection.source_digest.clone(),
                    payload_digest: projection.payload_digest.clone(),
                    public_summary: None,
                    public_consent: false,
                },
                "trace-summary-generic-create".to_owned()
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));

    let march_input = TraceabilitySummaryInput {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        harvest_date_from: Some("2026-03-01".to_owned()),
        harvest_date_to: Some("2026-03-31".to_owned()),
        visibility: Some(ProjectionVisibility::Private),
        public_summary: None,
        public_consent: Some(false),
    };
    let march_projection = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_traceability_summary",
        encode_args((march_input, "trace-summary-march".to_owned())).unwrap(),
    )
    .expect("date-bounded summary");
    let (march_payload, march_source) = expected_digests(
        &organization.id,
        &location.id,
        Some("2026-03-01"),
        Some("2026-03-31"),
        &[batch_two_entry],
        &[cert_two_entry],
    );
    assert_eq!(march_projection.payload_digest, march_payload);
    assert_eq!(march_projection.source_digest, march_source);
    assert_ne!(march_projection.projection_key, projection.projection_key);

    let _west_batch = record_batch(
        &pic,
        core,
        owner,
        {
            let mut input = batch_input(
                &organization.id,
                &west.id,
                "batch-west",
                "West lot",
                "2026-02-01",
            );
            input.expiry_date = Some("2026-99-99".to_owned());
            input
        },
        "trace-batch-west-create",
    );
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_traceability_summary",
            encode_args((
                TraceabilitySummaryInput {
                    organization_id: organization.id.clone(),
                    location_id: west.id.clone(),
                    harvest_date_from: None,
                    harvest_date_to: None,
                    visibility: Some(ProjectionVisibility::Private),
                    public_summary: None,
                    public_consent: Some(false),
                },
                "trace-summary-malformed-batch-date".to_owned(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));
    let _south_batch_valid = record_batch(
        &pic,
        core,
        owner,
        batch_input(
            &organization.id,
            &south.id,
            "batch-south-valid",
            "South valid lot",
            "2026-02-01",
        ),
        "trace-batch-south-valid",
    );
    let _south_cert_bad = record_certificate(
        &pic,
        core,
        owner,
        &organization.id,
        "batch-south-valid",
        "cert-south-bad",
        "Bad date cert",
        "KCB",
        None,
        "abcdefghij",
        None,
        None,
        vec![],
        "trace-cert-south-bad",
    );
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_traceability_summary",
            encode_args((
                TraceabilitySummaryInput {
                    organization_id: organization.id.clone(),
                    location_id: south.id.clone(),
                    harvest_date_from: None,
                    harvest_date_to: None,
                    visibility: Some(ProjectionVisibility::Private),
                    public_summary: None,
                    public_consent: Some(false),
                },
                "trace-summary-malformed-cert-date".to_owned(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));

    let verified = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_verify_projection",
        encode_args((
            kokonut_analytics_canister::ProjectionTransitionInput {
                organization_id: organization.id.clone(),
                projection_key: projection.projection_key.clone(),
                reason: "independent review".to_owned(),
            },
            "trace-summary-verify-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member verifies");
    assert_eq!(verified.status, ProjectionStatus::Verified);
    let published = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_publish_projection",
        encode_args((
            kokonut_analytics_canister::ProjectionTransitionInput {
                organization_id: organization.id.clone(),
                projection_key: projection.projection_key.clone(),
                reason: "publish private summary".to_owned(),
            },
            "trace-summary-publish-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member publishes private summary");
    assert!(query::<Option<PublicProjection>>(
        &pic,
        analytics,
        outsider,
        "analytics_public_projection",
        encode_args((organization.id.clone(), projection.projection_key.clone())).unwrap(),
    )
    .is_none());
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_get_projection",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                projection.projection_key.clone(),
            ))
            .unwrap(),
        )
        .expect("member reads private summary"),
        published
    );
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            outsider,
            "analytics_get_projection",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                projection.projection_key.clone(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));

    let snapshot = update::<ApiResult<ReportSnapshot>>(
        &pic,
        analytics,
        owner,
        "analytics_create_snapshot",
        encode_args((
            SnapshotInput {
                organization_id: organization.id.clone(),
                snapshot_key: "trace-summary-snapshot-1".to_owned(),
                projection_key: projection.projection_key.clone(),
                report_digest: projection.payload_digest.clone(),
            },
            "trace-summary-snapshot-key".to_owned(),
        ))
        .unwrap(),
    )
    .expect("snapshot matches payload digest");
    assert_eq!(snapshot.report_digest, projection.payload_digest);
    assert!(matches!(
        update::<ApiResult<ReportSnapshot>>(
            &pic,
            analytics,
            owner,
            "analytics_create_snapshot",
            encode_args((
                SnapshotInput {
                    organization_id: organization.id.clone(),
                    snapshot_key: "trace-summary-snapshot-bad".to_owned(),
                    projection_key: projection.projection_key.clone(),
                    report_digest: projection.source_digest.clone(),
                },
                "trace-summary-snapshot-bad-key".to_owned(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));
    let manifest = update::<ApiResult<ExportManifest>>(
        &pic,
        analytics,
        owner,
        "analytics_create_export_manifest",
        encode_args((
            ExportManifestInput {
                organization_id: organization.id.clone(),
                manifest_key: "trace-summary-export-1".to_owned(),
                projection_key: projection.projection_key.clone(),
                format: ExportFormat::Json,
                content_digest: projection.payload_digest.clone(),
                record_count: 1,
            },
            "trace-summary-export-key".to_owned(),
        ))
        .unwrap(),
    )
    .expect("metadata-only Json export manifest");
    assert_eq!(manifest.content_digest, projection.payload_digest);
    assert_eq!(manifest.record_count, 1);
    for (manifest_key, format, record_count) in [
        ("trace-summary-export-csv", ExportFormat::Csv, 1),
        ("trace-summary-export-two", ExportFormat::Json, 2),
    ] {
        assert!(matches!(
            update::<ApiResult<ExportManifest>>(
                &pic,
                analytics,
                owner,
                "analytics_create_export_manifest",
                encode_args((
                    ExportManifestInput {
                        organization_id: organization.id.clone(),
                        manifest_key: manifest_key.to_owned(),
                        projection_key: projection.projection_key.clone(),
                        format,
                        content_digest: projection.payload_digest.clone(),
                        record_count,
                    },
                    format!("{manifest_key}-key"),
                ))
                .unwrap(),
            ),
            Err(AnalyticsCanisterError::InvalidInput(_))
        ));
    }
    assert_eq!(
        update::<ApiResult<Vec<ExportManifest>>>(
            &pic,
            analytics,
            member,
            "analytics_list_export_manifests",
            encode_args((
                organization.id.clone(),
                projection.projection_key.clone(),
                None::<String>,
                Some(10u16),
            ))
            .unwrap(),
        )
        .expect("member lists exports"),
        vec![manifest]
    );

    let page_one = update::<ApiResult<Vec<Projection>>>(
        &pic,
        analytics,
        member,
        "analytics_list_projections",
        encode_args((
            organization.id.clone(),
            location.id.clone(),
            None::<String>,
            Some(1u16),
        ))
        .unwrap(),
    )
    .expect("first bounded page");
    assert_eq!(page_one.len(), 1);
    let page_two = update::<ApiResult<Vec<Projection>>>(
        &pic,
        analytics,
        member,
        "analytics_list_projections",
        encode_args((
            organization.id.clone(),
            location.id.clone(),
            Some(page_one[0].projection_key.clone()),
            Some(1u16),
        ))
        .unwrap(),
    )
    .expect("second bounded page");
    assert_eq!(page_two.len(), 1);
    assert!(
        page_one[0].projection_key == projection.projection_key
            || page_two[0].projection_key == projection.projection_key
    );
    assert!(
        page_one[0].projection_key == march_projection.projection_key
            || page_two[0].projection_key == march_projection.projection_key
    );

    let audit = query::<ApiResult<AnalyticsAuditPage>>(
        &pic,
        analytics,
        owner,
        "analytics_list_audit",
        encode_args((None::<u64>, None::<u16>)).unwrap(),
    )
    .expect("controller reads audit");
    for action in [
        "analytics_traceability_summary_created",
        "analytics_projection_verified",
        "analytics_projection_published",
        "analytics_snapshot_created",
        "analytics_export_manifest_created",
    ] {
        assert!(
            audit.entries.iter().any(|entry| entry.action == action),
            "missing audit action {action}"
        );
    }
    assert!(matches!(
        query::<ApiResult<AnalyticsAuditPage>>(
            &pic,
            analytics,
            member,
            "analytics_list_audit",
            encode_args((None::<u64>, None::<u16>)).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));

    pic.upgrade_canister(
        analytics,
        wasm_from("KOKONUT_ANALYTICS_WASM", "kokonut_analytics_canister.wasm"),
        encode_args(()).unwrap(),
        Some(owner),
    )
    .expect("analytics upgrades");
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_get_projection",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                projection.projection_key.clone(),
            ))
            .unwrap(),
        )
        .expect("traceability summary projection survives upgrade"),
        published
    );
    let _ = other_organization;
}
