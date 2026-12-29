//! PocketIC coverage for the bounded Harvest loss summary reporting slice:
//! canonical digests, Verified/Published filtering, date validation/bounds,
//! required location, Private-only visibility, replay/metadata gates, audit
//! and upgrade persistence.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_analytics::{
    ExportFormat, ExportManifest, Projection, ProjectionKind, ProjectionStatus,
    ProjectionVisibility, PublicProjection, ReportSnapshot,
};
use kokonut_analytics_canister::{
    AnalyticsAuditPage, AnalyticsCanisterError, ExportManifestInput, HarvestLossSummaryInput,
    ProjectionInput, SnapshotInput,
};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    CoreError, Harvest, HarvestInput, Membership, MembershipRole, Organization, Profile,
    QuantityUnit,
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

#[allow(clippy::too_many_arguments)]
fn harvest_input(
    organization_id: &str,
    location_id: &str,
    harvest_key: &str,
    harvest_date: &str,
    quantity: u64,
    unit: QuantityUnit,
    loss_quantity: Option<u64>,
    loss_estimated_value_hundredths: Option<u64>,
    loss_unit: Option<QuantityUnit>,
) -> HarvestInput {
    HarvestInput {
        organization_id: organization_id.to_owned(),
        harvest_key: harvest_key.to_owned(),
        location_id: location_id.to_owned(),
        plot_id: None,
        crop_cycle_id: None,
        harvest_date: harvest_date.to_owned(),
        quantity,
        unit,
        loss_quantity,
        loss_reason: Some("private loss reason".to_owned()),
        quality_grade: Some("private grade".to_owned()),
        destination: Some("private destination".to_owned()),
        evidence_refs: vec!["evidence-ref".to_owned()],
        source_record: Some("source-record".to_owned()),
        source_version: Some(1),
        notes: Some("private notes".to_owned()),
        evidence_hashes: vec!["a".repeat(64)],
        loss_estimated_value_hundredths,
        loss_unit,
        schema_version: Some("v1".to_owned()),
        source_system: Some("legacy".to_owned()),
        source_id: Some("legacy-id".to_owned()),
    }
}

fn record_harvest(
    pic: &PocketIc,
    core: Principal,
    owner: Principal,
    input: HarvestInput,
    key: &str,
) -> Harvest {
    update::<Result<Harvest, CoreError>>(
        pic,
        core,
        owner,
        "record_harvest",
        encode_args((input, key.to_owned())).unwrap(),
    )
    .expect("record harvest")
}

fn submit_harvest(
    pic: &PocketIc,
    core: Principal,
    caller: Principal,
    organization_id: &str,
    harvest_key: &str,
    key: &str,
) {
    update::<Result<Harvest, CoreError>>(
        pic,
        core,
        caller,
        "submit_harvest",
        encode_args((
            organization_id.to_owned(),
            harvest_key.to_owned(),
            None::<String>,
            key.to_owned(),
        ))
        .unwrap(),
    )
    .expect("submit harvest");
}

fn verify_harvest(
    pic: &PocketIc,
    core: Principal,
    reviewer: Principal,
    organization_id: &str,
    harvest_key: &str,
    key: &str,
) {
    update::<Result<Harvest, CoreError>>(
        pic,
        core,
        reviewer,
        "verify_harvest",
        encode_args((
            organization_id.to_owned(),
            harvest_key.to_owned(),
            Some("verified".to_owned()),
            key.to_owned(),
        ))
        .unwrap(),
    )
    .expect("verify harvest");
}

fn publish_harvest(
    pic: &PocketIc,
    core: Principal,
    reviewer: Principal,
    organization_id: &str,
    harvest_key: &str,
    key: &str,
) {
    update::<Result<Harvest, CoreError>>(
        pic,
        core,
        reviewer,
        "publish_harvest",
        encode_args((
            organization_id.to_owned(),
            harvest_key.to_owned(),
            None::<String>,
            key.to_owned(),
        ))
        .unwrap(),
    )
    .expect("publish harvest");
}

