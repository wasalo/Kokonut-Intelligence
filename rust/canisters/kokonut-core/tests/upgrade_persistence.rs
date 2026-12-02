//! PocketIC acceptance tests for the ICP identity foundation.
//!
//! These are the canister-level counterpart to the pure unit tests in
//! `kokonut-policy`. They install the real `kokonut_core` Wasm, drive update
//! calls as distinct principals, and then replace the Wasm module with an
//! upgrade so that stable-memory persistence is exercised the way production
//! upgrades exercise it.
//!
//! Requirements (both are resolved from the environment or from the repository
//! defaults; nothing is downloaded by the test itself):
//!
//! - `POCKET_IC_BIN` or `target/pocket-ic-bin/pocket-ic`: the PocketIC server.
//! - `KOKONUT_CORE_WASM` or `target/wasm32-unknown-unknown/release/kokonut_core.wasm`.
//!
//! `scripts/ci-icp-pocket-ic.sh` provisions both and runs `cargo test`.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_core::{CoreError, Membership, Organization, Profile};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;

type ApiResult<T> = Result<T, CoreError>;

fn repo_root() -> PathBuf {
    // tests/ -> kokonut-core/ -> canisters/ -> rust/ -> repository root
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .expect("repository root is four levels above the canister crate")
        .to_path_buf()
}

fn pocket_ic_server() -> PathBuf {
    if let Ok(path) = std::env::var("POCKET_IC_BIN") {
        return PathBuf::from(path);
    }
    // The builder falls back to a `pocket-ic` on PATH when no path is supplied,
    // so only force an explicit binary when the local copy exists.
    repo_root().join("target/pocket-ic-bin/pocket-ic")
}

fn core_wasm() -> Vec<u8> {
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
    let server = pocket_ic_server();
    if server.exists() {
        builder = builder.with_server_binary(server);
    }
    builder.build()
}

fn install_core(pic: &PocketIc, wasm: Vec<u8>) -> Principal {
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm, candid::encode_args(()).unwrap(), None);
    canister
}

/// A self-authenticating principal stands in for an Internet Identity
/// delegation: it is non-anonymous and stable across calls.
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

fn unit_args() -> Vec<u8> {
    encode_args(()).unwrap()
}

fn text_args(value: &str) -> Vec<u8> {
    encode_args((value.to_owned(),)).unwrap()
}

fn create_profile(pic: &PocketIc, canister: Principal, caller: Principal) -> Profile {
    update::<ApiResult<Profile>>(pic, canister, caller, "create_my_profile", unit_args())
        .expect("profile creation should succeed for a fresh principal")
}

fn get_profile(pic: &PocketIc, canister: Principal, caller: Principal) -> ApiResult<Profile> {
    update::<ApiResult<Profile>>(pic, canister, caller, "get_my_profile", unit_args())
}

fn create_organization(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    name: &str,
    key: &str,
) -> ApiResult<Organization> {
    let payload = encode_args((name.to_owned(), key.to_owned())).unwrap();
    update::<ApiResult<Organization>>(pic, canister, caller, "create_organization", payload)
}

fn get_organization(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
) -> ApiResult<Organization> {
    update::<ApiResult<Organization>>(
        pic,
        canister,
        caller,
        "get_my_organization",
        text_args(organization_id),
    )
}

fn get_membership(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
) -> ApiResult<Membership> {
    update::<ApiResult<Membership>>(
        pic,
        canister,
        caller,
        "get_my_membership",
        text_args(organization_id),
    )
}

fn upgrade(pic: &PocketIc, canister: Principal, wasm: Vec<u8>) {
    pic.upgrade_canister(canister, wasm, unit_args(), None)
        .expect("canister upgrade must succeed");
}

#[test]
fn profile_organization_and_membership_survive_a_canister_upgrade() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let alice = user(b"alice");

    assert_eq!(
        query::<Principal>(
            &pic,
            canister,
            Principal::anonymous(),
            "whoami",
            unit_args()
        ),
        Principal::anonymous()
    );

    let profile = create_profile(&pic, canister, alice);
    assert_eq!(profile.principal_id, alice);

    let organization = create_organization(&pic, canister, alice, "Adelphi", "req-adelphi-1")
        .expect("organization creation should succeed for the owner");

    let membership = get_membership(&pic, canister, alice, &organization.id)
        .expect("the creator must hold a membership");
    assert_eq!(membership.role, "owner");
    assert_eq!(membership.principal_id, alice);

    // Replace the Wasm module. Stable memory must carry every record across.
    upgrade(&pic, canister, wasm);

    let profile_after = get_profile(&pic, canister, alice)
        .expect("profile must survive an upgrade; a fresh heap would return NotFound");
    assert_eq!(profile_after.principal_id, alice);
    assert_eq!(profile_after.created_at_ns, profile.created_at_ns);

    let organization_after = get_organization(&pic, canister, alice, &organization.id)
        .expect("organization must survive an upgrade");
    assert_eq!(organization_after.id, organization.id);
    assert_eq!(organization_after.name, "Adelphi");
    assert_eq!(organization_after.owner, alice);
    assert_eq!(organization_after.created_at_ns, organization.created_at_ns);

    let membership_after = get_membership(&pic, canister, alice, &organization.id)
        .expect("membership must survive an upgrade");
    assert_eq!(membership_after.role, "owner");
    assert_eq!(membership_after.created_at_ns, membership.created_at_ns);
}

