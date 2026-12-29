//! PocketIC coverage for Partner/Public summary visibility and consent
//! withdrawal: validation before source calls, visibility propagation,
//! public-allowlist gates, owner-only summary retraction, replay/conflict,
//! audit and upgrade persistence.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_analytics::{
    Projection, ProjectionKind, ProjectionStatus, ProjectionVisibility, PublicProjection,
};
use kokonut_analytics_canister::{
    AnalyticsAuditPage, AnalyticsCanisterError, ProjectionInput, ProjectionTransitionInput,
    TrueCostStatementSummaryInput, WorkflowOutboxSummaryInput,
};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{CoreError, Membership, MembershipRole, Organization, Profile};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;

type ApiResult<T> = Result<T, AnalyticsCanisterError>;

const HASH_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const HASH_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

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

fn true_cost_input(
    organization_id: &str,
    location_id: &str,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
    visibility: ProjectionVisibility,
    public_summary: Option<&str>,
    public_consent: bool,
) -> TrueCostStatementSummaryInput {
    TrueCostStatementSummaryInput {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        period_start_ns,
        period_end_ns,
        visibility: Some(visibility),
        public_summary: public_summary.map(str::to_owned),
        public_consent: Some(public_consent),
    }
}

fn transition(
    organization_id: &str,
    projection_key: &str,
    reason: &str,
) -> ProjectionTransitionInput {
    ProjectionTransitionInput {
        organization_id: organization_id.to_owned(),
        projection_key: projection_key.to_owned(),
        reason: reason.to_owned(),
    }
}

