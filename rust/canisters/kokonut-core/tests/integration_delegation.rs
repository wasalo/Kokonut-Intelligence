//! PocketIC coverage for generic integration-canister delegation in core.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_agent::{AgentCapability, AgentManifest, AgentResourceLimits, SchemaRef};
use kokonut_core::{CoreError, IntegrationDomain};
use kokonut_identity::MembershipRole;
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;

type ApiResult<T> = Result<T, CoreError>;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root is three levels above the canister crate")
        .to_path_buf()
}

fn wasm() -> Vec<u8> {
    let path = match std::env::var("KOKONUT_CORE_WASM") {
        Ok(path) => PathBuf::from(path),
        Err(_) => repo_root().join("target/wasm32-unknown-unknown/release/kokonut_core.wasm"),
    };
    std::fs::read(&path).unwrap_or_else(|error| {
        panic!(
            "cannot read the kokonut_core wasm at {}: {error}\nBuild it first with:\n  cargo build --release --target wasm32-unknown-unknown -p kokonut_core",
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

fn install(pic: &PocketIc) -> Principal {
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    canister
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

#[derive(candid::CandidType, serde::Deserialize)]
struct CoreProfile {
    principal_id: Principal,
    created_at_ns: u64,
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

fn configure(
    pic: &PocketIc,
    core: Principal,
    caller: Principal,
    domain: IntegrationDomain,
    canister: Principal,
) -> ApiResult<Principal> {
    update::<ApiResult<Principal>>(
        pic,
        core,
        caller,
        "configure_integration_canister",
        encode_args((domain, canister)).unwrap(),
    )
}

fn authorize(
    pic: &PocketIc,
    core: Principal,
    caller: Principal,
    domain: IntegrationDomain,
    organization_id: &str,
    location_id: &str,
    principal: Principal,
) -> ApiResult<MembershipRole> {
    update::<ApiResult<MembershipRole>>(
        pic,
        core,
        caller,
        "integration_authorize",
        encode_args((
            domain,
            organization_id.to_owned(),
            location_id.to_owned(),
            principal,
        ))
        .unwrap(),
    )
}

#[test]
fn integration_delegation_is_scoped_rotatable_revocable_and_survives_upgrade() {
    let pic = new_pocket_ic();
    let core = install(&pic);
    let owner = user(b"integration-owner");
    let member = user(b"integration-member");
    let outsider = user(b"integration-outsider");
    let strategy = user(b"integration-strategy-canister");
    let analytics = user(b"integration-analytics-canister");
    let successor_strategy = user(b"integration-strategy-successor");
    let current = pic.get_controllers(core)[0];
    pic.set_controllers(core, Some(current), vec![owner])
        .expect("the integration test needs a controller");

    create_profile(&pic, core, owner);
    let organization =
        create_organization(&pic, core, owner, "Kokonut Adelphi", "integration-org-1");
    let location = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "Adelphi North",
        "adelphi-north",
        "integration-location-1",
    );
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "integration-member-1",
    );

    assert!(matches!(
        configure(&pic, core, outsider, IntegrationDomain::Strategy, strategy),
        Err(CoreError::NotFound)
    ));
    assert!(matches!(
        configure(
            &pic,
            core,
            owner,
            IntegrationDomain::Strategy,
            Principal::anonymous()
        ),
        Err(CoreError::InvalidInput(_))
    ));
    assert_eq!(
        configure(&pic, core, owner, IntegrationDomain::Strategy, strategy)
            .expect("controller configures strategy"),
        strategy
    );
    assert_eq!(
        configure(&pic, core, owner, IntegrationDomain::Analytics, analytics)
            .expect("controller configures analytics"),
        analytics
    );

    assert_eq!(
        authorize(
            &pic,
            core,
            strategy,
            IntegrationDomain::Strategy,
            &organization.id,
            &location.id,
            owner,
        )
        .expect("strategy canister reads owner role"),
        MembershipRole::Owner
    );
    assert_eq!(
        authorize(
            &pic,
            core,
            strategy,
            IntegrationDomain::Strategy,
            &organization.id,
            &location.id,
            member,
        )
        .expect("strategy canister reads member role"),
        MembershipRole::Member
    );
    assert!(matches!(
        authorize(
            &pic,
            core,
            strategy,
            IntegrationDomain::Strategy,
            &organization.id,
            &location.id,
            outsider,
        ),
        Err(CoreError::NotFound)
    ));

    // A registered agent cannot become a human governance actor through the
    // delegated integration path, even if a membership row exists.
    let agent = user(b"integration-agent");
    let manifest = AgentManifest {
        version: 1,
        capabilities: vec![AgentCapability::GovernanceSnapshotRead],
        input_schema: SchemaRef {
            name: "input".to_owned(),
            version: 1,
            digest: "input-digest".to_owned(),
        },
        output_schema: SchemaRef {
            name: "output".to_owned(),
            version: 1,
            digest: "output-digest".to_owned(),
        },
        max_resource_limits: AgentResourceLimits {
            max_instructions: 1,
            max_cycles: 1,
            max_output_bytes: 1,
            max_tool_calls: 1,
        },
    };
    let _: kokonut_agent::AgentRegistration =
        update::<Result<kokonut_agent::AgentRegistration, CoreError>>(
            &pic,
            core,
            owner,
            "register_agent",
            encode_args((agent, manifest, "integration-agent-1".to_owned())).unwrap(),
        )
        .expect("owner registers agent");
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        agent,
        "integration-agent-member-1",
    );
    assert!(matches!(
        authorize(
            &pic,
            core,
            strategy,
            IntegrationDomain::Strategy,
            &organization.id,
            &location.id,
            agent,
        ),
        Err(CoreError::NotFound)
    ));
    assert!(matches!(
        authorize(
            &pic,
            core,
            analytics,
            IntegrationDomain::Strategy,
            &organization.id,
            &location.id,
            owner,
        ),
        Err(CoreError::NotFound)
    ));
    assert!(matches!(
        authorize(
            &pic,
            core,
            strategy,
            IntegrationDomain::Field,
            &organization.id,
            &location.id,
            owner,
        ),
        Err(CoreError::NotFound)
    ));
    assert!(matches!(
        authorize(
            &pic,
            core,
            strategy,
            IntegrationDomain::Strategy,
            &organization.id,
            "missing-location",
            owner,
        ),
        Err(CoreError::NotFound)
    ));

    assert_eq!(
        configure(
            &pic,
            core,
            owner,
            IntegrationDomain::Strategy,
            successor_strategy,
        )
        .expect("controller rotates strategy canister"),
        successor_strategy
    );
    assert!(matches!(
        authorize(
            &pic,
            core,
            strategy,
            IntegrationDomain::Strategy,
            &organization.id,
            &location.id,
            owner,
        ),
        Err(CoreError::NotFound)
    ));
    assert_eq!(
        authorize(
            &pic,
            core,
            successor_strategy,
            IntegrationDomain::Strategy,
            &organization.id,
            &location.id,
            member,
        )
        .expect("successor strategy canister reads the role"),
        MembershipRole::Member
    );

    pic.upgrade_canister(core, wasm(), encode_args(()).unwrap(), Some(owner))
        .expect("integration delegation must survive upgrade");
    assert_eq!(
        authorize(
            &pic,
            core,
            successor_strategy,
            IntegrationDomain::Strategy,
            &organization.id,
            &location.id,
            owner,
        )
        .expect("delegation survives upgrade"),
        MembershipRole::Owner
    );

    let _: CoreMembership = update::<Result<CoreMembership, CoreError>>(
        &pic,
        core,
        owner,
        "revoke_membership",
        encode_args((
            organization.id.clone(),
            member,
            "integration-member-revoke-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner revokes member");
    assert!(matches!(
        authorize(
            &pic,
            core,
            successor_strategy,
            IntegrationDomain::Strategy,
            &organization.id,
            &location.id,
            member,
        ),
        Err(CoreError::NotFound)
    ));
}
