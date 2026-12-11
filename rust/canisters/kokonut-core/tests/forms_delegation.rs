//! PocketIC coverage for the Forms-only core delegation method.
//!
//! The Forms canister is represented by a distinct principal. These tests do
//! not install the Forms canister; they prove the core trust boundary that the
//! Forms canister will call.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{AuditPage, CoreError, Membership, MembershipRole, Organization, Profile};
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
            "cannot read the kokonut_core wasm at {}: {error}\n\
             Build it first with:\n  \
             cargo build --release --target wasm32-unknown-unknown -p kokonut_core",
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

fn create_profile(pic: &PocketIc, canister: Principal, caller: Principal) -> Profile {
    update::<ApiResult<Profile>>(
        pic,
        canister,
        caller,
        "create_my_profile",
        encode_args(()).unwrap(),
    )
    .expect("profile creation")
}

fn create_organization(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    name: &str,
    key: &str,
) -> Organization {
    update::<ApiResult<Organization>>(
        pic,
        canister,
        caller,
        "create_organization",
        encode_args((name.to_owned(), key.to_owned())).unwrap(),
    )
    .expect("organization creation")
}

fn create_location(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    name: &str,
    slug: &str,
    key: &str,
) -> Location {
    let input = LocationInput {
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
    update::<ApiResult<Location>>(
        pic,
        canister,
        caller,
        "create_my_location",
        encode_args((input, key.to_owned())).unwrap(),
    )
    .expect("location creation")
}

fn add_member(
    pic: &PocketIc,
    canister: Principal,
    owner: Principal,
    organization_id: &str,
    member: Principal,
    key: &str,
) -> Membership {
    update::<ApiResult<Membership>>(
        pic,
        canister,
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
    .expect("member grant")
}

fn configure_forms(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    forms: Principal,
) -> ApiResult<Principal> {
    update::<ApiResult<Principal>>(
        pic,
        canister,
        caller,
        "configure_forms_canister",
        encode_args((forms,)).unwrap(),
    )
}

fn forms_authorize(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    location_id: &str,
    principal: Principal,
) -> ApiResult<MembershipRole> {
    update::<ApiResult<MembershipRole>>(
        pic,
        canister,
        caller,
        "forms_authorize",
        encode_args((
            organization_id.to_owned(),
            location_id.to_owned(),
            principal,
        ))
        .unwrap(),
    )
}

fn audit(pic: &PocketIc, canister: Principal, caller: Principal) -> AuditPage {
    update::<ApiResult<AuditPage>>(
        pic,
        canister,
        caller,
        "list_my_audit",
        encode_args((None::<u64>, None::<u16>)).unwrap(),
    )
    .expect("controller audit")
}

#[test]
fn forms_delegation_is_controller_configured_scoped_and_upgrade_safe() {
    let pic = new_pocket_ic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let current = pic.get_controllers(canister)[0];
    let owner = user(b"forms-delegation-owner");
    let outsider = user(b"forms-delegation-outsider");
    let forms = user(b"forms-canister-principal");
    let replacement_forms = user(b"forms-canister-replacement");
    let member = user(b"forms-delegation-member");
    let stranger = user(b"forms-delegation-stranger");
    pic.set_controllers(canister, Some(current), vec![owner])
        .expect("owner controller");

    create_profile(&pic, canister, owner);
    let organization = create_organization(&pic, canister, owner, "Kokonut Adelphi", "forms-org-1");
    let location = create_location(
        &pic,
        canister,
        owner,
        &organization.id,
        "Adelphi North",
        "adelphi-north",
        "forms-location-1",
    );
    add_member(
        &pic,
        canister,
        owner,
        &organization.id,
        member,
        "forms-member-1",
    );
    let other_org = create_organization(&pic, canister, owner, "Other Org", "forms-org-2");
    let other_location = create_location(
        &pic,
        canister,
        owner,
        &other_org.id,
        "Other Location",
        "other-location",
        "forms-location-2",
    );

    assert!(matches!(
        configure_forms(&pic, canister, outsider, forms),
        Err(CoreError::NotFound)
    ));
    assert!(matches!(
        configure_forms(&pic, canister, owner, Principal::anonymous()),
        Err(CoreError::InvalidInput(_))
    ));
    assert_eq!(
        configure_forms(&pic, canister, owner, forms).expect("controller configures Forms"),
        forms
    );

    assert!(matches!(
        forms_authorize(
            &pic,
            canister,
            outsider,
            &organization.id,
            &location.id,
            owner
        ),
        Err(CoreError::NotFound)
    ));
    assert_eq!(
        forms_authorize(&pic, canister, forms, &organization.id, &location.id, owner)
            .expect("owner role"),
        MembershipRole::Owner
    );
    assert_eq!(
        forms_authorize(
            &pic,
            canister,
            forms,
            &organization.id,
            &location.id,
            member
        )
        .expect("member role"),
        MembershipRole::Member
    );
    assert!(matches!(
        forms_authorize(
            &pic,
            canister,
            forms,
            &organization.id,
            &location.id,
            stranger
        ),
        Err(CoreError::NotFound)
    ));
    assert!(matches!(
        forms_authorize(
            &pic,
            canister,
            forms,
            &organization.id,
            &other_location.id,
            owner
        ),
        Err(CoreError::NotFound)
    ));
    assert!(matches!(
        forms_authorize(&pic, canister, forms, &other_org.id, &location.id, owner),
        Err(CoreError::NotFound)
    ));

    assert_eq!(
        configure_forms(&pic, canister, owner, replacement_forms)
            .expect("controller rotates Forms"),
        replacement_forms
    );
    assert!(matches!(
        forms_authorize(&pic, canister, forms, &organization.id, &location.id, owner),
        Err(CoreError::NotFound)
    ));
    assert_eq!(
        forms_authorize(
            &pic,
            canister,
            replacement_forms,
            &organization.id,
            &location.id,
            member
        )
        .expect("replacement Forms role"),
        MembershipRole::Member
    );

    let controller_audit = audit(&pic, canister, owner);
    assert_eq!(
        controller_audit
            .entries
            .iter()
            .filter(|entry| entry.action == "forms_canister_configured")
            .count(),
        2,
        "configuration and rotation must be audited"
    );

    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(owner))
        .expect("core upgrade");
    assert_eq!(
        forms_authorize(
            &pic,
            canister,
            replacement_forms,
            &organization.id,
            &location.id,
            owner
        )
        .expect("delegation config survives upgrade"),
        MembershipRole::Owner
    );
}
