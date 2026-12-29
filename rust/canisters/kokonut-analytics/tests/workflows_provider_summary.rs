//! PocketIC coverage for the bounded Workflow outbox and Provider operations
//! summary reporting slices: canonical digests, org/location scoping,
//! Private-only visibility, org-scoped projection reads/snapshots/exports,
//! replay/metadata gates, single/dual trust configuration and upgrade
//! persistence.

use std::path::PathBuf;
use std::time::Duration;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_analytics::{
    ExportFormat, ExportManifest, Projection, ProjectionKind, ProjectionStatus,
    ProjectionVisibility, PublicProjection, ReportSnapshot,
};
use kokonut_analytics_canister::{
    AnalyticsAuditPage, AnalyticsCanisterError, ExportManifestInput, ProjectionInput,
    ProviderOperationsSummaryInput, SnapshotInput, WorkflowOutboxSummaryInput,
};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    CoreError, Membership, MembershipRole, Organization, Profile, WorkflowOutboxPage,
    WorkflowSchedulePage,
};
use kokonut_identity::observation::sha256_hex;
use kokonut_provider_canister::{
    ProviderCanisterError, ProviderConfigInput, ProviderConfigRecord, ProviderDispositionInput,
    ProviderRequestInput, ProviderRequestRecord,
};
use kokonut_workflow::adapter::{AdapterDeliveryState, HumanDisposition};
use kokonut_workflow::provider::{
    ProviderConfig, ProviderKind, ProviderOperation, ProviderRequest,
};
use kokonut_workflow::provider_sandbox::{HttpMethod, ProviderRequestSpec};
use kokonut_workflow::{OutboxEvent, WorkflowRun};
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
            "cannot read the wasm at {}: {error}\nBuild it first with:\n  cargo build --release --target wasm32-unknown-unknown -p kokonut_core -p kokonut_provider_canister -p kokonut_analytics_canister",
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
    Provider,
}

