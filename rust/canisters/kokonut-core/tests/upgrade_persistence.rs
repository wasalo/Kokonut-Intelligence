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
use kokonut_core::{CoreError, Membership, MembershipRole, Organization, Profile, StorageState};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;

type ApiResult<T> = Result<T, CoreError>;

fn repo_root() -> PathBuf {
    // kokonut-core/ -> canisters/ -> rust/ -> repository root.
    //
    // `CARGO_MANIFEST_DIR` is the *crate* directory, not the tests directory, so
    // this is three levels up. Counting from the tests directory gives four and
    // lands one level above the repository, which is why the local run looked for
    // `target/` outside the checkout. CI never saw it: `ci-icp-pocket-ic.sh` always
    // sets `KOKONUT_CORE_WASM`, so this path was skipped.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root is three levels above the canister crate")
        .to_path_buf();
    // Assert the premise rather than trusting the count: a layout change must fail
    // here, not silently resolve to the wrong directory.
    assert!(
        root.join("icp.yaml").is_file(),
        "{} is not the repository root: no icp.yaml",
        root.display()
    );
    root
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
    assert_eq!(membership.role, MembershipRole::Owner);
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
    assert_eq!(membership_after.role, MembershipRole::Owner);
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

// --- storage version contract ------------------------------------------------

fn storage_state(pic: &PocketIc, canister: Principal, caller: Principal) -> StorageState {
    query::<StorageState>(pic, canister, caller, "storage_state", unit_args())
}

#[test]
fn a_fresh_install_reports_the_storage_version_contract() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());

    let state = storage_state(&pic, canister, Principal::anonymous());

    assert_eq!(
        state.current_record_version,
        kokonut_storage::CURRENT_RECORD_VERSION,
        "the canister must advertise the version every new record is written at"
    );
    assert_eq!(
        state.first_supported_version,
        kokonut_storage::FIRST_SUPPORTED_VERSION
    );
    assert_eq!(
        state.migrated_through_sequence, None,
        "nothing has been migrated before the first sweep"
    );
}

#[test]
fn the_migration_cursor_survives_an_upgrade() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let alice = user(b"alice");
    create_profile(&pic, canister, alice);
    create_organization(&pic, canister, alice, "Adelphi", "req-migrate-1").expect("organization");

    // The first upgrade runs a bounded sweep, which advances the durable
    // cursor past the audit records written before it.
    pic.upgrade_canister(canister, wasm.clone(), unit_args(), None)
        .expect("first upgrade runs the post_upgrade sweep");

    let after_first = storage_state(&pic, canister, alice);
    assert_eq!(
        after_first.migrated_through_sequence,
        Some(1),
        "two audit events exist (sequence 0 and 1), so the cursor must end at 1"
    );
    assert_eq!(
        after_first.migration_target_version,
        kokonut_storage::CURRENT_RECORD_VERSION
    );

    // A second upgrade must re-read the persisted cursor, not reset it.
    pic.upgrade_canister(canister, wasm, unit_args(), None)
        .expect("second upgrade");
    let after_second = storage_state(&pic, canister, alice);

    assert_eq!(
        after_second.migrated_through_sequence, after_first.migrated_through_sequence,
        "the migration cursor must survive a module replacement"
    );

    // The records written before the sweeps are still readable, which is what
    // makes the cursor meaningful rather than decorative.
    assert!(get_organization(&pic, canister, alice, "org-0000000000000000").is_ok());
}

#[test]
fn records_written_after_a_sweep_are_readable_without_another_sweep() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let alice = user(b"alice");
    create_profile(&pic, canister, alice);

    pic.upgrade_canister(canister, wasm, unit_args(), None)
        .expect("upgrade");
    let cursor_after_first = storage_state(&pic, canister, alice).migrated_through_sequence;

    // Write at the current version after the sweep has already run.
    let organization =
        create_organization(&pic, canister, alice, "Kokonut North", "req-post-sweep-1")
            .expect("organization after the sweep");

    assert!(
        get_organization(&pic, canister, alice, &organization.id).is_ok(),
        "a record written after the sweep must be readable immediately; \
         reads are strict and never migrate on the fly"
    );
    assert_eq!(
        storage_state(&pic, canister, alice).migrated_through_sequence,
        cursor_after_first,
        "a post-sweep write must not move the migration cursor"
    );
}

