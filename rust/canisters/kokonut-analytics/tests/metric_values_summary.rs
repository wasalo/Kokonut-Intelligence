//! PocketIC coverage for the bounded Metrics verified-values summary reporting
//! slice: canonical digests, Verified filtering, null-period overlap, required
//! location, Private-only visibility, replay/metadata gates, audit and upgrade.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_analytics::{
    ExportFormat, ExportManifest, Projection, ProjectionKind, ProjectionStatus,
    ProjectionVisibility, PublicProjection, ReportSnapshot,
};
use kokonut_analytics_canister::{
    AnalyticsAuditPage, AnalyticsCanisterError, ExportManifestInput, MetricValuesSummaryInput,
    ProjectionInput, SnapshotInput,
};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    CoreError, FirstTimeThroughYieldInput, FormulaId, LossRateInput, Membership, MembershipRole,
    MetricComputationRequest, MetricDefinition, MetricInput, MetricInputPayload, MetricUnit,
    MetricValue, MetricValueStatus, Organization, Profile, SourceRecordRef,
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

fn register_definition(
    pic: &PocketIc,
    core: Principal,
    controller: Principal,
    definition: MetricDefinition,
) {
    update::<Result<MetricDefinition, CoreError>>(
        pic,
        core,
        controller,
        "register_metric_definition",
        encode_args((definition,)).unwrap(),
    )
    .expect("register definition");
}

fn compute_metric(
    pic: &PocketIc,
    core: Principal,
    caller: Principal,
    request: MetricComputationRequest,
    key: &str,
) -> MetricValue {
    update::<Result<MetricValue, CoreError>>(
        pic,
        core,
        caller,
        "compute_metric",
        encode_args((request, key.to_owned())).unwrap(),
    )
    .expect("compute metric")
}

fn verify_metric(
    pic: &PocketIc,
    core: Principal,
    reviewer: Principal,
    organization_id: &str,
    value_id: &str,
    key: &str,
) {
    update::<Result<MetricValue, CoreError>>(
        pic,
        core,
        reviewer,
        "verify_metric_value",
        encode_args((
            organization_id.to_owned(),
            value_id.to_owned(),
            "independent review".to_owned(),
            key.to_owned(),
        ))
        .unwrap(),
    )
    .expect("verify metric");
}

fn reject_metric(
    pic: &PocketIc,
    core: Principal,
    reviewer: Principal,
    organization_id: &str,
    value_id: &str,
    key: &str,
) {
    update::<Result<MetricValue, CoreError>>(
        pic,
        core,
        reviewer,
        "reject_metric_value",
        encode_args((
            organization_id.to_owned(),
            value_id.to_owned(),
            "excluded".to_owned(),
            key.to_owned(),
        ))
        .unwrap(),
    )
    .expect("reject metric");
}

fn loss_request(
    organization_id: &str,
    location_id: &str,
    net_harvest: u64,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
) -> MetricComputationRequest {
    MetricComputationRequest {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        metric_key: "loss_rate_pct".to_owned(),
        formula_version: 1,
        period_start_ns,
        period_end_ns,
        input: MetricInput {
            payload: MetricInputPayload::LossRate(LossRateInput {
                gross_harvest: 1_500,
                net_harvest,
            }),
            source_records: vec![SourceRecordRef {
                kind: "harvest_event".to_owned(),
                id: "harvest-1".to_owned(),
            }],
        },
        public_consent: true,
        public_summary: Some("Public loss rate".to_owned()),
    }
}

fn fty_request(
    organization_id: &str,
    location_id: &str,
    published: u64,
) -> MetricComputationRequest {
    MetricComputationRequest {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        metric_key: "first_time_through_yield_pct".to_owned(),
        formula_version: 1,
        period_start_ns: None,
        period_end_ns: None,
        input: MetricInput {
            payload: MetricInputPayload::FirstTimeThroughYield(FirstTimeThroughYieldInput {
                published,
                published_without_rejection: 0,
            }),
            source_records: vec![],
        },
        public_consent: true,
        public_summary: Some("Public first-time-through".to_owned()),
    }
}

