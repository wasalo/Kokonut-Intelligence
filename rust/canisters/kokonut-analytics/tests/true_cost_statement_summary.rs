//! PocketIC coverage for the bounded True cost statement summary reporting
//! slice: canonical digests, private visibility, capability gates, replay,
//! snapshot/export metadata bounds, paging, audit and upgrade persistence.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_analytics::{
    ExportFormat, ExportManifest, Projection, ProjectionKind, ProjectionStatus,
    ProjectionVisibility, PublicProjection, ReportSnapshot,
};
use kokonut_analytics_canister::{
    AnalyticsAuditPage, AnalyticsCanisterError, ExportManifestInput, ProjectionInput,
    SnapshotInput, TrueCostStatementSummaryInput,
};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    CoreError, CostCategory, LedgerEntryKind, Membership, MembershipRole, Organization, Profile,
    TrueCostEntry, TrueCostEntryInput, ValuationMethod,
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

fn entry_input(
    organization_id: &str,
    location_id: &str,
    entry_key: &str,
    kind: LedgerEntryKind,
    amount: i64,
) -> TrueCostEntryInput {
    let cost_category = if matches!(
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
        source_record: Some("legacy-true-cost".to_owned()),
        source_version: Some(1),
        evidence_refs: vec![format!("{entry_key}-evidence")],
        cost_category,
        valuation_method: ValuationMethod::MarketPrice,
        description: Some("private description".to_owned()),
        cost_subcategory: None,
        affected_population: None,
        uncertainty_level: None,
        source_system: Some("private-source".to_owned()),
        source_id: Some("private-source-id".to_owned()),
    }
}

#[allow(clippy::too_many_arguments)]
fn record_and_verify(
    pic: &PocketIc,
    core: Principal,
    owner: Principal,
    reviewer: Principal,
    organization_id: &str,
    location_id: &str,
    entry_key: &str,
    kind: LedgerEntryKind,
    amount: i64,
    publish: bool,
) {
    update::<Result<TrueCostEntry, CoreError>>(
        pic,
        core,
        owner,
        "record_true_cost_entry",
        encode_args((
            entry_input(organization_id, location_id, entry_key, kind, amount),
            format!("{entry_key}-create"),
        ))
        .unwrap(),
    )
    .expect("record entry");
    update::<Result<TrueCostEntry, CoreError>>(
        pic,
        core,
        reviewer,
        "verify_true_cost_entry",
        encode_args((
            organization_id.to_owned(),
            entry_key.to_owned(),
            "checked".to_owned(),
            format!("{entry_key}-verify"),
        ))
        .unwrap(),
    )
    .expect("verify entry");
    if publish {
        update::<Result<TrueCostEntry, CoreError>>(
            pic,
            core,
            reviewer,
            "publish_true_cost_entry",
            encode_args((
                organization_id.to_owned(),
                entry_key.to_owned(),
                "published".to_owned(),
                format!("{entry_key}-publish"),
            ))
            .unwrap(),
        )
        .expect("publish entry");
    }
}