// --- scoped audit read path --------------------------------------------------

use kokonut_core::{AuditEntry, AuditPage};

fn organization_audit(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after: Option<u64>,
    limit: Option<u16>,
) -> Result<AuditPage, CoreError> {
    let payload = candid::encode_args((organization_id.to_owned(), after, limit)).unwrap();
    update::<Result<AuditPage, CoreError>>(
        pic,
        canister,
        caller,
        "list_organization_audit",
        payload,
    )
}

fn my_audit(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    after: Option<u64>,
    limit: Option<u16>,
) -> Result<AuditPage, CoreError> {
    let payload = candid::encode_args((after, limit)).unwrap();
    update::<Result<AuditPage, CoreError>>(pic, canister, caller, "list_my_audit", payload)
}

#[test]
fn an_owner_can_read_their_organizations_audit_history() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let alice = user(b"alice");
    create_profile(&pic, canister, alice);
    let organization =
        create_organization(&pic, canister, alice, "Adelphi", "req-audit-1").expect("organization");

    let page = organization_audit(&pic, canister, alice, &organization.id, None, None)
        .expect("the owner may read the organization audit");

    assert_eq!(
        page.entries.len(),
        1,
        "one organization event exists for Adelphi"
    );
    let entry: &AuditEntry = &page.entries[0];
    assert_eq!(entry.action, "organization_created");
    assert_eq!(entry.subject_kind, "organization");
    assert_eq!(entry.subject_id, organization.id);
    assert_eq!(entry.actor, alice);
    assert_eq!(entry.sequence, 1);
    assert_eq!(page.next_after_sequence, None, "the log was fully read");
    assert_eq!(
        page.scanned, 2,
        "the profile event was examined and filtered out"
    );
}

#[test]
fn a_non_member_cannot_read_an_organizations_audit_history() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let alice = user(b"alice");
    let bob = user(b"bob");
    create_profile(&pic, canister, alice);
    create_profile(&pic, canister, bob);
    let organization =
        create_organization(&pic, canister, alice, "Adelphi", "req-audit-2").expect("organization");

    let denied = organization_audit(&pic, canister, bob, &organization.id, None, None);
    assert!(
        matches!(denied, Err(CoreError::NotFound)),
        "a non-member must not distinguish a real organization from a missing one, got {denied:?}"
    );

    // A missing organization is indistinguishable from an unauthorized one.
    let missing = organization_audit(&pic, canister, bob, "org-00000000deadbeef", None, None);
    assert!(matches!(missing, Err(CoreError::NotFound)));
}

#[test]
fn an_organization_audit_does_not_expose_another_organizations_events() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let alice = user(b"alice");
    let bob = user(b"bob");
    create_profile(&pic, canister, alice);
    create_profile(&pic, canister, bob);

    let alice_org = create_organization(&pic, canister, alice, "Adelphi", "req-tenant-a")
        .expect("alice organization");
    let bob_org = create_organization(&pic, canister, bob, "Kokonut North", "req-tenant-b")
        .expect("bob organization");
    create_organization(&pic, canister, alice, "Adelphi South", "req-tenant-c")
        .expect("alice second organization");

    let alice_page = organization_audit(&pic, canister, alice, &alice_org.id, None, Some(100))
        .expect("alice reads her organization");
    let bob_page = organization_audit(&pic, canister, bob, &bob_org.id, None, Some(100))
        .expect("bob reads his organization");

    assert!(
        alice_page
            .entries
            .iter()
            .all(|entry| entry.subject_id == alice_org.id),
        "every entry must belong to the requested organization"
    );
    assert!(
        alice_page
            .entries
            .iter()
            .all(|entry| !entry.subject_id.contains(&bob_org.id)),
        "another tenant's events must never appear"
    );
    assert_eq!(bob_page.entries.len(), 1);
    assert_eq!(bob_page.entries[0].subject_id, bob_org.id);
}