fn reject_harvest(
    pic: &PocketIc,
    core: Principal,
    reviewer: Principal,
    organization_id: &str,
    harvest_key: &str,
    key: &str,
) {
    update::<Result<Harvest, CoreError>>(
        pic,
        core,
        reviewer,
        "reject_harvest",
        encode_args((
            organization_id.to_owned(),
            harvest_key.to_owned(),
            "rejected".to_owned(),
            key.to_owned(),
        ))
        .unwrap(),
    )
    .expect("reject harvest");
}

fn entry_json(record: &Harvest, status: &str) -> String {
    let quantity = record.quantity.to_string();
    let loss_quantity = record
        .loss_quantity
        .map(|value| format!("\"{value}\""))
        .unwrap_or_else(|| "null".to_owned());
    let loss_value = record
        .loss_estimated_value_hundredths
        .map(|value| format!("\"{value}\""))
        .unwrap_or_else(|| "null".to_owned());
    let loss_unit = record
        .loss_unit
        .map(|unit| format!("\"{}\"", unit.as_str()))
        .unwrap_or_else(|| "null".to_owned());
    format!(
        "{{\"harvest_key\":\"{}\",\"harvest_date\":\"{}\",\"quantity\":\"{quantity}\",\"unit\":\"{}\",\"loss_quantity\":{loss_quantity},\"loss_estimated_value_hundredths\":{loss_value},\"loss_unit\":{loss_unit},\"status\":\"{status}\"}}",
        record.harvest_key,
        record.harvest_date,
        record.unit.as_str()
    )
}

fn expected_digests(
    organization_id: &str,
    location_id: &str,
    from: Option<&str>,
    to: Option<&str>,
    entries: &[String],
) -> (String, String) {
    let from = from
        .map(|v| format!("\"{v}\""))
        .unwrap_or_else(|| "null".to_owned());
    let to = to
        .map(|v| format!("\"{v}\""))
        .unwrap_or_else(|| "null".to_owned());
    let entries = entries.join(",");
    let payload = format!(
        "{{\"schema\":\"harvest_loss_summary.v1\",\"organization_id\":\"{organization_id}\",\"location_id\":\"{location_id}\",\"harvest_date_from\":{from},\"harvest_date_to\":{to},\"source_entry_limit\":512,\"entries\":[{entries}]}}"
    );
    let source = format!(
        "{{\"schema\":\"harvest_loss_summary_source.v1\",\"organization_id\":\"{organization_id}\",\"location_id\":\"{location_id}\",\"harvest_date_from\":{from},\"harvest_date_to\":{to},\"source_method\":\"analytics_harvest_loss_summary\",\"source_entry_limit\":512,\"entries\":[{entries}]}}"
    );
    (
        sha256_hex(payload.as_bytes()),
        sha256_hex(source.as_bytes()),
    )
}

