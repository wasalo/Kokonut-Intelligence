//! Disposable PocketIC recovery rehearsal for Phase 7.
//!
//! This is not a production backup or owner acceptance. It exercises the real
//! canister snapshot/restore path against stable registry, audit, idempotency,
//! and geospatial state, then verifies replay safety and an upgrade.
//!
//! Requirements are the same as `upgrade_persistence.rs`:
//! - `POCKET_IC_BIN` or `target/pocket-ic-bin/pocket-ic`.
//! - `KOKONUT_CORE_WASM` or the local release Wasm.

use std::path::PathBuf;
use std::time::Instant;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    AuditPage, CoreError, GeoPoint, GeoPolygon, GeoPolygonInput, GeoPolygonPage, GeoPolygonRecord,
    Membership, MembershipRole, Organization, OrganizationPage, Profile,
};
use pocket_ic::{PocketIc, PocketIcBuilder, Snapshot};
use serde::de::DeserializeOwned;

type ApiResult<T> = Result<T, CoreError>;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root is three levels above the canister crate")
        .to_path_buf()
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

fn create_profile(pic: &PocketIc, canister: Principal, caller: Principal) -> Profile {
    update::<ApiResult<Profile>>(
        pic,
        canister,
        caller,
        "create_my_profile",
        encode_args(()).unwrap(),
    )
    .expect("profile creation should succeed for a fresh principal")
}

fn create_organization(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    name: &str,
    key: &str,
) -> ApiResult<Organization> {
    update::<ApiResult<Organization>>(
        pic,
        canister,
        caller,
        "create_organization",
        encode_args((name.to_owned(), key.to_owned())).unwrap(),
    )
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
        encode_args((organization_id.to_owned(),)).unwrap(),
    )
}

fn add_member(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    principal: Principal,
    role: MembershipRole,
    key: &str,
) -> ApiResult<Membership> {
    update::<ApiResult<Membership>>(
        pic,
        canister,
        caller,
        "add_member",
        encode_args((organization_id.to_owned(), principal, role, key.to_owned())).unwrap(),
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
        encode_args((organization_id.to_owned(),)).unwrap(),
    )
}

fn list_organizations(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
) -> ApiResult<OrganizationPage> {
    update::<ApiResult<OrganizationPage>>(
        pic,
        canister,
        caller,
        "list_my_organizations",
        encode_args((None::<String>, None::<u16>)).unwrap(),
    )
}

fn create_location(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    name: &str,
    slug: &str,
    key: &str,
) -> ApiResult<Location> {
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
}

fn get_location(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    location_id: &str,
) -> ApiResult<Location> {
    update::<ApiResult<Location>>(
        pic,
        canister,
        caller,
        "get_my_location",
        encode_args((organization_id.to_owned(), location_id.to_owned())).unwrap(),
    )
}

fn point(x: i64, y: i64) -> GeoPoint {
    GeoPoint {
        x: x * 10_000_000,
        y: y * 10_000_000,
    }
}

fn make_polygon_input(organization_id: &str, polygon_key: &str) -> GeoPolygonInput {
    GeoPolygonInput {
        organization_id: organization_id.to_owned(),
        polygon_key: polygon_key.to_owned(),
        polygon: GeoPolygon {
            outer: vec![
                point(0, 0),
                point(0, 4),
                point(4, 4),
                point(4, 0),
                point(0, 0),
            ],
            holes: vec![],
        },
    }
}

fn create_polygon(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: &GeoPolygonInput,
    key: &str,
) -> ApiResult<GeoPolygonRecord> {
    update::<ApiResult<GeoPolygonRecord>>(
        pic,
        canister,
        caller,
        "create_geo_polygon",
        encode_args((input.clone(), key.to_owned())).unwrap(),
    )
}

fn get_polygon(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    polygon_key: &str,
) -> ApiResult<GeoPolygonRecord> {
    query::<ApiResult<GeoPolygonRecord>>(
        pic,
        canister,
        caller,
        "get_geo_polygon",
        encode_args((organization_id.to_owned(), polygon_key.to_owned())).unwrap(),
    )
}