#[allow(clippy::too_many_arguments)]
fn entry_json(
    value_id: &str,
    metric_key: &str,
    formula_version: u32,
    value: Option<i64>,
    unit: &str,
    scale: u8,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
    input_digest: &str,
) -> String {
    let value = value
        .map(|value| format!("\"{value}\""))
        .unwrap_or_else(|| "null".to_owned());
    let period_start_ns = period_start_ns
        .map(|value| value.to_string())
        .unwrap_or_else(|| "null".to_owned());
    let period_end_ns = period_end_ns
        .map(|value| value.to_string())
        .unwrap_or_else(|| "null".to_owned());
    format!(
        "{{\"value_id\":\"{value_id}\",\"metric_key\":\"{metric_key}\",\"formula_version\":{formula_version},\"value\":{value},\"unit\":\"{unit}\",\"scale\":{scale},\"period_start_ns\":{period_start_ns},\"period_end_ns\":{period_end_ns},\"input_digest\":\"{input_digest}\",\"status\":\"verified\"}}"
    )
}

#[allow(clippy::too_many_arguments)]
fn expected_digests(
    organization_id: &str,
    location_id: &str,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
    entries: &[String],
) -> (String, String) {
    let period_start_ns = period_start_ns
        .map(|value| value.to_string())
        .unwrap_or_else(|| "null".to_owned());
    let period_end_ns = period_end_ns
        .map(|value| value.to_string())
        .unwrap_or_else(|| "null".to_owned());
    let entries = entries.join(",");
    let payload = format!(
        "{{\"schema\":\"metrics_summary.v1\",\"organization_id\":\"{organization_id}\",\"location_id\":\"{location_id}\",\"period_start_ns\":{period_start_ns},\"period_end_ns\":{period_end_ns},\"source_entry_limit\":512,\"entries\":[{entries}]}}"
    );
    let source = format!(
        "{{\"schema\":\"metrics_summary_source.v1\",\"organization_id\":\"{organization_id}\",\"location_id\":\"{location_id}\",\"period_start_ns\":{period_start_ns},\"period_end_ns\":{period_end_ns},\"source_method\":\"analytics_metric_values_summary\",\"source_entry_limit\":512,\"entries\":[{entries}]}}"
    );
    (
        sha256_hex(payload.as_bytes()),
        sha256_hex(source.as_bytes()),
    )
}