#[test]
fn an_audit_read_pages_through_every_record_exactly_once() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let alice = user(b"alice");
    create_profile(&pic, canister, alice);
    for (index, key) in ["req-page-1", "req-page-2", "req-page-3", "req-page-4"]
        .iter()
        .enumerate()
    {
        create_organization(&pic, canister, alice, &format!("Farm {index}"), key)
            .expect("organization");
    }
    let organizations =
        organization_audit(&pic, canister, alice, "org-0000000000000000", None, Some(1))
            .expect("read one");

    // Walk the caller's own audit with a page size of one and collect sequences.
    let mut sequences: Vec<u64> = Vec::new();
    let mut cursor: Option<u64> = None;
    let mut pages = 0;
    loop {
        let page = my_audit(&pic, canister, alice, cursor, Some(1)).expect("page");
        sequences.extend(page.entries.iter().map(|entry| entry.sequence));
        pages += 1;
        assert!(pages < 20, "paging must terminate");
        match page.next_after_sequence {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }

    let mut expected: Vec<u64> = (0..5).collect();
    expected.sort_unstable();
    assert_eq!(
        sequences, expected,
        "every one of the five audit records was returned exactly once, in order"
    );
    assert_eq!(
        organizations.entries.len(),
        1,
        "a limit of one is honoured for the organization scope too"
    );
}

#[test]
fn a_caller_only_sees_their_own_records_in_the_self_audit() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let alice = user(b"alice");
    let bob = user(b"bob");
    create_profile(&pic, canister, alice);
    create_profile(&pic, canister, bob);
    create_organization(&pic, canister, bob, "Kokonut North", "req-self-b")
        .expect("bob organization");

    let alice_page = my_audit(&pic, canister, alice, None, Some(100)).expect("alice self audit");

    assert!(
        alice_page.entries.iter().all(|entry| entry.actor == alice),
        "the self audit must not surface another principal's records"
    );
    assert_eq!(alice_page.entries.len(), 1, "alice created one profile");
    assert_eq!(alice_page.entries[0].action, "profile_created");
}

#[test]
fn an_audit_page_rejects_a_bad_limit() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let alice = user(b"alice");
    create_profile(&pic, canister, alice);

    assert!(matches!(
        my_audit(&pic, canister, alice, None, Some(0)),
        Err(CoreError::InvalidInput(_))
    ));
    assert!(matches!(
        my_audit(&pic, canister, alice, None, Some(1_000)),
        Err(CoreError::InvalidInput(_))
    ));
}

// --- Phase 1 exit criterion: multi-principal and multi-organization tests pass ---
//
// The tests above establish denial one direction at a time. These establish that
// two principals and two organizations are actually independent: each positive
// read succeeds for its owner and no read bleeds into the other tenant. A denial
// test alone would pass against a canister that denies everybody.
//
// Scope note, recorded rather than implied: every membership in these tests is the
// owner membership created with the organization. There is no add-member method
// yet, so a non-owner membership cannot be constructed here, and the
// member-grant path is covered only by the `kokonut-policy` unit tests.

#[test]
fn two_principals_each_own_an_organization_and_read_only_their_own() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let alice = user(b"alice");
    let bob = user(b"bob");

    create_profile(&pic, canister, alice);
    create_profile(&pic, canister, bob);

    let adelphi = create_organization(&pic, canister, alice, "Adelphi", "req-multi-alice")
        .expect("alice creates her organization");
    let kibuye = create_organization(&pic, canister, bob, "Kibuye", "req-multi-bob")
        .expect("bob creates his organization");

    assert_ne!(
        adelphi.id, kibuye.id,
        "two organizations must not share an id"
    );
    assert_eq!(adelphi.owner, alice);
    assert_eq!(kibuye.owner, bob);

    // Both positive paths, so the denials below cannot pass vacuously.
    let alice_own = get_organization(&pic, canister, alice, &adelphi.id)
        .expect("alice reads her own organization");
    let bob_own =
        get_organization(&pic, canister, bob, &kibuye.id).expect("bob reads his own organization");
    assert_eq!(alice_own.name, "Adelphi");
    assert_eq!(bob_own.name, "Kibuye");

    // Both directions. The existing test only asserts one.
    let alice_into_bob = get_organization(&pic, canister, alice, &kibuye.id);
    let bob_into_alice = get_organization(&pic, canister, bob, &adelphi.id);
    assert!(
        matches!(alice_into_bob, Err(CoreError::NotFound)),
        "alice must not read bob's organization, got {alice_into_bob:?}"
    );
    assert!(
        matches!(bob_into_alice, Err(CoreError::NotFound)),
        "bob must not read alice's organization, got {bob_into_alice:?}"
    );
}