#[derive(candid::CandidType)]
struct GovernanceWorkflowScheduleInput {
    run_id: String,
    definition_id: String,
    due_at_ns: u64,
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

fn schedule_entry_json(run: &WorkflowRun) -> String {
    let lease = run
        .lease
        .as_ref()
        .map(|lease| lease.expires_at_ns.to_string())
        .unwrap_or_else(|| "null".to_owned());
    format!(
        "{{\"run_id\":\"{}\",\"definition_id\":\"{}\",\"due_at_ns\":{},\"attempts\":{},\"status\":\"{}\",\"lease_expires_at_ns\":{},\"created_at_ns\":{},\"updated_at_ns\":{}}}",
        run.run_id,
        run.definition_id,
        run.due_at_ns,
        run.attempts,
        run.status.as_str(),
        lease,
        run.created_at_ns,
        run.updated_at_ns
    )
}

fn outbox_event_json(event: &OutboxEvent) -> String {
    let opt = |value: &Option<String>| match value {
        Some(value) => format!("\"{value}\""),
        None => "null".to_owned(),
    };
    let opt_num = |value: Option<u64>| match value {
        Some(value) => value.to_string(),
        None => "null".to_owned(),
    };
    format!(
        "{{\"event_id\":\"{}\",\"idempotency_key\":\"{}\",\"schema_version\":{},\"payload_digest\":\"{}\",\"originating_workflow\":{},\"status\":\"{}\",\"attempts\":{},\"max_attempts\":{},\"due_at_ns\":{},\"poisoned\":{},\"lease_expires_at_ns\":{},\"created_at_ns\":{},\"updated_at_ns\":{},\"delivered_at_ns\":{},\"source_table\":{},\"source_id\":{}}}",
        event.event_id,
        event.idempotency_key,
        event.schema_version,
        event.payload_digest,
        opt(&event.originating_workflow),
        event.status.as_str(),
        event.attempts,
        event.retry_policy.max_attempts(),
        event.due_at_ns,
        if event.poisoned { "true" } else { "false" },
        opt_num(event.lease.as_ref().map(|lease| lease.expires_at_ns)),
        event.created_at_ns,
        event.updated_at_ns,
        opt_num(event.delivered_at_ns),
        opt(&event.source_table),
        opt(&event.source_id)
    )
}

fn expected_workflow_digests(
    organization_id: &str,
    schedules: &[String],
    outbox: &[String],
) -> (String, String) {
    let schedules = schedules.join(",");
    let outbox = outbox.join(",");
    let payload = format!(
        "{{\"schema\":\"workflows_outbox.v1\",\"organization_id\":\"{organization_id}\",\"source_entry_limit\":512,\"schedules\":[{schedules}],\"outbox\":[{outbox}]}}"
    );
    let source = format!(
        "{{\"schema\":\"workflows_outbox_source.v1\",\"organization_id\":\"{organization_id}\",\"source_method\":\"analytics_workflow_outbox_summary\",\"source_entry_limit\":512,\"schedules\":[{schedules}],\"outbox\":[{outbox}]}}"
    );
    (
        sha256_hex(payload.as_bytes()),
        sha256_hex(source.as_bytes()),
    )
}

fn config_entry_json(record: &ProviderConfigRecord) -> String {
    format!(
        "{{\"provider_id\":\"{}\",\"kind\":\"{}\",\"enabled\":{},\"max_payload_bytes\":{},\"timeout_seconds\":{},\"created_at_ns\":{},\"updated_at_ns\":{}}}",
        record.config.provider_id,
        record.config.kind.as_str(),
        if record.config.enabled { "true" } else { "false" },
        record.config.max_payload_bytes,
        record.config.timeout_seconds,
        record.created_at_ns,
        record.updated_at_ns
    )
}

fn request_entry_json(record: &ProviderRequestRecord) -> String {
    let operation = match record.request.operation {
        ProviderOperation::Deliver => "deliver",
        ProviderOperation::Query => "query",
    };
    let retry = match record.retry_decision {
        kokonut_workflow::provider_sandbox::ProviderRetryDecision::Retry => "retry",
        kokonut_workflow::provider_sandbox::ProviderRetryDecision::NoRetry => "no_retry",
        kokonut_workflow::provider_sandbox::ProviderRetryDecision::Human => "human",
    };
    let review = match &record.human_review {
        Some(review) => format!("\"{}\"", review.disposition.as_str()),
        None => "null".to_owned(),
    };
    let reviewed_at = match &record.human_review {
        Some(review) => review.reviewed_at_ns.to_string(),
        None => "null".to_owned(),
    };
    format!(
        "{{\"provider_id\":\"{}\",\"request_idempotency_key\":\"{}\",\"operation\":\"{}\",\"payload_digest\":\"{}\",\"payload_bytes\":{},\"state\":\"{}\",\"reconciliation_result\":\"{}\",\"human_disposition\":\"{}\",\"retry_decision\":\"{}\",\"human_review_disposition\":{},\"reviewed_at_ns\":{},\"recorded_at_ns\":{},\"observed_at_ns\":{}}}",
        record.request.provider_id,
        record.request.idempotency_key,
        operation,
        record.request.payload_digest,
        record.request.payload_bytes,
        record.response.provider_response.state.as_str(),
        record.response.provider_response.reconciliation_result.as_str(),
        record.response.provider_response.human_disposition.as_str(),
        retry,
        review,
        reviewed_at,
        record.recorded_at_ns,
        record.response.provider_response.observed_at_ns
    )
}

fn expected_provider_digests(
    organization_id: &str,
    location_id: &str,
    configs: &[String],
    requests: &[String],
) -> (String, String) {
    let configs = configs.join(",");
    let requests = requests.join(",");
    let payload = format!(
        "{{\"schema\":\"provider_operations.v1\",\"organization_id\":\"{organization_id}\",\"location_id\":\"{location_id}\",\"source_entry_limit\":512,\"configs\":[{configs}],\"requests\":[{requests}]}}"
    );
    let source = format!(
        "{{\"schema\":\"provider_operations_source.v1\",\"organization_id\":\"{organization_id}\",\"location_id\":\"{location_id}\",\"source_method\":\"provider_analytics_operations_summary\",\"source_entry_limit\":512,\"configs\":[{configs}],\"requests\":[{requests}]}}"
    );
    (
        sha256_hex(payload.as_bytes()),
        sha256_hex(source.as_bytes()),
    )
}

#[test]
fn workflow_outbox_summary_reporting_enforces_scope_visibility_metadata_replay_and_upgrade() {
    let pic = new_pocket_ic();
    let core = install(&pic, wasm_from("KOKONUT_CORE_WASM", "kokonut_core.wasm"));
    let analytics = install(
        &pic,
        wasm_from("KOKONUT_ANALYTICS_WASM", "kokonut_analytics_canister.wasm"),
    );
    let owner = user(b"workflow-summary-owner");
    let member = user(b"workflow-summary-member");
    let outsider = user(b"workflow-summary-outsider");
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
    let organization = create_organization(&pic, core, owner, "Kokonut Adelphi", "wf-org-1");
    let _other_organization = create_organization(&pic, core, outsider, "Foreign Farm", "wf-org-2");
    let owner_other_organization = create_organization(&pic, core, owner, "Owner Farm", "wf-org-3");
    let location = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "adelphi-north",
        "wf-location-1",
    );
    add_member(&pic, core, owner, &organization.id, member, "wf-member-1");
    let now = pic.get_time().as_nanos_since_unix_epoch();
    for (run_id, definition_id, delta) in [
        ("run-2", "definition-2", 100_000_000_000u64),
        ("run-1", "definition-1", 1_000_000_000u64),
    ] {
        update::<Result<WorkflowRun, CoreError>>(
            &pic,
            core,
            owner,
            "schedule_workflow_run",
            encode_args((
                organization.id.clone(),
                GovernanceWorkflowScheduleInput {
                    run_id: run_id.to_owned(),
                    definition_id: definition_id.to_owned(),
                    due_at_ns: now + delta,
                },
                format!("wf-schedule-{run_id}"),
            ))
            .unwrap(),
        )
        .expect("schedule workflow run");
    }
    pic.advance_time(Duration::from_nanos(1_500_000_000));
    pic.tick();
    let _claimed = update::<Result<Vec<OutboxEvent>, CoreError>>(
        &pic,
        core,
        owner,
        "claim_workflow_outbox",
        encode_args((
            organization.id.clone(),
            "worker-1".to_owned(),
            "token-1".to_owned(),
            1_000_000_000u64,
            Some(10u16),
        ))
        .unwrap(),
    )
    .expect("claim workflow outbox");
    let event_id = "workflow_run_run-1".to_owned();
    let _delivered = update::<Result<OutboxEvent, CoreError>>(
        &pic,
        core,
        owner,
        "mark_workflow_outbox_delivered",
        encode_args((
            organization.id.clone(),
            event_id.clone(),
            "worker-1".to_owned(),
            "token-1".to_owned(),
            "wf-deliver-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("mark delivered");
    let schedules_page = query::<Result<WorkflowSchedulePage, CoreError>>(
        &pic,
        core,
        owner,
        "list_workflow_schedules",
        encode_args((organization.id.clone(), None::<String>, Some(10u16))).unwrap(),
    )
    .expect("list schedules");
    let outbox_page = query::<Result<WorkflowOutboxPage, CoreError>>(
        &pic,
        core,
        owner,
        "list_workflow_outbox",
        encode_args((organization.id.clone(), None::<String>, Some(10u16))).unwrap(),
    )
    .expect("list outbox");
    assert_eq!(schedules_page.entries.len(), 2);
    assert_eq!(outbox_page.entries.len(), 1);
    let mut schedule_entries = schedules_page
        .entries
        .iter()
        .map(schedule_entry_json)
        .collect::<Vec<_>>();
    schedule_entries.sort();
    let outbox_entries = outbox_page
        .entries
        .iter()
        .map(outbox_event_json)
        .collect::<Vec<_>>();

    assert!(matches!(
        update::<Result<Vec<String>, CoreError>>(
            &pic,
            core,
            owner,
            "analytics_workflow_outbox_summary",
            encode_args((organization.id.clone(), owner)).unwrap(),
        ),
        Err(CoreError::NotFound)
    ));
    assert!(matches!(
        update::<Result<Vec<String>, CoreError>>(
            &pic,
            core,
            analytics,
            "analytics_workflow_outbox_summary",
            encode_args((organization.id.clone(), outsider)).unwrap(),
        ),
        Err(CoreError::NotFound)
    ));
    let input = WorkflowOutboxSummaryInput {
        organization_id: organization.id.clone(),
        visibility: Some(ProjectionVisibility::Private),
        public_summary: None,
        public_consent: Some(false),
    };
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_workflow_outbox_summary",
            encode_args((
                WorkflowOutboxSummaryInput {
                    visibility: Some(ProjectionVisibility::Public),
                    public_summary: Some("missing consent".to_owned()),
                    public_consent: Some(false),
                    ..input.clone()
                },
                "wf-summary-visibility-bad-public".to_owned()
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
            "analytics_create_workflow_outbox_summary",
            encode_args((input.clone(), "wf-summary-member".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            outsider,
            "analytics_create_workflow_outbox_summary",
            encode_args((input.clone(), "wf-summary-outsider".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    let scope_json = format!(
        "{{\"schema\":\"workflows_outbox_scope.v1\",\"organization_id\":\"{}\"}}",
        organization.id
    );
    let expected_key = format!("workflows-outbox-v1:{}", sha256_hex(scope_json.as_bytes()));
    assert_eq!(expected_key.len(), 84);
    let projection = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_workflow_outbox_summary",
        encode_args((input.clone(), "wf-summary-create-1".to_owned())).unwrap(),
    )
    .expect("owner creates workflow summary");
    assert_eq!(projection.projection_key, expected_key);
    assert_eq!(projection.kind, ProjectionKind::WorkflowOutboxSummary);
    assert_eq!(projection.location_id, None);
    assert_eq!(projection.visibility, ProjectionVisibility::Private);
    assert_eq!(projection.status, ProjectionStatus::Draft);
    let (payload_digest, source_digest) =
        expected_workflow_digests(&organization.id, &schedule_entries, &outbox_entries);
    assert_eq!(projection.payload_digest, payload_digest);
    assert_eq!(projection.source_digest, source_digest);
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_workflow_outbox_summary",
            encode_args((input.clone(), "wf-summary-create-1".to_owned())).unwrap(),
        )
        .expect("exact replay"),
        projection
    );
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_workflow_outbox_summary",
            encode_args((input.clone(), "wf-summary-duplicate".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::AlreadyExists)
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_workflow_outbox_summary",
            encode_args((
                WorkflowOutboxSummaryInput {
                    organization_id: owner_other_organization.id.clone(),
                    visibility: Some(ProjectionVisibility::Private),
                    public_summary: None,
                    public_consent: Some(false),
                },
                "wf-summary-create-1".to_owned()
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
            "analytics_create_projection",
            encode_args((
                ProjectionInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    projection_key: "generic-workflow-summary-forbidden".to_owned(),
                    kind: ProjectionKind::WorkflowOutboxSummary,
                    visibility: ProjectionVisibility::Private,
                    source_digest: projection.source_digest.clone(),
                    payload_digest: projection.payload_digest.clone(),
                    public_summary: None,
                    public_consent: false,
                },
                "wf-summary-generic-create".to_owned()
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_get_projection",
            encode_args((
                organization.id.clone(),
                "organization-scope".to_owned(),
                projection.projection_key.clone(),
            ))
            .unwrap(),
        )
        .expect("member reads org-scoped private summary"),
        projection
    );
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            outsider,
            "analytics_get_projection",
            encode_args((
                organization.id.clone(),
                "organization-scope".to_owned(),
                projection.projection_key.clone(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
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
            "wf-summary-verify-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member verifies org-scoped summary");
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
            "wf-summary-publish-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member publishes org-scoped private summary");
    assert!(query::<Option<PublicProjection>>(
        &pic,
        analytics,
        outsider,
        "analytics_public_projection",
        encode_args((organization.id.clone(), projection.projection_key.clone())).unwrap(),
    )
    .is_none());
    let snapshot = update::<ApiResult<ReportSnapshot>>(
        &pic,
        analytics,
        owner,
        "analytics_create_snapshot",
        encode_args((
            SnapshotInput {
                organization_id: organization.id.clone(),
                snapshot_key: "wf-summary-snapshot-1".to_owned(),
                projection_key: projection.projection_key.clone(),
                report_digest: projection.payload_digest.clone(),
            },
            "wf-summary-snapshot-key".to_owned(),
        ))
        .unwrap(),
    )
    .expect("org-scoped snapshot matches payload digest");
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
                    snapshot_key: "wf-summary-snapshot-bad".to_owned(),
                    projection_key: projection.projection_key.clone(),
                    report_digest: projection.source_digest.clone(),
                },
                "wf-summary-snapshot-bad-key".to_owned(),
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
                manifest_key: "wf-summary-export-1".to_owned(),
                projection_key: projection.projection_key.clone(),
                format: ExportFormat::Json,
                content_digest: projection.payload_digest.clone(),
                record_count: 1,
            },
            "wf-summary-export-key".to_owned(),
        ))
        .unwrap(),
    )
    .expect("org-scoped metadata-only export");
    assert_eq!(manifest.record_count, 1);
    assert!(matches!(
        update::<ApiResult<ExportManifest>>(
            &pic,
            analytics,
            owner,
            "analytics_create_export_manifest",
            encode_args((
                ExportManifestInput {
                    organization_id: organization.id.clone(),
                    manifest_key: "wf-summary-export-csv".to_owned(),
                    projection_key: projection.projection_key.clone(),
                    format: ExportFormat::Csv,
                    content_digest: projection.payload_digest.clone(),
                    record_count: 1,
                },
                "wf-summary-export-csv-key".to_owned(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));
    assert_eq!(
        update::<ApiResult<Vec<ReportSnapshot>>>(
            &pic,
            analytics,
            member,
            "analytics_list_snapshots",
            encode_args((
                organization.id.clone(),
                projection.projection_key.clone(),
                None::<String>,
                Some(10u16),
            ))
            .unwrap(),
        )
        .expect("member lists org-scoped snapshots"),
        vec![snapshot]
    );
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
        .expect("member lists org-scoped exports"),
        vec![manifest]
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
        "analytics_workflow_outbox_summary_created",
        "analytics_projection_verified",
        "analytics_projection_published",
        "analytics_snapshot_created",
        "analytics_export_manifest_created",
    ] {
        assert!(audit.entries.iter().any(|entry| entry.action == action));
    }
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
                "organization-scope".to_owned(),
                projection.projection_key.clone(),
            ))
            .unwrap(),
        )
        .expect("workflow summary survives upgrade"),
        published
    );
}

#[allow(clippy::too_many_arguments)]
fn register_provider_config(
    pic: &PocketIc,
    provider: Principal,
    owner: Principal,
    organization_id: &str,
    location_id: &str,
    provider_id: &str,
    kind: ProviderKind,
    enabled: bool,
    key: &str,
) {
    let config = ProviderConfig {
        provider_id: provider_id.to_owned(),
        kind,
        enabled,
        endpoint_ref: format!("endpoint-{provider_id}"),
        credential_ref: None,
        max_payload_bytes: 4096,
        timeout_seconds: 30,
        source_record: format!("source-{provider_id}"),
        source_version: 1,
    };
    update::<Result<ProviderConfigRecord, ProviderCanisterError>>(
        pic,
        provider,
        owner,
        "provider_register_config",
        encode_args((
            ProviderConfigInput {
                organization_id: organization_id.to_owned(),
                location_id: location_id.to_owned(),
                config,
            },
            key.to_owned(),
        ))
        .unwrap(),
    )
    .expect("register provider config");
}

#[allow(clippy::too_many_arguments)]
fn submit_provider_request(
    pic: &PocketIc,
    provider: Principal,
    caller: Principal,
    organization_id: &str,
    location_id: &str,
    provider_id: &str,
    request_key: &str,
    body_digest: &str,
    payload_digest: &str,
    outcome: AdapterDeliveryState,
    key: &str,
) {
    let request = ProviderRequest {
        provider_id: provider_id.to_owned(),
        operation: ProviderOperation::Deliver,
        tenant_scope: organization_id.to_owned(),
        idempotency_key: request_key.to_owned(),
        source_record: format!("source-{provider_id}"),
        source_version: 1,
        payload_digest: payload_digest.to_owned(),
        payload_bytes: 512,
        credential_ref: None,
    };
    let spec = ProviderRequestSpec {
        method: HttpMethod::Post,
        path: "/v1/deliver".to_owned(),
        header_names: vec!["x-test".to_owned()],
        body_digest: body_digest.to_owned(),
    };
    update::<Result<ProviderRequestRecord, ProviderCanisterError>>(
        pic,
        provider,
        caller,
        "provider_submit_request",
        encode_args((
            ProviderRequestInput {
                organization_id: organization_id.to_owned(),
                location_id: location_id.to_owned(),
                request,
                request_spec: spec,
                outcome,
            },
            key.to_owned(),
        ))
        .unwrap(),
    )
    .expect("submit provider request");
}

#[test]
fn provider_operations_summary_reporting_enforces_scope_visibility_metadata_replay_and_upgrade() {
    let pic = new_pocket_ic();
    let core = install(&pic, wasm_from("KOKONUT_CORE_WASM", "kokonut_core.wasm"));
    let provider = install(
        &pic,
        wasm_from("KOKONUT_PROVIDER_WASM", "kokonut_provider_canister.wasm"),
    );
    let analytics = install(
        &pic,
        wasm_from("KOKONUT_ANALYTICS_WASM", "kokonut_analytics_canister.wasm"),
    );
    let owner = user(b"provider-summary-owner");
    let member = user(b"provider-summary-member");
    let outsider = user(b"provider-summary-outsider");
    set_controller(&pic, core, owner);
    set_controller(&pic, provider, owner);
    set_controller(&pic, analytics, owner);
    update::<Result<Principal, CoreError>>(
        &pic,
        core,
        owner,
        "configure_integration_canister",
        encode_args((IntegrationDomain::Provider, provider)).unwrap(),
    )
    .expect("core trusts provider");
    update::<Result<Principal, CoreError>>(
        &pic,
        core,
        owner,
        "configure_integration_canister",
        encode_args((IntegrationDomain::Analytics, analytics)).unwrap(),
    )
    .expect("core trusts analytics");
    update::<Result<Principal, ProviderCanisterError>>(
        &pic,
        provider,
        owner,
        "provider_configure_core_canister",
        encode_args((core,)).unwrap(),
    )
    .expect("provider trusts core");
    assert!(matches!(
        update::<Result<Principal, ProviderCanisterError>>(
            &pic,
            provider,
            member,
            "provider_configure_analytics_canister",
            encode_args((analytics,)).unwrap(),
        ),
        Err(ProviderCanisterError::NotFound)
    ));
    update::<Result<Principal, ProviderCanisterError>>(
        &pic,
        provider,
        owner,
        "provider_configure_analytics_canister",
        encode_args((analytics,)).unwrap(),
    )
    .expect("provider trusts analytics");
    assert_eq!(
        query::<Result<Principal, ProviderCanisterError>>(
            &pic,
            provider,
            owner,
            "provider_analytics_canister",
            encode_args(()).unwrap(),
        )
        .expect("controller reads provider analytics principal"),
        analytics
    );
    assert!(matches!(
        update::<ApiResult<Principal>>(
            &pic,
            analytics,
            member,
            "analytics_configure_provider_canister",
            encode_args((provider,)).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    assert_eq!(
        update::<ApiResult<Principal>>(
            &pic,
            analytics,
            owner,
            "analytics_configure_provider_canister",
            encode_args((provider,)).unwrap(),
        )
        .expect("analytics trusts provider"),
        provider
    );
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
    let organization = create_organization(&pic, core, owner, "Kokonut Adelphi", "prov-org-1");
    let other_organization =
        create_organization(&pic, core, outsider, "Foreign Farm", "prov-org-2");
    let location = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "adelphi-north",
        "prov-location-1",
    );
    let south = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "adelphi-south",
        "prov-location-3",
    );
    let other_location = create_location(
        &pic,
        core,
        outsider,
        &other_organization.id,
        "foreign-north",
        "prov-location-2",
    );
    add_member(&pic, core, owner, &organization.id, member, "prov-member-1");
    register_provider_config(
        &pic,
        provider,
        owner,
        &organization.id,
        &location.id,
        "provider-2",
        ProviderKind::ChainRead,
        false,
        "provider-config-2",
    );
    register_provider_config(
        &pic,
        provider,
        owner,
        &organization.id,
        &location.id,
        "provider-1",
        ProviderKind::WebhookAlert,
        true,
        "provider-config-1",
    );
    submit_provider_request(
        &pic,
        provider,
        owner,
        &organization.id,
        &location.id,
        "provider-1",
        "request-2",
        &"e".repeat(64),
        &"d".repeat(64),
        AdapterDeliveryState::RequiresHuman,
        "provider-request-2",
    );
    submit_provider_request(
        &pic,
        provider,
        owner,
        &organization.id,
        &location.id,
        "provider-1",
        "request-1",
        &"e".repeat(64),
        &"c".repeat(64),
        AdapterDeliveryState::Confirmed,
        "provider-request-1",
    );
    update::<Result<ProviderRequestRecord, ProviderCanisterError>>(
        &pic,
        provider,
        member,
        "provider_record_disposition",
        encode_args((
            ProviderDispositionInput {
                organization_id: organization.id.clone(),
                location_id: location.id.clone(),
                provider_id: "provider-1".to_owned(),
                request_idempotency_key: "request-2".to_owned(),
                disposition: HumanDisposition::Rejected,
                reason: "no external effect".to_owned(),
            },
            "provider-disposition-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member records independent disposition");
    let configs = update::<Result<Vec<ProviderConfigRecord>, ProviderCanisterError>>(
        &pic,
        provider,
        owner,
        "provider_list_configs",
        encode_args((
            organization.id.clone(),
            location.id.clone(),
            None::<String>,
            Some(10u16),
        ))
        .unwrap(),
    )
    .expect("list configs");
    let requests = update::<Result<Vec<ProviderRequestRecord>, ProviderCanisterError>>(
        &pic,
        provider,
        owner,
        "provider_list_requests",
        encode_args((
            organization.id.clone(),
            location.id.clone(),
            "provider-1".to_owned(),
            None::<String>,
            Some(10u16),
        ))
        .unwrap(),
    )
    .expect("list requests");
    assert_eq!(configs.len(), 2);
    assert_eq!(requests.len(), 2);
    let mut config_entries = configs.iter().map(config_entry_json).collect::<Vec<_>>();
    config_entries.sort();
    let mut request_entries = requests.iter().map(request_entry_json).collect::<Vec<_>>();
    request_entries.sort();

    assert!(matches!(
        update::<Result<Vec<String>, ProviderCanisterError>>(
            &pic,
            provider,
            owner,
            "provider_analytics_operations_summary",
            encode_args((organization.id.clone(), location.id.clone(), owner,)).unwrap(),
        ),
        Err(ProviderCanisterError::NotFound)
    ));
    assert!(matches!(
        update::<Result<Vec<String>, ProviderCanisterError>>(
            &pic,
            provider,
            analytics,
            "provider_analytics_operations_summary",
            encode_args((organization.id.clone(), location.id.clone(), outsider,)).unwrap(),
        ),
        Err(ProviderCanisterError::NotFound)
    ));
    let input = ProviderOperationsSummaryInput {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        visibility: Some(ProjectionVisibility::Private),
        public_summary: None,
        public_consent: Some(false),
    };
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_provider_operations_summary",
            encode_args((
                ProviderOperationsSummaryInput {
                    visibility: Some(ProjectionVisibility::Public),
                    public_summary: Some("missing consent".to_owned()),
                    public_consent: Some(false),
                    ..input.clone()
                },
                "prov-summary-visibility-bad-public".to_owned()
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
            "analytics_create_provider_operations_summary",
            encode_args((input.clone(), "prov-summary-member".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            outsider,
            "analytics_create_provider_operations_summary",
            encode_args((input.clone(), "prov-summary-outsider".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    let scope_json = format!(
        "{{\"schema\":\"provider_operations_scope.v1\",\"organization_id\":\"{}\",\"location_id\":\"{}\"}}",
        organization.id, location.id
    );
    let expected_key = format!(
        "provider-operations-v1:{}",
        sha256_hex(scope_json.as_bytes())
    );
    assert_eq!(expected_key.len(), 87);
    let projection = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_provider_operations_summary",
        encode_args((input.clone(), "prov-summary-create-1".to_owned())).unwrap(),
    )
    .expect("owner creates provider summary");
    assert_eq!(projection.projection_key, expected_key);
    assert_eq!(projection.kind, ProjectionKind::ProviderOperationsSummary);
    assert_eq!(projection.visibility, ProjectionVisibility::Private);
    assert_eq!(projection.status, ProjectionStatus::Draft);
    let (payload_digest, source_digest) = expected_provider_digests(
        &organization.id,
        &location.id,
        &config_entries,
        &request_entries,
    );
    assert_eq!(projection.payload_digest, payload_digest);
    assert_eq!(projection.source_digest, source_digest);
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_provider_operations_summary",
            encode_args((input.clone(), "prov-summary-create-1".to_owned())).unwrap(),
        )
        .expect("exact replay"),
        projection
    );
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_provider_operations_summary",
            encode_args((input.clone(), "prov-summary-duplicate".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::AlreadyExists)
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_provider_operations_summary",
            encode_args((
                ProviderOperationsSummaryInput {
                    organization_id: organization.id.clone(),
                    location_id: south.id.clone(),
                    visibility: Some(ProjectionVisibility::Private),
                    public_summary: None,
                    public_consent: Some(false),
                },
                "prov-summary-create-1".to_owned()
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
            "analytics_create_projection",
            encode_args((
                ProjectionInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    projection_key: "generic-provider-summary-forbidden".to_owned(),
                    kind: ProjectionKind::ProviderOperationsSummary,
                    visibility: ProjectionVisibility::Private,
                    source_digest: projection.source_digest.clone(),
                    payload_digest: projection.payload_digest.clone(),
                    public_summary: None,
                    public_consent: false,
                },
                "prov-summary-generic-create".to_owned()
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
            "prov-summary-verify-1".to_owned(),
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
            "prov-summary-publish-1".to_owned(),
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
            owner,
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
                snapshot_key: "prov-summary-snapshot-1".to_owned(),
                projection_key: projection.projection_key.clone(),
                report_digest: projection.payload_digest.clone(),
            },
            "prov-summary-snapshot-key".to_owned(),
        ))
        .unwrap(),
    )
    .expect("snapshot matches payload digest");
    assert_eq!(snapshot.report_digest, projection.payload_digest);
    let manifest = update::<ApiResult<ExportManifest>>(
        &pic,
        analytics,
        owner,
        "analytics_create_export_manifest",
        encode_args((
            ExportManifestInput {
                organization_id: organization.id.clone(),
                manifest_key: "prov-summary-export-1".to_owned(),
                projection_key: projection.projection_key.clone(),
                format: ExportFormat::Json,
                content_digest: projection.payload_digest.clone(),
                record_count: 1,
            },
            "prov-summary-export-key".to_owned(),
        ))
        .unwrap(),
    )
    .expect("metadata-only export");
    assert_eq!(manifest.record_count, 1);
    assert!(matches!(
        update::<ApiResult<ExportManifest>>(
            &pic,
            analytics,
            owner,
            "analytics_create_export_manifest",
            encode_args((
                ExportManifestInput {
                    organization_id: organization.id.clone(),
                    manifest_key: "prov-summary-export-two".to_owned(),
                    projection_key: projection.projection_key.clone(),
                    format: ExportFormat::Json,
                    content_digest: projection.payload_digest.clone(),
                    record_count: 2,
                },
                "prov-summary-export-two-key".to_owned(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));
    let audit = query::<ApiResult<AnalyticsAuditPage>>(
        &pic,
        analytics,
        owner,
        "analytics_list_audit",
        encode_args((None::<u64>, None::<u16>)).unwrap(),
    )
    .expect("controller reads audit");
    for action in [
        "analytics_provider_canister_configured",
        "analytics_provider_operations_summary_created",
        "analytics_projection_verified",
        "analytics_projection_published",
        "analytics_snapshot_created",
        "analytics_export_manifest_created",
    ] {
        assert!(audit.entries.iter().any(|entry| entry.action == action));
    }
    let provider_audit =
        query::<Result<kokonut_provider_canister::ProviderAuditPage, ProviderCanisterError>>(
            &pic,
            provider,
            owner,
            "provider_list_audit",
            encode_args((None::<u64>, None::<u16>)).unwrap(),
        )
        .expect("controller reads provider audit");
    assert!(provider_audit
        .entries
        .iter()
        .any(|entry| entry.action == "provider_analytics_canister_configured"));
    pic.upgrade_canister(
        provider,
        wasm_from("KOKONUT_PROVIDER_WASM", "kokonut_provider_canister.wasm"),
        encode_args(()).unwrap(),
        Some(owner),
    )
    .expect("provider upgrades");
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
        .expect("provider summary survives upgrade"),
        published
    );
}