#[test]
fn metric_values_summary_reporting_enforces_scope_visibility_metadata_replay_and_upgrade() {
    let pic = new_pocket_ic();
    let core = install(&pic, wasm_from("KOKONUT_CORE_WASM", "kokonut_core.wasm"));
    let analytics = install(
        &pic,
        wasm_from("KOKONUT_ANALYTICS_WASM", "kokonut_analytics_canister.wasm"),
    );
    let owner = user(b"metric-summary-owner");
    let member = user(b"metric-summary-member");
    let outsider = user(b"metric-summary-outsider");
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
    let organization = create_organization(&pic, core, owner, "Kokonut Adelphi", "metric-org-1");
    let other_organization =
        create_organization(&pic, core, outsider, "Foreign Farm", "metric-org-2");
    let location = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "adelphi-north",
        "metric-location-1",
    );
    let south = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "adelphi-south",
        "metric-location-2",
    );
    let other_location = create_location(
        &pic,
        core,
        outsider,
        &other_organization.id,
        "foreign-north",
        "metric-location-3",
    );
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "metric-member-1",
    );
    register_definition(
        &pic,
        core,
        owner,
        MetricDefinition {
            metric_key: "loss_rate_pct".to_owned(),
            version: 1,
            formula: FormulaId::LossRatePct,
            display_name: "Loss rate".to_owned(),
            unit: MetricUnit::Percent,
            scale: 2,
            active: true,
        },
    );
    register_definition(
        &pic,
        core,
        owner,
        MetricDefinition {
            metric_key: "first_time_through_yield_pct".to_owned(),
            version: 1,
            formula: FormulaId::FirstTimeThroughYieldPct,
            display_name: "First-time-through yield".to_owned(),
            unit: MetricUnit::Percent,
            scale: 2,
            active: true,
        },
    );
    let loss = compute_metric(
        &pic,
        core,
        owner,
        loss_request(&organization.id, &location.id, 500, Some(1), Some(2)),
        "metric-loss-compute",
    );
    verify_metric(
        &pic,
        core,
        member,
        &organization.id,
        &loss.id,
        "metric-loss-verify",
    );
    let null_value = compute_metric(
        &pic,
        core,
        owner,
        fty_request(&organization.id, &location.id, 0),
        "metric-fty-compute",
    );
    assert_eq!(null_value.value, None);
    verify_metric(
        &pic,
        core,
        member,
        &organization.id,
        &null_value.id,
        "metric-fty-verify",
    );
    let draft = compute_metric(
        &pic,
        core,
        owner,
        loss_request(&organization.id, &location.id, 600, Some(1), Some(2)),
        "metric-draft-compute",
    );
    let south_value = compute_metric(
        &pic,
        core,
        owner,
        loss_request(&organization.id, &south.id, 700, Some(1), Some(2)),
        "metric-south-compute",
    );
    verify_metric(
        &pic,
        core,
        member,
        &organization.id,
        &south_value.id,
        "metric-south-verify",
    );
    let rejected = compute_metric(
        &pic,
        core,
        owner,
        loss_request(&organization.id, &location.id, 800, Some(1), Some(2)),
        "metric-rejected-compute",
    );
    reject_metric(
        &pic,
        core,
        member,
        &organization.id,
        &rejected.id,
        "metric-rejected-reject",
    );
    assert_eq!(draft.status, MetricValueStatus::Draft);
    assert_eq!(loss.id, "metric-0000000000000000");
    assert_eq!(null_value.id, "metric-0000000000000001");

    assert_eq!(
        update::<Result<Vec<String>, CoreError>>(
            &pic,
            core,
            owner,
            "analytics_metric_values_summary",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<u64>,
                None::<u64>,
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
            "analytics_metric_values_summary",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<u64>,
                None::<u64>,
                outsider,
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let all_input = MetricValuesSummaryInput {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        period_start_ns: None,
        period_end_ns: None,
        visibility: Some(ProjectionVisibility::Private),
        public_summary: None,
        public_consent: Some(false),
    };
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_metric_values_summary",
            encode_args((
                MetricValuesSummaryInput {
                    visibility: Some(ProjectionVisibility::Public),
                    public_summary: Some("missing consent".to_owned()),
                    public_consent: Some(false),
                    ..all_input.clone()
                },
                "metric-summary-visibility-bad-public".to_owned()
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
            "analytics_create_metric_values_summary",
            encode_args((all_input.clone(), "metric-summary-member".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            outsider,
            "analytics_create_metric_values_summary",
            encode_args((all_input.clone(), "metric-summary-outsider".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    let scope_json = format!(
        "{{\"schema\":\"metrics_summary_scope.v1\",\"organization_id\":\"{}\",\"location_id\":\"{}\",\"period_start_ns\":null,\"period_end_ns\":null}}",
        organization.id, location.id
    );
    let expected_key = format!("metrics-summary-v1:{}", sha256_hex(scope_json.as_bytes()));
    assert_eq!(expected_key.len(), 83);
    let projection = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_metric_values_summary",
        encode_args((all_input.clone(), "metric-summary-create-1".to_owned())).unwrap(),
    )
    .expect("owner creates metrics summary");
    assert_eq!(projection.projection_key, expected_key);
    assert_eq!(projection.kind, ProjectionKind::VerifiedMetricValuesSummary);
    assert_eq!(projection.visibility, ProjectionVisibility::Private);
    assert_eq!(projection.status, ProjectionStatus::Draft);
    assert_eq!(projection.public_summary, None);
    assert!(!projection.public_consent);
    let loss_entry = entry_json(
        &loss.id,
        &loss.metric_key,
        loss.formula_version,
        loss.value,
        "percent",
        loss.scale,
        loss.period_start_ns,
        loss.period_end_ns,
        &loss.input_digest,
    );
    let fty_entry = entry_json(
        &null_value.id,
        &null_value.metric_key,
        null_value.formula_version,
        null_value.value,
        "percent",
        null_value.scale,
        null_value.period_start_ns,
        null_value.period_end_ns,
        &null_value.input_digest,
    );
    let (payload_digest, source_digest) = expected_digests(
        &organization.id,
        &location.id,
        None,
        None,
        &[loss_entry.clone(), fty_entry.clone()],
    );
    assert_eq!(projection.payload_digest, payload_digest);
    assert_eq!(projection.source_digest, source_digest);
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_metric_values_summary",
            encode_args((all_input.clone(), "metric-summary-create-1".to_owned())).unwrap(),
        )
        .expect("exact replay"),
        projection
    );
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_metric_values_summary",
            encode_args((
                MetricValuesSummaryInput {
                    period_start_ns: Some(1),
                    period_end_ns: Some(2),
                    visibility: Some(ProjectionVisibility::Private),
                    public_summary: None,
                    public_consent: Some(false),
                    ..all_input.clone()
                },
                "metric-summary-create-1".to_owned()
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
            "analytics_create_metric_values_summary",
            encode_args((all_input.clone(), "metric-summary-duplicate".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::AlreadyExists)
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_metric_values_summary",
            encode_args((
                MetricValuesSummaryInput {
                    period_start_ns: Some(5),
                    period_end_ns: Some(4),
                    visibility: Some(ProjectionVisibility::Private),
                    public_summary: None,
                    public_consent: Some(false),
                    ..all_input.clone()
                },
                "metric-summary-bad-period".to_owned()
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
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
                    projection_key: "generic-metrics-summary-forbidden".to_owned(),
                    kind: ProjectionKind::VerifiedMetricValuesSummary,
                    visibility: ProjectionVisibility::Private,
                    source_digest: projection.source_digest.clone(),
                    payload_digest: projection.payload_digest.clone(),
                    public_summary: None,
                    public_consent: false,
                },
                "metric-summary-generic-create".to_owned()
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));

    let null_period_input = MetricValuesSummaryInput {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        period_start_ns: Some(3),
        period_end_ns: Some(4),
        visibility: Some(ProjectionVisibility::Private),
        public_summary: None,
        public_consent: Some(false),
    };
    let null_period_projection = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_metric_values_summary",
        encode_args((null_period_input, "metric-summary-null-period".to_owned())).unwrap(),
    )
    .expect("null metric period treated as unbounded");
    let (null_payload_digest, null_source_digest) = expected_digests(
        &organization.id,
        &location.id,
        Some(3),
        Some(4),
        &[fty_entry],
    );
    assert_eq!(null_period_projection.payload_digest, null_payload_digest);
    assert_eq!(null_period_projection.source_digest, null_source_digest);
    assert_ne!(
        null_period_projection.projection_key,
        projection.projection_key
    );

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
            "metric-summary-verify-1".to_owned(),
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
            "metric-summary-publish-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member publishes private summary");
    assert_left_private(
        &pic,
        analytics,
        outsider,
        &organization.id,
        &projection.projection_key,
    );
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
                snapshot_key: "metric-summary-snapshot-1".to_owned(),
                projection_key: projection.projection_key.clone(),
                report_digest: projection.payload_digest.clone(),
            },
            "metric-summary-snapshot-key".to_owned(),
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
                    snapshot_key: "metric-summary-snapshot-bad".to_owned(),
                    projection_key: projection.projection_key.clone(),
                    report_digest: projection.source_digest.clone(),
                },
                "metric-summary-snapshot-bad-key".to_owned(),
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
                manifest_key: "metric-summary-export-1".to_owned(),
                projection_key: projection.projection_key.clone(),
                format: ExportFormat::Json,
                content_digest: projection.payload_digest.clone(),
                record_count: 1,
            },
            "metric-summary-export-key".to_owned(),
        ))
        .unwrap(),
    )
    .expect("metadata-only Json export manifest");
    assert_eq!(manifest.content_digest, projection.payload_digest);
    assert_eq!(manifest.record_count, 1);
    for (manifest_key, format, record_count) in [
        ("metric-summary-export-csv", ExportFormat::Csv, 1),
        ("metric-summary-export-two", ExportFormat::Json, 2),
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
        page_one[0].projection_key == null_period_projection.projection_key
            || page_two[0].projection_key == null_period_projection.projection_key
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
        "analytics_metric_values_summary_created",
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
        .expect("metrics summary projection survives upgrade"),
        published
    );
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_metric_values_summary",
            encode_args((all_input, "metric-summary-create-1".to_owned())).unwrap(),
        )
        .expect("metrics summary receipt survives upgrade"),
        projection
    );
}

fn assert_left_private(
    pic: &PocketIc,
    analytics: Principal,
    caller: Principal,
    organization_id: &str,
    projection_key: &str,
) {
    assert!(query::<Option<PublicProjection>>(
        pic,
        analytics,
        caller,
        "analytics_public_projection",
        encode_args((organization_id.to_owned(), projection_key.to_owned())).unwrap(),
    )
    .is_none());
}