fn list_polygons(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
) -> ApiResult<GeoPolygonPage> {
    query::<ApiResult<GeoPolygonPage>>(
        pic,
        canister,
        caller,
        "list_geo_polygons",
        encode_args((organization_id.to_owned(), None::<String>, None::<u16>)).unwrap(),
    )
}

fn my_audit(pic: &PocketIc, canister: Principal, caller: Principal) -> ApiResult<AuditPage> {
    update::<ApiResult<AuditPage>>(
        pic,
        canister,
        caller,
        "list_my_audit",
        encode_args((None::<u64>, None::<u16>)).unwrap(),
    )
}

fn audit_sequences(page: &AuditPage) -> Vec<u64> {
    page.entries.iter().map(|entry| entry.sequence).collect()
}

fn snapshot_controller(pic: &PocketIc, canister: Principal) -> Principal {
    let current = pic.get_controllers(canister)[0];
    let controller = user(b"phase7-recovery-controller");
    pic.set_controllers(canister, Some(current), vec![controller])
        .expect("the canister controller should be replaceable in the disposable rehearsal");
    controller
}

#[test]
fn snapshot_restores_stable_state_replay_conflict_and_upgrade() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm.clone(), encode_args(()).unwrap(), None);
    let controller = snapshot_controller(&pic, canister);
    let owner = user(b"phase7-recovery-owner");
    let member = user(b"phase7-recovery-member");
    let attacker = user(b"phase7-recovery-attacker");

    create_profile(&pic, canister, owner);
    let organization = create_organization(&pic, canister, owner, "Kokonut Adelphi", "before-org")
        .expect("the pre-snapshot organization must be created");
    let location = create_location(
        &pic,
        canister,
        owner,
        &organization.id,
        "Adelphi North",
        "adelphi-north",
        "before-location",
    )
    .expect("the pre-snapshot location must be created");
    let polygon_input = make_polygon_input(&organization.id, "adelphi-polygon");
    let polygon = create_polygon(&pic, canister, owner, &polygon_input, "before-polygon-key")
        .expect("the pre-snapshot polygon must be created");
    let audit_before = my_audit(&pic, canister, owner).expect("pre-snapshot audit");
    assert!(!audit_before.entries.is_empty());

    // A snapshot must be a controller-authorized management operation. Stop the
    // canister first so the captured Wasm + stable memory form one checkpoint.
    pic.stop_canister(canister, Some(controller))
        .expect("the controller must be able to stop the disposable canister");
    assert!(
        pic.take_canister_snapshot(canister, Some(attacker), None)
            .is_err(),
        "a non-controller must not be able to take a snapshot"
    );
    let snapshot: Snapshot = pic
        .take_canister_snapshot(canister, Some(controller), None)
        .expect("the controller must be able to take a snapshot");
    assert!(!snapshot.id.is_empty());
    assert!(snapshot.total_size > 0);
    assert!(snapshot.taken_at_timestamp > 0);
    assert!(
        pic.list_canister_snapshots(canister, Some(attacker))
            .is_err(),
        "a non-controller must not be able to list snapshots"
    );
    let snapshots = pic
        .list_canister_snapshots(canister, Some(controller))
        .expect("the controller must be able to list snapshots");
    assert!(snapshots
        .iter()
        .any(|candidate| candidate.id == snapshot.id));
    pic.start_canister(canister, Some(controller))
        .expect("the canister must restart after the checkpoint");

    // These writes are intentionally discarded by the restore.
    let discarded_organization = create_organization(
        &pic,
        canister,
        owner,
        "Post-snapshot organization",
        "after-org",
    )
    .expect("the post-snapshot organization must be created before restore");
    let discarded_location = create_location(
        &pic,
        canister,
        owner,
        &organization.id,
        "Discarded location",
        "discarded-location",
        "after-location",
    )
    .expect("the post-snapshot location must be created before restore");
    let discarded_polygon = create_polygon(
        &pic,
        canister,
        owner,
        &make_polygon_input(&organization.id, "discarded-polygon"),
        "after-polygon-key",
    )
    .expect("the post-snapshot polygon must be created before restore");
    let discarded_membership = add_member(
        &pic,
        canister,
        owner,
        &discarded_organization.id,
        member,
        MembershipRole::Member,
        "after-member",
    )
    .expect("the post-snapshot membership must be created before restore");
    assert_eq!(discarded_membership.principal_id, member);
    assert_eq!(discarded_membership.role, MembershipRole::Member);
    assert_eq!(
        list_polygons(&pic, canister, owner, &organization.id)
            .expect("post-snapshot polygons")
            .entries
            .len(),
        2
    );
    let discarded_audit =
        my_audit(&pic, canister, owner).expect("post-snapshot audit before restore");
    assert_eq!(
        discarded_audit.entries.len(),
        audit_before.entries.len() + 4,
        "the four discarded writes must each have one audit event"
    );

    let restore_started = Instant::now();
    pic.stop_canister(canister, Some(controller))
        .expect("the controller must be able to stop the canister before restore");
    assert!(
        pic.load_canister_snapshot(canister, Some(attacker), snapshot.id.clone())
            .is_err(),
        "a non-controller must not be able to load a snapshot"
    );
    pic.load_canister_snapshot(canister, Some(controller), snapshot.id.clone())
        .expect("the controller must be able to load the checkpoint");
    pic.start_canister(canister, Some(controller))
        .expect("the canister must restart after restore");
    let restore_elapsed = restore_started.elapsed();

    // Stable state and audit history roll back to the checkpoint.
    assert_eq!(
        get_organization(&pic, canister, owner, &organization.id)
            .expect("the pre-snapshot organization must survive restore"),
        organization
    );
    assert!(matches!(
        get_organization(&pic, canister, owner, &discarded_organization.id),
        Err(CoreError::NotFound)
    ));
    assert!(matches!(
        get_membership(&pic, canister, owner, &discarded_organization.id),
        Err(CoreError::NotFound)
    ));
    assert!(
        matches!(
            get_membership(&pic, canister, member, &discarded_organization.id),
            Err(CoreError::NotFound)
        ),
        "a discarded non-owner membership must not survive or attach to the reused organization ID"
    );
    assert_eq!(
        get_location(&pic, canister, owner, &organization.id, &location.id)
            .expect("the pre-snapshot location must survive restore"),
        location
    );
    assert!(matches!(
        get_location(
            &pic,
            canister,
            owner,
            &organization.id,
            &discarded_location.id
        ),
        Err(CoreError::NotFound)
    ));
    assert_eq!(
        get_polygon(
            &pic,
            canister,
            owner,
            &organization.id,
            &polygon.polygon_key
        )
        .expect("the pre-snapshot polygon must survive restore"),
        polygon
    );
    assert!(matches!(
        get_polygon(
            &pic,
            canister,
            owner,
            &organization.id,
            &discarded_polygon.polygon_key
        ),
        Err(CoreError::NotFound)
    ));
    assert_eq!(
        list_organizations(&pic, canister, owner)
            .expect("post-restore organizations")
            .entries,
        vec![organization.clone()]
    );
    assert_eq!(
        list_polygons(&pic, canister, owner, &organization.id)
            .expect("post-restore polygons")
            .entries,
        vec![polygon.clone()]
    );
    assert_eq!(
        my_audit(&pic, canister, owner).expect("post-restore audit"),
        audit_before
    );

    // Idempotency receipts are part of the restored stable state. Exact replay
    // returns the original result; a changed request conflicts; neither writes
    // a duplicate record or audit event.
    assert_eq!(
        create_organization(&pic, canister, owner, "Kokonut Adelphi", "before-org")
            .expect("the original organization replay must resolve to the checkpoint result"),
        organization
    );
    assert_eq!(
        create_polygon(&pic, canister, owner, &polygon_input, "before-polygon-key")
            .expect("the original polygon replay must resolve to the checkpoint result"),
        polygon
    );
    let mut changed_polygon = polygon_input.clone();
    changed_polygon.polygon.outer[0] = point(1, 1);
    assert!(matches!(
        create_polygon(
            &pic,
            canister,
            owner,
            &changed_polygon,
            "before-polygon-key"
        ),
        Err(CoreError::IdempotencyConflict)
    ));
    assert_eq!(
        list_organizations(&pic, canister, owner)
            .expect("organizations after replay")
            .entries,
        vec![organization.clone()]
    );
    assert_eq!(
        list_polygons(&pic, canister, owner, &organization.id)
            .expect("polygons after replay")
            .entries,
        vec![polygon.clone()]
    );
    assert_eq!(
        my_audit(&pic, canister, owner).expect("audit after replay"),
        audit_before
    );

    // The restored state must remain upgradeable and its replay receipts must
    // survive the upgrade without duplicate effects.
    pic.upgrade_canister(canister, wasm, encode_args(()).unwrap(), Some(controller))
        .expect("the restored canister must upgrade");
    assert_eq!(
        get_organization(&pic, canister, owner, &organization.id)
            .expect("organization after restore + upgrade"),
        organization
    );
    assert_eq!(
        get_location(&pic, canister, owner, &organization.id, &location.id)
            .expect("location after restore + upgrade"),
        location
    );
    assert_eq!(
        get_polygon(
            &pic,
            canister,
            owner,
            &organization.id,
            &polygon.polygon_key
        )
        .expect("polygon after restore + upgrade"),
        polygon
    );
    assert_eq!(
        create_organization(&pic, canister, owner, "Kokonut Adelphi", "before-org")
            .expect("organization receipt after restore + upgrade"),
        organization
    );
    assert_eq!(
        create_polygon(&pic, canister, owner, &polygon_input, "before-polygon-key")
            .expect("polygon receipt after restore + upgrade"),
        polygon
    );
    assert_eq!(
        my_audit(&pic, canister, owner).expect("audit after restore + upgrade"),
        audit_before
    );

    // Positive control + discarded-branch reconciliation. A correct restore rolls
    // counters, slug indexes, receipts, memberships, and the audit counter back
    // together. Reusing the discarded keys must create new canonical records,
    // not return phantom receipts, and must not overwrite pre-snapshot records.
    let post_recovery_location = create_location(
        &pic,
        canister,
        owner,
        &organization.id,
        "Post recovery location",
        "discarded-location",
        "after-location",
    )
    .expect("the discarded location key and slug must be reusable after rollback");
    assert_eq!(
        post_recovery_location.id, discarded_location.id,
        "the location counter must roll back and reuse the discarded branch ID"
    );
    assert_eq!(post_recovery_location.name, "Post recovery location");
    assert!(matches!(
        create_location(
            &pic,
            canister,
            owner,
            &organization.id,
            "Duplicate pre-snapshot slug",
            "adelphi-north",
            "duplicate-slug-key",
        ),
        Err(CoreError::AlreadyExists)
    ));
    assert_eq!(
        get_location(&pic, canister, owner, &organization.id, &location.id)
            .expect("the pre-snapshot location must not be overwritten by the positive control"),
        location
    );

    let mut post_recovery_polygon_input = make_polygon_input(&organization.id, "discarded-polygon");
    post_recovery_polygon_input.polygon.outer[1] = point(1, 4);
    let post_recovery_polygon = create_polygon(
        &pic,
        canister,
        owner,
        &post_recovery_polygon_input,
        "after-polygon-key",
    )
    .expect("the discarded polygon key and receipt must be reusable after rollback");
    assert_eq!(
        post_recovery_polygon.polygon_key,
        discarded_polygon.polygon_key
    );
    assert_eq!(
        post_recovery_polygon.polygon,
        post_recovery_polygon_input.polygon
    );
    assert_ne!(
        post_recovery_polygon.polygon, discarded_polygon.polygon,
        "a retained discarded receipt would return the old polygon"
    );

    let post_recovery_organization = create_organization(
        &pic,
        canister,
        owner,
        "Post-snapshot organization",
        "after-org",
    )
    .expect("the discarded organization receipt must be reusable after rollback");
    assert_eq!(
        post_recovery_organization.id, discarded_organization.id,
        "the organization counter must roll back and reuse the discarded branch ID"
    );
    let post_recovery_membership =
        get_membership(&pic, canister, owner, &post_recovery_organization.id)
            .expect("the post-recovery organization must have a fresh owner membership");
    assert_eq!(post_recovery_membership.role, MembershipRole::Owner);
    assert_eq!(
        post_recovery_membership.created_at_ns,
        post_recovery_organization.created_at_ns
    );
    let post_recovery_grant = add_member(
        &pic,
        canister,
        owner,
        &post_recovery_organization.id,
        member,
        MembershipRole::Member,
        "after-member",
    )
    .expect("the discarded membership key and grant must be reusable after rollback");
    assert_eq!(post_recovery_grant.principal_id, member);
    assert_eq!(post_recovery_grant.role, MembershipRole::Member);
    assert_eq!(
        get_membership(&pic, canister, member, &post_recovery_organization.id)
            .expect("the post-recovery non-owner membership must be readable"),
        post_recovery_grant
    );

    assert_eq!(
        get_organization(&pic, canister, owner, &organization.id)
            .expect("the pre-snapshot organization must survive positive-control writes"),
        organization
    );
    assert_eq!(
        get_polygon(
            &pic,
            canister,
            owner,
            &organization.id,
            &polygon.polygon_key
        )
        .expect("the pre-snapshot polygon must survive positive-control writes"),
        polygon
    );

    // Audit sequence numbers are reused too: the discarded branch's sequences
    // are allocated again to different effects after restore, so external
    // references must be reconciled before production writes resume.
    let post_positive_audit = my_audit(&pic, canister, owner).expect("post-recovery audit");
    let before_sequences = audit_sequences(&audit_before);
    let discarded_sequences = audit_sequences(&discarded_audit);
    let post_sequences = audit_sequences(&post_positive_audit);
    assert_eq!(post_sequences.len(), discarded_sequences.len());
    assert_eq!(
        &post_sequences[..before_sequences.len()],
        &before_sequences[..]
    );
    assert_eq!(
        &post_sequences[before_sequences.len()..],
        &discarded_sequences[before_sequences.len()..]
    );
    let first_reused = before_sequences.len();
    assert_eq!(
        post_positive_audit.entries[first_reused].subject_id,
        post_recovery_location.id
    );
    assert_eq!(
        discarded_audit.entries[first_reused].subject_id,
        discarded_organization.id
    );
    assert_ne!(
        post_positive_audit.entries[first_reused].action,
        discarded_audit.entries[first_reused].action
    );

    // Replaying the pre-snapshot keys after all positive-control writes still
    // resolves to the original records and adds no duplicate audit event.
    assert_eq!(
        create_organization(&pic, canister, owner, "Kokonut Adelphi", "before-org")
            .expect("pre-snapshot organization receipt after positive-control writes"),
        organization
    );
    assert_eq!(
        create_polygon(&pic, canister, owner, &polygon_input, "before-polygon-key")
            .expect("pre-snapshot polygon receipt after positive-control writes"),
        polygon
    );
    assert_eq!(
        audit_sequences(&my_audit(&pic, canister, owner).expect("audit after final replays")),
        post_sequences
    );

    println!(
        "recovery_rehearsal snapshot_bytes={} restore_elapsed_ms={} audit_entries={} \
         organization_id={} location_id={} polygon_key={}",
        snapshot.total_size,
        restore_elapsed.as_millis(),
        audit_before.entries.len(),
        organization.id,
        location.id,
        polygon.polygon_key
    );
}
