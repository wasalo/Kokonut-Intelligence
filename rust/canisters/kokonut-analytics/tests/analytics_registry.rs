//! PocketIC coverage for the analytics canister and public projection gates.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_analytics::{
    ExportFormat, ExportManifest, Projection, ProjectionKind, ProjectionStatus,
    ProjectionVisibility, PublicProjection, ReportSnapshot,
};
use kokonut_analytics_canister::{
    AnalyticsAuditPage, AnalyticsCanisterError, ExportManifestInput, ProjectionInput,
    ProjectionSourceDigest, ProjectionTransitionInput, ReconcileInput, ReconciliationResult,
    SnapshotInput,
};
use kokonut_identity::MembershipRole;
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;

type ApiResult<T> = Result<T, AnalyticsCanisterError>;

const HASH_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const HASH_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const HASH_C: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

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

#[derive(candid::CandidType, serde::Deserialize)]
struct CoreProfile {
    principal_id: Principal,
    created_at_ns: u64,
}

#[derive(candid::CandidType, Debug, serde::Deserialize)]
enum CoreError {
    AnonymousCaller,
    InvalidInput(String),
    NotFound,
    AlreadyExists,
    IdempotencyConflict,
    StorageError,
    UnsupportedRecordVersion(u16),
}

#[derive(candid::CandidType, serde::Deserialize)]
struct CoreOrganization {
    id: String,
    name: String,
    owner: Principal,
    created_at_ns: u64,
}

#[derive(candid::CandidType, serde::Deserialize)]
struct CoreLocation {
    id: String,
    organization_id: String,
    name: String,
    slug: String,
    country: String,
    region: String,
    sub_region: Option<String>,
    timezone: String,
    latitude: f64,
    longitude: f64,
    created_at_ns: u64,
}

#[derive(candid::CandidType, serde::Deserialize)]
struct CoreMembership {
    organization_id: String,
    principal_id: Principal,
    role: MembershipRole,
    created_at_ns: u64,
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
    let _: CoreProfile = update::<Result<CoreProfile, CoreError>>(
        pic,
        core,
        caller,
        "create_my_profile",
        encode_args(()).unwrap(),
    )
    .expect("profile");
}

