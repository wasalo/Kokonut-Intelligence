//! PocketIC coverage for Partner/Public summary visibility: validation before
//! source calls, visibility propagation, public-allowlist gates, replay/conflict
//! and upgrade persistence.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_analytics::{Projection, ProjectionKind, ProjectionVisibility, PublicProjection};
use kokonut_analytics_canister::{
    AnalyticsCanisterError, ProjectionTransitionInput, TrueCostStatementSummaryInput,
    WorkflowOutboxSummaryInput,
};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{CoreError, Membership, MembershipRole, Organization, Profile};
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
fn summary_partner_public_visibility_enforces_gates_and_persists_upgrade() {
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
                    ProjectionVisibility::Private,
                    None,
                    false,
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

    // Public enablement is a separate authorization change and is rejected
    // here even with consent and a non-empty summary.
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
                    Some(3),
                    Some(4),
                    ProjectionVisibility::Public,
                    Some("Public summary."),
                    true,
                ),
                "summary-visibility-public-deferred".to_owned(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));

    // Org-scoped Partner workflow summary persists across upgrade while
    // preserving validated visibility metadata and staying non-public.
    let workflow_input = WorkflowOutboxSummaryInput {
        organization_id: organization.id.clone(),
        visibility: Some(ProjectionVisibility::Partner),
        public_summary: None,
        public_consent: Some(false),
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
    .expect("owner creates partner workflow summary");
    assert_eq!(workflow.location_id, None);
    assert_eq!(workflow.visibility, ProjectionVisibility::Partner);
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
    .expect("member verifies org-scoped partner summary");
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
    .expect("member publishes org-scoped partner summary");
    assert!(query::<Option<PublicProjection>>(
        &pic,
        analytics,
        outsider,
        "analytics_public_projection",
        encode_args((organization.id.clone(), workflow.projection_key.clone())).unwrap(),
    )
    .is_none());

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
    .expect("partner workflow summary survives upgrade");
    assert_eq!(persisted, workflow_published);
    assert_eq!(persisted.visibility, ProjectionVisibility::Partner);
    assert_eq!(persisted.public_summary, None);
    assert!(!persisted.public_consent);
}