#[test]
fn true_cost_statement_summary_reporting_enforces_scope_visibility_metadata_replay_and_upgrade() {
    let pic = new_pocket_ic();
    let core = install(&pic, wasm_from("KOKONUT_CORE_WASM", "kokonut_core.wasm"));
    let analytics = install(
        &pic,
        wasm_from("KOKONUT_ANALYTICS_WASM", "kokonut_analytics_canister.wasm"),
    );
    let owner = user(b"summary-owner");
    let member = user(b"summary-member");
    let outsider = user(b"summary-outsider");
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
    let organization = create_organization(&pic, core, owner, "Kokonut Adelphi", "summary-org-1");
    let other_organization =
        create_organization(&pic, core, outsider, "Foreign Farm", "summary-org-2");
    let location = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "adelphi-north",
        "summary-location-1",
    );
    let south = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "adelphi-south",
        "summary-location-2",
    );
    let other_location = create_location(
        &pic,
        core,
        outsider,
        &other_organization.id,
        "foreign-north",
        "summary-location-3",
    );
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "summary-member-1",
    );
    build_entries(
        &pic,
        core,
        owner,
        member,
        &organization.id,
        &location.id,
        &south.id,
    );

    assert_eq!(organization.id, "org-0000000000000000");
    assert_eq!(location.id, "loc-0000000000000000");
    assert_eq!(south.id, "loc-0000000000000001");
    assert_eq!(other_organization.id, "org-0000000000000001");
    assert_eq!(other_location.id, "loc-0000000000000002");

    let input = TrueCostStatementSummaryInput {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        period_start_ns: Some(1),
        period_end_ns: Some(2),
        visibility: Some(ProjectionVisibility::Private),
        public_summary: None,
        public_consent: Some(false),
    };
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_true_cost_statement_summary",
            encode_args((
                TrueCostStatementSummaryInput {
                    visibility: Some(ProjectionVisibility::Public),
                    public_summary: Some("missing consent".to_owned()),
                    public_consent: Some(false),
                    ..input.clone()
                },
                "summary-visibility-bad-public".to_owned()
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
            "analytics_create_true_cost_statement_summary",
            encode_args((input.clone(), "summary-member-create".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            outsider,
            "analytics_create_true_cost_statement_summary",
            encode_args((input.clone(), "summary-outsider-create".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    let scope_json = format!(
        "{{\"schema\":\"true_cost_statement_scope.v1\",\"organization_id\":\"{}\",\"location_id\":\"{}\",\"period_start_ns\":1,\"period_end_ns\":2}}",
        organization.id, location.id
    );
    let expected_key = format!(
        "truecost-statement-v1:{}",
        sha256_hex(scope_json.as_bytes())
    );
    assert_eq!(expected_key.len(), 86);
    let projection = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_true_cost_statement_summary",
        encode_args((input.clone(), "summary-create-1".to_owned())).unwrap(),
    )
    .expect("owner creates summary projection");
    assert_eq!(projection.projection_key, expected_key);
    assert_eq!(projection.kind, ProjectionKind::TrueCostStatementSummary);
    assert_eq!(projection.visibility, ProjectionVisibility::Private);
    assert_eq!(projection.status, ProjectionStatus::Draft);
    assert_eq!(projection.public_summary, None);
    assert!(!projection.public_consent);
    let expected_payload = format!(
        "{{\"schema\":\"true_cost_statement_summary.v1\",\"organization_id\":\"{}\",\"location_id\":\"{}\",\"period_start_ns\":1,\"period_end_ns\":2,\"market_cost_cents\":\"1000\",\"market_revenue_cents\":\"1500\",\"market_profit_cents\":\"500\",\"hidden_costs_cents\":\"0\",\"natural_capital_cents\":\"0\",\"social_capital_cents\":\"0\",\"true_profit_cents\":\"500\",\"source_entry_limit\":512}}",
        organization.id, location.id
    );
    assert_eq!(
        projection.payload_digest,
        sha256_hex(expected_payload.as_bytes())
    );
    let expected_source = format!(
        "{{\"schema\":\"true_cost_statement_source.v1\",\"organization_id\":\"{}\",\"location_id\":\"{}\",\"period_start_ns\":1,\"period_end_ns\":2,\"source_method\":\"get_true_cost_statement\",\"source_entry_limit\":512,\"entries\":[{{\"entry_key\":\"cost\",\"kind\":\"market_cost\",\"amount_cents\":\"1000\",\"location_id\":\"{}\",\"period_start_ns\":1,\"period_end_ns\":2,\"status\":\"verified\"}},{{\"entry_key\":\"revenue\",\"kind\":\"market_revenue\",\"amount_cents\":\"1500\",\"location_id\":\"{}\",\"period_start_ns\":1,\"period_end_ns\":2,\"status\":\"published\"}}]}}",
        organization.id, location.id, location.id, location.id
    );
    assert_eq!(
        projection.source_digest,
        sha256_hex(expected_source.as_bytes())
    );
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_true_cost_statement_summary",
            encode_args((input.clone(), "summary-create-1".to_owned())).unwrap(),
        )
        .expect("exact replay returns original"),
        projection
    );
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_true_cost_statement_summary",
            encode_args((
                TrueCostStatementSummaryInput {
                    period_start_ns: Some(1),
                    period_end_ns: Some(3),
                    visibility: Some(ProjectionVisibility::Private),
                    public_summary: None,
                    public_consent: Some(false),
                    ..input.clone()
                },
                "summary-create-1".to_owned()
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
            "analytics_create_true_cost_statement_summary",
            encode_args((input.clone(), "summary-create-duplicate".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::AlreadyExists)
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_true_cost_statement_summary",
            encode_args((
                TrueCostStatementSummaryInput {
                    period_start_ns: Some(5),
                    period_end_ns: Some(4),
                    visibility: Some(ProjectionVisibility::Private),
                    public_summary: None,
                    public_consent: Some(false),
                    ..input.clone()
                },
                "summary-create-bad-period".to_owned()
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
                    projection_key: "generic-summary-forbidden".to_owned(),
                    kind: ProjectionKind::TrueCostStatementSummary,
                    visibility: ProjectionVisibility::Private,
                    source_digest: projection.source_digest.clone(),
                    payload_digest: projection.payload_digest.clone(),
                    public_summary: None,
                    public_consent: false,
                },
                "summary-generic-create".to_owned()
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
            "summary-verify-1".to_owned(),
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
                reason: "publish private report".to_owned(),
            },
            "summary-publish-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member publishes private report");
    assert_eq!(published.status, ProjectionStatus::Published);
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
        .expect("member reads private report"),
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
                snapshot_key: "summary-snapshot-1".to_owned(),
                projection_key: projection.projection_key.clone(),
                report_digest: projection.payload_digest.clone(),
            },
            "summary-snapshot-key".to_owned(),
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
                    snapshot_key: "summary-snapshot-bad".to_owned(),
                    projection_key: projection.projection_key.clone(),
                    report_digest: projection.source_digest.clone(),
                },
                "summary-snapshot-bad-key".to_owned(),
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
        .expect("member lists snapshots"),
        vec![snapshot]
    );
    let manifest = update::<ApiResult<ExportManifest>>(
        &pic,
        analytics,
        owner,
        "analytics_create_export_manifest",
        encode_args((
            ExportManifestInput {
                organization_id: organization.id.clone(),
                manifest_key: "summary-export-1".to_owned(),
                projection_key: projection.projection_key.clone(),
                format: ExportFormat::Json,
                content_digest: projection.payload_digest.clone(),
                record_count: 1,
            },
            "summary-export-key".to_owned(),
        ))
        .unwrap(),
    )
    .expect("metadata-only Json export manifest");
    assert_eq!(manifest.content_digest, projection.payload_digest);
    assert_eq!(manifest.record_count, 1);
    for (manifest_key, format, record_count) in [
        ("summary-export-csv", ExportFormat::Csv, 1),
        ("summary-export-two", ExportFormat::Json, 2),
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
    assert!(matches!(
        update::<ApiResult<ExportManifest>>(
            &pic,
            analytics,
            owner,
            "analytics_create_export_manifest",
            encode_args((
                ExportManifestInput {
                    organization_id: organization.id.clone(),
                    manifest_key: "summary-export-digest".to_owned(),
                    projection_key: projection.projection_key.clone(),
                    format: ExportFormat::Json,
                    content_digest: projection.source_digest.clone(),
                    record_count: 1,
                },
                "summary-export-digest-key".to_owned(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));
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
        .expect("member lists export manifests"),
        vec![manifest]
    );

    let second_input = TrueCostStatementSummaryInput {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        period_start_ns: None,
        period_end_ns: None,
        visibility: Some(ProjectionVisibility::Private),
        public_summary: None,
        public_consent: Some(false),
    };
    let second = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_true_cost_statement_summary",
        encode_args((second_input.clone(), "summary-create-2".to_owned())).unwrap(),
    )
    .expect("second scope projection");
    assert_ne!(second.projection_key, projection.projection_key);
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
        page_one[0].projection_key == second.projection_key
            || page_two[0].projection_key == second.projection_key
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
        "analytics_true_cost_statement_summary_created",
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
        .expect("summary projection survives upgrade"),
        published
    );
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_true_cost_statement_summary",
            encode_args((input, "summary-create-1".to_owned())).unwrap(),
        )
        .expect("summary receipt survives upgrade"),
        projection
    );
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
        .expect("snapshot survives upgrade")
        .len(),
        1
    );
    assert_eq!(
        update::<ApiResult<Vec<ExportManifest>>>(
            &pic,
            analytics,
            member,
            "analytics_list_export_manifests",
            encode_args((
                organization.id.clone(),
                projection.projection_key,
                None::<String>,
                Some(10u16),
            ))
            .unwrap(),
        )
        .expect("export manifest survives upgrade")
        .len(),
        1
    );
}