#[test]
fn idempotency_receipts_survive_an_upgrade_and_still_reject_conflicts() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let alice = user(b"alice");
    create_profile(&pic, canister, alice);

    let first = create_organization(&pic, canister, alice, "Adelphi", "req-replay-1")
        .expect("first submission succeeds");

    // Same key, same name: returns the original record rather than a duplicate.
    let replay = create_organization(&pic, canister, alice, "Adelphi", "req-replay-1")
        .expect("a replayed request must resolve to the original organization");
    assert_eq!(replay.id, first.id);

    upgrade(&pic, canister, wasm);

    let replay_after_upgrade =
        create_organization(&pic, canister, alice, "Adelphi", "req-replay-1")
            .expect("the idempotency receipt must survive an upgrade");
    assert_eq!(replay_after_upgrade.id, first.id);

    // Same key with a different payload must be refused, not silently accepted.
    let conflict = create_organization(&pic, canister, alice, "Adelphi North", "req-replay-1");
    assert!(
        matches!(conflict, Err(CoreError::IdempotencyConflict)),
        "a reused key with different content must conflict, got {conflict:?}"
    );
}

#[test]
fn organization_counter_survives_an_upgrade_without_id_reuse() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let alice = user(b"alice");
    create_profile(&pic, canister, alice);

    let first = create_organization(&pic, canister, alice, "Adelphi", "req-counter-1")
        .expect("first organization");
    let second = create_organization(&pic, canister, alice, "Kokonut North", "req-counter-2")
        .expect("second organization");
    assert_ne!(
        first.id, second.id,
        "ids must be distinct within one module instance"
    );

    upgrade(&pic, canister, wasm);

    let third = create_organization(&pic, canister, alice, "Kokonut South", "req-counter-3")
        .expect("organization creation must keep working after an upgrade");
    assert_ne!(
        third.id, first.id,
        "the counter must not restart after an upgrade"
    );
    assert_ne!(
        third.id, second.id,
        "the counter must not restart after an upgrade"
    );
}

#[test]
fn a_second_principal_cannot_read_another_owners_organization() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let alice = user(b"alice");
    let bob = user(b"bob");

    create_profile(&pic, canister, alice);
    create_profile(&pic, canister, bob);

    let organization = create_organization(&pic, canister, alice, "Adelphi", "req-tenant-1")
        .expect("owner creates the organization");

    // Root of the trust model: scope comes from the caller, not the payload.
    let denied = get_organization(&pic, canister, bob, &organization.id);
    assert!(
        matches!(denied, Err(CoreError::NotFound)),
        "a non-member must not distinguish a real organization from a missing one, got {denied:?}"
    );

    let no_membership = get_membership(&pic, canister, bob, &organization.id);
    assert!(
        matches!(no_membership, Err(CoreError::NotFound)),
        "a non-member must not read the membership record, got {no_membership:?}"
    );

    // The owner is still authorized, so the denial is scope-specific.
    assert!(get_organization(&pic, canister, alice, &organization.id).is_ok());
}

#[test]
fn an_unregistered_principal_cannot_create_an_organization() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let carol = user(b"carol");

    // No profile exists for carol, so the dependency check must refuse.
    let result = create_organization(&pic, canister, carol, "Ghost Org", "req-ghost-1");
    assert!(
        matches!(result, Err(CoreError::NotFound)),
        "organization creation must require an existing profile, got {result:?}"
    );

    assert!(
        matches!(get_profile(&pic, canister, carol), Err(CoreError::NotFound)),
        "no profile record should have been created as a side effect"
    );
}

#[test]
fn invalid_input_is_rejected_before_any_state_is_written() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let alice = user(b"alice");
    create_profile(&pic, canister, alice);

    let blank_name = create_organization(&pic, canister, alice, "   ", "req-invalid-1");
    assert!(
        matches!(blank_name, Err(CoreError::InvalidInput(_))),
        "a blank name must be rejected, got {blank_name:?}"
    );

    let short_key = create_organization(&pic, canister, alice, "Adelphi", "short");
    assert!(
        matches!(short_key, Err(CoreError::InvalidInput(_))),
        "an idempotency key below the minimum length must be rejected, got {short_key:?}"
    );

    let bad_key = create_organization(&pic, canister, alice, "Adelphi", "req invalid key!");
    assert!(
        matches!(bad_key, Err(CoreError::InvalidInput(_))),
        "an idempotency key outside the allowed alphabet must be rejected, got {bad_key:?}"
    );

    // A rejected submission must not leave a receipt or an organization behind.
    let retry = create_organization(&pic, canister, alice, "Adelphi", "req-valid-key-1");
    assert!(
        retry.is_ok(),
        "a rejected request must not poison later valid requests, got {retry:?}"
    );
}