#[test]
fn summary_public_visibility_retraction_and_org_scoped_listing_enforce_gates_and_persist_upgrade() {
    let pic = new_pocket_ic();
    let core = install(&pic, wasm_from("KOKONUT_CORE_WASM", "kokonut_core.wasm"));
    let analytics = install(
        &pic,
        wasm_from("KOKONUT_ANALYTICS_WASM", "kokonut_analytics_canister.wasm"),
    );
    let owner = user(b"summary-visibility-owner");
    let member = user(b"summary-visibility-member");
    let outsider = user(b"summary-visibility-outsider");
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
    let organization = create_organization(
        &pic,
        core,
        owner,
        "Kokonut Adelphi",
        "summary-visibility-org",
    );
    let location = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "summary-visibility-location",
        "summary-visibility-location-key",
    );
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "summary-visibility-member-key",
    );

    // Invalid visibility metadata is rejected before any source call/write.
    for (input, key) in [
        (
            true_cost_input(
                &organization.id,
                &location.id,
                None,
                None,
                ProjectionVisibility::Private,
                Some("not allowed"),
                false,
            ),
            "summary-visibility-private-summary",
        ),
        (
            true_cost_input(
                &organization.id,
                &location.id,
                None,
                None,
                ProjectionVisibility::Partner,
                None,
                true,
            ),
            "summary-visibility-partner-consent",
        ),
        (
            true_cost_input(
                &organization.id,
                &location.id,
                None,
                None,
                ProjectionVisibility::Public,
                Some("Missing consent"),
                false,
            ),
            "summary-visibility-public-no-consent",
        ),
        (
            true_cost_input(
                &organization.id,
                &location.id,
                None,
                None,
                ProjectionVisibility::Public,
                Some("   "),
                true,
            ),
            "summary-visibility-public-empty",
        ),
    ] {
        assert!(matches!(
            update::<ApiResult<Projection>>(
                &pic,
                analytics,
                owner,
                "analytics_create_true_cost_statement_summary",
                encode_args((input, key.to_owned())).unwrap(),
            ),
            Err(AnalyticsCanisterError::InvalidInput(_))
        ));
    }

    // Partner visibility is persisted, readable by members only, and never public.
    let partner_input = true_cost_input(
        &organization.id,
        &location.id,
        Some(1),
        Some(2),
        ProjectionVisibility::Partner,
        None,
        false,
    );
    let partner = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_true_cost_statement_summary",
        encode_args((
            partner_input.clone(),
            "summary-visibility-partner-create".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner creates partner summary");
    assert_eq!(partner.visibility, ProjectionVisibility::Partner);
    assert_eq!(partner.public_summary, None);
    assert!(!partner.public_consent);
    assert_eq!(partner.kind, ProjectionKind::TrueCostStatementSummary);
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_true_cost_statement_summary",
            encode_args((
                partner_input.clone(),
                "summary-visibility-partner-create".to_owned()
            ))
            .unwrap(),
        )
        .expect("exact replay"),
        partner
    );
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_true_cost_statement_summary",
            encode_args((
                true_cost_input(
                    &organization.id,
                    &location.id,
                    Some(1),
                    Some(2),
                    ProjectionVisibility::Public,
                    Some("Different visibility"),
                    true,
                ),
                "summary-visibility-partner-create".to_owned(),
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
            encode_args((
                true_cost_input(
                    &organization.id,
                    &location.id,
                    Some(1),
                    Some(2),
                    ProjectionVisibility::Private,
                    None,
                    false,
                ),
                "summary-visibility-partner-duplicate".to_owned(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::AlreadyExists)
    ));
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_get_projection",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                partner.projection_key.clone(),
            ))
            .unwrap(),
        )
        .expect("member reads partner summary metadata"),
        partner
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
                partner.projection_key.clone(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_verify_projection",
        encode_args((
            transition(
                &organization.id,
                &partner.projection_key,
                "independent review",
            ),
            "summary-visibility-partner-verify".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member verifies partner summary");
    update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_publish_projection",
        encode_args((
            transition(
                &organization.id,
                &partner.projection_key,
                "publish partner summary",
            ),
            "summary-visibility-partner-publish".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member publishes partner summary");
    assert!(query::<Option<PublicProjection>>(
        &pic,
        analytics,
        outsider,
        "analytics_public_projection",
        encode_args((organization.id.clone(), partner.projection_key.clone())).unwrap(),
    )
    .is_none());
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_retract_projection",
            encode_args((
                transition(&organization.id, &partner.projection_key, "withdraw"),
                "summary-visibility-partner-retract-member".to_owned(),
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
            "analytics_retract_projection",
            encode_args((
                transition(&organization.id, &partner.projection_key, "   "),
                "summary-visibility-partner-retract-empty".to_owned(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));
    let partner_retracted = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_retract_projection",
        encode_args((
            transition(
                &organization.id,
                &partner.projection_key,
                "withdraw partner summary",
            ),
            "summary-visibility-partner-retract".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner retracts partner summary");
    assert_eq!(partner_retracted.status, ProjectionStatus::Rejected);
    assert_eq!(partner_retracted.reviewed_by, Some(owner.to_text()));
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_retract_projection",
            encode_args((
                transition(
                    &organization.id,
                    &partner.projection_key,
                    "withdraw partner summary",
                ),
                "summary-visibility-partner-retract".to_owned(),
            ))
            .unwrap(),
        )
        .expect("retract exact replay"),
        partner_retracted
    );
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_retract_projection",
            encode_args((
                transition(
                    &organization.id,
                    &partner.projection_key,
                    "different reason",
                ),
                "summary-visibility-partner-retract".to_owned(),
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
            "analytics_retract_projection",
            encode_args((
                transition(&organization.id, &partner.projection_key, "again"),
                "summary-visibility-partner-retract-again".to_owned(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));

    // Public visibility requires explicit consent and summary, is withheld before
    // publication, and is immediately removed from the public query on retraction.
    let public_input = true_cost_input(
        &organization.id,
        &location.id,
        Some(3),
        Some(4),
        ProjectionVisibility::Public,
        Some("  Public summary.  "),
        true,
    );
    let public = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_true_cost_statement_summary",
        encode_args((
            public_input.clone(),
            "summary-visibility-public-create".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner creates public summary");
    assert_eq!(public.visibility, ProjectionVisibility::Public);
    assert_eq!(public.public_summary.as_deref(), Some("Public summary."));
    assert!(public.public_consent);
    assert_ne!(public.projection_key, partner.projection_key);
    assert!(query::<Option<PublicProjection>>(
        &pic,
        analytics,
        outsider,
        "analytics_public_projection",
        encode_args((organization.id.clone(), public.projection_key.clone())).unwrap(),
    )
    .is_none());
    update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_verify_projection",
        encode_args((
            transition(
                &organization.id,
                &public.projection_key,
                "independent review",
            ),
            "summary-visibility-public-verify".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member verifies public summary");
    update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_publish_projection",
        encode_args((
            transition(
                &organization.id,
                &public.projection_key,
                "publish public summary",
            ),
            "summary-visibility-public-publish".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member publishes public summary");
    let public_projection = query::<Option<PublicProjection>>(
        &pic,
        analytics,
        outsider,
        "analytics_public_projection",
        encode_args((organization.id.clone(), public.projection_key.clone())).unwrap(),
    )
    .expect("public summary is visible after consent and publication");
    assert_eq!(
        public_projection.kind,
        ProjectionKind::TrueCostStatementSummary
    );
    assert_eq!(public_projection.public_summary, "Public summary.");
    assert_eq!(public_projection.payload_digest, public.payload_digest);
    assert_eq!(public_projection.source_digest, public.source_digest);
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_retract_projection",
            encode_args((
                transition(&organization.id, &public.projection_key, "withdraw"),
                "summary-visibility-public-retract-member".to_owned(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    let public_retracted = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_retract_projection",
        encode_args((
            transition(
                &organization.id,
                &public.projection_key,
                "withdraw public summary",
            ),
            "summary-visibility-public-retract".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner retracts public summary");
    assert_eq!(public_retracted.status, ProjectionStatus::Rejected);
    assert!(query::<Option<PublicProjection>>(
        &pic,
        analytics,
        outsider,
        "analytics_public_projection",
        encode_args((organization.id.clone(), public.projection_key.clone())).unwrap(),
    )
    .is_none());

    // Org-scoped public workflow summary survives an upgrade; retraction remains
    // available after upgrade and exact replay persists.
    let workflow_input = WorkflowOutboxSummaryInput {
        organization_id: organization.id.clone(),
        visibility: Some(ProjectionVisibility::Public),
        public_summary: Some("Workflow public summary".to_owned()),
        public_consent: Some(true),
    };
    let workflow = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_workflow_outbox_summary",
        encode_args((
            workflow_input,
            "summary-visibility-workflow-create".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner creates public workflow summary");
    assert_eq!(workflow.location_id, None);
    assert_eq!(workflow.visibility, ProjectionVisibility::Public);
    update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_verify_projection",
        encode_args((
            transition(
                &organization.id,
                &workflow.projection_key,
                "independent review",
            ),
            "summary-visibility-workflow-verify".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member verifies org-scoped public summary");
    let workflow_published = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_publish_projection",
        encode_args((
            transition(
                &organization.id,
                &workflow.projection_key,
                "publish workflow summary",
            ),
            "summary-visibility-workflow-publish".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member publishes org-scoped public summary");
    assert_eq!(workflow_published.status, ProjectionStatus::Published);
    assert_eq!(
        query::<Option<PublicProjection>>(
            &pic,
            analytics,
            outsider,
            "analytics_public_projection",
            encode_args((organization.id.clone(), workflow.projection_key.clone())).unwrap(),
        )
        .expect("org-scoped public summary is visible")
        .public_summary,
        "Workflow public summary"
    );
    let listed = update::<ApiResult<Vec<Projection>>>(
        &pic,
        analytics,
        owner,
        "analytics_list_projections",
        encode_args((
            organization.id.clone(),
            location.id.clone(),
            None::<String>,
            Some(100u16),
        ))
        .unwrap(),
    )
    .expect("owner lists selected-location and org-scoped summaries");
    assert!(
        listed
            .iter()
            .any(|entry| entry.projection_key == workflow.projection_key),
        "org-scoped workflow summary must be visible for owner retraction"
    );
    assert!(listed.iter().all(|entry| {
        entry.location_id.as_deref() == Some(location.id.as_str()) || entry.location_id.is_none()
    }));

    pic.upgrade_canister(
        analytics,
        wasm_from("KOKONUT_ANALYTICS_WASM", "kokonut_analytics_canister.wasm"),
        encode_args(()).unwrap(),
        Some(owner),
    )
    .expect("analytics upgrades");
    let persisted = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_get_projection",
        encode_args((
            organization.id.clone(),
            "organization-scope".to_owned(),
            workflow.projection_key.clone(),
        ))
        .unwrap(),
    )
    .expect("public workflow summary survives upgrade");
    assert_eq!(persisted, workflow_published);
    let retracted_after_upgrade = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_retract_projection",
        encode_args((
            transition(
                &organization.id,
                &workflow.projection_key,
                "withdraw after upgrade",
            ),
            "summary-visibility-workflow-retract".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner retracts org-scoped public summary after upgrade");
    assert_eq!(retracted_after_upgrade.status, ProjectionStatus::Rejected);
    assert!(query::<Option<PublicProjection>>(
        &pic,
        analytics,
        outsider,
        "analytics_public_projection",
        encode_args((organization.id.clone(), workflow.projection_key.clone())).unwrap(),
    )
    .is_none());
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_retract_projection",
            encode_args((
                transition(
                    &organization.id,
                    &workflow.projection_key,
                    "withdraw after upgrade",
                ),
                "summary-visibility-workflow-retract".to_owned(),
            ))
            .unwrap(),
        )
        .expect("retract receipt survives upgrade"),
        retracted_after_upgrade
    );
    let audit = update::<ApiResult<AnalyticsAuditPage>>(
        &pic,
        analytics,
        owner,
        "analytics_list_audit",
        encode_args((None::<u64>, None::<u16>)).unwrap(),
    )
    .expect("owner lists audit");
    assert!(
        audit
            .entries
            .iter()
            .filter(|entry| entry.action == "analytics_projection_retracted")
            .count()
            >= 3
    );

    // Generic projections keep their existing lifecycle; retract is summary-only.
    let generic = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_projection",
        encode_args((
            ProjectionInput {
                organization_id: organization.id.clone(),
                location_id: location.id.clone(),
                projection_key: "generic-visibility-guard".to_owned(),
                kind: ProjectionKind::FarmSummary,
                visibility: ProjectionVisibility::Public,
                source_digest: HASH_A.to_owned(),
                payload_digest: HASH_B.to_owned(),
                public_summary: Some("Generic summary".to_owned()),
                public_consent: true,
            },
            "summary-visibility-generic-create".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner creates generic projection");
    update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_verify_projection",
        encode_args((
            transition(
                &organization.id,
                &generic.projection_key,
                "independent review",
            ),
            "summary-visibility-generic-verify".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member verifies generic projection");
    update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_publish_projection",
        encode_args((
            transition(
                &organization.id,
                &generic.projection_key,
                "publish generic projection",
            ),
            "summary-visibility-generic-publish".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member publishes generic projection");
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_retract_projection",
            encode_args((
                transition(&organization.id, &generic.projection_key, "not a summary",),
                "summary-visibility-generic-retract".to_owned(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));
}