#[test]
fn one_principal_can_own_two_organizations_and_reads_each_distinctly() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let alice = user(b"alice");
    create_profile(&pic, canister, alice);

    let first = create_organization(&pic, canister, alice, "Adelphi", "req-multi-org-1")
        .expect("first organization");
    let second = create_organization(&pic, canister, alice, "Kibuye", "req-multi-org-2")
        .expect("second organization");

    assert_ne!(first.id, second.id, "organization ids must not be reused");

    // Reading by id must return the organization that id names, not the most recent.
    let read_first = get_organization(&pic, canister, alice, &first.id).expect("first read");
    let read_second = get_organization(&pic, canister, alice, &second.id).expect("second read");
    assert_eq!(
        (read_first.name.as_str(), read_second.name.as_str()),
        ("Adelphi", "Kibuye")
    );
    assert_eq!(read_first.id, first.id);
    assert_eq!(read_second.id, second.id);

    // The same principal holding two organizations must not merge their memberships.
    let first_membership =
        get_membership(&pic, canister, alice, &first.id).expect("membership in the first");
    let second_membership =
        get_membership(&pic, canister, alice, &second.id).expect("membership in the second");
    assert_eq!(first_membership.organization_id, first.id);
    assert_eq!(second_membership.organization_id, second.id);
}

#[test]
fn each_principals_membership_record_belongs_to_that_principal_only() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let alice = user(b"alice");
    let bob = user(b"bob");
    create_profile(&pic, canister, alice);
    create_profile(&pic, canister, bob);

    let adelphi = create_organization(&pic, canister, alice, "Adelphi", "req-multi-mem")
        .expect("organization");

    let alice_membership = get_membership(&pic, canister, alice, &adelphi.id)
        .expect("the owner reads their membership");
    assert_eq!(alice_membership.principal_id, alice);
    assert_eq!(alice_membership.role, MembershipRole::Owner);

    // Bob is a registered principal without a membership in this organization. The
    // membership exists and is readable by alice, so this denial is about scope and
    // not about absence.
    let bob_read = get_membership(&pic, canister, bob, &adelphi.id);
    assert!(
        matches!(bob_read, Err(CoreError::NotFound)),
        "a principal without a membership must be denied, got {bob_read:?}"
    );
}

#[test]
fn each_principal_sees_only_their_own_audit_after_both_act() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let alice = user(b"alice");
    let bob = user(b"bob");
    create_profile(&pic, canister, alice);
    create_profile(&pic, canister, bob);

    let adelphi = create_organization(&pic, canister, alice, "Adelphi", "req-multi-audit-alice")
        .expect("alice's organization");
    create_organization(&pic, canister, bob, "Kibuye", "req-multi-audit-bob")
        .expect("bob's organization");

    // Both principals have now written into the same canister, so a self-audit that
    // ignored the caller would return entries from both.
    let alice_page = my_audit(&pic, canister, alice, None, None).expect("alice self-audit");
    let bob_page = my_audit(&pic, canister, bob, None, None).expect("bob self-audit");

    assert!(!alice_page.entries.is_empty(), "alice has written events");
    assert!(!bob_page.entries.is_empty(), "bob has written events");
    for entry in &alice_page.entries {
        assert_eq!(
            entry.actor, alice,
            "alice's self-audit returned another principal's event"
        );
    }
    for entry in &bob_page.entries {
        assert_eq!(
            entry.actor, bob,
            "bob's self-audit returned another principal's event"
        );
    }

    // And the organization audit stays inside its own tenant.
    let audit = organization_audit(&pic, canister, alice, &adelphi.id, None, None)
        .expect("alice reads her organization audit");
    assert!(
        audit
            .entries
            .iter()
            .all(|entry| entry.subject_id == adelphi.id),
        "an organization audit must not expose another organization's events"
    );
}