fn build_entries(
    pic: &PocketIc,
    core: Principal,
    owner: Principal,
    reviewer: Principal,
    organization_id: &str,
    location_id: &str,
    south_location_id: &str,
) {
    record_and_verify(
        pic,
        core,
        owner,
        reviewer,
        organization_id,
        location_id,
        "cost",
        LedgerEntryKind::MarketCost,
        1_000,
        false,
    );
    record_and_verify(
        pic,
        core,
        owner,
        reviewer,
        organization_id,
        location_id,
        "revenue",
        LedgerEntryKind::MarketRevenue,
        1_500,
        true,
    );
    let hidden = entry_input(
        organization_id,
        location_id,
        "hidden",
        LedgerEntryKind::HiddenCost,
        450,
    );
    update::<Result<TrueCostEntry, CoreError>>(
        pic,
        core,
        owner,
        "record_true_cost_entry",
        encode_args((hidden, "hidden-create".to_owned())).unwrap(),
    )
    .expect("draft hidden");
    let rejected = entry_input(
        organization_id,
        location_id,
        "rejected",
        LedgerEntryKind::HiddenCost,
        777,
    );
    update::<Result<TrueCostEntry, CoreError>>(
        pic,
        core,
        owner,
        "record_true_cost_entry",
        encode_args((rejected, "rejected-create".to_owned())).unwrap(),
    )
    .expect("record rejected");
    update::<Result<TrueCostEntry, CoreError>>(
        pic,
        core,
        reviewer,
        "reject_true_cost_entry",
        encode_args((
            organization_id.to_owned(),
            "rejected".to_owned(),
            "excluded".to_owned(),
            "rejected-reject".to_owned(),
        ))
        .unwrap(),
    )
    .expect("reject entry");
    record_and_verify(
        pic,
        core,
        owner,
        reviewer,
        organization_id,
        south_location_id,
        "south-cost",
        LedgerEntryKind::MarketCost,
        999,
        false,
    );
}