#[test]
fn harvest_loss_summary_reporting_enforces_scope_visibility_metadata_replay_and_upgrade() {
    let pic = new_pocket_ic();
    let core = install(&pic, wasm_from("KOKONUT_CORE_WASM", "kokonut_core.wasm"));
    let analytics = install(
        &pic,
        wasm_from("KOKONUT_ANALYTICS_WASM", "kokonut_analytics_canister.wasm"),
    );
    let owner = user(b"harvest-summary-owner");
    let member = user(b"harvest-summary-member");
    let outsider = user(b"harvest-summary-outsider");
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
    let organization = create_organization(&pic, core, owner, "Kokonut Adelphi", "harvest-org-1");
    let other_organization =
        create_organization(&pic, core, outsider, "Foreign Farm", "harvest-org-2");
    let location = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "adelphi-north",
        "harvest-location-1",
    );
    let south = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "adelphi-south",
        "harvest-location-2",
    );
    let other_location = create_location(
        &pic,
        core,
        outsider,
        &other_organization.id,
        "foreign-north",
        "harvest-location-3",
    );
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "harvest-member-1",
    );
    let verified_record = record_harvest(
        &pic,
        core,
        owner,
        harvest_input(
            &organization.id,
            &location.id,
            "h-1",
            "2026-02-01",
            900,
            QuantityUnit::Tonne,
            None,
            None,
            None,
        ),
        "harvest-h1-create",
    );
    submit_harvest(
        &pic,
        core,
        owner,
        &organization.id,
        "h-1",
        "harvest-h1-submit",
    );
    verify_harvest(
        &pic,
        core,
        member,
        &organization.id,
        "h-1",
        "harvest-h1-verify",
    );
    let published_record = record_harvest(
        &pic,
        core,
        owner,
        harvest_input(
            &organization.id,
            &location.id,
            "h-2",
            "2026-03-15",
            1500,
            QuantityUnit::Kilogram,
            Some(100),
            Some(2500),
            Some(QuantityUnit::Kilogram),
        ),
        "harvest-h2-create",
    );
    submit_harvest(
        &pic,
        core,
        owner,
        &organization.id,
        "h-2",
        "harvest-h2-submit",
    );
    verify_harvest(
        &pic,
        core,
        member,
        &organization.id,
        "h-2",
        "harvest-h2-verify",
    );
    publish_harvest(
        &pic,
        core,
        member,
        &organization.id,
        "h-2",
        "harvest-h2-publish",
    );
    let _draft_record = record_harvest(
        &pic,
        core,
        owner,
        harvest_input(
            &organization.id,
            &location.id,
            "h-draft",
            "2026-04-01",
            300,
            QuantityUnit::Kilogram,
            None,
            None,
            None,
        ),
        "harvest-draft-create",
    );
    let _submitted_record = record_harvest(
        &pic,
        core,
        owner,
        harvest_input(
            &organization.id,
            &location.id,
            "h-submitted",
            "2026-02-15",
            200,
            QuantityUnit::Kilogram,
            None,
            None,
            None,
        ),
        "harvest-submitted-create",
    );
    submit_harvest(
        &pic,
        core,
        owner,
        &organization.id,
        "h-submitted",
        "harvest-submitted-submit",
    );
    let _rejected_record = record_harvest(
        &pic,
        core,
        owner,
        harvest_input(
            &organization.id,
            &location.id,
            "h-rejected",
            "2026-02-20",
            250,
            QuantityUnit::Kilogram,
            None,
            None,
            None,
        ),
        "harvest-rejected-create",
    );
    submit_harvest(
        &pic,
        core,
        owner,
        &organization.id,
        "h-rejected",
        "harvest-rejected-submit",
    );
    reject_harvest(
        &pic,
        core,
        member,
        &organization.id,
        "h-rejected",
        "harvest-rejected-reject",
    );
    let _south_record = record_harvest(
        &pic,
        core,
        owner,
        harvest_input(
            &organization.id,
            &south.id,
            "h-south",
            "2026-02-01",
            500,
            QuantityUnit::Kilogram,
            None,
            None,
            None,
        ),
        "harvest-south-create",
    );
    submit_harvest(
        &pic,
        core,
        owner,
        &organization.id,
        "h-south",
        "harvest-south-submit",
    );
    verify_harvest(
        &pic,
        core,
        member,
        &organization.id,
        "h-south",
        "harvest-south-verify",
    );

    assert_eq!(
        update::<Result<Vec<String>, CoreError>>(
            &pic,
            core,
            owner,
            "analytics_harvest_loss_summary",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                Some("2026-01-01".to_owned()),
                Some("2026-12-31".to_owned()),
                owner,
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        update::<Result<Vec<String>, CoreError>>(
            &pic,
            core,
            analytics,
            "analytics_harvest_loss_summary",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                Some("2026-01-01".to_owned()),
                Some("2026-12-31".to_owned()),
                outsider,
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let all_input = HarvestLossSummaryInput {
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
            "analytics_create_harvest_loss_summary",
            encode_args((
                HarvestLossSummaryInput {
                    visibility: Some(ProjectionVisibility::Public),
                    public_summary: Some("missing consent".to_owned()),
                    public_consent: Some(false),
                    ..all_input.clone()
                },
                "harvest-summary-visibility-bad-public".to_owned()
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
            "analytics_create_harvest_loss_summary",
            encode_args((all_input.clone(), "harvest-summary-member".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            outsider,
            "analytics_create_harvest_loss_summary",
            encode_args((all_input.clone(), "harvest-summary-outsider".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    for (from, to, idem) in [
        (Some("2027-02-29"), None, "harvest-summary-bad-leap"),
        (Some("0000-01-01"), None, "harvest-summary-bad-year"),
        (
            Some("2026-12-31"),
            Some("2026-01-01"),
            "harvest-summary-bad-order",
        ),
    ] {
        assert!(matches!(
            update::<ApiResult<Projection>>(
                &pic,
                analytics,
                owner,
                "analytics_create_harvest_loss_summary",
                encode_args((
                    HarvestLossSummaryInput {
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
        "{{\"schema\":\"harvest_loss_summary_scope.v1\",\"organization_id\":\"{}\",\"location_id\":\"{}\",\"harvest_date_from\":\"2026-01-01\",\"harvest_date_to\":\"2026-12-31\"}}",
        organization.id, location.id
    );
    let expected_key = format!(
        "harvest-loss-summary-v1:{}",
        sha256_hex(scope_json.as_bytes())
    );
    assert_eq!(expected_key.len(), 88);
    let projection = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_harvest_loss_summary",
        encode_args((all_input.clone(), "harvest-summary-create-1".to_owned())).unwrap(),
    )
    .expect("owner creates harvest summary");
    assert_eq!(projection.projection_key, expected_key);
    assert_eq!(projection.kind, ProjectionKind::HarvestLossSummary);
    assert_eq!(projection.visibility, ProjectionVisibility::Private);
    assert_eq!(projection.status, ProjectionStatus::Draft);
    assert_eq!(projection.public_summary, None);
    assert!(!projection.public_consent);
    let verified_entry = entry_json(&verified_record, "verified");
    let published_entry = entry_json(&published_record, "published");
    let (payload_digest, source_digest) = expected_digests(
        &organization.id,
        &location.id,
        Some("2026-01-01"),
        Some("2026-12-31"),
        &[verified_entry.clone(), published_entry.clone()],
    );
    assert_eq!(projection.payload_digest, payload_digest);
    assert_eq!(projection.source_digest, source_digest);
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_harvest_loss_summary",
            encode_args((all_input.clone(), "harvest-summary-create-1".to_owned())).unwrap(),
        )
        .expect("exact replay"),
        projection
    );
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_harvest_loss_summary",
            encode_args((
                HarvestLossSummaryInput {
                    harvest_date_from: Some("2026-01-01".to_owned()),
                    harvest_date_to: Some("2026-06-30".to_owned()),
                    visibility: Some(ProjectionVisibility::Private),
                    public_summary: None,
                    public_consent: Some(false),
                    ..all_input.clone()
                },
                "harvest-summary-create-1".to_owned()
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
            "analytics_create_harvest_loss_summary",
            encode_args((all_input.clone(), "harvest-summary-duplicate".to_owned())).unwrap(),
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
                    projection_key: "generic-harvest-summary-forbidden".to_owned(),
                    kind: ProjectionKind::HarvestLossSummary,
                    visibility: ProjectionVisibility::Private,
                    source_digest: projection.source_digest.clone(),
                    payload_digest: projection.payload_digest.clone(),
                    public_summary: None,
                    public_consent: false,
                },
                "harvest-summary-generic-create".to_owned()
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));

    let march_input = HarvestLossSummaryInput {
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
        "analytics_create_harvest_loss_summary",
        encode_args((march_input, "harvest-summary-march".to_owned())).unwrap(),
    )
    .expect("date-bounded summary");
    let (march_payload, march_source) = expected_digests(
        &organization.id,
        &location.id,
        Some("2026-03-01"),
        Some("2026-03-31"),
        &[published_entry],
    );
    assert_eq!(march_projection.payload_digest, march_payload);
    assert_eq!(march_projection.source_digest, march_source);
    assert_ne!(march_projection.projection_key, projection.projection_key);

    let mut malformed_south = harvest_input(
        &organization.id,
        &south.id,
        "h-bad-south",
        "2026-99-99",
        100,
        QuantityUnit::Kilogram,
        None,
        None,
        None,
    );
    malformed_south.harvest_date = "2026-99-99".to_owned();
    let _malformed_record = record_harvest(
        &pic,
        core,
        owner,
        malformed_south,
        "harvest-bad-south-create",
    );
    submit_harvest(
        &pic,
        core,
        owner,
        &organization.id,
        "h-bad-south",
        "harvest-bad-south-submit",
    );
    verify_harvest(
        &pic,
        core,
        member,
        &organization.id,
        "h-bad-south",
        "harvest-bad-south-verify",
    );
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_harvest_loss_summary",
            encode_args((
                HarvestLossSummaryInput {
                    organization_id: organization.id.clone(),
                    location_id: south.id.clone(),
                    harvest_date_from: Some("2026-01-01".to_owned()),
                    harvest_date_to: Some("2026-12-31".to_owned()),
                    visibility: Some(ProjectionVisibility::Private),
                    public_summary: None,
                    public_consent: Some(false),
                },
                "harvest-summary-malformed-south".to_owned(),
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
            "harvest-summary-verify-1".to_owned(),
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
            "harvest-summary-publish-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member publishes private summary");
    assert!(query::<Option<PublicProjection>>(
        &pic,
        analytics,
        outsider,
        "analytics_public_projection",
        encode_args((organization.id.clone(), projection.projection_key.clone(),)).unwrap(),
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
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_get_projection",
            encode_args((
                other_organization.id.clone(),
                other_location.id.clone(),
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
                snapshot_key: "harvest-summary-snapshot-1".to_owned(),
                projection_key: projection.projection_key.clone(),
                report_digest: projection.payload_digest.clone(),
            },
            "harvest-summary-snapshot-key".to_owned(),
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
                    snapshot_key: "harvest-summary-snapshot-bad".to_owned(),
                    projection_key: projection.projection_key.clone(),
                    report_digest: projection.source_digest.clone(),
                },
                "harvest-summary-snapshot-bad-key".to_owned(),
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
                manifest_key: "harvest-summary-export-1".to_owned(),
                projection_key: projection.projection_key.clone(),
                format: ExportFormat::Json,
                content_digest: projection.payload_digest.clone(),
                record_count: 1,
            },
            "harvest-summary-export-key".to_owned(),
        ))
        .unwrap(),
    )
    .expect("metadata-only Json export manifest");
    assert_eq!(manifest.content_digest, projection.payload_digest);
    assert_eq!(manifest.record_count, 1);
    for (manifest_key, format, record_count) in [
        ("harvest-summary-export-csv", ExportFormat::Csv, 1),
        ("harvest-summary-export-two", ExportFormat::Json, 2),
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
    assert_ne!(page_one[0].projection_key, page_two[0].projection_key);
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
        "analytics_harvest_loss_summary_created",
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
        .expect("harvest summary projection survives upgrade"),
        published
    );
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_harvest_loss_summary",
            encode_args((all_input, "harvest-summary-create-1".to_owned())).unwrap(),
        )
        .expect("harvest summary receipt survives upgrade"),
        projection
    );
}