fn create_organization(
    pic: &PocketIc,
    core: Principal,
    caller: Principal,
    name: &str,
    key: &str,
) -> CoreOrganization {
    update::<Result<CoreOrganization, CoreError>>(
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
    name: &str,
    slug: &str,
    key: &str,
) -> CoreLocation {
    let input = kokonut_identity::registry::LocationInput {
        organization_id: organization_id.to_owned(),
        name: name.to_owned(),
        slug: slug.to_owned(),
        country: "Kenya".to_owned(),
        region: "Western".to_owned(),
        sub_region: None,
        timezone: "Africa/Nairobi".to_owned(),
        latitude: 0.0,
        longitude: 0.0,
    };
    update::<Result<CoreLocation, CoreError>>(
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
    let _: CoreMembership = update::<Result<CoreMembership, CoreError>>(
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
    )
    .expect("member");
}

fn projection_input(
    organization_id: &str,
    location_id: &str,
    key: &str,
    visibility: ProjectionVisibility,
    public_summary: Option<&str>,
    public_consent: bool,
) -> ProjectionInput {
    ProjectionInput {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        projection_key: key.to_owned(),
        kind: ProjectionKind::FarmSummary,
        visibility,
        source_digest: HASH_A.to_owned(),
        payload_digest: HASH_B.to_owned(),
        public_summary: public_summary.map(str::to_owned),
        public_consent,
    }
}

#[test]
fn analytics_enforces_delegation_public_gates_and_survives_upgrade() {
    let pic = new_pocket_ic();
    let core = install(&pic, wasm_from("KOKONUT_CORE_WASM", "kokonut_core.wasm"));
    let analytics = install(
        &pic,
        wasm_from("KOKONUT_ANALYTICS_WASM", "kokonut_analytics_canister.wasm"),
    );
    let owner = user(b"analytics-owner");
    let member = user(b"analytics-member");
    let outsider = user(b"analytics-outsider");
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
    let organization = create_organization(&pic, core, owner, "Kokonut Adelphi", "analytics-org-1");
    let location = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "Adelphi North",
        "adelphi-north",
        "analytics-location-1",
    );
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "analytics-member-1",
    );

    let private = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_projection",
        encode_args((
            projection_input(
                &organization.id,
                &location.id,
                "private-1",
                ProjectionVisibility::Private,
                None,
                false,
            ),
            "projection-key-private".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner creates private projection");
    assert_eq!(private.status, ProjectionStatus::Draft);
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_projection",
            encode_args((
                projection_input(
                    &organization.id,
                    &location.id,
                    "private-1",
                    ProjectionVisibility::Private,
                    None,
                    false
                ),
                "projection-key-private".to_owned()
            ))
            .unwrap(),
        )
        .expect("projection replay"),
        private
    );
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_create_projection",
            encode_args((
                projection_input(
                    &organization.id,
                    &location.id,
                    "member-projection",
                    ProjectionVisibility::Private,
                    None,
                    false
                ),
                "projection-key-member".to_owned()
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    assert_eq!(
        update::<ApiResult<Vec<Projection>>>(
            &pic,
            analytics,
            member,
            "analytics_list_projections",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        )
        .expect("member lists projections"),
        vec![private.clone()]
    );
    assert!(matches!(
        update::<ApiResult<Vec<Projection>>>(
            &pic,
            analytics,
            outsider,
            "analytics_list_projections",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_verify_projection",
            encode_args((
                ProjectionTransitionInput {
                    organization_id: organization.id.clone(),
                    projection_key: "private-1".to_owned(),
                    reason: "self review".to_owned(),
                },
                "projection-verify-self".to_owned()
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
            ProjectionTransitionInput {
                organization_id: organization.id.clone(),
                projection_key: "private-1".to_owned(),
                reason: "independent review".to_owned(),
            },
            "projection-verify-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member verifies projection");
    assert_eq!(verified.status, ProjectionStatus::Verified);
    let published = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_publish_projection",
        encode_args((
            ProjectionTransitionInput {
                organization_id: organization.id.clone(),
                projection_key: "private-1".to_owned(),
                reason: "publish private".to_owned(),
            },
            "projection-publish-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member publishes private projection");
    assert_eq!(published.status, ProjectionStatus::Published);
    assert!(
        query::<Option<PublicProjection>>(
            &pic,
            analytics,
            outsider,
            "analytics_public_projection",
            encode_args((organization.id.clone(), "private-1".to_owned())).unwrap(),
        )
        .is_none(),
        "private projections never appear in the public projection"
    );

    let public_without_consent = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_projection",
        encode_args((
            projection_input(
                &organization.id,
                &location.id,
                "public-no-consent",
                ProjectionVisibility::Public,
                Some("Summary"),
                false,
            ),
            "projection-key-no-consent".to_owned(),
        ))
        .unwrap(),
    )
    .expect("public projection without consent can be drafted");
    let _ = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_verify_projection",
        encode_args((
            ProjectionTransitionInput {
                organization_id: organization.id.clone(),
                projection_key: public_without_consent.projection_key.clone(),
                reason: "review".to_owned(),
            },
            "projection-verify-no-consent".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member verifies no-consent projection");
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_publish_projection",
            encode_args((
                ProjectionTransitionInput {
                    organization_id: organization.id.clone(),
                    projection_key: public_without_consent.projection_key.clone(),
                    reason: "publish without consent".to_owned(),
                },
                "projection-publish-no-consent".to_owned()
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));

    let public = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_projection",
        encode_args((
            projection_input(
                &organization.id,
                &location.id,
                "public-1",
                ProjectionVisibility::Public,
                Some("Public soil summary"),
                true,
            ),
            "projection-key-public".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner creates public projection");
    let _ = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_verify_projection",
        encode_args((
            ProjectionTransitionInput {
                organization_id: organization.id.clone(),
                projection_key: public.projection_key.clone(),
                reason: "review public".to_owned(),
            },
            "projection-verify-public".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member verifies public projection");
    let public_published = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_publish_projection",
        encode_args((
            ProjectionTransitionInput {
                organization_id: organization.id.clone(),
                projection_key: public.projection_key.clone(),
                reason: "publish public".to_owned(),
            },
            "projection-publish-public".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member publishes public projection");
    assert_eq!(public_published.status, ProjectionStatus::Published);
    let public_projection = query::<Option<PublicProjection>>(
        &pic,
        analytics,
        outsider,
        "analytics_public_projection",
        encode_args((organization.id.clone(), "public-1".to_owned())).unwrap(),
    )
    .expect("public projection is visible after consent + publish");
    assert_eq!(public_projection.public_summary, "Public soil summary");

    let snapshot = update::<ApiResult<ReportSnapshot>>(
        &pic,
        analytics,
        owner,
        "analytics_create_snapshot",
        encode_args((
            SnapshotInput {
                organization_id: organization.id.clone(),
                snapshot_key: "snapshot-1".to_owned(),
                projection_key: "public-1".to_owned(),
                report_digest: HASH_C.to_owned(),
            },
            "snapshot-key-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner creates snapshot");
    assert_eq!(snapshot.source_digest, HASH_A);
    assert_eq!(
        update::<ApiResult<Vec<ReportSnapshot>>>(
            &pic,
            analytics,
            member,
            "analytics_list_snapshots",
            encode_args((
                organization.id.clone(),
                "public-1".to_owned(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        )
        .expect("member lists snapshots"),
        vec![snapshot.clone()]
    );

    let manifest = update::<ApiResult<ExportManifest>>(
        &pic,
        analytics,
        owner,
        "analytics_create_export_manifest",
        encode_args((
            ExportManifestInput {
                organization_id: organization.id.clone(),
                manifest_key: "export-1".to_owned(),
                projection_key: "public-1".to_owned(),
                format: ExportFormat::Json,
                content_digest: HASH_B.to_owned(),
                record_count: 1,
            },
            "export-key-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner creates export manifest");
    assert_eq!(manifest.content_digest, HASH_B);
    assert!(matches!(
        update::<ApiResult<ExportManifest>>(
            &pic,
            analytics,
            owner,
            "analytics_create_export_manifest",
            encode_args((
                ExportManifestInput {
                    organization_id: organization.id.clone(),
                    manifest_key: "export-bad".to_owned(),
                    projection_key: "public-1".to_owned(),
                    format: ExportFormat::Json,
                    content_digest: HASH_C.to_owned(),
                    record_count: 1,
                },
                "export-key-bad".to_owned()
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
                "public-1".to_owned(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        )
        .expect("member lists export manifests"),
        vec![manifest.clone()]
    );

    let reconciliation = update::<ApiResult<ReconciliationResult>>(
        &pic,
        analytics,
        member,
        "analytics_reconcile",
        encode_args((ReconcileInput {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            after_projection_key: None,
            limit: Some(10),
            source: vec![ProjectionSourceDigest {
                projection_key: "public-1".to_owned(),
                source_digest: HASH_A.to_owned(),
            }],
        },))
        .unwrap(),
    )
    .expect("member reconciles projections");
    assert_eq!(reconciliation.report.missing, Vec::<String>::new());
    assert_eq!(reconciliation.report.stale, Vec::<String>::new());
    let stale = update::<ApiResult<ReconciliationResult>>(
        &pic,
        analytics,
        member,
        "analytics_reconcile",
        encode_args((ReconcileInput {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            after_projection_key: None,
            limit: Some(10),
            source: vec![ProjectionSourceDigest {
                projection_key: "public-1".to_owned(),
                source_digest: HASH_B.to_owned(),
            }],
        },))
        .unwrap(),
    )
    .expect("member sees stale projection");
    assert_eq!(stale.report.stale, vec!["public-1".to_owned()]);

    let audit = query::<ApiResult<AnalyticsAuditPage>>(
        &pic,
        analytics,
        owner,
        "analytics_list_audit",
        encode_args((None::<u64>, None::<u16>)).unwrap(),
    )
    .expect("controller reads analytics audit");
    for action in [
        "analytics_projection_created",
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
    .expect("analytics state must survive upgrade");
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_verify_projection",
            encode_args((
                ProjectionTransitionInput {
                    organization_id: organization.id.clone(),
                    projection_key: "private-1".to_owned(),
                    reason: "independent review".to_owned(),
                },
                "projection-verify-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("projection receipt survives upgrade"),
        verified
    );

    let _: CoreMembership = update::<Result<CoreMembership, CoreError>>(
        &pic,
        core,
        owner,
        "revoke_membership",
        encode_args((
            organization.id.clone(),
            member,
            "analytics-member-revoke-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner revokes member");
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_verify_projection",
            encode_args((
                ProjectionTransitionInput {
                    organization_id: organization.id.clone(),
                    projection_key: "private-1".to_owned(),
                    reason: "independent review".to_owned(),
                },
                "projection-verify-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "analytics-member-readd-1",
    );
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_verify_projection",
            encode_args((
                ProjectionTransitionInput {
                    organization_id: organization.id.clone(),
                    projection_key: "private-1".to_owned(),
                    reason: "independent review".to_owned(),
                },
                "projection-verify-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("re-authorized reviewer replays the original decision"),
        verified
    );
}
