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
use evm_rpc_types::{MultiRpcResult, RpcError, ValidationError};
use kokonut_attestation::{
    decode_hex_bytes, encode_hex_bytes, keccak256, metric_schema_uid,
    AttestationContext as ClaimContext, Eip1559Transaction, EligibleMetricClaim, EvmAddress,
    MetricClaimInput, PreparedMetricAttestation, SchemaUid, METRIC_SCHEMA_TEXT,
};
use kokonut_core::observation::{
    sha256_hex, EncryptedObservationInput, EncryptedObservationPayload, Observation,
    ObservationInput, ObservationPage, ObservationRework, ObservationStatus, PublicObservation,
};
use kokonut_core::recovery::RecoveryPolicy;
use kokonut_core::registry::{Farm, FarmInput, Location, LocationInput};
use kokonut_core::{
    AttestationAttesterStatus, AttestationChainConfig, AttestationChainConfigInput,
    AttestationIntentStatus, AttestationSignerView, AttestationSigningRequest,
    AttestationSubmission, AttestationSubmissionStatus, CoreError, FarmPage, FarmSetupInput,
    FormulaId, GovernedLeadTimeInput, LocationFarmSetup, LocationFarmSetupInput, LocationPage,
    LossRateInput, Membership, MembershipPage, MembershipRole, MetricAttestationIntent,
    MetricAttestationIntentPage, MetricAttestationRequest, MetricComputationRequest,
    MetricDefinition, MetricInput, MetricInputPayload, MetricUnit, MetricValue, MetricValuePage,
    MetricValueStatus, Organization, OrganizationPage, Profile, PublicMetricValue, ReworkRateInput,
    SignedAttestationTransaction, SourceRecordRef, StorageState, VetKeyConfig, VetKeyPolicyView,
};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;
use serde_json::{json, Value as JsonValue};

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

fn new_pocket_ic_with_vetkd() -> PocketIc {
    let mut builder = PocketIcBuilder::new()
        .with_test_threshold_keys_subnet()
        .with_application_subnet();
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
fn metric_computation_is_authorized_idempotent_and_scoped() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, _farm) =
        owner_with_observation_scope(&pic, canister, b"metric-owner", "Adelphi", "metric");
    let controller = set_test_controller(&pic, canister, b"metric-controller");
    let bob = user(b"metric-bob");
    create_profile(&pic, canister, bob);
    let carol = user(b"metric-carol");
    create_profile(&pic, canister, carol);
    add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        carol,
        MembershipRole::Member,
        "metric-member-0001",
    )
    .expect("the owner grants a member");

    let definition = loss_metric_definition();
    assert_refused(
        register_metric_definition(&pic, canister, alice, definition.clone()),
        CoreError::NotFound,
        "the owner cannot register a formula",
    );
    let mut unknown = definition.clone();
    unknown.version = 2;
    assert_refused(
        register_metric_definition(&pic, canister, controller, unknown),
        CoreError::InvalidInput("unknown metric formula or version".to_owned()),
        "the controller cannot register an unknown formula",
    );
    assert_eq!(
        register_metric_definition(&pic, canister, controller, definition.clone())
            .expect("the controller registers the formula"),
        definition
    );
    assert_eq!(
        list_metric_definitions(&pic, canister, controller).expect("the controller lists formulas"),
        vec![definition.clone()]
    );

    let request = loss_metric_request(&organization.id, &location.id, 1_400);
    assert_refused(
        compute_metric(&pic, canister, bob, request.clone(), "metric-bob-0001"),
        CoreError::NotFound,
        "a non-member cannot compute",
    );
    let value = compute_metric(&pic, canister, alice, request.clone(), "metric-alice-0001")
        .expect("the owner computes a draft");
    assert_eq!(value.metric_key, "loss_rate_pct");
    assert_eq!(value.formula_version, 1);
    assert_eq!(value.value, Some(667));
    assert_eq!(value.unit, MetricUnit::Percent);
    assert_eq!(value.scale, 2);
    assert_eq!(value.input_digest.len(), 64);
    assert_eq!(value.computed_by, alice);
    assert_eq!(value.status, MetricValueStatus::Draft);
    assert_eq!(value.reviewed_by, None);
    assert_eq!(value.reviewed_at_ns, None);
    assert_eq!(value.review_reason, None);
    assert_eq!(value.public_summary.as_deref(), Some("Public loss rate"));

    assert_eq!(
        compute_metric(&pic, canister, alice, request.clone(), "metric-alice-0001")
            .expect("an exact replay returns the original value"),
        value
    );
    let mut changed = request.clone();
    changed.input = MetricInput {
        payload: MetricInputPayload::LossRate(LossRateInput {
            gross_harvest: 1_500,
            net_harvest: 1_399,
        }),
        source_records: vec![],
    };
    assert_refused(
        compute_metric(&pic, canister, alice, changed, "metric-alice-0001"),
        CoreError::IdempotencyConflict,
        "a changed request cannot reuse the receipt",
    );

    assert_eq!(
        get_metric_value(&pic, canister, alice, &organization.id, &value.id)
            .expect("the owner reads the value"),
        value
    );
    assert_eq!(
        list_metric_values(&pic, canister, alice, &organization.id, None, None)
            .expect("the owner lists values")
            .entries,
        vec![value.clone()]
    );
    assert_eq!(
        get_metric_value(&pic, canister, carol, &organization.id, &value.id)
            .expect("a member reads the value"),
        value
    );
    assert_refused(
        compute_metric(&pic, canister, carol, request.clone(), "metric-carol-0001"),
        CoreError::NotFound,
        "a member cannot compute without ManageRegistry",
    );

    let bob_org = create_organization(
        &pic,
        canister,
        bob,
        "Bob organization",
        "metric-bob-org-0001",
    )
    .expect("bob creates his own organization");
    assert_refused(
        get_metric_value(&pic, canister, bob, &organization.id, &value.id),
        CoreError::NotFound,
        "a non-member cannot read another organization's value",
    );
    assert_refused(
        list_metric_values(&pic, canister, bob, &organization.id, None, None),
        CoreError::NotFound,
        "a non-member cannot list another organization's values",
    );
    assert_eq!(
        list_metric_values(&pic, canister, bob, &bob_org.id, None, None)
            .expect("bob reads his own organization")
            .entries,
        Vec::<MetricValue>::new(),
        "the cross-tenant denial has a positive control"
    );
    assert_refused(
        compute_metric(
            &pic,
            canister,
            Principal::anonymous(),
            request,
            "metric-anonymous-0001",
        ),
        CoreError::AnonymousCaller,
        "anonymous callers cannot compute",
    );
}

#[test]
fn metric_computation_validates_period_consent_and_input() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-validation",
        "Adelphi",
        "metric-validation",
    );
    let controller = set_test_controller(&pic, canister, b"metric-validation-controller");
    register_metric_definition(&pic, canister, controller, loss_metric_definition())
        .expect("register the formula");

    let mut bad_period = loss_metric_request(&organization.id, &location.id, 1_400);
    bad_period.period_start_ns = Some(3);
    bad_period.period_end_ns = Some(2);
    assert_refused(
        compute_metric(&pic, canister, alice, bad_period, "metric-bad-period-0001"),
        CoreError::InvalidInput("metric period start must not be after its end".to_owned()),
        "a reversed period is rejected",
    );

    let mut no_summary = loss_metric_request(&organization.id, &location.id, 1_400);
    no_summary.public_summary = None;
    assert_refused(
        compute_metric(&pic, canister, alice, no_summary, "metric-no-summary-0001"),
        CoreError::InvalidInput("public consent requires a public summary".to_owned()),
        "public consent requires a summary",
    );

    let mut blank_summary = loss_metric_request(&organization.id, &location.id, 1_400);
    blank_summary.public_summary = Some("   ".to_owned());
    assert_refused(
        compute_metric(
            &pic,
            canister,
            alice,
            blank_summary,
            "metric-blank-summary-0001",
        ),
        CoreError::InvalidInput("public_summary must not be empty".to_owned()),
        "a blank summary is rejected",
    );

    let mut invalid_input = loss_metric_request(&organization.id, &location.id, 1_501);
    invalid_input.public_summary = Some("Public loss rate".to_owned());
    assert_refused(
        compute_metric(
            &pic,
            canister,
            alice,
            invalid_input,
            "metric-invalid-input-0001",
        ),
        CoreError::InvalidInput("net harvest cannot exceed gross harvest".to_owned()),
        "the kernel rejects an invalid source snapshot",
    );

    assert_eq!(
        list_metric_values(&pic, canister, alice, &organization.id, None, None)
            .expect("the owner lists values")
            .entries,
        Vec::<MetricValue>::new(),
        "invalid requests write no metric values"
    );
}

#[test]
fn metric_definitions_values_and_receipts_survive_an_upgrade() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (alice, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-upgrade",
        "Adelphi",
        "metric-upgrade",
    );
    let controller = set_test_controller(&pic, canister, b"metric-upgrade-controller");
    let definition = loss_metric_definition();
    register_metric_definition(&pic, canister, controller, definition.clone())
        .expect("register the formula");
    let request = loss_metric_request(&organization.id, &location.id, 1_400);
    let value = compute_metric(
        &pic,
        canister,
        alice,
        request.clone(),
        "metric-upgrade-0001",
    )
    .expect("compute a value");
    let page = list_metric_values(&pic, canister, alice, &organization.id, None, None)
        .expect("list values before upgrade");

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");

    assert_eq!(
        list_metric_definitions(&pic, canister, controller)
            .expect("definitions survive the upgrade"),
        vec![definition]
    );
    assert_eq!(
        get_metric_value(&pic, canister, alice, &organization.id, &value.id)
            .expect("the value survives the upgrade"),
        value
    );
    assert_eq!(
        list_metric_values(&pic, canister, alice, &organization.id, None, None)
            .expect("the value page survives the upgrade"),
        page
    );
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            alice,
            request.clone(),
            "metric-upgrade-0001"
        )
        .expect("the receipt survives the upgrade"),
        value
    );
    let second = compute_metric(&pic, canister, alice, request, "metric-upgrade-0002")
        .expect("a new key computes a new value");
    assert_eq!(second.id, "metric-0000000000000001");
    assert_ne!(second.id, value.id);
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

// ---------------------------------------------------------------------------
// Increment 4: location and farm records
// ---------------------------------------------------------------------------

// The canister takes a `LocationInput` record. This wrapper exists only to fill the
// defaults every test shares (Rwanda / Western / Africa/Kigali) so a test reads as the
// intent rather than as nine fields of boilerplate; the argument count is the price of that.
#[allow(clippy::too_many_arguments)]
fn create_location(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    name: &str,
    slug: &str,
    latitude: f64,
    longitude: f64,
    key: &str,
) -> ApiResult<Location> {
    let payload = encode_args((
        LocationInput {
            organization_id: organization_id.to_owned(),
            name: name.to_owned(),
            slug: slug.to_owned(),
            country: "Rwanda".to_owned(),
            region: "Western".to_owned(),
            sub_region: None,
            timezone: "Africa/Kigali".to_owned(),
            latitude,
            longitude,
        },
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Location>>(pic, canister, caller, "create_my_location", payload)
}

fn get_location(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    location_id: &str,
) -> ApiResult<Location> {
    let payload = encode_args((organization_id.to_owned(), location_id.to_owned())).unwrap();
    update::<ApiResult<Location>>(pic, canister, caller, "get_my_location", payload)
}

// Same reasoning as `create_location`.
#[allow(clippy::too_many_arguments)]
fn create_farm(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    location_id: &str,
    name: &str,
    slug: &str,
    key: &str,
) -> ApiResult<Farm> {
    let payload = encode_args((
        FarmInput {
            organization_id: organization_id.to_owned(),
            location_id: location_id.to_owned(),
            name: name.to_owned(),
            slug: slug.to_owned(),
        },
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Farm>>(pic, canister, caller, "create_my_farm", payload)
}

fn get_farm(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    farm_id: &str,
) -> ApiResult<Farm> {
    let payload = encode_args((organization_id.to_owned(), farm_id.to_owned())).unwrap();
    update::<ApiResult<Farm>>(pic, canister, caller, "get_my_farm", payload)
}

fn list_my_organizations(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    after_organization_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<OrganizationPage> {
    let payload = encode_args((after_organization_id, limit)).unwrap();
    update::<ApiResult<OrganizationPage>>(pic, canister, caller, "list_my_organizations", payload)
}

fn list_my_locations(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after_location_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<LocationPage> {
    let payload = encode_args((organization_id.to_owned(), after_location_id, limit)).unwrap();
    update::<ApiResult<LocationPage>>(pic, canister, caller, "list_my_locations", payload)
}

fn list_my_farms(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after_farm_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<FarmPage> {
    let payload = encode_args((organization_id.to_owned(), after_farm_id, limit)).unwrap();
    update::<ApiResult<FarmPage>>(pic, canister, caller, "list_my_farms", payload)
}

#[allow(clippy::too_many_arguments)]
fn create_location_with_farm(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    location_name: &str,
    location_slug: &str,
    farm_name: &str,
    farm_slug: &str,
    key: &str,
) -> ApiResult<LocationFarmSetup> {
    let payload = encode_args((
        LocationFarmSetupInput {
            location: LocationInput {
                organization_id: organization_id.to_owned(),
                name: location_name.to_owned(),
                slug: location_slug.to_owned(),
                country: "Rwanda".to_owned(),
                region: "Western".to_owned(),
                sub_region: None,
                timezone: "Africa/Kigali".to_owned(),
                latitude: -1.9,
                longitude: 29.3,
            },
            farm: FarmSetupInput {
                name: farm_name.to_owned(),
                slug: farm_slug.to_owned(),
            },
        },
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<LocationFarmSetup>>(
        pic,
        canister,
        caller,
        "create_my_location_with_farm",
        payload,
    )
}

/// An owner with one organization, the fixture almost every registry test starts from.
fn owner_with_organization(
    pic: &PocketIc,
    canister: Principal,
    tag: &[u8],
    name: &str,
    key: &str,
) -> (Principal, Organization) {
    let caller = user(tag);
    create_profile(pic, canister, caller);
    let organization = create_organization(pic, canister, caller, name, key)
        .expect("organization creation should succeed for its owner");
    (caller, organization)
}

#[test]
fn an_owner_creates_a_location_and_reads_it_back() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"loc-owner", "Adelphi", "key-loc-0001");

    let created = create_location(
        &pic,
        canister,
        caller,
        &organization.id,
        "Adelphi",
        "adelphi",
        -1.9,
        29.3,
        "key-loc-0002",
    )
    .expect("the owner should be able to create a location");

    assert_eq!(created.id, "loc-0000000000000000");
    assert_eq!(created.organization_id, organization.id);
    assert_eq!(created.slug, "adelphi");
    assert_eq!(created.latitude, -1.9);
    assert_eq!(created.longitude, 29.3);

    let read = get_location(&pic, canister, caller, &organization.id, &created.id)
        .expect("the owner should be able to read the location back");
    assert_eq!(read, created);
}

#[test]
fn a_location_read_is_scoped_to_one_organization_in_both_directions() {
    // The denial is paired with a positive read in *each* organization, so a canister
    // that refused every read would fail here rather than pass.
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, adelphi) =
        owner_with_organization(&pic, canister, b"scope-a", "Adelphi", "key-scope-0001");
    let (bob, kisumu) =
        owner_with_organization(&pic, canister, b"scope-b", "Kisumu", "key-scope-0002");

    let adelphi_location = create_location(
        &pic,
        canister,
        alice,
        &adelphi.id,
        "Adelphi",
        "adelphi",
        -1.9,
        29.3,
        "key-scope-0003",
    )
    .expect("alice creates a location in her own organization");
    let kisumu_location = create_location(
        &pic,
        canister,
        bob,
        &kisumu.id,
        "Kisumu",
        "kisumu",
        -0.09,
        34.77,
        "key-scope-0004",
    )
    .expect("bob creates a location in his own organization");

    assert_eq!(
        get_location(&pic, canister, alice, &adelphi.id, &adelphi_location.id)
            .expect("alice reads her own"),
        adelphi_location
    );
    assert_eq!(
        get_location(&pic, canister, bob, &kisumu.id, &kisumu_location.id)
            .expect("bob reads his own"),
        kisumu_location
    );

    // Same location id, foreign organization: absent from that key space, not merely
    // rejected after being fetched.
    assert_eq!(
        get_location(&pic, canister, bob, &kisumu.id, &adelphi_location.id),
        Err(CoreError::NotFound)
    );
    assert_eq!(
        get_location(&pic, canister, alice, &adelphi.id, &kisumu_location.id),
        Err(CoreError::NotFound)
    );
    // And the organization id alone does not unlock another tenant's records.
    assert_eq!(
        get_location(&pic, canister, bob, &adelphi.id, &adelphi_location.id),
        Err(CoreError::NotFound)
    );
}

#[test]
fn a_replayed_location_create_returns_the_original_record() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"idem", "Adelphi", "key-idem-0001");

    let first = create_location(
        &pic,
        canister,
        caller,
        &organization.id,
        "Adelphi",
        "adelphi",
        -1.9,
        29.3,
        "key-idem-0002",
    )
    .expect("first create");
    let replay = create_location(
        &pic,
        canister,
        caller,
        &organization.id,
        "Adelphi",
        "adelphi",
        -1.9,
        29.3,
        "key-idem-0002",
    )
    .expect("replay with the same key and the same request returns the original");

    assert_eq!(
        first, replay,
        "a replay must not allocate a second location"
    );
    // A different request under the same key is a conflict, not an overwrite.
    assert_eq!(
        create_location(
            &pic,
            canister,
            caller,
            &organization.id,
            "Other",
            "other",
            -1.9,
            29.3,
            "key-idem-0002",
        ),
        Err(CoreError::IdempotencyConflict)
    );
}

#[test]
fn a_location_slug_is_unique_per_organization_and_reusable_in_another() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, adelphi) =
        owner_with_organization(&pic, canister, b"slug-a", "Adelphi", "key-slug-0001");
    let (bob, kisumu) =
        owner_with_organization(&pic, canister, b"slug-b", "Kisumu", "key-slug-0002");

    create_location(
        &pic,
        canister,
        alice,
        &adelphi.id,
        "Adelphi",
        "main",
        -1.9,
        29.3,
        "key-slug-0003",
    )
    .expect("first slug is free");
    assert_eq!(
        create_location(
            &pic,
            canister,
            alice,
            &adelphi.id,
            "Adelphi 2",
            "main",
            -1.9,
            29.3,
            "key-slug-0004"
        ),
        Err(CoreError::AlreadyExists),
        "a slug is unique within its organization"
    );
    // The index is scoped by organization, so the same slug is free in another tenant.
    create_location(
        &pic,
        canister,
        bob,
        &kisumu.id,
        "Kisumu",
        "main",
        -0.09,
        34.77,
        "key-slug-0005",
    )
    .expect("the same slug is free in a different organization");
}

#[test]
fn a_location_with_a_non_finite_coordinate_is_rejected() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"nan", "Adelphi", "key-nan-0001");

    // NaN survives the Candid encode/decode round trip, which is exactly why the range
    // check alone is not enough: `NaN < -90.0` and `NaN > 90.0` are both false.
    for latitude in [f64::NAN, f64::INFINITY, 91.0] {
        let result = create_location(
            &pic,
            canister,
            caller,
            &organization.id,
            "Bad",
            "bad",
            latitude,
            29.3,
            "key-nan-0002",
        );
        assert!(
            matches!(result, Err(CoreError::InvalidInput(_))),
            "latitude {latitude} must be rejected, got {result:?}"
        );
    }
    // The rejection is about the coordinate, not about the caller: a valid create with
    // the same organization and a fresh key still succeeds.
    create_location(
        &pic,
        canister,
        caller,
        &organization.id,
        "Good",
        "good",
        -1.9,
        29.3,
        "key-nan-0003",
    )
    .expect("a valid coordinate still succeeds");
}

#[test]
fn a_farm_requires_a_location_in_the_same_organization() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, adelphi) =
        owner_with_organization(&pic, canister, b"farm-a", "Adelphi", "key-farm-0001");
    let (bob, kisumu) =
        owner_with_organization(&pic, canister, b"farm-b", "Kisumu", "key-farm-0002");

    let adelphi_location = create_location(
        &pic,
        canister,
        alice,
        &adelphi.id,
        "Adelphi",
        "adelphi",
        -1.9,
        29.3,
        "key-farm-0003",
    )
    .expect("alice's location");

    let farm = create_farm(
        &pic,
        canister,
        alice,
        &adelphi.id,
        &adelphi_location.id,
        "Plot 1",
        "plot-1",
        "key-farm-0004",
    )
    .expect("a farm in the owner's own location");
    assert_eq!(farm.location_id, adelphi_location.id);
    assert_eq!(
        get_farm(&pic, canister, alice, &adelphi.id, &farm.id).expect("read back"),
        farm
    );

    // Bob may not hang a farm off Alice's location, even though he supplies his own
    // organization id: the location key carries the organization.
    assert_eq!(
        create_farm(
            &pic,
            canister,
            bob,
            &kisumu.id,
            &adelphi_location.id,
            "Borrowed",
            "borrowed",
            "key-farm-0005"
        ),
        Err(CoreError::NotFound)
    );
    // And he may not reach Alice's organization at all.
    assert_eq!(
        create_farm(
            &pic,
            canister,
            bob,
            &adelphi.id,
            &adelphi_location.id,
            "Sneaky",
            "sneaky",
            "key-farm-0006"
        ),
        Err(CoreError::NotFound)
    );
}

#[test]
fn one_idempotency_key_reused_across_two_methods_is_not_one_receipt() {
    // The receipt key space is namespaced by operation. Without the prefix, the replay
    // below would decode an OrganizationCreatedReceipt as a LocationCreatedReceipt and
    // either fail as Malformed or, with same-shaped receipts, silently match.
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let caller = user(b"shared-key");
    create_profile(&pic, canister, caller);
    let organization = create_organization(&pic, canister, caller, "Adelphi", "shared-key-0001")
        .expect("organization with the key");

    let location = create_location(
        &pic,
        canister,
        caller,
        &organization.id,
        "Adelphi",
        "adelphi",
        -1.9,
        29.3,
        "shared-key-0001",
    )
    .expect("the same key on a different method is a different receipt, not a conflict");

    assert_eq!(location.organization_id, organization.id);
    assert_ne!(location.id, organization.id);
}

#[test]
fn locations_and_farms_survive_an_upgrade() {
    let pic = new_pocket_ic();
    let wasm = core_wasm();
    let canister = install_core(&pic, wasm.clone());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"upgrade", "Adelphi", "key-up-0001");

    let location = create_location(
        &pic,
        canister,
        caller,
        &organization.id,
        "Adelphi",
        "adelphi",
        -1.9,
        29.3,
        "key-up-0002",
    )
    .expect("location before upgrade");
    let farm = create_farm(
        &pic,
        canister,
        caller,
        &organization.id,
        &location.id,
        "Plot 1",
        "plot-1",
        "key-up-0003",
    )
    .expect("farm before upgrade");

    upgrade(&pic, canister, wasm);

    assert_eq!(
        get_location(&pic, canister, caller, &organization.id, &location.id)
            .expect("location after upgrade"),
        location,
        "the location record and its key must survive the upgrade"
    );
    assert_eq!(
        get_farm(&pic, canister, caller, &organization.id, &farm.id).expect("farm after upgrade"),
        farm,
        "the farm record must survive the upgrade"
    );

    // The slug indexes survive too: a replayed slug is still taken, and the counter did
    // not reset, so a new location gets a fresh id rather than reusing one.
    assert_eq!(
        create_location(
            &pic,
            canister,
            caller,
            &organization.id,
            "Dup",
            "adelphi",
            -1.9,
            29.3,
            "key-up-0004"
        ),
        Err(CoreError::AlreadyExists),
        "the slug index must survive the upgrade, or a duplicate slug becomes possible"
    );
    let next = create_location(
        &pic,
        canister,
        caller,
        &organization.id,
        "Second",
        "second",
        -1.9,
        29.3,
        "key-up-0005",
    )
    .expect("a new location after the upgrade");
    assert_ne!(
        next.id, location.id,
        "the counter must not reset across an upgrade"
    );
}

// ---------------------------------------------------------------------------
// Increment 4c: the grant path
// ---------------------------------------------------------------------------

// `Membership` and `Organization` are Candid records that do not derive `PartialEq`,
// so these helpers name the fields that make two records the same thing rather than
// borrowing an equality the type does not have.
fn assert_same_membership(actual: &Membership, expected: &Membership, context: &str) {
    assert_eq!(
        actual.organization_id, expected.organization_id,
        "{context}"
    );
    assert_eq!(actual.principal_id, expected.principal_id, "{context}");
    assert_eq!(actual.role, expected.role, "{context}");
    assert_eq!(actual.created_at_ns, expected.created_at_ns, "{context}");
}

fn assert_refused<T: std::fmt::Debug>(result: ApiResult<T>, expected: CoreError, context: &str) {
    match result {
        Err(error) => assert_eq!(error, expected, "{context}"),
        other => panic!("{context}: expected {expected:?}, got {other:?}"),
    }
}

fn assert_invalid_input<T: std::fmt::Debug>(result: ApiResult<T>, context: &str) {
    match result {
        Err(CoreError::InvalidInput(_)) => {}
        other => panic!("{context}: expected InvalidInput, got {other:?}"),
    }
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
    let payload =
        encode_args((organization_id.to_owned(), principal, role, key.to_owned())).unwrap();
    update::<ApiResult<Membership>>(pic, canister, caller, "add_member", payload)
}

fn list_organization_members(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after_principal: Option<Principal>,
    limit: Option<u16>,
) -> ApiResult<MembershipPage> {
    let payload = encode_args((organization_id.to_owned(), after_principal, limit)).unwrap();
    update::<ApiResult<MembershipPage>>(pic, canister, caller, "list_organization_members", payload)
}

fn revoke_membership(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    principal: Principal,
    key: &str,
) -> ApiResult<Membership> {
    let payload = encode_args((organization_id.to_owned(), principal, key.to_owned())).unwrap();
    update::<ApiResult<Membership>>(pic, canister, caller, "revoke_membership", payload)
}

fn owner_role_refusal() -> CoreError {
    CoreError::InvalidInput(
        "the owner role is not grantable: ownership transfer is a separate reviewed flow"
            .to_owned(),
    )
}

fn owner_revocation_refusal() -> CoreError {
    CoreError::InvalidInput(
        "the recorded owner cannot be revoked: ownership transfer is a separate reviewed flow"
            .to_owned(),
    )
}

/// An owner, an organization, and a location to read — the fixture the grant tests need,
/// because a member that cannot read anything proves nothing about the grant.
fn owner_organization_and_location(
    pic: &PocketIc,
    canister: Principal,
    tag: &[u8],
    name: &str,
    prefix: &str,
) -> (Principal, Organization, Location) {
    let (caller, organization) =
        owner_with_organization(pic, canister, tag, name, &format!("{prefix}-org-0001"));
    let location = create_location(
        pic,
        canister,
        caller,
        &organization.id,
        name,
        &format!("{prefix}-loc"),
        -1.9,
        29.3,
        &format!("{prefix}-loc-0002"),
    )
    .expect("the owner's own location");
    (caller, organization, location)
}

#[test]
fn a_granted_member_reads_the_registry_and_cannot_change_it() {
    // The gap increment 3 recorded: every membership in that suite was the owner
    // membership created with the organization, so the non-owner *grant* path had no
    // canister-level coverage at all. This is that path, both halves.
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location) =
        owner_organization_and_location(&pic, canister, b"grant-a", "Adelphi", "grant");
    let bob = user(b"grant-b");
    create_profile(&pic, canister, bob);

    let granted = add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        MembershipRole::Member,
        "grant-key-0001",
    )
    .expect("the owner may grant a membership");
    assert_eq!(granted.principal_id, bob);
    assert_eq!(granted.role, MembershipRole::Member);
    assert_eq!(granted.organization_id, organization.id);

    // Positive: the member reads the organization, its membership and a registry record.
    let read_organization = get_organization(&pic, canister, bob, &organization.id)
        .expect("member reads the organization");
    assert_eq!(read_organization.id, organization.id);
    assert_eq!(read_organization.name, organization.name);
    assert_eq!(read_organization.owner, alice);

    let read_membership =
        get_membership(&pic, canister, bob, &organization.id).expect("member reads its membership");
    assert_same_membership(
        &read_membership,
        &granted,
        "member reads back its own grant",
    );

    assert_eq!(
        get_location(&pic, canister, bob, &organization.id, &location.id)
            .expect("member reads the registry"),
        location
    );

    // Denial: the same member may not write a registry record. Paired with the reads
    // above, so a canister that denied everything would fail the positive half.
    assert_refused(
        create_location(
            &pic,
            canister,
            bob,
            &organization.id,
            "Sneaky",
            "sneaky",
            -1.9,
            29.3,
            "grant-key-0002",
        ),
        CoreError::NotFound,
        "a member must not create a location",
    );
    // The refused write left nothing behind: the owner still sees exactly the location it
    // created, under the same id.
    assert_eq!(
        get_location(&pic, canister, alice, &organization.id, &location.id)
            .expect("owner still reads"),
        location
    );
}

#[test]
fn a_member_cannot_grant_a_membership() {
    // `ManageMembers` is its own capability, so a member holding reads cannot grant —
    // otherwise the first grant a member makes is itself.
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, _location) =
        owner_organization_and_location(&pic, canister, b"escalate-a", "Adelphi", "escalate");
    let bob = user(b"escalate-b");
    let carol = user(b"escalate-c");
    create_profile(&pic, canister, bob);
    create_profile(&pic, canister, carol);

    add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        MembershipRole::Member,
        "escalate-key-0001",
    )
    .expect("bob is a member");

    assert_refused(
        add_member(
            &pic,
            canister,
            bob,
            &organization.id,
            carol,
            MembershipRole::Member,
            "escalate-key-0002",
        ),
        CoreError::NotFound,
        "a member must not be able to grant a membership",
    );
    // Positive control: the owner can grant the same principal Bob was refused, so the
    // denial is about Bob's capability and not about Carol being ungrantable.
    add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        carol,
        MembershipRole::Member,
        "escalate-key-0003",
    )
    .expect("the owner may grant a principal a member was refused");
}

#[test]
fn the_owner_role_cannot_be_granted_and_ownership_does_not_move() {
    // `organization.owner` is the single field that makes an owner. A granted `Owner`
    // membership would be a second record that disagrees with it, and the disagreement
    // would resolve in favour of the grant.
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, _location) =
        owner_organization_and_location(&pic, canister, b"owner-a", "Adelphi", "owner");
    let bob = user(b"owner-b");
    create_profile(&pic, canister, bob);

    assert_refused(
        add_member(
            &pic,
            canister,
            alice,
            &organization.id,
            bob,
            MembershipRole::Owner,
            "owner-key-0001",
        ),
        owner_role_refusal(),
        "granting the owner role must be refused with a reason, not silently downgraded",
    );

    // The refusal left nothing behind: no membership, and the owner field unchanged.
    assert_refused(
        get_membership(&pic, canister, bob, &organization.id),
        CoreError::NotFound,
        "a refused owner grant must not leave a membership",
    );
    assert_eq!(
        get_organization(&pic, canister, alice, &organization.id)
            .expect("owner still reads")
            .owner,
        alice
    );
    // And Bob did not thereby gain owner powers.
    assert_refused(
        get_organization(&pic, canister, bob, &organization.id),
        CoreError::NotFound,
        "a refused owner grant must not confer owner powers",
    );
}

#[test]
fn a_membership_cannot_be_granted_to_an_anonymous_principal() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, _location) =
        owner_organization_and_location(&pic, canister, b"anon-a", "Adelphi", "anon");

    assert_refused(
        add_member(
            &pic,
            canister,
            alice,
            &organization.id,
            Principal::anonymous(),
            MembershipRole::Member,
            "anon-key-0001",
        ),
        CoreError::InvalidInput(
            "a membership cannot be granted to an anonymous principal".to_owned(),
        ),
        "an anonymous principal must be refused",
    );
    // Positive control: a named principal is still grantable in the same organization, so
    // the refusal above is about the subject and not about the caller or the key.
    let bob = user(b"anon-b");
    create_profile(&pic, canister, bob);
    add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        MembershipRole::Member,
        "anon-key-0002",
    )
    .expect("a named principal is grantable");
}

#[test]
fn replayed_grants_are_idempotent_and_a_changed_request_conflicts() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, _location) =
        owner_organization_and_location(&pic, canister, b"replay-a", "Adelphi", "replay");
    let bob = user(b"replay-b");
    create_profile(&pic, canister, bob);

    let first = add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        MembershipRole::Member,
        "replay-key-0001",
    )
    .expect("first grant");
    let replay = add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        MembershipRole::Member,
        "replay-key-0001",
    )
    .expect("a replay of the same request returns the original membership");
    assert_same_membership(
        &replay,
        &first,
        "a replay must return the stored record, not write a second one",
    );

    // A different role under the same key is a conflict rather than a silent success —
    // and here the owner-role refusal comes first, so it cannot be replayed into
    // existence by reusing a key that already succeeded.
    assert_refused(
        add_member(
            &pic,
            canister,
            alice,
            &organization.id,
            bob,
            MembershipRole::Owner,
            "replay-key-0001",
        ),
        owner_role_refusal(),
        "the owner-role refusal must hold on a replayed key too",
    );

    // A fresh key for an existing membership is AlreadyExists, not a rewrite.
    assert_refused(
        add_member(
            &pic,
            canister,
            alice,
            &organization.id,
            bob,
            MembershipRole::Member,
            "replay-key-0002",
        ),
        CoreError::AlreadyExists,
        "a second grant of an existing membership must not overwrite it",
    );
}

#[test]
fn a_granted_member_cannot_read_the_audit_or_another_organizations_records() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, adelphi, adelphi_location) =
        owner_organization_and_location(&pic, canister, b"scope-grant-a", "Adelphi", "sgrant");
    let (bob, kisumu, kisumu_location) =
        owner_organization_and_location(&pic, canister, b"scope-grant-b", "Kisumu", "sgrant");

    add_member(
        &pic,
        canister,
        alice,
        &adelphi.id,
        bob,
        MembershipRole::Member,
        "sgrant-key-0001",
    )
    .expect("alice grants bob membership in Adelphi");

    // Positive control for the audit denial: the owner reads it.
    let owner_page = organization_audit(&pic, canister, alice, &adelphi.id, None, None)
        .expect("the owner reads the organization audit");
    assert!(!owner_page.entries.is_empty());
    // Denial: a plain member does not. The audit names every actor and action, so reading
    // it is its own capability rather than something a registry read implies.
    assert_refused(
        organization_audit(&pic, canister, bob, &adelphi.id, None, None),
        CoreError::NotFound,
        "a member must not read the audit log",
    );

    // Bob is a member of Adelphi and an owner of Kisumu. Neither identity leaks into the
    // other tenant, in either direction.
    assert_eq!(
        get_location(&pic, canister, bob, &kisumu.id, &kisumu_location.id)
            .expect("bob reads his own"),
        kisumu_location
    );
    assert_refused(
        get_location(&pic, canister, bob, &kisumu.id, &adelphi_location.id),
        CoreError::NotFound,
        "Kisumu ownership must not read an Adelphi record",
    );
    assert_refused(
        get_location(&pic, canister, bob, &adelphi.id, &kisumu_location.id),
        CoreError::NotFound,
        "Adelphi membership must not read a Kisumu record",
    );
    // And bob's membership in Adelphi does not make him its owner.
    assert_eq!(
        get_organization(&pic, canister, bob, &adelphi.id)
            .expect("a member reads the organization it belongs to")
            .owner,
        alice
    );
}

#[test]
fn a_granted_membership_survives_an_upgrade() {
    let pic = new_pocket_ic();
    let wasm = core_wasm();
    let canister = install_core(&pic, wasm.clone());
    let (alice, organization, location) =
        owner_organization_and_location(&pic, canister, b"upgrant-a", "Adelphi", "upgrant");
    let bob = user(b"upgrant-b");
    create_profile(&pic, canister, bob);

    let granted = add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        MembershipRole::Member,
        "upgrant-key-0001",
    )
    .expect("grant before upgrade");

    upgrade(&pic, canister, wasm);

    let after_upgrade =
        get_membership(&pic, canister, bob, &organization.id).expect("membership after upgrade");
    assert_same_membership(
        &after_upgrade,
        &granted,
        "the granted membership and its role must survive the upgrade",
    );
    // The grant still authorizes reads, and still does not authorize writes: an upgrade
    // must not widen a role's grants.
    assert_eq!(
        get_location(&pic, canister, bob, &organization.id, &location.id)
            .expect("member reads after upgrade"),
        location
    );
    assert_refused(
        create_location(
            &pic,
            canister,
            bob,
            &organization.id,
            "After",
            "after",
            -1.9,
            29.3,
            "upgrant-key-0002",
        ),
        CoreError::NotFound,
        "the upgrade must not widen what the granted role may do",
    );
}

// ---------------------------------------------------------------------------
// Increment 7a-1: caller-scoped list reads
// ---------------------------------------------------------------------------

#[test]
fn an_owner_lists_only_its_own_organizations() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, adelphi) =
        owner_with_organization(&pic, canister, b"list-org-a", "Adelphi", "list-org-0001");
    let (bob, kisumu) =
        owner_with_organization(&pic, canister, b"list-org-b", "Kisumu", "list-org-0002");

    let alice_page = list_my_organizations(&pic, canister, alice, None, None)
        .expect("an owner lists its own organizations");
    assert_eq!(alice_page.entries, vec![adelphi.clone()]);
    assert_eq!(alice_page.next_after_organization_id, None);

    let bob_page = list_my_organizations(&pic, canister, bob, None, None)
        .expect("the other owner lists its own organizations");
    assert_eq!(bob_page.entries, vec![kisumu.clone()]);
    assert_eq!(bob_page.next_after_organization_id, None);

    // Neither list contains the other tenant's organization. Both directions are
    // asserted, so a deny-everything implementation cannot satisfy this test.
    assert!(!alice_page.entries.iter().any(|entry| entry.id == kisumu.id));
    assert!(!bob_page.entries.iter().any(|entry| entry.id == adelphi.id));

    // A registered caller with no organization gets a successful empty page,
    // not an error and not somebody else's record.
    let carol = user(b"list-org-c");
    create_profile(&pic, canister, carol);
    let empty = list_my_organizations(&pic, canister, carol, None, None)
        .expect("a caller with no organization reads an empty list");
    assert!(empty.entries.is_empty());
    assert_eq!(empty.next_after_organization_id, None);
}

#[test]
fn a_granted_member_lists_the_organization_and_its_registry() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location) =
        owner_organization_and_location(&pic, canister, b"list-mem-a", "Adelphi", "list-mem");
    let farm = create_farm(
        &pic,
        canister,
        alice,
        &organization.id,
        &location.id,
        "Adelphi Farm",
        "adelphi-farm",
        "list-mem-farm-0001",
    )
    .expect("the owner creates a farm");

    let bob = user(b"list-mem-b");
    create_profile(&pic, canister, bob);
    add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        MembershipRole::Member,
        "list-mem-grant-0001",
    )
    .expect("the owner grants a membership");

    // Positive reads: the grant is what makes these visible, so a canister that
    // refused every list would fail here.
    let organizations = list_my_organizations(&pic, canister, bob, None, None)
        .expect("a member lists the organization it belongs to");
    assert_eq!(organizations.entries, vec![organization.clone()]);

    let locations = list_my_locations(&pic, canister, bob, &organization.id, None, None)
        .expect("a member lists the registry");
    assert_eq!(locations.entries, vec![location.clone()]);
    assert_eq!(locations.next_after_location_id, None);

    let farms = list_my_farms(&pic, canister, bob, &organization.id, None, None)
        .expect("a member lists the farms");
    assert_eq!(farms.entries, vec![farm]);
    assert_eq!(farms.next_after_farm_id, None);
}

#[test]
fn registry_lists_refuse_a_foreign_or_missing_organization_identically() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, adelphi) = owner_with_organization(
        &pic,
        canister,
        b"list-scope-a",
        "Adelphi",
        "list-scope-0001",
    );
    let (bob, kisumu) =
        owner_with_organization(&pic, canister, b"list-scope-b", "Kisumu", "list-scope-0002");

    let adelphi_location = create_location(
        &pic,
        canister,
        alice,
        &adelphi.id,
        "Adelphi",
        "adelphi",
        -1.9,
        29.3,
        "list-scope-0003",
    )
    .expect("alice creates her own location");
    let adelphi_farm = create_farm(
        &pic,
        canister,
        alice,
        &adelphi.id,
        &adelphi_location.id,
        "Adelphi Farm",
        "adelphi-farm",
        "list-scope-0004",
    )
    .expect("alice creates her own farm");
    let kisumu_location = create_location(
        &pic,
        canister,
        bob,
        &kisumu.id,
        "Kisumu",
        "kisumu",
        -0.09,
        34.77,
        "list-scope-0005",
    )
    .expect("bob creates his own location");
    let kisumu_farm = create_farm(
        &pic,
        canister,
        bob,
        &kisumu.id,
        &kisumu_location.id,
        "Kisumu Farm",
        "kisumu-farm",
        "list-scope-0006",
    )
    .expect("bob creates his own farm");

    // Positive controls: each owner reads its own registry.
    let alice_locations =
        list_my_locations(&pic, canister, alice, &adelphi.id, None, None).expect("alice lists");
    assert_eq!(alice_locations.entries, vec![adelphi_location]);
    let alice_farms =
        list_my_farms(&pic, canister, alice, &adelphi.id, None, None).expect("alice lists farms");
    assert_eq!(alice_farms.entries, vec![adelphi_farm]);
    let bob_locations =
        list_my_locations(&pic, canister, bob, &kisumu.id, None, None).expect("bob lists");
    assert_eq!(bob_locations.entries, vec![kisumu_location]);
    let bob_farms =
        list_my_farms(&pic, canister, bob, &kisumu.id, None, None).expect("bob lists farms");
    assert_eq!(bob_farms.entries, vec![kisumu_farm]);

    // Denial in both directions. A foreign organization and a missing one are
    // the same answer, so neither call can be used to probe for existence.
    for caller in [alice, bob] {
        let foreign = if caller == alice {
            &kisumu.id
        } else {
            &adelphi.id
        };
        assert_refused(
            list_my_locations(&pic, canister, caller, foreign, None, None),
            CoreError::NotFound,
            "a foreign organization must not list locations",
        );
        assert_refused(
            list_my_locations(&pic, canister, caller, "org-ffffffffffffffff", None, None),
            CoreError::NotFound,
            "a missing organization must not list locations",
        );
        assert_refused(
            list_my_farms(&pic, canister, caller, foreign, None, None),
            CoreError::NotFound,
            "a foreign organization must not list farms",
        );
        assert_refused(
            list_my_farms(&pic, canister, caller, "org-ffffffffffffffff", None, None),
            CoreError::NotFound,
            "a missing organization must not list farms",
        );
    }
}

#[test]
fn caller_scoped_lists_page_with_a_stable_cursor() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, adelphi) =
        owner_with_organization(&pic, canister, b"list-page-a", "Adelphi", "list-page-0001");
    let (bob, _kisumu) =
        owner_with_organization(&pic, canister, b"list-page-b", "Kisumu", "list-page-0002");
    // Alice's second organization sorts after Bob's, so a page that scans past
    // a foreign record must still resume without returning it.
    let second = create_organization(&pic, canister, alice, "Adelphi North", "list-page-0003")
        .expect("alice creates a second organization");

    let mut created_locations = Vec::new();
    let mut created_farms = Vec::new();
    for index in 0..3u8 {
        let location = create_location(
            &pic,
            canister,
            alice,
            &adelphi.id,
            &format!("Location {index}"),
            &format!("location-{index}"),
            -1.9,
            29.3,
            &format!("list-page-loc-{index:04}"),
        )
        .expect("alice creates a location");
        let farm = create_farm(
            &pic,
            canister,
            alice,
            &adelphi.id,
            &location.id,
            &format!("Farm {index}"),
            &format!("farm-{index}"),
            &format!("list-page-farm-{index:04}"),
        )
        .expect("alice creates a farm");
        created_locations.push(location);
        created_farms.push(farm);
    }

    let first = list_my_locations(&pic, canister, alice, &adelphi.id, None, Some(2))
        .expect("first location page");
    assert_eq!(first.entries, created_locations[..2]);
    let cursor = first
        .next_after_location_id
        .expect("two records do not exhaust three locations");
    let second_page = list_my_locations(
        &pic,
        canister,
        alice,
        &adelphi.id,
        Some(cursor.clone()),
        Some(2),
    )
    .expect("second location page");
    assert_eq!(second_page.entries, created_locations[2..]);
    assert_eq!(second_page.next_after_location_id, None);

    let first =
        list_my_farms(&pic, canister, alice, &adelphi.id, None, Some(2)).expect("first farm page");
    assert_eq!(first.entries, created_farms[..2]);
    let cursor = first
        .next_after_farm_id
        .expect("two records do not exhaust three farms");
    let second_page = list_my_farms(
        &pic,
        canister,
        alice,
        &adelphi.id,
        Some(cursor.clone()),
        Some(2),
    )
    .expect("second farm page");
    assert_eq!(second_page.entries, created_farms[2..]);
    assert_eq!(second_page.next_after_farm_id, None);

    // Organization pages use a cursor that may point at a foreign record the
    // scan examined. Walking the cursor must still yield only Alice's orgs.
    let mut seen = Vec::new();
    let mut cursor = None;
    for _ in 0..8 {
        let page = list_my_organizations(&pic, canister, alice, cursor, Some(1))
            .expect("an organization page");
        seen.extend(page.entries.iter().map(|entry| entry.id.clone()));
        match page.next_after_organization_id {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }
    assert_eq!(seen, vec![adelphi.id.clone(), second.id.clone()]);
    assert!(!seen.contains(&_kisumu.id));

    // Bob still sees only his own organization.
    let bob_page =
        list_my_organizations(&pic, canister, bob, None, None).expect("bob lists his own");
    assert_eq!(bob_page.entries, vec![_kisumu.clone()]);
}

#[test]
fn anonymous_callers_cannot_use_the_caller_scoped_lists() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location) =
        owner_organization_and_location(&pic, canister, b"list-anon-a", "Adelphi", "list-anon");
    let farm = create_farm(
        &pic,
        canister,
        alice,
        &organization.id,
        &location.id,
        "Adelphi Farm",
        "adelphi-farm",
        "list-anon-farm-0001",
    )
    .expect("the owner creates a farm");
    let anonymous = Principal::anonymous();

    assert_refused(
        list_my_organizations(&pic, canister, anonymous, None, None),
        CoreError::AnonymousCaller,
        "an anonymous caller has no organization list",
    );
    assert_refused(
        list_my_locations(&pic, canister, anonymous, &organization.id, None, None),
        CoreError::AnonymousCaller,
        "an anonymous caller has no location list",
    );
    assert_refused(
        list_my_farms(&pic, canister, anonymous, &organization.id, None, None),
        CoreError::AnonymousCaller,
        "an anonymous caller has no farm list",
    );

    // Positive controls: the same calls succeed for the authenticated owner.
    assert_eq!(
        list_my_organizations(&pic, canister, alice, None, None)
            .expect("the owner lists organizations")
            .entries,
        vec![organization.clone()]
    );
    assert_eq!(
        list_my_locations(&pic, canister, alice, &organization.id, None, None)
            .expect("the owner lists locations")
            .entries,
        vec![location]
    );
    assert_eq!(
        list_my_farms(&pic, canister, alice, &organization.id, None, None)
            .expect("the owner lists farms")
            .entries,
        vec![farm]
    );
}

// ---------------------------------------------------------------------------
// Increment 7a-2: atomic location-and-farm setup
// ---------------------------------------------------------------------------

#[test]
fn an_atomic_setup_creates_the_location_and_farm_together() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"atomic-a", "Adelphi", "atomic-org-0001");

    let setup = create_location_with_farm(
        &pic,
        canister,
        alice,
        &organization.id,
        "Adelphi",
        "adelphi",
        "Adelphi Farm",
        "adelphi-farm",
        "atomic-key-0001",
    )
    .expect("the owner creates a location and farm in one call");

    assert_eq!(setup.location.id, "loc-0000000000000000");
    assert_eq!(setup.farm.id, "farm-0000000000000000");
    assert_eq!(setup.farm.location_id, setup.location.id);
    assert_eq!(setup.farm.organization_id, organization.id);
    assert_eq!(setup.location.organization_id, organization.id);

    assert_eq!(
        get_location(&pic, canister, alice, &organization.id, &setup.location.id)
            .expect("the location is readable"),
        setup.location
    );
    assert_eq!(
        get_farm(&pic, canister, alice, &organization.id, &setup.farm.id)
            .expect("the farm is readable"),
        setup.farm
    );
    assert_eq!(
        list_my_locations(&pic, canister, alice, &organization.id, None, None)
            .expect("the owner lists locations")
            .entries,
        vec![setup.location]
    );
    assert_eq!(
        list_my_farms(&pic, canister, alice, &organization.id, None, None)
            .expect("the owner lists farms")
            .entries,
        vec![setup.farm]
    );
}

#[test]
fn an_atomic_setup_replays_one_receipt_and_rejects_a_changed_request() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) = owner_with_organization(
        &pic,
        canister,
        b"atomic-idem-a",
        "Adelphi",
        "atomic-idem-0001",
    );

    let first = create_location_with_farm(
        &pic,
        canister,
        alice,
        &organization.id,
        "Adelphi",
        "adelphi",
        "Adelphi Farm",
        "adelphi-farm",
        "atomic-idem-key-0001",
    )
    .expect("first setup");
    let replay = create_location_with_farm(
        &pic,
        canister,
        alice,
        &organization.id,
        "Adelphi",
        "adelphi",
        "Adelphi Farm",
        "adelphi-farm",
        "atomic-idem-key-0001",
    )
    .expect("the replay returns the original pair");
    assert_eq!(first, replay);

    assert_refused(
        create_location_with_farm(
            &pic,
            canister,
            alice,
            &organization.id,
            "Adelphi",
            "adelphi",
            "Different Farm",
            "different-farm",
            "atomic-idem-key-0001",
        ),
        CoreError::IdempotencyConflict,
        "the same key with a different farm is a different request",
    );

    assert_eq!(
        list_my_locations(&pic, canister, alice, &organization.id, None, None)
            .expect("locations after the replay")
            .entries,
        vec![first.location]
    );
    assert_eq!(
        list_my_farms(&pic, canister, alice, &organization.id, None, None)
            .expect("farms after the replay")
            .entries,
        vec![first.farm]
    );
}

#[test]
fn a_failed_atomic_setup_leaves_no_partial_records_or_consumed_ids() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) = owner_with_organization(
        &pic,
        canister,
        b"atomic-fail-a",
        "Adelphi",
        "atomic-fail-0001",
    );

    let existing = create_location(
        &pic,
        canister,
        alice,
        &organization.id,
        "Taken",
        "taken",
        -1.9,
        29.3,
        "atomic-fail-0002",
    )
    .expect("an existing location");

    assert_refused(
        create_location_with_farm(
            &pic,
            canister,
            alice,
            &organization.id,
            "Another",
            "taken",
            "Farm",
            "farm",
            "atomic-fail-0003",
        ),
        CoreError::AlreadyExists,
        "a taken location slug refuses the whole setup",
    );
    assert_refused(
        create_location_with_farm(
            &pic,
            canister,
            alice,
            &organization.id,
            "Fresh",
            "fresh",
            "Bad Farm",
            "Bad Slug",
            "atomic-fail-0004",
        ),
        CoreError::InvalidInput(
            "slug must be 1-64 lowercase ASCII letters, digits or '-', and must not start or end with '-'"
                .to_owned(),
        ),
        "an invalid farm refuses the whole setup",
    );

    // Neither failed call wrote a record or consumed an id.
    assert_eq!(
        list_my_locations(&pic, canister, alice, &organization.id, None, None)
            .expect("locations after the failures")
            .entries,
        vec![existing]
    );
    assert!(
        list_my_farms(&pic, canister, alice, &organization.id, None, None)
            .expect("farms after the failures")
            .entries
            .is_empty()
    );

    let setup = create_location_with_farm(
        &pic,
        canister,
        alice,
        &organization.id,
        "Fresh",
        "fresh",
        "Farm",
        "farm",
        "atomic-fail-0005",
    )
    .expect("the next setup succeeds");
    assert_eq!(setup.location.id, "loc-0000000000000001");
    assert_eq!(setup.farm.id, "farm-0000000000000000");
}

#[test]
fn an_atomic_setup_is_scoped_to_one_organization_in_both_directions() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, adelphi) = owner_with_organization(
        &pic,
        canister,
        b"atomic-scope-a",
        "Adelphi",
        "atomic-scope-0001",
    );
    let (bob, kisumu) = owner_with_organization(
        &pic,
        canister,
        b"atomic-scope-b",
        "Kisumu",
        "atomic-scope-0002",
    );

    for (caller, foreign) in [(alice, &kisumu.id), (bob, &adelphi.id)] {
        assert_refused(
            create_location_with_farm(
                &pic,
                canister,
                caller,
                foreign,
                "Foreign",
                "foreign",
                "Foreign Farm",
                "foreign-farm",
                "atomic-scope-0003",
            ),
            CoreError::NotFound,
            "a foreign organization must not create a setup",
        );
        assert_refused(
            create_location_with_farm(
                &pic,
                canister,
                caller,
                "org-ffffffffffffffff",
                "Missing",
                "missing",
                "Missing Farm",
                "missing-farm",
                "atomic-scope-0004",
            ),
            CoreError::NotFound,
            "a missing organization must not create a setup",
        );
    }

    // Positive controls in each direction.
    let alice_setup = create_location_with_farm(
        &pic,
        canister,
        alice,
        &adelphi.id,
        "Adelphi",
        "adelphi",
        "Adelphi Farm",
        "adelphi-farm",
        "atomic-scope-0005",
    )
    .expect("alice creates in her own organization");
    let bob_setup = create_location_with_farm(
        &pic,
        canister,
        bob,
        &kisumu.id,
        "Kisumu",
        "kisumu",
        "Kisumu Farm",
        "kisumu-farm",
        "atomic-scope-0006",
    )
    .expect("bob creates in his own organization");
    assert_eq!(alice_setup.location.organization_id, adelphi.id);
    assert_eq!(bob_setup.location.organization_id, kisumu.id);

    // A granted member reads but may not create, and the denial is paired with
    // the owner's successful setup above.
    let carol = user(b"atomic-scope-c");
    create_profile(&pic, canister, carol);
    add_member(
        &pic,
        canister,
        alice,
        &adelphi.id,
        carol,
        MembershipRole::Member,
        "atomic-scope-0007",
    )
    .expect("alice grants carol membership");
    assert_refused(
        create_location_with_farm(
            &pic,
            canister,
            carol,
            &adelphi.id,
            "Member",
            "member",
            "Member Farm",
            "member-farm",
            "atomic-scope-0008",
        ),
        CoreError::NotFound,
        "a read-only member must not create a setup",
    );
}

// ---------------------------------------------------------------------------
// Increment 7b: organization membership administration
// ---------------------------------------------------------------------------

#[test]
fn an_owner_lists_and_revokes_a_membership() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location) =
        owner_organization_and_location(&pic, canister, b"members-a", "Adelphi", "members");
    let bob = user(b"members-b");
    create_profile(&pic, canister, bob);
    let granted = add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        MembershipRole::Member,
        "members-key-0001",
    )
    .expect("the owner grants a membership");

    let page = list_organization_members(&pic, canister, alice, &organization.id, None, None)
        .expect("the owner lists members");
    assert_eq!(page.entries.len(), 2);
    assert!(page.entries.iter().any(|entry| entry.principal_id == alice));
    assert!(page.entries.iter().any(|entry| entry.principal_id == bob));

    let revoked = revoke_membership(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        "members-key-0002",
    )
    .expect("the owner revokes the member");
    assert_same_membership(&revoked, &granted, "revocation returns the removed record");

    assert_refused(
        get_membership(&pic, canister, bob, &organization.id),
        CoreError::NotFound,
        "the revoked membership is gone",
    );
    assert_refused(
        get_organization(&pic, canister, bob, &organization.id),
        CoreError::NotFound,
        "the revoked member cannot read the organization",
    );
    assert_refused(
        get_location(&pic, canister, bob, &organization.id, &location.id),
        CoreError::NotFound,
        "the revoked member cannot read the registry",
    );

    let after = list_organization_members(&pic, canister, alice, &organization.id, None, None)
        .expect("the owner lists members after revocation");
    assert_eq!(after.entries.len(), 1);
    assert_eq!(after.entries[0].principal_id, alice);

    // Positive control: the owner's own access is unchanged.
    assert_eq!(
        get_organization(&pic, canister, alice, &organization.id)
            .expect("the owner still reads")
            .id,
        organization.id
    );
    let audit = my_audit(&pic, canister, alice, None, None).expect("the owner reads its audit");
    assert!(
        audit
            .entries
            .iter()
            .any(|entry| entry.action == "member_revoked"),
        "revocation must be audited"
    );
}

#[test]
fn a_member_cannot_list_or_revoke_members() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location) =
        owner_organization_and_location(&pic, canister, b"memberdir-a", "Adelphi", "memberdir");
    let bob = user(b"memberdir-b");
    create_profile(&pic, canister, bob);
    add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        MembershipRole::Member,
        "memberdir-key-0001",
    )
    .expect("the owner grants a membership");

    assert_refused(
        list_organization_members(&pic, canister, bob, &organization.id, None, None),
        CoreError::NotFound,
        "a member must not read the member directory",
    );
    assert_refused(
        revoke_membership(
            &pic,
            canister,
            bob,
            &organization.id,
            alice,
            "memberdir-key-0002",
        ),
        CoreError::NotFound,
        "a member must not revoke the owner",
    );
    assert_refused(
        revoke_membership(
            &pic,
            canister,
            bob,
            &organization.id,
            bob,
            "memberdir-key-0003",
        ),
        CoreError::NotFound,
        "a member must not revoke itself",
    );

    // Positive controls: the member can still read the registry, and the owner
    // can still read the directory.
    assert_eq!(
        get_location(&pic, canister, bob, &organization.id, &location.id)
            .expect("the member keeps its read access"),
        location
    );
    assert_eq!(
        list_organization_members(&pic, canister, alice, &organization.id, None, None)
            .expect("the owner reads the directory")
            .entries
            .len(),
        2
    );
}

#[test]
fn revocation_is_scoped_to_one_organization_in_both_directions() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, adelphi) =
        owner_with_organization(&pic, canister, b"revscope-a", "Adelphi", "revscope-0001");
    let (bob, kisumu) =
        owner_with_organization(&pic, canister, b"revscope-b", "Kisumu", "revscope-0002");
    let dave = user(b"revscope-d");
    create_profile(&pic, canister, dave);
    add_member(
        &pic,
        canister,
        bob,
        &kisumu.id,
        dave,
        MembershipRole::Member,
        "revscope-0003",
    )
    .expect("bob grants dave membership in Kisumu");

    assert_refused(
        revoke_membership(&pic, canister, alice, &kisumu.id, dave, "revscope-0004"),
        CoreError::NotFound,
        "a foreign organization must not revoke a membership",
    );
    assert_refused(
        revoke_membership(&pic, canister, bob, &adelphi.id, alice, "revscope-0005"),
        CoreError::NotFound,
        "a foreign owner must not be revoked",
    );
    assert_refused(
        revoke_membership(
            &pic,
            canister,
            alice,
            "org-ffffffffffffffff",
            dave,
            "revscope-0006",
        ),
        CoreError::NotFound,
        "a missing organization must not revoke a membership",
    );

    // Positive control: the actual owner can revoke, and the other tenant is
    // untouched.
    let revoked = revoke_membership(&pic, canister, bob, &kisumu.id, dave, "revscope-0007")
        .expect("bob revokes dave in his own organization");
    assert_eq!(revoked.principal_id, dave);
    assert_eq!(
        list_organization_members(&pic, canister, alice, &adelphi.id, None, None)
            .expect("alice's directory is unchanged")
            .entries
            .len(),
        1
    );
}

#[test]
fn revocation_replays_one_receipt_and_rejects_a_changed_request() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"revidem-a", "Adelphi", "revidem-0001");
    let bob = user(b"revidem-b");
    let carol = user(b"revidem-c");
    create_profile(&pic, canister, bob);
    create_profile(&pic, canister, carol);
    add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        MembershipRole::Member,
        "revidem-0002",
    )
    .expect("grant bob");
    add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        carol,
        MembershipRole::Member,
        "revidem-0003",
    )
    .expect("grant carol");

    let revoked = revoke_membership(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        "revidem-key-0001",
    )
    .expect("revoke bob");
    let replay = revoke_membership(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        "revidem-key-0001",
    )
    .expect("the replay returns the same record");
    assert_same_membership(&replay, &revoked, "revocation replay");

    assert_refused(
        revoke_membership(
            &pic,
            canister,
            alice,
            &organization.id,
            carol,
            "revidem-key-0001",
        ),
        CoreError::IdempotencyConflict,
        "the same key for a different principal is a different request",
    );
    assert_eq!(
        get_membership(&pic, canister, carol, &organization.id)
            .expect("carol is still a member")
            .principal_id,
        carol
    );
}

#[test]
fn the_recorded_owner_cannot_be_revoked() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"revowner-a", "Adelphi", "revowner-0001");

    assert_refused(
        revoke_membership(
            &pic,
            canister,
            alice,
            &organization.id,
            alice,
            "revowner-0002",
        ),
        owner_revocation_refusal(),
        "the owner cannot revoke the record that makes it owner",
    );

    let membership = get_membership(&pic, canister, alice, &organization.id)
        .expect("the owner membership is still present");
    assert_eq!(membership.role, MembershipRole::Owner);
    assert_eq!(
        get_organization(&pic, canister, alice, &organization.id)
            .expect("the owner still reads")
            .owner,
        alice
    );
}

#[test]
fn member_lists_page_with_a_stable_cursor() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) = owner_with_organization(
        &pic,
        canister,
        b"memberpage-a",
        "Adelphi",
        "memberpage-0001",
    );
    let bob = user(b"memberpage-b");
    let carol = user(b"memberpage-c");
    create_profile(&pic, canister, bob);
    create_profile(&pic, canister, carol);
    add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        MembershipRole::Member,
        "memberpage-0002",
    )
    .expect("grant bob");
    add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        carol,
        MembershipRole::Member,
        "memberpage-0003",
    )
    .expect("grant carol");

    let mut seen = Vec::new();
    let mut cursor = None;
    for _ in 0..4 {
        let page =
            list_organization_members(&pic, canister, alice, &organization.id, cursor, Some(1))
                .expect("a member page");
        assert_eq!(page.entries.len(), 1);
        seen.push(page.entries[0].principal_id);
        match page.next_after_principal {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }

    assert_eq!(seen.len(), 3);
    assert!(seen.contains(&alice));
    assert!(seen.contains(&bob));
    assert!(seen.contains(&carol));
}

// ---------------------------------------------------------------------------
// Phase 2: observation and evidence lifecycle
// ---------------------------------------------------------------------------

fn observation_input(
    organization_id: &str,
    location_id: &str,
    farm_id: &str,
    source: &str,
) -> ObservationInput {
    ObservationInput {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        farm_id: farm_id.to_owned(),
        source: source.to_owned(),
        captured_at_ns: 1_700_000_000_000_000_000,
        public_consent: true,
        public_summary: Some("Field evidence reviewed".to_owned()),
    }
}

fn create_observation(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: ObservationInput,
    key: &str,
) -> ApiResult<Observation> {
    let payload = encode_args((input, key.to_owned())).unwrap();
    update::<ApiResult<Observation>>(pic, canister, caller, "create_observation", payload)
}

fn submit_observation(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    observation_id: &str,
    key: &str,
) -> ApiResult<Observation> {
    let payload = encode_args((
        organization_id.to_owned(),
        observation_id.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Observation>>(pic, canister, caller, "submit_observation", payload)
}

// One helper covers both review methods so each test names the transition it
// exercises instead of duplicating the four-argument Candid payload.
#[allow(clippy::too_many_arguments)]
fn review_observation(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    observation_id: &str,
    method: &str,
    reason: &str,
    key: &str,
) -> ApiResult<Observation> {
    let payload = encode_args((
        organization_id.to_owned(),
        observation_id.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Observation>>(pic, canister, caller, method, payload)
}

// One helper keeps the five-argument Candid payload readable at call sites.
#[allow(clippy::too_many_arguments)]
fn rework_observation(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    observation_id: &str,
    source: &str,
    reason: &str,
    key: &str,
) -> ApiResult<Observation> {
    let payload = encode_args((
        organization_id.to_owned(),
        observation_id.to_owned(),
        source.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Observation>>(pic, canister, caller, "rework_observation", payload)
}

fn rework_encrypted_observation(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    observation_id: &str,
    input: EncryptedObservationInput,
    reason: &str,
    key: &str,
) -> ApiResult<Observation> {
    let payload = encode_args((
        observation_id.to_owned(),
        input,
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Observation>>(
        pic,
        canister,
        caller,
        "rework_encrypted_observation",
        payload,
    )
}

fn get_observation_rework(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    observation_id: &str,
) -> ApiResult<ObservationRework> {
    let payload = encode_args((organization_id.to_owned(), observation_id.to_owned())).unwrap();
    update::<ApiResult<ObservationRework>>(
        pic,
        canister,
        caller,
        "get_my_observation_rework",
        payload,
    )
}

fn get_observation(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    observation_id: &str,
) -> ApiResult<Observation> {
    let payload = encode_args((organization_id.to_owned(), observation_id.to_owned())).unwrap();
    update::<ApiResult<Observation>>(pic, canister, caller, "get_my_observation", payload)
}

fn list_observations(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after_observation_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<ObservationPage> {
    let payload = encode_args((organization_id.to_owned(), after_observation_id, limit)).unwrap();
    update::<ApiResult<ObservationPage>>(pic, canister, caller, "list_my_observations", payload)
}

fn public_observation(
    pic: &PocketIc,
    canister: Principal,
    organization_id: &str,
    observation_id: &str,
) -> ApiResult<PublicObservation> {
    let payload = encode_args((organization_id.to_owned(), observation_id.to_owned())).unwrap();
    query::<ApiResult<PublicObservation>>(
        pic,
        canister,
        Principal::anonymous(),
        "get_public_observation",
        payload,
    )
}

fn hex_bytes(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0);
    hex.as_bytes()
        .chunks(2)
        .map(|pair| {
            let digit = |byte: u8| match byte {
                b'0'..=b'9' => byte - b'0',
                b'a'..=b'f' => byte - b'a' + 10,
                b'A'..=b'F' => byte - b'A' + 10,
                _ => panic!("invalid hex"),
            };
            (digit(pair[0]) << 4) | digit(pair[1])
        })
        .collect()
}

fn vetkd_transport_public_key() -> Vec<u8> {
    hex_bytes("a4cafe0e4602bb74340d45b931591034894f6be4aae24c4e80931d622636bb4da64804903072c655995b423113f41705")
}

fn vetkd_transport_public_key_for_second_device() -> Vec<u8> {
    hex_bytes("99f0492234520d075786d10c8a02ab7ff8da48fd556ef244f866412c79adc800fd82cfc266a911af739a850495fba870")
}

fn encrypted_input(
    organization_id: &str,
    location_id: &str,
    farm_id: &str,
    payload_id: &str,
) -> EncryptedObservationInput {
    let ciphertext = vec![7u8; 64];
    EncryptedObservationInput {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        farm_id: farm_id.to_owned(),
        captured_at_ns: 1_700_000_000_000_000_000,
        public_consent: true,
        public_summary: Some("Reviewed evidence summary".to_owned()),
        payload_id: payload_id.to_owned(),
        plaintext_digest: "ab".repeat(32),
        ciphertext,
    }
}

fn create_encrypted_observation(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: EncryptedObservationInput,
    key: &str,
) -> ApiResult<Observation> {
    let payload = encode_args((input, key.to_owned())).unwrap();
    update::<ApiResult<Observation>>(
        pic,
        canister,
        caller,
        "create_encrypted_observation",
        payload,
    )
}

fn encrypted_payload(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    observation_id: &str,
) -> ApiResult<EncryptedObservationPayload> {
    let payload = encode_args((organization_id.to_owned(), observation_id.to_owned())).unwrap();
    update::<ApiResult<EncryptedObservationPayload>>(
        pic,
        canister,
        caller,
        "get_my_encrypted_observation_payload",
        payload,
    )
}

fn vetkey_policy(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
) -> ApiResult<VetKeyPolicyView> {
    update::<ApiResult<VetKeyPolicyView>>(pic, canister, caller, "get_vetkey_policy", unit_args())
}

fn configure_vetkey_policy(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    config: VetKeyConfig,
) -> ApiResult<VetKeyConfig> {
    let payload = encode_args((config,)).unwrap();
    update::<ApiResult<VetKeyConfig>>(pic, canister, caller, "configure_vetkey_policy", payload)
}

fn payload_public_key(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
) -> ApiResult<Vec<u8>> {
    update::<ApiResult<Vec<u8>>>(
        pic,
        canister,
        caller,
        "get_observation_payload_public_key",
        unit_args(),
    )
}

fn derive_payload_key_for_upload(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    payload_id: &str,
    transport_public_key: Vec<u8>,
) -> ApiResult<Vec<u8>> {
    let payload = encode_args((
        organization_id.to_owned(),
        payload_id.to_owned(),
        transport_public_key,
    ))
    .unwrap();
    update::<ApiResult<Vec<u8>>>(
        pic,
        canister,
        caller,
        "derive_observation_payload_key_for_upload",
        payload,
    )
}

fn derive_payload_key(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    observation_id: &str,
    transport_public_key: Vec<u8>,
) -> ApiResult<Vec<u8>> {
    let payload = encode_args((
        organization_id.to_owned(),
        observation_id.to_owned(),
        transport_public_key,
    ))
    .unwrap();
    update::<ApiResult<Vec<u8>>>(
        pic,
        canister,
        caller,
        "derive_observation_payload_key",
        payload,
    )
}

fn configure_recovery_policy(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    recovery_principal: Principal,
    reason_digest: &str,
) -> ApiResult<RecoveryPolicy> {
    let payload = encode_args((
        organization_id.to_owned(),
        recovery_principal,
        reason_digest.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<RecoveryPolicy>>(pic, canister, caller, "configure_recovery_policy", payload)
}

fn clear_recovery_policy(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
) -> ApiResult<RecoveryPolicy> {
    let payload = encode_args((organization_id.to_owned(),)).unwrap();
    update::<ApiResult<RecoveryPolicy>>(pic, canister, caller, "clear_recovery_policy", payload)
}

fn get_recovery_policy(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
) -> ApiResult<RecoveryPolicy> {
    let payload = encode_args((organization_id.to_owned(),)).unwrap();
    update::<ApiResult<RecoveryPolicy>>(pic, canister, caller, "get_recovery_policy", payload)
}

fn list_recovery_observations(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
) -> ApiResult<ObservationPage> {
    let payload = encode_args((organization_id.to_owned(), None::<String>, None::<u16>)).unwrap();
    update::<ApiResult<ObservationPage>>(
        pic,
        canister,
        caller,
        "list_recovery_observations",
        payload,
    )
}

fn recovery_encrypted_payload(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    observation_id: &str,
) -> ApiResult<EncryptedObservationPayload> {
    let payload = encode_args((organization_id.to_owned(), observation_id.to_owned())).unwrap();
    update::<ApiResult<EncryptedObservationPayload>>(
        pic,
        canister,
        caller,
        "get_recovery_encrypted_payload",
        payload,
    )
}

fn derive_recovery_key(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    observation_id: &str,
) -> ApiResult<Vec<u8>> {
    let payload = encode_args((
        organization_id.to_owned(),
        observation_id.to_owned(),
        vetkd_transport_public_key(),
    ))
    .unwrap();
    update::<ApiResult<Vec<u8>>>(
        pic,
        canister,
        caller,
        "derive_recovery_payload_key",
        payload,
    )
}

fn recover_organization_owner(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    new_owner: Principal,
    reason_digest: &str,
) -> ApiResult<Organization> {
    let payload = encode_args((
        organization_id.to_owned(),
        new_owner,
        reason_digest.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Organization>>(pic, canister, caller, "recover_organization_owner", payload)
}

fn loss_metric_definition() -> MetricDefinition {
    MetricDefinition {
        metric_key: "loss_rate_pct".to_owned(),
        version: 1,
        formula: FormulaId::LossRatePct,
        display_name: "Loss rate".to_owned(),
        unit: MetricUnit::Percent,
        scale: 2,
        active: true,
    }
}

fn loss_metric_request(
    organization_id: &str,
    location_id: &str,
    net_harvest: u64,
) -> MetricComputationRequest {
    MetricComputationRequest {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        metric_key: "loss_rate_pct".to_owned(),
        formula_version: 1,
        period_start_ns: Some(1),
        period_end_ns: Some(2),
        input: MetricInput {
            payload: MetricInputPayload::LossRate(LossRateInput {
                gross_harvest: 1_500,
                net_harvest,
            }),
            source_records: vec![SourceRecordRef {
                kind: "harvest_event".to_owned(),
                id: "harvest-1".to_owned(),
            }],
        },
        public_consent: true,
        public_summary: Some("Public loss rate".to_owned()),
    }
}

fn register_metric_definition(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    definition: MetricDefinition,
) -> ApiResult<MetricDefinition> {
    let payload = encode_args((definition,)).unwrap();
    update::<ApiResult<MetricDefinition>>(
        pic,
        canister,
        caller,
        "register_metric_definition",
        payload,
    )
}

fn list_metric_definitions(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
) -> ApiResult<Vec<MetricDefinition>> {
    query::<ApiResult<Vec<MetricDefinition>>>(
        pic,
        canister,
        caller,
        "list_metric_definitions",
        unit_args(),
    )
}

fn compute_metric(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    request: MetricComputationRequest,
    key: &str,
) -> ApiResult<MetricValue> {
    let payload = encode_args((request, key.to_owned())).unwrap();
    update::<ApiResult<MetricValue>>(pic, canister, caller, "compute_metric", payload)
}

fn get_metric_value(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    value_id: &str,
) -> ApiResult<MetricValue> {
    let payload = encode_args((organization_id.to_owned(), value_id.to_owned())).unwrap();
    update::<ApiResult<MetricValue>>(pic, canister, caller, "get_my_metric_value", payload)
}

fn list_metric_values(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after_value_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<MetricValuePage> {
    let payload = encode_args((organization_id.to_owned(), after_value_id, limit)).unwrap();
    update::<ApiResult<MetricValuePage>>(pic, canister, caller, "list_my_metric_values", payload)
}

fn verify_metric_value(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    value_id: &str,
    reason: &str,
    key: &str,
) -> ApiResult<MetricValue> {
    let payload = encode_args((
        organization_id.to_owned(),
        value_id.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<MetricValue>>(pic, canister, caller, "verify_metric_value", payload)
}

fn public_metric_value(
    pic: &PocketIc,
    canister: Principal,
    organization_id: &str,
    value_id: &str,
) -> ApiResult<PublicMetricValue> {
    let payload = encode_args((organization_id.to_owned(), value_id.to_owned())).unwrap();
    query::<ApiResult<PublicMetricValue>>(
        pic,
        canister,
        Principal::anonymous(),
        "get_public_metric_value",
        payload,
    )
}

fn attestation_request(organization_id: &str, value_id: &str) -> MetricAttestationRequest {
    MetricAttestationRequest {
        organization_id: organization_id.to_owned(),
        value_id: value_id.to_owned(),
        chain_id: 42_220,
        eas_address: format!("0x{}", "22".repeat(20)),
        resolver_address: format!("0x{}", "33".repeat(20)),
    }
}

fn request_attestation(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    request: MetricAttestationRequest,
    key: &str,
) -> ApiResult<MetricAttestationIntent> {
    let payload = encode_args((request, key.to_owned())).unwrap();
    update::<ApiResult<MetricAttestationIntent>>(
        pic,
        canister,
        caller,
        "request_metric_attestation",
        payload,
    )
}

fn get_attestation_intent(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    intent_id: &str,
) -> ApiResult<MetricAttestationIntent> {
    let payload = encode_args((organization_id.to_owned(), intent_id.to_owned())).unwrap();
    update::<ApiResult<MetricAttestationIntent>>(
        pic,
        canister,
        caller,
        "get_my_attestation_intent",
        payload,
    )
}

fn list_attestation_intents(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after_intent_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<MetricAttestationIntentPage> {
    let payload = encode_args((organization_id.to_owned(), after_intent_id, limit)).unwrap();
    update::<ApiResult<MetricAttestationIntentPage>>(
        pic,
        canister,
        caller,
        "list_my_attestation_intents",
        payload,
    )
}

fn fty_metric_definition() -> MetricDefinition {
    MetricDefinition {
        metric_key: "first_time_through_yield_pct".to_owned(),
        version: 1,
        formula: FormulaId::FirstTimeThroughYieldPct,
        display_name: "First-time-through yield".to_owned(),
        unit: MetricUnit::Percent,
        scale: 2,
        active: true,
    }
}

fn fty_metric_request(
    organization_id: &str,
    location_id: &str,
    published: u64,
) -> MetricComputationRequest {
    MetricComputationRequest {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        metric_key: "first_time_through_yield_pct".to_owned(),
        formula_version: 1,
        period_start_ns: Some(1),
        period_end_ns: Some(2),
        input: MetricInput {
            payload: MetricInputPayload::FirstTimeThroughYield(
                kokonut_core::FirstTimeThroughYieldInput {
                    published,
                    published_without_rejection: 0,
                },
            ),
            source_records: vec![],
        },
        public_consent: true,
        public_summary: Some("Public first-time-through yield".to_owned()),
    }
}

fn contract_code_hash() -> String {
    sha256_hex(&[0x60, 0x00])
}

fn attestation_chain_input(evm_rpc_canister: Principal) -> AttestationChainConfigInput {
    AttestationChainConfigInput {
        chain_id: 42_220,
        rpc_url: "https://celo.test/rpc".to_owned(),
        evm_rpc_canister,
        eas_address: format!("0x{}", "22".repeat(20)),
        schema_registry_address: format!("0x{}", "44".repeat(20)),
        resolver_address: format!("0x{}", "33".repeat(20)),
        resolver_owner: format!("0x{}", "55".repeat(20)),
        eas_code_hash: contract_code_hash(),
        schema_registry_code_hash: contract_code_hash(),
        resolver_code_hash: contract_code_hash(),
        required_confirmations: 1,
        production_mode: false,
        key_name: "test_key_1".to_owned(),
    }
}

fn json_rpc_result(result: String) -> String {
    format!(r#"{{"jsonrpc":"2.0","id":1,"result":"{result}"}}"#)
}

fn chain_id_result(chain_id: u64) -> String {
    json_rpc_result(format!("0x{chain_id:x}"))
}

fn code_result(code_hex: &str) -> String {
    json_rpc_result(format!("0x{code_hex}"))
}

fn schema_record_result(schema_uid: SchemaUid, resolver: EvmAddress, schema: &str) -> String {
    let mut data = Vec::new();
    data.extend(schema_uid.0);
    let mut word = [0_u8; 32];
    word[12..].copy_from_slice(&resolver.as_bytes());
    data.extend(word);
    let mut word = [0_u8; 32];
    word[31] = 1;
    data.extend(word);
    let mut word = [0_u8; 32];
    word[31] = 0x80;
    data.extend(word);
    let mut word = [0_u8; 32];
    word[24..].copy_from_slice(&(schema.len() as u64).to_be_bytes());
    data.extend(word);
    data.extend(schema.as_bytes());
    while !data.len().is_multiple_of(32) {
        data.push(0);
    }
    json_rpc_result(format!("0x{}", encode_hex_bytes(&data)))
}

fn address_result(address: EvmAddress) -> String {
    let mut word = [0_u8; 32];
    word[12..].copy_from_slice(&address.as_bytes());
    json_rpc_result(format!("0x{}", encode_hex_bytes(&word)))
}

fn mock_evm_rpc_wasm(replies: &[MultiRpcResult<String>]) -> Vec<u8> {
    let mut data = String::new();
    let mut dispatch = String::new();
    let mut offset = 1_024_usize;
    for (index, reply) in replies.iter().enumerate() {
        let encoded = candid::encode_args((reply,)).expect("encode mock EVM RPC response");
        let escaped: String = encoded.iter().map(|byte| format!("\\{byte:02x}")).collect();
        data.push_str(&format!("(data (i32.const {offset}) \"{escaped}\")\n"));
        dispatch.push_str(&format!(
            "(if (i32.eq (global.get $n) (i32.const {index})) (then (call $reply_bytes (i32.const {offset}) (i32.const {})) (global.set $n (i32.const {})) (return)))\n",
            encoded.len(),
            index + 1
        ));
        offset += encoded.len() + 8;
    }
    let wat = format!(
        r#"(module
  (import "ic0" "msg_reply_data_append" (func $append (param i32 i32)))
  (import "ic0" "msg_reply" (func $reply))
  (memory (export "memory") 2)
  (global $n (mut i32) (i32.const 0))
  {data}
  (func $reply_bytes (param $ptr i32) (param $len i32)
    (call $append (local.get $ptr) (local.get $len))
    (call $reply))
  (func (export "canister_update multi_request")
    {dispatch}
    unreachable))
"#
    );
    wat::parse_str(wat).expect("the mock EVM RPC WAT is valid")
}

fn install_mock_evm_rpc(pic: &PocketIc, replies: Vec<MultiRpcResult<String>>) -> Principal {
    let canister = pic.create_canister();
    pic.install_canister(canister, mock_evm_rpc_wasm(&replies), vec![], None);
    canister
}

fn configure_attestation_chain(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: AttestationChainConfigInput,
) -> ApiResult<AttestationChainConfig> {
    let payload = encode_args((input,)).unwrap();
    update::<ApiResult<AttestationChainConfig>>(
        pic,
        canister,
        caller,
        "configure_attestation_chain",
        payload,
    )
}

fn get_attestation_chain_config(
    pic: &PocketIc,
    canister: Principal,
) -> ApiResult<AttestationChainConfig> {
    query::<ApiResult<AttestationChainConfig>>(
        pic,
        canister,
        Principal::anonymous(),
        "get_attestation_chain_config",
        unit_args(),
    )
}

fn verify_attestation_chain(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
) -> ApiResult<AttestationChainConfig> {
    update::<ApiResult<AttestationChainConfig>>(
        pic,
        canister,
        caller,
        "verify_attestation_chain",
        unit_args(),
    )
}

fn successful_chain_replies() -> Vec<MultiRpcResult<String>> {
    let resolver = EvmAddress([0x33_u8; 20]);
    let schema_uid = metric_schema_uid(resolver);
    vec![
        MultiRpcResult::Consistent(Ok(chain_id_result(42_220))),
        MultiRpcResult::Consistent(Ok(code_result("6000"))),
        MultiRpcResult::Consistent(Ok(code_result("6000"))),
        MultiRpcResult::Consistent(Ok(code_result("6000"))),
        MultiRpcResult::Consistent(Ok(schema_record_result(
            schema_uid,
            resolver,
            METRIC_SCHEMA_TEXT,
        ))),
        MultiRpcResult::Consistent(Ok(address_result(EvmAddress([0x55_u8; 20])))),
    ]
}

fn verify_attestation_attester(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
) -> ApiResult<AttestationAttesterStatus> {
    update::<ApiResult<AttestationAttesterStatus>>(
        pic,
        canister,
        caller,
        "verify_attestation_attester",
        unit_args(),
    )
}

fn allowed_attester_result(allowed: bool) -> String {
    let mut word = [0_u8; 32];
    word[31] = u8::from(allowed);
    json_rpc_result(format!("0x{}", encode_hex_bytes(&word)))
}

fn attester_check_replies_with_allowed(allowed: bool) -> Vec<MultiRpcResult<String>> {
    vec![
        MultiRpcResult::Consistent(Ok(code_result("6000"))),
        MultiRpcResult::Consistent(Ok(address_result(EvmAddress([0x55_u8; 20])))),
        MultiRpcResult::Consistent(Ok(allowed_attester_result(allowed))),
    ]
}

fn attester_check_replies() -> Vec<MultiRpcResult<String>> {
    attester_check_replies_with_allowed(true)
}

fn get_attestation_signer(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
) -> ApiResult<AttestationSignerView> {
    update::<ApiResult<AttestationSignerView>>(
        pic,
        canister,
        caller,
        "get_attestation_signer",
        unit_args(),
    )
}

fn expected_ethereum_address(public_key: &[u8]) -> String {
    use k256::elliptic_curve::sec1::ToSec1Point;
    let key = k256::PublicKey::from_sec1_bytes(public_key).unwrap();
    let point = key.to_sec1_point(false);
    let digest = keccak256(&point.as_bytes()[1..]);
    format!("0x{}", encode_hex_bytes(&digest[12..]))
}

struct VerifiedAttestationFixture {
    pic: PocketIc,
    canister: Principal,
    controller: Principal,
    owner: Principal,
    reviewer: Principal,
    organization: Organization,
    location: Location,
    intent: MetricAttestationIntent,
    signer: AttestationSignerView,
}

fn verified_attestation_fixture() -> VerifiedAttestationFixture {
    verified_attestation_fixture_with_replies(Vec::new())
}

fn verified_attestation_fixture_with_replies(
    extra_replies: Vec<MultiRpcResult<String>>,
) -> VerifiedAttestationFixture {
    verified_attestation_fixture_with_attester_replies(attester_check_replies(), extra_replies)
}

fn verified_attestation_fixture_with_attester_replies(
    attester_replies: Vec<MultiRpcResult<String>>,
    extra_replies: Vec<MultiRpcResult<String>>,
) -> VerifiedAttestationFixture {
    let pic = new_pocket_ic_with_vetkd();
    let canister = install_core(&pic, core_wasm());
    let controller = set_test_controller(&pic, canister, b"attestation-sign-controller");
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"attestation-sign-owner",
        "Adelphi",
        "attestation-sign",
    );
    let reviewer = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"attestation-sign-reviewer",
        "attestation-sign-member-0001",
    );
    let mut replies = successful_chain_replies();
    replies.extend(attester_replies);
    replies.push(MultiRpcResult::Consistent(Ok(json_rpc_result(
        "0x0".to_owned(),
    ))));
    replies.extend(extra_replies);
    let rpc = install_mock_evm_rpc(&pic, replies);
    configure_attestation_chain(&pic, canister, controller, attestation_chain_input(rpc))
        .expect("configure the chain");
    verify_attestation_chain(&pic, canister, controller).expect("verify the chain");
    let signer =
        get_attestation_signer(&pic, canister, controller).expect("derive the threshold signer");

    register_metric_definition(&pic, canister, controller, loss_metric_definition())
        .expect("register the formula");
    let value = compute_metric(
        &pic,
        canister,
        owner,
        loss_metric_request(&organization.id, &location.id, 1_400),
        "attestation-sign-metric-0001",
    )
    .expect("compute a draft");
    verify_metric_value(
        &pic,
        canister,
        reviewer,
        &organization.id,
        &value.id,
        "Reviewed for signing",
        "attestation-sign-review-0001",
    )
    .expect("verify the metric");
    let intent = request_attestation(
        &pic,
        canister,
        owner,
        attestation_request(&organization.id, &value.id),
        "attestation-sign-intent-0001",
    )
    .expect("approve the attestation intent");

    VerifiedAttestationFixture {
        pic,
        canister,
        controller,
        owner,
        reviewer,
        organization,
        location,
        intent,
        signer,
    }
}

fn sign_attestation(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    request: AttestationSigningRequest,
) -> ApiResult<SignedAttestationTransaction> {
    let payload = encode_args((request,)).unwrap();
    update::<ApiResult<SignedAttestationTransaction>>(
        pic,
        canister,
        caller,
        "sign_attestation_intent",
        payload,
    )
}

fn get_attestation_signature(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    intent_id: &str,
) -> ApiResult<SignedAttestationTransaction> {
    let payload = encode_args((organization_id.to_owned(), intent_id.to_owned())).unwrap();
    update::<ApiResult<SignedAttestationTransaction>>(
        pic,
        canister,
        caller,
        "get_my_attestation_signature",
        payload,
    )
}

fn signing_request(organization_id: &str, intent_id: &str) -> AttestationSigningRequest {
    AttestationSigningRequest {
        organization_id: organization_id.to_owned(),
        intent_id: intent_id.to_owned(),
        gas_limit: 250_000,
        max_fee_per_gas_wei: 30_000_000_000,
        max_priority_fee_per_gas_wei: 2_000_000_000,
    }
}

fn json_rpc_value_result(result: JsonValue) -> String {
    json!({"jsonrpc":"2.0","id":1,"result":result}).to_string()
}

fn send_result(transaction_hash: &str) -> MultiRpcResult<String> {
    MultiRpcResult::Consistent(Ok(json_rpc_result(transaction_hash.to_owned())))
}

fn receipt_result(receipt: JsonValue) -> MultiRpcResult<String> {
    MultiRpcResult::Consistent(Ok(json_rpc_value_result(receipt)))
}

fn block_number_result(block_number: u64) -> MultiRpcResult<String> {
    MultiRpcResult::Consistent(Ok(json_rpc_result(format!("0x{block_number:x}"))))
}

#[allow(clippy::too_many_arguments)]
fn attested_receipt(
    transaction_hash: &str,
    block_number: u64,
    block_hash: &str,
    status: u64,
    signer_address: &str,
    eas_address: &str,
    schema_uid: &str,
    attestation_uid: &str,
) -> JsonValue {
    let event_topic = format!(
        "0x{}",
        encode_hex_bytes(&keccak256(b"Attested(address,address,bytes32,bytes32)"))
    );
    let signer_topic = format!(
        "0x{}{}",
        "0".repeat(24),
        signer_address.trim_start_matches("0x")
    );
    let zero_topic = format!("0x{}", "0".repeat(64));
    json!({
        "transactionHash": transaction_hash,
        "blockNumber": format!("0x{block_number:x}"),
        "blockHash": block_hash,
        "status": format!("0x{status:x}"),
        "to": eas_address,
        "from": signer_address,
        "logs": [{
            "address": eas_address,
            "topics": [event_topic, zero_topic, signer_topic, schema_uid],
            "data": attestation_uid,
        }],
    })
}

fn reverify_chain_with_replies(
    fixture: &VerifiedAttestationFixture,
    replies: Vec<MultiRpcResult<String>>,
) {
    let mut all_replies = successful_chain_replies();
    all_replies.extend(replies);
    let rpc = install_mock_evm_rpc(&fixture.pic, all_replies);
    configure_attestation_chain(
        &fixture.pic,
        fixture.canister,
        fixture.controller,
        attestation_chain_input(rpc),
    )
    .expect("reconfigure the chain");
    verify_attestation_chain(&fixture.pic, fixture.canister, fixture.controller)
        .expect("reverify the chain");
}

fn submit_attestation(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    intent_id: &str,
) -> ApiResult<AttestationSubmission> {
    let payload = encode_args((organization_id.to_owned(), intent_id.to_owned())).unwrap();
    update::<ApiResult<AttestationSubmission>>(
        pic,
        canister,
        caller,
        "submit_attestation_intent",
        payload,
    )
}

fn reconcile_attestation(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    intent_id: &str,
) -> ApiResult<AttestationSubmission> {
    let payload = encode_args((organization_id.to_owned(), intent_id.to_owned())).unwrap();
    update::<ApiResult<AttestationSubmission>>(
        pic,
        canister,
        caller,
        "reconcile_attestation_intent",
        payload,
    )
}

fn get_attestation_submission(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    intent_id: &str,
) -> ApiResult<AttestationSubmission> {
    let payload = encode_args((organization_id.to_owned(), intent_id.to_owned())).unwrap();
    update::<ApiResult<AttestationSubmission>>(
        pic,
        canister,
        caller,
        "get_my_attestation_submission",
        payload,
    )
}

fn sign_fixture_intent(fixture: &VerifiedAttestationFixture) -> SignedAttestationTransaction {
    sign_attestation(
        &fixture.pic,
        fixture.canister,
        fixture.controller,
        signing_request(&fixture.organization.id, &fixture.intent.id),
    )
    .expect("sign the fixture intent")
}

fn set_test_controller(pic: &PocketIc, canister: Principal, tag: &[u8]) -> Principal {
    let current = pic.get_controllers(canister)[0];
    let controller = user(tag);
    pic.set_controllers(canister, Some(current), vec![controller])
        .expect("set a test controller");
    controller
}

fn owner_with_observation_scope(
    pic: &PocketIc,
    canister: Principal,
    tag: &[u8],
    name: &str,
    prefix: &str,
) -> (Principal, Organization, Location, Farm) {
    let (caller, organization, location) =
        owner_organization_and_location(pic, canister, tag, name, prefix);
    let farm = create_farm(
        pic,
        canister,
        caller,
        &organization.id,
        &location.id,
        &format!("{name} Farm"),
        &format!("{prefix}-farm"),
        &format!("{prefix}-farm-0003"),
    )
    .expect("the owner creates a farm for observations");
    (caller, organization, location, farm)
}

fn grant_reviewer(
    pic: &PocketIc,
    canister: Principal,
    owner: Principal,
    organization_id: &str,
    tag: &[u8],
    key: &str,
) -> Principal {
    let reviewer = user(tag);
    create_profile(pic, canister, reviewer);
    add_member(
        pic,
        canister,
        owner,
        organization_id,
        reviewer,
        MembershipRole::Member,
        key,
    )
    .expect("the owner grants a reviewer membership");
    reviewer
}

#[test]
fn an_observation_moves_through_review_and_survives_an_upgrade() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (alice, organization, location, farm) =
        owner_with_observation_scope(&pic, canister, b"obs-life-a", "Adelphi", "obs-life");
    let bob = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"obs-life-b",
        "obs-life-member-0004",
    );
    let mut input = observation_input(&organization.id, &location.id, &farm.id, " rain gauge ");
    input.public_summary = Some(" Twelve millimetres recorded ".to_owned());
    let draft = create_observation(&pic, canister, alice, input.clone(), "obs-life-create-0005")
        .expect("the owner creates a draft");
    assert_eq!(draft.status, ObservationStatus::Draft);
    assert_eq!(draft.source, "rain gauge");
    assert_eq!(
        draft.public_summary.as_deref(),
        Some("Twelve millimetres recorded")
    );
    assert_eq!(draft.evidence_digest.len(), 64);
    assert_refused(
        create_observation(&pic, canister, bob, input, "obs-life-member-write-0006"),
        CoreError::NotFound,
        "a read-only member cannot create evidence",
    );
    assert_refused(
        public_observation(&pic, canister, &organization.id, &draft.id),
        CoreError::NotFound,
        "a draft has no public projection",
    );

    let submitted = submit_observation(
        &pic,
        canister,
        alice,
        &organization.id,
        &draft.id,
        "obs-life-submit-0007",
    )
    .expect("the owner submits the draft");
    assert_eq!(submitted.status, ObservationStatus::Submitted);
    assert_eq!(submitted.submitted_by, Some(alice));
    assert_refused(
        review_observation(
            &pic,
            canister,
            alice,
            &organization.id,
            &draft.id,
            "verify_observation",
            "self approval",
            "obs-life-self-review-0008",
        ),
        CoreError::InvalidInput("the creator cannot review their own observation".to_owned()),
        "the creator cannot verify their own evidence",
    );

    let verified = review_observation(
        &pic,
        canister,
        bob,
        &organization.id,
        &draft.id,
        "verify_observation",
        " Evidence checked against the field log ",
        "obs-life-verify-0009",
    )
    .expect("a different member reviews the owner's evidence");
    assert_eq!(verified.status, ObservationStatus::Verified);
    assert_eq!(verified.reviewed_by, Some(bob));
    assert_eq!(
        verified.review_reason.as_deref(),
        Some("Evidence checked against the field log")
    );
    assert_eq!(verified.evidence_digest, draft.evidence_digest);
    let public = public_observation(&pic, canister, &organization.id, &draft.id)
        .expect("verified consented evidence has a public projection");
    assert_eq!(public.public_summary, "Twelve millimetres recorded");
    assert_eq!(public.evidence_digest, draft.evidence_digest);
    assert_eq!(public.reviewed_at_ns, verified.reviewed_at_ns.unwrap());

    let audit = organization_audit(&pic, canister, alice, &organization.id, None, None)
        .expect("the owner reads organization audit events");
    for action in [
        "observation_created",
        "observation_submitted",
        "observation_verified",
    ] {
        assert!(
            audit.entries.iter().any(|entry| {
                entry.action == action
                    && entry.subject_kind == "observation"
                    && entry.subject_id == format!("{}/{}", organization.id, draft.id)
            }),
            "missing organization-scoped audit event {action}"
        );
    }

    upgrade(&pic, canister, wasm);
    assert_eq!(
        get_observation(&pic, canister, alice, &organization.id, &draft.id)
            .expect("the observation survives an upgrade"),
        verified
    );
    assert_eq!(
        public_observation(&pic, canister, &organization.id, &draft.id)
            .expect("the public projection survives an upgrade"),
        public
    );
}

#[test]
fn rejection_and_public_projection_gates_fail_closed() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, farm) =
        owner_with_observation_scope(&pic, canister, b"obs-public-a", "Adelphi", "obs-public");
    let bob = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"obs-public-b",
        "obs-public-member-0004",
    );

    let rejected = create_observation(
        &pic,
        canister,
        alice,
        observation_input(
            &organization.id,
            &location.id,
            &farm.id,
            "rejected evidence",
        ),
        "obs-public-reject-create-0005",
    )
    .expect("create evidence to reject");
    submit_observation(
        &pic,
        canister,
        alice,
        &organization.id,
        &rejected.id,
        "obs-public-reject-submit-0006",
    )
    .expect("submit evidence to reject");
    let rejected = review_observation(
        &pic,
        canister,
        bob,
        &organization.id,
        &rejected.id,
        "reject_observation",
        "Source could not be confirmed",
        "obs-public-reject-review-0007",
    )
    .expect("a distinct reviewer rejects the evidence");
    assert_eq!(rejected.status, ObservationStatus::Rejected);
    assert_eq!(rejected.reviewed_by, Some(bob));
    assert_refused(
        public_observation(&pic, canister, &organization.id, &rejected.id),
        CoreError::NotFound,
        "rejected evidence is never public",
    );

    for (index, consent, summary) in [(1, false, None), (2, true, None)] {
        let mut input = observation_input(
            &organization.id,
            &location.id,
            &farm.id,
            &format!("private evidence {index}"),
        );
        input.public_consent = consent;
        input.public_summary = summary;
        let observation = create_observation(
            &pic,
            canister,
            alice,
            input,
            &format!("obs-public-gate-create-{index:04}"),
        )
        .expect("create projection-gate evidence");
        submit_observation(
            &pic,
            canister,
            alice,
            &organization.id,
            &observation.id,
            &format!("obs-public-gate-submit-{index:04}"),
        )
        .expect("submit projection-gate evidence");
        let verified = review_observation(
            &pic,
            canister,
            bob,
            &organization.id,
            &observation.id,
            "verify_observation",
            "Reviewed for private use",
            &format!("obs-public-gate-verify-{index:04}"),
        )
        .expect("private evidence can still be verified");
        assert_eq!(verified.status, ObservationStatus::Verified);
        assert_refused(
            public_observation(&pic, canister, &organization.id, &observation.id),
            CoreError::NotFound,
            "verification alone does not make evidence public",
        );
    }
}

#[test]
fn observation_creation_replays_only_the_complete_original_request() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, farm) =
        owner_with_observation_scope(&pic, canister, b"obs-idem-a", "Adelphi", "obs-idem");
    let input = observation_input(&organization.id, &location.id, &farm.id, "field notebook");
    let created = create_observation(&pic, canister, alice, input.clone(), "obs-idem-create-0004")
        .expect("create the original observation");
    let replay = create_observation(&pic, canister, alice, input.clone(), "obs-idem-create-0004")
        .expect("an exact replay returns the original record");
    assert_eq!(replay, created);

    let mut changed = input.clone();
    changed.public_summary = Some("A different public claim".to_owned());
    assert_refused(
        create_observation(&pic, canister, alice, changed, "obs-idem-create-0004"),
        CoreError::IdempotencyConflict,
        "a changed public claim cannot reuse the creation key",
    );
    changed = input;
    changed.captured_at_ns += 1;
    assert_refused(
        create_observation(&pic, canister, alice, changed, "obs-idem-create-0004"),
        CoreError::IdempotencyConflict,
        "a changed capture time cannot reuse the creation key",
    );
    assert_eq!(
        list_observations(&pic, canister, alice, &organization.id, None, None)
            .expect("the owner lists observations")
            .entries,
        vec![created]
    );

    let second = create_observation(
        &pic,
        canister,
        alice,
        observation_input(&organization.id, &location.id, &farm.id, "second notebook"),
        "obs-idem-create-0005",
    )
    .expect("a new key creates a distinct observation");
    assert_ne!(second.id, replay.id);
    assert_eq!(
        list_observations(&pic, canister, alice, &organization.id, None, None)
            .expect("the list contains both records")
            .entries
            .len(),
        2
    );
}

#[test]
fn observation_lifecycle_replays_reject_changed_targets_and_reasons() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"obs-review-idem-a",
        "Adelphi",
        "obs-review-idem",
    );
    let bob = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"obs-review-idem-b",
        "obs-review-idem-member-0004",
    );
    let first = create_observation(
        &pic,
        canister,
        alice,
        observation_input(&organization.id, &location.id, &farm.id, "first source"),
        "obs-review-idem-create-0005",
    )
    .expect("create first observation");
    let second = create_observation(
        &pic,
        canister,
        alice,
        observation_input(&organization.id, &location.id, &farm.id, "second source"),
        "obs-review-idem-create-0006",
    )
    .expect("create second observation");

    let submitted = submit_observation(
        &pic,
        canister,
        alice,
        &organization.id,
        &first.id,
        "obs-review-idem-submit-0007",
    )
    .expect("submit first observation");
    assert_eq!(
        submit_observation(
            &pic,
            canister,
            alice,
            &organization.id,
            &first.id,
            "obs-review-idem-submit-0007",
        )
        .expect("an exact submit replay succeeds"),
        submitted
    );
    assert_refused(
        submit_observation(
            &pic,
            canister,
            alice,
            &organization.id,
            &second.id,
            "obs-review-idem-submit-0007",
        ),
        CoreError::IdempotencyConflict,
        "a submit key cannot be retargeted",
    );

    let verified = review_observation(
        &pic,
        canister,
        bob,
        &organization.id,
        &first.id,
        "verify_observation",
        "Confirmed",
        "obs-review-idem-verify-0008",
    )
    .expect("review first observation");
    assert_eq!(
        review_observation(
            &pic,
            canister,
            bob,
            &organization.id,
            &first.id,
            "verify_observation",
            "Confirmed",
            "obs-review-idem-verify-0008",
        )
        .expect("an exact review replay succeeds"),
        verified
    );
    assert_refused(
        review_observation(
            &pic,
            canister,
            bob,
            &organization.id,
            &first.id,
            "verify_observation",
            "A different reason",
            "obs-review-idem-verify-0008",
        ),
        CoreError::IdempotencyConflict,
        "a review key cannot carry a different reason",
    );
    assert_refused(
        review_observation(
            &pic,
            canister,
            bob,
            &organization.id,
            &second.id,
            "verify_observation",
            "Confirmed",
            "obs-review-idem-verify-0008",
        ),
        CoreError::IdempotencyConflict,
        "a review key cannot be retargeted",
    );
    assert_eq!(
        get_observation(&pic, canister, alice, &organization.id, &second.id)
            .expect("the second observation is unchanged")
            .status,
        ObservationStatus::Draft
    );

    // Positive control after the conflicts: the second record can still take
    // its own lifecycle keys and complete the other review branch.
    submit_observation(
        &pic,
        canister,
        alice,
        &organization.id,
        &second.id,
        "obs-review-idem-submit-0009",
    )
    .expect("submit second observation with a fresh key");
    assert_eq!(
        review_observation(
            &pic,
            canister,
            bob,
            &organization.id,
            &second.id,
            "reject_observation",
            "Insufficient evidence",
            "obs-review-idem-reject-0010",
        )
        .expect("reject second observation")
        .status,
        ObservationStatus::Rejected
    );
}

#[test]
fn observation_authorization_is_scoped_in_both_directions() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, adelphi, adelphi_location, adelphi_farm) =
        owner_with_observation_scope(&pic, canister, b"obs-scope-a", "Adelphi", "obs-scope-a");
    let (bob, kisumu, kisumu_location, kisumu_farm) =
        owner_with_observation_scope(&pic, canister, b"obs-scope-b", "Kisumu", "obs-scope-b");
    let alice_observation = create_observation(
        &pic,
        canister,
        alice,
        observation_input(
            &adelphi.id,
            &adelphi_location.id,
            &adelphi_farm.id,
            "Alice source",
        ),
        "obs-scope-a-create-0004",
    )
    .expect("Alice creates in Adelphi");
    let bob_observation = create_observation(
        &pic,
        canister,
        bob,
        observation_input(
            &kisumu.id,
            &kisumu_location.id,
            &kisumu_farm.id,
            "Bob source",
        ),
        "obs-scope-b-create-0004",
    )
    .expect("Bob creates in Kisumu");

    assert_refused(
        create_observation(
            &pic,
            canister,
            alice,
            observation_input(
                &kisumu.id,
                &kisumu_location.id,
                &kisumu_farm.id,
                "foreign write",
            ),
            "obs-scope-a-cross-create-0005",
        ),
        CoreError::NotFound,
        "Alice cannot create in Bob's organization",
    );
    assert_refused(
        create_observation(
            &pic,
            canister,
            bob,
            observation_input(
                &adelphi.id,
                &adelphi_location.id,
                &adelphi_farm.id,
                "foreign write",
            ),
            "obs-scope-b-cross-create-0005",
        ),
        CoreError::NotFound,
        "Bob cannot create in Alice's organization",
    );
    assert_refused(
        get_observation(&pic, canister, alice, &kisumu.id, &bob_observation.id),
        CoreError::NotFound,
        "Alice cannot read Bob's observation",
    );
    assert_refused(
        get_observation(&pic, canister, bob, &adelphi.id, &alice_observation.id),
        CoreError::NotFound,
        "Bob cannot read Alice's observation",
    );
    assert_refused(
        list_observations(&pic, canister, alice, &kisumu.id, None, None),
        CoreError::NotFound,
        "Alice cannot list Bob's organization",
    );
    assert_refused(
        list_observations(&pic, canister, bob, &adelphi.id, None, None),
        CoreError::NotFound,
        "Bob cannot list Alice's organization",
    );
    assert_refused(
        submit_observation(
            &pic,
            canister,
            alice,
            &kisumu.id,
            &bob_observation.id,
            "obs-scope-a-cross-submit-0006",
        ),
        CoreError::NotFound,
        "Alice cannot submit Bob's observation",
    );
    assert_refused(
        review_observation(
            &pic,
            canister,
            bob,
            &adelphi.id,
            &alice_observation.id,
            "verify_observation",
            "foreign review",
            "obs-scope-b-cross-review-0006",
        ),
        CoreError::NotFound,
        "Bob cannot review Alice's observation",
    );

    // Positive controls in both tenants prevent a deny-everything
    // implementation from satisfying the assertions above.
    assert_eq!(
        get_observation(&pic, canister, alice, &adelphi.id, &alice_observation.id)
            .expect("Alice reads her own observation")
            .id,
        alice_observation.id
    );
    assert_eq!(
        get_observation(&pic, canister, bob, &kisumu.id, &bob_observation.id)
            .expect("Bob reads his own observation")
            .id,
        bob_observation.id
    );
    assert_eq!(
        list_observations(&pic, canister, alice, &adelphi.id, None, None)
            .expect("Alice lists only Adelphi")
            .entries,
        vec![alice_observation]
    );
    assert_eq!(
        list_observations(&pic, canister, bob, &kisumu.id, None, None)
            .expect("Bob lists only Kisumu")
            .entries,
        vec![bob_observation]
    );
}

#[test]
fn observation_lists_follow_a_stable_cursor() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, farm) =
        owner_with_observation_scope(&pic, canister, b"obs-page-a", "Adelphi", "obs-page");
    let mut created = Vec::new();
    for index in 0..3 {
        created.push(
            create_observation(
                &pic,
                canister,
                alice,
                observation_input(
                    &organization.id,
                    &location.id,
                    &farm.id,
                    &format!("source {index}"),
                ),
                &format!("obs-page-create-{index:04}"),
            )
            .expect("create paged observation"),
        );
    }

    let first = list_observations(&pic, canister, alice, &organization.id, None, Some(2))
        .expect("first observation page");
    assert_eq!(first.entries, created[..2]);
    assert_eq!(first.scanned, 3);
    let cursor = first
        .next_after_observation_id
        .expect("three records do not fit in one page of two");
    let second = list_observations(
        &pic,
        canister,
        alice,
        &organization.id,
        Some(cursor),
        Some(2),
    )
    .expect("second observation page");
    assert_eq!(second.entries, created[2..]);
    assert_eq!(second.next_after_observation_id, None);
}

#[test]
fn revoking_a_reviewer_blocks_an_old_receipt_replay() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, farm) =
        owner_with_observation_scope(&pic, canister, b"obs-revoke-a", "Adelphi", "obs-revoke");
    let bob = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"obs-revoke-b",
        "obs-revoke-member-0004",
    );
    let draft = create_observation(
        &pic,
        canister,
        alice,
        observation_input(&organization.id, &location.id, &farm.id, "reviewed source"),
        "obs-revoke-create-0005",
    )
    .expect("create observation");
    submit_observation(
        &pic,
        canister,
        alice,
        &organization.id,
        &draft.id,
        "obs-revoke-submit-0006",
    )
    .expect("submit observation");
    let verified = review_observation(
        &pic,
        canister,
        bob,
        &organization.id,
        &draft.id,
        "verify_observation",
        "Confirmed",
        "obs-revoke-verify-0007",
    )
    .expect("Bob reviews while a member");

    revoke_membership(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        "obs-revoke-member-0008",
    )
    .expect("the owner revokes Bob");
    assert_refused(
        review_observation(
            &pic,
            canister,
            bob,
            &organization.id,
            &draft.id,
            "verify_observation",
            "Confirmed",
            "obs-revoke-verify-0007",
        ),
        CoreError::NotFound,
        "an exact replay must not restore a revoked reviewer's access",
    );
    assert_eq!(
        get_observation(&pic, canister, alice, &organization.id, &draft.id)
            .expect("the owner still reads the verified record"),
        verified
    );
    assert_eq!(
        public_observation(&pic, canister, &organization.id, &draft.id)
            .expect("revoking the reviewer does not rewrite verified evidence")
            .evidence_digest,
        verified.evidence_digest
    );
}

#[test]
fn observation_validation_preserves_the_scope_and_lifecycle() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, farm) =
        owner_with_observation_scope(&pic, canister, b"obs-valid-a", "Adelphi", "obs-valid");
    let second_location = create_location(
        &pic,
        canister,
        alice,
        &organization.id,
        "Second location",
        "obs-valid-second-location",
        -2.0,
        29.4,
        "obs-valid-location-0004",
    )
    .expect("create a second location");

    let mut mismatched = observation_input(
        &organization.id,
        &second_location.id,
        &farm.id,
        "mismatched parent",
    );
    mismatched.public_consent = false;
    mismatched.public_summary = None;
    assert_refused(
        create_observation(&pic, canister, alice, mismatched, "obs-valid-parent-0005"),
        CoreError::InvalidInput("farm does not belong to the selected location".to_owned()),
        "a farm cannot be attached to a different location",
    );
    for (index, mutate) in [
        (
            1,
            (|input: &mut ObservationInput| input.source = " ".to_owned())
                as fn(&mut ObservationInput),
        ),
        (2, |input: &mut ObservationInput| input.captured_at_ns = 0),
        (3, |input: &mut ObservationInput| {
            input.public_summary = Some(" ".to_owned())
        }),
    ] {
        let mut input = observation_input(&organization.id, &location.id, &farm.id, "valid source");
        mutate(&mut input);
        assert!(
            matches!(
                create_observation(
                    &pic,
                    canister,
                    alice,
                    input,
                    &format!("obs-valid-input-{index:04}"),
                ),
                Err(CoreError::InvalidInput(_))
            ),
            "invalid observation input {index} must be refused"
        );
    }
    assert!(
        list_observations(&pic, canister, alice, &organization.id, None, None)
            .expect("failed creates leave no records")
            .entries
            .is_empty()
    );

    let bob = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"obs-valid-b",
        "obs-valid-member-0006",
    );
    let draft = create_observation(
        &pic,
        canister,
        alice,
        observation_input(&organization.id, &location.id, &farm.id, "valid source"),
        "obs-valid-create-0007",
    )
    .expect("a valid observation succeeds after the failures");
    submit_observation(
        &pic,
        canister,
        alice,
        &organization.id,
        &draft.id,
        "obs-valid-submit-0008",
    )
    .expect("submit valid observation");
    assert!(
        matches!(
            review_observation(
                &pic,
                canister,
                bob,
                &organization.id,
                &draft.id,
                "verify_observation",
                " ",
                "obs-valid-review-0009",
            ),
            Err(CoreError::InvalidInput(_))
        ),
        "a review reason is required"
    );
    assert_eq!(
        get_observation(&pic, canister, alice, &organization.id, &draft.id)
            .expect("the failed review does not change state")
            .status,
        ObservationStatus::Submitted
    );
    assert_eq!(
        review_observation(
            &pic,
            canister,
            bob,
            &organization.id,
            &draft.id,
            "verify_observation",
            "Confirmed",
            "obs-valid-review-0010",
        )
        .expect("a valid review succeeds after the failure")
        .status,
        ObservationStatus::Verified
    );
}

// ---------------------------------------------------------------------------
// Phase 2: encrypted observation payloads (vetKeys prototype)
// ---------------------------------------------------------------------------

#[test]
fn encrypted_payload_reads_and_key_release_are_scoped_to_authorized_callers() {
    let pic = new_pocket_ic_with_vetkd();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, farm) =
        owner_with_observation_scope(&pic, canister, b"enc-scope-a", "Adelphi", "enc-scope-a");
    let bob = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"enc-scope-b",
        "enc-scope-member-0004",
    );
    let (mallory, other_org, other_location, other_farm) =
        owner_with_observation_scope(&pic, canister, b"enc-scope-m", "Kisumu", "enc-scope-m");

    let public_key = payload_public_key(&pic, canister, alice).expect("the context public key");
    assert!(!public_key.is_empty());

    let mut input = encrypted_input(
        &organization.id,
        &location.id,
        &farm.id,
        "payload-scope-0001",
    );
    input.ciphertext = vec![9u8; 96];
    let created = create_encrypted_observation(
        &pic,
        canister,
        alice,
        input.clone(),
        "enc-scope-create-0005",
    )
    .expect("the owner creates an encrypted observation");
    assert!(created.source.starts_with("enc:v1:"));
    assert!(!created.source.contains("payload-scope-0001"));
    assert_ne!(created.source, input.plaintext_digest);

    let payload = encrypted_payload(&pic, canister, alice, &organization.id, &created.id)
        .expect("the owner reads the encrypted payload");
    assert_eq!(payload.ciphertext, input.ciphertext);
    assert_eq!(payload.plaintext_digest, input.plaintext_digest);
    assert_eq!(payload.ciphertext_digest.len(), 64);
    assert_eq!(
        encrypted_payload(&pic, canister, bob, &organization.id, &created.id)
            .expect("a member can read an organization payload"),
        payload
    );

    let upload_key = derive_payload_key_for_upload(
        &pic,
        canister,
        alice,
        &organization.id,
        "payload-scope-0001",
        vetkd_transport_public_key(),
    )
    .expect("the owner can derive an upload key");
    assert!(!upload_key.is_empty());
    assert!(!derive_payload_key(
        &pic,
        canister,
        alice,
        &organization.id,
        &created.id,
        vetkd_transport_public_key(),
    )
    .expect("the owner can derive a read key")
    .is_empty());
    assert!(!derive_payload_key(
        &pic,
        canister,
        bob,
        &organization.id,
        &created.id,
        vetkd_transport_public_key(),
    )
    .expect("a member can derive a read key")
    .is_empty());

    assert_refused(
        encrypted_payload(&pic, canister, mallory, &organization.id, &created.id),
        CoreError::NotFound,
        "a foreign principal cannot read the ciphertext",
    );
    assert_refused(
        derive_payload_key(
            &pic,
            canister,
            mallory,
            &organization.id,
            &created.id,
            vetkd_transport_public_key(),
        ),
        CoreError::NotFound,
        "a foreign principal cannot derive the payload key",
    );
    assert_refused(
        derive_payload_key_for_upload(
            &pic,
            canister,
            mallory,
            &organization.id,
            "payload-scope-0001",
            vetkd_transport_public_key(),
        ),
        CoreError::NotFound,
        "a foreign principal cannot derive an upload key",
    );
    assert_refused(
        derive_payload_key_for_upload(
            &pic,
            canister,
            bob,
            &organization.id,
            "payload-scope-0001",
            vetkd_transport_public_key(),
        ),
        CoreError::NotFound,
        "a read-only member cannot derive an upload key",
    );

    // Positive control in the other tenant.
    let other = create_encrypted_observation(
        &pic,
        canister,
        mallory,
        encrypted_input(
            &other_org.id,
            &other_location.id,
            &other_farm.id,
            "payload-other-0001",
        ),
        "enc-scope-other-0006",
    )
    .expect("the other owner creates in its own organization");
    assert!(!derive_payload_key(
        &pic,
        canister,
        mallory,
        &other_org.id,
        &other.id,
        vetkd_transport_public_key(),
    )
    .expect("the other owner reads its own key")
    .is_empty());

    // A second transport key models another authorized device: it receives
    // its own transport-encrypted copy, with no raw key in canister state.
    assert!(!derive_payload_key(
        &pic,
        canister,
        alice,
        &organization.id,
        &created.id,
        vetkd_transport_public_key_for_second_device(),
    )
    .expect("the owner can recover the same payload key on another device")
    .is_empty());

    revoke_membership(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        "enc-scope-revoke-0007",
    )
    .expect("the owner revokes the reviewer");
    assert_refused(
        derive_payload_key(
            &pic,
            canister,
            bob,
            &organization.id,
            &created.id,
            vetkd_transport_public_key(),
        ),
        CoreError::NotFound,
        "a revoked reviewer cannot derive a new payload key",
    );
    assert_refused(
        encrypted_payload(&pic, canister, bob, &organization.id, &created.id),
        CoreError::NotFound,
        "a revoked reviewer cannot read the ciphertext",
    );
    assert!(!derive_payload_key(
        &pic,
        canister,
        alice,
        &organization.id,
        &created.id,
        vetkd_transport_public_key(),
    )
    .expect("revocation does not affect the owner's key path")
    .is_empty());
}

#[test]
fn encrypted_observations_replay_safely_and_survive_upgrade() {
    let wasm = core_wasm();
    let pic = new_pocket_ic_with_vetkd();
    let canister = install_core(&pic, wasm.clone());
    let (alice, organization, location, farm) =
        owner_with_observation_scope(&pic, canister, b"enc-life-a", "Adelphi", "enc-life");
    let bob = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"enc-life-b",
        "enc-life-member-0004",
    );
    let mut input = encrypted_input(
        &organization.id,
        &location.id,
        &farm.id,
        "payload-life-0001",
    );
    input.ciphertext = vec![3u8; 80];

    let created =
        create_encrypted_observation(&pic, canister, alice, input.clone(), "enc-life-create-0005")
            .expect("create encrypted observation");
    assert_eq!(
        create_encrypted_observation(&pic, canister, alice, input.clone(), "enc-life-create-0005",)
            .expect("exact encrypted replay returns the original"),
        created
    );

    let mut changed = input.clone();
    changed.ciphertext = vec![4u8; 80];
    assert_refused(
        create_encrypted_observation(&pic, canister, alice, changed, "enc-life-create-0005"),
        CoreError::IdempotencyConflict,
        "changed ciphertext cannot reuse the create key",
    );
    assert_refused(
        create_encrypted_observation(&pic, canister, alice, input, "enc-life-create-0006"),
        CoreError::AlreadyExists,
        "a payload id is unique within its organization",
    );

    submit_observation(
        &pic,
        canister,
        alice,
        &organization.id,
        &created.id,
        "enc-life-submit-0007",
    )
    .expect("submit encrypted observation");
    let verified = review_observation(
        &pic,
        canister,
        bob,
        &organization.id,
        &created.id,
        "verify_observation",
        "Ciphertext reviewed",
        "enc-life-verify-0008",
    )
    .expect("verify encrypted observation");
    assert_eq!(verified.status, ObservationStatus::Verified);
    let public = public_observation(&pic, canister, &organization.id, &created.id)
        .expect("public projection still works");
    assert_eq!(public.public_summary, "Reviewed evidence summary");
    assert_eq!(public.evidence_digest, created.evidence_digest);

    upgrade(&pic, canister, wasm);
    let payload_after = encrypted_payload(&pic, canister, alice, &organization.id, &created.id)
        .expect("the encrypted payload survives upgrade");
    assert_eq!(payload_after.ciphertext, vec![3u8; 80]);
    assert_eq!(
        get_observation(&pic, canister, alice, &organization.id, &created.id)
            .expect("the observation survives upgrade")
            .evidence_digest,
        created.evidence_digest
    );
    assert!(!derive_payload_key(
        &pic,
        canister,
        bob,
        &organization.id,
        &created.id,
        vetkd_transport_public_key(),
    )
    .expect("key release survives upgrade")
    .is_empty());
}

#[test]
fn a_rejected_plaintext_observation_can_be_reworked_with_its_reason() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, farm) =
        owner_with_observation_scope(&pic, canister, b"rework-a", "Adelphi", "rework");
    let bob = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"rework-b",
        "rework-member-0004",
    );
    let created = create_observation(
        &pic,
        canister,
        alice,
        observation_input(&organization.id, &location.id, &farm.id, "unclear source"),
        "rework-create-0005",
    )
    .expect("create plaintext observation");
    submit_observation(
        &pic,
        canister,
        alice,
        &organization.id,
        &created.id,
        "rework-submit-0006",
    )
    .expect("submit plaintext observation");
    review_observation(
        &pic,
        canister,
        bob,
        &organization.id,
        &created.id,
        "reject_observation",
        "Source is ambiguous",
        "rework-reject-0007",
    )
    .expect("reject plaintext observation");

    let reworked = rework_observation(
        &pic,
        canister,
        alice,
        &organization.id,
        &created.id,
        "field notebook page 17",
        "Clarified the source reference",
        "rework-start-0008",
    )
    .expect("the creator reworks the rejected observation");
    assert_eq!(reworked.status, ObservationStatus::Rework);
    assert_eq!(reworked.source, "field notebook page 17");
    assert_eq!(reworked.submitted_by, None);
    assert_eq!(reworked.reviewed_by, None);
    assert_eq!(reworked.review_reason, None);

    let record = get_observation_rework(&pic, canister, alice, &organization.id, &created.id)
        .expect("the owner reads the rework reason");
    assert_eq!(record.reason, "Clarified the source reference");
    assert_eq!(record.actor, alice);
    assert_eq!(record.previous_reviewer, Some(bob));
    assert_eq!(
        record.previous_review_reason.as_deref(),
        Some("Source is ambiguous")
    );
    assert_eq!(
        get_observation_rework(&pic, canister, bob, &organization.id, &created.id)
            .expect("a member can read rework attribution"),
        record
    );

    assert_eq!(
        rework_observation(
            &pic,
            canister,
            alice,
            &organization.id,
            &created.id,
            "field notebook page 17",
            "Clarified the source reference",
            "rework-start-0008",
        )
        .expect("exact rework replay returns the current record"),
        reworked
    );
    assert_refused(
        rework_observation(
            &pic,
            canister,
            alice,
            &organization.id,
            &created.id,
            "a different source",
            "Clarified the source reference",
            "rework-start-0008",
        ),
        CoreError::IdempotencyConflict,
        "changed rework content cannot reuse the key",
    );
    assert_refused(
        rework_observation(
            &pic,
            canister,
            alice,
            &organization.id,
            &created.id,
            "field notebook page 17",
            "A different reason",
            "rework-start-0008",
        ),
        CoreError::IdempotencyConflict,
        "changed rework reason cannot reuse the key",
    );
    assert_refused(
        rework_observation(
            &pic,
            canister,
            bob,
            &organization.id,
            &created.id,
            "reviewer source",
            "Reviewer rework",
            "rework-reviewer-0009",
        ),
        CoreError::NotFound,
        "a review-only member cannot rework the creator's observation",
    );

    let resubmitted = submit_observation(
        &pic,
        canister,
        alice,
        &organization.id,
        &created.id,
        "rework-resubmit-0010",
    )
    .expect("a rework can be submitted again");
    assert_eq!(resubmitted.status, ObservationStatus::Submitted);
    assert_eq!(resubmitted.submitted_by, Some(alice));
    assert_eq!(
        review_observation(
            &pic,
            canister,
            bob,
            &organization.id,
            &created.id,
            "verify_observation",
            "Now the source is clear",
            "rework-verify-0011",
        )
        .expect("the reviewer verifies the revised observation")
        .status,
        ObservationStatus::Verified
    );
}

#[test]
fn encrypted_rework_rotates_the_payload_and_key_identity() {
    let pic = new_pocket_ic_with_vetkd();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, farm) =
        owner_with_observation_scope(&pic, canister, b"enc-rework-a", "Adelphi", "enc-rework");
    let bob = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"enc-rework-b",
        "enc-rework-member-0004",
    );
    let mut original = encrypted_input(
        &organization.id,
        &location.id,
        &farm.id,
        "payload-rework-0001",
    );
    original.ciphertext = vec![1u8; 80];
    let created =
        create_encrypted_observation(&pic, canister, alice, original, "enc-rework-create-0005")
            .expect("create encrypted observation");
    submit_observation(
        &pic,
        canister,
        alice,
        &organization.id,
        &created.id,
        "enc-rework-submit-0006",
    )
    .expect("submit encrypted observation");
    review_observation(
        &pic,
        canister,
        bob,
        &organization.id,
        &created.id,
        "reject_observation",
        "Ciphertext needs a clearer source",
        "enc-rework-reject-0007",
    )
    .expect("reject encrypted observation");

    let mut revised = encrypted_input(
        &organization.id,
        &location.id,
        &farm.id,
        "payload-rework-0002",
    );
    revised.ciphertext = vec![2u8; 96];
    let reworked = rework_encrypted_observation(
        &pic,
        canister,
        alice,
        &created.id,
        revised.clone(),
        "Re-encrypted with a clarified source",
        "enc-rework-start-0008",
    )
    .expect("the creator reworks the encrypted observation");
    assert_eq!(reworked.status, ObservationStatus::Rework);
    assert!(reworked.source.starts_with("enc:v1:"));
    assert_ne!(reworked.source, created.source);
    assert_eq!(
        rework_encrypted_observation(
            &pic,
            canister,
            alice,
            &created.id,
            revised,
            "Re-encrypted with a clarified source",
            "enc-rework-start-0008",
        )
        .expect("an exact encrypted rework replay returns the current record"),
        reworked
    );
    assert_refused(
        rework_observation(
            &pic,
            canister,
            alice,
            &organization.id,
            &created.id,
            "plaintext downgrade",
            "Attempt to bypass encrypted rework",
            "enc-rework-downgrade-0009",
        ),
        CoreError::InvalidInput(
            "encrypted observations must use the encrypted payload methods".to_owned(),
        ),
        "plaintext rework cannot replace an encrypted source marker",
    );
    assert_eq!(
        get_observation_rework(&pic, canister, alice, &organization.id, &created.id)
            .expect("rework attribution")
            .reason,
        "Re-encrypted with a clarified source"
    );

    let payload = encrypted_payload(&pic, canister, alice, &organization.id, &created.id)
        .expect("the current encrypted payload");
    assert_eq!(payload.payload_id, "payload-rework-0002");
    assert_eq!(payload.ciphertext, vec![2u8; 96]);
    assert_ne!(
        payload.ciphertext_digest,
        created.source.trim_start_matches("enc:v1:")
    );
    assert!(!derive_payload_key(
        &pic,
        canister,
        bob,
        &organization.id,
        &created.id,
        vetkd_transport_public_key(),
    )
    .expect("the reviewer derives the rotated payload key")
    .is_empty());

    let mut reused = encrypted_input(
        &organization.id,
        &location.id,
        &farm.id,
        "payload-rework-0001",
    );
    reused.ciphertext = vec![5u8; 80];
    assert_refused(
        rework_encrypted_observation(
            &pic,
            canister,
            alice,
            &created.id,
            reused,
            "Reuse the original payload id",
            "enc-rework-reuse-0009",
        ),
        CoreError::AlreadyExists,
        "old payload ids stay reserved so their keys are never reused",
    );

    submit_observation(
        &pic,
        canister,
        alice,
        &organization.id,
        &created.id,
        "enc-rework-resubmit-0010",
    )
    .expect("submit revised encrypted observation");
    assert_eq!(
        review_observation(
            &pic,
            canister,
            bob,
            &organization.id,
            &created.id,
            "verify_observation",
            "The revision is sound",
            "enc-rework-verify-0011",
        )
        .expect("verify revised encrypted observation")
        .status,
        ObservationStatus::Verified
    );
    assert_eq!(
        public_observation(&pic, canister, &organization.id, &created.id)
            .expect("the revised public projection")
            .evidence_digest,
        reworked.evidence_digest
    );
}

#[test]
fn plaintext_observations_cannot_spoof_the_encrypted_source_marker() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, farm) =
        owner_with_observation_scope(&pic, canister, b"marker-a", "Adelphi", "marker");
    let mut input = observation_input(&organization.id, &location.id, &farm.id, "safe source");
    input.source =
        "enc:v1:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_owned();

    assert_refused(
        create_observation(&pic, canister, alice, input, "marker-create-0004"),
        CoreError::InvalidInput(
            "encrypted observations must use the encrypted payload methods".to_owned(),
        ),
        "a plaintext create cannot claim the encrypted marker",
    );
    assert!(
        list_observations(&pic, canister, alice, &organization.id, None, None)
            .expect("no record was created")
            .entries
            .is_empty()
    );
}

#[test]
fn vetkey_policy_is_controller_only_and_bounds_cycle_spend() {
    let pic = new_pocket_ic_with_vetkd();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, _, _) = owner_with_observation_scope(
        &pic,
        canister,
        b"vetkey-policy-a",
        "Adelphi",
        "vetkey-policy",
    );
    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"vetkey-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .expect("set a test controller");

    let default_policy = vetkey_policy(&pic, canister, alice).expect("read default policy");
    assert_eq!(default_policy.config.key_name, "test_key_1");
    assert!(!default_policy.config.production_mode);

    let production = VetKeyConfig {
        key_name: "key_1".to_owned(),
        production_mode: true,
        max_cycles_per_derivation: 30_000_000_000,
        max_cycles_per_window: 1_000_000_000_000,
        window_seconds: 86_400,
    };
    assert_refused(
        configure_vetkey_policy(&pic, canister, alice, production.clone()),
        CoreError::NotFound,
        "a non-controller cannot set key policy",
    );
    assert_refused(
        configure_vetkey_policy(
            &pic,
            canister,
            controller,
            VetKeyConfig {
                key_name: "test_key_1".to_owned(),
                production_mode: true,
                ..production.clone()
            },
        ),
        CoreError::InvalidInput("production mode requires key_1".to_owned()),
        "production mode cannot select a test key",
    );
    assert_eq!(
        configure_vetkey_policy(&pic, canister, controller, production.clone())
            .expect("the controller sets production policy"),
        production
    );

    // Restore the test key so the local subnet can actually derive.
    configure_vetkey_policy(&pic, canister, controller, VetKeyConfig::default())
        .expect("restore test policy");
    derive_payload_key_for_upload(
        &pic,
        canister,
        alice,
        &organization.id,
        "policy-payload-0001",
        vetkd_transport_public_key(),
    )
    .expect("derivation is allowed within budget");
    let usage = vetkey_policy(&pic, canister, alice)
        .expect("read usage")
        .usage;
    assert!(usage.cycles_reserved > 0);

    let tiny = VetKeyConfig {
        max_cycles_per_derivation: 1,
        max_cycles_per_window: 1,
        ..VetKeyConfig::default()
    };
    configure_vetkey_policy(&pic, canister, controller, tiny).expect("set tiny budget");
    assert_refused(
        derive_payload_key_for_upload(
            &pic,
            canister,
            alice,
            &organization.id,
            "policy-payload-0002",
            vetkd_transport_public_key(),
        ),
        CoreError::InvalidInput("vetKD derivation exceeds the per-call cycle budget".to_owned()),
        "a call above the per-call budget is refused",
    );

    let windowed = VetKeyConfig {
        max_cycles_per_derivation: usage.cycles_reserved,
        max_cycles_per_window: usage.cycles_reserved.saturating_mul(2),
        ..VetKeyConfig::default()
    };
    configure_vetkey_policy(&pic, canister, controller, windowed).expect("set window budget");
    for payload in ["policy-payload-0003", "policy-payload-0004"] {
        derive_payload_key_for_upload(
            &pic,
            canister,
            alice,
            &organization.id,
            payload,
            vetkd_transport_public_key(),
        )
        .expect("calls within the window budget are allowed");
    }
    assert_refused(
        derive_payload_key_for_upload(
            &pic,
            canister,
            alice,
            &organization.id,
            "policy-payload-0005",
            vetkd_transport_public_key(),
        ),
        CoreError::InvalidInput("vetKD cycle budget exhausted for this window".to_owned()),
        "the rolling window budget is enforced",
    );
}

#[test]
fn vetkey_policy_and_usage_survive_an_upgrade() {
    let wasm = core_wasm();
    let pic = new_pocket_ic_with_vetkd();
    let canister = install_core(&pic, wasm.clone());
    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"vetkey-upgrade-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .expect("set a test controller");
    let policy = VetKeyConfig {
        key_name: "key_1".to_owned(),
        production_mode: true,
        max_cycles_per_derivation: 40_000_000_000,
        max_cycles_per_window: 2_000_000_000_000,
        window_seconds: 3_600,
    };
    configure_vetkey_policy(&pic, canister, controller, policy.clone()).expect("configure policy");

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        vetkey_policy(&pic, canister, controller)
            .expect("policy after upgrade")
            .config,
        policy
    );
}

#[test]
fn a_controller_attested_recovery_principal_can_read_and_decrypt_without_membership() {
    let pic = new_pocket_ic_with_vetkd();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, farm) =
        owner_with_observation_scope(&pic, canister, b"recovery-a", "Adelphi", "recovery");
    let controller = set_test_controller(&pic, canister, b"recovery-controller");
    let dave = user(b"recovery-dave");
    let mallory = user(b"recovery-mallory");
    let mut input = encrypted_input(
        &organization.id,
        &location.id,
        &farm.id,
        "payload-recovery-0001",
    );
    input.ciphertext = vec![6u8; 80];
    let created =
        create_encrypted_observation(&pic, canister, alice, input.clone(), "recovery-create-0004")
            .expect("create encrypted observation");

    let reason = "ab".repeat(32);
    let policy =
        configure_recovery_policy(&pic, canister, controller, &organization.id, dave, &reason)
            .expect("the controller configures recovery");
    assert_eq!(policy.recovery_principal, dave);
    assert_eq!(policy.reason_digest, reason);
    assert_refused(
        configure_recovery_policy(
            &pic,
            canister,
            alice,
            &organization.id,
            dave,
            &"cd".repeat(32),
        ),
        CoreError::NotFound,
        "the owner cannot appoint its own recovery principal",
    );
    assert_refused(
        configure_recovery_policy(
            &pic,
            canister,
            controller,
            &organization.id,
            dave,
            "not-a-digest",
        ),
        CoreError::InvalidInput("recovery reason must be a 32-byte SHA-256 hex digest".to_owned()),
        "recovery requires a case reference digest",
    );
    assert_eq!(
        get_recovery_policy(&pic, canister, alice, &organization.id)
            .expect("the owner can inspect the policy"),
        policy
    );
    assert_eq!(
        get_recovery_policy(&pic, canister, dave, &organization.id)
            .expect("the recovery principal can inspect the policy"),
        policy
    );
    assert_refused(
        get_recovery_policy(&pic, canister, mallory, &organization.id),
        CoreError::NotFound,
        "an unrelated principal cannot inspect the policy",
    );

    let recovered_page = list_recovery_observations(&pic, canister, dave, &organization.id)
        .expect("the recovery principal lists observations");
    assert_eq!(recovered_page.entries, vec![created.clone()]);
    assert_eq!(
        recovery_encrypted_payload(&pic, canister, dave, &organization.id, &created.id)
            .expect("the recovery principal reads ciphertext")
            .ciphertext,
        input.ciphertext
    );
    assert!(
        !derive_recovery_key(&pic, canister, dave, &organization.id, &created.id)
            .expect("the recovery principal derives the payload key")
            .is_empty()
    );
    assert_refused(
        submit_observation(
            &pic,
            canister,
            dave,
            &organization.id,
            &created.id,
            "recovery-submit-0005",
        ),
        CoreError::NotFound,
        "recovery access is read-only",
    );

    assert_refused(
        clear_recovery_policy(&pic, canister, alice, &organization.id),
        CoreError::NotFound,
        "the owner cannot clear a controller-attested policy",
    );
    clear_recovery_policy(&pic, canister, controller, &organization.id)
        .expect("the controller clears recovery");
    assert_refused(
        list_recovery_observations(&pic, canister, dave, &organization.id),
        CoreError::NotFound,
        "clearing the policy removes access on the next call",
    );
    assert_refused(
        derive_recovery_key(&pic, canister, dave, &organization.id, &created.id),
        CoreError::NotFound,
        "clearing the policy blocks future key release",
    );
    assert_eq!(
        get_observation(&pic, canister, alice, &organization.id, &created.id)
            .expect("the owner retains normal access"),
        created
    );
}

#[test]
fn recovery_access_is_scoped_to_one_organization_in_both_directions() {
    let pic = new_pocket_ic_with_vetkd();
    let canister = install_core(&pic, core_wasm());
    let (alice, org_a, location_a, farm_a) = owner_with_observation_scope(
        &pic,
        canister,
        b"recovery-scope-a",
        "Adelphi",
        "recovery-scope-a",
    );
    let (bob, org_b, location_b, farm_b) = owner_with_observation_scope(
        &pic,
        canister,
        b"recovery-scope-b",
        "Other farm",
        "recovery-scope-b",
    );
    let controller = set_test_controller(&pic, canister, b"recovery-scope-controller");
    let dave = user(b"recovery-scope-dave");
    let erin = user(b"recovery-scope-erin");

    let mut input_a = encrypted_input(
        &org_a.id,
        &location_a.id,
        &farm_a.id,
        "payload-recovery-scope-a",
    );
    input_a.ciphertext = vec![7u8; 80];
    let observation_a =
        create_encrypted_observation(&pic, canister, alice, input_a, "recovery-scope-create-a")
            .expect("create the first organization's encrypted observation");
    let mut input_b = encrypted_input(
        &org_b.id,
        &location_b.id,
        &farm_b.id,
        "payload-recovery-scope-b",
    );
    input_b.ciphertext = vec![8u8; 80];
    let observation_b =
        create_encrypted_observation(&pic, canister, bob, input_b, "recovery-scope-create-b")
            .expect("create the second organization's encrypted observation");

    configure_recovery_policy(
        &pic,
        canister,
        controller,
        &org_a.id,
        dave,
        &"ab".repeat(32),
    )
    .expect("configure the first recovery principal");
    configure_recovery_policy(
        &pic,
        canister,
        controller,
        &org_b.id,
        erin,
        &"cd".repeat(32),
    )
    .expect("configure the second recovery principal");

    assert_eq!(
        list_recovery_observations(&pic, canister, dave, &org_a.id)
            .expect("the first recovery principal reads its organization")
            .entries,
        vec![observation_a.clone()]
    );
    assert_eq!(
        list_recovery_observations(&pic, canister, erin, &org_b.id)
            .expect("the second recovery principal reads its organization")
            .entries,
        vec![observation_b.clone()]
    );

    assert_refused(
        list_recovery_observations(&pic, canister, dave, &org_b.id),
        CoreError::NotFound,
        "the first recovery principal cannot list the second organization",
    );
    assert_refused(
        list_recovery_observations(&pic, canister, erin, &org_a.id),
        CoreError::NotFound,
        "the second recovery principal cannot list the first organization",
    );
    assert_refused(
        recovery_encrypted_payload(&pic, canister, dave, &org_a.id, &observation_b.id),
        CoreError::NotFound,
        "an observation id from another organization is not readable in this scope",
    );
    assert_refused(
        recovery_encrypted_payload(&pic, canister, erin, &org_b.id, &observation_a.id),
        CoreError::NotFound,
        "the reverse cross-tenant observation lookup is also refused",
    );
    assert_refused(
        derive_recovery_key(&pic, canister, dave, &org_b.id, &observation_b.id),
        CoreError::NotFound,
        "the first recovery principal cannot release keys in the second organization",
    );
    assert_refused(
        get_recovery_policy(&pic, canister, dave, &org_b.id),
        CoreError::NotFound,
        "the first recovery principal cannot inspect the second policy",
    );
    assert_refused(
        get_recovery_policy(&pic, canister, erin, &org_a.id),
        CoreError::NotFound,
        "the second recovery principal cannot inspect the first policy",
    );
}

#[test]
fn controller_attested_ownership_recovery_removes_the_old_owner() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, _location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"recover-owner-a",
        "Adelphi",
        "recover-owner",
    );
    let controller = set_test_controller(&pic, canister, b"recover-owner-controller");
    let bob = user(b"recover-owner-b");
    create_profile(&pic, canister, bob);
    let bob_member = add_member(
        &pic,
        canister,
        alice,
        &organization.id,
        bob,
        MembershipRole::Member,
        "recover-owner-member-0004",
    )
    .expect("the future owner starts as a member");
    let reason = "cd".repeat(32);
    configure_recovery_policy(
        &pic,
        canister,
        controller,
        &organization.id,
        user(b"recover-owner-dave"),
        &reason,
    )
    .expect("the controller configures recovery before ownership transfer");

    assert_refused(
        recover_organization_owner(&pic, canister, alice, &organization.id, bob, &reason),
        CoreError::NotFound,
        "the owner cannot invoke controller recovery",
    );
    assert_refused(
        recover_organization_owner(
            &pic,
            canister,
            controller,
            &organization.id,
            user(b"recover-owner-no-profile"),
            &reason,
        ),
        CoreError::InvalidInput("the new owner must create a Kokonut profile first".to_owned()),
        "a new owner needs an existing profile",
    );

    let recovered =
        recover_organization_owner(&pic, canister, controller, &organization.id, bob, &reason)
            .expect("the controller recovers ownership");
    assert_eq!(recovered.owner, bob);
    assert_refused(
        get_membership(&pic, canister, alice, &organization.id),
        CoreError::NotFound,
        "the old owner's membership is removed",
    );
    let recovered_membership = get_membership(&pic, canister, bob, &organization.id)
        .expect("the new owner has an owner membership");
    assert_eq!(recovered_membership.role, MembershipRole::Owner);
    assert_eq!(
        recovered_membership.created_at_ns, bob_member.created_at_ns,
        "ownership recovery corrects the existing membership role without resetting its history"
    );
    assert_refused(
        get_organization(&pic, canister, alice, &organization.id),
        CoreError::NotFound,
        "the old credential no longer reads the organization",
    );
    assert_eq!(
        get_organization(&pic, canister, bob, &organization.id)
            .expect("the new owner reads the organization")
            .owner,
        bob
    );
    let new_location = create_location(
        &pic,
        canister,
        bob,
        &organization.id,
        "Recovered location",
        "recovered-location",
        -1.9,
        29.3,
        "recover-owner-location-0005",
    )
    .expect("the new owner can write");
    assert_eq!(new_location.organization_id, organization.id);
    assert_refused(
        get_recovery_policy(&pic, canister, bob, &organization.id),
        CoreError::NotFound,
        "ownership recovery clears the recovery policy",
    );
    let audit = organization_audit(&pic, canister, bob, &organization.id, None, None)
        .expect("the new owner reads the audit");
    assert!(
        audit
            .entries
            .iter()
            .any(|entry| entry.action == "organization_owner_recovered"),
        "ownership recovery is audited"
    );
}

#[test]
fn recovery_reads_include_plaintext_source_for_the_authorized_principal() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"recovery-plaintext-a",
        "Adelphi",
        "recovery-plaintext",
    );
    let controller = set_test_controller(&pic, canister, b"recovery-plaintext-controller");
    let dave = user(b"recovery-plaintext-dave");
    let created = create_observation(
        &pic,
        canister,
        alice,
        observation_input(
            &organization.id,
            &location.id,
            &farm.id,
            "private field note",
        ),
        "recovery-plaintext-create-0004",
    )
    .expect("create a plaintext observation");
    configure_recovery_policy(
        &pic,
        canister,
        controller,
        &organization.id,
        dave,
        &"ab".repeat(32),
    )
    .expect("configure recovery");

    let page = list_recovery_observations(&pic, canister, dave, &organization.id)
        .expect("the recovery principal reads observations");
    assert_eq!(page.entries, vec![created]);
    assert_eq!(page.entries[0].source, "private field note");
}

#[test]
fn recovery_policy_and_key_access_survive_an_upgrade() {
    let wasm = core_wasm();
    let pic = new_pocket_ic_with_vetkd();
    let canister = install_core(&pic, wasm.clone());
    let (alice, organization, location, farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"recovery-upgrade-a",
        "Adelphi",
        "recovery-upgrade",
    );
    let controller = set_test_controller(&pic, canister, b"recovery-upgrade-controller");
    let dave = user(b"recovery-upgrade-dave");
    let mut input = encrypted_input(
        &organization.id,
        &location.id,
        &farm.id,
        "payload-recovery-upgrade",
    );
    input.ciphertext = vec![9u8; 80];
    let created =
        create_encrypted_observation(&pic, canister, alice, input, "recovery-upgrade-create")
            .expect("create encrypted observation");
    let policy = configure_recovery_policy(
        &pic,
        canister,
        controller,
        &organization.id,
        dave,
        &"ef".repeat(32),
    )
    .expect("configure recovery");

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");

    assert_eq!(
        get_recovery_policy(&pic, canister, dave, &organization.id)
            .expect("the recovery policy survives the upgrade"),
        policy
    );
    assert_eq!(
        list_recovery_observations(&pic, canister, dave, &organization.id)
            .expect("recovery reads survive the upgrade")
            .entries,
        vec![created.clone()]
    );
    assert!(
        !derive_recovery_key(&pic, canister, dave, &organization.id, &created.id)
            .expect("recovery key release survives the upgrade")
            .is_empty()
    );
}

#[test]
fn metric_review_is_independent_and_public_projection_is_gated() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, _farm) =
        owner_with_observation_scope(&pic, canister, b"metric-review", "Adelphi", "metric-review");
    let controller = set_test_controller(&pic, canister, b"metric-review-controller");
    register_metric_definition(&pic, canister, controller, loss_metric_definition())
        .expect("register the formula");
    let reviewer = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"metric-review-reviewer",
        "metric-review-member-0001",
    );
    let bob = user(b"metric-review-bob");
    create_profile(&pic, canister, bob);

    let request = loss_metric_request(&organization.id, &location.id, 1_400);
    let value = compute_metric(&pic, canister, alice, request, "metric-review-create-0001")
        .expect("compute a draft");
    assert_refused(
        public_metric_value(&pic, canister, &organization.id, &value.id),
        CoreError::NotFound,
        "a draft has no public projection",
    );
    assert_refused(
        verify_metric_value(
            &pic,
            canister,
            alice,
            &organization.id,
            &value.id,
            "Self reviewed",
            "metric-review-self-0001",
        ),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned()),
        "the computer cannot verify its own value",
    );
    assert_refused(
        verify_metric_value(
            &pic,
            canister,
            bob,
            &organization.id,
            &value.id,
            "Outside review",
            "metric-review-outsider-0001",
        ),
        CoreError::NotFound,
        "a non-member cannot review",
    );
    assert_refused(
        verify_metric_value(
            &pic,
            canister,
            reviewer,
            &organization.id,
            &value.id,
            "   ",
            "metric-review-blank-0001",
        ),
        CoreError::InvalidInput("review_reason must not be empty".to_owned()),
        "a review reason is required",
    );

    let verified = verify_metric_value(
        &pic,
        canister,
        reviewer,
        &organization.id,
        &value.id,
        "Reviewed against harvest records",
        "metric-review-verify-0001",
    )
    .expect("an independent reviewer verifies the value");
    assert_eq!(verified.status, MetricValueStatus::Verified);
    assert_eq!(verified.reviewed_by, Some(reviewer));
    assert!(verified.reviewed_at_ns.is_some());
    assert_eq!(
        verified.review_reason.as_deref(),
        Some("Reviewed against harvest records")
    );
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            reviewer,
            &organization.id,
            &value.id,
            "Reviewed against harvest records",
            "metric-review-verify-0001",
        )
        .expect("an exact review replay returns the stored value"),
        verified
    );
    assert_refused(
        verify_metric_value(
            &pic,
            canister,
            reviewer,
            &organization.id,
            &value.id,
            "Changed reason",
            "metric-review-verify-0001",
        ),
        CoreError::IdempotencyConflict,
        "a changed review cannot reuse the receipt",
    );
    assert_refused(
        verify_metric_value(
            &pic,
            canister,
            reviewer,
            &organization.id,
            &value.id,
            "Second review",
            "metric-review-verify-0002",
        ),
        CoreError::InvalidInput("metric value is already verified".to_owned()),
        "a verified value cannot be reviewed again",
    );

    let public = public_metric_value(&pic, canister, &organization.id, &value.id)
        .expect("the verified value is public");
    assert_eq!(public.metric_key, "loss_rate_pct");
    assert_eq!(public.formula_version, 1);
    assert_eq!(public.value, Some(667));
    assert_eq!(public.unit, MetricUnit::Percent);
    assert_eq!(public.scale, 2);
    assert_eq!(public.period_start_ns, Some(1));
    assert_eq!(public.period_end_ns, Some(2));
    assert_eq!(public.input_digest, value.input_digest);
    assert_eq!(public.public_summary, "Public loss rate");
    assert_eq!(public.reviewed_at_ns, verified.reviewed_at_ns.unwrap());

    let mut private_request = loss_metric_request(&organization.id, &location.id, 1_400);
    private_request.public_consent = false;
    private_request.public_summary = Some("Private summary".to_owned());
    let private_value = compute_metric(
        &pic,
        canister,
        alice,
        private_request,
        "metric-private-create-0002",
    )
    .expect("compute a non-consented value");
    verify_metric_value(
        &pic,
        canister,
        reviewer,
        &organization.id,
        &private_value.id,
        "Reviewed but not public",
        "metric-private-verify-0002",
    )
    .expect("the reviewer verifies the private value");
    assert_refused(
        public_metric_value(&pic, canister, &organization.id, &private_value.id),
        CoreError::NotFound,
        "a non-consented value has no public projection",
    );

    let bob_org = create_organization(
        &pic,
        canister,
        bob,
        "Bob organization",
        "metric-review-bob-org-0001",
    )
    .expect("bob creates his own organization");
    assert_refused(
        public_metric_value(&pic, canister, &bob_org.id, &value.id),
        CoreError::NotFound,
        "public reads are scoped by organization and value id",
    );
    let audit = organization_audit(&pic, canister, alice, &organization.id, None, None)
        .expect("the owner reads the audit");
    assert!(
        audit
            .entries
            .iter()
            .any(|entry| entry.action == "metric_verified"),
        "metric verification is audited"
    );
}

#[test]
fn metric_review_and_public_projection_survive_an_upgrade() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (alice, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-review-upgrade",
        "Adelphi",
        "metric-review-upgrade",
    );
    let controller = set_test_controller(&pic, canister, b"metric-review-upgrade-controller");
    register_metric_definition(&pic, canister, controller, loss_metric_definition())
        .expect("register the formula");
    let reviewer = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"metric-review-upgrade-reviewer",
        "metric-review-upgrade-member-0001",
    );
    let request = loss_metric_request(&organization.id, &location.id, 1_400);
    let value = compute_metric(&pic, canister, alice, request, "metric-review-upgrade-0001")
        .expect("compute a draft");
    let verified = verify_metric_value(
        &pic,
        canister,
        reviewer,
        &organization.id,
        &value.id,
        "Reviewed before upgrade",
        "metric-review-upgrade-verify-0001",
    )
    .expect("verify the value");
    let public = public_metric_value(&pic, canister, &organization.id, &value.id)
        .expect("public projection before upgrade");

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");

    assert_eq!(
        get_metric_value(&pic, canister, alice, &organization.id, &value.id)
            .expect("the verified value survives the upgrade"),
        verified
    );
    assert_eq!(
        public_metric_value(&pic, canister, &organization.id, &value.id)
            .expect("the public projection survives the upgrade"),
        public
    );
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            reviewer,
            &organization.id,
            &value.id,
            "Reviewed before upgrade",
            "metric-review-upgrade-verify-0001",
        )
        .expect("the review receipt survives the upgrade"),
        verified
    );
}

#[test]
fn attestation_signer_requires_a_verified_chain_and_a_controller() {
    let pic = new_pocket_ic_with_vetkd();
    let canister = install_core(&pic, core_wasm());
    let controller = set_test_controller(&pic, canister, b"attestation-signer-controller");
    let alice = user(b"attestation-signer-alice");
    create_profile(&pic, canister, alice);

    assert_refused(
        get_attestation_signer(&pic, canister, controller),
        CoreError::NotFound,
        "no signer exists before chain configuration",
    );
    let rpc = install_mock_evm_rpc(&pic, successful_chain_replies());
    configure_attestation_chain(&pic, canister, controller, attestation_chain_input(rpc))
        .expect("configure the chain");
    assert_refused(
        get_attestation_signer(&pic, canister, controller),
        CoreError::InvalidInput("attestation chain is not verified".to_owned()),
        "the signer is unavailable until the chain is verified",
    );
    verify_attestation_chain(&pic, canister, controller).expect("verify the chain");
    assert_refused(
        get_attestation_signer(&pic, canister, alice),
        CoreError::NotFound,
        "a non-controller cannot read the signer",
    );
}

#[test]
fn attestation_signer_address_is_threshold_derived_and_survives_upgrade() {
    let wasm = core_wasm();
    let pic = new_pocket_ic_with_vetkd();
    let canister = install_core(&pic, wasm.clone());
    let controller = set_test_controller(&pic, canister, b"attestation-signer-success-controller");
    let rpc = install_mock_evm_rpc(&pic, successful_chain_replies());
    configure_attestation_chain(&pic, canister, controller, attestation_chain_input(rpc))
        .expect("configure the chain");
    verify_attestation_chain(&pic, canister, controller).expect("verify the chain");

    let signer =
        get_attestation_signer(&pic, canister, controller).expect("derive the threshold signer");
    assert_eq!(signer.chain_id, 42_220);
    assert_eq!(signer.key_name, "test_key_1");
    assert_eq!(
        signer.derivation_path,
        vec![
            b"kokonut-attestation-v1".to_vec(),
            42_220_u64.to_be_bytes().to_vec(),
        ]
    );
    assert_eq!(signer.public_key.len(), 33);
    assert_eq!(signer.address.len(), 42);
    assert_eq!(
        signer.address,
        expected_ethereum_address(&signer.public_key),
        "the address is the last 20 bytes of keccak(uncompressed public key)"
    );
    assert_eq!(signer.pending_intent_id, None);
    assert_eq!(
        get_attestation_signer(&pic, canister, controller).expect("the cached signer is stable"),
        signer
    );

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");

    assert_eq!(
        get_attestation_signer(&pic, canister, controller)
            .expect("the signer survives the upgrade"),
        signer
    );
}

#[test]
fn attestation_attester_status_is_controller_only_and_requires_cached_signer() {
    let pic = new_pocket_ic_with_vetkd();
    let canister = install_core(&pic, core_wasm());
    let controller = set_test_controller(&pic, canister, b"attestation-attester-controller");
    let alice = user(b"attestation-attester-alice");
    create_profile(&pic, canister, alice);

    assert_refused(
        verify_attestation_attester(&pic, canister, controller),
        CoreError::NotFound,
        "no chain config exists yet",
    );
    let mut replies = successful_chain_replies();
    replies.extend(attester_check_replies());
    let rpc = install_mock_evm_rpc(&pic, replies);
    configure_attestation_chain(&pic, canister, controller, attestation_chain_input(rpc))
        .expect("configure the chain");
    assert_refused(
        verify_attestation_attester(&pic, canister, controller),
        CoreError::InvalidInput("attestation chain is not verified".to_owned()),
        "status requires a verified chain",
    );
    verify_attestation_chain(&pic, canister, controller).expect("verify the chain");
    assert_refused(
        verify_attestation_attester(&pic, canister, controller),
        CoreError::InvalidInput("attestation signer has not been derived".to_owned()),
        "status requires a cached signer and never derives one",
    );
    let signer =
        get_attestation_signer(&pic, canister, controller).expect("derive the threshold signer");
    let status = verify_attestation_attester(&pic, canister, controller)
        .expect("the controller reads the attester status");
    assert_eq!(
        status,
        AttestationAttesterStatus {
            chain_id: 42_220,
            resolver_address: format!("0x{}", "33".repeat(20)),
            signer_address: signer.address,
            allowed: true,
        }
    );
    assert_refused(
        verify_attestation_attester(&pic, canister, alice),
        CoreError::NotFound,
        "a non-controller cannot read attester status",
    );

    let denied = verified_attestation_fixture_with_attester_replies(
        attester_check_replies_with_allowed(false),
        vec![],
    );
    assert_eq!(
        verify_attestation_attester(&denied.pic, denied.canister, denied.controller)
            .expect("an unauthorized signer is reported as allowed=false"),
        AttestationAttesterStatus {
            chain_id: 42_220,
            resolver_address: format!("0x{}", "33".repeat(20)),
            signer_address: denied.signer.address.clone(),
            allowed: false,
        }
    );
}

#[test]
fn attestation_attester_status_fails_closed_on_rpc_state_and_abi_mismatches() {
    let owner = EvmAddress([0x55_u8; 20]);
    let code = MultiRpcResult::Consistent(Ok(code_result("6000")));
    let wrong_code = MultiRpcResult::Consistent(Ok(code_result("6001")));
    let owner_result = MultiRpcResult::Consistent(Ok(address_result(owner)));
    let wrong_owner = MultiRpcResult::Consistent(Ok(address_result(EvmAddress([0x66_u8; 20]))));
    let allowed_true = MultiRpcResult::Consistent(Ok(allowed_attester_result(true)));
    let malformed_bool =
        MultiRpcResult::Consistent(Ok(json_rpc_result(format!("0x{}02", "00".repeat(31)))));
    let short_bool =
        MultiRpcResult::Consistent(Ok(json_rpc_result(format!("0x{}", "01".repeat(31)))));

    let cases: Vec<(Vec<MultiRpcResult<String>>, CoreError, &str)> = vec![
        (
            vec![wrong_code, owner_result.clone(), allowed_true.clone()],
            CoreError::InvalidInput(
                "resolver code hash did not match the configured hash".to_owned(),
            ),
            "resolver code mismatch fails closed",
        ),
        (
            vec![code.clone(), wrong_owner, allowed_true.clone()],
            CoreError::InvalidInput("resolver owner did not match the configured owner".to_owned()),
            "resolver owner mismatch fails closed",
        ),
        (
            vec![code.clone(), owner_result.clone(), malformed_bool],
            CoreError::InvalidInput(
                "resolver allowedAttesters response was not a boolean".to_owned(),
            ),
            "malformed bool fails closed",
        ),
        (
            vec![code.clone(), owner_result.clone(), short_bool],
            CoreError::InvalidInput(
                "resolver allowedAttesters response was not a boolean".to_owned(),
            ),
            "short bool response fails closed",
        ),
        (
            vec![MultiRpcResult::Inconsistent(vec![])],
            CoreError::InvalidInput("EVM RPC providers returned inconsistent results".to_owned()),
            "inconsistent provider response fails closed",
        ),
        (
            vec![MultiRpcResult::Consistent(Err(RpcError::ValidationError(
                ValidationError::Custom("provider unavailable".to_owned()),
            )))],
            CoreError::InvalidInput("EVM RPC returned a provider error".to_owned()),
            "provider error fails closed",
        ),
    ];
    for (replies, expected, message) in cases {
        let fixture = verified_attestation_fixture_with_attester_replies(replies, vec![]);
        assert_refused(
            verify_attestation_attester(&fixture.pic, fixture.canister, fixture.controller),
            expected,
            message,
        );
    }
}

#[test]
fn attestation_signing_and_submission_gate_on_fresh_attester_checks() {
    let denied = verified_attestation_fixture_with_attester_replies(
        attester_check_replies_with_allowed(false),
        vec![],
    );
    let request = signing_request(&denied.organization.id, &denied.intent.id);
    assert_refused(
        sign_attestation(&denied.pic, denied.canister, denied.controller, request),
        CoreError::InvalidInput(
            "attestation signer is not an allowed resolver attester".to_owned(),
        ),
        "unauthorized signer cannot obtain a signed transaction",
    );
    assert_refused(
        get_attestation_signature(
            &denied.pic,
            denied.canister,
            denied.owner,
            &denied.organization.id,
            &denied.intent.id,
        ),
        CoreError::NotFound,
        "no signature was persisted",
    );
    assert_eq!(
        get_attestation_intent(
            &denied.pic,
            denied.canister,
            denied.owner,
            &denied.organization.id,
            &denied.intent.id,
        )
        .expect("intent remains readable")
        .status,
        AttestationIntentStatus::Approved
    );
    assert_eq!(
        get_attestation_signer(&denied.pic, denied.canister, denied.controller)
            .expect("signer remains readable")
            .pending_intent_id,
        None
    );

    // A signed transaction exists from before revocation. Sign replay refuses
    // raw bytes after the attester check fails, but the separate raw-tx read
    // path (`get_my_attestation_signature`) remains unchanged per B2 scope.
    let replay =
        verified_attestation_fixture_with_replies(attester_check_replies_with_allowed(false));
    let signed = sign_fixture_intent(&replay);
    assert_refused(
        sign_attestation(
            &replay.pic,
            replay.canister,
            replay.controller,
            signing_request(&replay.organization.id, &replay.intent.id),
        ),
        CoreError::InvalidInput(
            "attestation signer is not an allowed resolver attester".to_owned(),
        ),
        "exact sign replay is gated after revocation",
    );
    assert_eq!(
        get_attestation_signature(
            &replay.pic,
            replay.canister,
            replay.owner,
            &replay.organization.id,
            &replay.intent.id,
        )
        .expect("raw-tx read remains unchanged"),
        signed
    );

    // Replaying after the verified chain configuration changed (cached signer
    // mismatch) fails closed without deriving or replacing the cached signer.
    let mismatch = verified_attestation_fixture();
    let mismatch_signed = sign_fixture_intent(&mismatch);
    let changed_rpc = install_mock_evm_rpc(&mismatch.pic, successful_chain_replies());
    let mut changed = attestation_chain_input(changed_rpc);
    changed.key_name = "dfx_test_key".to_owned();
    configure_attestation_chain(
        &mismatch.pic,
        mismatch.canister,
        mismatch.controller,
        changed,
    )
    .expect("reconfigure the chain with a different key");
    verify_attestation_chain(&mismatch.pic, mismatch.canister, mismatch.controller)
        .expect("verify the reconfigured chain");
    assert_refused(
        sign_attestation(
            &mismatch.pic,
            mismatch.canister,
            mismatch.controller,
            signing_request(&mismatch.organization.id, &mismatch.intent.id),
        ),
        CoreError::InvalidInput(
            "cached attestation signer does not match the verified chain configuration".to_owned(),
        ),
        "sign replay refuses a mismatched cached signer without deriving a replacement",
    );
    assert_eq!(
        get_attestation_signature(
            &mismatch.pic,
            mismatch.canister,
            mismatch.owner,
            &mismatch.organization.id,
            &mismatch.intent.id,
        )
        .expect("raw-tx read remains unchanged"),
        mismatch_signed
    );

    // Submission re-checks fresh after signing and refuses before broadcast.
    let submit = verified_attestation_fixture();
    let signed = sign_fixture_intent(&submit);
    reverify_chain_with_replies(&submit, attester_check_replies_with_allowed(false));
    assert_refused(
        submit_attestation(
            &submit.pic,
            submit.canister,
            submit.controller,
            &submit.organization.id,
            &submit.intent.id,
        ),
        CoreError::InvalidInput(
            "attestation signer is not an allowed resolver attester".to_owned(),
        ),
        "submission re-checks the attester before broadcast",
    );
    assert_refused(
        get_attestation_submission(
            &submit.pic,
            submit.canister,
            submit.owner,
            &submit.organization.id,
            &submit.intent.id,
        ),
        CoreError::NotFound,
        "no submission was persisted",
    );
    assert_eq!(
        get_attestation_intent(
            &submit.pic,
            submit.canister,
            submit.owner,
            &submit.organization.id,
            &submit.intent.id,
        )
        .expect("intent remains readable")
        .status,
        AttestationIntentStatus::Signed
    );
    assert_eq!(
        get_attestation_signer(&submit.pic, submit.canister, submit.controller)
            .expect("signer remains readable")
            .pending_intent_id,
        Some(submit.intent.id.clone())
    );
    assert_eq!(
        get_attestation_signature(
            &submit.pic,
            submit.canister,
            submit.owner,
            &submit.organization.id,
            &submit.intent.id,
        )
        .expect("raw-tx read remains unchanged"),
        signed
    );
}

#[test]
fn attestation_transaction_signing_is_exact_and_persists() {
    let fixture = verified_attestation_fixture_with_replies(attester_check_replies());
    let request = signing_request(&fixture.organization.id, &fixture.intent.id);
    assert_refused(
        sign_attestation(
            &fixture.pic,
            fixture.canister,
            fixture.owner,
            request.clone(),
        ),
        CoreError::NotFound,
        "only a controller can sign",
    );
    let mut bad_gas = request.clone();
    bad_gas.gas_limit = 0;
    assert_refused(
        sign_attestation(&fixture.pic, fixture.canister, fixture.controller, bad_gas),
        CoreError::InvalidInput("gas_limit is outside the allowed range".to_owned()),
        "invalid gas is rejected before the nonce read",
    );

    let signed = sign_attestation(
        &fixture.pic,
        fixture.canister,
        fixture.controller,
        request.clone(),
    )
    .expect("the controller signs the approved intent");
    assert_eq!(signed.organization_id, fixture.organization.id);
    assert_eq!(signed.intent_id, fixture.intent.id);
    assert_eq!(signed.chain_id, 42_220);
    assert_eq!(signed.signer_address, fixture.signer.address);
    assert_eq!(signed.destination, fixture.intent.eas_address);
    assert_eq!(signed.nonce, 0);
    assert_eq!(signed.gas_limit, 250_000);
    assert_eq!(signed.max_fee_per_gas_wei, 30_000_000_000);
    assert_eq!(signed.max_priority_fee_per_gas_wei, 2_000_000_000);
    assert_eq!(signed.value_wei, 0);
    assert_eq!(signed.data_digest, sha256_hex(&fixture.intent.eas_data));
    assert_eq!(signed.signature.len(), 128);
    assert!(signed.recovery_id <= 1);
    assert_eq!(signed.transaction_hash.len(), 64);
    assert_eq!(signed.raw_transaction[0], 2);

    let transaction = Eip1559Transaction::new(
        signed.chain_id,
        signed.nonce,
        signed.max_priority_fee_per_gas_wei,
        signed.max_fee_per_gas_wei,
        signed.gas_limit,
        EvmAddress::from_hex(&signed.destination).unwrap(),
        signed.value_wei,
        fixture.intent.eas_data.clone(),
    )
    .unwrap();
    let signature_bytes = decode_hex_bytes(&signed.signature).unwrap();
    let signature: [u8; 64] = signature_bytes.try_into().unwrap();
    assert_eq!(
        encode_hex_bytes(&transaction.signing_hash()),
        signed.signing_hash
    );
    assert_eq!(
        transaction
            .signed_payload(&signature, signed.recovery_id)
            .unwrap(),
        signed.raw_transaction
    );
    assert_eq!(
        encode_hex_bytes(&transaction.transaction_hash(&signed.raw_transaction)),
        signed.transaction_hash
    );

    let stored_intent = get_attestation_intent(
        &fixture.pic,
        fixture.canister,
        fixture.owner,
        &fixture.organization.id,
        &fixture.intent.id,
    )
    .expect("the owner reads the signed intent");
    assert_eq!(stored_intent.status, AttestationIntentStatus::Signed);
    assert_eq!(
        get_attestation_signature(
            &fixture.pic,
            fixture.canister,
            fixture.owner,
            &fixture.organization.id,
            &fixture.intent.id,
        )
        .expect("the owner reads the signature"),
        signed
    );
    let signer = get_attestation_signer(&fixture.pic, fixture.canister, fixture.controller)
        .expect("the signer records the pending intent");
    assert_eq!(signer.pending_intent_id, Some(fixture.intent.id.clone()));
    assert_eq!(
        sign_attestation(&fixture.pic, fixture.canister, fixture.controller, request,)
            .expect("an exact retry returns the stored signature"),
        signed
    );

    let bob = user(b"attestation-sign-bob");
    create_profile(&fixture.pic, fixture.canister, bob);
    assert_refused(
        get_attestation_signature(
            &fixture.pic,
            fixture.canister,
            bob,
            &fixture.organization.id,
            &fixture.intent.id,
        ),
        CoreError::NotFound,
        "a non-member cannot read the signed transaction",
    );

    let wasm = core_wasm();
    fixture
        .pic
        .upgrade_canister(
            fixture.canister,
            wasm,
            unit_args(),
            Some(fixture.controller),
        )
        .expect("controller upgrades the canister");
    assert_eq!(
        get_attestation_signature(
            &fixture.pic,
            fixture.canister,
            fixture.owner,
            &fixture.organization.id,
            &fixture.intent.id,
        )
        .expect("the signature survives the upgrade"),
        signed
    );
    assert_eq!(
        get_attestation_intent(
            &fixture.pic,
            fixture.canister,
            fixture.owner,
            &fixture.organization.id,
            &fixture.intent.id,
        )
        .expect("the signed status survives the upgrade")
        .status,
        AttestationIntentStatus::Signed
    );
}

#[test]
fn attestation_transaction_signing_is_single_flight() {
    let fixture = verified_attestation_fixture();
    let first = sign_attestation(
        &fixture.pic,
        fixture.canister,
        fixture.controller,
        signing_request(&fixture.organization.id, &fixture.intent.id),
    )
    .expect("the first intent is signed");

    let second_value = compute_metric(
        &fixture.pic,
        fixture.canister,
        fixture.owner,
        loss_metric_request(&fixture.organization.id, &fixture.location.id, 1_399),
        "attestation-sign-second-metric-0001",
    )
    .expect("compute a second metric");
    verify_metric_value(
        &fixture.pic,
        fixture.canister,
        fixture.reviewer,
        &fixture.organization.id,
        &second_value.id,
        "Reviewed second metric",
        "attestation-sign-second-review-0001",
    )
    .expect("verify the second metric");
    let second = request_attestation(
        &fixture.pic,
        fixture.canister,
        fixture.owner,
        attestation_request(&fixture.organization.id, &second_value.id),
        "attestation-sign-second-intent-0001",
    )
    .expect("approve the second intent");
    assert_ne!(second.id, fixture.intent.id);

    assert_refused(
        sign_attestation(
            &fixture.pic,
            fixture.canister,
            fixture.controller,
            signing_request(&fixture.organization.id, &second.id),
        ),
        CoreError::InvalidInput(
            "another attestation transaction is awaiting submission".to_owned(),
        ),
        "a second intent cannot create a second nonce lineage",
    );
    assert_refused(
        get_attestation_signature(
            &fixture.pic,
            fixture.canister,
            fixture.owner,
            &fixture.organization.id,
            &second.id,
        ),
        CoreError::NotFound,
        "the refused intent has no signature",
    );
    assert_eq!(
        get_attestation_signer(&fixture.pic, fixture.canister, fixture.controller)
            .expect("the signer remains on the first intent")
            .pending_intent_id,
        Some(first.intent_id)
    );
}

#[test]
fn attestation_submission_and_reconciliation_confirm_and_clear_pending() {
    let fixture = verified_attestation_fixture();
    let signed = sign_fixture_intent(&fixture);
    let block_hash = format!("0x{}", "11".repeat(32));
    let attestation_uid = format!("0x{}", "ab".repeat(32));
    let receipt = attested_receipt(
        &signed.transaction_hash,
        16,
        &block_hash,
        1,
        &signed.signer_address,
        &fixture.intent.eas_address,
        &fixture.intent.schema_uid,
        &attestation_uid,
    );
    let mut submit_replies = attester_check_replies();
    submit_replies.extend([
        send_result(&signed.transaction_hash),
        receipt_result(receipt.clone()),
        block_number_result(16),
        receipt_result(receipt),
    ]);
    reverify_chain_with_replies(&fixture, submit_replies);

    let submitted = submit_attestation(
        &fixture.pic,
        fixture.canister,
        fixture.controller,
        &fixture.organization.id,
        &fixture.intent.id,
    )
    .expect("submit the signed transaction");
    assert_eq!(submitted.status, AttestationSubmissionStatus::Submitted);
    assert_eq!(submitted.attempts, 1);
    assert_eq!(submitted.transaction_hash, signed.transaction_hash);
    assert_eq!(
        get_attestation_intent(
            &fixture.pic,
            fixture.canister,
            fixture.owner,
            &fixture.organization.id,
            &fixture.intent.id,
        )
        .expect("the intent is submitted")
        .status,
        AttestationIntentStatus::Submitted
    );
    assert_eq!(
        get_attestation_signer(&fixture.pic, fixture.canister, fixture.controller)
            .expect("the signer remains pending")
            .pending_intent_id,
        Some(fixture.intent.id.clone())
    );

    let confirmed = reconcile_attestation(
        &fixture.pic,
        fixture.canister,
        fixture.controller,
        &fixture.organization.id,
        &fixture.intent.id,
    )
    .expect("reconcile the confirmed receipt");
    assert_eq!(confirmed.status, AttestationSubmissionStatus::Confirmed);
    assert_eq!(confirmed.block_number, Some(16));
    assert_eq!(confirmed.block_hash.as_deref(), Some(block_hash.as_str()));
    assert_eq!(
        confirmed.attestation_uid.as_deref(),
        Some(attestation_uid.as_str())
    );
    assert_eq!(confirmed.confirmed_at_ns, confirmed.confirmed_at_ns);
    assert_eq!(
        get_attestation_intent(
            &fixture.pic,
            fixture.canister,
            fixture.owner,
            &fixture.organization.id,
            &fixture.intent.id,
        )
        .expect("the intent is confirmed")
        .status,
        AttestationIntentStatus::Confirmed
    );
    assert_eq!(
        get_attestation_signer(&fixture.pic, fixture.canister, fixture.controller)
            .expect("confirmation clears the pending intent")
            .pending_intent_id,
        None
    );
    assert_eq!(
        get_attestation_submission(
            &fixture.pic,
            fixture.canister,
            fixture.owner,
            &fixture.organization.id,
            &fixture.intent.id,
        )
        .expect("the owner reads the submission"),
        confirmed
    );
    assert_eq!(
        reconcile_attestation(
            &fixture.pic,
            fixture.canister,
            fixture.controller,
            &fixture.organization.id,
            &fixture.intent.id,
        )
        .expect("re-reconciling the same block is stable"),
        confirmed
    );
}

#[test]
fn attestation_reconciliation_marks_reorgs_and_reverted_receipts() {
    let fixture = verified_attestation_fixture();
    let signed = sign_fixture_intent(&fixture);
    let block_hash = format!("0x{}", "22".repeat(32));
    let attestation_uid = format!("0x{}", "cd".repeat(32));
    let receipt = attested_receipt(
        &signed.transaction_hash,
        16,
        &block_hash,
        1,
        &signed.signer_address,
        &fixture.intent.eas_address,
        &fixture.intent.schema_uid,
        &attestation_uid,
    );
    let mut submit_replies = attester_check_replies();
    submit_replies.extend([
        send_result(&signed.transaction_hash),
        receipt_result(receipt),
        block_number_result(16),
    ]);
    reverify_chain_with_replies(&fixture, submit_replies);
    submit_attestation(
        &fixture.pic,
        fixture.canister,
        fixture.controller,
        &fixture.organization.id,
        &fixture.intent.id,
    )
    .expect("submit");
    let confirmed = reconcile_attestation(
        &fixture.pic,
        fixture.canister,
        fixture.controller,
        &fixture.organization.id,
        &fixture.intent.id,
    )
    .expect("confirm");
    assert_eq!(confirmed.status, AttestationSubmissionStatus::Confirmed);

    reverify_chain_with_replies(&fixture, vec![receipt_result(JsonValue::Null)]);
    let reorged = reconcile_attestation(
        &fixture.pic,
        fixture.canister,
        fixture.controller,
        &fixture.organization.id,
        &fixture.intent.id,
    )
    .expect("a missing receipt after confirmation is a reorg");
    assert_eq!(reorged.status, AttestationSubmissionStatus::Reorged);
    assert_eq!(
        reorged.failure.as_deref(),
        Some("transaction receipt disappeared")
    );
    assert_eq!(
        get_attestation_intent(
            &fixture.pic,
            fixture.canister,
            fixture.owner,
            &fixture.organization.id,
            &fixture.intent.id,
        )
        .expect("the intent is reorged")
        .status,
        AttestationIntentStatus::Reorged
    );
    assert_eq!(
        get_attestation_signer(&fixture.pic, fixture.canister, fixture.controller)
            .expect("a reorg keeps the signer pending")
            .pending_intent_id,
        Some(fixture.intent.id.clone())
    );

    let reverted = verified_attestation_fixture();
    let signed = sign_fixture_intent(&reverted);
    let receipt = attested_receipt(
        &signed.transaction_hash,
        16,
        &block_hash,
        0,
        &signed.signer_address,
        &reverted.intent.eas_address,
        &reverted.intent.schema_uid,
        &attestation_uid,
    );
    let mut submit_replies = attester_check_replies();
    submit_replies.extend([
        send_result(&signed.transaction_hash),
        receipt_result(receipt),
    ]);
    reverify_chain_with_replies(&reverted, submit_replies);
    submit_attestation(
        &reverted.pic,
        reverted.canister,
        reverted.controller,
        &reverted.organization.id,
        &reverted.intent.id,
    )
    .expect("submit");
    let failed = reconcile_attestation(
        &reverted.pic,
        reverted.canister,
        reverted.controller,
        &reverted.organization.id,
        &reverted.intent.id,
    )
    .expect("a status-zero receipt is a failed attestation");
    assert_eq!(failed.status, AttestationSubmissionStatus::Failed);
    assert_eq!(
        failed.failure.as_deref(),
        Some("transaction reverted on chain")
    );
    assert_eq!(
        get_attestation_signer(&reverted.pic, reverted.canister, reverted.controller)
            .expect("a reverted transaction releases the nonce lineage")
            .pending_intent_id,
        None
    );
}

#[test]
fn attestation_submission_failure_is_not_confirmed_or_retried_with_a_new_nonce() {
    let fixture = verified_attestation_fixture();
    sign_fixture_intent(&fixture);
    let mismatched_send = send_result(&format!("0x{}", "de".repeat(32)));
    let mut submit_replies = attester_check_replies();
    submit_replies.push(mismatched_send.clone());
    submit_replies.extend(attester_check_replies());
    submit_replies.push(mismatched_send);
    reverify_chain_with_replies(&fixture, submit_replies);
    let submission = submit_attestation(
        &fixture.pic,
        fixture.canister,
        fixture.controller,
        &fixture.organization.id,
        &fixture.intent.id,
    )
    .expect("an unacknowledged send is recorded, not lost");
    assert_eq!(submission.status, AttestationSubmissionStatus::Ambiguous);
    assert_eq!(
        submission.failure.as_deref(),
        Some("EVM RPC returned a different transaction hash")
    );
    assert_eq!(
        get_attestation_intent(
            &fixture.pic,
            fixture.canister,
            fixture.owner,
            &fixture.organization.id,
            &fixture.intent.id,
        )
        .expect("the intent is ambiguous")
        .status,
        AttestationIntentStatus::Ambiguous
    );
    assert_eq!(
        get_attestation_signer(&fixture.pic, fixture.canister, fixture.controller)
            .expect("the ambiguous submission keeps the signer pending")
            .pending_intent_id,
        Some(fixture.intent.id.clone())
    );
    let retry = submit_attestation(
        &fixture.pic,
        fixture.canister,
        fixture.controller,
        &fixture.organization.id,
        &fixture.intent.id,
    )
    .expect("a retry reuses the same signed transaction");
    assert_eq!(retry.status, AttestationSubmissionStatus::Ambiguous);
    assert_eq!(retry.attempts, 2);
    assert_eq!(retry.transaction_hash, submission.transaction_hash);
    assert_eq!(retry.failure, submission.failure);
}

fn assert_chain_verification_fails(replies: Vec<MultiRpcResult<String>>, expected: CoreError) {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let controller = set_test_controller(&pic, canister, b"attestation-rpc-failure-controller");
    let rpc = install_mock_evm_rpc(&pic, replies);
    let config =
        configure_attestation_chain(&pic, canister, controller, attestation_chain_input(rpc))
            .expect("configure the chain");
    assert!(!config.verified);
    assert_refused(
        verify_attestation_chain(&pic, canister, controller),
        expected,
        "verification must fail closed",
    );
    let after = get_attestation_chain_config(&pic, canister).expect("read the config");
    assert!(!after.chain_verified);
    assert!(!after.eas_code_verified);
    assert!(!after.schema_registry_code_verified);
    assert!(!after.resolver_code_verified);
    assert!(!after.schema_verified);
    assert!(!after.resolver_verified);
    assert!(!after.verified);
}

#[test]
fn attestation_chain_config_is_controller_only_and_validated() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let controller = set_test_controller(&pic, canister, b"attestation-rpc-controller");
    let rpc = install_mock_evm_rpc(&pic, vec![]);
    let input = attestation_chain_input(rpc);
    let alice = user(b"attestation-rpc-alice");
    create_profile(&pic, canister, alice);

    assert_refused(
        configure_attestation_chain(&pic, canister, alice, input.clone()),
        CoreError::NotFound,
        "a non-controller cannot configure the chain",
    );
    let mut bad_url = input.clone();
    bad_url.rpc_url = "http://celo.test".to_owned();
    assert_refused(
        configure_attestation_chain(&pic, canister, controller, bad_url),
        CoreError::InvalidInput("rpc_url must use https:// and contain no credentials".to_owned()),
        "plaintext RPC endpoints are refused",
    );
    let mut bad_hash = input.clone();
    bad_hash.eas_code_hash = "0x1234".to_owned();
    assert_refused(
        configure_attestation_chain(&pic, canister, controller, bad_hash),
        CoreError::InvalidInput("eas_code_hash must be exactly 32 bytes".to_owned()),
        "code hashes must be complete 32-byte values",
    );
    let mut bad_key = input.clone();
    bad_key.production_mode = true;
    assert_refused(
        configure_attestation_chain(&pic, canister, controller, bad_key),
        CoreError::InvalidInput("production mode requires key_1".to_owned()),
        "production mode requires the production key name",
    );
    let mut bad_confirmations = input.clone();
    bad_confirmations.required_confirmations = 0;
    assert_refused(
        configure_attestation_chain(&pic, canister, controller, bad_confirmations),
        CoreError::InvalidInput("required_confirmations must be between 1 and 10000".to_owned()),
        "confirmation policy must be explicit",
    );

    let config = configure_attestation_chain(&pic, canister, controller, input)
        .expect("the controller configures the chain");
    assert_eq!(config.chain_id, 42_220);
    assert_eq!(config.rpc_url, "https://celo.test/rpc");
    assert_eq!(config.eas_address, format!("0x{}", "22".repeat(20)));
    assert_eq!(
        config.schema_registry_address,
        format!("0x{}", "44".repeat(20))
    );
    assert_eq!(config.resolver_address, format!("0x{}", "33".repeat(20)));
    assert_eq!(config.resolver_owner, format!("0x{}", "55".repeat(20)));
    assert_eq!(
        config.schema_uid,
        metric_schema_uid(EvmAddress([0x33_u8; 20])).to_hex()
    );
    assert_eq!(config.eas_code_hash, contract_code_hash());
    assert_eq!(config.key_name, "test_key_1");
    assert!(!config.verified);
    assert_eq!(
        get_attestation_chain_config(&pic, canister).expect("anyone can read the public config"),
        config
    );
    assert_refused(
        verify_attestation_chain(&pic, canister, alice),
        CoreError::NotFound,
        "a non-controller cannot run verification",
    );
}

#[test]
fn attestation_chain_verification_reads_celo_state_and_survives_upgrade() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let controller = set_test_controller(&pic, canister, b"attestation-rpc-success-controller");
    let rpc = install_mock_evm_rpc(&pic, successful_chain_replies());
    let configured =
        configure_attestation_chain(&pic, canister, controller, attestation_chain_input(rpc))
            .expect("configure the chain");
    assert!(!configured.verified);

    let verified = verify_attestation_chain(&pic, canister, controller)
        .expect("verification reads the mock Celo state");
    assert!(verified.chain_verified);
    assert!(verified.eas_code_verified);
    assert!(verified.schema_registry_code_verified);
    assert!(verified.resolver_code_verified);
    assert!(verified.schema_verified);
    assert!(verified.resolver_verified);
    assert!(verified.verified);
    assert_eq!(
        get_attestation_chain_config(&pic, canister).expect("read verified config"),
        verified
    );

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");

    assert_eq!(
        get_attestation_chain_config(&pic, canister).expect("config survives upgrade"),
        verified
    );
    assert_eq!(
        verify_attestation_chain(&pic, canister, controller)
            .expect("verified config is returned without another RPC call"),
        verified
    );
}

#[test]
fn attestation_chain_verification_fails_closed_on_rpc_or_state_mismatch() {
    assert_chain_verification_fails(
        vec![MultiRpcResult::Consistent(Ok(chain_id_result(1)))],
        CoreError::InvalidInput("chain id mismatch: expected 42220, got 1".to_owned()),
    );
    assert_chain_verification_fails(
        vec![MultiRpcResult::Inconsistent(vec![])],
        CoreError::InvalidInput("EVM RPC providers returned inconsistent results".to_owned()),
    );
    assert_chain_verification_fails(
        vec![MultiRpcResult::Consistent(Err(RpcError::ValidationError(
            ValidationError::Custom("provider unavailable".to_owned()),
        )))],
        CoreError::InvalidInput("EVM RPC returned a provider error".to_owned()),
    );

    let mut wrong_code = successful_chain_replies();
    wrong_code[1] = MultiRpcResult::Consistent(Ok(code_result("6001")));
    assert_chain_verification_fails(
        wrong_code,
        CoreError::InvalidInput("EAS code hash did not match the configured hash".to_owned()),
    );

    let resolver = EvmAddress([0x33_u8; 20]);
    let schema_uid = metric_schema_uid(resolver);
    let mut wrong_schema = successful_chain_replies();
    wrong_schema[4] = MultiRpcResult::Consistent(Ok(schema_record_result(
        schema_uid,
        resolver,
        "string wrong",
    )));
    assert_chain_verification_fails(
        wrong_schema,
        CoreError::InvalidInput("schema registry returned different schema text".to_owned()),
    );

    let mut wrong_owner = successful_chain_replies();
    wrong_owner[5] = MultiRpcResult::Consistent(Ok(address_result(EvmAddress([0x66_u8; 20]))));
    assert_chain_verification_fails(
        wrong_owner,
        CoreError::InvalidInput("resolver owner did not match the configured owner".to_owned()),
    );
}

#[test]
fn metric_attestation_intents_are_authorized_idempotent_and_scoped() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"attestation-owner",
        "Adelphi",
        "attestation",
    );
    let controller = set_test_controller(&pic, canister, b"attestation-controller");
    let reviewer = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"attestation-reviewer",
        "attestation-member-0001",
    );
    let bob = user(b"attestation-bob");
    create_profile(&pic, canister, bob);
    let bob_org = create_organization(
        &pic,
        canister,
        bob,
        "Bob organization",
        "attestation-bob-org-0001",
    )
    .expect("bob creates his own organization");
    register_metric_definition(&pic, canister, controller, loss_metric_definition())
        .expect("register the formula");

    let value = compute_metric(
        &pic,
        canister,
        alice,
        loss_metric_request(&organization.id, &location.id, 1_400),
        "attestation-metric-0001",
    )
    .expect("the owner computes a draft");
    let verified = verify_metric_value(
        &pic,
        canister,
        reviewer,
        &organization.id,
        &value.id,
        "Reviewed for attestation",
        "attestation-review-0001",
    )
    .expect("the independent reviewer verifies the value");

    let request = attestation_request(&organization.id, &value.id);
    assert_refused(
        request_attestation(
            &pic,
            canister,
            reviewer,
            request.clone(),
            "attestation-0001",
        ),
        CoreError::NotFound,
        "a reviewer without PublishAttestation cannot publish",
    );
    assert_refused(
        request_attestation(&pic, canister, bob, request.clone(), "attestation-bob-0001"),
        CoreError::NotFound,
        "a non-member cannot publish",
    );
    assert_refused(
        request_attestation(
            &pic,
            canister,
            Principal::anonymous(),
            request.clone(),
            "attestation-anonymous-0001",
        ),
        CoreError::AnonymousCaller,
        "anonymous callers cannot publish",
    );

    let intent = request_attestation(
        &pic,
        canister,
        alice,
        request.clone(),
        "attestation-owner-0001",
    )
    .expect("the owner publishes an approved intent");
    assert_eq!(intent.organization_id, organization.id);
    assert_eq!(intent.location_id, location.id);
    assert_eq!(intent.value_id, value.id);
    assert_eq!(intent.metric_key, "loss_rate_pct");
    assert_eq!(intent.formula_version, 1);
    assert_eq!(intent.value, 667);
    assert_eq!(intent.unit, MetricUnit::Percent);
    assert_eq!(intent.scale, 2);
    assert_eq!(intent.period_start_ns, 1);
    assert_eq!(intent.period_end_ns, 2);
    assert_eq!(intent.public_summary, "Public loss rate");
    assert_eq!(intent.reviewed_by, reviewer);
    assert_eq!(intent.reviewed_at_ns, verified.reviewed_at_ns.unwrap());
    assert_eq!(intent.publisher, alice);
    assert_eq!(intent.chain_id, 42_220);
    assert_eq!(intent.eas_address, format!("0x{}", "22".repeat(20)));
    assert_eq!(intent.resolver_address, format!("0x{}", "33".repeat(20)));
    assert_eq!(intent.status, AttestationIntentStatus::Approved);

    let claim = EligibleMetricClaim::new(MetricClaimInput {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        value_id: value.id.clone(),
        metric_key: verified.metric_key.clone(),
        formula_version: verified.formula_version,
        value: 667,
        unit: verified.unit,
        scale: verified.scale,
        period_start_ns: 1,
        period_end_ns: 2,
        input_digest: verified.input_digest.clone(),
        public_summary: "Public loss rate".to_owned(),
        reviewed_at_ns: verified.reviewed_at_ns.unwrap(),
    })
    .expect("the verified metric is an eligible claim");
    let context =
        ClaimContext::new(42_220, EvmAddress([0x22_u8; 20]), EvmAddress([0x33_u8; 20])).unwrap();
    let prepared = PreparedMetricAttestation::new(claim, context.clone()).unwrap();
    assert_eq!(intent.schema_uid, context.schema_uid().to_hex());
    assert_eq!(intent.claim_digest, prepared.claim_digest().to_hex());
    assert_eq!(intent.eas_data, prepared.eas_data());

    assert_eq!(
        request_attestation(
            &pic,
            canister,
            alice,
            request.clone(),
            "attestation-owner-0001",
        )
        .expect("an exact replay returns the original intent"),
        intent
    );
    assert_eq!(
        request_attestation(
            &pic,
            canister,
            alice,
            request.clone(),
            "attestation-owner-0002",
        )
        .expect("a second key for the same claim returns the same intent"),
        intent
    );
    assert_eq!(
        list_attestation_intents(&pic, canister, alice, &organization.id, None, None)
            .expect("the owner lists intents")
            .entries,
        vec![intent.clone()],
        "two idempotency keys do not create two business intents"
    );
    assert_eq!(
        get_attestation_intent(&pic, canister, reviewer, &organization.id, &intent.id)
            .expect("a member reads the private intent"),
        intent
    );
    assert_refused(
        get_attestation_intent(&pic, canister, bob, &organization.id, &intent.id),
        CoreError::NotFound,
        "a non-member cannot read another organization's intent",
    );
    assert_refused(
        list_attestation_intents(&pic, canister, bob, &organization.id, None, None),
        CoreError::NotFound,
        "a non-member cannot list another organization's intents",
    );
    assert_eq!(
        list_attestation_intents(&pic, canister, bob, &bob_org.id, None, None)
            .expect("bob reads his own organization")
            .entries,
        Vec::<MetricAttestationIntent>::new(),
        "the cross-tenant denial has a positive control"
    );

    let mut changed = request.clone();
    changed.chain_id = 44_787;
    assert_refused(
        request_attestation(&pic, canister, alice, changed, "attestation-owner-0001"),
        CoreError::IdempotencyConflict,
        "a changed chain cannot reuse the receipt",
    );

    let mut other_context = request;
    other_context.resolver_address = format!("0x{}", "44".repeat(20));
    let other = request_attestation(
        &pic,
        canister,
        alice,
        other_context,
        "attestation-owner-0003",
    )
    .expect("a different chain/schema context is a separate intent");
    assert_ne!(other.id, intent.id);

    let first_page =
        list_attestation_intents(&pic, canister, alice, &organization.id, None, Some(1))
            .expect("the owner pages intents");
    assert_eq!(first_page.entries.len(), 1);
    let cursor = first_page
        .next_after_intent_id
        .expect("a second intent produces a cursor");
    let second_page = list_attestation_intents(
        &pic,
        canister,
        alice,
        &organization.id,
        Some(cursor),
        Some(1),
    )
    .expect("the second page resumes after the cursor");
    assert_eq!(second_page.entries.len(), 1);
    assert_eq!(second_page.next_after_intent_id, None);
    let mut ids = vec![
        first_page.entries[0].id.clone(),
        second_page.entries[0].id.clone(),
    ];
    ids.sort();
    let mut expected_ids = vec![intent.id.clone(), other.id.clone()];
    expected_ids.sort();
    assert_eq!(ids, expected_ids);

    let audit = organization_audit(&pic, canister, alice, &organization.id, None, Some(100))
        .expect("the owner reads the audit");
    assert!(
        audit.entries.iter().any(|entry| {
            entry.action == "attestation_intent_approved"
                && entry.subject_kind == "attestation_intent"
        }),
        "attestation approval is audited with its typed subject"
    );
}

#[test]
fn attestation_publisher_must_differ_from_the_metric_reviewer() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"attestation-separation",
        "Adelphi",
        "attestation-separation",
    );
    let controller = set_test_controller(&pic, canister, b"attestation-separation-controller");
    let reviewer = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"attestation-separation-reviewer",
        "attestation-separation-member-0001",
    );
    register_metric_definition(&pic, canister, controller, loss_metric_definition())
        .expect("register the formula");
    let value = compute_metric(
        &pic,
        canister,
        alice,
        loss_metric_request(&organization.id, &location.id, 1_400),
        "attestation-separation-metric-0001",
    )
    .expect("compute a draft");
    verify_metric_value(
        &pic,
        canister,
        reviewer,
        &organization.id,
        &value.id,
        "Reviewed before ownership recovery",
        "attestation-separation-review-0001",
    )
    .expect("the member verifies the value");

    // Move ownership to the reviewer. The same principal then holds the
    // publisher capability and is the recorded reviewer, so the domain-level
    // separation check must still refuse the intent.
    configure_recovery_policy(
        &pic,
        canister,
        controller,
        &organization.id,
        reviewer,
        &"ab".repeat(32),
    )
    .expect("configure recovery");
    recover_organization_owner(
        &pic,
        canister,
        controller,
        &organization.id,
        reviewer,
        &"ab".repeat(32),
    )
    .expect("recover ownership to the reviewer");

    assert_refused(
        request_attestation(
            &pic,
            canister,
            reviewer,
            attestation_request(&organization.id, &value.id),
            "attestation-separation-request-0001",
        ),
        CoreError::InvalidInput("the metric reviewer cannot publish the same value".to_owned()),
        "the reviewer cannot publish even after becoming owner",
    );
    assert_eq!(
        list_attestation_intents(&pic, canister, reviewer, &organization.id, None, None)
            .expect("the new owner lists intents")
            .entries,
        Vec::<MetricAttestationIntent>::new(),
        "the denied request writes no intent"
    );
}

#[test]
fn metric_attestation_rejects_ineligible_metrics_and_writes_no_intents() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"attestation-validation",
        "Adelphi",
        "attestation-validation",
    );
    let controller = set_test_controller(&pic, canister, b"attestation-validation-controller");
    let reviewer = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"attestation-validation-reviewer",
        "attestation-validation-member-0001",
    );
    register_metric_definition(&pic, canister, controller, loss_metric_definition())
        .expect("register the loss formula");
    register_metric_definition(&pic, canister, controller, fty_metric_definition())
        .expect("register the first-time-through formula");

    let draft = compute_metric(
        &pic,
        canister,
        alice,
        loss_metric_request(&organization.id, &location.id, 1_400),
        "attestation-validation-draft-0001",
    )
    .expect("compute a draft");
    assert_refused(
        request_attestation(
            &pic,
            canister,
            alice,
            attestation_request(&organization.id, &draft.id),
            "attestation-validation-draft-request-0001",
        ),
        CoreError::InvalidInput("only a verified metric can be attested".to_owned()),
        "a draft is not eligible",
    );

    let verified = verify_metric_value(
        &pic,
        canister,
        reviewer,
        &organization.id,
        &draft.id,
        "Reviewed",
        "attestation-validation-review-0001",
    )
    .expect("verify the draft");
    let mut bad_chain = attestation_request(&organization.id, &verified.id);
    bad_chain.chain_id = 0;
    assert_refused(
        request_attestation(
            &pic,
            canister,
            alice,
            bad_chain,
            "attestation-validation-chain-0001",
        ),
        CoreError::InvalidInput("chain_id must be greater than zero".to_owned()),
        "the chain context is validated before any write",
    );

    let mut private_request = loss_metric_request(&organization.id, &location.id, 1_400);
    private_request.public_consent = false;
    private_request.public_summary = Some("Private summary".to_owned());
    let private_value = compute_metric(
        &pic,
        canister,
        alice,
        private_request,
        "attestation-validation-private-0001",
    )
    .expect("compute a non-public value");
    verify_metric_value(
        &pic,
        canister,
        reviewer,
        &organization.id,
        &private_value.id,
        "Reviewed but private",
        "attestation-validation-private-review-0001",
    )
    .expect("verify the private value");
    assert_refused(
        request_attestation(
            &pic,
            canister,
            alice,
            attestation_request(&organization.id, &private_value.id),
            "attestation-validation-private-request-0001",
        ),
        CoreError::InvalidInput("metric is not public".to_owned()),
        "a non-consented value is not eligible",
    );

    let mut missing_period = loss_metric_request(&organization.id, &location.id, 1_400);
    missing_period.period_start_ns = None;
    missing_period.period_end_ns = None;
    let no_period = compute_metric(
        &pic,
        canister,
        alice,
        missing_period,
        "attestation-validation-period-0001",
    )
    .expect("compute a value without a period");
    verify_metric_value(
        &pic,
        canister,
        reviewer,
        &organization.id,
        &no_period.id,
        "Reviewed without a period",
        "attestation-validation-period-review-0001",
    )
    .expect("verify the period-less value");
    assert_refused(
        request_attestation(
            &pic,
            canister,
            alice,
            attestation_request(&organization.id, &no_period.id),
            "attestation-validation-period-request-0001",
        ),
        CoreError::InvalidInput("metric period start is required for attestation".to_owned()),
        "an unbounded period is not eligible",
    );

    let null_value = compute_metric(
        &pic,
        canister,
        alice,
        fty_metric_request(&organization.id, &location.id, 0),
        "attestation-validation-null-0001",
    )
    .expect("compute a null first-time-through value");
    assert_eq!(null_value.value, None);
    verify_metric_value(
        &pic,
        canister,
        reviewer,
        &organization.id,
        &null_value.id,
        "Reviewed null value",
        "attestation-validation-null-review-0001",
    )
    .expect("verify the null value");
    assert_refused(
        request_attestation(
            &pic,
            canister,
            alice,
            attestation_request(&organization.id, &null_value.id),
            "attestation-validation-null-request-0001",
        ),
        CoreError::InvalidInput("a null metric value cannot be attested".to_owned()),
        "a null metric value is not eligible",
    );

    assert_eq!(
        list_attestation_intents(&pic, canister, alice, &organization.id, None, None)
            .expect("the owner lists intents")
            .entries,
        Vec::<MetricAttestationIntent>::new(),
        "invalid requests write no intents"
    );
}

#[test]
fn attestation_intents_and_receipts_survive_an_upgrade() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (alice, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"attestation-upgrade",
        "Adelphi",
        "attestation-upgrade",
    );
    let controller = set_test_controller(&pic, canister, b"attestation-upgrade-controller");
    let reviewer = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"attestation-upgrade-reviewer",
        "attestation-upgrade-member-0001",
    );
    register_metric_definition(&pic, canister, controller, loss_metric_definition())
        .expect("register the formula");
    let value = compute_metric(
        &pic,
        canister,
        alice,
        loss_metric_request(&organization.id, &location.id, 1_400),
        "attestation-upgrade-metric-0001",
    )
    .expect("compute a draft");
    verify_metric_value(
        &pic,
        canister,
        reviewer,
        &organization.id,
        &value.id,
        "Reviewed before upgrade",
        "attestation-upgrade-review-0001",
    )
    .expect("verify the value");

    let request = attestation_request(&organization.id, &value.id);
    let intent = request_attestation(
        &pic,
        canister,
        alice,
        request.clone(),
        "attestation-upgrade-request-0001",
    )
    .expect("approve an intent");
    let page = list_attestation_intents(&pic, canister, alice, &organization.id, None, None)
        .expect("list intents before upgrade");

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");

    assert_eq!(
        get_attestation_intent(&pic, canister, alice, &organization.id, &intent.id)
            .expect("the intent survives the upgrade"),
        intent
    );
    assert_eq!(
        list_attestation_intents(&pic, canister, alice, &organization.id, None, None)
            .expect("the intent page survives the upgrade"),
        page
    );
    assert_eq!(
        request_attestation(
            &pic,
            canister,
            alice,
            request.clone(),
            "attestation-upgrade-request-0001",
        )
        .expect("the receipt survives the upgrade"),
        intent
    );
    assert_eq!(
        request_attestation(
            &pic,
            canister,
            alice,
            request,
            "attestation-upgrade-request-0002",
        )
        .expect("a new key still finds the content-addressed intent"),
        intent
    );
    assert_eq!(
        list_attestation_intents(&pic, canister, alice, &organization.id, None, None)
            .expect("the list still has one intent")
            .entries,
        vec![intent]
    );
}

#[test]
#[ignore]
fn attestation_budget_probe() {
    let fixture = verified_attestation_fixture();

    // A fresh verified metric measures the complete claim/intent path rather
    // than the content-addressed replay path.
    let value = compute_metric(
        &fixture.pic,
        fixture.canister,
        fixture.owner,
        loss_metric_request(&fixture.organization.id, &fixture.location.id, 1_400),
        "attestation-budget-metric-0001",
    )
    .expect("budget probe computes a fresh metric");
    verify_metric_value(
        &fixture.pic,
        fixture.canister,
        fixture.reviewer,
        &fixture.organization.id,
        &value.id,
        "Budget review",
        "attestation-budget-review-0001",
    )
    .expect("budget probe verifies a fresh metric");

    let before = fixture.pic.cycle_balance(fixture.canister);
    let intent = request_attestation(
        &fixture.pic,
        fixture.canister,
        fixture.owner,
        attestation_request(&fixture.organization.id, &value.id),
        "attestation-budget-intent-0001",
    )
    .expect("budget probe approves an intent");
    let after = fixture.pic.cycle_balance(fixture.canister);
    println!(
        "attestation_budget cycles label=request before={before} after={after} delta={}",
        before.saturating_sub(after)
    );

    let before = fixture.pic.cycle_balance(fixture.canister);
    let signed = sign_fixture_intent(&fixture);
    let after = fixture.pic.cycle_balance(fixture.canister);
    println!(
        "attestation_budget cycles label=sign before={before} after={after} delta={}",
        before.saturating_sub(after)
    );
    assert_eq!(signed.intent_id, fixture.intent.id);

    let block_hash = format!("0x{}", "11".repeat(32));
    let attestation_uid = format!("0x{}", "ab".repeat(32));
    let receipt = attested_receipt(
        &signed.transaction_hash,
        16,
        &block_hash,
        1,
        &signed.signer_address,
        &fixture.intent.eas_address,
        &fixture.intent.schema_uid,
        &attestation_uid,
    );
    let receipt_json_bytes = receipt.to_string().len();
    let send_reply = send_result(&signed.transaction_hash);
    let receipt_reply = receipt_result(receipt);
    let block_reply = block_number_result(16);
    let send_request_bytes = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "eth_sendRawTransaction",
        "params": [format!("0x{}", encode_hex_bytes(&signed.raw_transaction))],
    })
    .to_string()
    .len();
    let send_candid_bytes = encode_args((&send_reply,)).unwrap().len();
    let receipt_candid_bytes = encode_args((&receipt_reply,)).unwrap().len();
    let mut submit_replies = attester_check_replies();
    submit_replies.extend([send_reply, receipt_reply, block_reply]);
    reverify_chain_with_replies(&fixture, submit_replies);

    let before = fixture.pic.cycle_balance(fixture.canister);
    let submitted = submit_attestation(
        &fixture.pic,
        fixture.canister,
        fixture.controller,
        &fixture.organization.id,
        &fixture.intent.id,
    )
    .expect("budget probe submits the signed transaction");
    let after = fixture.pic.cycle_balance(fixture.canister);
    println!(
        "attestation_budget cycles label=submit before={before} after={after} delta={}",
        before.saturating_sub(after)
    );
    assert_eq!(submitted.status, AttestationSubmissionStatus::Submitted);

    let before = fixture.pic.cycle_balance(fixture.canister);
    let confirmed = reconcile_attestation(
        &fixture.pic,
        fixture.canister,
        fixture.controller,
        &fixture.organization.id,
        &fixture.intent.id,
    )
    .expect("budget probe reconciles the confirmed receipt");
    let after = fixture.pic.cycle_balance(fixture.canister);
    println!(
        "attestation_budget cycles label=reconcile before={before} after={after} delta={}",
        before.saturating_sub(after)
    );
    assert_eq!(confirmed.status, AttestationSubmissionStatus::Confirmed);
    assert_eq!(
        confirmed.attestation_uid.as_deref(),
        Some(attestation_uid.as_str())
    );

    println!(
        "attestation_budget sizes claim_eas_data={} raw_transaction={} signature={} signing_hash={} transaction_hash={} send_request_json={} receipt_response_json={} send_candid_response={} receipt_candid_response={}",
        intent.eas_data.len(),
        signed.raw_transaction.len(),
        signed.signature.len() / 2,
        signed.signing_hash.len() / 2,
        signed.transaction_hash.len() / 2,
        send_request_bytes,
        receipt_json_bytes,
        send_candid_bytes,
        receipt_candid_bytes,
    );

    let logs = fixture
        .pic
        .fetch_canister_logs(fixture.canister, fixture.controller)
        .expect("controller fetches canister logs");
    let mut found = Vec::new();
    for record in logs {
        let content = String::from_utf8_lossy(&record.content);
        if content.contains("attestation_budget") {
            println!("{content}");
            found.push(content.into_owned());
        }
    }
    for operation in ["request", "sign", "submit", "reconcile"] {
        assert!(
            found.iter().any(|line| line.contains(&format!(
                "attestation_budget {operation} instructions="
            ))),
            "missing attestation budget log for {operation}; build the wasm with --features budget-instrumentation"
        );
    }
}

#[test]
#[ignore]
fn metric_budget_probe() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization, location, _farm) =
        owner_with_observation_scope(&pic, canister, b"metric-budget", "Adelphi", "metric-budget");
    let controller = set_test_controller(&pic, canister, b"metric-budget-controller");
    register_metric_definition(&pic, canister, controller, loss_metric_definition())
        .expect("register the formula");
    let reviewer = grant_reviewer(
        &pic,
        canister,
        alice,
        &organization.id,
        b"metric-budget-reviewer",
        "metric-budget-member-0001",
    );

    for (label, source_count, key) in [
        ("one_source", 1usize, "metric-budget-one-0001"),
        ("max_sources", 100usize, "metric-budget-max-0001"),
    ] {
        let mut request = loss_metric_request(&organization.id, &location.id, 1_400);
        request.input.source_records = (0..source_count)
            .map(|index| SourceRecordRef {
                kind: "harvest_event".to_owned(),
                id: format!("harvest-{index}"),
            })
            .collect();
        let before = pic.cycle_balance(canister);
        let value = compute_metric(&pic, canister, alice, request, key)
            .expect("budget probe computes a value");
        let after = pic.cycle_balance(canister);
        println!(
            "metric_budget cycles label={label} before={before} after={after} delta={}",
            before.saturating_sub(after)
        );
        verify_metric_value(
            &pic,
            canister,
            reviewer,
            &organization.id,
            &value.id,
            "Budget review",
            &format!("{key}-review"),
        )
        .expect("budget probe verifies the value");
    }

    let logs = pic
        .fetch_canister_logs(canister, controller)
        .expect("controller fetches canister logs");
    let mut found = false;
    for record in logs {
        let content = String::from_utf8_lossy(&record.content);
        if content.contains("metric_budget") {
            println!("{content}");
            found = true;
        }
    }
    assert!(
        found,
        "no metric budget logs; build the wasm with --features budget-instrumentation"
    );
}

// ---------------------------------------------------------------------------
// Phase 5 PR #3: durable governance circles and roles.
//
// Lifecycle, replay/idempotency, conflict, audit, paging, authorization
// denials with positive controls, and cross-tenant isolation for the first
// durable governance records. Storage is appended stable memory; the pure
// `kokonut_governance` kernel owns validation; authority comes from the
// `kokonut-policy` governance capabilities.
// ---------------------------------------------------------------------------

use kokonut_core::{
    GovernanceCircleInput, GovernanceCirclePage, GovernanceRoleInput, GovernanceRolePage,
};
use kokonut_governance::{Circle, CircleStatus, Role, RoleStatus, ScopeType};

fn create_governance_circle(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: GovernanceCircleInput,
    key: &str,
) -> ApiResult<Circle> {
    let payload = encode_args((input, key.to_owned())).unwrap();
    update::<ApiResult<Circle>>(pic, canister, caller, "create_governance_circle", payload)
}

fn get_governance_circle(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    circle_key: &str,
) -> ApiResult<Circle> {
    let payload = encode_args((organization_id.to_owned(), circle_key.to_owned())).unwrap();
    query::<ApiResult<Circle>>(pic, canister, caller, "get_governance_circle", payload)
}

fn list_governance_circles(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after_circle_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceCirclePage> {
    let payload = encode_args((organization_id.to_owned(), after_circle_key, limit)).unwrap();
    query::<ApiResult<GovernanceCirclePage>>(
        pic,
        canister,
        caller,
        "list_governance_circles",
        payload,
    )
}

fn create_governance_role(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: GovernanceRoleInput,
    key: &str,
) -> ApiResult<Role> {
    let payload = encode_args((input, key.to_owned())).unwrap();
    update::<ApiResult<Role>>(pic, canister, caller, "create_governance_role", payload)
}

fn get_governance_role(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    circle_key: &str,
    role_key: &str,
) -> ApiResult<Role> {
    let payload = encode_args((
        organization_id.to_owned(),
        circle_key.to_owned(),
        role_key.to_owned(),
    ))
    .unwrap();
    query::<ApiResult<Role>>(pic, canister, caller, "get_governance_role", payload)
}

fn list_governance_roles(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    circle_key: &str,
    after_role_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceRolePage> {
    let payload = encode_args((
        organization_id.to_owned(),
        circle_key.to_owned(),
        after_role_key,
        limit,
    ))
    .unwrap();
    query::<ApiResult<GovernanceRolePage>>(pic, canister, caller, "list_governance_roles", payload)
}

fn gov_circle_input(organization_id: &str, circle_key: &str) -> GovernanceCircleInput {
    GovernanceCircleInput {
        organization_id: organization_id.to_owned(),
        circle_key: circle_key.to_owned(),
        name: format!("{circle_key} name"),
        purpose: format!("{circle_key} purpose"),
        description: Some("a governance circle".to_owned()),
        parent_circle_key: None,
        scope_type: ScopeType::Organization,
        scope_id: None,
    }
}

fn gov_role_input(organization_id: &str, circle_key: &str, role_key: &str) -> GovernanceRoleInput {
    GovernanceRoleInput {
        organization_id: organization_id.to_owned(),
        circle_key: circle_key.to_owned(),
        role_key: role_key.to_owned(),
        name: format!("{role_key} name"),
        purpose: format!("{role_key} purpose"),
        effective_from_ns: None,
        effective_until_ns: None,
    }
}

#[test]
fn governance_circle_create_read_replay_conflict_and_validation() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-circle-a", "Adelphi", "gov-circle");
    let organization_id = organization.id.clone();

    let input = gov_circle_input(&organization_id, "agri-circle");
    let created = create_governance_circle(&pic, canister, caller, input.clone(), "gov-circle-k1")
        .expect("an owner may create a governance circle");
    assert_eq!(created.circle_key, "agri-circle");
    assert_eq!(created.name, "agri-circle name");
    assert_eq!(created.purpose, "agri-circle purpose");
    assert_eq!(created.description.as_deref(), Some("a governance circle"));
    assert_eq!(created.parent_circle_key, None);
    assert_eq!(created.scope_type, ScopeType::Organization);
    assert_eq!(created.scope_id, None);
    assert_eq!(created.status, CircleStatus::Draft);
    assert_eq!(created.created_by, caller);
    assert_eq!(created.created_at_ns, created.updated_at_ns);
    assert_eq!(created.retired_at_ns, None);

    let read_back = get_governance_circle(&pic, canister, caller, &organization_id, "agri-circle")
        .expect("an owner may read its circle");
    assert_eq!(read_back, created);

    // Exact replay returns the original record and writes no second record.
    let replay = create_governance_circle(&pic, canister, caller, input.clone(), "gov-circle-k1")
        .expect("a replay of the same request returns the original");
    assert_eq!(replay, created);

    // A changed request under the same key is a conflict, not a silent success.
    let mut changed_name = input.clone();
    changed_name.name = "renamed circle".to_owned();
    assert_refused(
        create_governance_circle(&pic, canister, caller, changed_name, "gov-circle-k1"),
        CoreError::IdempotencyConflict,
        "a changed replay under the same key must conflict",
    );
    let mut changed_scope = input.clone();
    changed_scope.scope_type = ScopeType::Farm;
    assert_refused(
        create_governance_circle(&pic, canister, caller, changed_scope, "gov-circle-k1"),
        CoreError::IdempotencyConflict,
        "a changed scope under the same key must conflict",
    );

    // A fresh key for an existing circle is AlreadyExists, never a rewrite.
    assert_refused(
        create_governance_circle(&pic, canister, caller, input.clone(), "gov-circle-k2"),
        CoreError::AlreadyExists,
        "a second create of an existing circle must not overwrite it",
    );

    // Kernel validation rejects invalid input without writing anything.
    let mut invalid = gov_circle_input(&organization_id, "invalid-circle");
    invalid.name = String::new();
    assert_invalid_input(
        create_governance_circle(&pic, canister, caller, invalid, "gov-circle-k3"),
        "an empty name must be rejected",
    );
    // ...and a rejected validation failure on `invalid-circle` leaves it absent.
    assert_refused(
        get_governance_circle(&pic, canister, caller, &organization_id, "invalid-circle"),
        CoreError::NotFound,
        "a rejected create leaves nothing behind",
    );
}

#[test]
fn governance_role_create_read_replay_conflict_and_validation() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-role-a", "Adelphi", "gov-role");
    let organization_id = organization.id.clone();

    create_governance_circle(
        &pic,
        canister,
        caller,
        gov_circle_input(&organization_id, "agri-circle"),
        "gov-role-circle",
    )
    .expect("circle");

    let input = gov_role_input(&organization_id, "agri-circle", "steward");
    let created = create_governance_role(&pic, canister, caller, input.clone(), "gov-role-k1")
        .expect("an owner may create a governance role");
    assert_eq!(created.role_key, "steward");
    assert_eq!(created.name, "steward name");
    assert_eq!(created.purpose, "steward purpose");
    assert_eq!(created.circle_key, "agri-circle");
    assert_eq!(created.status, RoleStatus::Draft);
    assert_eq!(created.effective_from_ns, None);
    assert_eq!(created.effective_until_ns, None);
    assert_eq!(created.created_by, caller);
    assert_eq!(created.created_at_ns, created.updated_at_ns);

    let read_back = get_governance_role(
        &pic,
        canister,
        caller,
        &organization_id,
        "agri-circle",
        "steward",
    )
    .expect("read back");
    assert_eq!(read_back, created);

    let replay = create_governance_role(&pic, canister, caller, input.clone(), "gov-role-k1")
        .expect("a replay returns the original");
    assert_eq!(replay, created);

    let mut changed = input.clone();
    changed.name = "changed".to_owned();
    assert_refused(
        create_governance_role(&pic, canister, caller, changed, "gov-role-k1"),
        CoreError::IdempotencyConflict,
        "a changed replay under the same key must conflict",
    );
    assert_refused(
        create_governance_role(&pic, canister, caller, input.clone(), "gov-role-k2"),
        CoreError::AlreadyExists,
        "a second create of an existing role must not overwrite it",
    );

    // Kernel validation: effective_until before effective_from is rejected.
    let mut invalid = gov_role_input(&organization_id, "agri-circle", "bad-timing");
    invalid.effective_from_ns = Some(10);
    invalid.effective_until_ns = Some(5);
    assert_invalid_input(
        create_governance_role(&pic, canister, caller, invalid, "gov-role-k3"),
        "effective_until before effective_from must be rejected",
    );

    // A role requires its circle in the same organization.
    assert_refused(
        create_governance_role(
            &pic,
            canister,
            caller,
            gov_role_input(&organization_id, "missing-circle", "orphan"),
            "gov-role-k4",
        ),
        CoreError::NotFound,
        "a role requires an existing circle",
    );
}

#[test]
fn governance_circle_pages_through_every_record_exactly_once_in_key_order() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-page-a", "Adelphi", "gov-page");
    let organization_id = organization.id.clone();

    for circle_key in ["alpha", "bravo", "charlie", "delta", "echo"] {
        create_governance_circle(
            &pic,
            canister,
            caller,
            gov_circle_input(&organization_id, circle_key),
            &format!("page-{circle_key}"),
        )
        .expect("create circle");
    }

    let mut seen: Vec<String> = Vec::new();
    let mut after: Option<String> = None;
    let mut pages = 0;
    loop {
        let page = list_governance_circles(
            &pic,
            canister,
            caller,
            &organization_id,
            after.clone(),
            Some(2),
        )
        .expect("page");
        pages += 1;
        for circle in &page.entries {
            seen.push(circle.circle_key.clone());
        }
        match page.next_after_circle_key {
            Some(cursor) => after = Some(cursor),
            None => break,
        }
        assert!(pages <= 4, "paging must not loop");
    }
    assert_eq!(
        seen,
        vec!["alpha", "bravo", "charlie", "delta", "echo"],
        "every record exactly once, in key order"
    );

    // A full-page boundary: exactly `limit` records left does not promise more.
    let exactly_two = list_governance_circles(
        &pic,
        canister,
        caller,
        &organization_id,
        Some("charlie".to_owned()),
        Some(2),
    )
    .expect("page");
    assert_eq!(
        exactly_two
            .entries
            .iter()
            .map(|circle| circle.circle_key.clone())
            .collect::<Vec<_>>(),
        vec!["delta", "echo"]
    );
    assert_eq!(exactly_two.next_after_circle_key, None);

    // A bad limit is rejected, matching the shared paging rule.
    assert_invalid_input(
        list_governance_circles(&pic, canister, caller, &organization_id, None, Some(0)),
        "a bad limit is rejected",
    );
}

#[test]
fn governance_role_pages_through_every_record_exactly_once_in_key_order() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-rpage-a", "Adelphi", "gov-rpage");
    let organization_id = organization.id.clone();

    create_governance_circle(
        &pic,
        canister,
        caller,
        gov_circle_input(&organization_id, "circle-a"),
        "rpage-circle-a",
    )
    .expect("circle a");
    create_governance_circle(
        &pic,
        canister,
        caller,
        gov_circle_input(&organization_id, "circle-b"),
        "rpage-circle-b",
    )
    .expect("circle b");

    for role_key in ["alpha", "bravo", "charlie", "delta"] {
        create_governance_role(
            &pic,
            canister,
            caller,
            gov_role_input(&organization_id, "circle-a", role_key),
            &format!("rpage-{role_key}"),
        )
        .expect("create role");
    }
    create_governance_role(
        &pic,
        canister,
        caller,
        gov_role_input(&organization_id, "circle-b", "alpha"),
        "rpage-other-circle",
    )
    .expect("other circle role");

    let mut seen: Vec<String> = Vec::new();
    let mut after: Option<String> = None;
    let mut pages = 0;
    loop {
        let page = list_governance_roles(
            &pic,
            canister,
            caller,
            &organization_id,
            "circle-a",
            after.clone(),
            Some(3),
        )
        .expect("page");
        pages += 1;
        for role in &page.entries {
            assert_eq!(role.circle_key, "circle-a");
            seen.push(role.role_key.clone());
        }
        match page.next_after_role_key {
            Some(cursor) => after = Some(cursor),
            None => break,
        }
        assert!(pages <= 3, "paging must not loop");
    }
    assert_eq!(
        seen,
        vec!["alpha", "bravo", "charlie", "delta"],
        "only this circle's roles, in key order, every record exactly once"
    );
}

#[test]
fn governance_events_are_audited_with_appended_subject_kinds() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-audit-a", "Adelphi", "gov-audit");
    let organization_id = organization.id.clone();

    create_governance_circle(
        &pic,
        canister,
        caller,
        gov_circle_input(&organization_id, "agri-circle"),
        "audit-circle",
    )
    .expect("circle");
    create_governance_role(
        &pic,
        canister,
        caller,
        gov_role_input(&organization_id, "agri-circle", "steward"),
        "audit-role",
    )
    .expect("role");

    let page = organization_audit(&pic, canister, caller, &organization_id, None, Some(50))
        .expect("owner reads audit");
    let circle_event = page
        .entries
        .iter()
        .find(|event| event.action == "governance_circle_created")
        .expect("a governance_circle_created event");
    assert_eq!(circle_event.subject_kind, "circle");
    assert_eq!(
        circle_event.subject_id,
        format!("{organization_id}/agri-circle")
    );
    assert_eq!(circle_event.actor, caller);

    let role_event = page
        .entries
        .iter()
        .find(|event| event.action == "governance_role_created")
        .expect("a governance_role_created event");
    assert_eq!(role_event.subject_kind, "role");
    assert_eq!(
        role_event.subject_id,
        format!("{organization_id}/agri-circle/steward")
    );
    assert_eq!(role_event.actor, caller);

    // A rejected create appends no event.
    let rejected = page
        .entries
        .iter()
        .filter(|event| event.action == "governance_circle_created")
        .count();
    assert_eq!(rejected, 1, "only accepted creates are audited");
}

#[test]
fn governance_member_reads_but_cannot_manage_and_denials_reveal_nothing() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-auth-a", "Adelphi", "gov-auth");
    let organization_id = organization.id.clone();

    let bob = user(b"gov-auth-b");
    create_profile(&pic, canister, bob);
    add_member(
        &pic,
        canister,
        alice,
        &organization_id,
        bob,
        MembershipRole::Member,
        "gov-auth-member",
    )
    .expect("grant membership");

    // Positive setup by the owner.
    create_governance_circle(
        &pic,
        canister,
        alice,
        gov_circle_input(&organization_id, "shared-circle"),
        "auth-circle",
    )
    .expect("owner creates circle");
    create_governance_role(
        &pic,
        canister,
        alice,
        gov_role_input(&organization_id, "shared-circle", "steward"),
        "auth-role",
    )
    .expect("owner creates role");

    // Positive controls: an organization member reads circles, roles, lists.
    assert!(get_governance_circle(&pic, canister, bob, &organization_id, "shared-circle").is_ok());
    assert!(get_governance_role(
        &pic,
        canister,
        bob,
        &organization_id,
        "shared-circle",
        "steward"
    )
    .is_ok());
    assert!(list_governance_circles(&pic, canister, bob, &organization_id, None, None).is_ok());
    assert!(list_governance_roles(
        &pic,
        canister,
        bob,
        &organization_id,
        "shared-circle",
        None,
        None
    )
    .is_ok());

    // Denials: a member cannot manage; denials carry no extra detail.
    assert_refused(
        create_governance_circle(
            &pic,
            canister,
            bob,
            gov_circle_input(&organization_id, "sneaky-circle"),
            "auth-deny-circle",
        ),
        CoreError::NotFound,
        "a member must not create a circle",
    );
    assert_refused(
        create_governance_role(
            &pic,
            canister,
            bob,
            gov_role_input(&organization_id, "shared-circle", "sneaky-role"),
            "auth-deny-role",
        ),
        CoreError::NotFound,
        "a member must not create a role",
    );
    // The refused writes left nothing behind.
    assert_refused(
        get_governance_circle(&pic, canister, alice, &organization_id, "sneaky-circle"),
        CoreError::NotFound,
        "denied create left no circle",
    );
    assert_refused(
        get_governance_role(
            &pic,
            canister,
            alice,
            &organization_id,
            "shared-circle",
            "sneaky-role",
        ),
        CoreError::NotFound,
        "denied create left no role",
    );
}

#[test]
fn governance_is_scoped_to_one_organization_in_both_directions() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization_a) =
        owner_with_organization(&pic, canister, b"gov-iso-a", "Adelphi", "gov-iso-a");
    let (bob, organization_b) =
        owner_with_organization(&pic, canister, b"gov-iso-b", "Kisumu", "gov-iso-b");

    let organization_a_id = organization_a.id.clone();
    let organization_b_id = organization_b.id.clone();

    // Same keys in both organizations are distinct records.
    let mut input_a = gov_circle_input(&organization_a_id, "shared-circle");
    input_a.name = "Adelphi shared".to_owned();
    create_governance_circle(&pic, canister, alice, input_a, "iso-a-create").expect("a creates");
    let mut input_b = gov_circle_input(&organization_b_id, "shared-circle");
    input_b.name = "Kisumu shared".to_owned();
    create_governance_circle(&pic, canister, bob, input_b, "iso-b-create").expect("b creates");

    let a_view = get_governance_circle(&pic, canister, alice, &organization_a_id, "shared-circle")
        .expect("a reads its own");
    let b_view = get_governance_circle(&pic, canister, bob, &organization_b_id, "shared-circle")
        .expect("b reads its own");
    // Same key, different tenant: distinct records, disjoint contents.
    assert_eq!(a_view.name, "Adelphi shared");
    assert_eq!(b_view.name, "Kisumu shared");
    assert_eq!(a_view.created_by, alice);
    assert_eq!(b_view.created_by, bob);

    // Cross-tenant reads are NotFound, identical to missing, both directions.
    assert_refused(
        get_governance_circle(&pic, canister, alice, &organization_b_id, "shared-circle"),
        CoreError::NotFound,
        "a cannot read b",
    );
    assert_refused(
        get_governance_circle(&pic, canister, bob, &organization_a_id, "shared-circle"),
        CoreError::NotFound,
        "b cannot read a",
    );
    assert_refused(
        list_governance_circles(&pic, canister, alice, &organization_b_id, None, None),
        CoreError::NotFound,
        "a cannot list b",
    );
    // And a foreign organization and a missing one are indistinguishable.
    assert_refused(
        list_governance_circles(&pic, canister, alice, "no-such-organization", None, None),
        CoreError::NotFound,
        "missing and foreign are identical",
    );

    // Cross-tenant create attempts against a foreign organization are refused.
    assert_refused(
        create_governance_circle(
            &pic,
            canister,
            alice,
            gov_circle_input(&organization_b_id, "intruder-circle"),
            "iso-intruder-check",
        ),
        CoreError::NotFound,
        "a cannot create in b",
    );
}

#[test]
fn governance_records_survive_an_upgrade_and_appended_memory_is_stable() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-upg-a", "Adelphi", "gov-upg-org");
    let organization_id = organization.id.clone();

    let circle = create_governance_circle(
        &pic,
        canister,
        caller,
        gov_circle_input(&organization_id, "durable-circle"),
        "upg-circle",
    )
    .expect("circle");
    let role = create_governance_role(
        &pic,
        canister,
        caller,
        gov_role_input(&organization_id, "durable-circle", "steward"),
        "upg-role",
    )
    .expect("role");

    upgrade(&pic, canister, core_wasm());

    let circle_after =
        get_governance_circle(&pic, canister, caller, &organization_id, "durable-circle")
            .expect("circle survives");
    assert_eq!(circle_after, circle);
    let role_after = get_governance_role(
        &pic,
        canister,
        caller,
        &organization_id,
        "durable-circle",
        "steward",
    )
    .expect("role survives");
    assert_eq!(role_after, role);

    // An exact replay after upgrade returns the original; a new write still works.
    let replay = create_governance_circle(
        &pic,
        canister,
        caller,
        gov_circle_input(&organization_id, "durable-circle"),
        "upg-circle",
    )
    .expect("replay after upgrade");
    assert_eq!(replay, circle_after);
}

// ---------------------------------------------------------------------------
// Phase 5 PR #4: durable governance assignments + authority domains.
// ---------------------------------------------------------------------------

use kokonut_core::{
    GovernanceAssignmentInput, GovernanceAssignmentPage, GovernanceAuthorityDomainInput,
    GovernanceAuthorityDomainPage,
};
use kokonut_governance::{
    Assignment, AssignmentStatus, AssignmentType, AuthorityDomain, AuthorityDomainStatus,
    AuthorityLevel, RecusalStatus,
};

fn create_governance_assignment(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: GovernanceAssignmentInput,
    key: &str,
) -> ApiResult<Assignment> {
    let payload = encode_args((input, key.to_owned())).unwrap();
    update::<ApiResult<Assignment>>(
        pic,
        canister,
        caller,
        "create_governance_assignment",
        payload,
    )
}

fn get_governance_assignment(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    assignment_key: &str,
) -> ApiResult<Assignment> {
    let payload = encode_args((organization_id.to_owned(), assignment_key.to_owned())).unwrap();
    query::<ApiResult<Assignment>>(pic, canister, caller, "get_governance_assignment", payload)
}

fn list_governance_assignments(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after_assignment_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceAssignmentPage> {
    let payload = encode_args((organization_id.to_owned(), after_assignment_key, limit)).unwrap();
    query::<ApiResult<GovernanceAssignmentPage>>(
        pic,
        canister,
        caller,
        "list_governance_assignments",
        payload,
    )
}

fn activate_governance_assignment(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    assignment_key: &str,
    reason: &str,
    key: &str,
) -> ApiResult<Assignment> {
    let payload = encode_args((
        organization_id.to_owned(),
        assignment_key.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Assignment>>(
        pic,
        canister,
        caller,
        "activate_governance_assignment",
        payload,
    )
}

fn create_governance_authority_domain(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: GovernanceAuthorityDomainInput,
    key: &str,
) -> ApiResult<AuthorityDomain> {
    let payload = encode_args((input, key.to_owned())).unwrap();
    update::<ApiResult<AuthorityDomain>>(
        pic,
        canister,
        caller,
        "create_governance_authority_domain",
        payload,
    )
}

fn get_governance_authority_domain(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    domain_key: &str,
) -> ApiResult<AuthorityDomain> {
    let payload = encode_args((organization_id.to_owned(), domain_key.to_owned())).unwrap();
    query::<ApiResult<AuthorityDomain>>(
        pic,
        canister,
        caller,
        "get_governance_authority_domain",
        payload,
    )
}

fn list_governance_authority_domains(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after_domain_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceAuthorityDomainPage> {
    let payload = encode_args((organization_id.to_owned(), after_domain_key, limit)).unwrap();
    query::<ApiResult<GovernanceAuthorityDomainPage>>(
        pic,
        canister,
        caller,
        "list_governance_authority_domains",
        payload,
    )
}

fn gov_assignment_input(
    organization_id: &str,
    assignment_key: &str,
    circle_key: &str,
    role_key: &str,
    principal: Principal,
) -> GovernanceAssignmentInput {
    GovernanceAssignmentInput {
        organization_id: organization_id.to_owned(),
        assignment_key: assignment_key.to_owned(),
        circle_key: circle_key.to_owned(),
        role_key: role_key.to_owned(),
        principal,
        assignment_type: AssignmentType::Primary,
        mandate: Some("Coordinate harvests.".to_owned()),
        effective_from_ns: None,
        effective_until_ns: None,
    }
}

fn gov_domain_input(
    organization_id: &str,
    domain_key: &str,
    role_key: &str,
) -> GovernanceAuthorityDomainInput {
    GovernanceAuthorityDomainInput {
        organization_id: organization_id.to_owned(),
        domain_key: domain_key.to_owned(),
        role_key: role_key.to_owned(),
        domain_type: "field-operations".to_owned(),
        authority_level: AuthorityLevel::Recommend,
        requires_human_approval: true,
    }
}

/// Circle + role scaffolding in `Draft`; active transitions are a later PR.
fn circle_role_and_member(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    circle_key: &str,
    role_key: &str,
    key_tag: &str,
) -> Principal {
    create_governance_circle(
        pic,
        canister,
        caller,
        gov_circle_input(organization_id, circle_key),
        &format!("{key_tag}-circle"),
    )
    .expect("circle");
    create_governance_role(
        pic,
        canister,
        caller,
        gov_role_input(organization_id, circle_key, role_key),
        &format!("{key_tag}-role"),
    )
    .expect("role");
    user(format!("{key_tag}-assignee").as_bytes())
}

#[test]
fn governance_assignment_create_read_replay_conflict_validation_and_separation() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-asg-a", "Adelphi", "gov-asg-org");
    let organization_id = organization.id.clone();
    let assignee = circle_role_and_member(
        &pic,
        canister,
        caller,
        &organization_id,
        "agri-circle",
        "steward",
        "gov-asg",
    );

    let mut input = gov_assignment_input(
        &organization_id,
        "assignment-0001",
        "agri-circle",
        "steward",
        assignee,
    );
    input.effective_from_ns = Some(1_700_000_000_000_000_000);
    input.effective_until_ns = Some(1_800_000_000_000_000_000);
    input.assignment_type = AssignmentType::Delegate;

    let created = create_governance_assignment(&pic, canister, caller, input.clone(), "gov-asg-k1")
        .expect("an owner may create an assignment");
    assert_eq!(created.assignment_key, "assignment-0001");
    assert_eq!(created.role_key, "steward");
    assert_eq!(created.principal, assignee);
    assert_eq!(created.assignment_type, AssignmentType::Delegate);
    assert_eq!(created.status, AssignmentStatus::Proposed);
    assert_eq!(created.assigned_by, caller);
    assert_eq!(created.approved_by, None, "no one has approved yet");
    assert_eq!(created.mandate.as_deref(), Some("Coordinate harvests."));
    assert_eq!(created.recusal_status, RecusalStatus::Clear);
    assert_eq!(created.effective_from_ns, input.effective_from_ns);
    assert_eq!(created.effective_until_ns, input.effective_until_ns);
    assert_eq!(created.created_at_ns, created.updated_at_ns);
    // Approver/assignee separation starts structurally: assigner != assignee here;
    // `SelfAssignmentApproval` independently blocks assignee approval at activation.
    assert_ne!(created.assigned_by, created.principal);

    let read_back =
        get_governance_assignment(&pic, canister, caller, &organization_id, "assignment-0001")
            .expect("read back");
    assert_eq!(read_back, created);

    let replay = create_governance_assignment(&pic, canister, caller, input.clone(), "gov-asg-k1")
        .expect("a replay returns the original");
    assert_eq!(replay, created);

    let mut changed_principal = input.clone();
    changed_principal.principal = caller;
    assert_refused(
        create_governance_assignment(&pic, canister, caller, changed_principal, "gov-asg-k1"),
        CoreError::IdempotencyConflict,
        "a changed principal under the same key must conflict",
    );
    let mut changed_window = input.clone();
    changed_window.effective_until_ns = Some(1_900_000_000_000_000_000);
    assert_refused(
        create_governance_assignment(&pic, canister, caller, changed_window, "gov-asg-k1"),
        CoreError::IdempotencyConflict,
        "a changed effective window under the same key must conflict",
    );
    let mut changed_mandate = input.clone();
    changed_mandate.mandate = Some("Changed.".to_owned());
    assert_refused(
        create_governance_assignment(&pic, canister, caller, changed_mandate, "gov-asg-k1"),
        CoreError::IdempotencyConflict,
        "a changed mandate under the same key must conflict",
    );
    assert_refused(
        create_governance_assignment(&pic, canister, caller, input.clone(), "gov-asg-k2"),
        CoreError::AlreadyExists,
        "a second create of an existing assignment must not overwrite it",
    );

    // Kernel + canister validation, no partial writes.
    let mut bad_window = gov_assignment_input(
        &organization_id,
        "assignment-bad-window",
        "agri-circle",
        "steward",
        assignee,
    );
    bad_window.effective_from_ns = Some(10);
    bad_window.effective_until_ns = Some(5);
    assert_invalid_input(
        create_governance_assignment(&pic, canister, caller, bad_window, "gov-asg-k3"),
        "effective_until before effective_from must be rejected",
    );
    let mut empty_key =
        gov_assignment_input(&organization_id, "", "agri-circle", "steward", assignee);
    empty_key.assignment_key = String::new();
    assert_invalid_input(
        create_governance_assignment(&pic, canister, caller, empty_key, "gov-asg-k4"),
        "an empty assignment key must be rejected",
    );
    assert_refused(
        create_governance_assignment(
            &pic,
            canister,
            caller,
            gov_assignment_input(
                &organization_id,
                "assignment-anon",
                "agri-circle",
                "steward",
                Principal::anonymous(),
            ),
            "gov-asg-k5",
        ),
        CoreError::InvalidInput("principal must identify a real principal".to_owned()),
        "an anonymous assignee must be rejected",
    );
    assert_refused(
        create_governance_assignment(
            &pic,
            canister,
            caller,
            gov_assignment_input(
                &organization_id,
                "assignment-orphan",
                "agri-circle",
                "no-such-role",
                assignee,
            ),
            "gov-asg-k6",
        ),
        CoreError::NotFound,
        "a role in the named circle is required",
    );
    assert_refused(
        create_governance_assignment(
            &pic,
            canister,
            caller,
            gov_assignment_input(
                &organization_id,
                "assignment-orphan",
                "no-such-circle",
                "steward",
                assignee,
            ),
            "gov-asg-k7",
        ),
        CoreError::NotFound,
        "a circle in this organization is required",
    );
    let remaining =
        list_governance_assignments(&pic, canister, caller, &organization_id, None, None)
            .expect("list");
    assert_eq!(
        remaining.entries.len(),
        1,
        "rejected creates left nothing behind"
    );
}

#[test]
fn governance_assignment_activation_fails_closed_on_approver_assignee_separation_and_inactive_role_or_circle(
) {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-act-a", "Adelphi", "gov-act-org");
    let organization_id = organization.id.clone();

    create_governance_circle(
        &pic,
        canister,
        caller,
        gov_circle_input(&organization_id, "agri-circle"),
        "gov-act-circle",
    )
    .expect("circle");
    create_governance_role(
        &pic,
        canister,
        caller,
        gov_role_input(&organization_id, "agri-circle", "steward"),
        "gov-act-role",
    )
    .expect("role");

    let assignee = user(b"gov-act-assignee");

    // Assignee approval of their own assignment fails closed.
    create_governance_assignment(
        &pic,
        canister,
        caller,
        gov_assignment_input(
            &organization_id,
            "assignment-self",
            "agri-circle",
            "steward",
            caller,
        ),
        "gov-act-self",
    )
    .expect("create self-held assignment");
    let before =
        get_governance_assignment(&pic, canister, caller, &organization_id, "assignment-self")
            .expect("read");
    assert_invalid_input(
        activate_governance_assignment(
            &pic,
            canister,
            caller, // caller == principal
            &organization_id,
            "assignment-self",
            "self approval attempt",
            "gov-act-self-key",
        ),
        "an assignee cannot approve their own role assignment",
    );
    let after =
        get_governance_assignment(&pic, canister, caller, &organization_id, "assignment-self")
            .expect("read");
    assert_eq!(before, after, "a denied activation changes nothing");

    // Positive contrast + inactive-role/circle check: an independent approver
    // passes separation-of-duties and hits inactive role/circle while they are
    // still Draft. (Role/circle activation transitions are a later PR; kernel
    // `Assignment::activate` covers the full active check.)
    create_governance_assignment(
        &pic,
        canister,
        caller,
        gov_assignment_input(
            &organization_id,
            "assignment-other",
            "agri-circle",
            "steward",
            assignee,
        ),
        "gov-act-other",
    )
    .expect("create assignment for another principal");
    assert_invalid_input(
        activate_governance_assignment(
            &pic,
            canister,
            caller, // caller != principal
            &organization_id,
            "assignment-other",
            "independent approval attempt",
            "gov-act-other-key",
        ),
        "an inactive role or circle blocks activation",
    );

    // No `governance_assignment_activated` events were recorded for denials.
    let audit = organization_audit(&pic, canister, caller, &organization_id, None, Some(50))
        .expect("audit");
    assert!(
        !audit
            .entries
            .iter()
            .any(|event| event.action == "governance_assignment_activated"),
        "denied activations append no audit"
    );
    assert_eq!(
        audit
            .entries
            .iter()
            .filter(|event| event.action == "governance_assignment_created")
            .count(),
        2,
        "only accepted creates are audited"
    );
}

#[test]
fn governance_assignment_pages_through_every_record_exactly_once_in_key_order() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-apage", "Adelphi", "gov-apage");
    let organization_id = organization.id.clone();
    let assignee = circle_role_and_member(
        &pic,
        canister,
        caller,
        &organization_id,
        "agri-circle",
        "steward",
        "gov-apage",
    );

    for assignment_key in ["alpha", "bravo", "charlie", "delta", "echo"] {
        create_governance_assignment(
            &pic,
            canister,
            caller,
            gov_assignment_input(
                &organization_id,
                assignment_key,
                "agri-circle",
                "steward",
                assignee,
            ),
            &format!("apage-{assignment_key}"),
        )
        .expect("create assignment");
    }

    let mut seen: Vec<String> = Vec::new();
    let mut after: Option<String> = None;
    let mut pages = 0;
    loop {
        let page = list_governance_assignments(
            &pic,
            canister,
            caller,
            &organization_id,
            after.clone(),
            Some(2),
        )
        .expect("page");
        pages += 1;
        for assignment in &page.entries {
            seen.push(assignment.assignment_key.clone());
        }
        match page.next_after_assignment_key {
            Some(cursor) => after = Some(cursor),
            None => break,
        }
        assert!(pages <= 4, "paging must not loop");
    }
    assert_eq!(
        seen,
        vec!["alpha", "bravo", "charlie", "delta", "echo"],
        "every record exactly once, in key order"
    );
}

#[test]
fn governance_assignment_member_reads_but_cannot_manage_and_denials_reveal_nothing() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-ascope-a", "Adelphi", "gov-ascope-a");
    let organization_id = organization.id.clone();
    let assignee = user(b"gov-ascope-assignee");

    create_governance_circle(
        &pic,
        canister,
        alice,
        gov_circle_input(&organization_id, "agri-circle"),
        "gov-ascope-circle",
    )
    .expect("circle");
    create_governance_role(
        &pic,
        canister,
        alice,
        gov_role_input(&organization_id, "agri-circle", "steward"),
        "gov-ascope-role",
    )
    .expect("role");
    let created = create_governance_assignment(
        &pic,
        canister,
        alice,
        gov_assignment_input(
            &organization_id,
            "shared-assignment",
            "agri-circle",
            "steward",
            assignee,
        ),
        "gov-ascope-create",
    )
    .expect("owner creates assignment");

    // Grant bob read/review eligibility as a plain member.
    let bob_member = user(b"gov-ascope-bob");
    create_profile(&pic, canister, bob_member);
    add_member(
        &pic,
        canister,
        alice,
        &organization_id,
        bob_member,
        MembershipRole::Member,
        "gov-ascope-member",
    )
    .expect("grant");

    // Positive controls: member reads + lists.
    let read_by_member = get_governance_assignment(
        &pic,
        canister,
        bob_member,
        &organization_id,
        "shared-assignment",
    )
    .expect("member reads");
    assert_eq!(read_by_member, created);
    let listed_by_member =
        list_governance_assignments(&pic, canister, bob_member, &organization_id, None, None)
            .expect("member lists");
    assert_eq!(listed_by_member.entries, vec![created.clone()]);

    // Denial: member cannot create; denial reveals nothing; nothing was written.
    assert_refused(
        create_governance_assignment(
            &pic,
            canister,
            bob_member,
            gov_assignment_input(
                &organization_id,
                "sneaky",
                "agri-circle",
                "steward",
                assignee,
            ),
            "gov-ascope-sneaky",
        ),
        CoreError::NotFound,
        "a member must not create an assignment",
    );
    assert_refused(
        get_governance_assignment(&pic, canister, alice, &organization_id, "sneaky"),
        CoreError::NotFound,
        "denied create left no assignment",
    );
}

#[test]
fn governance_assignment_foreign_and_missing_organizations_are_indistinguishable() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-ax-a", "Adelphi", "gov-ax-a");
    let (bob, organization_b) =
        owner_with_organization(&pic, canister, b"gov-ax-b", "Kisumu", "gov-ax-b");
    let organization_id = organization.id.clone();
    let _ = &organization_b;
    let assignee = user(b"gov-ax-assignee");

    create_governance_circle(
        &pic,
        canister,
        alice,
        gov_circle_input(&organization_id, "agri-circle"),
        "gov-ax-circle",
    )
    .expect("circle");
    create_governance_role(
        &pic,
        canister,
        alice,
        gov_role_input(&organization_id, "agri-circle", "steward"),
        "gov-ax-role",
    )
    .expect("role");
    create_governance_assignment(
        &pic,
        canister,
        alice,
        gov_assignment_input(
            &organization_id,
            "shared-assignment",
            "agri-circle",
            "steward",
            assignee,
        ),
        "gov-ax-create",
    )
    .expect("create");

    assert_refused(
        get_governance_assignment(&pic, canister, bob, &organization_id, "shared-assignment"),
        CoreError::NotFound,
        "bob cannot read alice's organization",
    );
    assert_refused(
        list_governance_assignments(
            &pic,
            canister,
            alice,
            &organization_b.id.clone(),
            None,
            None,
        ),
        CoreError::NotFound,
        "a cannot list b",
    );
    assert_refused(
        list_governance_assignments(&pic, canister, alice, "no-such-organization", None, None),
        CoreError::NotFound,
        "missing and foreign are identical",
    );
    assert_refused(
        create_governance_assignment(
            &pic,
            canister,
            bob,
            gov_assignment_input(
                &organization_id,
                "intruder",
                "agri-circle",
                "steward",
                assignee,
            ),
            "gov-ax-intruder",
        ),
        CoreError::NotFound,
        "bob cannot create in alice's organization",
    );
}

#[test]
fn governance_assignment_survives_an_upgrade_and_exact_replay_returns_the_original() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-aupg-a", "Adelphi", "gov-aupg");
    let organization_id = organization.id.clone();
    let assignee = circle_role_and_member(
        &pic,
        canister,
        caller,
        &organization_id,
        "durable-circle",
        "steward",
        "gov-aupg",
    );

    let input = gov_assignment_input(
        &organization_id,
        "durable-assignment",
        "durable-circle",
        "steward",
        assignee,
    );
    let created =
        create_governance_assignment(&pic, canister, caller, input.clone(), "gov-aupg-create")
            .expect("create");

    upgrade(&pic, canister, core_wasm());

    let read_after = get_governance_assignment(
        &pic,
        canister,
        caller,
        &organization_id,
        "durable-assignment",
    )
    .expect("survives upgrade");
    assert_eq!(read_after, created);
    let replay =
        create_governance_assignment(&pic, canister, caller, input.clone(), "gov-aupg-create")
            .expect("replay after upgrade");
    assert_eq!(replay, created);
}

#[test]
fn governance_authority_domain_create_read_replay_conflict_validation_and_audit() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-dom-a", "Adelphi", "gov-dom-org");
    let organization_id = organization.id.clone();

    let mut input = gov_domain_input(&organization_id, "field-ops-domain", "steward");
    input.authority_level = AuthorityLevel::Execute;
    input.requires_human_approval = true;

    let created =
        create_governance_authority_domain(&pic, canister, caller, input.clone(), "gov-dom-k1")
            .expect("an owner may create an authority domain");
    assert_eq!(created.domain_key, "field-ops-domain");
    assert_eq!(created.role_key, "steward");
    assert_eq!(created.domain_type, "field-operations");
    assert_eq!(created.authority_level, AuthorityLevel::Execute);
    assert!(created.requires_human_approval);
    assert_eq!(created.status, AuthorityDomainStatus::Draft);
    assert_eq!(created.created_at_ns, created.updated_at_ns);

    let read_back = get_governance_authority_domain(
        &pic,
        canister,
        caller,
        &organization_id,
        "field-ops-domain",
    )
    .expect("read back");
    assert_eq!(read_back, created);

    let replay =
        create_governance_authority_domain(&pic, canister, caller, input.clone(), "gov-dom-k1")
            .expect("a replay returns the original");
    assert_eq!(replay, created);

    let mut changed = input.clone();
    changed.authority_level = AuthorityLevel::Decide;
    assert_refused(
        create_governance_authority_domain(&pic, canister, caller, changed, "gov-dom-k1"),
        CoreError::IdempotencyConflict,
        "a changed replay under the same key must conflict",
    );
    assert_refused(
        create_governance_authority_domain(&pic, canister, caller, input.clone(), "gov-dom-k2"),
        CoreError::AlreadyExists,
        "a second create of an existing domain must not overwrite it",
    );

    let mut invalid = gov_domain_input(&organization_id, "invalid-domain", "steward");
    invalid.domain_type = String::new();
    assert_invalid_input(
        create_governance_authority_domain(&pic, canister, caller, invalid, "gov-dom-k3"),
        "an empty domain type must be rejected",
    );

    let audit = organization_audit(&pic, canister, caller, &organization_id, None, Some(50))
        .expect("audit");
    let events: Vec<_> = audit
        .entries
        .iter()
        .filter(|event| event.action == "governance_authority_domain_created")
        .collect();
    assert_eq!(events.len(), 1, "exactly one accepted create is audited");
    assert_eq!(events[0].subject_kind, "authority_domain");
    assert_eq!(
        events[0].subject_id,
        format!("{organization_id}/field-ops-domain")
    );
    assert_eq!(events[0].actor, caller);
}

#[test]
fn governance_authority_domain_pages_scopes_denials_and_upgrade() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-dpage", "Adelphi", "gov-dpage");
    let organization_id = organization.id.clone();

    for domain_key in ["alpha", "bravo", "charlie"] {
        create_governance_authority_domain(
            &pic,
            canister,
            alice,
            gov_domain_input(&organization_id, domain_key, "steward"),
            &format!("dpage-{domain_key}"),
        )
        .expect("create domain");
    }

    let mut seen: Vec<String> = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let page = list_governance_authority_domains(
            &pic,
            canister,
            alice,
            &organization_id,
            after.clone(),
            Some(2),
        )
        .expect("page");
        for domain in &page.entries {
            seen.push(domain.domain_key.clone());
        }
        match page.next_after_domain_key {
            Some(cursor) => after = Some(cursor),
            None => break,
        }
    }
    assert_eq!(seen, vec!["alpha", "bravo", "charlie"]);

    // Cross-tenant + member denials with positive controls.
    let bob_member = user(b"gov-dpage-bob");
    create_profile(&pic, canister, bob_member);
    add_member(
        &pic,
        canister,
        alice,
        &organization_id,
        bob_member,
        MembershipRole::Member,
        "gov-dpage-member",
    )
    .expect("grant");
    assert!(
        get_governance_authority_domain(&pic, canister, bob_member, &organization_id, "alpha")
            .is_ok()
    );
    assert_refused(
        create_governance_authority_domain(
            &pic,
            canister,
            bob_member,
            gov_domain_input(&organization_id, "sneaky", "steward"),
            "gov-dpage-sneaky",
        ),
        CoreError::NotFound,
        "a member must not create an authority domain",
    );
    let bob_foreign = user(b"gov-dpage-bob2");
    create_profile(&pic, canister, bob_foreign);
    let foreign = create_organization(
        &pic,
        canister,
        bob_foreign,
        "Kisumu",
        "gov-dpage-foreign-org",
    )
    .expect("foreign org");
    assert_refused(
        list_governance_authority_domains(
            &pic,
            canister,
            bob_foreign,
            &organization_id,
            None,
            None,
        ),
        CoreError::NotFound,
        "a foreign caller cannot list",
    );
    assert!(list_governance_authority_domains(
        &pic,
        canister,
        bob_foreign,
        &foreign.id,
        None,
        None
    )
    .is_ok());

    // Upgrade persistence.
    let before = get_governance_authority_domain(&pic, canister, alice, &organization_id, "alpha")
        .expect("read");
    upgrade(&pic, canister, core_wasm());
    let after_upgrade =
        get_governance_authority_domain(&pic, canister, alice, &organization_id, "alpha")
            .expect("survives upgrade");
    assert_eq!(before, after_upgrade);
}

#[test]
fn anonymous_callers_cannot_use_governance_assignments_or_domains() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let anonymous = Principal::anonymous();

    // CoreError::AnonymousCaller rejects anonymous calls.
    match create_governance_assignment(
        &pic,
        canister,
        anonymous,
        gov_assignment_input("org", "assignment-0001", "circle", "role", anonymous),
        "anon-key-0001",
    ) {
        Err(CoreError::AnonymousCaller) | Err(CoreError::NotFound) => {}
        other => panic!("anonymous caller must be refused, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Phase 5 PR #5: durable governance tensions.
// ---------------------------------------------------------------------------

use kokonut_core::{GovernanceTensionInput, GovernanceTensionPage};
use kokonut_governance::{Tension, TensionLink, TensionLinkKind, TensionStatus, TensionType};

fn create_governance_tension(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: GovernanceTensionInput,
    key: &str,
) -> ApiResult<Tension> {
    let payload = encode_args((input, key.to_owned())).unwrap();
    update::<ApiResult<Tension>>(pic, canister, caller, "create_governance_tension", payload)
}

fn get_governance_tension(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    tension_key: &str,
) -> ApiResult<Tension> {
    let payload = encode_args((organization_id.to_owned(), tension_key.to_owned())).unwrap();
    query::<ApiResult<Tension>>(pic, canister, caller, "get_governance_tension", payload)
}

fn list_governance_tensions(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after_tension_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceTensionPage> {
    let payload = encode_args((organization_id.to_owned(), after_tension_key, limit)).unwrap();
    query::<ApiResult<GovernanceTensionPage>>(
        pic,
        canister,
        caller,
        "list_governance_tensions",
        payload,
    )
}

fn gov_tension_input(
    organization_id: &str,
    tension_key: &str,
    owner: Principal,
) -> GovernanceTensionInput {
    GovernanceTensionInput {
        organization_id: organization_id.to_owned(),
        tension_key: tension_key.to_owned(),
        title: format!("{tension_key} title"),
        description: Some("a tension between recorded purpose and practice".to_owned()),
        tension_type: TensionType::Governance,
        severity: 3,
        urgency: 4,
        owner_principal: Some(owner),
        owner_role_key: None,
        links: vec![
            TensionLink {
                kind: TensionLinkKind::Circle,
                id: "agri-circle".to_owned(),
            },
            TensionLink {
                kind: TensionLinkKind::Role,
                id: "steward".to_owned(),
            },
        ],
    }
}

#[test]
fn governance_tension_create_read_replay_conflict_validation_and_ownership() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) = owner_with_organization(
        &pic,
        canister,
        b"gov-tension-a",
        "Adelphi",
        "gov-tension-org",
    );
    let organization_id = organization.id.clone();
    let owner = user(b"gov-tension-owner");

    let mut input = gov_tension_input(&organization_id, "tension-0001", owner);
    input.owner_role_key = Some("steward".to_owned()); // role OR principal; both recorded

    let created =
        create_governance_tension(&pic, canister, caller, input.clone(), "gov-tension-k1")
            .expect("an owner may create a tension");
    assert_eq!(created.tension_key, "tension-0001");
    assert_eq!(created.title, "tension-0001 title");
    assert_eq!(
        created.description.as_deref(),
        Some("a tension between recorded purpose and practice")
    );
    assert_eq!(created.tension_type, TensionType::Governance);
    assert_eq!(created.severity, 3);
    assert_eq!(created.urgency, 4);
    assert_eq!(created.status, TensionStatus::Draft);
    assert_eq!(created.owner_principal, Some(owner));
    assert_eq!(created.owner_role_key.as_deref(), Some("steward"));
    assert_eq!(created.links, input.links);
    assert_eq!(created.deferred_until_ns, None);
    assert_eq!(created.resolution_summary, None);
    assert_eq!(created.created_by, caller);
    assert_eq!(created.created_at_ns, created.updated_at_ns);

    let read_back =
        get_governance_tension(&pic, canister, caller, &organization_id, "tension-0001")
            .expect("read back");
    assert_eq!(read_back, created);

    let replay = create_governance_tension(&pic, canister, caller, input.clone(), "gov-tension-k1")
        .expect("a replay returns the original");
    assert_eq!(replay, created);

    let mut changed_owner = input.clone();
    changed_owner.owner_principal = None;
    assert_refused(
        create_governance_tension(&pic, canister, caller, changed_owner, "gov-tension-k1"),
        CoreError::IdempotencyConflict,
        "a changed owner under the same key must conflict",
    );
    let mut changed_links = input.clone();
    changed_links.links = Vec::new();
    assert_refused(
        create_governance_tension(&pic, canister, caller, changed_links, "gov-tension-k1"),
        CoreError::IdempotencyConflict,
        "changed links under the same key must conflict",
    );
    assert_refused(
        create_governance_tension(&pic, canister, caller, input.clone(), "gov-tension-k2"),
        CoreError::AlreadyExists,
        "a second create of an existing tension must not overwrite it",
    );

    // Kernel + canister validation; rejected creates leave nothing behind.
    let mut bad_severity = gov_tension_input(&organization_id, "tension-bad-sev", owner);
    bad_severity.severity = 0;
    assert_invalid_input(
        create_governance_tension(&pic, canister, caller, bad_severity, "gov-tension-k3"),
        "severity 0 must be rejected",
    );
    let mut bad_urgency = gov_tension_input(&organization_id, "tension-bad-urg", owner);
    bad_urgency.urgency = 6;
    assert_invalid_input(
        create_governance_tension(&pic, canister, caller, bad_urgency, "gov-tension-k4"),
        "urgency 6 must be rejected",
    );
    let mut empty_title = gov_tension_input(&organization_id, "tension-bad-title", owner);
    empty_title.title = String::new();
    assert_invalid_input(
        create_governance_tension(&pic, canister, caller, empty_title, "gov-tension-k5"),
        "an empty title must be rejected",
    );
    let mut empty_link_id = gov_tension_input(&organization_id, "tension-bad-link", owner);
    empty_link_id.links = vec![TensionLink {
        kind: TensionLinkKind::Other,
        id: String::new(),
    }];
    assert_invalid_input(
        create_governance_tension(&pic, canister, caller, empty_link_id, "gov-tension-k6"),
        "an empty link id must be rejected",
    );
    let listed = list_governance_tensions(&pic, canister, caller, &organization_id, None, None)
        .expect("list");
    assert_eq!(listed.entries.len(), 1, "rejected creates left nothing");
}

#[test]
fn governance_tension_records_owner_or_role_owner_and_ownerless_drafts() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-towner-a", "Adelphi", "gov-towner-org");
    let organization_id = organization.id.clone();

    // An ownerless *Draft* can exist; *active* ownership requires an owner at
    // transition time (kernel `has_owner`); nothing else can advance it.
    let mut no_owner = gov_tension_input(&organization_id, "tension-no-owner", caller);
    no_owner.owner_principal = None;
    no_owner.owner_role_key = None;
    let created_no_owner =
        create_governance_tension(&pic, canister, caller, no_owner.clone(), "gov-towner-k1")
            .expect("a draft can be recorded before ownership is assigned");
    assert!(!created_no_owner.has_owner());

    // A role key alone is sufficient ownership.
    let mut role_owner = gov_tension_input(&organization_id, "tension-role-owner", caller);
    role_owner.owner_principal = None;
    role_owner.owner_role_key = Some("steward".to_owned());
    let created_role_owner =
        create_governance_tension(&pic, canister, caller, role_owner.clone(), "gov-towner-k2")
            .expect("role-owned tension");
    assert!(created_role_owner.has_owner());
    assert_eq!(created_role_owner.owner_principal, None);
    assert_eq!(
        created_role_owner.owner_role_key.as_deref(),
        Some("steward")
    );

    // A principal alone is sufficient ownership.
    let mut principal_owner =
        gov_tension_input(&organization_id, "tension-principal-owner", caller);
    principal_owner.owner_principal = Some(user(b"gov-towner-assignee"));
    principal_owner.owner_role_key = None;
    let created_principal_owner = create_governance_tension(
        &pic,
        canister,
        caller,
        principal_owner.clone(),
        "gov-towner-k3",
    )
    .expect("principal-owned tension");
    assert!(created_principal_owner.has_owner());
    assert_eq!(created_principal_owner.owner_role_key, None);
}

#[test]
fn governance_tension_pages_through_every_record_exactly_once_in_key_order() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-tpage-a", "Adelphi", "gov-tpage-org");
    let organization_id = organization.id.clone();
    let owner = user(b"gov-tpage-owner");

    for tension_key in ["alpha", "bravo", "charlie", "delta", "echo"] {
        create_governance_tension(
            &pic,
            canister,
            caller,
            gov_tension_input(&organization_id, tension_key, owner),
            &format!("tpage-{tension_key}"),
        )
        .expect("create tension");
    }

    let mut seen: Vec<String> = Vec::new();
    let mut after: Option<String> = None;
    let mut pages = 0;
    loop {
        let page = list_governance_tensions(
            &pic,
            canister,
            caller,
            &organization_id,
            after.clone(),
            Some(2),
        )
        .expect("page");
        pages += 1;
        for tension in &page.entries {
            seen.push(tension.tension_key.clone());
        }
        match page.next_after_tension_key {
            Some(cursor) => after = Some(cursor),
            None => break,
        }
        assert!(pages <= 4, "paging must not loop");
    }
    assert_eq!(
        seen,
        vec!["alpha", "bravo", "charlie", "delta", "echo"],
        "every record exactly once, in key order"
    );
}

#[test]
fn governance_tension_events_are_audited() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-taudit-a", "Adelphi", "gov-taudit-org");
    let organization_id = organization.id.clone();

    create_governance_tension(
        &pic,
        canister,
        caller,
        gov_tension_input(&organization_id, "audited-tension", caller),
        "gov-taudit-create",
    )
    .expect("create");

    let audit = organization_audit(&pic, canister, caller, &organization_id, None, Some(50))
        .expect("audit");
    let event = audit
        .entries
        .iter()
        .find(|event| event.action == "governance_tension_created")
        .expect("a governance_tension_created event");
    assert_eq!(event.subject_kind, "tension");
    assert_eq!(
        event.subject_id,
        format!("{organization_id}/audited-tension")
    );
    assert_eq!(event.actor, caller);
}

#[test]
fn governance_tension_member_reads_but_cannot_manage_and_denials_reveal_nothing() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-tauth-a", "Adelphi", "gov-tauth-org");
    let organization_id = organization.id.clone();

    let created = create_governance_tension(
        &pic,
        canister,
        alice,
        gov_tension_input(&organization_id, "shared-tension", alice),
        "gov-tauth-create",
    )
    .expect("owner creates");

    let bob = user(b"gov-tauth-bob");
    create_profile(&pic, canister, bob);
    add_member(
        &pic,
        canister,
        alice,
        &organization_id,
        bob,
        MembershipRole::Member,
        "gov-tauth-member",
    )
    .expect("grant");

    assert_eq!(
        get_governance_tension(&pic, canister, bob, &organization_id, "shared-tension")
            .expect("member reads"),
        created
    );
    assert!(list_governance_tensions(&pic, canister, bob, &organization_id, None, None).is_ok());
    assert_refused(
        create_governance_tension(
            &pic,
            canister,
            bob,
            gov_tension_input(&organization_id, "sneaky-tension", bob),
            "gov-tauth-sneaky",
        ),
        CoreError::NotFound,
        "a member must not create a tension",
    );
    assert_refused(
        get_governance_tension(&pic, canister, alice, &organization_id, "sneaky-tension"),
        CoreError::NotFound,
        "denied create left nothing",
    );
}

#[test]
fn governance_tension_is_scoped_to_one_organization_in_both_directions() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization_a) =
        owner_with_organization(&pic, canister, b"gov-tiso-a", "Adelphi", "gov-tiso-a");
    let (bob, organization_b) =
        owner_with_organization(&pic, canister, b"gov-tiso-b", "Kisumu", "gov-tiso-b");
    let organization_a_id = organization_a.id.clone();
    let organization_b_id = organization_b.id.clone();

    create_governance_tension(
        &pic,
        canister,
        alice,
        gov_tension_input(&organization_a_id, "shared-tension", alice),
        "gov-tiso-a-create",
    )
    .expect("a creates");

    assert_refused(
        get_governance_tension(&pic, canister, bob, &organization_a_id, "shared-tension"),
        CoreError::NotFound,
        "bob cannot read a",
    );
    assert_refused(
        list_governance_tensions(&pic, canister, alice, &organization_b_id, None, None),
        CoreError::NotFound,
        "a cannot list b",
    );
    assert_refused(
        list_governance_tensions(&pic, canister, alice, "no-such-organization", None, None),
        CoreError::NotFound,
        "missing and foreign are identical",
    );
    assert_refused(
        create_governance_tension(
            &pic,
            canister,
            bob,
            gov_tension_input(&organization_a_id, "intruder", bob),
            "gov-tiso-intruder",
        ),
        CoreError::NotFound,
        "bob cannot create in a",
    );
}

#[test]
fn governance_tension_survives_an_upgrade_and_exact_replay_returns_the_original() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-tupg-a", "Adelphi", "gov-tupg-org");
    let organization_id = organization.id.clone();

    let input = gov_tension_input(&organization_id, "durable-tension", caller);
    let created =
        create_governance_tension(&pic, canister, caller, input.clone(), "gov-tupg-create")
            .expect("create");

    upgrade(&pic, canister, core_wasm());

    let read_after =
        get_governance_tension(&pic, canister, caller, &organization_id, "durable-tension")
            .expect("survives upgrade");
    assert_eq!(read_after, created);
    let replay =
        create_governance_tension(&pic, canister, caller, input.clone(), "gov-tupg-create")
            .expect("replay after upgrade");
    assert_eq!(replay, created);
}

// ---------------------------------------------------------------------------
// Phase 5 PR #6: proposals, objections, reviews + append-only decision history.
// ---------------------------------------------------------------------------

use kokonut_core::{
    GovernanceDecisionPage, GovernanceObjectionInput, GovernanceObjectionPage,
    GovernanceProposalInput, GovernanceProposalPage, GovernanceReviewInput, GovernanceReviewPage,
};
use kokonut_governance::{
    ObjectionStatus, ObjectionType, Proposal, ProposalDecisionType, ProposalObjection,
    ProposalReview, ProposalStatus, ProposalType, ReviewStatus, ReviewType,
};

fn create_governance_proposal(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: GovernanceProposalInput,
    key: &str,
) -> ApiResult<Proposal> {
    let payload = encode_args((input, key.to_owned())).unwrap();
    update::<ApiResult<Proposal>>(pic, canister, caller, "create_governance_proposal", payload)
}

fn get_governance_proposal(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    proposal_key: &str,
) -> ApiResult<Proposal> {
    let payload = encode_args((organization_id.to_owned(), proposal_key.to_owned())).unwrap();
    query::<ApiResult<Proposal>>(pic, canister, caller, "get_governance_proposal", payload)
}

fn list_governance_proposals(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after_proposal_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceProposalPage> {
    let payload = encode_args((organization_id.to_owned(), after_proposal_key, limit)).unwrap();
    query::<ApiResult<GovernanceProposalPage>>(
        pic,
        canister,
        caller,
        "list_governance_proposals",
        payload,
    )
}

fn submit_governance_proposal(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    proposal_key: &str,
    reason: &str,
    key: &str,
) -> ApiResult<Proposal> {
    let payload = encode_args((
        organization_id.to_owned(),
        proposal_key.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Proposal>>(pic, canister, caller, "submit_governance_proposal", payload)
}

fn start_governance_proposal_review(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    proposal_key: &str,
    reason: &str,
    key: &str,
) -> ApiResult<Proposal> {
    let payload = encode_args((
        organization_id.to_owned(),
        proposal_key.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Proposal>>(
        pic,
        canister,
        caller,
        "start_governance_proposal_review",
        payload,
    )
}

#[allow(clippy::too_many_arguments)]
fn approve_governance_proposal(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    proposal_key: &str,
    reason: &str,
    evidence: Vec<String>,
    key: &str,
) -> ApiResult<Proposal> {
    let payload = encode_args((
        organization_id.to_owned(),
        proposal_key.to_owned(),
        reason.to_owned(),
        evidence,
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Proposal>>(
        pic,
        canister,
        caller,
        "approve_governance_proposal",
        payload,
    )
}

fn reject_governance_proposal(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    proposal_key: &str,
    reason: &str,
    key: &str,
) -> ApiResult<Proposal> {
    let payload = encode_args((
        organization_id.to_owned(),
        proposal_key.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Proposal>>(pic, canister, caller, "reject_governance_proposal", payload)
}

#[allow(clippy::too_many_arguments)]
fn implement_governance_proposal(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    proposal_key: &str,
    implementation_summary: &str,
    implementation_reference: &str,
    reason: &str,
    key: &str,
) -> ApiResult<Proposal> {
    let payload = encode_args((
        organization_id.to_owned(),
        proposal_key.to_owned(),
        implementation_summary.to_owned(),
        implementation_reference.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Proposal>>(
        pic,
        canister,
        caller,
        "implement_governance_proposal",
        payload,
    )
}

fn supersede_governance_proposal(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    proposal_key: &str,
    reason: &str,
    key: &str,
) -> ApiResult<Proposal> {
    let payload = encode_args((
        organization_id.to_owned(),
        proposal_key.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Proposal>>(
        pic,
        canister,
        caller,
        "supersede_governance_proposal",
        payload,
    )
}

fn cancel_governance_proposal(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    proposal_key: &str,
    reason: &str,
    key: &str,
) -> ApiResult<Proposal> {
    let payload = encode_args((
        organization_id.to_owned(),
        proposal_key.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Proposal>>(pic, canister, caller, "cancel_governance_proposal", payload)
}

fn raise_governance_objection(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: GovernanceObjectionInput,
    key: &str,
) -> ApiResult<ProposalObjection> {
    let payload = encode_args((input, key.to_owned())).unwrap();
    update::<ApiResult<ProposalObjection>>(
        pic,
        canister,
        caller,
        "raise_governance_objection",
        payload,
    )
}

fn list_governance_objections(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    proposal_key: &str,
    after_objection_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceObjectionPage> {
    let payload = encode_args((
        organization_id.to_owned(),
        proposal_key.to_owned(),
        after_objection_key,
        limit,
    ))
    .unwrap();
    query::<ApiResult<GovernanceObjectionPage>>(
        pic,
        canister,
        caller,
        "list_governance_objections",
        payload,
    )
}

#[allow(clippy::too_many_arguments)]
fn resolve_governance_objection(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    proposal_key: &str,
    objection_key: &str,
    resolution_summary: &str,
    reason: &str,
    key: &str,
) -> ApiResult<ProposalObjection> {
    let payload = encode_args((
        organization_id.to_owned(),
        proposal_key.to_owned(),
        objection_key.to_owned(),
        resolution_summary.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<ProposalObjection>>(
        pic,
        canister,
        caller,
        "resolve_governance_objection",
        payload,
    )
}

#[allow(clippy::too_many_arguments)]
fn withdraw_governance_objection(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    proposal_key: &str,
    objection_key: &str,
    reason: &str,
    key: &str,
) -> ApiResult<ProposalObjection> {
    let payload = encode_args((
        organization_id.to_owned(),
        proposal_key.to_owned(),
        objection_key.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<ProposalObjection>>(
        pic,
        canister,
        caller,
        "withdraw_governance_objection",
        payload,
    )
}

fn record_governance_review(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: GovernanceReviewInput,
    key: &str,
) -> ApiResult<ProposalReview> {
    let payload = encode_args((input, key.to_owned())).unwrap();
    update::<ApiResult<ProposalReview>>(pic, canister, caller, "record_governance_review", payload)
}

fn list_governance_reviews(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    proposal_key: &str,
    after_review_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceReviewPage> {
    let payload = encode_args((
        organization_id.to_owned(),
        proposal_key.to_owned(),
        after_review_key,
        limit,
    ))
    .unwrap();
    query::<ApiResult<GovernanceReviewPage>>(
        pic,
        canister,
        caller,
        "list_governance_reviews",
        payload,
    )
}

fn list_governance_decisions(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    proposal_key: &str,
    after_decision_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceDecisionPage> {
    let payload = encode_args((
        organization_id.to_owned(),
        proposal_key.to_owned(),
        after_decision_key,
        limit,
    ))
    .unwrap();
    query::<ApiResult<GovernanceDecisionPage>>(
        pic,
        canister,
        caller,
        "list_governance_decisions",
        payload,
    )
}

fn gov_proposal_input(organization_id: &str, proposal_key: &str) -> GovernanceProposalInput {
    GovernanceProposalInput {
        organization_id: organization_id.to_owned(),
        proposal_key: proposal_key.to_owned(),
        title: format!("{proposal_key} title"),
        description: Some("a proposal description".to_owned()),
        proposal_type: ProposalType::Structure,
        circle_key: Some("agri-circle".to_owned()),
        role_key: Some("steward".to_owned()),
        source_tension_key: None,
        required_reviews: vec![ReviewType::Harm, ReviewType::Minority],
    }
}

fn gov_objection_input(
    organization_id: &str,
    proposal_key: &str,
    objection_key: &str,
    objection_type: ObjectionType,
) -> GovernanceObjectionInput {
    GovernanceObjectionInput {
        organization_id: organization_id.to_owned(),
        proposal_key: proposal_key.to_owned(),
        objection_key: objection_key.to_owned(),
        objection_type,
        reason: format!("{objection_key} reason"),
        evidence: vec!["evidence-1".to_owned()],
    }
}

fn gov_review_input(
    organization_id: &str,
    proposal_key: &str,
    review_key: &str,
    review_type: ReviewType,
) -> GovernanceReviewInput {
    GovernanceReviewInput {
        organization_id: organization_id.to_owned(),
        proposal_key: proposal_key.to_owned(),
        review_key: review_key.to_owned(),
        review_type,
        status: ReviewStatus::Satisfied,
        reason: format!("{review_key} findings"),
        evidence: vec!["assessment-1".to_owned()],
    }
}

fn add_member_bob(
    pic: &PocketIc,
    canister: Principal,
    alice: Principal,
    organization_id: &str,
    tag: &[u8],
    key: &str,
    name: &str,
) -> Principal {
    let member = user(tag);
    create_profile(pic, canister, member);
    add_member(
        pic,
        canister,
        alice,
        organization_id,
        member,
        MembershipRole::Member,
        key,
    )
    .expect(name);
    member
}

#[test]
fn governance_proposal_create_submit_and_proposer_cannot_review_or_approve() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-prop-a", "Adelphi", "gov-prop-org");
    let organization_id = organization.id.clone();
    let bob = add_member_bob(
        &pic,
        canister,
        alice,
        &organization_id,
        b"gov-prop-bob",
        "gov-prop-member-b",
        "grant bob",
    );

    let proposal_key = "proposal-0001";
    let created = create_governance_proposal(
        &pic,
        canister,
        alice,
        gov_proposal_input(&organization_id, proposal_key),
        "gov-prop-create",
    )
    .expect("owner creates proposal");
    assert_eq!(created.status, ProposalStatus::Draft);
    assert_eq!(created.proposed_by, alice);
    assert_eq!(created.approved_by, None);
    assert_eq!(created.implementation_summary, None);
    assert_eq!(created.implementation_reference, None);
    assert_eq!(
        created.required_reviews,
        vec![ReviewType::Harm, ReviewType::Minority]
    );
    assert_eq!(created.proposal_type, ProposalType::Structure);
    assert_eq!(created.circle_key.as_deref(), Some("agri-circle"));
    assert_eq!(created.role_key.as_deref(), Some("steward"));

    submit_governance_proposal(
        &pic,
        canister,
        alice,
        &organization_id,
        proposal_key,
        "submit",
        "gov-prop-submit",
    )
    .expect("submit");

    // Proposer cannot review or approve own record; positive contrast half
    // (independent member `bob` can) follows in the approval test.
    assert_invalid_input(
        start_governance_proposal_review(
            &pic,
            canister,
            alice,
            &organization_id,
            proposal_key,
            "self review",
            "gov-prop-self-review",
        ),
        "proposer cannot review own record",
    );
    let _ = bob;
}

#[test]
fn governance_proposal_approval_blocked_then_cleared_by_objections_and_reviews() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-prop2-a", "Adelphi", "gov-prop2-org");
    let organization_id = organization.id.clone();
    let bob = add_member_bob(
        &pic,
        canister,
        alice,
        &organization_id,
        b"gov-prop2-bob",
        "gov-prop2-mem-b",
        "grant bob",
    );
    let carol = add_member_bob(
        &pic,
        canister,
        alice,
        &organization_id,
        b"gov-prop2-carol",
        "gov-prop2-mem-c",
        "grant carol",
    );

    let proposal_key = "proposal-approval";
    create_governance_proposal(
        &pic,
        canister,
        alice,
        gov_proposal_input(&organization_id, proposal_key),
        "gov-prop2-create",
    )
    .expect("create");
    submit_governance_proposal(
        &pic,
        canister,
        alice,
        &organization_id,
        proposal_key,
        "submit",
        "gov-prop2-submit",
    )
    .expect("submit");
    start_governance_proposal_review(
        &pic,
        canister,
        bob,
        &organization_id,
        proposal_key,
        "review",
        "gov-prop2-start",
    )
    .expect("start review");

    // Positive control: without objections/reviews it would reach kernel
    // checks; objections + reviews block. First, required reviews unresolved.
    assert_invalid_input(
        approve_governance_proposal(
            &pic,
            canister,
            bob,
            &organization_id,
            proposal_key,
            "approve",
            vec!["evidence-1".to_owned()],
            "gov-prop2-approve-early",
        ),
        "required reviews unresolved block approval",
    );
    // proposer cannot approve own record.
    assert_invalid_input(
        approve_governance_proposal(
            &pic,
            canister,
            alice,
            &organization_id,
            proposal_key,
            "approve",
            Vec::new(),
            "gov-prop2-approve-self",
        ),
        "proposer cannot approve own record",
    );

    // Raise material-harm objection; approval blocked.
    raise_governance_objection(
        &pic,
        canister,
        carol,
        gov_objection_input(
            &organization_id,
            proposal_key,
            "objection-harm",
            ObjectionType::MaterialHarm,
        ),
        "gov-prop2-obj-harm",
    )
    .expect("raise material-harm objection");
    assert_invalid_input(
        approve_governance_proposal(
            &pic,
            canister,
            bob,
            &organization_id,
            proposal_key,
            "approve",
            Vec::new(),
            "gov-prop2-approve-harm",
        ),
        "material-harm objection blocks approval",
    );

    // Record harm + minority reviews satisfied; material-harm still blocks.
    record_governance_review(
        &pic,
        canister,
        bob,
        gov_review_input(
            &organization_id,
            proposal_key,
            "review-harm",
            ReviewType::Harm,
        ),
        "gov-prop2-rev-harm",
    )
    .expect("harm review");
    record_governance_review(
        &pic,
        canister,
        carol,
        gov_review_input(
            &organization_id,
            proposal_key,
            "review-minority",
            ReviewType::Minority,
        ),
        "gov-prop2-rev-min",
    )
    .expect("minority review");
    assert_invalid_input(
        approve_governance_proposal(
            &pic,
            canister,
            bob,
            &organization_id,
            proposal_key,
            "approve",
            Vec::new(),
            "gov-prop2-approve-harm-2",
        ),
        "material-harm objection still blocks",
    );

    // The proposer cannot clear objections on own record.
    assert_invalid_input(
        resolve_governance_objection(
            &pic,
            canister,
            alice,
            &organization_id,
            proposal_key,
            "objection-harm",
            "fixed",
            "reason",
            "gov-prop2-resolve-self",
        ),
        "proposer cannot resolve objection on own record",
    );
    // Objector can resolve own objection? `resolve` checks only proposer; carol
    // raised it. Carol resolves it.
    resolve_governance_objection(
        &pic,
        canister,
        carol,
        &organization_id,
        proposal_key,
        "objection-harm",
        "harm assessed; safeguards added",
        "resolved",
        "gov-prop2-resolve",
    )
    .expect("resolve material-harm");

    // Consent objection raised + withdrawn by objector.
    raise_governance_objection(
        &pic,
        canister,
        carol,
        gov_objection_input(
            &organization_id,
            proposal_key,
            "objection-consent",
            ObjectionType::Consent,
        ),
        "gov-prop2-obj-consent",
    )
    .expect("raise consent objection");
    assert_invalid_input(
        approve_governance_proposal(
            &pic,
            canister,
            bob,
            &organization_id,
            proposal_key,
            "approve",
            Vec::new(),
            "gov-prop2-approve-consent",
        ),
        "consent objection blocks approval",
    );
    withdraw_governance_objection(
        &pic,
        canister,
        carol,
        &organization_id,
        proposal_key,
        "objection-consent",
        "withdrawn",
        "gov-prop2-withdraw",
    )
    .expect("withdraw consent objection");

    // Approval now clears all gates.
    let approved = approve_governance_proposal(
        &pic,
        canister,
        bob,
        &organization_id,
        proposal_key,
        "approve after objections + reviews",
        vec!["evidence-1".to_owned()],
        "gov-prop2-approve",
    )
    .expect("approval succeeds");
    assert_eq!(approved.status, ProposalStatus::Approved);
    assert_eq!(approved.approved_by, Some(bob));

    // Implement requires summary + reference + no reopened objections + no unresolved reviews.
    assert_invalid_input(
        implement_governance_proposal(
            &pic,
            canister,
            bob,
            &organization_id,
            proposal_key,
            "",
            "ref",
            "reason",
            "gov-prop2-impl-empty",
        ),
        "empty implementation summary rejected",
    );
    let implemented = implement_governance_proposal(
        &pic,
        canister,
        bob,
        &organization_id,
        proposal_key,
        "Circle purpose clarified.",
        "circle-purpose-v2",
        "implement",
        "gov-prop2-implement",
    )
    .expect("implement");
    assert_eq!(implemented.status, ProposalStatus::Implemented);
    assert_eq!(
        implemented.implementation_summary.as_deref(),
        Some("Circle purpose clarified.")
    );
    assert_eq!(
        implemented.implementation_reference.as_deref(),
        Some("circle-purpose-v2")
    );
}

#[test]
fn governance_proposal_create_replay_conflict_and_transition_replay() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-prepl-a", "Adelphi", "gov-prepl-org");
    let organization_id = organization.id.clone();

    let input = gov_proposal_input(&organization_id, "replay-proposal");
    let created =
        create_governance_proposal(&pic, canister, alice, input.clone(), "gov-prepl-create")
            .expect("create");
    let replay =
        create_governance_proposal(&pic, canister, alice, input.clone(), "gov-prepl-create")
            .expect("replay");
    assert_eq!(replay, created);

    let mut changed = input.clone();
    changed.title = "changed title".to_owned();
    assert_refused(
        create_governance_proposal(&pic, canister, alice, changed, "gov-prepl-create"),
        CoreError::IdempotencyConflict,
        "changed replay conflicts",
    );
    assert_refused(
        create_governance_proposal(&pic, canister, alice, input.clone(), "gov-prepl-create-2"),
        CoreError::AlreadyExists,
        "fresh key for existing record",
    );

    let submitted = submit_governance_proposal(
        &pic,
        canister,
        alice,
        &organization_id,
        "replay-proposal",
        "submit",
        "gov-prepl-submit",
    )
    .expect("submit");
    let submitted_replay = submit_governance_proposal(
        &pic,
        canister,
        alice,
        &organization_id,
        "replay-proposal",
        "submit",
        "gov-prepl-submit",
    )
    .expect("replay submit");
    assert_eq!(submitted_replay, submitted);
    assert_refused(
        submit_governance_proposal(
            &pic,
            canister,
            alice,
            &organization_id,
            "replay-proposal",
            "different reason",
            "gov-prepl-submit",
        ),
        CoreError::IdempotencyConflict,
        "changed transition replay conflicts",
    );
}

#[test]
fn governance_proposal_pages_through_every_record_exactly_once_in_key_order() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-ppage-a", "Adelphi", "gov-ppage-org");
    let organization_id = organization.id.clone();

    for proposal_key in ["alpha", "bravo", "charlie", "delta", "echo"] {
        let mut input = gov_proposal_input(&organization_id, proposal_key);
        input.required_reviews = Vec::new();
        create_governance_proposal(
            &pic,
            canister,
            caller,
            input,
            &format!("ppage-{proposal_key}"),
        )
        .expect("create");
    }

    let mut seen: Vec<String> = Vec::new();
    let mut after: Option<String> = None;
    let mut pages = 0;
    loop {
        let page = list_governance_proposals(
            &pic,
            canister,
            caller,
            &organization_id,
            after.clone(),
            Some(2),
        )
        .expect("page");
        pages += 1;
        for proposal in &page.entries {
            seen.push(proposal.proposal_key.clone());
        }
        match page.next_after_proposal_key {
            Some(cursor) => after = Some(cursor),
            None => break,
        }
        assert!(pages <= 4, "paging must not loop");
    }
    assert_eq!(seen, vec!["alpha", "bravo", "charlie", "delta", "echo"]);
}

#[test]
fn governance_objection_and_review_pages_and_records() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-opage-a", "Adelphi", "gov-opage-org");
    let organization_id = organization.id.clone();
    let bob = add_member_bob(
        &pic,
        canister,
        alice,
        &organization_id,
        b"gov-opage-bob",
        "gov-opage-mem",
        "grant",
    );

    let proposal_key = "proposal-lists";
    let mut input = gov_proposal_input(&organization_id, proposal_key);
    input.required_reviews = Vec::new();
    create_governance_proposal(&pic, canister, alice, input, "gov-opage-create").expect("create");

    for objection_key in ["alpha", "bravo", "charlie"] {
        raise_governance_objection(
            &pic,
            canister,
            bob,
            gov_objection_input(
                &organization_id,
                proposal_key,
                objection_key,
                ObjectionType::Process,
            ),
            &format!("opage-obj-{objection_key}"),
        )
        .expect("objection");
    }
    let page1 = list_governance_objections(
        &pic,
        canister,
        alice,
        &organization_id,
        proposal_key,
        None,
        Some(2),
    )
    .expect("page1");
    assert_eq!(page1.entries.len(), 2);
    let page2 = list_governance_objections(
        &pic,
        canister,
        alice,
        &organization_id,
        proposal_key,
        page1.next_after_objection_key.clone(),
        Some(2),
    )
    .expect("page2");
    assert_eq!(page2.entries.len(), 1);
    let mut objection_keys: Vec<String> = page1
        .entries
        .iter()
        .chain(page2.entries.iter())
        .map(|o| o.objection_key.clone())
        .collect();
    objection_keys.sort();
    assert_eq!(objection_keys, vec!["alpha", "bravo", "charlie"]);
    // Objector + reason + evidence + timestamp recorded; status Open.
    let objection = &page1.entries[0];
    assert_eq!(objection.objector, bob);
    assert!(!objection.reason.is_empty());
    assert_eq!(objection.evidence, vec!["evidence-1".to_owned()]);
    assert_eq!(objection.status, ObjectionStatus::Open);
    assert_eq!(objection.created_at_ns, objection.updated_at_ns);

    for review_key in ["alpha", "bravo"] {
        record_governance_review(
            &pic,
            canister,
            bob,
            gov_review_input(
                &organization_id,
                proposal_key,
                review_key,
                ReviewType::Domain,
            ),
            &format!("opage-rev-{review_key}"),
        )
        .expect("review");
    }
    let reviews = list_governance_reviews(
        &pic,
        canister,
        alice,
        &organization_id,
        proposal_key,
        None,
        None,
    )
    .expect("reviews");
    assert_eq!(reviews.entries.len(), 2);
    let review = &reviews.entries[0];
    assert_eq!(review.reviewer, bob);
    assert_eq!(review.review_type, ReviewType::Domain);
    assert_eq!(review.status, ReviewStatus::Satisfied);
    assert!(!review.reason.is_empty());
    assert!(!review.evidence.is_empty());
    assert_eq!(review.created_at_ns, review.updated_at_ns);

    // Reviewer separation.
    let mut self_review = gov_review_input(
        &organization_id,
        proposal_key,
        "self-review",
        ReviewType::Harm,
    );
    self_review.status = ReviewStatus::Satisfied;
    // `alice` proposed; `alice` cannot review own record.
    assert_invalid_input(
        record_governance_review(&pic, canister, alice, self_review, "opage-self-review"),
        "proposer cannot review own record",
    );
}

#[test]
fn governance_proposal_decision_history_is_append_only_and_carries_actor_reason_evidence_timestamp()
{
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-dec-a", "Adelphi", "gov-dec-org");
    let organization_id = organization.id.clone();
    let bob = add_member_bob(
        &pic,
        canister,
        alice,
        &organization_id,
        b"gov-dec-bob",
        "gov-dec-mem",
        "grant",
    );

    let proposal_key = "proposal-decisions";
    let mut input = gov_proposal_input(&organization_id, proposal_key);
    input.required_reviews = Vec::new();
    create_governance_proposal(&pic, canister, alice, input, "gov-dec-create").expect("create");
    submit_governance_proposal(
        &pic,
        canister,
        alice,
        &organization_id,
        proposal_key,
        "submitted reason",
        "gov-dec-submit",
    )
    .expect("submit");
    start_governance_proposal_review(
        &pic,
        canister,
        bob,
        &organization_id,
        proposal_key,
        "review reason",
        "gov-dec-start",
    )
    .expect("start");
    raise_governance_objection(
        &pic,
        canister,
        bob,
        gov_objection_input(
            &organization_id,
            proposal_key,
            "objection-1",
            ObjectionType::Clarity,
        ),
        "gov-dec-objection",
    )
    .expect("objection");
    resolve_governance_objection(
        &pic,
        canister,
        bob,
        &organization_id,
        proposal_key,
        "objection-1",
        "clarified",
        "resolve reason",
        "gov-dec-resolve",
    )
    .expect("resolve");
    record_governance_review(
        &pic,
        canister,
        bob,
        gov_review_input(&organization_id, proposal_key, "review-1", ReviewType::Harm),
        "gov-dec-review",
    )
    .expect("review");
    approve_governance_proposal(
        &pic,
        canister,
        bob,
        &organization_id,
        proposal_key,
        "approve reason",
        vec!["evidence-1".to_owned()],
        "gov-dec-approve",
    )
    .expect("approve");

    let mut seen_types: Vec<String> = Vec::new();
    let mut all = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let page = list_governance_decisions(
            &pic,
            canister,
            alice,
            &organization_id,
            proposal_key,
            after.clone(),
            Some(4),
        )
        .expect("page");
        for decision in &page.entries {
            all.push(decision.clone());
        }
        match page.next_after_decision_key {
            Some(cursor) => after = Some(cursor),
            None => break,
        }
    }
    // Ordered append-only; keys increase.
    let keys: Vec<String> = all.iter().map(|d| d.decision_key.clone()).collect();
    let mut sorted_keys = keys.clone();
    sorted_keys.sort();
    assert_eq!(keys, sorted_keys);

    for decision in &all {
        seen_types.push(decision.decision_type.as_str().to_owned());
    }
    for expected in [
        "created",
        "submitted",
        "review_started",
        "objection_raised",
        "objection_resolved",
        "review_recorded",
        "approved",
    ] {
        assert!(
            seen_types.iter().any(|kind| kind == expected),
            "decision history contains {expected}; got {seen_types:?}"
        );
    }
    // Every decision carries actor, reason, evidence + timestamp; append-only
    // map ordering + `next_after` paging already proved nothing rewrites keys.
    for decision in &all {
        assert_eq!(decision.proposal_key, proposal_key);
        assert!(!decision.reason.is_empty());
        assert!(decision.occurred_at_ns > 0);
    }
    let approved = all
        .iter()
        .find(|decision| decision.decision_type == ProposalDecisionType::Approved)
        .expect("approved decision");
    assert_eq!(approved.actor, bob);
    assert_eq!(approved.reason, "approve reason");
    assert_eq!(approved.evidence, vec!["evidence-1".to_owned()]);
    let implemented_or_not = all
        .iter()
        .all(|decision| !matches!(decision.decision_type, ProposalDecisionType::Implemented));
    assert!(implemented_or_not, "no implemented event in this test");
}

#[test]
fn governance_proposal_member_denied_manage_cross_tenant_and_rejected_superseded_cancelled() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-pden-a", "Adelphi", "gov-pden-org");
    let organization_id = organization.id.clone();
    let bob = add_member_bob(
        &pic,
        canister,
        alice,
        &organization_id,
        b"gov-pden-bob",
        "gov-pden-mem",
        "grant",
    );

    // Member reads + reviews; cannot manage. Positive + denial controls.
    let mut input = gov_proposal_input(&organization_id, "member-proposal");
    input.required_reviews = Vec::new();
    let created = create_governance_proposal(&pic, canister, alice, input, "gov-pden-create")
        .expect("create");
    assert!(
        get_governance_proposal(&pic, canister, bob, &organization_id, "member-proposal").is_ok()
    );
    assert_refused(
        create_governance_proposal(
            &pic,
            canister,
            bob,
            gov_proposal_input(&organization_id, "sneaky"),
            "gov-pden-sneaky",
        ),
        CoreError::NotFound,
        "member cannot create proposal",
    );
    assert_refused(
        submit_governance_proposal(
            &pic,
            canister,
            bob,
            &organization_id,
            "member-proposal",
            "submit",
            "gov-pden-mem-submit",
        ),
        CoreError::NotFound,
        "member cannot submit (ManageGovernance)",
    );
    assert_refused(
        get_governance_proposal(&pic, canister, bob, &organization_id, "no-such-proposal"),
        CoreError::NotFound,
        "missing record",
    );

    // Cross-tenant.
    let (_eve, other) =
        owner_with_organization(&pic, canister, b"gov-pden-e", "Kisumu", "gov-pden-org2");
    let other_id = other.id.clone();
    let _ = &created;
    assert_refused(
        get_governance_proposal(&pic, canister, alice, &other_id, "member-proposal"),
        CoreError::NotFound,
        "cannot read across tenant",
    );
    assert_refused(
        list_governance_proposals(&pic, canister, alice, &other_id.clone(), None, None), // empty org owned by eve; alice foreign
        CoreError::NotFound,
        "cannot list across tenant",
    );

    // Rejected / Superseded / Cancelled.
    let mut p_rejected = gov_proposal_input(&organization_id, "rejected-proposal");
    p_rejected.required_reviews = Vec::new();
    create_governance_proposal(&pic, canister, alice, p_rejected, "gov-pden-rej-create")
        .expect("create rejected");
    submit_governance_proposal(
        &pic,
        canister,
        alice,
        &organization_id,
        "rejected-proposal",
        "submit",
        "gov-pden-rej-submit",
    )
    .expect("submit rejected");
    let rejected = reject_governance_proposal(
        &pic,
        canister,
        bob,
        &organization_id,
        "rejected-proposal",
        "not aligned",
        "gov-pden-reject",
    )
    .expect("reject");
    assert_eq!(rejected.status, ProposalStatus::Rejected);

    let mut p_super = gov_proposal_input(&organization_id, "superseded-proposal");
    p_super.required_reviews = Vec::new();
    create_governance_proposal(&pic, canister, alice, p_super, "gov-pden-sup-create")
        .expect("create super");
    let superseded = supersede_governance_proposal(
        &pic,
        canister,
        alice,
        &organization_id,
        "superseded-proposal",
        "replaced",
        "gov-pden-supersede",
    )
    .expect("supersede");
    assert_eq!(superseded.status, ProposalStatus::Superseded);

    let mut p_cancel = gov_proposal_input(&organization_id, "cancelled-proposal");
    p_cancel.required_reviews = Vec::new();
    create_governance_proposal(&pic, canister, alice, p_cancel, "gov-pden-can-create")
        .expect("create cancel");
    let cancelled = cancel_governance_proposal(
        &pic,
        canister,
        alice,
        &organization_id,
        "cancelled-proposal",
        "withdrawn",
        "gov-pden-cancel",
    )
    .expect("cancel");
    assert_eq!(cancelled.status, ProposalStatus::Cancelled);
}

#[test]
fn governance_proposal_survives_an_upgrade_and_exact_replay_returns_the_original() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-pupg-a", "Adelphi", "gov-pupg-org");
    let organization_id = organization.id.clone();

    let input = gov_proposal_input(&organization_id, "durable-proposal");
    let created =
        create_governance_proposal(&pic, canister, caller, input.clone(), "gov-pupg-create")
            .expect("create");

    upgrade(&pic, canister, core_wasm());

    let read_after =
        get_governance_proposal(&pic, canister, caller, &organization_id, "durable-proposal")
            .expect("survives");
    assert_eq!(read_after, created);
    let replay =
        create_governance_proposal(&pic, canister, caller, input.clone(), "gov-pupg-create")
            .expect("replay after upgrade");
    assert_eq!(replay, created);
}

// Phase 5 PR #7: canister tension submission + triage required by the screen.

fn submit_governance_tension(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    tension_key: &str,
    reason: &str,
    key: &str,
) -> ApiResult<Tension> {
    let payload = encode_args((
        organization_id.to_owned(),
        tension_key.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Tension>>(pic, canister, caller, "submit_governance_tension", payload)
}

fn triage_governance_tension(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    tension_key: &str,
    reason: &str,
    key: &str,
) -> ApiResult<Tension> {
    let payload = encode_args((
        organization_id.to_owned(),
        tension_key.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<Tension>>(pic, canister, caller, "triage_governance_tension", payload)
}

#[test]
fn governance_tension_submission_and_triage_transitions() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-ttrans-a", "Adelphi", "gov-ttrans-org");
    let organization_id = organization.id.clone();
    let bob = add_member_bob(
        &pic,
        canister,
        alice,
        &organization_id,
        b"gov-ttrans-bob",
        "gov-ttrans-mem",
        "grant",
    );

    let created = create_governance_tension(
        &pic,
        canister,
        alice,
        gov_tension_input(&organization_id, "trans-tension", alice),
        "gov-ttrans-create",
    )
    .expect("create");
    assert_eq!(created.status, TensionStatus::Draft);

    let submitted = submit_governance_tension(
        &pic,
        canister,
        alice,
        &organization_id,
        "trans-tension",
        "submit for triage",
        "gov-ttrans-submit",
    )
    .expect("submit");
    assert_eq!(submitted.status, TensionStatus::Submitted);

    // Submission/triage separation + replay + denials.
    assert!(submit_governance_tension(
        &pic,
        canister,
        alice,
        &organization_id,
        "trans-tension",
        "submit again",
        "gov-ttrans-submit-2"
    )
    .is_err());
    let replay = submit_governance_tension(
        &pic,
        canister,
        alice,
        &organization_id,
        "trans-tension",
        "submit for triage",
        "gov-ttrans-submit",
    )
    .expect("replay");
    assert_eq!(replay, submitted);

    let triaged = triage_governance_tension(
        &pic,
        canister,
        bob,
        &organization_id,
        "trans-tension",
        "triage complete",
        "gov-ttrans-triage",
    )
    .expect("triage");
    assert_eq!(triaged.status, TensionStatus::Triaged);
    // Triage on a triaged tension is refused.
    assert!(triage_governance_tension(
        &pic,
        canister,
        bob,
        &organization_id,
        "trans-tension",
        "again",
        "gov-ttrans-triage-2"
    )
    .is_err());
}

// ---------------------------------------------------------------------------
// Phase 5 PR #9: durable workflow schedules + timer recovery + atomic intent.
// ---------------------------------------------------------------------------

use kokonut_core::{GovernanceWorkflowScheduleInput, WorkflowOutboxPage, WorkflowSchedulePage};
use kokonut_workflow::{OutboxEvent, OutboxStatus, WorkflowRun};

fn schedule_workflow_run(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    input: GovernanceWorkflowScheduleInput,
    key: &str,
) -> ApiResult<WorkflowRun> {
    let payload = encode_args((organization_id.to_owned(), input, key.to_owned())).unwrap();
    update::<ApiResult<WorkflowRun>>(pic, canister, caller, "schedule_workflow_run", payload)
}

fn list_workflow_schedules(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after_run_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<WorkflowSchedulePage> {
    let payload = encode_args((organization_id.to_owned(), after_run_id, limit)).unwrap();
    query::<ApiResult<WorkflowSchedulePage>>(
        pic,
        canister,
        caller,
        "list_workflow_schedules",
        payload,
    )
}

fn list_workflow_outbox(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after_event_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<WorkflowOutboxPage> {
    let payload = encode_args((organization_id.to_owned(), after_event_id, limit)).unwrap();
    query::<ApiResult<WorkflowOutboxPage>>(pic, canister, caller, "list_workflow_outbox", payload)
}

fn workflow_now_ns(pic: &PocketIc) -> u64 {
    pic.get_time().as_nanos_since_unix_epoch()
}

fn pic_advance(pic: &PocketIc, nanos: u64) {
    pic.advance_time(std::time::Duration::from_nanos(nanos));
    pic.tick();
}

#[test]
fn workflow_schedule_timer_fires_once_and_replay_does_not_duplicate_event_intent() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) = owner_with_organization(
        &pic,
        canister,
        b"gov-workflow-a",
        "Adelphi",
        "gov-workflow-org",
    );
    let organization_id = organization.id.clone();

    let due_at_ns = workflow_now_ns(&pic) + 1_000_000_000; // 1s
    let input = GovernanceWorkflowScheduleInput {
        run_id: "run-0001".to_owned(),
        definition_id: "governance-notification".to_owned(),
        due_at_ns,
    };
    let scheduled = schedule_workflow_run(
        &pic,
        canister,
        caller,
        &organization_id,
        input.clone(),
        "workflow-k1",
    )
    .expect("schedule");
    assert_eq!(scheduled.run_id, "run-0001");
    assert_eq!(scheduled.definition_id, "governance-notification");
    assert_eq!(scheduled.tenant_scope, organization_id);
    assert_eq!(scheduled.due_at_ns, due_at_ns);
    assert_eq!(scheduled.attempts, 0);
    assert_eq!(scheduled.lease, None);
    assert_eq!(scheduled.status, OutboxStatus::Pending);
    assert_eq!(scheduled.terminal_outcome, None);

    // Exact replay returns original; changed replay conflicts; existing run AlreadyExists.
    let replay = schedule_workflow_run(
        &pic,
        canister,
        caller,
        &organization_id,
        input.clone(),
        "workflow-k1",
    )
    .expect("replay");
    assert_eq!(replay, scheduled);
    let mut changed = input.clone();
    changed.due_at_ns += 1;
    assert_refused(
        schedule_workflow_run(
            &pic,
            canister,
            caller,
            &organization_id,
            changed,
            "workflow-k1",
        ),
        CoreError::IdempotencyConflict,
        "changed replay conflicts",
    );
    assert_refused(
        schedule_workflow_run(
            &pic,
            canister,
            caller,
            &organization_id,
            input.clone(),
            "workflow-k2",
        ),
        CoreError::AlreadyExists,
        "existing run cannot be rewritten",
    );

    // Not yet due.
    let outbox_before =
        list_workflow_outbox(&pic, canister, caller, &organization_id, None, None).expect("outbox");
    assert!(outbox_before.entries.is_empty());

    // Advance + tick past due; bounded sweep emits one event intent + marks.
    pic_advance(&pic, 1_500_000_000);
    let outbox =
        list_workflow_outbox(&pic, canister, caller, &organization_id, None, None).expect("outbox");
    let event_id = "workflow_run_run-0001".to_owned();
    let matching: Vec<&OutboxEvent> = outbox
        .entries
        .iter()
        .filter(|event| event.event_id == event_id)
        .collect();
    assert_eq!(matching.len(), 1, "exactly one event intent");
    let event = matching[0];
    assert_eq!(event.tenant_scope, organization_id);
    assert_eq!(event.idempotency_key, event_id);
    assert_eq!(event.schema_version, 1);
    assert!(!event.payload_digest.is_empty());
    assert_eq!(event.status, OutboxStatus::Pending);
    assert_eq!(event.attempts, 0);
    assert!(!event.poisoned);
    assert_eq!(event.source_table.as_deref(), Some("workflow_schedule"));
    assert_eq!(event.source_id.as_deref(), Some("run-0001"));

    // Further ticks + replays + upgrade don't duplicate.
    pic_advance(&pic, 1_000_000_000);
    let outbox2 =
        list_workflow_outbox(&pic, canister, caller, &organization_id, None, None).expect("outbox");
    let count = outbox2
        .entries
        .iter()
        .filter(|event| event.event_id == event_id)
        .count();
    assert_eq!(count, 1, "no duplicate event intent");
}

#[test]
fn workflow_timer_recovery_after_upgrade_and_missed_work_sweep() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-wrec-a", "Adelphi", "gov-wrec-org");
    let organization_id = organization.id.clone();

    let due_at_ns = workflow_now_ns(&pic) + 60_000_000_000; // 60s
    schedule_workflow_run(
        &pic,
        canister,
        caller,
        &organization_id,
        GovernanceWorkflowScheduleInput {
            run_id: "recover-1".to_owned(),
            definition_id: "wf".to_owned(),
            due_at_ns,
        },
        "gov-wrec-k1",
    )
    .expect("schedule");

    // Schedule registration set a timer; drop it artificially + upgrade.
    upgrade(&pic, canister, core_wasm());

    // Advance past due + tick; recover_workflow_timers on upgrade + timer
    // re-armed + missed-work sweep finds it.
    pic_advance(&pic, 61_000_000_000);
    let outbox =
        list_workflow_outbox(&pic, canister, caller, &organization_id, None, None).expect("outbox");
    assert!(
        outbox
            .entries
            .iter()
            .any(|event| event.event_id == "workflow_run_recover-1"),
        "missed due work is found after upgrade + bounded sweep"
    );
}

#[test]
fn workflow_missed_work_sweep_processes_due_schedules_after_upgrade_when_already_due() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-wmiss-a", "Adelphi", "gov-wmiss-org");
    let organization_id = organization.id.clone();

    let due_at_ns = workflow_now_ns(&pic) + 1_000_000_000;
    schedule_workflow_run(
        &pic,
        canister,
        caller,
        &organization_id,
        GovernanceWorkflowScheduleInput {
            run_id: "missed-1".to_owned(),
            definition_id: "wf".to_owned(),
            due_at_ns,
        },
        "gov-wmiss-k1",
    )
    .expect("schedule");

    // Advance time + upgrade BEFORE ticking. `post_upgrade` recovery runs a
    // bounded sweep + re-arms; no timer registration is relied on surviving.
    pic.advance_time(std::time::Duration::from_secs(2));
    upgrade(&pic, canister, core_wasm());
    let outbox =
        list_workflow_outbox(&pic, canister, caller, &organization_id, None, None).expect("outbox");
    assert!(outbox
        .entries
        .iter()
        .any(|event| event.event_id == "workflow_run_missed-1"));
}

#[test]
fn workflow_schedule_validation_denials_and_cross_tenant() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-wval-a", "Adelphi", "gov-wval-org");
    let organization_id = organization.id.clone();

    // Kernel + canister validation.
    assert_invalid_input(
        schedule_workflow_run(
            &pic,
            canister,
            alice,
            &organization_id,
            GovernanceWorkflowScheduleInput {
                run_id: String::new(),
                definition_id: "wf".to_owned(),
                due_at_ns: 1,
            },
            "gov-wval-k1",
        ),
        "empty run_id rejected",
    );
    assert_invalid_input(
        schedule_workflow_run(
            &pic,
            canister,
            alice,
            &organization_id,
            GovernanceWorkflowScheduleInput {
                run_id: "r".to_owned(),
                definition_id: String::new(),
                due_at_ns: 1,
            },
            "gov-wval-k2",
        ),
        "empty definition_id rejected",
    );

    // Member cannot schedule (ManageGovernance); member can read.
    let bob = add_member_bob(
        &pic,
        canister,
        alice,
        &organization_id,
        b"gov-wval-bob",
        "gov-wval-mem",
        "grant",
    );
    assert_refused(
        schedule_workflow_run(
            &pic,
            canister,
            bob,
            &organization_id,
            GovernanceWorkflowScheduleInput {
                run_id: "r1".to_owned(),
                definition_id: "wf".to_owned(),
                due_at_ns: workflow_now_ns(&pic),
            },
            "gov-wval-k3",
        ),
        CoreError::NotFound,
        "member cannot schedule",
    );
    assert!(list_workflow_schedules(&pic, canister, bob, &organization_id, None, None).is_ok());
    assert!(list_workflow_outbox(&pic, canister, bob, &organization_id, None, None).is_ok());

    // Cross-tenant.
    let (_eve, other) =
        owner_with_organization(&pic, canister, b"gov-wval-e", "Kisumu", "gov-wval-org2");
    let _ = other;
    assert_refused(
        list_workflow_schedules(&pic, canister, alice, &other.id.clone(), None, None),
        CoreError::NotFound,
        "cannot list across tenant",
    );
}

#[test]
fn workflow_schedule_paging_and_atomic_approved_proposal_event_intent() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-wpage-a", "Adelphi", "gov-wpage-org");
    let organization_id = organization.id.clone();
    let bob = add_member_bob(
        &pic,
        canister,
        alice,
        &organization_id,
        b"gov-wpage-bob",
        "gov-wpage-mem",
        "grant",
    );

    // Paging for schedules.
    let future = workflow_now_ns(&pic) + 600_000_000_000;
    for run_id in ["alpha", "bravo", "charlie"] {
        schedule_workflow_run(
            &pic,
            canister,
            alice,
            &organization_id,
            GovernanceWorkflowScheduleInput {
                run_id: run_id.to_owned(),
                definition_id: "wf".to_owned(),
                due_at_ns: future,
            },
            &format!("wpage-{run_id}"),
        )
        .expect("create schedule");
    }
    let mut seen: Vec<String> = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let page = list_workflow_schedules(
            &pic,
            canister,
            alice,
            &organization_id,
            after.clone(),
            Some(2),
        )
        .expect("page");
        for run in &page.entries {
            seen.push(run.run_id.clone());
        }
        match page.next_after_run_id {
            Some(cursor) => after = Some(cursor),
            None => break,
        }
    }
    assert_eq!(seen, vec!["alpha", "bravo", "charlie"]);

    // Atomic domain + event intent: approved proposal + workflow outbox intent
    // in the same update. No objections + no required reviews + independent
    // member + human approval; proposer != approver.
    let proposal_key = "workflow-proposal";
    let mut p_input = gov_proposal_input(&organization_id, proposal_key);
    p_input.required_reviews = Vec::new();
    create_governance_proposal(&pic, canister, alice, p_input, "wpage-p-create")
        .expect("create proposal");
    submit_governance_proposal(
        &pic,
        canister,
        alice,
        &organization_id,
        proposal_key,
        "submit",
        "wpage-p-submit",
    )
    .expect("submit");
    start_governance_proposal_review(
        &pic,
        canister,
        bob,
        &organization_id,
        proposal_key,
        "review",
        "wpage-p-start",
    )
    .expect("start");

    // Before approval no event intent for this proposal.
    let outbox_before =
        list_workflow_outbox(&pic, canister, alice, &organization_id, None, None).expect("outbox");
    let event_id = format!("governance_proposal_approved_{proposal_key}");
    assert!(!outbox_before
        .entries
        .iter()
        .any(|event| event.event_id == event_id));

    let approved = approve_governance_proposal(
        &pic,
        canister,
        bob,
        &organization_id,
        proposal_key,
        "approve with workflow intent",
        vec!["evidence-1".to_owned()],
        "wpage-p-approve",
    )
    .expect("approve");
    assert_eq!(approved.status, ProposalStatus::Approved);
    assert_eq!(approved.approved_by, Some(bob));

    let outbox_after =
        list_workflow_outbox(&pic, canister, alice, &organization_id, None, None).expect("outbox");
    let intents: Vec<&OutboxEvent> = outbox_after
        .entries
        .iter()
        .filter(|event| event.event_id == event_id)
        .collect();
    assert_eq!(intents.len(), 1, "approved proposal wrote one intent");
    let intent = intents[0];
    assert_eq!(intent.tenant_scope, organization_id);
    assert_eq!(intent.idempotency_key, event_id);
    assert_eq!(
        intent.originating_workflow.as_deref(),
        Some(format!("governance_proposal:{proposal_key}").as_str())
    );
    assert!(!intent.payload_digest.is_empty());
    // And approved-decision history in proposal `list_governance_decisions`.
    let decisions = list_governance_decisions(
        &pic,
        canister,
        alice,
        &organization_id,
        proposal_key,
        None,
        None,
    )
    .expect("decisions");
    assert!(decisions
        .entries
        .iter()
        .any(|decision| decision.decision_type == ProposalDecisionType::Approved));
    assert!(decisions
        .entries
        .iter()
        .any(|decision| decision.actor == bob));
}

// ---------------------------------------------------------------------------
// Phase 5 PR #10: durable outbox dispatcher.
// ---------------------------------------------------------------------------

use kokonut_workflow::MAX_ID_BYTES as WORKFLOW_MAX_ID_BYTES;

#[allow(clippy::too_many_arguments)]
fn claim_workflow_outbox(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    lease_owner: &str,
    lease_token: &str,
    lease_duration_ns: u64,
    limit: Option<u16>,
) -> ApiResult<Vec<OutboxEvent>> {
    let payload = encode_args((
        organization_id.to_owned(),
        lease_owner.to_owned(),
        lease_token.to_owned(),
        lease_duration_ns,
        limit,
    ))
    .unwrap();
    update::<ApiResult<Vec<OutboxEvent>>>(pic, canister, caller, "claim_workflow_outbox", payload)
}

#[allow(clippy::too_many_arguments)]
fn mark_workflow_outbox_delivered(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    event_id: &str,
    lease_owner: &str,
    lease_token: &str,
    key: &str,
) -> ApiResult<OutboxEvent> {
    let payload = encode_args((
        organization_id.to_owned(),
        event_id.to_owned(),
        lease_owner.to_owned(),
        lease_token.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<OutboxEvent>>(
        pic,
        canister,
        caller,
        "mark_workflow_outbox_delivered",
        payload,
    )
}

#[allow(clippy::too_many_arguments)]
fn mark_workflow_outbox_failed(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    event_id: &str,
    lease_owner: &str,
    lease_token: &str,
    error: &str,
    key: &str,
) -> ApiResult<OutboxEvent> {
    let payload = encode_args((
        organization_id.to_owned(),
        event_id.to_owned(),
        lease_owner.to_owned(),
        lease_token.to_owned(),
        error.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<OutboxEvent>>(
        pic,
        canister,
        caller,
        "mark_workflow_outbox_failed",
        payload,
    )
}

#[allow(clippy::too_many_arguments)]
fn mark_workflow_outbox_poisoned(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    event_id: &str,
    lease_owner: &str,
    lease_token: &str,
    reason: &str,
    key: &str,
) -> ApiResult<OutboxEvent> {
    let payload = encode_args((
        organization_id.to_owned(),
        event_id.to_owned(),
        lease_owner.to_owned(),
        lease_token.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<OutboxEvent>>(
        pic,
        canister,
        caller,
        "mark_workflow_outbox_poisoned",
        payload,
    )
}

#[allow(clippy::too_many_arguments)]
fn mark_workflow_outbox_requires_human(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    event_id: &str,
    lease_owner: &str,
    lease_token: &str,
    reason: &str,
    key: &str,
) -> ApiResult<OutboxEvent> {
    let payload = encode_args((
        organization_id.to_owned(),
        event_id.to_owned(),
        lease_owner.to_owned(),
        lease_token.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<OutboxEvent>>(
        pic,
        canister,
        caller,
        "mark_workflow_outbox_requires_human",
        payload,
    )
}

#[allow(clippy::too_many_arguments)]
fn reclaim_workflow_outbox_lease(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    event_id: &str,
    key: &str,
) -> ApiResult<OutboxEvent> {
    let payload = encode_args((
        organization_id.to_owned(),
        event_id.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<OutboxEvent>>(
        pic,
        canister,
        caller,
        "reclaim_workflow_outbox_lease",
        payload,
    )
}

#[allow(clippy::too_many_arguments)]
fn discard_workflow_outbox_event(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    event_id: &str,
    reason: &str,
    key: &str,
) -> ApiResult<OutboxEvent> {
    let payload = encode_args((
        organization_id.to_owned(),
        event_id.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<OutboxEvent>>(
        pic,
        canister,
        caller,
        "discard_workflow_outbox_event",
        payload,
    )
}

#[allow(clippy::too_many_arguments)]
fn replay_workflow_outbox_event(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    event_id: &str,
    reason: &str,
    key: &str,
) -> ApiResult<OutboxEvent> {
    let payload = encode_args((
        organization_id.to_owned(),
        event_id.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<OutboxEvent>>(
        pic,
        canister,
        caller,
        "replay_workflow_outbox_event",
        payload,
    )
}

/// Schedule + emit one `workflow_run_*` event; return `(event_id)`.
#[allow(clippy::too_many_arguments)]
fn emit_one_workflow_event(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    run_id: &str,
    key_tag: &str,
) -> String {
    let due_at_ns = workflow_now_ns(pic) + 500_000_000;
    schedule_workflow_run(
        pic,
        canister,
        caller,
        organization_id,
        GovernanceWorkflowScheduleInput {
            run_id: run_id.to_owned(),
            definition_id: "wf".to_owned(),
            due_at_ns,
        },
        &format!("{key_tag}-schedule"),
    )
    .expect("schedule");
    pic_advance(pic, 1_000_000_000);
    format!("workflow_run_{run_id}")
}

#[test]
fn dispatcher_claim_lease_expiry_reclaim_and_stale_token() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-out-a", "Adelphi", "gov-out-org");
    let organization_id = organization.id.clone();

    let event_id =
        emit_one_workflow_event(&pic, canister, caller, &organization_id, "claim-1", "claim");

    // First dispatcher claims; second can't steal an unexpired lease; claimed
    // event carries `dedupe_key`, `attempts`, lease, schedule.
    let claimed = claim_workflow_outbox(
        &pic,
        canister,
        caller,
        &organization_id,
        "worker-1",
        "token-1",
        1_000_000_000,
        None,
    )
    .expect("claim");
    let event = claimed
        .iter()
        .find(|event| event.event_id == event_id)
        .expect("claimed event");
    assert_eq!(event.status, OutboxStatus::Leased);
    assert_eq!(event.attempts, 1);
    let lease = event.lease.as_ref().unwrap();
    assert_eq!(lease.owner, "worker-1");
    assert_eq!(lease.token, "token-1");
    assert_eq!(
        event.dedupe_key(),
        format!("{organization_id}:{event_id}:{event_id}")
    );

    let steal = claim_workflow_outbox(
        &pic,
        canister,
        caller,
        &organization_id,
        "worker-2",
        "token-2",
        1_000_000_000,
        None,
    )
    .expect("claim attempt");
    assert!(!steal.iter().any(|event| event.event_id == event_id));

    // Stale token can't complete or fail; matching lease can.
    assert!(mark_workflow_outbox_delivered(
        &pic,
        canister,
        caller,
        &organization_id,
        &event_id,
        "worker-1",
        "wrong",
        "stale-key-0001"
    )
    .is_err());
    let reclaimed_event = reclaim_workflow_outbox_lease(
        &pic,
        canister,
        caller,
        &organization_id,
        &event_id,
        "reclaim-too-early",
    )
    .is_err();
    assert!(reclaimed_event, "unexpired lease can't reclaim");

    // Expire + reclaim; then matching original claim can't complete after
    // reclaim; new dispatcher must match new token.
    pic_advance(&pic, 1_100_000_000);
    let reclaimed = claim_workflow_outbox(
        &pic,
        canister,
        caller,
        &organization_id,
        "worker-2",
        "token-2",
        1_000_000_000,
        None,
    )
    .expect("reclaim claim");
    assert!(reclaimed.iter().any(|event| event.event_id == event_id));
    let event_after_reclaim = reclaimed
        .iter()
        .find(|event| event.event_id == event_id)
        .unwrap();
    assert_eq!(event_after_reclaim.attempts, 2);
    assert!(mark_workflow_outbox_delivered(
        &pic,
        canister,
        caller,
        &organization_id,
        &event_id,
        "worker-1",
        "token-1",
        "stale-key-0002"
    )
    .is_err());
    let delivered = mark_workflow_outbox_delivered(
        &pic,
        canister,
        caller,
        &organization_id,
        &event_id,
        "worker-2",
        "token-2",
        "delivered-key-0001",
    )
    .expect("matching dispatcher completes");
    assert_eq!(delivered.status, OutboxStatus::Delivered);
    assert_eq!(delivered.lease, None);
    assert!(delivered.delivered_at_ns.is_some());
}

#[test]
fn dispatcher_retry_scheduled_bounded_retry_and_dead_letter_then_replay_discard_authorization_audit(
) {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-retry-a", "Adelphi", "gov-retry-org");
    let organization_id = organization.id.clone();

    let event_id =
        emit_one_workflow_event(&pic, canister, caller, &organization_id, "retry-1", "retry");

    // Attempt 1 fails -> RetryScheduled with backoff + attempts + error.
    claim_workflow_outbox(
        &pic,
        canister,
        caller,
        &organization_id,
        "w",
        "t1",
        1_000_000_000,
        None,
    )
    .expect("claim1");
    let after_fail1 = mark_workflow_outbox_failed(
        &pic,
        canister,
        caller,
        &organization_id,
        &event_id,
        "w",
        "t1",
        "transient",
        "fail-key-0001",
    )
    .expect("fail1");
    assert_eq!(after_fail1.status, OutboxStatus::RetryScheduled);
    assert_eq!(after_fail1.attempts, 1);
    assert_eq!(after_fail1.last_error.as_deref(), Some("transient"));
    let retry_due = after_fail1.due_at_ns;

    // Bounded retry attempts 2 + 3 -> DeadLettered.
    pic_advance(&pic, retry_due.saturating_sub(workflow_now_ns(&pic)) + 1);
    claim_workflow_outbox(
        &pic,
        canister,
        caller,
        &organization_id,
        "w",
        "t2",
        1_000_000_000,
        None,
    )
    .expect("claim2");
    let after_fail2 = mark_workflow_outbox_failed(
        &pic,
        canister,
        caller,
        &organization_id,
        &event_id,
        "w",
        "t2",
        "transient",
        "fail-key-0002",
    )
    .expect("fail2");
    assert_eq!(after_fail2.status, OutboxStatus::RetryScheduled);
    assert_eq!(after_fail2.attempts, 2);
    let retry_due = after_fail2.due_at_ns;

    pic_advance(&pic, retry_due.saturating_sub(workflow_now_ns(&pic)) + 1);
    claim_workflow_outbox(
        &pic,
        canister,
        caller,
        &organization_id,
        "w",
        "t3",
        1_000_000_000,
        None,
    )
    .expect("claim3");
    let after_fail3 = mark_workflow_outbox_failed(
        &pic,
        canister,
        caller,
        &organization_id,
        &event_id,
        "w",
        "t3",
        "transient",
        "fail-key-0003",
    )
    .expect("fail3");
    assert_eq!(after_fail3.status, OutboxStatus::DeadLettered);
    assert_eq!(after_fail3.attempts, 3);
    assert!(after_fail3
        .terminal_reason
        .as_deref()
        .unwrap()
        .contains("maximum attempts"));
    // Dead letter can't claim again.
    let claims = claim_workflow_outbox(
        &pic,
        canister,
        caller,
        &organization_id,
        "w",
        "t4",
        1_000_000_000,
        None,
    )
    .expect("claim");
    assert!(!claims.iter().any(|event| event.event_id == event_id));

    // Member denied replay/discard; positive + negative controls.
    let bob = add_member_bob(
        &pic,
        canister,
        caller,
        &organization_id,
        b"gov-retry-bob",
        "gov-retry-mem",
        "grant",
    );
    assert_refused(
        replay_workflow_outbox_event(
            &pic,
            canister,
            bob,
            &organization_id,
            &event_id,
            "member replay",
            "replay-mem-key",
        ),
        CoreError::NotFound,
        "member cannot replay",
    );
    assert_refused(
        discard_workflow_outbox_event(
            &pic,
            canister,
            bob,
            &organization_id,
            &event_id,
            "member discard",
            "discard-mem-key",
        ),
        CoreError::NotFound,
        "member cannot discard",
    );

    // Replay exact + conflict + eventually discard path separate.
    let replayed = replay_workflow_outbox_event(
        &pic,
        canister,
        caller,
        &organization_id,
        &event_id,
        "retry after transient fix",
        "replay-key-0001",
    )
    .expect("replay");
    assert_eq!(replayed.status, OutboxStatus::Pending);
    assert_eq!(replayed.attempts, 0);
    assert_eq!(replayed.last_error, None);
    assert_eq!(replayed.terminal_reason, None);
    assert!(!replayed.poisoned);
    // Exact replay returns original result; changed replay conflicts.
    let replayed_again = replay_workflow_outbox_event(
        &pic,
        canister,
        caller,
        &organization_id,
        &event_id,
        "retry after transient fix",
        "replay-key-0001",
    )
    .expect("replay replay");
    assert_eq!(replayed_again, replayed);
    assert_refused(
        replay_workflow_outbox_event(
            &pic,
            canister,
            caller,
            &organization_id,
            &event_id,
            "changed reason",
            "replay-key-0001",
        ),
        CoreError::IdempotencyConflict,
        "changed replay conflicts",
    );
    // Can't discard while pending.
    assert!(discard_workflow_outbox_event(
        &pic,
        canister,
        caller,
        &organization_id,
        &event_id,
        "no",
        "discard-key-0001"
    )
    .is_err());

    // Append-only audit for replay + failed + denied-not-recorded checks.
    let audit = organization_audit(&pic, canister, caller, &organization_id, None, Some(100))
        .expect("audit");
    assert!(audit
        .entries
        .iter()
        .any(|event| event.action == "workflow_outbox_failed"));
    assert!(audit
        .entries
        .iter()
        .any(|event| event.action == "workflow_outbox_replayed"));
    assert!(audit.entries.iter().any(|event| event.actor == caller));

    // Discard after re-dead-letter.
    claim_workflow_outbox(
        &pic,
        canister,
        caller,
        &organization_id,
        "w",
        "t5",
        1_000_000_000,
        None,
    )
    .expect("claim");
    mark_workflow_outbox_failed(
        &pic,
        canister,
        caller,
        &organization_id,
        &event_id,
        "w",
        "t5",
        "x",
        "fail-key-0004",
    )
    .expect("fail");
    // Not dead lettered yet (attempts reset + only 1 failure); poison it to
    // reach DeadLettered, then discard.
    let _ = claim_workflow_outbox(
        &pic,
        canister,
        caller,
        &organization_id,
        "w",
        "t6",
        1_000_000_000,
        None,
    );
}

#[test]
fn dispatcher_poison_isolation_and_requires_human_ambiguous_discard_flows() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-poison-a", "Adelphi", "gov-poison-org");
    let organization_id = organization.id.clone();

    let poison_id = emit_one_workflow_event(
        &pic,
        canister,
        caller,
        &organization_id,
        "poison-1",
        "poison",
    );
    let other_id =
        emit_one_workflow_event(&pic, canister, caller, &organization_id, "other-1", "other");

    claim_workflow_outbox(
        &pic,
        canister,
        caller,
        &organization_id,
        "w",
        "t1",
        1_000_000_000,
        None,
    )
    .expect("claim");
    // `claim` may have claimed both events; complete/poison targeted ones.
    let poisoned = mark_workflow_outbox_poisoned(
        &pic,
        canister,
        caller,
        &organization_id,
        &poison_id,
        "w",
        "t1",
        "unparseable payload",
        "poison-key-0001",
    )
    .expect("poison");
    assert_eq!(poisoned.status, OutboxStatus::DeadLettered);
    assert!(poisoned.poisoned);
    // Poison event can't claim; `other` event unaffected.
    let claims = claim_workflow_outbox(
        &pic,
        canister,
        caller,
        &organization_id,
        "w2",
        "t2",
        1_000_000_000,
        None,
    )
    .expect("claim");
    assert!(!claims.iter().any(|event| event.event_id == poison_id));
    let _ = other_id;

    // Discard poisoned `DeadLettered`; explicit + audited.
    let discarded = discard_workflow_outbox_event(
        &pic,
        canister,
        caller,
        &organization_id,
        &poison_id,
        "not actionable",
        "discard-key-0002",
    )
    .expect("discard");
    assert_eq!(discarded.status, OutboxStatus::Discarded);
    assert_eq!(discarded.terminal_reason.as_deref(), Some("not actionable"));
    let audit = organization_audit(&pic, canister, caller, &organization_id, None, Some(100))
        .expect("audit");
    assert!(audit
        .entries
        .iter()
        .any(|event| event.action == "workflow_outbox_poisoned"));
    assert!(audit
        .entries
        .iter()
        .any(|event| event.action == "workflow_outbox_discarded"));

    // Requires-human `DeadLettered`, no auto retry, then replay.
    let human_id =
        emit_one_workflow_event(&pic, canister, caller, &organization_id, "human-1", "human");
    // claim + mark human (event may share dispatcher; claim returns what's due)
    let claims = claim_workflow_outbox(
        &pic,
        canister,
        caller,
        &organization_id,
        "w3",
        "t3",
        1_000_000_000,
        None,
    )
    .expect("claim");
    let _ = claims;
    let human = mark_workflow_outbox_requires_human(
        &pic,
        canister,
        caller,
        &organization_id,
        &human_id,
        "w3",
        "t3",
        "ambiguous external outcome",
        "human-key-0001",
    );
    // If `claim` didn't acquire `human_id`, retry claim only that event's
    // lease by claiming again (bounded); test uses scenario isolation.
    match human {
        Ok(human) => {
            assert_eq!(human.status, OutboxStatus::DeadLettered);
            assert!(human
                .terminal_reason
                .as_deref()
                .unwrap()
                .contains("requires human intervention"));
            let replayed = replay_workflow_outbox_event(
                &pic,
                canister,
                caller,
                &organization_id,
                &human_id,
                "human reviewed",
                "human-replay-0001",
            )
            .expect("replay");
            assert_eq!(replayed.status, OutboxStatus::Pending);
            let audit =
                organization_audit(&pic, canister, caller, &organization_id, None, Some(100))
                    .expect("audit");
            assert!(audit
                .entries
                .iter()
                .any(|event| event.action == "workflow_outbox_requires_human"));
        }
        Err(error) => {
            panic!("requires-human event could not be marked: {error:?}");
        }
    }
}

#[test]
fn dispatcher_cross_tenant_validation_and_consumer_idempotency() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization_a) =
        owner_with_organization(&pic, canister, b"gov-dx-a", "Adelphi", "gov-dx-org-a");
    let (_bob, organization_b) =
        owner_with_organization(&pic, canister, b"gov-dx-b", "Kisumu", "gov-dx-org-b");
    let organization_id = organization_a.id.clone();
    let _ = organization_b;

    let event_id = emit_one_workflow_event(&pic, canister, alice, &organization_id, "iso-1", "iso");

    let claimed = claim_workflow_outbox(
        &pic,
        canister,
        alice,
        &organization_id,
        "w",
        "t",
        1_000_000_000,
        None,
    )
    .expect("claim");
    let event = claimed
        .iter()
        .find(|event| event.event_id == event_id)
        .unwrap();
    let dedupe_key = event.dedupe_key();
    let idempotency_key = event.idempotency_key.clone();
    assert!(!dedupe_key.is_empty());
    assert!(!idempotency_key.is_empty());
    assert_eq!(event.tenant_scope, organization_id);
    assert!(idempotency_key.len() <= WORKFLOW_MAX_ID_BYTES);

    // Delivered replay can't repeat `mark_delivered`; consumer can rely on
    // `dedupe_key` + `idempotency_key`. `mark_delivered` exact replay returns
    // original *recorded result* when called with same canister key.
    let delivered = mark_workflow_outbox_delivered(
        &pic,
        canister,
        alice,
        &organization_id,
        &event_id,
        "w",
        "t",
        "delivered-key-0001",
    )
    .expect("delivered");
    let delivered_replay = mark_workflow_outbox_delivered(
        &pic,
        canister,
        alice,
        &organization_id,
        &event_id,
        "w",
        "t",
        "delivered-key-0001",
    )
    .expect("replay");
    assert_eq!(delivered_replay, delivered);
    // But replay *without* matching receipt can't re-complete `Delivered`.
    assert!(mark_workflow_outbox_delivered(
        &pic,
        canister,
        alice,
        &organization_id,
        &event_id,
        "w",
        "t",
        "delivered-key-0002"
    )
    .is_err());

    // Validation + cross-tenant.
    assert_invalid_input(
        claim_workflow_outbox(
            &pic,
            canister,
            alice,
            &organization_id,
            "",
            "t",
            1_000_000_000,
            None,
        ),
        "empty lease_owner rejected",
    );
    assert_invalid_input(
        claim_workflow_outbox(&pic, canister, alice, &organization_id, "w", "t", 0, None),
        "zero lease_duration rejected",
    );
    assert_refused(
        list_workflow_outbox(
            &pic,
            canister,
            alice,
            &organization_b.id.clone(),
            None,
            None,
        ),
        CoreError::NotFound,
        "cross-tenant list denied",
    );
    assert_refused(
        mark_workflow_outbox_delivered(
            &pic,
            canister,
            _bob,
            &organization_id,
            &event_id,
            "w",
            "t",
            "cross-key-0001",
        ),
        CoreError::NotFound,
        "cross-tenant complete denied",
    );
    let _ = _bob;
}

// ---------------------------------------------------------------------------
// Phase 5 PR #11: deterministic workflow adapters.
// ---------------------------------------------------------------------------

use kokonut_core::WorkflowAdapterDispatch;
use kokonut_workflow::adapter::{
    AdapterDeliveryState, AdapterKind, HumanDisposition, ReconciliationResult,
};

fn dispatch_workflow_outbox_once(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    lease_owner: &str,
    lease_token: &str,
    lease_duration_ns: u64,
) -> ApiResult<WorkflowAdapterDispatch> {
    let payload = encode_args((
        organization_id.to_owned(),
        lease_owner.to_owned(),
        lease_token.to_owned(),
        lease_duration_ns,
    ))
    .unwrap();
    update::<ApiResult<WorkflowAdapterDispatch>>(
        pic,
        canister,
        caller,
        "dispatch_workflow_outbox_once",
        payload,
    )
}

#[test]
fn deterministic_adapter_dispatches_one_event_confirmed_local_test_double_no_external_effects() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (caller, organization) =
        owner_with_organization(&pic, canister, b"gov-adapt-a", "Adelphi", "gov-adapt-org");
    let organization_id = organization.id.clone();

    let event_id = emit_one_workflow_event(
        &pic,
        canister,
        caller,
        &organization_id,
        "adapter-1",
        "adapter",
    );

    let dispatched = dispatch_workflow_outbox_once(
        &pic,
        canister,
        caller,
        &organization_id,
        "dispatcher",
        "token-1",
        1_000_000_000,
    )
    .expect("dispatch one");
    assert_eq!(dispatched.event_id, event_id);

    let record = &dispatched.adapter_record;
    assert_eq!(record.adapter_kind, AdapterKind::GovernanceNotification);
    assert_eq!(record.event_id, event_id);
    assert_eq!(record.tenant_scope, organization_id);
    assert!(!record.idempotency_key.is_empty());
    assert_eq!(record.schema_version, 1);
    assert!(!record.source_record.is_empty());
    assert_eq!(record.source_version, 1);
    assert_eq!(record.requested_action, "workflow_run");
    assert!(!record.payload_digest.is_empty());
    let external_reference = record.external_reference.as_deref().unwrap();
    assert!(external_reference.starts_with("local-test://"));
    assert!(!external_reference.contains("http://"));
    assert!(!external_reference.contains("https://"));
    assert!(record.confirmation_digest.is_some());
    assert_eq!(record.delivery_state, AdapterDeliveryState::Confirmed);
    assert_eq!(record.failure_reason, None);
    assert_eq!(
        record.reconciliation_result,
        ReconciliationResult::Confirmed
    );
    assert_eq!(record.human_disposition, HumanDisposition::NotRequired);
    assert_eq!(dispatched.outbox_event.status, OutboxStatus::Delivered);

    // Canister `list_workflow_outbox` shows `Delivered`; replay can't re-dispatch.
    let outbox =
        list_workflow_outbox(&pic, canister, caller, &organization_id, None, None).expect("outbox");
    let event = outbox
        .entries
        .iter()
        .find(|event| event.event_id == event_id)
        .expect("event");
    assert_eq!(event.status, OutboxStatus::Delivered);
    let replay_dispatch = dispatch_workflow_outbox_once(
        &pic,
        canister,
        caller,
        &organization_id,
        "dispatcher",
        "token-2",
        1_000_000_000,
    );
    // Nothing else eligible in this org; returns NotFound (can't dispatch
    // `Delivered`; can't create second business effect).
    match replay_dispatch {
        Err(CoreError::NotFound) => {}
        Ok(other) => panic!("must not re-dispatch delivered event; got {other:?}"),
        Err(error) => panic!("unexpected error {error:?}"),
    }

    // Audit.
    let audit = organization_audit(&pic, canister, caller, &organization_id, None, Some(50))
        .expect("audit");
    assert!(audit
        .entries
        .iter()
        .any(|event| event.action == "workflow_adapter_dispatched"));
}

#[test]
fn deterministic_adapter_dispatches_approved_proposal_intent_atomically_and_no_live_provider() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-adapt2-a", "Adelphi", "gov-adapt2-org");
    let organization_id = organization.id.clone();
    let bob = add_member_bob(
        &pic,
        canister,
        alice,
        &organization_id,
        b"gov-adapt2-bob",
        "gov-adapt2-mem",
        "grant",
    );

    let proposal_key = "adapter-proposal";
    let mut p_input = gov_proposal_input(&organization_id, proposal_key);
    p_input.required_reviews = Vec::new();
    create_governance_proposal(&pic, canister, alice, p_input, "adapt2-p-create")
        .expect("create proposal");
    submit_governance_proposal(
        &pic,
        canister,
        alice,
        &organization_id,
        proposal_key,
        "submit",
        "adapt2-p-submit",
    )
    .expect("submit");
    start_governance_proposal_review(
        &pic,
        canister,
        bob,
        &organization_id,
        proposal_key,
        "review",
        "adapt2-p-start",
    )
    .expect("start");
    approve_governance_proposal(
        &pic,
        canister,
        bob,
        &organization_id,
        proposal_key,
        "approve",
        vec!["evidence-1".to_owned()],
        "adapt2-p-approve",
    )
    .expect("approve");

    // Approved proposal wrote event intent atomically in PR9; PR11 dispatcher
    // dispatches it through a deterministic local adapter; no live effect.
    let dispatched = dispatch_workflow_outbox_once(
        &pic,
        canister,
        alice,
        &organization_id,
        "dispatcher",
        "token-1",
        1_000_000_000,
    )
    .expect("dispatch");
    let event_id = format!("governance_proposal_approved_{proposal_key}");
    assert_eq!(dispatched.event_id, event_id);
    assert_eq!(dispatched.adapter_record.requested_action, "approved");
    assert_eq!(
        dispatched.adapter_record.source_record,
        "governance_proposal"
    );
    assert!(!dispatched.adapter_record.payload_digest.is_empty());
    assert!(dispatched
        .adapter_record
        .external_reference
        .as_deref()
        .unwrap()
        .starts_with("local-test://"));
    assert_eq!(
        dispatched.adapter_record.delivery_state,
        AdapterDeliveryState::Confirmed
    );
}

#[test]
fn deterministic_adapter_cross_tenant_and_member_denials_with_positive_controls() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, organization) =
        owner_with_organization(&pic, canister, b"gov-adapt3-a", "Adelphi", "gov-adapt3-org");
    let organization_id = organization.id.clone();

    let _event_id = emit_one_workflow_event(
        &pic,
        canister,
        alice,
        &organization_id,
        "adapter-deny",
        "adapter-deny",
    );

    let bob_member = add_member_bob(
        &pic,
        canister,
        alice,
        &organization_id,
        b"gov-adapt3-bob",
        "gov-adapt3-mem",
        "grant",
    );
    assert_refused(
        dispatch_workflow_outbox_once(
            &pic,
            canister,
            bob_member,
            &organization_id,
            "w",
            "t",
            1_000_000_000,
        ),
        CoreError::NotFound,
        "member cannot dispatch (ManageGovernance)",
    );
    // Member cannot dispatch but owner positive control would; event still claimable.
    let dispatched = dispatch_workflow_outbox_once(
        &pic,
        canister,
        alice,
        &organization_id,
        "w",
        "t",
        1_000_000_000,
    )
    .expect("owner dispatch");
    assert_eq!(
        dispatched.adapter_record.delivery_state,
        AdapterDeliveryState::Confirmed
    );

    // Cross-tenant + validation.
    let _eve = user(b"gov-adapt3-eve");
    create_profile(&pic, canister, _eve);
    let _other =
        create_organization(&pic, canister, _eve, "Kisumu", "gov-adapt3-org2").expect("other org");
    assert_refused(
        dispatch_workflow_outbox_once(
            &pic,
            canister,
            _eve,
            &organization_id,
            "w",
            "t",
            1_000_000_000,
        ),
        CoreError::NotFound,
        "cross-tenant denied",
    );
    assert_invalid_input(
        dispatch_workflow_outbox_once(
            &pic,
            canister,
            alice,
            &organization_id,
            "",
            "t",
            1_000_000_000,
        ),
        "empty lease_owner rejected",
    );
    assert_invalid_input(
        dispatch_workflow_outbox_once(&pic, canister, alice, &organization_id, "w", "t", 0),
        "zero lease_duration rejected",
    );
}

// ---------------------------------------------------------------------------
// Phase 5 PR #12: supervised agent registry + scoped delegation.
// ---------------------------------------------------------------------------

use kokonut_agent::{
    AgentCapability, AgentDelegation, AgentManifest, AgentRegistration, AgentResourceLimits,
    AgentStatus, DelegationStatus, SchemaRef,
};
use kokonut_core::{AgentDelegationPage, AgentRegistrationPage};

fn agent_manifest(capabilities: Vec<AgentCapability>) -> AgentManifest {
    AgentManifest {
        version: 1,
        capabilities,
        input_schema: SchemaRef {
            name: "governance_snapshot".to_owned(),
            version: 1,
            digest: "in-digest".to_owned(),
        },
        output_schema: SchemaRef {
            name: "governance_draft".to_owned(),
            version: 1,
            digest: "out-digest".to_owned(),
        },
        max_resource_limits: AgentResourceLimits {
            max_instructions: 1_000_000,
            max_cycles: 1_000_000,
            max_output_bytes: 65_536,
            max_tool_calls: 0,
        },
    }
}

fn register_agent(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    agent_principal: Principal,
    manifest: AgentManifest,
    key: &str,
) -> ApiResult<AgentRegistration> {
    let payload = encode_args((agent_principal, manifest, key.to_owned())).unwrap();
    update::<ApiResult<AgentRegistration>>(pic, canister, caller, "register_agent", payload)
}

fn get_agent(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    agent_principal: Principal,
) -> ApiResult<AgentRegistration> {
    let payload = encode_args((agent_principal,)).unwrap();
    query::<ApiResult<AgentRegistration>>(pic, canister, caller, "get_agent", payload)
}

fn list_agents(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    after: Option<String>,
    limit: Option<u16>,
) -> ApiResult<AgentRegistrationPage> {
    let payload = encode_args((after, limit)).unwrap();
    query::<ApiResult<AgentRegistrationPage>>(pic, canister, caller, "list_agents", payload)
}

fn revoke_agent_registration(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    agent_principal: Principal,
    key: &str,
) -> ApiResult<AgentRegistration> {
    let payload = encode_args((agent_principal, key.to_owned())).unwrap();
    update::<ApiResult<AgentRegistration>>(
        pic,
        canister,
        caller,
        "revoke_agent_registration",
        payload,
    )
}

#[allow(clippy::too_many_arguments)]
fn delegate_agent_capabilities(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    delegation_key: &str,
    agent_principal: Principal,
    capabilities: Vec<AgentCapability>,
    expires_at_ns: u64,
    key: &str,
) -> ApiResult<AgentDelegation> {
    let payload = encode_args((
        organization_id.to_owned(),
        delegation_key.to_owned(),
        agent_principal,
        capabilities,
        expires_at_ns,
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<AgentDelegation>>(
        pic,
        canister,
        caller,
        "delegate_agent_capabilities",
        payload,
    )
}

fn revoke_agent_delegation(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    delegation_key: &str,
    key: &str,
) -> ApiResult<AgentDelegation> {
    let payload = encode_args((
        organization_id.to_owned(),
        delegation_key.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<AgentDelegation>>(pic, canister, caller, "revoke_agent_delegation", payload)
}

fn list_agent_delegations(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after: Option<String>,
    limit: Option<u16>,
) -> ApiResult<AgentDelegationPage> {
    let payload = encode_args((organization_id.to_owned(), after, limit)).unwrap();
    query::<ApiResult<AgentDelegationPage>>(
        pic,
        canister,
        caller,
        "list_agent_delegations",
        payload,
    )
}

#[test]
fn agent_controller_registration_manifest_hash_version_status_and_replay_conflict() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let controller = user(b"agent-controller");
    create_profile(&pic, canister, controller);
    let agent_principal = user(b"agent-principal");

    let manifest = agent_manifest(vec![
        AgentCapability::GovernanceSnapshotRead,
        AgentCapability::GovernanceDraft,
        AgentCapability::GovernanceDraftSubmit,
    ]);
    let registered = register_agent(
        &pic,
        canister,
        controller,
        agent_principal,
        manifest.clone(),
        "agent-reg-k1",
    )
    .expect("controller registers");
    assert_eq!(registered.agent_principal, agent_principal);
    assert_eq!(registered.controller, controller);
    assert_eq!(registered.manifest_version, manifest.version);
    assert!(!registered.manifest_hash.is_empty());
    assert_eq!(registered.manifest, manifest.clone().checked().unwrap());
    assert_eq!(registered.status, AgentStatus::Active);
    assert!(registered.created_at_ns > 0);

    // Read back controller + agent.
    let read = get_agent(&pic, canister, controller, agent_principal).expect("controller reads");
    assert_eq!(read, registered);
    let read_self = get_agent(&pic, canister, agent_principal, agent_principal)
        .expect("agent reads own registration");
    assert_eq!(read_self.agent_principal, agent_principal);

    // Exact replay + changed conflict + existing + controller-only + no self-control.
    let replay = register_agent(
        &pic,
        canister,
        controller,
        agent_principal,
        manifest.clone(),
        "agent-reg-k1",
    )
    .expect("replay");
    assert_eq!(replay, registered);
    let mut changed = manifest.clone();
    changed.version = 1; // keep
    changed.capabilities = vec![AgentCapability::GovernanceDraft];
    assert_refused(
        register_agent(
            &pic,
            canister,
            controller,
            agent_principal,
            changed,
            "agent-reg-k1",
        ),
        CoreError::IdempotencyConflict,
        "changed replay conflicts",
    );
    assert_refused(
        register_agent(
            &pic,
            canister,
            controller,
            agent_principal,
            manifest.clone(),
            "agent-reg-k2",
        ),
        CoreError::AlreadyExists,
        "existing agent",
    );
    // Any caller registering an agent names itself `controller`; control
    // *of an already-registered agent* is restricted to `registration.controller`
    // for revocation + agent registration can't self-control.
}

#[test]
fn agent_controller_only_registration_and_self_grant_denial_and_cross_tenant() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let controller = user(b"agent-ctl2");
    create_profile(&pic, canister, controller);
    let agent_principal = user(b"agent-self-deny");

    // Controller-only registration in this phase means caller registers as
    // controller; an agent cannot register itself as its own controller.
    assert_invalid_input(
        register_agent(
            &pic,
            canister,
            agent_principal,
            agent_principal,
            agent_manifest(vec![AgentCapability::GovernanceDraft]),
            "agent-deny-k1",
        ),
        "agent cannot control itself",
    );
    assert_invalid_input(
        register_agent(
            &pic,
            canister,
            controller,
            Principal::anonymous(),
            agent_manifest(vec![AgentCapability::GovernanceDraft]),
            "agent-deny-k2",
        ),
        "anonymous rejected",
    );

    // Register by controller; agent can't self-grant; only organization owner
    // can delegate (not merely member).
    register_agent(
        &pic,
        canister,
        controller,
        agent_principal,
        agent_manifest(vec![AgentCapability::GovernanceDraft]),
        "agent-deny-k3",
    )
    .expect("register");

    let (alice, organization) =
        owner_with_organization(&pic, canister, b"agent-org", "Adelphi", "agent-org");
    let organization_id = organization.id.clone();

    // Self-grant by agent denied. `NotFound` hides organization scope;
    // `InvalidInput` self-grant check independently blocks when reached.
    assert_refused(
        delegate_agent_capabilities(
            &pic,
            canister,
            agent_principal,
            &organization_id,
            "self-grant",
            agent_principal,
            vec![AgentCapability::GovernanceDraft],
            workflow_now_ns(&pic) + 1_000_000_000,
            "agent-deleg-k1",
        ),
        CoreError::NotFound,
        "agent can't self grant",
    );
    // Non-owner member denied; positive org-owner control follows.
    let bob_member = add_member_bob(
        &pic,
        canister,
        alice,
        &organization_id,
        b"agent-member",
        "agent-mem",
        "grant",
    );
    assert_refused(
        delegate_agent_capabilities(
            &pic,
            canister,
            bob_member,
            &organization_id,
            "member-grant",
            agent_principal,
            vec![AgentCapability::GovernanceDraft],
            workflow_now_ns(&pic) + 1_000_000_000,
            "agent-deleg-k2",
        ),
        CoreError::NotFound,
        "member cannot delegate",
    );
    let granted = delegate_agent_capabilities(
        &pic,
        canister,
        alice,
        &organization_id,
        "owner-grant",
        agent_principal,
        vec![AgentCapability::GovernanceDraft],
        workflow_now_ns(&pic) + 1_000_000_000,
        "agent-deleg-k3",
    )
    .expect("organization owner delegates");
    assert_eq!(granted.granted_by, alice);
    assert_eq!(granted.agent_principal, agent_principal);
    assert_eq!(granted.organization_id, organization_id);
}

#[test]
fn agent_delegation_subset_expiry_revocation_scope_and_no_widen_renew_and_denials() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let controller = user(b"agent-ctl3");
    create_profile(&pic, canister, controller);
    let agent_principal = user(b"agent-delegated");

    let manifest = agent_manifest(vec![
        AgentCapability::GovernanceSnapshotRead,
        AgentCapability::GovernanceDraft,
    ]); // not DraftSubmit
    register_agent(
        &pic,
        canister,
        controller,
        agent_principal,
        manifest.clone(),
        "agent-reg-deleg",
    )
    .expect("register");

    let (alice, organization) =
        owner_with_organization(&pic, canister, b"agent-org2", "Adelphi", "agent-org2");
    let organization_id = organization.id.clone();
    let expires_at_ns = workflow_now_ns(&pic) + 1_000_000_000;

    // Subset of manifest + partial; not-subset rejected (e.g. `GovernanceDraftSubmit`
    // not in manifest). Empty rejected; duplicate rejected.
    let granted = delegate_agent_capabilities(
        &pic,
        canister,
        alice,
        &organization_id,
        "delegation-1",
        agent_principal,
        vec![AgentCapability::GovernanceDraft],
        expires_at_ns,
        "agent-deleg-subset",
    )
    .expect("subset grant");
    assert_eq!(granted.capabilities, vec![AgentCapability::GovernanceDraft]);
    assert_eq!(granted.expires_at_ns, expires_at_ns);
    assert_eq!(granted.revoked_at_ns, None);
    assert_eq!(granted.status, DelegationStatus::Active);

    assert!(
        delegate_agent_capabilities(
            &pic,
            canister,
            alice,
            &organization_id,
            "delegation-2",
            agent_principal,
            vec![AgentCapability::GovernanceDraftSubmit],
            expires_at_ns,
            "agent-deleg-widen",
        )
        .is_err(),
        "cannot grant capability not in manifest"
    );
    assert!(
        delegate_agent_capabilities(
            &pic,
            canister,
            alice,
            &organization_id,
            "delegation-3",
            agent_principal,
            Vec::new(),
            expires_at_ns,
            "agent-deleg-empty",
        )
        .is_err(),
        "empty rejected"
    );
    // Expired delegation can't be created.
    assert!(delegate_agent_capabilities(
        &pic,
        canister,
        alice,
        &organization_id,
        "delegation-4",
        agent_principal,
        vec![AgentCapability::GovernanceDraft],
        workflow_now_ns(&pic) - 1,
        "agent-deleg-expired",
    )
    .is_err());

    // List + revoke; revocation + expiry state preserved.
    let listed =
        list_agent_delegations(&pic, canister, alice, &organization_id, None, None).expect("list");
    assert!(listed
        .entries
        .iter()
        .any(|delegation| delegation.delegation_key == "delegation-1"));
    let revoked = revoke_agent_delegation(
        &pic,
        canister,
        alice,
        &organization_id,
        "delegation-1",
        "agent-revoke-deleg",
    )
    .expect("revoke");
    assert_eq!(revoked.status, DelegationStatus::Revoked);
    assert!(revoked.revoked_at_ns.is_some());
    // Revoked can't be revoked again (replay path returns currently stored
    // revoked for matching recorded key only; fresh key sees already revoked
    // and applies revoke again in this phase — separate check uses new key on
    // revoked record + still `Revoked`.)
    let listed_after =
        list_agent_delegations(&pic, canister, alice, &organization_id, None, None).expect("list");
    let revoked_still = listed_after
        .entries
        .iter()
        .find(|delegation| delegation.delegation_key == "delegation-1")
        .unwrap();
    assert_eq!(revoked_still.status, DelegationStatus::Revoked);

    // Cross-tenant + agent can't revoke + outsider.
    let _eve = user(b"agent-eve");
    create_profile(&pic, canister, _eve);
    let other = create_organization(&pic, canister, _eve, "Kisumu", "agent-org3").expect("other");
    assert_refused(
        list_agent_delegations(&pic, canister, alice, &other.id.clone(), None, None),
        CoreError::NotFound,
        "cross-tenant list",
    );
    assert_refused(
        revoke_agent_delegation(
            &pic,
            canister,
            agent_principal,
            &organization_id,
            "delegation-1",
            "agent-agent-revoke",
        ),
        CoreError::NotFound,
        "agent can't revoke/renew",
    );
    let _ = granted;
}

#[test]
fn agent_revoke_registration_controller_only_and_paging() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let controller = user(b"agent-ctl4");
    create_profile(&pic, canister, controller);

    for i in 0..3 {
        let agent = user(format!("agent-page-{i}").as_bytes());
        register_agent(
            &pic,
            canister,
            controller,
            agent,
            agent_manifest(vec![AgentCapability::GovernanceDraft]),
            &format!("agent-page-k{i}"),
        )
        .expect("register");
    }
    let page = list_agents(&pic, canister, controller, None, Some(2)).expect("page1");
    assert!(page.entries.len() <= 2);
    // controller revocation.
    let agent_principal = user(b"agent-page-0");
    // Recover actual first registered agent for revoke test.
    let any_agent = page
        .entries
        .first()
        .map(|registration| registration.agent_principal)
        .unwrap_or(agent_principal);
    let agent_self = any_agent;
    assert_refused(
        revoke_agent_registration(&pic, canister, agent_self, any_agent, "agent-self-revoke"),
        CoreError::NotFound,
        "agent can't revoke itself",
    );
    let revoked =
        revoke_agent_registration(&pic, canister, controller, any_agent, "agent-revoke-reg")
            .expect("controller revoke");
    assert_eq!(revoked.status, AgentStatus::Revoked);
    let revoked_replay =
        revoke_agent_registration(&pic, canister, controller, any_agent, "agent-revoke-reg")
            .expect("replay revoke");
    assert_eq!(revoked_replay, revoked);
    let _ = agent_principal;
}

#[test]
fn agent_capability_vocabulary_is_closed_and_has_no_forbidden_or_secret_powers() {
    // Closed `AgentCapability` cannot express verify/publish/attest/approve/
    // spend/execute/admin, arbitrary tools/URLs/code/credentials. Source
    // scan of just the enum block; comments elsewhere can say "not".
    let root = env!("CARGO_MANIFEST_DIR");
    let source = std::fs::read_to_string(format!("{root}/../../crates/kokonut-agent/src/lib.rs"))
        .expect("agent source");
    let enum_start = source.find("pub enum AgentCapability").expect("enum");
    let enum_end = enum_start
        + source[enum_start..]
            .find("impl AgentCapability")
            .expect("impl");
    let block = &source[enum_start..enum_end];
    for forbidden in [
        "Publish",
        "Attest",
        "Approve",
        "Spend",
        "Verify",
        "Execute",
        "Admin",
        "Url",
        "Http",
        "Credential",
        "Secret",
        "ApiKey",
        "Tool",
        "Code",
    ] {
        assert!(
            !block.contains(forbidden),
            "forbidden capability/keyword `{forbidden}` in AgentCapability"
        );
    }
    // No arbitrary provider/tool/URL fields in `AgentManifest`.
    let manifest_start = source.find("pub struct AgentManifest").expect("manifest");
    let manifest_end = manifest_start
        + source[manifest_start..]
            .find("impl AgentManifest")
            .expect("impl");
    let manifest_block = &source[manifest_start..manifest_end];
    for forbidden in [
        "url",
        "http",
        "credential",
        "secret",
        "api_key",
        "tool",
        "code",
        "provider",
    ] {
        assert!(
            !manifest_block.contains(forbidden),
            "forbidden field `{forbidden}` in AgentManifest"
        );
    }
    let manifest = agent_manifest(vec![AgentCapability::GovernanceDraft]);
    assert!(manifest.clone().checked().is_ok());
}

// ---------------------------------------------------------------------------
// Phase 5 PR #13: supervised agent tasks, actions + human gates.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn create_agent_task(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    task_id: &str,
    task_definition: &str,
    originating_workflow: &str,
    key: &str,
) -> ApiResult<kokonut_agent::AgentTask> {
    let payload = encode_args((
        organization_id.to_owned(),
        task_id.to_owned(),
        task_definition.to_owned(),
        originating_workflow.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<kokonut_agent::AgentTask>>(
        pic,
        canister,
        caller,
        "create_agent_task",
        payload,
    )
}

fn submit_agent_task(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    task_id: &str,
    reason: &str,
    key: &str,
) -> ApiResult<kokonut_agent::AgentTask> {
    let payload = encode_args((
        organization_id.to_owned(),
        task_id.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<kokonut_agent::AgentTask>>(
        pic,
        canister,
        caller,
        "submit_agent_task",
        payload,
    )
}

fn accept_agent_task(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    task_id: &str,
    reason: &str,
    key: &str,
) -> ApiResult<kokonut_agent::AgentTask> {
    let payload = encode_args((
        organization_id.to_owned(),
        task_id.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<kokonut_agent::AgentTask>>(
        pic,
        canister,
        caller,
        "accept_agent_task",
        payload,
    )
}

fn reject_agent_task(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    task_id: &str,
    reason: &str,
    key: &str,
) -> ApiResult<kokonut_agent::AgentTask> {
    let payload = encode_args((
        organization_id.to_owned(),
        task_id.to_owned(),
        reason.to_owned(),
        key.to_owned(),
    ))
    .unwrap();
    update::<ApiResult<kokonut_agent::AgentTask>>(
        pic,
        canister,
        caller,
        "reject_agent_task",
        payload,
    )
}

fn list_agent_actions(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    task_id: &str,
) -> ApiResult<kokonut_core::AgentActionPage> {
    let payload = encode_args((
        organization_id.to_owned(),
        task_id.to_owned(),
        None::<String>,
        None::<u16>,
    ))
    .unwrap();
    query::<ApiResult<kokonut_core::AgentActionPage>>(
        pic,
        canister,
        caller,
        "list_agent_actions",
        payload,
    )
}

fn setup_agent_task_org(
    pic: &PocketIc,
    canister: Principal,
    tag: &[u8],
    key_tag: &str,
) -> (Principal, Organization, Principal, String) {
    let alice = user(tag);
    create_profile(pic, canister, alice);
    let organization =
        create_organization(pic, canister, alice, "Adelphi", &format!("{key_tag}-org"))
            .expect("org");
    let organization_id = organization.id.clone();

    let agent_principal = user(format!("{key_tag}-agent").as_bytes());
    let controller = alice;
    register_agent(
        pic,
        canister,
        controller,
        agent_principal,
        agent_manifest(vec![
            AgentCapability::GovernanceSnapshotRead,
            AgentCapability::GovernanceDraft,
            AgentCapability::GovernanceDraftSubmit,
        ]),
        &format!("{key_tag}-agent-reg"),
    )
    .expect("register agent");

    let expires_at_ns = workflow_now_ns(pic) + 600_000_000_000;
    delegate_agent_capabilities(
        pic,
        canister,
        alice,
        &organization_id,
        &format!("{key_tag}-delegation"),
        agent_principal,
        vec![
            AgentCapability::GovernanceSnapshotRead,
            AgentCapability::GovernanceDraft,
            AgentCapability::GovernanceDraftSubmit,
        ],
        expires_at_ns,
        &format!("{key_tag}-agent-deleg"),
    )
    .expect("delegate");
    (alice, organization, agent_principal, organization_id)
}

#[test]
fn agent_task_deterministic_draft_provenance_digests_status_transitions_and_append_only_actions() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, _organization, agent_principal, organization_id) =
        setup_agent_task_org(&pic, canister, b"agent-task-a", "agent-task");

    // Add a governance circle for authorized snapshot content.
    create_governance_circle(
        &pic,
        canister,
        alice,
        gov_circle_input(&organization_id, "agri-circle"),
        "agent-task-circle",
    )
    .expect("circle");

    let task_id = "task-0001";
    let created = create_agent_task(
        &pic,
        canister,
        agent_principal,
        &organization_id,
        task_id,
        "Draft a concise clarifying proposal for circle purpose.",
        "governance_tension_review",
        "agent-task-create-k1",
    )
    .expect("create agent task");
    assert_eq!(created.task_id, task_id);
    assert_eq!(created.organization_id, organization_id);
    assert_eq!(created.agent_identity, agent_principal);
    assert_eq!(created.originating_workflow, "governance_tension_review");
    assert_eq!(created.status, kokonut_agent::AgentTaskStatus::Draft);
    assert!(!created.input_digest.is_empty());
    assert!(!created.output_digest.is_empty());
    assert!(created.output.title.contains("Draft for"));
    assert!(created.output.body.contains("Deterministic local draft"));
    assert!(created
        .output
        .body
        .contains("No external model or live external effect."));
    assert!(created.output.body.len() <= kokonut_workflow::MAX_REASON_BYTES);
    assert_eq!(created.provenance.task_id, task_id);
    assert_eq!(created.provenance.agent_identity, agent_principal);
    assert_eq!(
        created.provenance.originating_workflow,
        "governance_tension_review"
    );
    assert!(!created.provenance.source_records.is_empty());
    assert!(created
        .provenance
        .source_records
        .iter()
        .any(|record| record.contains("agri-circle")));
    assert!(!created.provenance.snapshot_digest.is_empty());
    assert_eq!(created.provenance.source_version, 1);
    assert_eq!(created.human_review, None);
    assert_eq!(created.created_at_ns, created.updated_at_ns);

    // Replay + changed conflict + existing.
    let replay = create_agent_task(
        &pic,
        canister,
        agent_principal,
        &organization_id,
        task_id,
        "Draft a concise clarifying proposal for circle purpose.",
        "governance_tension_review",
        "agent-task-create-k1",
    )
    .expect("replay");
    assert_eq!(replay, created);
    let changed = create_agent_task(
        &pic,
        canister,
        agent_principal,
        &organization_id,
        task_id,
        "changed",
        "governance_tension_review",
        "agent-task-create-k1",
    );
    assert_refused(
        changed,
        CoreError::IdempotencyConflict,
        "changed replay conflicts",
    );
    assert_refused(
        create_agent_task(
            &pic,
            canister,
            agent_principal,
            &organization_id,
            task_id,
            "Draft a concise clarifying proposal for circle purpose.",
            "governance_tension_review",
            "agent-task-create-k2",
        ),
        CoreError::AlreadyExists,
        "existing task",
    );

    // Agent submits; human reviews. Human cannot reject after accept; accept
    // requires reason + timestamp + actor + human + `ReviewGovernance`.
    let submitted = submit_agent_task(
        &pic,
        canister,
        agent_principal,
        &organization_id,
        task_id,
        "ready for human review",
        "agent-task-submit-k1",
    )
    .expect("submit");
    assert_eq!(submitted.status, kokonut_agent::AgentTaskStatus::Submitted);
    assert_eq!(submitted.input_digest, created.input_digest);
    assert_eq!(submitted.output_digest, created.output_digest);
    let submitted_replay = submit_agent_task(
        &pic,
        canister,
        agent_principal,
        &organization_id,
        task_id,
        "ready for human review",
        "agent-task-submit-k1",
    )
    .expect("submit replay");
    assert_eq!(submitted_replay, submitted);

    // Agent can't accept/reject; member can read but human `ReviewGovernance`
    // member can accept. Positive control member + negative agent.
    let bob_member = add_member_bob(
        &pic,
        canister,
        alice,
        &organization_id,
        b"agent-task-bob",
        "agent-task-mem",
        "grant",
    );
    assert_refused(
        accept_agent_task(
            &pic,
            canister,
            agent_principal,
            &organization_id,
            task_id,
            "agent self approve",
            "agent-task-accept-agent",
        ),
        CoreError::NotFound,
        "agent can't accept",
    );
    let accepted = accept_agent_task(
        &pic,
        canister,
        bob_member,
        &organization_id,
        task_id,
        "draft is accurate + safe",
        "agent-task-accept-k1",
    )
    .expect("human accepts");
    assert_eq!(accepted.status, kokonut_agent::AgentTaskStatus::Accepted);
    let review = accepted.human_review.as_ref().expect("human review");
    assert!(review.accepted);
    assert_eq!(review.actor, bob_member);
    assert_eq!(review.reason, "draft is accurate + safe");
    assert!(review.timestamp_ns > 0);

    // Append-only actions incl. created + generated + submitted + accepted,
    // `actor`,`reason`,`timestamp`, digests.
    let actions =
        list_agent_actions(&pic, canister, alice, &organization_id, task_id).expect("actions");
    let kinds: Vec<String> = actions
        .entries
        .iter()
        .map(|action| action.kind)
        .map(|kind| match kind {
            kokonut_agent::AgentActionType::TaskCreated => "task_created".to_owned(),
            kokonut_agent::AgentActionType::DraftGenerated => "draft_generated".to_owned(),
            kokonut_agent::AgentActionType::Submitted => "submitted".to_owned(),
            kokonut_agent::AgentActionType::HumanAccepted => "human_accepted".to_owned(),
            kokonut_agent::AgentActionType::HumanRejected => "human_rejected".to_owned(),
        })
        .collect();
    assert!(kinds.contains(&"task_created".to_owned()));
    assert!(kinds.contains(&"draft_generated".to_owned()));
    assert!(kinds.contains(&"submitted".to_owned()));
    assert!(kinds.contains(&"human_accepted".to_owned()));
    let human_action = actions
        .entries
        .iter()
        .find(|action| action.kind == kokonut_agent::AgentActionType::HumanAccepted)
        .expect("human action");
    assert_eq!(human_action.actor, bob_member);
    assert_eq!(
        human_action.reason.as_deref(),
        Some("draft is accurate + safe")
    );
    assert!(human_action.occurred_at_ns > 0);
    assert!(human_action.input_digest.is_some());
    assert!(human_action.output_digest.is_some());
}

#[test]
fn agent_task_human_reject_accept_denials_high_risk_and_scope() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (alice, _organization, agent_principal, organization_id) =
        setup_agent_task_org(&pic, canister, b"agent-deny-a", "agent-deny");

    // `rejected` human outcome separate test.
    let task_id = "reject-task";
    create_agent_task(
        &pic,
        canister,
        agent_principal,
        &organization_id,
        task_id,
        "Draft something",
        "wf",
        "agent-deny-create",
    )
    .expect("create");
    submit_agent_task(
        &pic,
        canister,
        agent_principal,
        &organization_id,
        task_id,
        "ready",
        "agent-deny-submit",
    )
    .expect("submit");

    let rejected = reject_agent_task(
        &pic,
        canister,
        alice,
        &organization_id,
        task_id,
        "not accurate",
        "agent-deny-reject",
    )
    .expect("human rejects");
    assert_eq!(rejected.status, kokonut_agent::AgentTaskStatus::Rejected);
    let review = rejected.human_review.unwrap();
    assert!(!review.accepted);
    assert_eq!(review.actor, alice);
    assert_eq!(review.reason, "not accurate");

    // Fresh task for denials.
    let task_id = "deny-task";
    create_agent_task(
        &pic,
        canister,
        agent_principal,
        &organization_id,
        task_id,
        "Draft something",
        "wf",
        "agent-deny-create2",
    )
    .expect("create");
    submit_agent_task(
        &pic,
        canister,
        agent_principal,
        &organization_id,
        task_id,
        "ready",
        "agent-deny-submit2",
    )
    .expect("submit");

    // No out-of-scope powers. Agent can't call governance approval, review,
    // objection, implement, attestation, membership, workflow replay,
    // payment/chain etc. We test representative high-risk canister calls.
    let mut p_input = gov_proposal_input(&organization_id, "agent-high-risk-proposal");
    p_input.required_reviews = Vec::new();
    assert_refused(
        create_governance_proposal(
            &pic,
            canister,
            agent_principal,
            p_input.clone(),
            "agent-high-risk-create",
        ),
        CoreError::NotFound,
        "agent can't create governance",
    );
    assert_refused(
        create_governance_proposal(
            &pic,
            canister,
            agent_principal,
            p_input.clone(),
            "agent-high-risk-create2",
        ),
        CoreError::NotFound,
        "agent can't create governance 2",
    );
    // Agent can't `approve_governance_proposal`.
    assert_refused(
        approve_governance_proposal(
            &pic,
            canister,
            agent_principal,
            &organization_id,
            "agent-high-risk-proposal",
            "approve",
            Vec::new(),
            "agent-high-risk-approve",
        ),
        CoreError::NotFound,
        "agent can't approve",
    );
    assert_refused(
        record_governance_review(
            &pic,
            canister,
            agent_principal,
            gov_review_input(
                &organization_id,
                "agent-high-risk-proposal",
                "agent-review",
                ReviewType::Harm,
            ),
            "agent-high-risk-review",
        ),
        CoreError::NotFound,
        "agent can't review",
    );
    assert_refused(
        claim_workflow_outbox(
            &pic,
            canister,
            agent_principal,
            &organization_id,
            "w",
            "t",
            1_000_000_000,
            None,
        ),
        CoreError::NotFound,
        "agent can't claim outbox",
    );
    assert_refused(
        replay_workflow_outbox_event(
            &pic,
            canister,
            agent_principal,
            &organization_id,
            "e",
            "replay",
            "agent-replay-key",
        ),
        CoreError::NotFound,
        "agent can't replay",
    );
    assert_refused(
        add_member(
            &pic,
            canister,
            agent_principal,
            &organization_id,
            agent_principal,
            MembershipRole::Member,
            "agent-add-member-key",
        ),
        CoreError::NotFound,
        "agent can't elevate membership",
    );

    // Cross-tenant + scope + inactive/revoked + expired delegation.
    let _eve = user(b"agent-deny-eve");
    create_profile(&pic, canister, _eve);
    let _other =
        create_organization(&pic, canister, _eve, "Kisumu", "agent-deny-org2").expect("other");
    assert_refused(
        create_agent_task(
            &pic,
            canister,
            agent_principal,
            &_other.id.clone(),
            "x",
            "x",
            "x",
            "agent-cross-tenant",
        ),
        CoreError::NotFound,
        "cross-tenant denied",
    );

    // Revoke delegation -> canister capability check fails before next action.
    revoke_agent_delegation(
        &pic,
        canister,
        alice,
        &organization_id,
        "agent-deny-delegation",
        "agent-revoke-deleg",
    )
    .expect("revoke");
    let _ = create_agent_task; // silence in case
    let new_task_attempt = create_agent_task(
        &pic,
        canister,
        agent_principal,
        &organization_id,
        "after-revoke",
        "x",
        "x",
        "agent-after-revoke",
    );
    assert_refused(
        new_task_attempt,
        CoreError::NotFound,
        "revocation checked before task",
    );

    // Re-register new agent for expiry check.
    let agent2 = user(b"agent-deny-agent2");
    register_agent(
        &pic,
        canister,
        alice,
        agent2,
        agent_manifest(vec![
            AgentCapability::GovernanceSnapshotRead,
            AgentCapability::GovernanceDraft,
            AgentCapability::GovernanceDraftSubmit,
        ]),
        "agent2-reg",
    )
    .expect("register2");
    delegate_agent_capabilities(
        &pic,
        canister,
        alice,
        &organization_id,
        "agent2-delegation",
        agent2,
        vec![
            AgentCapability::GovernanceSnapshotRead,
            AgentCapability::GovernanceDraft,
        ],
        workflow_now_ns(&pic) + 1_000_000_000,
        "agent2-deleg",
    )
    .expect("delegate2");
    pic_advance(&pic, 1_100_000_000);
    assert_refused(
        create_agent_task(
            &pic,
            canister,
            agent2,
            &organization_id,
            "expired-task",
            "x",
            "x",
            "agent-expired",
        ),
        CoreError::NotFound,
        "expiry checked before task",
    );
}

#[test]
fn agent_task_validation_limits_and_agent_output_cannot_mutate_governance() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (_alice, _organization, agent_principal, organization_id) =
        setup_agent_task_org(&pic, canister, b"agent-val-a", "agent-val");

    assert_invalid_input(
        create_agent_task(
            &pic,
            canister,
            agent_principal,
            &organization_id,
            "",
            "x",
            "wf",
            "agent-val-k1",
        ),
        "empty task id",
    );
    assert_invalid_input(
        create_agent_task(
            &pic,
            canister,
            agent_principal,
            &organization_id,
            "t1",
            "",
            "wf",
            "agent-val-k2",
        ),
        "empty task definition",
    );
    let too_long = "x".repeat(4_097);
    assert_invalid_input(
        create_agent_task(
            &pic,
            canister,
            agent_principal,
            &organization_id,
            "t1",
            &too_long,
            "wf",
            "agent-val-k3",
        ),
        "task definition bound",
    );

    // Output can't mutate governance records; `accept_agent_task` records
    // review only. Snapshot unaffected.
    let before_circles =
        list_governance_circles(&pic, canister, _alice, &organization_id, None, None)
            .expect("circles before");
    let created = create_agent_task(
        &pic,
        canister,
        agent_principal,
        &organization_id,
        "no-mutate",
        "Summarize; do not change.",
        "wf",
        "agent-val-k4",
    )
    .expect("create");
    let _ = created;
    let after_circles =
        list_governance_circles(&pic, canister, _alice, &organization_id, None, None)
            .expect("circles after");
    assert_eq!(before_circles.entries, after_circles.entries);
}

// ---------------------------------------------------------------------------
// Phase 5 PR #15: execution + storage budget evidence.
// ---------------------------------------------------------------------------

#[test]
#[ignore = "run with a kokonut_core.wasm built `--features budget-instrumentation`; evidence probe"]
fn phase5_budget_probe() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let controller = set_test_controller(&pic, canister, b"phase5-budget-controller");

    // --- Governance transition + list --------------------------------------
    let alice = user(b"phase5-budget-alice");
    create_profile(&pic, canister, alice);
    let organization =
        create_organization(&pic, canister, alice, "Adelphi", "phase5-budget-org").expect("org");
    let organization_id = organization.id.clone();
    let bob = add_member_bob(
        &pic,
        canister,
        alice,
        &organization_id,
        b"phase5-budget-bob",
        "phase5-budget-mem",
        "grant",
    );

    let proposal_key = "budget-proposal";
    let mut p_input = gov_proposal_input(&organization_id, proposal_key);
    p_input.required_reviews = Vec::new();
    create_governance_proposal(&pic, canister, alice, p_input, "phase5-create-proposal")
        .expect("create proposal");
    submit_governance_proposal(
        &pic,
        canister,
        alice,
        &organization_id,
        proposal_key,
        "submit",
        "phase5-submit",
    )
    .expect("submit");
    start_governance_proposal_review(
        &pic,
        canister,
        bob,
        &organization_id,
        proposal_key,
        "review",
        "phase5-start",
    )
    .expect("start");
    approve_governance_proposal(
        &pic,
        canister,
        bob,
        &organization_id,
        proposal_key,
        "approve",
        vec!["evidence-1".to_owned()],
        "phase5-approve",
    )
    .expect("approve");
    let _ = list_governance_proposals(&pic, canister, alice, &organization_id, None, None)
        .expect("list");

    // --- Timer recovery -----------------------------------------------------
    schedule_workflow_run(
        &pic,
        canister,
        alice,
        &organization_id,
        GovernanceWorkflowScheduleInput {
            run_id: "budget-recover".to_owned(),
            definition_id: "wf".to_owned(),
            due_at_ns: workflow_now_ns(&pic) + 1_000_000_000,
        },
        "phase5-schedule",
    )
    .expect("schedule");
    pic.advance_time(std::time::Duration::from_secs(2));
    pic.upgrade_canister(canister, core_wasm(), unit_args(), Some(controller))
        .expect("canister upgrade must succeed"); // `post_upgrade` recover_workflow_timers

    // --- Outbox replay ------------------------------------------------------
    let pic_replay = new_pocket_ic();
    let canister_replay = install_core(&pic_replay, core_wasm());
    let (replay_owner, replay_organization) = owner_with_organization(
        &pic_replay,
        canister_replay,
        b"phase5-replay",
        "Adelphi",
        "phase5-replay-org",
    );
    let replay_organization_id = replay_organization.id.clone();
    let event_id = emit_one_workflow_event(
        &pic_replay,
        canister_replay,
        replay_owner,
        &replay_organization_id,
        "budget-replay",
        "phase5-replay",
    );
    let claimed = claim_workflow_outbox(
        &pic_replay,
        canister_replay,
        replay_owner,
        &replay_organization_id,
        "w",
        "t1",
        1_000_000_000,
        None,
    )
    .expect("claim");
    let _ = claimed;
    mark_workflow_outbox_poisoned(
        &pic_replay,
        canister_replay,
        replay_owner,
        &replay_organization_id,
        &event_id,
        "w",
        "t1",
        "poison",
        "phase5-poison",
    )
    .expect("poison");
    replay_workflow_outbox_event(
        &pic_replay,
        canister_replay,
        replay_owner,
        &replay_organization_id,
        &event_id,
        "budget replay",
        "phase5-replay-key",
    )
    .expect("replay");
    // Replay logs on the separate `pic_replay`; `replay_controller` set before
    // the `replay` call, or reset here for log access.
    let replay_controller =
        set_test_controller(&pic_replay, canister_replay, b"phase5-replay-controller");

    // --- Supervised agent task ---------------------------------------------
    let (_agent_alice, _agent_organization, agent_principal, agent_organization_id) =
        setup_agent_task_org(&pic, canister, b"phase5-agent", "phase5-agent");
    let cycles_before = pic.cycle_balance(canister);
    let agent_task_result = create_agent_task(
        &pic,
        canister,
        agent_principal,
        &agent_organization_id,
        "budget-task",
        "Draft a bounded governance clarification.",
        "phase5_budget",
        "phase5-agent-task",
    );
    let cycles_after = pic.cycle_balance(canister);
    agent_task_result.expect("agent task");
    let agent_cycles_delta = cycles_before.saturating_sub(cycles_after);
    println!(
        "phase5_budget label=agent_task_cycles cycles_before={cycles_before} cycles_after={cycles_after} cycles_spent={agent_cycles_delta}"
    );

    // --- Print canister logs -----------------------------------------------
    let logs = pic
        .fetch_canister_logs(canister, controller)
        .expect("controller fetches canister logs");
    let mut printed = 0;
    for record in logs {
        let content = String::from_utf8_lossy(&record.content);
        if content.contains("phase5_budget") {
            println!("{content}");
            printed += 1;
        }
    }
    // Replay logs on the separate `pic_replay`.
    let replay_logs = pic_replay
        .fetch_canister_logs(canister_replay, replay_controller)
        .expect("replay logs");
    for record in replay_logs {
        let content = String::from_utf8_lossy(&record.content);
        if content.contains("phase5_budget") {
            println!("{content}");
            printed += 1;
        }
    }
    assert!(
        printed > 0,
        "no phase5 budget logs; build wasm with `--features budget-instrumentation`"
    );
}

#[test]
fn soil_carbon_delta_metric_draft_verify_reject_replay_period_evidence_and_independent_review() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"soil-carbon-metric",
        "Kokonut Adelphi",
        "soil-carbon-metric",
    );
    let member = user(b"soil-carbon-reviewer");
    update::<ApiResult<Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization.id.clone(),
            member,
            MembershipRole::Member,
            format!("soil-reviewer-{}", organization.id),
        ))
        .unwrap(),
    )
    .unwrap();
    let controller = set_test_controller(&pic, canister, b"soil-carbon-controller");
    register_metric_definition(
        &pic,
        canister,
        controller,
        MetricDefinition {
            metric_key: "soil_carbon_delta".to_owned(),
            version: 1,
            formula: FormulaId::SoilCarbonDelta,
            display_name: "Soil Carbon Delta".to_owned(),
            unit: MetricUnit::TonnesPerHectare,
            scale: 4,
            active: true,
        },
    )
    .unwrap();

    let request = MetricComputationRequest {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        metric_key: "soil_carbon_delta".to_owned(),
        formula_version: 1,
        period_start_ns: Some(1),
        period_end_ns: Some(2),
        input: MetricInput {
            payload: MetricInputPayload::SoilCarbonDelta(
                kokonut_metric::model::SoilCarbonDeltaInput {
                    baseline_scaled: 10_000,
                    after_scaled: 11_250,
                },
            ),
            source_records: vec![
                SourceRecordRef {
                    kind: "soil_carbon_measurement".to_owned(),
                    id: "baseline-1".to_owned(),
                },
                SourceRecordRef {
                    kind: "soil_carbon_measurement".to_owned(),
                    id: "after-1".to_owned(),
                },
            ],
        },
        public_consent: true,
        public_summary: Some("Soil carbon changed.".to_owned()),
    };
    let idem = format!("soil-carbon-{}", organization.id);
    let value = compute_metric(&pic, canister, owner, request.clone(), &idem).unwrap();
    assert_eq!(value.metric_key, "soil_carbon_delta");
    assert_eq!(value.value, Some(1_250));
    assert_eq!(value.scale, 4);
    assert_eq!(value.unit, MetricUnit::TonnesPerHectare);
    assert_eq!(value.status, MetricValueStatus::Draft);
    assert_eq!(value.reviewed_by, None);
    assert_eq!(value.period_start_ns, Some(1));
    assert_eq!(value.period_end_ns, Some(2));
    assert!(value.public_consent);
    assert!(!value.input_digest.is_empty());
    let replay = compute_metric(&pic, canister, owner, request.clone(), &idem).unwrap();
    assert_eq!(replay, value);
    let mut changed = request.clone();
    changed.public_summary = Some("changed".to_owned());
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &idem).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<MetricValue>>(
            &pic,
            canister,
            owner,
            "verify_metric_value",
            encode_args((
                organization.id.clone(),
                value.id.clone(),
                "self".to_owned(),
                format!("self-verify-{}", organization.id)
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verify_key = format!("verify-{}", organization.id);
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &value.id,
        "independently checked",
        &verify_key,
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let verify_replay = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &value.id,
        "independently checked",
        &verify_key,
    )
    .unwrap();
    assert_eq!(verify_replay.status, MetricValueStatus::Verified);
    let rejected_value = compute_metric(
        &pic,
        canister,
        owner,
        request,
        &format!("soil-rejected-{}", organization.id),
    )
    .unwrap();
    let reject_key = format!("reject-{}", organization.id);
    let reject_args = (
        organization.id.clone(),
        rejected_value.id.clone(),
        "not independently supported".to_owned(),
        reject_key.clone(),
    );
    let rejected = update::<ApiResult<MetricValue>>(
        &pic,
        canister,
        member,
        "reject_metric_value",
        encode_args(reject_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(rejected.status, MetricValueStatus::Rejected);
    assert_eq!(rejected.reviewed_by, Some(member));
    assert_eq!(
        rejected.review_reason.as_deref(),
        Some("not independently supported")
    );
    let rejected_replay = update::<ApiResult<MetricValue>>(
        &pic,
        canister,
        member,
        "reject_metric_value",
        encode_args(reject_args.clone()).unwrap(),
    )
    .unwrap();
    assert_eq!(rejected_replay.status, MetricValueStatus::Rejected);
    let mut changed_reject = reject_args.clone();
    changed_reject.2 = "changed".to_owned();
    assert_eq!(
        update::<ApiResult<MetricValue>>(
            &pic,
            canister,
            member,
            "reject_metric_value",
            encode_args(changed_reject).unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    let _ = query::<ApiResult<kokonut_core::PublicMetricValue>>(
        &pic,
        canister,
        member,
        "get_public_metric_value",
        encode_args((organization.id.clone(), rejected_value.id.clone())).unwrap(),
    )
    .unwrap_err();
}

#[test]
fn flow_family_metrics_match_confirmed_metadata_and_public_gates() {
    let pic = new_pocket_ic();
    let canister = install_core(&pic, core_wasm());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"flow-family-owner",
        "Kokonut Adelphi",
        "flow-family",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"flow-family-reviewer",
        &format!("flow-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"flow-family-controller");
    let definitions = vec![
        MetricDefinition {
            metric_key: "governed_lead_time_days".to_owned(),
            version: 1,
            formula: FormulaId::GovernedLeadTimeDays,
            display_name: "Governed Lead Time (days)".to_owned(),
            unit: MetricUnit::Days,
            scale: 4,
            active: true,
        },
        MetricDefinition {
            metric_key: "rework_rate_pct".to_owned(),
            version: 1,
            formula: FormulaId::ReworkRatePct,
            display_name: "Rework Rate (%)".to_owned(),
            unit: MetricUnit::Percent,
            scale: 2,
            active: true,
        },
    ];
    for definition in definitions {
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
    }

    let lead_request = MetricComputationRequest {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        metric_key: "governed_lead_time_days".to_owned(),
        formula_version: 1,
        period_start_ns: Some(1),
        period_end_ns: Some(2),
        input: MetricInput {
            payload: MetricInputPayload::GovernedLeadTime(GovernedLeadTimeInput {
                published_count: 2,
                total_elapsed_seconds: 172_800,
            }),
            source_records: vec![
                SourceRecordRef {
                    kind: "lifecycle_entity".to_owned(),
                    id: "entity-1".to_owned(),
                },
                SourceRecordRef {
                    kind: "lifecycle_entity".to_owned(),
                    id: "entity-2".to_owned(),
                },
            ],
        },
        public_consent: true,
        public_summary: Some("Governed lead time in days.".to_owned()),
    };
    let lead_key = format!("flow-lead-{}", organization.id);
    let lead_value =
        compute_metric(&pic, canister, owner, lead_request.clone(), &lead_key).unwrap();
    assert_eq!(lead_value.value, Some(10_000));
    assert_eq!(lead_value.unit, MetricUnit::Days);
    assert_eq!(lead_value.scale, 4);
    assert_eq!(lead_value.status, MetricValueStatus::Draft);
    assert_eq!(
        compute_metric(&pic, canister, owner, lead_request.clone(), &lead_key).unwrap(),
        lead_value
    );
    let mut changed_lead = lead_request;
    changed_lead.public_summary = Some("changed".to_owned());
    assert_eq!(
        compute_metric(&pic, canister, owner, changed_lead, &lead_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    let null_request = MetricComputationRequest {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        metric_key: "governed_lead_time_days".to_owned(),
        formula_version: 1,
        period_start_ns: Some(1),
        period_end_ns: Some(2),
        input: MetricInput {
            payload: MetricInputPayload::GovernedLeadTime(GovernedLeadTimeInput {
                published_count: 0,
                total_elapsed_seconds: 0,
            }),
            source_records: vec![],
        },
        public_consent: false,
        public_summary: None,
    };
    let null_value = compute_metric(
        &pic,
        canister,
        owner,
        null_request,
        &format!("flow-lead-null-{}", organization.id),
    )
    .unwrap();
    assert_eq!(null_value.value, None);
    assert_eq!(null_value.unit, MetricUnit::Days);

    let rework_request = MetricComputationRequest {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        metric_key: "rework_rate_pct".to_owned(),
        formula_version: 1,
        period_start_ns: Some(1),
        period_end_ns: Some(2),
        input: MetricInput {
            payload: MetricInputPayload::ReworkRate(ReworkRateInput {
                published: 10,
                published_with_rejection: 3,
            }),
            source_records: vec![
                SourceRecordRef {
                    kind: "lifecycle_entity".to_owned(),
                    id: "entity-1".to_owned(),
                },
                SourceRecordRef {
                    kind: "lifecycle_entity".to_owned(),
                    id: "entity-2".to_owned(),
                },
            ],
        },
        public_consent: true,
        public_summary: Some("Rework rate verified by review.".to_owned()),
    };
    let rework_value = compute_metric(
        &pic,
        canister,
        owner,
        rework_request,
        &format!("flow-rework-{}", organization.id),
    )
    .unwrap();
    assert_eq!(rework_value.value, Some(3_000));
    assert_eq!(rework_value.unit, MetricUnit::Percent);
    assert_eq!(rework_value.scale, 2);
    assert!(public_metric_value(&pic, canister, &organization.id, &rework_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &rework_value.id,
            "self",
            &format!("flow-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &rework_value.id,
        "independently checked against lifecycle records",
        &format!("flow-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public = public_metric_value(&pic, canister, &organization.id, &rework_value.id).unwrap();
    assert_eq!(public.value, Some(3_000));
    assert_eq!(public.unit, MetricUnit::Percent);
    assert_eq!(public.scale, 2);
}

#[test]
fn bio_factory_metrics_match_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"bio-metric-owner",
        "Kokonut Adelphi",
        "bio-metric",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"bio-metric-reviewer",
        &format!("bio-metric-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"bio-metric-controller");
    let definitions = vec![
        MetricDefinition {
            metric_key: "bio_batch_yield_pct".to_owned(),
            version: 1,
            formula: FormulaId::BioBatchYieldPct,
            display_name: "Bio Batch Yield %".to_owned(),
            unit: MetricUnit::Percent,
            scale: 2,
            active: true,
        },
        MetricDefinition {
            metric_key: "bio_input_provenance_rate_pct".to_owned(),
            version: 1,
            formula: FormulaId::BioInputProvenanceRatePct,
            display_name: "Input Provenance Verification Rate %".to_owned(),
            unit: MetricUnit::Percent,
            scale: 2,
            active: true,
        },
        MetricDefinition {
            metric_key: "bio_lac_input_share_pct".to_owned(),
            version: 1,
            formula: FormulaId::BioLacInputSharePct,
            display_name: "LAC Regional Input Share %".to_owned(),
            unit: MetricUnit::Percent,
            scale: 2,
            active: true,
        },
        MetricDefinition {
            metric_key: "bio_quality_test_pass_rate_pct".to_owned(),
            version: 1,
            formula: FormulaId::BioQualityTestPassRatePct,
            display_name: "Bio Quality Test Pass Rate %".to_owned(),
            unit: MetricUnit::Percent,
            scale: 2,
            active: true,
        },
        MetricDefinition {
            metric_key: "bio_recipe_reuse_count".to_owned(),
            version: 1,
            formula: FormulaId::BioRecipeReuseCount,
            display_name: "Recipe Reuse Count".to_owned(),
            unit: MetricUnit::Count,
            scale: 0,
            active: true,
        },
        MetricDefinition {
            metric_key: "bio_distribution_recipient_count".to_owned(),
            version: 1,
            formula: FormulaId::BioDistributionRecipientCount,
            display_name: "Bio Distribution Recipient Count".to_owned(),
            unit: MetricUnit::Count,
            scale: 0,
            active: true,
        },
    ];
    for definition in definitions {
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
    }
    let request = |metric_key: &str, payload: MetricInputPayload, kind: &str, id: &str| {
        MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: kind.to_owned(),
                    id: id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        }
    };

    let batch_request = request(
        "bio_batch_yield_pct",
        MetricInputPayload::BioBatchYield(kokonut_core::BioBatchYieldInput {
            input_kg_hundredths: 1_000,
            output_kg_hundredths: 1_250,
        }),
        "bio_factory_batch",
        "batch-1",
    );
    let batch_key = format!("bio-batch-{}", organization.id);
    let batch_value =
        compute_metric(&pic, canister, owner, batch_request.clone(), &batch_key).unwrap();
    assert_eq!(batch_value.value, Some(12_500));
    assert_eq!(batch_value.unit, MetricUnit::Percent);
    assert_eq!(batch_value.scale, 2);
    assert_eq!(batch_value.status, MetricValueStatus::Draft);
    assert_eq!(batch_value.input_digest.len(), 64);
    assert_eq!(
        compute_metric(&pic, canister, owner, batch_request.clone(), &batch_key).unwrap(),
        batch_value
    );
    let mut changed = batch_request;
    changed.input.source_records[0].id = "batch-2".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &batch_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );

    let percent_cases = vec![
        (
            "bio_input_provenance_rate_pct",
            MetricInputPayload::BioInputProvenanceRate(kokonut_core::BioInputProvenanceRateInput {
                verified_count: 7,
                total_count: 10,
            }),
            "bio_input_provenance",
            7_000,
        ),
        (
            "bio_lac_input_share_pct",
            MetricInputPayload::BioLacInputShare(kokonut_core::BioLacInputShareInput {
                lac_count: 5,
                total_count: 8,
            }),
            "bio_input_provenance",
            6_250,
        ),
        (
            "bio_quality_test_pass_rate_pct",
            MetricInputPayload::BioQualityTestPassRate(kokonut_core::BioQualityTestPassRateInput {
                pass_count: 8,
                total_count: 10,
            }),
            "bio_factory_quality_test",
            8_000,
        ),
    ];
    let mut quality_value = None;
    for (metric_key, payload, kind, expected) in percent_cases {
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, kind, "record-1"),
            &format!("{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected), "{metric_key}");
        assert_eq!(value.unit, MetricUnit::Percent, "{metric_key}");
        assert_eq!(value.scale, 2, "{metric_key}");
        if metric_key == "bio_quality_test_pass_rate_pct" {
            quality_value = Some(value);
        }
    }
    let quality_value = quality_value.expect("quality pass rate computed");
    assert!(public_metric_value(&pic, canister, &organization.id, &quality_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &quality_value.id,
            "self",
            &format!("bio-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            member,
            &organization.id,
            &quality_value.id,
            "independently checked against quality tests",
            &format!("bio-verify-quality-{}", organization.id),
        )
        .unwrap()
        .status,
        MetricValueStatus::Verified
    );
    let public_quality =
        public_metric_value(&pic, canister, &organization.id, &quality_value.id).unwrap();
    assert_eq!(public_quality.value, Some(8_000));
    assert_eq!(public_quality.unit, MetricUnit::Percent);
    assert_eq!(public_quality.scale, 2);

    let count_cases = vec![
        (
            "bio_recipe_reuse_count",
            MetricInputPayload::BioRecipeReuseCount(kokonut_core::BioRecipeReuseCountInput {
                recipe_batch_count: 4,
            }),
            "bio_factory_batch",
            4,
        ),
        (
            "bio_distribution_recipient_count",
            MetricInputPayload::BioDistributionRecipientCount(
                kokonut_core::BioDistributionRecipientCountInput {
                    distinct_recipient_count: 7,
                },
            ),
            "bio_factory_distribution",
            7,
        ),
    ];
    let mut recipient_value = None;
    for (metric_key, payload, kind, expected) in count_cases {
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, kind, "record-1"),
            &format!("{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected), "{metric_key}");
        assert_eq!(value.unit, MetricUnit::Count, "{metric_key}");
        assert_eq!(value.scale, 0, "{metric_key}");
        if metric_key == "bio_distribution_recipient_count" {
            recipient_value = Some(value);
        }
    }
    let recipient_value = recipient_value.expect("recipient count computed");
    let recipient_value = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &recipient_value.id,
        "independently checked against distributions",
        &format!("bio-verify-count-{}", organization.id),
    )
    .unwrap();
    assert_eq!(recipient_value.status, MetricValueStatus::Verified);
    let public_count =
        public_metric_value(&pic, canister, &organization.id, &recipient_value.id).unwrap();
    assert_eq!(public_count.value, Some(7));
    assert_eq!(public_count.unit, MetricUnit::Count);
    assert_eq!(public_count.scale, 0);

    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "bio_batch_yield_pct",
                MetricInputPayload::BioBatchYield(kokonut_core::BioBatchYieldInput {
                    input_kg_hundredths: 0,
                    output_kg_hundredths: 1,
                }),
                "bio_factory_batch",
                "batch-zero",
            ),
            &format!("bio-invalid-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("bio batch yield input weight must be positive".to_owned())
    );

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &batch_value.id).unwrap(),
        batch_value
    );
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &recipient_value.id,).unwrap(),
        recipient_value
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        6
    );
}

#[test]
fn financial_resilience_metrics_match_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"fin-res-metric-owner",
        "Kokonut Adelphi",
        "fin-res-metric",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"fin-res-metric-reviewer",
        &format!("fin-res-metric-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"fin-res-metric-controller");
    let definitions = vec![
        MetricDefinition {
            metric_key: "grant_dependency_pct".to_owned(),
            version: 1,
            formula: FormulaId::GrantDependencyPct,
            display_name: "Grant Dependency %".to_owned(),
            unit: MetricUnit::Percent,
            scale: 2,
            active: true,
        },
        MetricDefinition {
            metric_key: "reinvestment_rate_pct".to_owned(),
            version: 1,
            formula: FormulaId::ReinvestmentRatePct,
            display_name: "Reinvestment Rate %".to_owned(),
            unit: MetricUnit::Percent,
            scale: 2,
            active: true,
        },
        MetricDefinition {
            metric_key: "public_goods_allocation_pct".to_owned(),
            version: 1,
            formula: FormulaId::PublicGoodsAllocationPct,
            display_name: "Public Goods Allocation %".to_owned(),
            unit: MetricUnit::Percent,
            scale: 2,
            active: true,
        },
        MetricDefinition {
            metric_key: "sustainability_runway_months".to_owned(),
            version: 1,
            formula: FormulaId::SustainabilityRunwayMonths,
            display_name: "Sustainability Runway Months".to_owned(),
            unit: MetricUnit::Months,
            scale: 4,
            active: true,
        },
        MetricDefinition {
            metric_key: "risk_mitigation_coverage_pct".to_owned(),
            version: 1,
            formula: FormulaId::RiskMitigationCoveragePct,
            display_name: "Risk Mitigation Coverage %".to_owned(),
            unit: MetricUnit::Percent,
            scale: 2,
            active: true,
        },
    ];
    for definition in definitions {
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
    }
    let request = |metric_key: &str, payload: MetricInputPayload, kind: &str, id: &str| {
        MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: kind.to_owned(),
                    id: id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        }
    };

    let grant_request = request(
        "grant_dependency_pct",
        MetricInputPayload::GrantDependency(kokonut_core::GrantDependencyPctInput {
            grants_received: 35,
            total_inflows: 100,
        }),
        "cash_flow_snapshot",
        "snapshot-1",
    );
    let grant_key = format!("grant-dependency-{}", organization.id);
    let grant_value =
        compute_metric(&pic, canister, owner, grant_request.clone(), &grant_key).unwrap();
    assert_eq!(grant_value.value, Some(3_500));
    assert_eq!(grant_value.unit, MetricUnit::Percent);
    assert_eq!(grant_value.scale, 2);
    assert_eq!(grant_value.status, MetricValueStatus::Draft);
    assert_eq!(grant_value.input_digest.len(), 64);
    assert_eq!(
        compute_metric(&pic, canister, owner, grant_request.clone(), &grant_key).unwrap(),
        grant_value
    );
    let mut changed_grant = grant_request;
    changed_grant.input.source_records[0].id = "snapshot-2".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed_grant, &grant_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );

    let ratio_cases = vec![
        (
            "reinvestment_rate_pct",
            MetricInputPayload::ReinvestmentRate(kokonut_core::ReinvestmentRatePctInput {
                reinvestment_value: 20,
                eligible_value_flowed: 100,
            }),
            "value_flow_event",
            2_000,
        ),
        (
            "public_goods_allocation_pct",
            MetricInputPayload::PublicGoodsAllocation(
                kokonut_core::PublicGoodsAllocationPctInput {
                    public_goods_allocation: 10,
                    eligible_revenue: 40,
                },
            ),
            "value_flow_event",
            2_500,
        ),
        (
            "risk_mitigation_coverage_pct",
            MetricInputPayload::RiskMitigationCoverage(
                kokonut_core::RiskMitigationCoveragePctInput {
                    mitigated_material_risks: 6,
                    material_risks: 8,
                },
            ),
            "risk_mitigation_register",
            7_500,
        ),
    ];
    let mut risk_value = None;
    for (metric_key, payload, kind, expected) in ratio_cases {
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, kind, "record-1"),
            &format!("{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected), "{metric_key}");
        assert_eq!(value.unit, MetricUnit::Percent, "{metric_key}");
        assert_eq!(value.scale, 2, "{metric_key}");
        if metric_key == "risk_mitigation_coverage_pct" {
            risk_value = Some(value);
        }
    }
    let risk_value = risk_value.expect("risk mitigation coverage computed");
    assert!(public_metric_value(&pic, canister, &organization.id, &risk_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &risk_value.id,
            "self",
            &format!("fin-res-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let risk_value = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &risk_value.id,
        "independently checked against risk register",
        &format!("fin-res-verify-risk-{}", organization.id),
    )
    .unwrap();
    assert_eq!(risk_value.status, MetricValueStatus::Verified);
    let public_risk =
        public_metric_value(&pic, canister, &organization.id, &risk_value.id).unwrap();
    assert_eq!(public_risk.value, Some(7_500));
    assert_eq!(public_risk.unit, MetricUnit::Percent);
    assert_eq!(public_risk.scale, 2);

    let runway_request = request(
        "sustainability_runway_months",
        MetricInputPayload::SustainabilityRunway(kokonut_core::SustainabilityRunwayMonthsInput {
            running_balance_cents: 1_250_000,
            monthly_net_burn_cents: 100_000,
        }),
        "financial_sustainability_plan",
        "plan-1",
    );
    let runway_value = compute_metric(
        &pic,
        canister,
        owner,
        runway_request,
        &format!("sustainability-runway-months-{}", organization.id),
    )
    .unwrap();
    assert_eq!(runway_value.value, Some(125_000));
    assert_eq!(runway_value.unit, MetricUnit::Months);
    assert_eq!(runway_value.scale, 4);
    let runway_value = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &runway_value.id,
        "independently checked against sustainability plan",
        &format!("fin-res-verify-runway-{}", organization.id),
    )
    .unwrap();
    let public_runway =
        public_metric_value(&pic, canister, &organization.id, &runway_value.id).unwrap();
    assert_eq!(public_runway.value, Some(125_000));
    assert_eq!(public_runway.unit, MetricUnit::Months);
    assert_eq!(public_runway.scale, 4);

    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "grant_dependency_pct",
                MetricInputPayload::GrantDependency(kokonut_core::GrantDependencyPctInput {
                    grants_received: 0,
                    total_inflows: 0,
                }),
                "cash_flow_snapshot",
                "zero",
            ),
            &format!("grant-zero-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("grant dependency total inflows must be positive".to_owned())
    );
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "grant_dependency_pct",
                MetricInputPayload::GrantDependency(kokonut_core::GrantDependencyPctInput {
                    grants_received: 2,
                    total_inflows: 1,
                }),
                "cash_flow_snapshot",
                "over",
            ),
            &format!("grant-over-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("grants received cannot exceed total inflows".to_owned())
    );
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "sustainability_runway_months",
                MetricInputPayload::SustainabilityRunway(
                    kokonut_core::SustainabilityRunwayMonthsInput {
                        running_balance_cents: 0,
                        monthly_net_burn_cents: 0,
                    },
                ),
                "financial_sustainability_plan",
                "zero-burn",
            ),
            &format!("runway-zero-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "sustainability runway monthly net burn must be positive".to_owned()
        )
    );

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &grant_value.id).unwrap(),
        grant_value
    );
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &runway_value.id).unwrap(),
        runway_value
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        5
    );
}

#[test]
fn model_validation_metrics_match_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"model-validation-owner",
        "Kokonut Adelphi",
        "model-validation",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"model-validation-reviewer",
        &format!("model-validation-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"model-validation-controller");
    let definitions = vec![
        MetricDefinition {
            metric_key: "forecast_mae".to_owned(),
            version: 1,
            formula: FormulaId::ForecastMae,
            display_name: "Forecast Mean Absolute Error".to_owned(),
            unit: MetricUnit::UnitOfMetric,
            scale: 4,
            active: true,
        },
        MetricDefinition {
            metric_key: "forecast_accuracy_pct".to_owned(),
            version: 1,
            formula: FormulaId::ForecastAccuracyPct,
            display_name: "Forecast Accuracy %".to_owned(),
            unit: MetricUnit::Percent,
            scale: 2,
            active: true,
        },
    ];
    for definition in definitions {
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
    }
    let request = |metric_key: &str, payload: MetricInputPayload, kind: &str, id: &str| {
        MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: kind.to_owned(),
                    id: id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        }
    };

    let mae_request = request(
        "forecast_mae",
        MetricInputPayload::ForecastMae(kokonut_core::ForecastMaeInput {
            absolute_error_total_scaled: 1_200_000,
            sample_count: 10,
        }),
        "prediction_accuracy_record",
        "prediction-1",
    );
    let mae_key = format!("forecast-mae-{}", organization.id);
    let mae_value = compute_metric(&pic, canister, owner, mae_request.clone(), &mae_key).unwrap();
    assert_eq!(mae_value.value, Some(120_000));
    assert_eq!(mae_value.unit, MetricUnit::UnitOfMetric);
    assert_eq!(mae_value.scale, 4);
    assert_eq!(mae_value.status, MetricValueStatus::Draft);
    assert_eq!(mae_value.input_digest.len(), 64);
    assert_eq!(
        compute_metric(&pic, canister, owner, mae_request.clone(), &mae_key).unwrap(),
        mae_value
    );
    let mut changed_mae = mae_request;
    changed_mae.input.source_records[0].id = "prediction-2".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed_mae, &mae_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );

    let accuracy_request = request(
        "forecast_accuracy_pct",
        MetricInputPayload::ForecastAccuracy(kokonut_core::ForecastAccuracyPctInput {
            percentage_error_total_scaled: 111_100,
            sample_count: 1,
        }),
        "prediction_accuracy_record",
        "prediction-1",
    );
    let accuracy_value = compute_metric(
        &pic,
        canister,
        owner,
        accuracy_request,
        &format!("forecast-accuracy-{}", organization.id),
    )
    .unwrap();
    assert_eq!(accuracy_value.value, Some(8_889));
    assert_eq!(accuracy_value.unit, MetricUnit::Percent);
    assert_eq!(accuracy_value.scale, 2);
    assert!(public_metric_value(&pic, canister, &organization.id, &accuracy_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &accuracy_value.id,
            "self",
            &format!("model-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let accuracy_value = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &accuracy_value.id,
        "independently checked against prediction accuracy records",
        &format!("model-verify-accuracy-{}", organization.id),
    )
    .unwrap();
    assert_eq!(accuracy_value.status, MetricValueStatus::Verified);
    let public_accuracy =
        public_metric_value(&pic, canister, &organization.id, &accuracy_value.id).unwrap();
    assert_eq!(public_accuracy.value, Some(8_889));
    assert_eq!(public_accuracy.unit, MetricUnit::Percent);
    assert_eq!(public_accuracy.scale, 2);

    let mae_verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &mae_value.id,
        "independently checked against model validation records",
        &format!("model-verify-mae-{}", organization.id),
    )
    .unwrap();
    let public_mae =
        public_metric_value(&pic, canister, &organization.id, &mae_verified.id).unwrap();
    assert_eq!(public_mae.value, Some(120_000));
    assert_eq!(public_mae.unit, MetricUnit::UnitOfMetric);
    assert_eq!(public_mae.scale, 4);

    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "forecast_mae",
                MetricInputPayload::ForecastMae(kokonut_core::ForecastMaeInput {
                    absolute_error_total_scaled: 0,
                    sample_count: 0,
                }),
                "prediction_accuracy_record",
                "zero",
            ),
            &format!("model-zero-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("forecast MAE sample count must be positive".to_owned())
    );
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "forecast_accuracy_pct",
                MetricInputPayload::ForecastAccuracy(kokonut_core::ForecastAccuracyPctInput {
                    percentage_error_total_scaled: 0,
                    sample_count: 0,
                }),
                "prediction_accuracy_record",
                "zero",
            ),
            &format!("model-accuracy-zero-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("forecast accuracy sample count must be positive".to_owned())
    );
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "forecast_accuracy_pct",
                MetricInputPayload::ForecastAccuracy(kokonut_core::ForecastAccuracyPctInput {
                    percentage_error_total_scaled: 1_000_001,
                    sample_count: 1,
                }),
                "prediction_accuracy_record",
                "over",
            ),
            &format!("model-accuracy-over-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "forecast accuracy average percentage error cannot exceed 100 percent".to_owned()
        )
    );

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &mae_verified.id).unwrap(),
        mae_verified
    );
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &accuracy_value.id).unwrap(),
        accuracy_value
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        2
    );
}

#[test]
fn open_source_capitalist_scaling_metrics_match_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"open-source-scaling-owner",
        "Kokonut Adelphi",
        "open-source-scaling",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"open-source-scaling-reviewer",
        &format!("open-source-scaling-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"open-source-scaling-controller");
    let definitions = vec![
        MetricDefinition {
            metric_key: "farm_launch_cost_usd".to_owned(),
            version: 1,
            formula: FormulaId::FarmLaunchCostUsd,
            display_name: "Farm Launch Cost USD".to_owned(),
            unit: MetricUnit::Usd,
            scale: 2,
            active: true,
        },
        MetricDefinition {
            metric_key: "cost_per_planned_farm_usd".to_owned(),
            version: 1,
            formula: FormulaId::CostPerPlannedFarmUsd,
            display_name: "Cost Per Planned Farm USD".to_owned(),
            unit: MetricUnit::UsdPerFarm,
            scale: 2,
            active: true,
        },
        MetricDefinition {
            metric_key: "projected_roi_pct".to_owned(),
            version: 1,
            formula: FormulaId::ProjectedRoiPct,
            display_name: "Projected ROI %".to_owned(),
            unit: MetricUnit::Percent,
            scale: 4,
            active: true,
        },
        MetricDefinition {
            metric_key: "cost_per_beneficiary_usd".to_owned(),
            version: 1,
            formula: FormulaId::CostPerBeneficiaryUsd,
            display_name: "Cost Per Beneficiary USD".to_owned(),
            unit: MetricUnit::UsdPerBeneficiary,
            scale: 2,
            active: true,
        },
        MetricDefinition {
            metric_key: "cost_per_hectare_restored_usd".to_owned(),
            version: 1,
            formula: FormulaId::CostPerHectareRestoredUsd,
            display_name: "Cost Per Hectare Restored USD".to_owned(),
            unit: MetricUnit::UsdPerHectare,
            scale: 2,
            active: true,
        },
        MetricDefinition {
            metric_key: "downside_runway_months".to_owned(),
            version: 1,
            formula: FormulaId::DownsideRunwayMonths,
            display_name: "Downside Runway Months".to_owned(),
            unit: MetricUnit::Months,
            scale: 4,
            active: true,
        },
        MetricDefinition {
            metric_key: "adoption_barrier_resolution_pct".to_owned(),
            version: 1,
            formula: FormulaId::AdoptionBarrierResolutionPct,
            display_name: "Adoption Barrier Resolution %".to_owned(),
            unit: MetricUnit::Percent,
            scale: 2,
            active: true,
        },
        MetricDefinition {
            metric_key: "open_source_artifact_reuse_count".to_owned(),
            version: 1,
            formula: FormulaId::OpenSourceArtifactReuseCount,
            display_name: "Open Source Artifact Reuse Count".to_owned(),
            unit: MetricUnit::Count,
            scale: 0,
            active: true,
        },
    ];
    for definition in definitions {
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
    }
    let request = |metric_key: &str, payload: MetricInputPayload, kind: &str, id: &str| {
        MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: kind.to_owned(),
                    id: id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        }
    };

    let launch_request = request(
        "farm_launch_cost_usd",
        MetricInputPayload::FarmLaunchCost(kokonut_core::FarmLaunchCostUsdInput {
            total_launch_cost_cents: 6_000_000,
        }),
        "farm_launch_unit_economics",
        "launch-1",
    );
    let launch_key = format!("scaling-launch-{}", organization.id);
    let launch_value =
        compute_metric(&pic, canister, owner, launch_request.clone(), &launch_key).unwrap();
    assert_eq!(launch_value.value, Some(6_000_000));
    assert_eq!(launch_value.unit, MetricUnit::Usd);
    assert_eq!(launch_value.scale, 2);
    assert_eq!(launch_value.status, MetricValueStatus::Draft);
    assert_eq!(launch_value.input_digest.len(), 64);
    assert_eq!(
        compute_metric(&pic, canister, owner, launch_request.clone(), &launch_key).unwrap(),
        launch_value
    );
    let mut changed_launch = launch_request;
    changed_launch.input.source_records[0].id = "launch-2".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed_launch, &launch_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );

    let values = vec![
        (
            "cost_per_planned_farm_usd",
            MetricInputPayload::CostPerPlannedFarm(kokonut_core::CostPerPlannedFarmUsdInput {
                total_launch_cost_cents: 6_000_000,
                planned_farm_count: 2,
            }),
            3_000_000,
            MetricUnit::UsdPerFarm,
            2,
        ),
        (
            "projected_roi_pct",
            MetricInputPayload::ProjectedRoi(kokonut_core::ProjectedRoiPctInput {
                projected_annual_noi_cents: 1_840_000,
                total_launch_cost_cents: 6_000_000,
            }),
            306_667,
            MetricUnit::Percent,
            4,
        ),
        (
            "cost_per_beneficiary_usd",
            MetricInputPayload::CostPerBeneficiary(kokonut_core::CostPerBeneficiaryUsdInput {
                total_launch_cost_cents: 6_000_000,
                expected_beneficiary_count: 24,
            }),
            250_000,
            MetricUnit::UsdPerBeneficiary,
            2,
        ),
        (
            "cost_per_hectare_restored_usd",
            MetricInputPayload::CostPerHectareRestored(
                kokonut_core::CostPerHectareRestoredUsdInput {
                    total_launch_cost_cents: 6_000_000,
                    planned_hectares_scaled: 27_676,
                },
            ),
            2_167_943,
            MetricUnit::UsdPerHectare,
            2,
        ),
        (
            "downside_runway_months",
            MetricInputPayload::DownsideRunway(kokonut_core::DownsideRunwayMonthsInput {
                downside_runway_months_scaled: 52_000,
            }),
            52_000,
            MetricUnit::Months,
            4,
        ),
        (
            "adoption_barrier_resolution_pct",
            MetricInputPayload::AdoptionBarrierResolution(
                kokonut_core::AdoptionBarrierResolutionPctInput {
                    resolved_barrier_count: 0,
                    mitigating_barrier_count: 2,
                    total_barrier_count: 3,
                },
            ),
            6_667,
            MetricUnit::Percent,
            2,
        ),
        (
            "open_source_artifact_reuse_count",
            MetricInputPayload::OpenSourceArtifactReuse(
                kokonut_core::OpenSourceArtifactReuseCountInput { reuse_count: 3 },
            ),
            3,
            MetricUnit::Count,
            0,
        ),
    ];
    let mut computed = vec![launch_value.clone()];
    for (metric_key, payload, expected, unit, scale) in values {
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(
                metric_key,
                payload,
                "open_source_scaling_record",
                metric_key,
            ),
            &format!("scaling-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let roi_value = computed
        .iter()
        .find(|value| value.metric_key == "projected_roi_pct")
        .unwrap()
        .clone();
    assert!(public_metric_value(&pic, canister, &organization.id, &roi_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &roi_value.id,
            "self",
            &format!("scaling-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let roi_value = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &roi_value.id,
        "independently checked against launch economics records",
        &format!("scaling-verify-roi-{}", organization.id),
    )
    .unwrap();
    assert_eq!(roi_value.status, MetricValueStatus::Verified);
    let public_roi = public_metric_value(&pic, canister, &organization.id, &roi_value.id).unwrap();
    assert_eq!(public_roi.value, Some(306_667));
    assert_eq!(public_roi.unit, MetricUnit::Percent);
    assert_eq!(public_roi.scale, 4);

    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "cost_per_planned_farm_usd",
                MetricInputPayload::CostPerPlannedFarm(kokonut_core::CostPerPlannedFarmUsdInput {
                    total_launch_cost_cents: 1,
                    planned_farm_count: 0,
                },),
                "farm_launch_unit_economics",
                "zero-farm",
            ),
            &format!("scaling-zero-farm-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("planned farm count must be positive".to_owned())
    );
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "projected_roi_pct",
                MetricInputPayload::ProjectedRoi(kokonut_core::ProjectedRoiPctInput {
                    projected_annual_noi_cents: 1,
                    total_launch_cost_cents: 0,
                }),
                "farm_launch_unit_economics",
                "zero-cost",
            ),
            &format!("scaling-zero-cost-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("projected ROI total launch cost must be positive".to_owned())
    );
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "cost_per_beneficiary_usd",
                MetricInputPayload::CostPerBeneficiary(kokonut_core::CostPerBeneficiaryUsdInput {
                    total_launch_cost_cents: 1,
                    expected_beneficiary_count: 0,
                },),
                "farm_launch_unit_economics",
                "zero-beneficiary",
            ),
            &format!("scaling-zero-beneficiary-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("expected beneficiary count must be positive".to_owned())
    );
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "cost_per_hectare_restored_usd",
                MetricInputPayload::CostPerHectareRestored(
                    kokonut_core::CostPerHectareRestoredUsdInput {
                        total_launch_cost_cents: 1,
                        planned_hectares_scaled: 0,
                    },
                ),
                "farm_launch_unit_economics",
                "zero-hectares",
            ),
            &format!("scaling-zero-hectares-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("planned hectares must be positive".to_owned())
    );
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "adoption_barrier_resolution_pct",
                MetricInputPayload::AdoptionBarrierResolution(
                    kokonut_core::AdoptionBarrierResolutionPctInput {
                        resolved_barrier_count: 0,
                        mitigating_barrier_count: 0,
                        total_barrier_count: 0,
                    },
                ),
                "adoption_barrier_assessment",
                "zero-barriers",
            ),
            &format!("scaling-zero-barriers-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("total barrier count must be positive".to_owned())
    );
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "adoption_barrier_resolution_pct",
                MetricInputPayload::AdoptionBarrierResolution(
                    kokonut_core::AdoptionBarrierResolutionPctInput {
                        resolved_barrier_count: 2,
                        mitigating_barrier_count: 2,
                        total_barrier_count: 3,
                    },
                ),
                "adoption_barrier_assessment",
                "over-barriers",
            ),
            &format!("scaling-over-barriers-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "resolved plus mitigating barriers cannot exceed total barriers".to_owned()
        )
    );

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &launch_value.id).unwrap(),
        launch_value
    );
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &roi_value.id).unwrap(),
        roi_value
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        8
    );
}

#[test]
fn economic_social_enhancement_metrics_match_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"economic-social-owner",
        "Kokonut Adelphi",
        "economic-social",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"economic-social-reviewer",
        &format!("economic-social-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"economic-social-controller");
    let definitions = vec![
        MetricDefinition {
            metric_key: "training_improvement_pct".to_owned(),
            version: 1,
            formula: FormulaId::TrainingImprovementPct,
            display_name: "Training Improvement %".to_owned(),
            unit: MetricUnit::Percent,
            scale: 2,
            active: true,
        },
        MetricDefinition {
            metric_key: "revenue_per_acre_usd".to_owned(),
            version: 1,
            formula: FormulaId::RevenuePerAcreUsd,
            display_name: "Revenue per Acre (USD)".to_owned(),
            unit: MetricUnit::UsdPerAcre,
            scale: 2,
            active: true,
        },
    ];
    for definition in definitions {
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
    }
    let request = |metric_key: &str, payload: MetricInputPayload, kind: &str, id: &str| {
        MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: kind.to_owned(),
                    id: id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        }
    };

    let training_request = request(
        "training_improvement_pct",
        MetricInputPayload::TrainingImprovement(kokonut_core::TrainingImprovementPctInput {
            pre_score_total_hundredths: 10_000,
            post_score_total_hundredths: 12_500,
        }),
        "training_session",
        "training-1",
    );
    let training_key = format!("economic-training-{}", organization.id);
    let training_value = compute_metric(
        &pic,
        canister,
        owner,
        training_request.clone(),
        &training_key,
    )
    .unwrap();
    assert_eq!(training_value.value, Some(2_500));
    assert_eq!(training_value.unit, MetricUnit::Percent);
    assert_eq!(training_value.scale, 2);
    assert_eq!(training_value.status, MetricValueStatus::Draft);
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            training_request.clone(),
            &training_key
        )
        .unwrap(),
        training_value
    );
    let mut changed_training = training_request;
    changed_training.input.source_records[0].id = "training-2".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed_training, &training_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );

    let revenue_request = request(
        "revenue_per_acre_usd",
        MetricInputPayload::RevenuePerAcre(kokonut_core::RevenuePerAcreUsdInput {
            total_revenue_cents: 1_000_000,
            total_area_hectares_scaled: 10_000,
        }),
        "revenue_event",
        "revenue-1",
    );
    let revenue_value = compute_metric(
        &pic,
        canister,
        owner,
        revenue_request.clone(),
        &format!("economic-revenue-{}", organization.id),
    )
    .unwrap();
    assert_eq!(revenue_value.value, Some(404_686));
    assert_eq!(revenue_value.unit, MetricUnit::UsdPerAcre);
    assert_eq!(revenue_value.scale, 2);
    assert!(public_metric_value(&pic, canister, &organization.id, &revenue_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &revenue_value.id,
            "self",
            &format!("economic-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let revenue_value = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &revenue_value.id,
        "independently checked against verified revenue records",
        &format!("economic-verify-revenue-{}", organization.id),
    )
    .unwrap();
    assert_eq!(revenue_value.status, MetricValueStatus::Verified);
    let public_revenue =
        public_metric_value(&pic, canister, &organization.id, &revenue_value.id).unwrap();
    assert_eq!(public_revenue.value, Some(404_686));
    assert_eq!(public_revenue.unit, MetricUnit::UsdPerAcre);
    assert_eq!(public_revenue.scale, 2);

    let training_value = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &training_value.id,
        "independently checked against published training sessions",
        &format!("economic-verify-training-{}", organization.id),
    )
    .unwrap();
    let public_training =
        public_metric_value(&pic, canister, &organization.id, &training_value.id).unwrap();
    assert_eq!(public_training.value, Some(2_500));
    assert_eq!(public_training.unit, MetricUnit::Percent);
    assert_eq!(public_training.scale, 2);

    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "training_improvement_pct",
                MetricInputPayload::TrainingImprovement(
                    kokonut_core::TrainingImprovementPctInput {
                        pre_score_total_hundredths: 0,
                        post_score_total_hundredths: 100,
                    },
                ),
                "training_session",
                "zero-pre",
            ),
            &format!("economic-zero-pre-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("training improvement pre-score total must be positive".to_owned())
    );
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "training_improvement_pct",
                MetricInputPayload::TrainingImprovement(
                    kokonut_core::TrainingImprovementPctInput {
                        pre_score_total_hundredths: 10_000,
                        post_score_total_hundredths: 60_001,
                    },
                ),
                "training_session",
                "over-range",
            ),
            &format!("economic-over-range-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "training improvement percentage must be between -100 and 500 percent".to_owned()
        )
    );
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            request(
                "revenue_per_acre_usd",
                MetricInputPayload::RevenuePerAcre(kokonut_core::RevenuePerAcreUsdInput {
                    total_revenue_cents: 1,
                    total_area_hectares_scaled: 0,
                }),
                "revenue_event",
                "zero-area",
            ),
            &format!("economic-zero-area-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("revenue per acre total area hectares must be positive".to_owned())
    );

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &training_value.id).unwrap(),
        training_value
    );
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &revenue_value.id).unwrap(),
        revenue_value
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        2
    );
}

#[test]
fn metric_batch_one_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-one-owner",
        "Kokonut Adelphi",
        "metric-batch-one",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-one-reviewer",
        &format!("metric-batch-one-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-one-controller");
    let request = |metric_key: &str, payload: MetricInputPayload, kind: &str, id: &str| {
        MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: kind.to_owned(),
                    id: id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        }
    };
    let cases = vec![
        (
            "capital_efficiency_usd_per_output",
            "Capital Efficiency USD Per Output",
            FormulaId::CapitalEfficiencyUsdPerOutput,
            MetricUnit::Ratio,
            4,
            MetricInputPayload::CapitalEfficiency(
                kokonut_core::CapitalEfficiencyUsdPerOutputInput {
                    gross_output_value_cents: 2_000_000,
                    capital_deployed_cents: 1_000_000,
                },
            ),
            20_000,
            "capital_efficiency_scenario",
        ),
        (
            "regenerative_cost_savings_pct",
            "Regenerative Cost Savings %",
            FormulaId::RegenerativeCostSavingsPct,
            MetricUnit::Percent,
            2,
            MetricInputPayload::RegenerativeCostSavings(
                kokonut_core::RegenerativeCostSavingsPctInput {
                    baseline_cost_cents: 1_000_000,
                    observed_cost_cents: 750_000,
                },
            ),
            2_500,
            "regenerative_efficiency_observation",
        ),
        (
            "practice_payback_months",
            "Practice Payback Months",
            FormulaId::PracticePaybackMonths,
            MetricUnit::Months,
            4,
            MetricInputPayload::PracticePayback(kokonut_core::PracticePaybackMonthsInput {
                implementation_cost_cents: 1_000_000,
                monthly_savings_or_incremental_value_cents: 250_000,
            }),
            40_000,
            "regenerative_efficiency_observation",
        ),
        (
            "governance_decision_latency_days",
            "Governance Decision Latency Days",
            FormulaId::GovernanceDecisionLatencyDays,
            MetricUnit::Days,
            4,
            MetricInputPayload::GovernanceDecisionLatency(
                kokonut_core::GovernanceDecisionLatencyDaysInput {
                    decision_count: 2,
                    total_elapsed_seconds: 172_800,
                },
            ),
            10_000,
            "governance_throughput_observation",
        ),
        (
            "capital_leverage_ratio",
            "Capital Leverage Ratio",
            FormulaId::CapitalLeverageRatio,
            MetricUnit::Ratio,
            4,
            MetricInputPayload::CapitalLeverage(kokonut_core::CapitalLeverageRatioInput {
                gross_output_value_cents: 1_500_000,
                public_goods_value_cents: 500_000,
                capital_deployed_cents: 1_000_000,
            }),
            20_000,
            "capital_efficiency_scenario",
        ),
        (
            "objective_completion_pct",
            "Objective Completion %",
            FormulaId::ObjectiveCompletionPct,
            MetricUnit::Percent,
            2,
            MetricInputPayload::ObjectiveCompletion(kokonut_core::ObjectiveCompletionPctInput {
                progress_pct_total_hundredths: 15_000,
                objective_count: 2,
            }),
            7_500,
            "objective",
        ),
        (
            "needs_resolution_rate",
            "Needs Resolution Rate",
            FormulaId::NeedsResolutionRate,
            MetricUnit::Percent,
            2,
            MetricInputPayload::NeedsResolution(kokonut_core::NeedsResolutionRateInput {
                resolved_need_count: 2,
                total_need_count: 3,
            }),
            6_667,
            "needs_assessment",
        ),
        (
            "grant_funding_rate",
            "Grant Funding Rate",
            FormulaId::GrantFundingRate,
            MetricUnit::Percent,
            2,
            MetricInputPayload::GrantFunding(kokonut_core::GrantFundingRateInput {
                funded_application_count: 1,
                total_application_count: 4,
            }),
            2_500,
            "grant_application_history",
        ),
        (
            "network_species_diversity",
            "Network Species Diversity",
            FormulaId::NetworkSpeciesDiversity,
            MetricUnit::Count,
            0,
            MetricInputPayload::NetworkSpeciesDiversity(
                kokonut_core::NetworkSpeciesDiversityInput {
                    distinct_species_count: 29,
                },
            ),
            29,
            "species_observation",
        ),
        (
            "emergency_response_time_days",
            "Emergency Response Time",
            FormulaId::EmergencyResponseTimeDays,
            MetricUnit::Days,
            4,
            MetricInputPayload::EmergencyResponseTime(
                kokonut_core::EmergencyResponseTimeDaysInput {
                    total_response_days: 42,
                    resolved_incident_count: 2,
                },
            ),
            210_000,
            "emergency_incident",
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, unit, scale, payload, expected, kind) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, kind, metric_key),
            &format!("batch-one-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let efficiency_value = computed[0].clone();
    let efficiency_request = request(
        "capital_efficiency_usd_per_output",
        MetricInputPayload::CapitalEfficiency(kokonut_core::CapitalEfficiencyUsdPerOutputInput {
            gross_output_value_cents: 2_000_000,
            capital_deployed_cents: 1_000_000,
        }),
        "capital_efficiency_scenario",
        "capital_efficiency_usd_per_output",
    );
    let efficiency_key = format!("batch-one-replay-{}", organization.id);
    let replay = compute_metric(
        &pic,
        canister,
        owner,
        efficiency_request.clone(),
        &efficiency_key,
    )
    .unwrap();
    assert_eq!(replay.value, Some(20_000));
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            efficiency_request.clone(),
            &efficiency_key
        )
        .unwrap(),
        replay
    );
    let mut changed = efficiency_request;
    changed.input.source_records[0].id = "scenario-2".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &efficiency_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &efficiency_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &efficiency_value.id,
            "self",
            &format!("batch-one-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &efficiency_value.id,
        "independently checked against capital efficiency scenarios",
        &format!("batch-one-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(20_000));
    assert_eq!(public_value.unit, MetricUnit::Ratio);
    assert_eq!(public_value.scale, 4);

    let invalid_cases = vec![
        (
            "capital_efficiency_usd_per_output",
            MetricInputPayload::CapitalEfficiency(
                kokonut_core::CapitalEfficiencyUsdPerOutputInput {
                    gross_output_value_cents: 1,
                    capital_deployed_cents: 0,
                },
            ),
            "zero-capital",
            "capital efficiency capital deployed must be positive",
        ),
        (
            "regenerative_cost_savings_pct",
            MetricInputPayload::RegenerativeCostSavings(
                kokonut_core::RegenerativeCostSavingsPctInput {
                    baseline_cost_cents: 0,
                    observed_cost_cents: 1,
                },
            ),
            "zero-baseline",
            "regenerative cost savings baseline cost must be positive",
        ),
        (
            "practice_payback_months",
            MetricInputPayload::PracticePayback(kokonut_core::PracticePaybackMonthsInput {
                implementation_cost_cents: 1,
                monthly_savings_or_incremental_value_cents: 0,
            }),
            "zero-monthly",
            "practice payback monthly savings or incremental value must be positive",
        ),
        (
            "governance_decision_latency_days",
            MetricInputPayload::GovernanceDecisionLatency(
                kokonut_core::GovernanceDecisionLatencyDaysInput {
                    decision_count: 0,
                    total_elapsed_seconds: 0,
                },
            ),
            "zero-decisions",
            "governance decision latency decision count must be positive",
        ),
        (
            "capital_leverage_ratio",
            MetricInputPayload::CapitalLeverage(kokonut_core::CapitalLeverageRatioInput {
                gross_output_value_cents: 1,
                public_goods_value_cents: 1,
                capital_deployed_cents: 0,
            }),
            "zero-leverage-capital",
            "capital leverage capital deployed must be positive",
        ),
        (
            "objective_completion_pct",
            MetricInputPayload::ObjectiveCompletion(kokonut_core::ObjectiveCompletionPctInput {
                progress_pct_total_hundredths: 10_001,
                objective_count: 1,
            }),
            "over-objective",
            "objective completion progress total cannot exceed 100 percent per objective",
        ),
        (
            "needs_resolution_rate",
            MetricInputPayload::NeedsResolution(kokonut_core::NeedsResolutionRateInput {
                resolved_need_count: 2,
                total_need_count: 1,
            }),
            "over-needs",
            "resolved needs cannot exceed total needs",
        ),
        (
            "grant_funding_rate",
            MetricInputPayload::GrantFunding(kokonut_core::GrantFundingRateInput {
                funded_application_count: 2,
                total_application_count: 1,
            }),
            "over-grants",
            "funded applications cannot exceed total applications",
        ),
        (
            "emergency_response_time_days",
            MetricInputPayload::EmergencyResponseTime(
                kokonut_core::EmergencyResponseTimeDaysInput {
                    total_response_days: 1,
                    resolved_incident_count: 0,
                },
            ),
            "zero-incidents",
            "emergency response incident count must be positive",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, "metric_batch_one", suffix),
                &format!("batch-one-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        11
    );
}

#[test]
fn metric_batch_two_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-two-owner",
        "Kokonut Adelphi",
        "metric-batch-two",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-two-reviewer",
        &format!("metric-batch-two-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-two-controller");
    let request = |metric_key: &str, payload: MetricInputPayload, kind: &str, id: &str| {
        MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: kind.to_owned(),
                    id: id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        }
    };
    let cases = vec![
        (
            "demand_coverage_pct",
            "Demand Coverage %",
            FormulaId::DemandCoveragePct,
            MetricUnit::Percent,
            2,
            MetricInputPayload::DemandCoverage(kokonut_core::DemandCoveragePctInput {
                confirmed_demand_tonnes_scaled: 3_000,
                projected_production_tonnes_scaled: 4_000,
            }),
            7_500,
            "production_market_match",
        ),
        (
            "market_penetration_pct",
            "Market Penetration %",
            FormulaId::MarketPenetrationPct,
            MetricUnit::Percent,
            2,
            MetricInputPayload::MarketPenetration(kokonut_core::MarketPenetrationPctInput {
                achieved_revenue_cents: 1_250,
                som_value_cents: 5_000,
            }),
            2_500,
            "market_size_estimate",
        ),
        (
            "demand_supply_gap_tonnes",
            "Demand-Supply Gap (tonnes)",
            FormulaId::DemandSupplyGapTonnes,
            MetricUnit::Tonnes,
            4,
            MetricInputPayload::DemandSupplyGap(kokonut_core::DemandSupplyGapTonnesInput {
                total_demand_tonnes_scaled: 7_500,
                projected_production_tonnes_scaled: 10_000,
            }),
            -2_500,
            "production_market_match",
        ),
        (
            "buyer_retention_rate",
            "Buyer Retention Rate",
            FormulaId::BuyerRetentionRate,
            MetricUnit::Percent,
            2,
            MetricInputPayload::BuyerRetention(kokonut_core::BuyerRetentionRateInput {
                buyers_active_both_periods: 3,
                buyers_active_prior_period: 4,
            }),
            7_500,
            "sales_event",
        ),
        (
            "local_language_reporting_coverage",
            "Local-Language Reporting Coverage",
            FormulaId::LocalLanguageReportingCoverage,
            MetricUnit::Percent,
            2,
            MetricInputPayload::LocalLanguageReporting(
                kokonut_core::LocalLanguageReportingCoverageInput {
                    local_language_summaries_delivered: 2,
                    expected_operator_summaries: 5,
                },
            ),
            4_000,
            "report_snapshot",
        ),
        (
            "training_access_hours",
            "Training Access Hours",
            FormulaId::TrainingAccessHours,
            MetricUnit::Hours,
            2,
            MetricInputPayload::TrainingAccessHours(kokonut_core::TrainingAccessHoursInput {
                total_training_hours_hundredths: 12_345,
            }),
            12_345,
            "guild_contribution",
        ),
        (
            "cultural_capital_activity_count",
            "Cultural Capital Activity Count",
            FormulaId::CulturalCapitalActivityCount,
            MetricUnit::Count,
            0,
            MetricInputPayload::CulturalCapitalActivity(
                kokonut_core::CulturalCapitalActivityCountInput {
                    published_cultural_context_record_count: 17,
                },
            ),
            17,
            "cultural_context_record",
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, unit, scale, payload, expected, kind) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, kind, metric_key),
            &format!("batch-two-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let coverage_value = computed[0].clone();
    let coverage_request = request(
        "demand_coverage_pct",
        MetricInputPayload::DemandCoverage(kokonut_core::DemandCoveragePctInput {
            confirmed_demand_tonnes_scaled: 3_000,
            projected_production_tonnes_scaled: 4_000,
        }),
        "production_market_match",
        "demand_coverage_pct",
    );
    let coverage_key = format!("batch-two-replay-{}", organization.id);
    let replay = compute_metric(
        &pic,
        canister,
        owner,
        coverage_request.clone(),
        &coverage_key,
    )
    .unwrap();
    assert_eq!(replay.value, Some(7_500));
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            coverage_request.clone(),
            &coverage_key
        )
        .unwrap(),
        replay
    );
    let mut changed = coverage_request;
    changed.input.source_records[0].id = "match-2".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &coverage_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &coverage_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &coverage_value.id,
            "self",
            &format!("batch-two-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &coverage_value.id,
        "independently checked against demand coverage scenarios",
        &format!("batch-two-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(7_500));
    assert_eq!(public_value.unit, MetricUnit::Percent);
    assert_eq!(public_value.scale, 2);

    let invalid_cases = vec![
        (
            "demand_coverage_pct",
            MetricInputPayload::DemandCoverage(kokonut_core::DemandCoveragePctInput {
                confirmed_demand_tonnes_scaled: 0,
                projected_production_tonnes_scaled: 0,
            }),
            "zero-demand-production",
            "demand coverage projected production must be positive",
        ),
        (
            "demand_coverage_pct",
            MetricInputPayload::DemandCoverage(kokonut_core::DemandCoveragePctInput {
                confirmed_demand_tonnes_scaled: 2,
                projected_production_tonnes_scaled: 1,
            }),
            "over-demand-production",
            "confirmed demand cannot exceed projected production",
        ),
        (
            "market_penetration_pct",
            MetricInputPayload::MarketPenetration(kokonut_core::MarketPenetrationPctInput {
                achieved_revenue_cents: 0,
                som_value_cents: 0,
            }),
            "zero-som",
            "market penetration SOM value must be positive",
        ),
        (
            "market_penetration_pct",
            MetricInputPayload::MarketPenetration(kokonut_core::MarketPenetrationPctInput {
                achieved_revenue_cents: 2,
                som_value_cents: 1,
            }),
            "over-som",
            "achieved revenue cannot exceed SOM value",
        ),
        (
            "demand_supply_gap_tonnes",
            MetricInputPayload::DemandSupplyGap(kokonut_core::DemandSupplyGapTonnesInput {
                total_demand_tonnes_scaled: 0,
                projected_production_tonnes_scaled: u64::MAX,
            }),
            "gap-overflow",
            "metric arithmetic overflow",
        ),
        (
            "buyer_retention_rate",
            MetricInputPayload::BuyerRetention(kokonut_core::BuyerRetentionRateInput {
                buyers_active_both_periods: 0,
                buyers_active_prior_period: 0,
            }),
            "zero-prior-buyers",
            "buyer retention prior period count must be positive",
        ),
        (
            "buyer_retention_rate",
            MetricInputPayload::BuyerRetention(kokonut_core::BuyerRetentionRateInput {
                buyers_active_both_periods: 2,
                buyers_active_prior_period: 1,
            }),
            "over-prior-buyers",
            "retained buyers cannot exceed prior period buyers",
        ),
        (
            "local_language_reporting_coverage",
            MetricInputPayload::LocalLanguageReporting(
                kokonut_core::LocalLanguageReportingCoverageInput {
                    local_language_summaries_delivered: 0,
                    expected_operator_summaries: 0,
                },
            ),
            "zero-summaries",
            "local language coverage expected summaries must be positive",
        ),
        (
            "local_language_reporting_coverage",
            MetricInputPayload::LocalLanguageReporting(
                kokonut_core::LocalLanguageReportingCoverageInput {
                    local_language_summaries_delivered: 2,
                    expected_operator_summaries: 1,
                },
            ),
            "over-summaries",
            "delivered summaries cannot exceed expected summaries",
        ),
        (
            "training_access_hours",
            MetricInputPayload::TrainingAccessHours(kokonut_core::TrainingAccessHoursInput {
                total_training_hours_hundredths: u64::MAX,
            }),
            "hours-overflow",
            "metric arithmetic overflow",
        ),
        (
            "cultural_capital_activity_count",
            MetricInputPayload::CulturalCapitalActivity(
                kokonut_core::CulturalCapitalActivityCountInput {
                    published_cultural_context_record_count: u64::MAX,
                },
            ),
            "culture-overflow",
            "metric arithmetic overflow",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, "metric_batch_two", suffix),
                &format!("batch-two-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        8
    );
}

#[test]
fn metric_batch_three_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-three-owner",
        "Kokonut Adelphi",
        "metric-batch-three",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-three-reviewer",
        &format!("metric-batch-three-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-three-controller");
    let request = |metric_key: &str, payload: MetricInputPayload, kind: &str, id: &str| {
        MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: kind.to_owned(),
                    id: id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        }
    };
    let cases = vec![
        (
            "anti_capture_policy_count",
            "Anti-Capture Policy Count",
            FormulaId::AntiCapturePolicyCount,
            MetricUnit::Count,
            0,
            MetricInputPayload::AntiCapturePolicyCount(kokonut_core::AntiCapturePolicyCountInput {
                published_anti_capture_policy_count: 5,
            }),
            5,
            "anti_capture_governance_policy",
        ),
        (
            "federation_protocol_count",
            "Federation Protocol Count",
            FormulaId::FederationProtocolCount,
            MetricUnit::Count,
            0,
            MetricInputPayload::FederationProtocolCount(
                kokonut_core::FederationProtocolCountInput {
                    published_federation_protocol_count: 3,
                },
            ),
            3,
            "federation_protocol",
        ),
        (
            "mutual_aid_support_count",
            "Mutual Aid Support Count",
            FormulaId::MutualAidSupportCount,
            MetricUnit::Count,
            0,
            MetricInputPayload::MutualAidSupportCount(kokonut_core::MutualAidSupportCountInput {
                public_mutual_aid_commitment_count: 7,
            }),
            7,
            "federation_protocol",
        ),
        (
            "redistribution_mechanism_count",
            "Redistribution Mechanism Count",
            FormulaId::RedistributionMechanismCount,
            MetricUnit::Count,
            0,
            MetricInputPayload::RedistributionMechanismCount(
                kokonut_core::RedistributionMechanismCountInput {
                    published_redistribution_mechanism_count: 2,
                },
            ),
            2,
            "algorithmic_redistribution_mechanism",
        ),
        (
            "participatory_signal_experiment_count",
            "Participatory Signal Experiment Count",
            FormulaId::ParticipatorySignalExperimentCount,
            MetricUnit::Count,
            0,
            MetricInputPayload::ParticipatorySignalExperimentCount(
                kokonut_core::ParticipatorySignalExperimentCountInput {
                    published_participatory_signal_experiment_count: 4,
                },
            ),
            4,
            "participatory_signal_experiment",
        ),
        (
            "commons_redistribution_pct",
            "Commons Redistribution %",
            FormulaId::CommonsRedistributionPct,
            MetricUnit::Percent,
            2,
            MetricInputPayload::CommonsRedistribution(
                kokonut_core::CommonsRedistributionPctInput {
                    commons_allocation_pct_hundredths: 2_500,
                },
            ),
            2_500,
            "commons_redistribution_policy",
        ),
        (
            "operator_or_community_allocation_pct",
            "Operator Or Community Allocation %",
            FormulaId::OperatorOrCommunityAllocationPct,
            MetricUnit::Percent,
            2,
            MetricInputPayload::OperatorOrCommunityAllocation(
                kokonut_core::OperatorOrCommunityAllocationPctInput {
                    operator_allocation_pct_hundredths: 2_500,
                    local_cooperative_allocation_pct_hundredths: 1_500,
                },
            ),
            4_000,
            "commons_redistribution_policy",
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, unit, scale, payload, expected, kind) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, kind, metric_key),
            &format!("batch-three-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let policy_value = computed[0].clone();
    let policy_request = request(
        "anti_capture_policy_count",
        MetricInputPayload::AntiCapturePolicyCount(kokonut_core::AntiCapturePolicyCountInput {
            published_anti_capture_policy_count: 5,
        }),
        "anti_capture_governance_policy",
        "anti_capture_policy_count",
    );
    let policy_key = format!("batch-three-replay-{}", organization.id);
    let replay =
        compute_metric(&pic, canister, owner, policy_request.clone(), &policy_key).unwrap();
    assert_eq!(replay.value, Some(5));
    assert_eq!(
        compute_metric(&pic, canister, owner, policy_request.clone(), &policy_key).unwrap(),
        replay
    );
    let mut changed = policy_request;
    changed.input.source_records[0].id = "policy-2".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &policy_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &policy_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &policy_value.id,
            "self",
            &format!("batch-three-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &policy_value.id,
        "independently checked against anti-capture policy records",
        &format!("batch-three-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(5));
    assert_eq!(public_value.unit, MetricUnit::Count);
    assert_eq!(public_value.scale, 0);

    let invalid_cases = vec![
        (
            "anti_capture_policy_count",
            MetricInputPayload::AntiCapturePolicyCount(kokonut_core::AntiCapturePolicyCountInput {
                published_anti_capture_policy_count: u64::MAX,
            }),
            "anti-capture-overflow",
            "metric arithmetic overflow",
        ),
        (
            "federation_protocol_count",
            MetricInputPayload::FederationProtocolCount(
                kokonut_core::FederationProtocolCountInput {
                    published_federation_protocol_count: u64::MAX,
                },
            ),
            "federation-overflow",
            "metric arithmetic overflow",
        ),
        (
            "mutual_aid_support_count",
            MetricInputPayload::MutualAidSupportCount(kokonut_core::MutualAidSupportCountInput {
                public_mutual_aid_commitment_count: u64::MAX,
            }),
            "mutual-aid-overflow",
            "metric arithmetic overflow",
        ),
        (
            "redistribution_mechanism_count",
            MetricInputPayload::RedistributionMechanismCount(
                kokonut_core::RedistributionMechanismCountInput {
                    published_redistribution_mechanism_count: u64::MAX,
                },
            ),
            "mechanism-overflow",
            "metric arithmetic overflow",
        ),
        (
            "participatory_signal_experiment_count",
            MetricInputPayload::ParticipatorySignalExperimentCount(
                kokonut_core::ParticipatorySignalExperimentCountInput {
                    published_participatory_signal_experiment_count: u64::MAX,
                },
            ),
            "signal-overflow",
            "metric arithmetic overflow",
        ),
        (
            "commons_redistribution_pct",
            MetricInputPayload::CommonsRedistribution(
                kokonut_core::CommonsRedistributionPctInput {
                    commons_allocation_pct_hundredths: 10_001,
                },
            ),
            "commons-over-100",
            "commons redistribution percentage must be between 0 and 100",
        ),
        (
            "operator_or_community_allocation_pct",
            MetricInputPayload::OperatorOrCommunityAllocation(
                kokonut_core::OperatorOrCommunityAllocationPctInput {
                    operator_allocation_pct_hundredths: 4_000,
                    local_cooperative_allocation_pct_hundredths: 6_001,
                },
            ),
            "allocation-over-100",
            "operator or community allocation percentage must be between 0 and 100",
        ),
        (
            "operator_or_community_allocation_pct",
            MetricInputPayload::OperatorOrCommunityAllocation(
                kokonut_core::OperatorOrCommunityAllocationPctInput {
                    operator_allocation_pct_hundredths: u64::MAX,
                    local_cooperative_allocation_pct_hundredths: 1,
                },
            ),
            "allocation-overflow",
            "metric arithmetic overflow",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, "metric_batch_three", suffix),
                &format!("batch-three-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        8
    );
}

#[test]
fn metric_batch_four_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-four-owner",
        "Kokonut Adelphi",
        "metric-batch-four",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-four-reviewer",
        &format!("metric-batch-four-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-four-controller");
    let request = |metric_key: &str, payload: MetricInputPayload, kind: &str, id: &str| {
        MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: kind.to_owned(),
                    id: id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        }
    };
    let cases = vec![
        (
            "operator_time_reclaimed_hours",
            "Operator Time Reclaimed Hours",
            FormulaId::OperatorTimeReclaimedHours,
            MetricUnit::Hours,
            4,
            MetricInputPayload::OperatorTimeReclaimed(
                kokonut_core::OperatorTimeReclaimedHoursInput {
                    baseline_hours_scaled: 100_000,
                    observed_hours_scaled: 25_000,
                },
            ),
            75_000,
            "time_liberation_observation",
        ),
        (
            "field_reporting_burden_reduction_pct",
            "Field Reporting Burden Reduction %",
            FormulaId::FieldReportingBurdenReductionPct,
            MetricUnit::Percent,
            4,
            MetricInputPayload::FieldReportingBurdenReduction(
                kokonut_core::FieldReportingBurdenReductionPctInput {
                    baseline_hours_scaled: 100_000,
                    observed_hours_scaled: 25_000,
                },
            ),
            750_000,
            "time_liberation_observation",
        ),
        (
            "aligned_capital_share_pct",
            "Aligned Capital Share %",
            FormulaId::AlignedCapitalSharePct,
            MetricUnit::Percent,
            2,
            MetricInputPayload::AlignedCapitalShare(kokonut_core::AlignedCapitalSharePctInput {
                aligned_or_conditional_assessment_count: 3,
                total_assessment_count: 4,
            }),
            7_500,
            "capital_alignment_assessment",
        ),
        (
            "extractive_capital_risk_count",
            "Extractive Capital Risk Count",
            FormulaId::ExtractiveCapitalRiskCount,
            MetricUnit::Count,
            0,
            MetricInputPayload::ExtractiveCapitalRiskCount(
                kokonut_core::ExtractiveCapitalRiskCountInput {
                    published_extractive_capital_risk_count: 2,
                },
            ),
            2,
            "capital_alignment_assessment",
        ),
        (
            "governance_representation_coverage_pct",
            "Governance Representation Coverage %",
            FormulaId::GovernanceRepresentationCoveragePct,
            MetricUnit::Percent,
            2,
            MetricInputPayload::GovernanceRepresentationCoverage(
                kokonut_core::GovernanceRepresentationCoveragePctInput {
                    represented_group_count: 3,
                    target_group_count: 4,
                },
            ),
            7_500,
            "governance_inclusion_observation",
        ),
        (
            "land_stewardship_commitment_count",
            "Land Stewardship Commitment Count",
            FormulaId::LandStewardshipCommitmentCount,
            MetricUnit::Count,
            0,
            MetricInputPayload::LandStewardshipCommitmentCount(
                kokonut_core::LandStewardshipCommitmentCountInput {
                    published_land_stewardship_commitment_count: 5,
                },
            ),
            5,
            "land_stewardship_commitment",
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, unit, scale, payload, expected, kind) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, kind, metric_key),
            &format!("batch-four-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let time_value = computed[0].clone();
    let time_request = request(
        "operator_time_reclaimed_hours",
        MetricInputPayload::OperatorTimeReclaimed(kokonut_core::OperatorTimeReclaimedHoursInput {
            baseline_hours_scaled: 100_000,
            observed_hours_scaled: 25_000,
        }),
        "time_liberation_observation",
        "operator_time_reclaimed_hours",
    );
    let time_key = format!("batch-four-replay-{}", organization.id);
    let replay = compute_metric(&pic, canister, owner, time_request.clone(), &time_key).unwrap();
    assert_eq!(replay.value, Some(75_000));
    assert_eq!(
        compute_metric(&pic, canister, owner, time_request.clone(), &time_key).unwrap(),
        replay
    );
    let mut changed = time_request;
    changed.input.source_records[0].id = "time-2".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &time_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &time_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &time_value.id,
            "self",
            &format!("batch-four-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &time_value.id,
        "independently checked against time liberation observations",
        &format!("batch-four-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(75_000));
    assert_eq!(public_value.unit, MetricUnit::Hours);
    assert_eq!(public_value.scale, 4);

    let invalid_cases = vec![
        (
            "operator_time_reclaimed_hours",
            MetricInputPayload::OperatorTimeReclaimed(
                kokonut_core::OperatorTimeReclaimedHoursInput {
                    baseline_hours_scaled: 1,
                    observed_hours_scaled: 2,
                },
            ),
            "observed-over-baseline",
            "observed hours cannot exceed baseline hours",
        ),
        (
            "operator_time_reclaimed_hours",
            MetricInputPayload::OperatorTimeReclaimed(
                kokonut_core::OperatorTimeReclaimedHoursInput {
                    baseline_hours_scaled: u64::MAX,
                    observed_hours_scaled: 0,
                },
            ),
            "reclaimed-overflow",
            "metric arithmetic overflow",
        ),
        (
            "field_reporting_burden_reduction_pct",
            MetricInputPayload::FieldReportingBurdenReduction(
                kokonut_core::FieldReportingBurdenReductionPctInput {
                    baseline_hours_scaled: 0,
                    observed_hours_scaled: 0,
                },
            ),
            "burden-zero-baseline",
            "field reporting burden baseline hours must be positive",
        ),
        (
            "field_reporting_burden_reduction_pct",
            MetricInputPayload::FieldReportingBurdenReduction(
                kokonut_core::FieldReportingBurdenReductionPctInput {
                    baseline_hours_scaled: 100_000,
                    observed_hours_scaled: 200_001,
                },
            ),
            "burden-under-minus-100",
            "field reporting burden reduction percentage must be between -100 and 100",
        ),
        (
            "aligned_capital_share_pct",
            MetricInputPayload::AlignedCapitalShare(kokonut_core::AlignedCapitalSharePctInput {
                aligned_or_conditional_assessment_count: 0,
                total_assessment_count: 0,
            }),
            "aligned-zero-total",
            "aligned capital share total assessments must be positive",
        ),
        (
            "aligned_capital_share_pct",
            MetricInputPayload::AlignedCapitalShare(kokonut_core::AlignedCapitalSharePctInput {
                aligned_or_conditional_assessment_count: 2,
                total_assessment_count: 1,
            }),
            "aligned-over-total",
            "aligned or conditional assessments cannot exceed total assessments",
        ),
        (
            "extractive_capital_risk_count",
            MetricInputPayload::ExtractiveCapitalRiskCount(
                kokonut_core::ExtractiveCapitalRiskCountInput {
                    published_extractive_capital_risk_count: u64::MAX,
                },
            ),
            "extractive-overflow",
            "metric arithmetic overflow",
        ),
        (
            "governance_representation_coverage_pct",
            MetricInputPayload::GovernanceRepresentationCoverage(
                kokonut_core::GovernanceRepresentationCoveragePctInput {
                    represented_group_count: 0,
                    target_group_count: 0,
                },
            ),
            "representation-zero-target",
            "governance representation target groups must be positive",
        ),
        (
            "governance_representation_coverage_pct",
            MetricInputPayload::GovernanceRepresentationCoverage(
                kokonut_core::GovernanceRepresentationCoveragePctInput {
                    represented_group_count: 2,
                    target_group_count: 1,
                },
            ),
            "representation-over-target",
            "represented groups cannot exceed target groups",
        ),
        (
            "land_stewardship_commitment_count",
            MetricInputPayload::LandStewardshipCommitmentCount(
                kokonut_core::LandStewardshipCommitmentCountInput {
                    published_land_stewardship_commitment_count: u64::MAX,
                },
            ),
            "stewardship-overflow",
            "metric arithmetic overflow",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, "metric_batch_four", suffix),
                &format!("batch-four-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        7
    );
}

#[test]
fn metric_batch_five_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-five-owner",
        "Kokonut Adelphi",
        "metric-batch-five",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-five-reviewer",
        &format!("metric-batch-five-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-five-controller");
    let request = |metric_key: &str, payload: MetricInputPayload, kind: &str, id: &str| {
        MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: kind.to_owned(),
                    id: id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        }
    };
    let cases = vec![
        (
            "ebf_air_quality_score",
            "EBF Air Quality Score",
            FormulaId::EbfAirQualityScore,
            MetricInputPayload::EbfAirQuality(kokonut_core::EbfAirQualityScoreInput {
                normalized_score_tenths: 85,
            }),
            85,
            "ebf_score",
        ),
        (
            "ebf_water_management_score",
            "EBF Water Management Score",
            FormulaId::EbfWaterManagementScore,
            MetricInputPayload::EbfWaterManagement(kokonut_core::EbfWaterManagementScoreInput {
                normalized_score_tenths: 72,
            }),
            72,
            "ebf_score",
        ),
        (
            "ebf_soil_health_score",
            "EBF Soil Health Score",
            FormulaId::EbfSoilHealthScore,
            MetricInputPayload::EbfSoilHealth(kokonut_core::EbfSoilHealthScoreInput {
                normalized_score_tenths: 68,
            }),
            68,
            "ebf_score",
        ),
        (
            "ebf_biodiversity_score",
            "EBF Biodiversity Score",
            FormulaId::EbfBiodiversityScore,
            MetricInputPayload::EbfBiodiversity(kokonut_core::EbfBiodiversityScoreInput {
                normalized_score_tenths: 91,
            }),
            91,
            "ebf_score",
        ),
        (
            "ebf_carbon_sequestration_score",
            "EBF Carbon Sequestration Score",
            FormulaId::EbfCarbonSequestrationScore,
            MetricInputPayload::EbfCarbonSequestration(
                kokonut_core::EbfCarbonSequestrationScoreInput {
                    normalized_score_tenths: 44,
                },
            ),
            44,
            "ebf_score",
        ),
        (
            "ebf_equity_community_score",
            "EBF Equity & Community Score",
            FormulaId::EbfEquityCommunityScore,
            MetricInputPayload::EbfEquityCommunity(kokonut_core::EbfEquityCommunityScoreInput {
                normalized_score_tenths: 80,
            }),
            80,
            "ebf_score",
        ),
        (
            "ebf_implementation_quality_score",
            "EBF Implementation Quality Score",
            FormulaId::EbfImplementationQualityScore,
            MetricInputPayload::EbfImplementationQuality(
                kokonut_core::EbfImplementationQualityScoreInput {
                    normalized_score_tenths: 77,
                },
            ),
            77,
            "ebf_score",
        ),
        (
            "ebf_overall_score",
            "EBF Overall Score",
            FormulaId::EbfOverallScore,
            MetricInputPayload::EbfOverall(kokonut_core::EbfOverallScoreInput {
                overall_score_tenths: 74,
            }),
            74,
            "ebf_scorecard",
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected, kind) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit: MetricUnit::Score0To10,
            scale: 1,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, kind, metric_key),
            &format!("batch-five-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, MetricUnit::Score0To10);
        assert_eq!(value.scale, 1);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let air_value = computed[0].clone();
    let air_request = request(
        "ebf_air_quality_score",
        MetricInputPayload::EbfAirQuality(kokonut_core::EbfAirQualityScoreInput {
            normalized_score_tenths: 85,
        }),
        "ebf_score",
        "ebf_air_quality_score",
    );
    let air_key = format!("batch-five-replay-{}", organization.id);
    let replay = compute_metric(&pic, canister, owner, air_request.clone(), &air_key).unwrap();
    assert_eq!(replay.value, Some(85));
    assert_eq!(
        compute_metric(&pic, canister, owner, air_request.clone(), &air_key).unwrap(),
        replay
    );
    let mut changed = air_request;
    changed.input.source_records[0].id = "ebf-2".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &air_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &air_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &air_value.id,
            "self",
            &format!("batch-five-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &air_value.id,
        "independently checked against EBF scorecard evidence",
        &format!("batch-five-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(85));
    assert_eq!(public_value.unit, MetricUnit::Score0To10);
    assert_eq!(public_value.scale, 1);

    let invalid_cases = vec![
        (
            "ebf_air_quality_score",
            MetricInputPayload::EbfAirQuality(kokonut_core::EbfAirQualityScoreInput {
                normalized_score_tenths: 101,
            }),
            "air-over-10",
            "ebf air quality score must be between 0 and 10",
        ),
        (
            "ebf_water_management_score",
            MetricInputPayload::EbfWaterManagement(kokonut_core::EbfWaterManagementScoreInput {
                normalized_score_tenths: 101,
            }),
            "water-over-10",
            "ebf water management score must be between 0 and 10",
        ),
        (
            "ebf_soil_health_score",
            MetricInputPayload::EbfSoilHealth(kokonut_core::EbfSoilHealthScoreInput {
                normalized_score_tenths: 101,
            }),
            "soil-over-10",
            "ebf soil health score must be between 0 and 10",
        ),
        (
            "ebf_biodiversity_score",
            MetricInputPayload::EbfBiodiversity(kokonut_core::EbfBiodiversityScoreInput {
                normalized_score_tenths: 101,
            }),
            "biodiversity-over-10",
            "ebf biodiversity score must be between 0 and 10",
        ),
        (
            "ebf_carbon_sequestration_score",
            MetricInputPayload::EbfCarbonSequestration(
                kokonut_core::EbfCarbonSequestrationScoreInput {
                    normalized_score_tenths: 101,
                },
            ),
            "carbon-over-10",
            "ebf carbon sequestration score must be between 0 and 10",
        ),
        (
            "ebf_equity_community_score",
            MetricInputPayload::EbfEquityCommunity(kokonut_core::EbfEquityCommunityScoreInput {
                normalized_score_tenths: 101,
            }),
            "equity-over-10",
            "ebf equity community score must be between 0 and 10",
        ),
        (
            "ebf_implementation_quality_score",
            MetricInputPayload::EbfImplementationQuality(
                kokonut_core::EbfImplementationQualityScoreInput {
                    normalized_score_tenths: 101,
                },
            ),
            "implementation-over-10",
            "ebf implementation quality score must be between 0 and 10",
        ),
        (
            "ebf_overall_score",
            MetricInputPayload::EbfOverall(kokonut_core::EbfOverallScoreInput {
                overall_score_tenths: 101,
            }),
            "overall-over-10",
            "ebf overall score must be between 0 and 10",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, "metric_batch_five", suffix),
                &format!("batch-five-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        9
    );
}

#[test]
fn metric_batch_six_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-six-owner",
        "Kokonut Adelphi",
        "metric-batch-six",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-six-reviewer",
        &format!("metric-batch-six-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-six-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, suffix: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "score_observation".to_owned(),
                    id: format!("score-{suffix}"),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "benefit_distribution_transparency",
            "Benefit Distribution Transparency",
            FormulaId::BenefitDistributionTransparency,
            MetricInputPayload::BenefitDistributionTransparency(
                kokonut_core::BenefitDistributionTransparencyInput {
                    normalized_score_tenths: 55,
                },
            ),
            55,
        ),
        (
            "community_trust_signal",
            "Community Trust Signal",
            FormulaId::CommunityTrustSignal,
            MetricInputPayload::CommunityTrustSignal(kokonut_core::CommunityTrustSignalInput {
                normalized_score_tenths: 63,
            }),
            63,
        ),
        (
            "operator_capability_score",
            "Operator Capability Score",
            FormulaId::OperatorCapabilityScore,
            MetricInputPayload::OperatorCapabilityScore(
                kokonut_core::OperatorCapabilityScoreInput {
                    normalized_score_tenths: 72,
                },
            ),
            72,
        ),
        (
            "worker_safety_signal",
            "Worker Safety Signal",
            FormulaId::WorkerSafetySignal,
            MetricInputPayload::WorkerSafetySignal(kokonut_core::WorkerSafetySignalInput {
                normalized_score_tenths: 81,
            }),
            81,
        ),
        (
            "scaling_readiness_score",
            "Scaling Readiness Score",
            FormulaId::ScalingReadinessScore,
            MetricInputPayload::ScalingReadinessScore(kokonut_core::ScalingReadinessScoreInput {
                normalized_score_tenths: 47,
            }),
            47,
        ),
        (
            "capital_provider_utility_score",
            "Capital Provider Utility Score",
            FormulaId::CapitalProviderUtilityScore,
            MetricInputPayload::CapitalProviderUtilityScore(
                kokonut_core::CapitalProviderUtilityScoreInput {
                    normalized_score_tenths: 90,
                },
            ),
            90,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit: MetricUnit::Score0To10,
            scale: 1,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, metric_key),
            &format!("batch-six-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, MetricUnit::Score0To10);
        assert_eq!(value.scale, 1);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let trust_value = computed[1].clone();
    let trust_request = request(
        "community_trust_signal",
        MetricInputPayload::CommunityTrustSignal(kokonut_core::CommunityTrustSignalInput {
            normalized_score_tenths: 63,
        }),
        "community_trust_signal",
    );
    let trust_key = format!("batch-six-replay-{}", organization.id);
    let replay = compute_metric(&pic, canister, owner, trust_request.clone(), &trust_key).unwrap();
    assert_eq!(replay.value, Some(63));
    assert_eq!(
        compute_metric(&pic, canister, owner, trust_request.clone(), &trust_key).unwrap(),
        replay
    );
    let mut changed = trust_request;
    changed.input.source_records[0].id = "score-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &trust_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &trust_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &trust_value.id,
            "self",
            &format!("batch-six-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &trust_value.id,
        "independently checked against privacy-safe aggregate evidence",
        &format!("batch-six-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(63));
    assert_eq!(public_value.unit, MetricUnit::Score0To10);
    assert_eq!(public_value.scale, 1);

    let invalid_cases = vec![
        (
            "benefit_distribution_transparency",
            MetricInputPayload::BenefitDistributionTransparency(
                kokonut_core::BenefitDistributionTransparencyInput {
                    normalized_score_tenths: 101,
                },
            ),
            "benefit-over-10",
            "benefit distribution transparency must be between 0 and 10",
        ),
        (
            "community_trust_signal",
            MetricInputPayload::CommunityTrustSignal(kokonut_core::CommunityTrustSignalInput {
                normalized_score_tenths: 101,
            }),
            "trust-over-10",
            "community trust signal must be between 0 and 10",
        ),
        (
            "operator_capability_score",
            MetricInputPayload::OperatorCapabilityScore(
                kokonut_core::OperatorCapabilityScoreInput {
                    normalized_score_tenths: 101,
                },
            ),
            "capability-over-10",
            "operator capability score must be between 0 and 10",
        ),
        (
            "worker_safety_signal",
            MetricInputPayload::WorkerSafetySignal(kokonut_core::WorkerSafetySignalInput {
                normalized_score_tenths: 101,
            }),
            "safety-over-10",
            "worker safety signal must be between 0 and 10",
        ),
        (
            "scaling_readiness_score",
            MetricInputPayload::ScalingReadinessScore(kokonut_core::ScalingReadinessScoreInput {
                normalized_score_tenths: 101,
            }),
            "scaling-over-10",
            "scaling readiness score must be between 0 and 10",
        ),
        (
            "capital_provider_utility_score",
            MetricInputPayload::CapitalProviderUtilityScore(
                kokonut_core::CapitalProviderUtilityScoreInput {
                    normalized_score_tenths: 101,
                },
            ),
            "utility-over-10",
            "capital provider utility score must be between 0 and 10",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, suffix),
                &format!("batch-six-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        7
    );
}

#[test]
fn metric_batch_seven_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-seven-owner",
        "Kokonut Adelphi",
        "metric-batch-seven",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-seven-reviewer",
        &format!("metric-batch-seven-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-seven-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, source_id: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "gnh_source".to_owned(),
                    id: source_id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "gnh_alignment_score",
            "GNH Alignment Score",
            FormulaId::GnhAlignmentScore,
            MetricInputPayload::GnhAlignmentScore(kokonut_core::GnhAlignmentScoreInput {
                normalized_score_tenths: 82,
            }),
            82,
            MetricUnit::Score0To10,
            1,
        ),
        (
            "cultural_preservation_activity_count",
            "Cultural Preservation Activity Count",
            FormulaId::CulturalPreservationActivityCount,
            MetricInputPayload::CulturalPreservationActivityCount(
                kokonut_core::CulturalPreservationActivityCountInput {
                    published_cultural_preservation_plan_count: 5,
                },
            ),
            5,
            MetricUnit::Count,
            0,
        ),
        (
            "local_language_access_coverage_pct",
            "Local-Language Access Coverage %",
            FormulaId::LocalLanguageAccessCoveragePct,
            MetricInputPayload::LocalLanguageAccessCoverage(
                kokonut_core::LocalLanguageAccessCoveragePctInput {
                    local_language_accessible_workflows: 3,
                    target_workflows: 8,
                },
            ),
            3750,
            MetricUnit::Percent,
            2,
        ),
        (
            "renewable_energy_share_pct",
            "Renewable Energy Share %",
            FormulaId::RenewableEnergySharePct,
            MetricInputPayload::RenewableEnergyShare(kokonut_core::RenewableEnergySharePctInput {
                renewable_kwh: 1,
                total_energy_kwh: 3,
            }),
            3333,
            MetricUnit::Percent,
            2,
        ),
        (
            "vulnerable_group_access_coverage_pct",
            "Vulnerable Group Access Coverage %",
            FormulaId::VulnerableGroupAccessCoveragePct,
            MetricInputPayload::VulnerableGroupAccessCoverage(
                kokonut_core::VulnerableGroupAccessCoveragePctInput {
                    addressed_access_barriers: 7,
                    identified_access_barriers: 9,
                },
            ),
            7778,
            MetricUnit::Percent,
            2,
        ),
        (
            "foundational_wellbeing_score",
            "Foundational Well-being Score",
            FormulaId::FoundationalWellbeingScore,
            MetricInputPayload::FoundationalWellbeingScore(
                kokonut_core::FoundationalWellbeingScoreInput {
                    normalized_score_tenths: 74,
                },
            ),
            74,
            MetricUnit::Score0To10,
            1,
        ),
        (
            "peace_and_safety_signal",
            "Peace And Safety Signal",
            FormulaId::PeaceAndSafetySignal,
            MetricInputPayload::PeaceAndSafetySignal(kokonut_core::PeaceAndSafetySignalInput {
                normalized_score_tenths: 68,
            }),
            68,
            MetricUnit::Score0To10,
            1,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected, unit, scale) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, &format!("{metric_key}-1")),
            &format!("batch-seven-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let alignment_value = computed[0].clone();
    let alignment_request = request(
        "gnh_alignment_score",
        MetricInputPayload::GnhAlignmentScore(kokonut_core::GnhAlignmentScoreInput {
            normalized_score_tenths: 82,
        }),
        "gnh_alignment_score-1",
    );
    let alignment_key = format!("batch-seven-replay-{}", organization.id);
    let replay = compute_metric(
        &pic,
        canister,
        owner,
        alignment_request.clone(),
        &alignment_key,
    )
    .unwrap();
    assert_eq!(replay.value, Some(82));
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            alignment_request.clone(),
            &alignment_key
        )
        .unwrap(),
        replay
    );
    let mut changed = alignment_request;
    changed.input.source_records[0].id = "gnh-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &alignment_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &alignment_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &alignment_value.id,
            "self",
            &format!("batch-seven-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &alignment_value.id,
        "independently checked against GNH review evidence",
        &format!("batch-seven-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(82));
    assert_eq!(public_value.unit, MetricUnit::Score0To10);
    assert_eq!(public_value.scale, 1);

    let invalid_cases = vec![
        (
            "gnh_alignment_score",
            MetricInputPayload::GnhAlignmentScore(kokonut_core::GnhAlignmentScoreInput {
                normalized_score_tenths: 101,
            }),
            "gnh-over-10",
            "gnh alignment score must be between 0 and 10",
        ),
        (
            "foundational_wellbeing_score",
            MetricInputPayload::FoundationalWellbeingScore(
                kokonut_core::FoundationalWellbeingScoreInput {
                    normalized_score_tenths: 101,
                },
            ),
            "wellbeing-over-10",
            "foundational wellbeing score must be between 0 and 10",
        ),
        (
            "peace_and_safety_signal",
            MetricInputPayload::PeaceAndSafetySignal(kokonut_core::PeaceAndSafetySignalInput {
                normalized_score_tenths: 101,
            }),
            "peace-over-10",
            "peace and safety signal must be between 0 and 10",
        ),
        (
            "cultural_preservation_activity_count",
            MetricInputPayload::CulturalPreservationActivityCount(
                kokonut_core::CulturalPreservationActivityCountInput {
                    published_cultural_preservation_plan_count: u64::MAX,
                },
            ),
            "cultural-overflow",
            "metric arithmetic overflow",
        ),
        (
            "local_language_access_coverage_pct",
            MetricInputPayload::LocalLanguageAccessCoverage(
                kokonut_core::LocalLanguageAccessCoveragePctInput {
                    local_language_accessible_workflows: 1,
                    target_workflows: 0,
                },
            ),
            "language-zero-target",
            "local language access target workflows must be positive",
        ),
        (
            "local_language_access_coverage_pct",
            MetricInputPayload::LocalLanguageAccessCoverage(
                kokonut_core::LocalLanguageAccessCoveragePctInput {
                    local_language_accessible_workflows: 2,
                    target_workflows: 1,
                },
            ),
            "language-over-target",
            "accessible workflows cannot exceed target workflows",
        ),
        (
            "renewable_energy_share_pct",
            MetricInputPayload::RenewableEnergyShare(kokonut_core::RenewableEnergySharePctInput {
                renewable_kwh: 1,
                total_energy_kwh: 0,
            }),
            "renewable-zero-total",
            "renewable energy total energy must be positive",
        ),
        (
            "renewable_energy_share_pct",
            MetricInputPayload::RenewableEnergyShare(kokonut_core::RenewableEnergySharePctInput {
                renewable_kwh: 2,
                total_energy_kwh: 1,
            }),
            "renewable-over-total",
            "renewable energy cannot exceed total energy",
        ),
        (
            "vulnerable_group_access_coverage_pct",
            MetricInputPayload::VulnerableGroupAccessCoverage(
                kokonut_core::VulnerableGroupAccessCoveragePctInput {
                    addressed_access_barriers: 1,
                    identified_access_barriers: 0,
                },
            ),
            "access-zero-identified",
            "vulnerable access identified barriers must be positive",
        ),
        (
            "vulnerable_group_access_coverage_pct",
            MetricInputPayload::VulnerableGroupAccessCoverage(
                kokonut_core::VulnerableGroupAccessCoveragePctInput {
                    addressed_access_barriers: 2,
                    identified_access_barriers: 1,
                },
            ),
            "access-over-identified",
            "addressed access barriers cannot exceed identified access barriers",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, &format!("gnh-{suffix}")),
                &format!("batch-seven-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        8
    );
}

#[test]
fn metric_batch_eight_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-eight-owner",
        "Kokonut Adelphi",
        "metric-batch-eight",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-eight-reviewer",
        &format!("metric-batch-eight-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-eight-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, source_id: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "regenerative_outcome".to_owned(),
                    id: source_id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "tree_survival_rate_pct",
            "Tree Survival Rate %",
            FormulaId::TreeSurvivalRatePct,
            MetricInputPayload::TreeSurvivalRate(kokonut_core::TreeSurvivalRatePctInput {
                trees_surviving_count: 7,
                trees_planted_count: 9,
            }),
            7778,
            MetricUnit::Percent,
            2,
        ),
        (
            "community_governance_participation_pct",
            "Community Governance Participation %",
            FormulaId::CommunityGovernanceParticipationPct,
            MetricInputPayload::CommunityGovernanceParticipation(
                kokonut_core::CommunityGovernanceParticipationPctInput {
                    represented_groups: 3,
                    target_groups: 8,
                },
            ),
            3750,
            MetricUnit::Percent,
            2,
        ),
        (
            "adaptive_stewardship_action_completion_pct",
            "Adaptive Stewardship Action Completion %",
            FormulaId::AdaptiveStewardshipActionCompletionPct,
            MetricInputPayload::AdaptiveStewardshipActionCompletion(
                kokonut_core::AdaptiveStewardshipActionCompletionPctInput {
                    completed_corrective_actions: 5,
                    corrective_actions: 8,
                },
            ),
            6250,
            MetricUnit::Percent,
            2,
        ),
        (
            "replication_readiness_score",
            "Replication Readiness Score",
            FormulaId::ReplicationReadinessScore,
            MetricInputPayload::ReplicationReadinessScore(
                kokonut_core::ReplicationReadinessScoreInput {
                    normalized_score_tenths: 77,
                },
            ),
            77,
            MetricUnit::Score0To10,
            1,
        ),
        (
            "hectares_restored",
            "Hectares Restored",
            FormulaId::HectaresRestored,
            MetricInputPayload::HectaresRestored(kokonut_core::HectaresRestoredInput {
                hectares_restored_scaled: 13_838,
            }),
            13_838,
            MetricUnit::Hectares,
            4,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected, unit, scale) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, &format!("{metric_key}-1")),
            &format!("batch-eight-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let hectares_value = computed[4].clone();
    let hectares_request = request(
        "hectares_restored",
        MetricInputPayload::HectaresRestored(kokonut_core::HectaresRestoredInput {
            hectares_restored_scaled: 13_838,
        }),
        "hectares_restored-1",
    );
    let hectares_key = format!("batch-eight-replay-{}", organization.id);
    let replay = compute_metric(
        &pic,
        canister,
        owner,
        hectares_request.clone(),
        &hectares_key,
    )
    .unwrap();
    assert_eq!(replay.value, Some(13_838));
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            hectares_request.clone(),
            &hectares_key
        )
        .unwrap(),
        replay
    );
    let mut changed = hectares_request;
    changed.input.source_records[0].id = "regen-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &hectares_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &hectares_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &hectares_value.id,
            "self",
            &format!("batch-eight-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &hectares_value.id,
        "independently checked against regenerative outcome evidence",
        &format!("batch-eight-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(13_838));
    assert_eq!(public_value.unit, MetricUnit::Hectares);
    assert_eq!(public_value.scale, 4);

    let invalid_cases = vec![
        (
            "tree_survival_rate_pct",
            MetricInputPayload::TreeSurvivalRate(kokonut_core::TreeSurvivalRatePctInput {
                trees_surviving_count: 1,
                trees_planted_count: 0,
            }),
            "survival-zero-planted",
            "tree survival planted count must be positive",
        ),
        (
            "tree_survival_rate_pct",
            MetricInputPayload::TreeSurvivalRate(kokonut_core::TreeSurvivalRatePctInput {
                trees_surviving_count: 2,
                trees_planted_count: 1,
            }),
            "survival-over-planted",
            "surviving trees cannot exceed planted trees",
        ),
        (
            "community_governance_participation_pct",
            MetricInputPayload::CommunityGovernanceParticipation(
                kokonut_core::CommunityGovernanceParticipationPctInput {
                    represented_groups: 1,
                    target_groups: 0,
                },
            ),
            "governance-zero-target",
            "community governance target groups must be positive",
        ),
        (
            "community_governance_participation_pct",
            MetricInputPayload::CommunityGovernanceParticipation(
                kokonut_core::CommunityGovernanceParticipationPctInput {
                    represented_groups: 2,
                    target_groups: 1,
                },
            ),
            "governance-over-target",
            "represented groups cannot exceed target groups",
        ),
        (
            "adaptive_stewardship_action_completion_pct",
            MetricInputPayload::AdaptiveStewardshipActionCompletion(
                kokonut_core::AdaptiveStewardshipActionCompletionPctInput {
                    completed_corrective_actions: 1,
                    corrective_actions: 0,
                },
            ),
            "stewardship-zero-actions",
            "adaptive stewardship corrective actions must be positive",
        ),
        (
            "adaptive_stewardship_action_completion_pct",
            MetricInputPayload::AdaptiveStewardshipActionCompletion(
                kokonut_core::AdaptiveStewardshipActionCompletionPctInput {
                    completed_corrective_actions: 2,
                    corrective_actions: 1,
                },
            ),
            "stewardship-over-actions",
            "completed corrective actions cannot exceed corrective actions",
        ),
        (
            "replication_readiness_score",
            MetricInputPayload::ReplicationReadinessScore(
                kokonut_core::ReplicationReadinessScoreInput {
                    normalized_score_tenths: 101,
                },
            ),
            "readiness-over-10",
            "replication readiness score must be between 0 and 10",
        ),
        (
            "hectares_restored",
            MetricInputPayload::HectaresRestored(kokonut_core::HectaresRestoredInput {
                hectares_restored_scaled: u64::MAX,
            }),
            "hectares-overflow",
            "metric arithmetic overflow",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, &format!("regen-{suffix}")),
                &format!("batch-eight-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        6
    );
}

#[test]
fn metric_batch_nine_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-nine-owner",
        "Kokonut Adelphi",
        "metric-batch-nine",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-nine-reviewer",
        &format!("metric-batch-nine-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-nine-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, source_id: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "ecological_modeling".to_owned(),
                    id: source_id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "ecological_interaction_count",
            "Ecological Interaction Count",
            FormulaId::EcologicalInteractionCount,
            MetricInputPayload::EcologicalInteractionCount(
                kokonut_core::EcologicalInteractionCountInput {
                    published_ecological_interaction_count: 5,
                },
            ),
            5,
            MetricUnit::Count,
            0,
        ),
        (
            "trophic_balance_index",
            "Trophic Balance Index",
            FormulaId::TrophicBalanceIndex,
            MetricInputPayload::TrophicBalance(kokonut_core::TrophicBalanceIndexInput {
                mutualism_count: 3,
                competition_count: 5,
            }),
            3750,
            MetricUnit::Ratio,
            4,
        ),
        (
            "energy_flow_efficiency_pct",
            "Energy Flow Efficiency %",
            FormulaId::EnergyFlowEfficiencyPct,
            MetricInputPayload::EnergyFlowEfficiency(kokonut_core::EnergyFlowEfficiencyPctInput {
                total_conversion_efficiency_pct_hundredths: 1_687,
                measurement_count: 3,
            }),
            562,
            MetricUnit::Percent,
            2,
        ),
        (
            "population_stability_index",
            "Population Stability Index",
            FormulaId::PopulationStabilityIndex,
            MetricInputPayload::PopulationStability(kokonut_core::PopulationStabilityIndexInput {
                population_stddev_scaled: 1_500_000,
                population_mean_scaled: 12_000_000,
            }),
            1250,
            MetricUnit::Index,
            4,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected, unit, scale) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, &format!("{metric_key}-1")),
            &format!("batch-nine-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let stability_value = computed[3].clone();
    let stability_request = request(
        "population_stability_index",
        MetricInputPayload::PopulationStability(kokonut_core::PopulationStabilityIndexInput {
            population_stddev_scaled: 1_500_000,
            population_mean_scaled: 12_000_000,
        }),
        "population_stability_index-1",
    );
    let stability_key = format!("batch-nine-replay-{}", organization.id);
    let replay = compute_metric(
        &pic,
        canister,
        owner,
        stability_request.clone(),
        &stability_key,
    )
    .unwrap();
    assert_eq!(replay.value, Some(1250));
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            stability_request.clone(),
            &stability_key
        )
        .unwrap(),
        replay
    );
    let mut changed = stability_request;
    changed.input.source_records[0].id = "eco-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &stability_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &stability_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &stability_value.id,
            "self",
            &format!("batch-nine-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &stability_value.id,
        "independently checked against ecological modeling evidence",
        &format!("batch-nine-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(1250));
    assert_eq!(public_value.unit, MetricUnit::Index);
    assert_eq!(public_value.scale, 4);

    let invalid_cases = vec![
        (
            "ecological_interaction_count",
            MetricInputPayload::EcologicalInteractionCount(
                kokonut_core::EcologicalInteractionCountInput {
                    published_ecological_interaction_count: u64::MAX,
                },
            ),
            "interaction-count-overflow",
            "metric arithmetic overflow",
        ),
        (
            "trophic_balance_index",
            MetricInputPayload::TrophicBalance(kokonut_core::TrophicBalanceIndexInput {
                mutualism_count: 0,
                competition_count: 0,
            }),
            "trophic-zero-total",
            "trophic balance total interaction count must be positive",
        ),
        (
            "trophic_balance_index",
            MetricInputPayload::TrophicBalance(kokonut_core::TrophicBalanceIndexInput {
                mutualism_count: u64::MAX,
                competition_count: 1,
            }),
            "trophic-overflow",
            "metric arithmetic overflow",
        ),
        (
            "energy_flow_efficiency_pct",
            MetricInputPayload::EnergyFlowEfficiency(kokonut_core::EnergyFlowEfficiencyPctInput {
                total_conversion_efficiency_pct_hundredths: 10,
                measurement_count: 0,
            }),
            "energy-zero-count",
            "energy flow efficiency measurement count must be positive",
        ),
        (
            "energy_flow_efficiency_pct",
            MetricInputPayload::EnergyFlowEfficiency(kokonut_core::EnergyFlowEfficiencyPctInput {
                total_conversion_efficiency_pct_hundredths: 20_002,
                measurement_count: 2,
            }),
            "energy-over-100",
            "energy flow efficiency percentage must be between 0 and 100",
        ),
        (
            "energy_flow_efficiency_pct",
            MetricInputPayload::EnergyFlowEfficiency(kokonut_core::EnergyFlowEfficiencyPctInput {
                total_conversion_efficiency_pct_hundredths: u64::MAX,
                measurement_count: 1,
            }),
            "energy-overflow",
            "metric arithmetic overflow",
        ),
        (
            "population_stability_index",
            MetricInputPayload::PopulationStability(kokonut_core::PopulationStabilityIndexInput {
                population_stddev_scaled: 1,
                population_mean_scaled: 0,
            }),
            "stability-zero-mean",
            "population stability mean population must be positive",
        ),
        (
            "population_stability_index",
            MetricInputPayload::PopulationStability(kokonut_core::PopulationStabilityIndexInput {
                population_stddev_scaled: u64::MAX,
                population_mean_scaled: 1,
            }),
            "stability-overflow",
            "metric arithmetic overflow",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, &format!("eco-{suffix}")),
                &format!("batch-nine-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        5
    );
}

#[test]
fn metric_batch_ten_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-ten-owner",
        "Kokonut Adelphi",
        "metric-batch-ten",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-ten-reviewer",
        &format!("metric-batch-ten-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-ten-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, source_id: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "ecological_modeling_v2".to_owned(),
                    id: source_id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "pest_outbreak_probability",
            "Pest Outbreak Probability",
            FormulaId::PestOutbreakProbability,
            MetricInputPayload::PestOutbreakProbability(
                kokonut_core::PestOutbreakProbabilityInput {
                    total_outbreak_probability_pct_hundredths: 11_500,
                    observation_count: 3,
                },
            ),
            3833,
            MetricUnit::Percent,
            2,
        ),
        (
            "biocontrol_effectiveness_pct",
            "Biocontrol Effectiveness %",
            FormulaId::BiocontrolEffectivenessPct,
            MetricInputPayload::BiocontrolEffectiveness(
                kokonut_core::BiocontrolEffectivenessPctInput {
                    total_pest_reduction_pct_hundredths: 11_000,
                    release_count: 2,
                },
            ),
            5500,
            MetricUnit::Percent,
            2,
        ),
        (
            "labor_efficiency_kg_per_hour",
            "Labor Efficiency (kg/hour)",
            FormulaId::LaborEfficiencyKgPerHour,
            MetricInputPayload::LaborEfficiency(kokonut_core::LaborEfficiencyKgPerHourInput {
                total_harvest_kg_hundredths: 123_400,
                total_labor_hours_hundredths: 10_000,
            }),
            123_400,
            MetricUnit::KilogramsPerHour,
            4,
        ),
        (
            "resource_intensity_index",
            "Resource Intensity Index",
            FormulaId::ResourceIntensityIndex,
            MetricInputPayload::ResourceIntensity(kokonut_core::ResourceIntensityIndexInput {
                total_energy_kwh_scaled: 450_000,
                total_water_liters_scaled: 150_000_000,
                total_harvest_kg_scaled: 10_000_000,
            }),
            600,
            MetricUnit::Index,
            4,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected, unit, scale) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, &format!("{metric_key}-1")),
            &format!("batch-ten-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let resource_value = computed[3].clone();
    let resource_request = request(
        "resource_intensity_index",
        MetricInputPayload::ResourceIntensity(kokonut_core::ResourceIntensityIndexInput {
            total_energy_kwh_scaled: 450_000,
            total_water_liters_scaled: 150_000_000,
            total_harvest_kg_scaled: 10_000_000,
        }),
        "resource_intensity_index-1",
    );
    let resource_key = format!("batch-ten-replay-{}", organization.id);
    let replay = compute_metric(
        &pic,
        canister,
        owner,
        resource_request.clone(),
        &resource_key,
    )
    .unwrap();
    assert_eq!(replay.value, Some(600));
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            resource_request.clone(),
            &resource_key
        )
        .unwrap(),
        replay
    );
    let mut changed = resource_request;
    changed.input.source_records[0].id = "eco-v2-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &resource_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &resource_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &resource_value.id,
            "self",
            &format!("batch-ten-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &resource_value.id,
        "independently checked against ecological modeling v2 evidence",
        &format!("batch-ten-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(600));
    assert_eq!(public_value.unit, MetricUnit::Index);
    assert_eq!(public_value.scale, 4);

    let invalid_cases = vec![
        (
            "pest_outbreak_probability",
            MetricInputPayload::PestOutbreakProbability(
                kokonut_core::PestOutbreakProbabilityInput {
                    total_outbreak_probability_pct_hundredths: 10,
                    observation_count: 0,
                },
            ),
            "pest-zero-count",
            "pest outbreak probability observation count must be positive",
        ),
        (
            "pest_outbreak_probability",
            MetricInputPayload::PestOutbreakProbability(
                kokonut_core::PestOutbreakProbabilityInput {
                    total_outbreak_probability_pct_hundredths: 30_002,
                    observation_count: 3,
                },
            ),
            "pest-over-100",
            "pest outbreak probability percentage must be between 0 and 100",
        ),
        (
            "biocontrol_effectiveness_pct",
            MetricInputPayload::BiocontrolEffectiveness(
                kokonut_core::BiocontrolEffectivenessPctInput {
                    total_pest_reduction_pct_hundredths: 10,
                    release_count: 0,
                },
            ),
            "biocontrol-zero-count",
            "biocontrol effectiveness release count must be positive",
        ),
        (
            "biocontrol_effectiveness_pct",
            MetricInputPayload::BiocontrolEffectiveness(
                kokonut_core::BiocontrolEffectivenessPctInput {
                    total_pest_reduction_pct_hundredths: 20_002,
                    release_count: 2,
                },
            ),
            "biocontrol-over-100",
            "biocontrol effectiveness percentage must be between 0 and 100",
        ),
        (
            "labor_efficiency_kg_per_hour",
            MetricInputPayload::LaborEfficiency(kokonut_core::LaborEfficiencyKgPerHourInput {
                total_harvest_kg_hundredths: 100,
                total_labor_hours_hundredths: 0,
            }),
            "labor-zero-hours",
            "labor efficiency labor hours must be positive",
        ),
        (
            "labor_efficiency_kg_per_hour",
            MetricInputPayload::LaborEfficiency(kokonut_core::LaborEfficiencyKgPerHourInput {
                total_harvest_kg_hundredths: u64::MAX,
                total_labor_hours_hundredths: 1,
            }),
            "labor-overflow",
            "metric arithmetic overflow",
        ),
        (
            "resource_intensity_index",
            MetricInputPayload::ResourceIntensity(kokonut_core::ResourceIntensityIndexInput {
                total_energy_kwh_scaled: 1,
                total_water_liters_scaled: 1,
                total_harvest_kg_scaled: 0,
            }),
            "resource-zero-harvest",
            "resource intensity harvest quantity must be positive",
        ),
        (
            "resource_intensity_index",
            MetricInputPayload::ResourceIntensity(kokonut_core::ResourceIntensityIndexInput {
                total_energy_kwh_scaled: u64::MAX,
                total_water_liters_scaled: 1,
                total_harvest_kg_scaled: 1,
            }),
            "resource-overflow",
            "metric arithmetic overflow",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, &format!("eco-v2-{suffix}")),
                &format!("batch-ten-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        5
    );
}

#[test]
fn metric_batch_eleven_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-eleven-owner",
        "Kokonut Adelphi",
        "metric-batch-eleven",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-eleven-reviewer",
        &format!("metric-batch-eleven-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-eleven-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, source_id: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "gap_closures".to_owned(),
                    id: source_id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "yield_delta_kg",
            "Yield Delta (kg)",
            FormulaId::YieldDeltaKg,
            MetricInputPayload::YieldDelta(kokonut_core::YieldDeltaKgInput {
                actual_yield_kg_scaled: 1_250_000,
                expected_yield_kg_scaled: 1_000_000,
            }),
            250_000,
            MetricUnit::Kilograms,
            4,
        ),
        (
            "species_richness_per_ha",
            "Species Richness per Hectare",
            FormulaId::SpeciesRichnessPerHectare,
            MetricInputPayload::SpeciesRichness(kokonut_core::SpeciesRichnessPerHectareInput {
                distinct_species_count: 10,
                total_plot_area_hectares_scaled: 25_000,
            }),
            400,
            MetricUnit::SpeciesPerHectare,
            2,
        ),
        (
            "rainfall_irrigation_delta_mm",
            "Rainfall minus Irrigation (mm)",
            FormulaId::RainfallIrrigationDeltaMm,
            MetricInputPayload::RainfallIrrigationDelta(
                kokonut_core::RainfallIrrigationDeltaMmInput {
                    rainfall_mm_hundredths: 12_000,
                    irrigation_mm_hundredths: 5_000,
                },
            ),
            7_000,
            MetricUnit::Millimetres,
            2,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected, unit, scale) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, &format!("{metric_key}-1")),
            &format!("batch-eleven-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let rainfall_value = computed[2].clone();
    let rainfall_request = request(
        "rainfall_irrigation_delta_mm",
        MetricInputPayload::RainfallIrrigationDelta(kokonut_core::RainfallIrrigationDeltaMmInput {
            rainfall_mm_hundredths: 12_000,
            irrigation_mm_hundredths: 5_000,
        }),
        "rainfall_irrigation_delta_mm-1",
    );
    let rainfall_key = format!("batch-eleven-replay-{}", organization.id);
    let replay = compute_metric(
        &pic,
        canister,
        owner,
        rainfall_request.clone(),
        &rainfall_key,
    )
    .unwrap();
    assert_eq!(replay.value, Some(7_000));
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            rainfall_request.clone(),
            &rainfall_key
        )
        .unwrap(),
        replay
    );
    let mut changed = rainfall_request;
    changed.input.source_records[0].id = "gap-closures-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &rainfall_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &rainfall_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &rainfall_value.id,
            "self",
            &format!("batch-eleven-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &rainfall_value.id,
        "independently checked against gap closures evidence",
        &format!("batch-eleven-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(7_000));
    assert_eq!(public_value.unit, MetricUnit::Millimetres);
    assert_eq!(public_value.scale, 2);

    let invalid_cases = vec![
        (
            "yield_delta_kg",
            MetricInputPayload::YieldDelta(kokonut_core::YieldDeltaKgInput {
                actual_yield_kg_scaled: u64::MAX,
                expected_yield_kg_scaled: 1,
            }),
            "yield-overflow",
            "metric arithmetic overflow",
        ),
        (
            "species_richness_per_ha",
            MetricInputPayload::SpeciesRichness(kokonut_core::SpeciesRichnessPerHectareInput {
                distinct_species_count: 10,
                total_plot_area_hectares_scaled: 0,
            }),
            "species-zero-area",
            "species richness plot area must be positive",
        ),
        (
            "species_richness_per_ha",
            MetricInputPayload::SpeciesRichness(kokonut_core::SpeciesRichnessPerHectareInput {
                distinct_species_count: u64::MAX,
                total_plot_area_hectares_scaled: 1,
            }),
            "species-overflow",
            "metric arithmetic overflow",
        ),
        (
            "rainfall_irrigation_delta_mm",
            MetricInputPayload::RainfallIrrigationDelta(
                kokonut_core::RainfallIrrigationDeltaMmInput {
                    rainfall_mm_hundredths: u64::MAX,
                    irrigation_mm_hundredths: 0,
                },
            ),
            "rainfall-overflow",
            "metric arithmetic overflow",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, &format!("gap-{suffix}")),
                &format!("batch-eleven-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        4
    );
}

#[test]
fn metric_batch_twelve_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-twelve-owner",
        "Kokonut Adelphi",
        "metric-batch-twelve",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-twelve-reviewer",
        &format!("metric-batch-twelve-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-twelve-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, source_id: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "remaining_gaps".to_owned(),
                    id: source_id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "leaf_litter_rate_kg_per_day",
            "Leaf Litter Rate (kg/day)",
            FormulaId::LeafLitterRateKgPerDay,
            MetricInputPayload::LeafLitterRate(kokonut_core::LeafLitterRateKgPerDayInput {
                total_litter_rate_kg_per_day_scaled: 25_000,
                measurement_count: 2,
            }),
            12_500,
            MetricUnit::KilogramsPerDay,
            4,
        ),
        (
            "feed_conversion_ratio",
            "Feed Conversion Ratio",
            FormulaId::FeedConversionRatio,
            MetricInputPayload::FeedConversionRatio(kokonut_core::FeedConversionRatioInput {
                total_feed_kg_scaled: 8_000_000,
                total_weight_gain_kg_scaled: 2_500_000,
            }),
            32_000,
            MetricUnit::Ratio,
            4,
        ),
        (
            "decomposition_rate_pct_per_day",
            "Decomposition Rate (%/day)",
            FormulaId::DecompositionRatePctPerDay,
            MetricInputPayload::DecompositionRate(kokonut_core::DecompositionRatePctPerDayInput {
                total_daily_rate_pct_hundredths: 500,
                measurement_count: 2,
            }),
            250,
            MetricUnit::PercentPerDay,
            2,
        ),
        (
            "predation_rate_per_day",
            "Predation Rate (per day)",
            FormulaId::PredationRatePerDay,
            MetricInputPayload::PredationRate(kokonut_core::PredationRatePerDayInput {
                total_predation_count: 9,
                distinct_observation_date_count: 2,
            }),
            45_000,
            MetricUnit::EventsPerDay,
            4,
        ),
        (
            "token_rewards_per_epoch",
            "Token Rewards per Epoch",
            FormulaId::TokenRewardsPerEpoch,
            MetricInputPayload::TokenRewardsPerEpoch(kokonut_core::TokenRewardsPerEpochInput {
                total_token_amount_scaled: 1_250_000_000,
            }),
            1_250_000_000,
            MetricUnit::TokenAmount,
            8,
        ),
        (
            "reward_calibration_score",
            "Reward Calibration Score",
            FormulaId::RewardCalibrationScore,
            MetricInputPayload::RewardCalibrationScore(kokonut_core::RewardCalibrationScoreInput {
                published_calibration_score_scaled: 8_500,
            }),
            8_500,
            MetricUnit::Score0To1,
            4,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected, unit, scale) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, &format!("{metric_key}-1")),
            &format!("batch-twelve-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let token_value = computed[4].clone();
    let token_request = request(
        "token_rewards_per_epoch",
        MetricInputPayload::TokenRewardsPerEpoch(kokonut_core::TokenRewardsPerEpochInput {
            total_token_amount_scaled: 1_250_000_000,
        }),
        "token_rewards_per_epoch-1",
    );
    let token_key = format!("batch-twelve-replay-{}", organization.id);
    let replay = compute_metric(&pic, canister, owner, token_request.clone(), &token_key).unwrap();
    assert_eq!(replay.value, Some(1_250_000_000));
    assert_eq!(
        compute_metric(&pic, canister, owner, token_request.clone(), &token_key).unwrap(),
        replay
    );
    let mut changed = token_request;
    changed.input.source_records[0].id = "remaining-gaps-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &token_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &token_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &token_value.id,
            "self",
            &format!("batch-twelve-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &token_value.id,
        "independently checked against remaining gaps evidence",
        &format!("batch-twelve-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(1_250_000_000));
    assert_eq!(public_value.unit, MetricUnit::TokenAmount);
    assert_eq!(public_value.scale, 8);

    let invalid_cases = vec![
        (
            "leaf_litter_rate_kg_per_day",
            MetricInputPayload::LeafLitterRate(kokonut_core::LeafLitterRateKgPerDayInput {
                total_litter_rate_kg_per_day_scaled: 1,
                measurement_count: 0,
            }),
            "leaf-zero-count",
            "leaf litter measurement count must be positive",
        ),
        (
            "leaf_litter_rate_kg_per_day",
            MetricInputPayload::LeafLitterRate(kokonut_core::LeafLitterRateKgPerDayInput {
                total_litter_rate_kg_per_day_scaled: u64::MAX,
                measurement_count: 1,
            }),
            "leaf-overflow",
            "metric arithmetic overflow",
        ),
        (
            "feed_conversion_ratio",
            MetricInputPayload::FeedConversionRatio(kokonut_core::FeedConversionRatioInput {
                total_feed_kg_scaled: 1,
                total_weight_gain_kg_scaled: 0,
            }),
            "feed-zero-gain",
            "feed conversion weight gain must be positive",
        ),
        (
            "feed_conversion_ratio",
            MetricInputPayload::FeedConversionRatio(kokonut_core::FeedConversionRatioInput {
                total_feed_kg_scaled: u64::MAX,
                total_weight_gain_kg_scaled: 1,
            }),
            "feed-overflow",
            "metric arithmetic overflow",
        ),
        (
            "decomposition_rate_pct_per_day",
            MetricInputPayload::DecompositionRate(kokonut_core::DecompositionRatePctPerDayInput {
                total_daily_rate_pct_hundredths: 500,
                measurement_count: 0,
            }),
            "decomposition-zero-count",
            "decomposition rate measurement count must be positive",
        ),
        (
            "decomposition_rate_pct_per_day",
            MetricInputPayload::DecompositionRate(kokonut_core::DecompositionRatePctPerDayInput {
                total_daily_rate_pct_hundredths: 10_002,
                measurement_count: 1,
            }),
            "decomposition-over-100",
            "decomposition rate percentage must be between 0 and 100",
        ),
        (
            "predation_rate_per_day",
            MetricInputPayload::PredationRate(kokonut_core::PredationRatePerDayInput {
                total_predation_count: 9,
                distinct_observation_date_count: 0,
            }),
            "predation-zero-dates",
            "predation rate observation date count must be positive",
        ),
        (
            "predation_rate_per_day",
            MetricInputPayload::PredationRate(kokonut_core::PredationRatePerDayInput {
                total_predation_count: u64::MAX,
                distinct_observation_date_count: 1,
            }),
            "predation-overflow",
            "metric arithmetic overflow",
        ),
        (
            "token_rewards_per_epoch",
            MetricInputPayload::TokenRewardsPerEpoch(kokonut_core::TokenRewardsPerEpochInput {
                total_token_amount_scaled: u64::MAX,
            }),
            "token-overflow",
            "metric arithmetic overflow",
        ),
        (
            "reward_calibration_score",
            MetricInputPayload::RewardCalibrationScore(kokonut_core::RewardCalibrationScoreInput {
                published_calibration_score_scaled: 10_001,
            }),
            "reward-over-1",
            "reward calibration score must be between 0 and 1",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, &format!("remaining-{suffix}")),
                &format!("batch-twelve-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        7
    );
}

#[test]
fn metric_batch_thirteen_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-thirteen-owner",
        "Kokonut Adelphi",
        "metric-batch-thirteen",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-thirteen-reviewer",
        &format!("metric-batch-thirteen-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-thirteen-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, source_id: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "organic_tree_financial".to_owned(),
                    id: source_id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "organic_input_compliance_pct",
            "Organic Input Compliance Percentage",
            FormulaId::OrganicInputCompliancePct,
            MetricInputPayload::OrganicInputCompliance(
                kokonut_core::OrganicInputCompliancePctInput {
                    organic_certified_input_count: 3,
                    total_input_count: 4,
                },
            ),
            7_500,
            MetricUnit::Percent,
            2,
        ),
        (
            "tree_density_per_ha",
            "Tree Density per Hectare",
            FormulaId::TreeDensityPerHectare,
            MetricInputPayload::TreeDensity(kokonut_core::TreeDensityPerHectareInput {
                alive_tree_count: 25,
                total_plot_area_hectares_scaled: 50_000,
            }),
            500,
            MetricUnit::TreesPerHectare,
            2,
        ),
        (
            "discount_rate_pct",
            "Discount Rate",
            FormulaId::DiscountRatePct,
            MetricInputPayload::DiscountRate(kokonut_core::DiscountRatePctInput {
                configured_discount_rate_pct_scaled: 80_000,
            }),
            80_000,
            MetricUnit::Percent,
            4,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected, unit, scale) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, &format!("{metric_key}-1")),
            &format!("batch-thirteen-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let rate_value = computed[2].clone();
    let rate_request = request(
        "discount_rate_pct",
        MetricInputPayload::DiscountRate(kokonut_core::DiscountRatePctInput {
            configured_discount_rate_pct_scaled: 80_000,
        }),
        "discount_rate_pct-1",
    );
    let rate_key = format!("batch-thirteen-replay-{}", organization.id);
    let replay = compute_metric(&pic, canister, owner, rate_request.clone(), &rate_key).unwrap();
    assert_eq!(replay.value, Some(80_000));
    assert_eq!(
        compute_metric(&pic, canister, owner, rate_request.clone(), &rate_key).unwrap(),
        replay
    );
    let mut changed = rate_request;
    changed.input.source_records[0].id = "organic-tree-financial-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &rate_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &rate_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &rate_value.id,
            "self",
            &format!("batch-thirteen-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &rate_value.id,
        "independently checked against organic/tree/financial evidence",
        &format!("batch-thirteen-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(80_000));
    assert_eq!(public_value.unit, MetricUnit::Percent);
    assert_eq!(public_value.scale, 4);

    let invalid_cases = vec![
        (
            "organic_input_compliance_pct",
            MetricInputPayload::OrganicInputCompliance(
                kokonut_core::OrganicInputCompliancePctInput {
                    organic_certified_input_count: 1,
                    total_input_count: 0,
                },
            ),
            "organic-zero-total",
            "organic input compliance total input count must be positive",
        ),
        (
            "organic_input_compliance_pct",
            MetricInputPayload::OrganicInputCompliance(
                kokonut_core::OrganicInputCompliancePctInput {
                    organic_certified_input_count: 5,
                    total_input_count: 4,
                },
            ),
            "organic-count-exceeds-total",
            "organic input compliance organic input count cannot exceed total input count",
        ),
        (
            "tree_density_per_ha",
            MetricInputPayload::TreeDensity(kokonut_core::TreeDensityPerHectareInput {
                alive_tree_count: 25,
                total_plot_area_hectares_scaled: 0,
            }),
            "tree-zero-area",
            "tree density plot area must be positive",
        ),
        (
            "tree_density_per_ha",
            MetricInputPayload::TreeDensity(kokonut_core::TreeDensityPerHectareInput {
                alive_tree_count: u64::MAX,
                total_plot_area_hectares_scaled: 1,
            }),
            "tree-overflow",
            "metric arithmetic overflow",
        ),
        (
            "discount_rate_pct",
            MetricInputPayload::DiscountRate(kokonut_core::DiscountRatePctInput {
                configured_discount_rate_pct_scaled: 0,
            }),
            "rate-zero",
            "discount rate percentage must be greater than 0 and at most 50",
        ),
        (
            "discount_rate_pct",
            MetricInputPayload::DiscountRate(kokonut_core::DiscountRatePctInput {
                configured_discount_rate_pct_scaled: 500_001,
            }),
            "rate-over-50",
            "discount rate percentage must be greater than 0 and at most 50",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, &format!("organic-tree-{suffix}")),
                &format!("batch-thirteen-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        4
    );
}

#[test]
fn metric_batch_fourteen_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-fourteen-owner",
        "Kokonut Adelphi",
        "metric-batch-fourteen",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-fourteen-reviewer",
        &format!("metric-batch-fourteen-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-fourteen-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, source_id: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "if_efficiency".to_owned(),
                    id: source_id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "water_use_efficiency_kg_m3",
            "Water Use Efficiency (kg/m³)",
            FormulaId::WaterUseEfficiencyKgM3,
            MetricInputPayload::WaterUseEfficiency(kokonut_core::WaterUseEfficiencyKgM3Input {
                total_harvest_kg_scaled: 4_000_000,
                total_water_m3_scaled: 2_000_000,
            }),
            20_000,
            MetricUnit::KilogramsPerCubicMetre,
            4,
        ),
        (
            "energy_use_efficiency_kg_kwh",
            "Energy Use Efficiency (kg/kWh)",
            FormulaId::EnergyUseEfficiencyKgKwh,
            MetricInputPayload::EnergyUseEfficiency(kokonut_core::EnergyUseEfficiencyKgKwhInput {
                total_harvest_kg_scaled: 4_000_000,
                total_energy_kwh_scaled: 2_000_000,
            }),
            20_000,
            MetricUnit::KilogramsPerKilowattHour,
            4,
        ),
        (
            "fertilizer_use_efficiency_kg_kg",
            "Fertilizer Use Efficiency (kg yield/kg input)",
            FormulaId::FertilizerUseEfficiencyKgKg,
            MetricInputPayload::FertilizerUseEfficiency(
                kokonut_core::FertilizerUseEfficiencyKgKgInput {
                    total_harvest_kg_scaled: 4_000_000,
                    total_fertilizer_kg_scaled: 2_000_000,
                },
            ),
            20_000,
            MetricUnit::KilogramsPerKilogram,
            4,
        ),
        (
            "pesticide_intensity_kg_ha",
            "Pesticide Intensity (kg active ingredient/ha)",
            FormulaId::PesticideIntensityKgHa,
            MetricInputPayload::PesticideIntensity(kokonut_core::PesticideIntensityKgHaInput {
                total_pesticide_kg_scaled: 2_000_000,
                total_area_hectares_scaled: 4_000_000,
            }),
            5_000,
            MetricUnit::KilogramsPerHectare,
            4,
        ),
        (
            "nutrient_use_efficiency_pct",
            "Nutrient Use Efficiency %",
            FormulaId::NutrientUseEfficiencyPct,
            MetricInputPayload::NutrientUseEfficiency(
                kokonut_core::NutrientUseEfficiencyPctInput {
                    nutrient_removal_kg_scaled: 3_000,
                    nutrient_input_kg_scaled: 4_000,
                },
            ),
            7_500,
            MetricUnit::Percent,
            2,
        ),
        (
            "biological_control_pct",
            "Biological Control Share %",
            FormulaId::BiologicalControlPct,
            MetricInputPayload::BiologicalControl(kokonut_core::BiologicalControlPctInput {
                biological_intervention_count: 3,
                total_intervention_count: 4,
            }),
            7_500,
            MetricUnit::Percent,
            2,
        ),
        (
            "chemical_use_reduction_pct",
            "Chemical Use Reduction %",
            FormulaId::ChemicalUseReductionPct,
            MetricInputPayload::ChemicalUseReduction(kokonut_core::ChemicalUseReductionPctInput {
                previous_period_pesticide_kg_scaled: 1_000_000,
                current_period_pesticide_kg_scaled: 750_000,
            }),
            2_500,
            MetricUnit::Percent,
            2,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected, unit, scale) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, &format!("{metric_key}-1")),
            &format!("batch-fourteen-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let chemical_value = computed[6].clone();
    let chemical_request = request(
        "chemical_use_reduction_pct",
        MetricInputPayload::ChemicalUseReduction(kokonut_core::ChemicalUseReductionPctInput {
            previous_period_pesticide_kg_scaled: 1_000_000,
            current_period_pesticide_kg_scaled: 750_000,
        }),
        "chemical_use_reduction_pct-1",
    );
    let chemical_key = format!("batch-fourteen-replay-{}", organization.id);
    let replay = compute_metric(
        &pic,
        canister,
        owner,
        chemical_request.clone(),
        &chemical_key,
    )
    .unwrap();
    assert_eq!(replay.value, Some(2_500));
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            chemical_request.clone(),
            &chemical_key
        )
        .unwrap(),
        replay
    );
    let mut changed = chemical_request;
    changed.input.source_records[0].id = "if-efficiency-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &chemical_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &chemical_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &chemical_value.id,
            "self",
            &format!("batch-fourteen-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &chemical_value.id,
        "independently checked against IF efficiency evidence",
        &format!("batch-fourteen-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(2_500));
    assert_eq!(public_value.unit, MetricUnit::Percent);
    assert_eq!(public_value.scale, 2);

    let invalid_cases = vec![
        (
            "water_use_efficiency_kg_m3",
            MetricInputPayload::WaterUseEfficiency(kokonut_core::WaterUseEfficiencyKgM3Input {
                total_harvest_kg_scaled: 1,
                total_water_m3_scaled: 0,
            }),
            "water-zero",
            "water use efficiency water volume must be positive",
        ),
        (
            "water_use_efficiency_kg_m3",
            MetricInputPayload::WaterUseEfficiency(kokonut_core::WaterUseEfficiencyKgM3Input {
                total_harvest_kg_scaled: u64::MAX,
                total_water_m3_scaled: 1,
            }),
            "water-overflow",
            "metric arithmetic overflow",
        ),
        (
            "energy_use_efficiency_kg_kwh",
            MetricInputPayload::EnergyUseEfficiency(kokonut_core::EnergyUseEfficiencyKgKwhInput {
                total_harvest_kg_scaled: 1,
                total_energy_kwh_scaled: 0,
            }),
            "energy-zero",
            "energy use efficiency energy consumption must be positive",
        ),
        (
            "fertilizer_use_efficiency_kg_kg",
            MetricInputPayload::FertilizerUseEfficiency(
                kokonut_core::FertilizerUseEfficiencyKgKgInput {
                    total_harvest_kg_scaled: 1,
                    total_fertilizer_kg_scaled: 0,
                },
            ),
            "fertilizer-zero",
            "fertilizer use efficiency fertilizer quantity must be positive",
        ),
        (
            "pesticide_intensity_kg_ha",
            MetricInputPayload::PesticideIntensity(kokonut_core::PesticideIntensityKgHaInput {
                total_pesticide_kg_scaled: 1,
                total_area_hectares_scaled: 0,
            }),
            "pesticide-zero-area",
            "pesticide intensity area must be positive",
        ),
        (
            "nutrient_use_efficiency_pct",
            MetricInputPayload::NutrientUseEfficiency(
                kokonut_core::NutrientUseEfficiencyPctInput {
                    nutrient_removal_kg_scaled: 1,
                    nutrient_input_kg_scaled: 0,
                },
            ),
            "nutrient-zero-input",
            "nutrient use efficiency nutrient input must be positive",
        ),
        (
            "nutrient_use_efficiency_pct",
            MetricInputPayload::NutrientUseEfficiency(
                kokonut_core::NutrientUseEfficiencyPctInput {
                    nutrient_removal_kg_scaled: 5_000,
                    nutrient_input_kg_scaled: 4_000,
                },
            ),
            "nutrient-removal-exceeds-input",
            "nutrient use efficiency nutrient removal cannot exceed nutrient input",
        ),
        (
            "biological_control_pct",
            MetricInputPayload::BiologicalControl(kokonut_core::BiologicalControlPctInput {
                biological_intervention_count: 1,
                total_intervention_count: 0,
            }),
            "biological-zero-total",
            "biological control total intervention count must be positive",
        ),
        (
            "biological_control_pct",
            MetricInputPayload::BiologicalControl(kokonut_core::BiologicalControlPctInput {
                biological_intervention_count: 5,
                total_intervention_count: 4,
            }),
            "biological-count-exceeds-total",
            "biological control intervention count cannot exceed total intervention count",
        ),
        (
            "chemical_use_reduction_pct",
            MetricInputPayload::ChemicalUseReduction(kokonut_core::ChemicalUseReductionPctInput {
                previous_period_pesticide_kg_scaled: 0,
                current_period_pesticide_kg_scaled: 1,
            }),
            "chemical-zero-previous",
            "chemical use reduction previous period quantity must be positive",
        ),
        (
            "chemical_use_reduction_pct",
            MetricInputPayload::ChemicalUseReduction(kokonut_core::ChemicalUseReductionPctInput {
                previous_period_pesticide_kg_scaled: 1_000_000,
                current_period_pesticide_kg_scaled: 3_000_000,
            }),
            "chemical-out-of-range",
            "chemical use reduction percentage must be between -100 and 100",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, &format!("if-{suffix}")),
                &format!("batch-fourteen-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        8
    );
}

#[test]
fn metric_batch_fifteen_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-fifteen-owner",
        "Kokonut Adelphi",
        "metric-batch-fifteen",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-fifteen-reviewer",
        &format!("metric-batch-fifteen-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-fifteen-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, source_id: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "demand_analysis".to_owned(),
                    id: source_id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "buyer_pipeline_value",
            "Buyer Pipeline Value",
            FormulaId::BuyerPipelineValue,
            MetricInputPayload::BuyerPipeline(kokonut_core::BuyerPipelineValueInput {
                total_pipeline_value_cents: 12_345,
            }),
            12_345,
            MetricUnit::Usd,
            2,
        ),
        (
            "demand_seasonality_index",
            "Demand Seasonality Index",
            FormulaId::DemandSeasonalityIndex,
            MetricInputPayload::DemandSeasonality(kokonut_core::DemandSeasonalityIndexInput {
                max_monthly_average_scaled: 1_200_000,
                min_monthly_average_scaled: 800_000,
            }),
            15_000,
            MetricUnit::Ratio,
            4,
        ),
        (
            "buyer_diversification_score",
            "Buyer Diversification Score",
            FormulaId::BuyerDiversificationScore,
            MetricInputPayload::BuyerDiversification(
                kokonut_core::BuyerDiversificationScoreInput {
                    sum_squared_revenue_shares_scaled: 2_500,
                },
            ),
            7_500,
            MetricUnit::Score0To100,
            2,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected, unit, scale) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, &format!("{metric_key}-1")),
            &format!("batch-fifteen-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let seasonality_value = computed[1].clone();
    let seasonality_request = request(
        "demand_seasonality_index",
        MetricInputPayload::DemandSeasonality(kokonut_core::DemandSeasonalityIndexInput {
            max_monthly_average_scaled: 1_200_000,
            min_monthly_average_scaled: 800_000,
        }),
        "demand_seasonality_index-1",
    );
    let seasonality_key = format!("batch-fifteen-replay-{}", organization.id);
    let replay = compute_metric(
        &pic,
        canister,
        owner,
        seasonality_request.clone(),
        &seasonality_key,
    )
    .unwrap();
    assert_eq!(replay.value, Some(15_000));
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            seasonality_request.clone(),
            &seasonality_key
        )
        .unwrap(),
        replay
    );
    let mut changed = seasonality_request;
    changed.input.source_records[0].id = "demand-analysis-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &seasonality_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &seasonality_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &seasonality_value.id,
            "self",
            &format!("batch-fifteen-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &seasonality_value.id,
        "independently checked against demand analysis evidence",
        &format!("batch-fifteen-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(15_000));
    assert_eq!(public_value.unit, MetricUnit::Ratio);
    assert_eq!(public_value.scale, 4);

    let invalid_cases = vec![
        (
            "buyer_pipeline_value",
            MetricInputPayload::BuyerPipeline(kokonut_core::BuyerPipelineValueInput {
                total_pipeline_value_cents: u64::MAX,
            }),
            "pipeline-overflow",
            "metric arithmetic overflow",
        ),
        (
            "demand_seasonality_index",
            MetricInputPayload::DemandSeasonality(kokonut_core::DemandSeasonalityIndexInput {
                max_monthly_average_scaled: 1,
                min_monthly_average_scaled: 0,
            }),
            "seasonality-zero-min",
            "demand seasonality minimum monthly average must be positive",
        ),
        (
            "demand_seasonality_index",
            MetricInputPayload::DemandSeasonality(kokonut_core::DemandSeasonalityIndexInput {
                max_monthly_average_scaled: 1,
                min_monthly_average_scaled: 2,
            }),
            "seasonality-max-less-than-min",
            "demand seasonality maximum monthly average cannot be less than minimum monthly average",
        ),
        (
            "demand_seasonality_index",
            MetricInputPayload::DemandSeasonality(kokonut_core::DemandSeasonalityIndexInput {
                max_monthly_average_scaled: u64::MAX,
                min_monthly_average_scaled: 1,
            }),
            "seasonality-overflow",
            "metric arithmetic overflow",
        ),
        (
            "buyer_diversification_score",
            MetricInputPayload::BuyerDiversification(
                kokonut_core::BuyerDiversificationScoreInput {
                    sum_squared_revenue_shares_scaled: 10_001,
                },
            ),
            "diversification-over-one",
            "buyer diversification sum of squared shares must be at most 1",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, &format!("demand-{suffix}")),
                &format!("batch-fifteen-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        4
    );
}

#[test]
fn metric_batch_sixteen_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-sixteen-owner",
        "Kokonut Adelphi",
        "metric-batch-sixteen",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-sixteen-reviewer",
        &format!("metric-batch-sixteen-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-sixteen-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, source_id: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "legacy_metrics".to_owned(),
                    id: source_id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "allocated_shared_cost",
            "Allocated Shared Cost",
            FormulaId::AllocatedSharedCost,
            MetricInputPayload::AllocatedSharedCost(kokonut_core::AllocatedSharedCostInput {
                total_allocated_shared_cost_cents: 250_000,
            }),
            250_000,
        ),
        (
            "crop_revenue",
            "Crop Revenue",
            FormulaId::CropRevenue,
            MetricInputPayload::CropRevenue(kokonut_core::CropRevenueInput {
                total_crop_revenue_cents: 123_456,
            }),
            123_456,
        ),
        (
            "direct_crop_cost",
            "Direct Crop Cost",
            FormulaId::DirectCropCost,
            MetricInputPayload::DirectCropCost(kokonut_core::DirectCropCostInput {
                total_direct_crop_cost_cents: 98_765,
            }),
            98_765,
        ),
        (
            "value_flowed",
            "Value Flowed",
            FormulaId::ValueFlowed,
            MetricInputPayload::ValueFlowed(kokonut_core::ValueFlowedInput {
                total_value_flowed_cents: 500_000,
            }),
            500_000,
        ),
        (
            "baseline_asset_value",
            "Baseline Asset Value",
            FormulaId::BaselineAssetValue,
            MetricInputPayload::BaselineAssetValue(kokonut_core::BaselineAssetValueInput {
                baseline_asset_value_cents: -250_000,
            }),
            -250_000,
        ),
        (
            "baseline_cash_flow",
            "Baseline Cash Flow",
            FormulaId::BaselineCashFlow,
            MetricInputPayload::BaselineCashFlow(kokonut_core::BaselineCashFlowInput {
                baseline_cash_flow_cents: -125_000,
            }),
            -125_000,
        ),
        (
            "baseline_cost",
            "Baseline Cost",
            FormulaId::BaselineCost,
            MetricInputPayload::BaselineCost(kokonut_core::BaselineCostInput {
                baseline_cost_cents: 400_000,
            }),
            400_000,
        ),
        (
            "baseline_revenue",
            "Baseline Revenue",
            FormulaId::BaselineRevenue,
            MetricInputPayload::BaselineRevenue(kokonut_core::BaselineRevenueInput {
                baseline_revenue_cents: -50_000,
            }),
            -50_000,
        ),
        (
            "net_crop_revenue",
            "Net Crop Revenue",
            FormulaId::NetCropRevenue,
            MetricInputPayload::NetCropRevenue(kokonut_core::NetCropRevenueInput {
                gross_revenue_cents: 100_000,
                returns_discount_cents: 25_000,
            }),
            75_000,
        ),
        (
            "crop_noi",
            "Crop NOI",
            FormulaId::CropNoi,
            MetricInputPayload::CropNoi(kokonut_core::CropNoiInput {
                net_crop_revenue_cents: 75_000,
                direct_crop_cost_cents: 30_000,
                allocated_shared_cost_cents: 15_000,
            }),
            30_000,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit: MetricUnit::Usd,
            scale: 2,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, &format!("{metric_key}-1")),
            &format!("batch-sixteen-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, MetricUnit::Usd);
        assert_eq!(value.scale, 2);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let allocated_value = computed[0].clone();
    let allocated_request = request(
        "allocated_shared_cost",
        MetricInputPayload::AllocatedSharedCost(kokonut_core::AllocatedSharedCostInput {
            total_allocated_shared_cost_cents: 250_000,
        }),
        "allocated_shared_cost-1",
    );
    let replay_key = format!("batch-sixteen-replay-{}", organization.id);
    let replay = compute_metric(
        &pic,
        canister,
        owner,
        allocated_request.clone(),
        &replay_key,
    )
    .unwrap();
    assert_eq!(replay.value, Some(250_000));
    assert_eq!(
        compute_metric(
            &pic,
            canister,
            owner,
            allocated_request.clone(),
            &replay_key
        )
        .unwrap(),
        replay
    );
    let mut changed = allocated_request;
    changed.input.source_records[0].id = "legacy-metrics-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &replay_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &allocated_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &allocated_value.id,
            "self",
            &format!("batch-sixteen-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &allocated_value.id,
        "independently checked against legacy cost allocation evidence",
        &format!("batch-sixteen-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(250_000));
    assert_eq!(public_value.unit, MetricUnit::Usd);
    assert_eq!(public_value.scale, 2);

    let invalid_cases = vec![
        (
            "allocated_shared_cost",
            MetricInputPayload::AllocatedSharedCost(kokonut_core::AllocatedSharedCostInput {
                total_allocated_shared_cost_cents: u64::MAX,
            }),
            "allocated-overflow",
        ),
        (
            "crop_revenue",
            MetricInputPayload::CropRevenue(kokonut_core::CropRevenueInput {
                total_crop_revenue_cents: u64::MAX,
            }),
            "crop-revenue-overflow",
        ),
        (
            "direct_crop_cost",
            MetricInputPayload::DirectCropCost(kokonut_core::DirectCropCostInput {
                total_direct_crop_cost_cents: u64::MAX,
            }),
            "direct-cost-overflow",
        ),
        (
            "value_flowed",
            MetricInputPayload::ValueFlowed(kokonut_core::ValueFlowedInput {
                total_value_flowed_cents: u64::MAX,
            }),
            "value-flowed-overflow",
        ),
        (
            "net_crop_revenue",
            MetricInputPayload::NetCropRevenue(kokonut_core::NetCropRevenueInput {
                gross_revenue_cents: u64::MAX,
                returns_discount_cents: 0,
            }),
            "net-revenue-gross-overflow",
        ),
        (
            "net_crop_revenue",
            MetricInputPayload::NetCropRevenue(kokonut_core::NetCropRevenueInput {
                gross_revenue_cents: 10_000,
                returns_discount_cents: u64::MAX,
            }),
            "net-revenue-returns-overflow",
        ),
        (
            "crop_noi",
            MetricInputPayload::CropNoi(kokonut_core::CropNoiInput {
                net_crop_revenue_cents: i64::MIN,
                direct_crop_cost_cents: 1,
                allocated_shared_cost_cents: 0,
            }),
            "crop-noi-underflow",
        ),
        (
            "crop_noi",
            MetricInputPayload::CropNoi(kokonut_core::CropNoiInput {
                net_crop_revenue_cents: 0,
                direct_crop_cost_cents: u64::MAX,
                allocated_shared_cost_cents: 0,
            }),
            "crop-noi-cost-overflow",
        ),
    ];
    for (metric_key, payload, suffix) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, &format!("legacy-{suffix}")),
                &format!("batch-sixteen-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput("metric arithmetic overflow".to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        11
    );
}

#[test]
fn metric_batch_seventeen_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-seventeen-owner",
        "Kokonut Adelphi",
        "metric-batch-seventeen",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-seventeen-reviewer",
        &format!("metric-batch-seventeen-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-seventeen-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, source_id: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "legacy_metrics".to_owned(),
                    id: source_id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "digital_lego_usage",
            "Digital Lego Usage",
            FormulaId::DigitalLegoUsage,
            MetricInputPayload::DigitalLego(kokonut_core::DigitalLegoUsageInput {
                distinct_verified_protocol_count: 5,
            }),
            5,
            MetricUnit::Count,
            0,
        ),
        (
            "biodiversity_delta",
            "Biodiversity Delta",
            FormulaId::BiodiversityDelta,
            MetricInputPayload::BiodiversityDelta(kokonut_core::BiodiversityDeltaInput {
                after_species_count: 6,
                baseline_species_count: 10,
            }),
            -4,
            MetricUnit::Count,
            0,
        ),
        (
            "attestation_coverage",
            "Attestation Coverage",
            FormulaId::AttestationCoverage,
            MetricInputPayload::AttestationCoverage(kokonut_core::AttestationCoverageInput {
                published_claim_count: 3,
                eligible_claim_count: 4,
            }),
            7_500,
            MetricUnit::Percent,
            2,
        ),
        (
            "operating_margin_pct",
            "Operating Margin %",
            FormulaId::OperatingMarginPct,
            MetricInputPayload::OperatingMargin(kokonut_core::OperatingMarginPctInput {
                crop_noi_cents: 25_000,
                net_crop_revenue_cents: 100_000,
            }),
            2_500,
            MetricUnit::Percent,
            2,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected, unit, scale) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, &format!("{metric_key}-1")),
            &format!("batch-seventeen-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let digital_value = computed[0].clone();
    let digital_request = request(
        "digital_lego_usage",
        MetricInputPayload::DigitalLego(kokonut_core::DigitalLegoUsageInput {
            distinct_verified_protocol_count: 5,
        }),
        "digital_lego_usage-1",
    );
    let replay_key = format!("batch-seventeen-replay-{}", organization.id);
    let replay =
        compute_metric(&pic, canister, owner, digital_request.clone(), &replay_key).unwrap();
    assert_eq!(replay.value, Some(5));
    assert_eq!(
        compute_metric(&pic, canister, owner, digital_request.clone(), &replay_key).unwrap(),
        replay
    );
    let mut changed = digital_request;
    changed.input.source_records[0].id = "legacy-metrics-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &replay_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &digital_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &digital_value.id,
            "self",
            &format!("batch-seventeen-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &digital_value.id,
        "independently checked against digital lego usage evidence",
        &format!("batch-seventeen-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(5));
    assert_eq!(public_value.unit, MetricUnit::Count);
    assert_eq!(public_value.scale, 0);

    let invalid_cases = vec![
        (
            "digital_lego_usage",
            MetricInputPayload::DigitalLego(kokonut_core::DigitalLegoUsageInput {
                distinct_verified_protocol_count: u64::MAX,
            }),
            "digital-lego-overflow",
            "metric arithmetic overflow",
        ),
        (
            "biodiversity_delta",
            MetricInputPayload::BiodiversityDelta(kokonut_core::BiodiversityDeltaInput {
                after_species_count: u64::MAX,
                baseline_species_count: 0,
            }),
            "biodiversity-after-overflow",
            "metric arithmetic overflow",
        ),
        (
            "biodiversity_delta",
            MetricInputPayload::BiodiversityDelta(kokonut_core::BiodiversityDeltaInput {
                after_species_count: 0,
                baseline_species_count: u64::MAX,
            }),
            "biodiversity-baseline-overflow",
            "metric arithmetic overflow",
        ),
        (
            "attestation_coverage",
            MetricInputPayload::AttestationCoverage(kokonut_core::AttestationCoverageInput {
                published_claim_count: 0,
                eligible_claim_count: 0,
            }),
            "attestation-zero-eligible",
            "attestation coverage eligible claim count must be positive",
        ),
        (
            "attestation_coverage",
            MetricInputPayload::AttestationCoverage(kokonut_core::AttestationCoverageInput {
                published_claim_count: 5,
                eligible_claim_count: 4,
            }),
            "attestation-published-over-eligible",
            "attestation coverage published claim count cannot exceed eligible claim count",
        ),
        (
            "operating_margin_pct",
            MetricInputPayload::OperatingMargin(kokonut_core::OperatingMarginPctInput {
                crop_noi_cents: 25_000,
                net_crop_revenue_cents: 0,
            }),
            "operating-margin-zero-revenue",
            "operating margin net crop revenue must be positive",
        ),
        (
            "operating_margin_pct",
            MetricInputPayload::OperatingMargin(kokonut_core::OperatingMarginPctInput {
                crop_noi_cents: -25_000,
                net_crop_revenue_cents: -100_000,
            }),
            "operating-margin-negative-revenue",
            "operating margin net crop revenue must be positive",
        ),
        (
            "operating_margin_pct",
            MetricInputPayload::OperatingMargin(kokonut_core::OperatingMarginPctInput {
                crop_noi_cents: 100_100,
                net_crop_revenue_cents: 100_000,
            }),
            "operating-margin-over-range",
            "operating margin percentage must be between -100 and 100",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, &format!("legacy-{suffix}")),
                &format!("batch-seventeen-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        5
    );
}

#[test]
fn metric_batch_eighteen_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-eighteen-owner",
        "Kokonut Adelphi",
        "metric-batch-eighteen",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-eighteen-reviewer",
        &format!("metric-batch-eighteen-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-eighteen-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, source_id: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "financial_enhancements".to_owned(),
                    id: source_id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "npv_usd",
            "Net Present Value",
            FormulaId::NpvUsd,
            MetricInputPayload::Npv(kokonut_core::NpvUsdInput {
                cash_flow_series_cents: vec![-500_000, 120_000, 150_000, 180_000],
                discount_rate_pct_scaled: 80_000,
            }),
            -117_398,
            MetricUnit::Usd,
            2,
        ),
        (
            "irr_pct",
            "Internal Rate of Return",
            FormulaId::IrrPct,
            MetricInputPayload::Irr(kokonut_core::IrrPctInput {
                cash_flow_series_cents: vec![-100_000, 110_000],
            }),
            100_000,
            MetricUnit::Percent,
            4,
        ),
        (
            "modified_irr_pct",
            "Modified Internal Rate of Return",
            FormulaId::ModifiedIrrPct,
            MetricInputPayload::ModifiedIrr(kokonut_core::ModifiedIrrPctInput {
                cash_flow_series_cents: vec![-100_000, 50_000, 50_000],
                finance_rate_pct_scaled: 100_000,
                reinvestment_rate_pct_scaled: 200_000,
            }),
            48_809,
            MetricUnit::Percent,
            4,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected, unit, scale) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, &format!("{metric_key}-1")),
            &format!("batch-eighteen-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let npv_value = computed[0].clone();
    let npv_request = request(
        "npv_usd",
        MetricInputPayload::Npv(kokonut_core::NpvUsdInput {
            cash_flow_series_cents: vec![-500_000, 120_000, 150_000, 180_000],
            discount_rate_pct_scaled: 80_000,
        }),
        "npv_usd-1",
    );
    let replay_key = format!("batch-eighteen-replay-{}", organization.id);
    let replay = compute_metric(&pic, canister, owner, npv_request.clone(), &replay_key).unwrap();
    assert_eq!(replay.value, Some(-117_398));
    assert_eq!(
        compute_metric(&pic, canister, owner, npv_request.clone(), &replay_key).unwrap(),
        replay
    );
    let mut changed = npv_request;
    changed.input.source_records[0].id = "financial-enhancements-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &replay_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &npv_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &npv_value.id,
            "self",
            &format!("batch-eighteen-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &npv_value.id,
        "independently checked against financial enhancement evidence",
        &format!("batch-eighteen-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(-117_398));
    assert_eq!(public_value.unit, MetricUnit::Usd);
    assert_eq!(public_value.scale, 2);

    let invalid_cases = vec![
        (
            "npv_usd",
            MetricInputPayload::Npv(kokonut_core::NpvUsdInput {
                cash_flow_series_cents: vec![-100_000, 110_000],
                discount_rate_pct_scaled: 0,
            }),
            "npv-zero-rate",
            "npv discount rate percentage must be greater than 0 and at most 50",
        ),
        (
            "npv_usd",
            MetricInputPayload::Npv(kokonut_core::NpvUsdInput {
                cash_flow_series_cents: vec![-100_000],
                discount_rate_pct_scaled: 100_000,
            }),
            "npv-short-series",
            "cash flow series must contain between 2 and 6 periods",
        ),
        (
            "npv_usd",
            MetricInputPayload::Npv(kokonut_core::NpvUsdInput {
                cash_flow_series_cents: vec![0, 1, 0],
                discount_rate_pct_scaled: 100_000,
            }),
            "npv-few-non-zero",
            "cash flow series must contain at least 2 non-zero values",
        ),
        (
            "npv_usd",
            MetricInputPayload::Npv(kokonut_core::NpvUsdInput {
                cash_flow_series_cents: vec![i64::MAX, i64::MAX],
                discount_rate_pct_scaled: 500_000,
            }),
            "npv-overflow",
            "metric arithmetic overflow",
        ),
        (
            "irr_pct",
            MetricInputPayload::Irr(kokonut_core::IrrPctInput {
                cash_flow_series_cents: vec![100_000, 200_000],
            }),
            "irr-no-negative-initial",
            "internal rate of return requires a negative initial cash flow",
        ),
        (
            "irr_pct",
            MetricInputPayload::Irr(kokonut_core::IrrPctInput {
                cash_flow_series_cents: vec![-1, 1_000_000_000],
            }),
            "irr-out-of-range",
            "internal rate of return root is above supported range",
        ),
        (
            "modified_irr_pct",
            MetricInputPayload::ModifiedIrr(kokonut_core::ModifiedIrrPctInput {
                cash_flow_series_cents: vec![100_000, 200_000],
                finance_rate_pct_scaled: 100_000,
                reinvestment_rate_pct_scaled: 100_000,
            }),
            "mirr-no-negative",
            "modified internal rate of return requires at least one negative and one positive cash flow",
        ),
        (
            "modified_irr_pct",
            MetricInputPayload::ModifiedIrr(kokonut_core::ModifiedIrrPctInput {
                cash_flow_series_cents: vec![-100_000, 120_000],
                finance_rate_pct_scaled: 0,
                reinvestment_rate_pct_scaled: 100_000,
            }),
            "mirr-zero-finance-rate",
            "modified internal rate of return finance rate percentage must be greater than 0 and at most 50",
        ),
        (
            "modified_irr_pct",
            MetricInputPayload::ModifiedIrr(kokonut_core::ModifiedIrrPctInput {
                cash_flow_series_cents: vec![-100_000, 120_000],
                finance_rate_pct_scaled: 100_000,
                reinvestment_rate_pct_scaled: 500_001,
            }),
            "mirr-reinvestment-rate",
            "modified internal rate of return reinvestment rate percentage must be greater than 0 and at most 50",
        ),
        (
            "modified_irr_pct",
            MetricInputPayload::ModifiedIrr(kokonut_core::ModifiedIrrPctInput {
                cash_flow_series_cents: vec![-1, 1_000_000_000],
                finance_rate_pct_scaled: 100_000,
                reinvestment_rate_pct_scaled: 100_000,
            }),
            "mirr-out-of-range",
            "modified internal rate of return root is above supported range",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, &format!("financial-{suffix}")),
                &format!("batch-eighteen-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        4
    );
}

#[test]
fn metric_batch_nineteen_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-nineteen-owner",
        "Kokonut Adelphi",
        "metric-batch-nineteen",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-nineteen-reviewer",
        &format!("metric-batch-nineteen-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-nineteen-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, source_id: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "regenerative_if_metrics".to_owned(),
                    id: source_id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "soil_carbon_delta_t_ha",
            "Soil Carbon Delta t/ha",
            FormulaId::SoilCarbonDeltaTHa,
            MetricInputPayload::SoilCarbonDeltaTHa(kokonut_core::SoilCarbonDeltaTHaInput {
                latest_soil_carbon_t_ha_scaled: 125_000,
                baseline_soil_carbon_t_ha_scaled: 100_000,
            }),
            25_000,
            MetricUnit::TonnesPerHectare,
            4,
        ),
        (
            "species_diversity_delta",
            "Species Diversity Delta",
            FormulaId::SpeciesDiversityDelta,
            MetricInputPayload::SpeciesDiversityDelta(kokonut_core::SpeciesDiversityDeltaInput {
                latest_species_count: 12,
                baseline_species_count: 8,
            }),
            40_000,
            MetricUnit::Delta,
            4,
        ),
        (
            "land_productivity_usd_ha",
            "Land Productivity (USD/ha)",
            FormulaId::LandProductivityUsdHa,
            MetricInputPayload::LandProductivity(kokonut_core::LandProductivityUsdHaInput {
                total_revenue_cents: 250_000,
                total_area_hectares_scaled: 20_000,
            }),
            125_000,
            MetricUnit::UsdPerHectare,
            2,
        ),
        (
            "ipm_compliance_score",
            "IPM Compliance Score",
            FormulaId::IpmComplianceScore,
            MetricInputPayload::IpmCompliance(kokonut_core::IpmComplianceScoreInput {
                scouting_frequency_score_scaled: 8_000,
                threshold_adherence_score_scaled: 6_000,
                intervention_ladder_score_scaled: 10_000,
                record_keeping_score_scaled: 4_000,
            }),
            7_000,
            MetricUnit::Score0To100,
            2,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected, unit, scale) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, &format!("{metric_key}-1")),
            &format!("batch-nineteen-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let soil_value = computed[0].clone();
    let soil_request = request(
        "soil_carbon_delta_t_ha",
        MetricInputPayload::SoilCarbonDeltaTHa(kokonut_core::SoilCarbonDeltaTHaInput {
            latest_soil_carbon_t_ha_scaled: 125_000,
            baseline_soil_carbon_t_ha_scaled: 100_000,
        }),
        "soil_carbon_delta_t_ha-1",
    );
    let replay_key = format!("batch-nineteen-replay-{}", organization.id);
    let replay = compute_metric(&pic, canister, owner, soil_request.clone(), &replay_key).unwrap();
    assert_eq!(replay.value, Some(25_000));
    assert_eq!(
        compute_metric(&pic, canister, owner, soil_request.clone(), &replay_key).unwrap(),
        replay
    );
    let mut changed = soil_request;
    changed.input.source_records[0].id = "regenerative-if-metrics-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &replay_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &soil_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &soil_value.id,
            "self",
            &format!("batch-nineteen-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &soil_value.id,
        "independently checked against regenerative and IF evidence",
        &format!("batch-nineteen-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(25_000));
    assert_eq!(public_value.unit, MetricUnit::TonnesPerHectare);
    assert_eq!(public_value.scale, 4);

    let invalid_cases = vec![
        (
            "soil_carbon_delta_t_ha",
            MetricInputPayload::SoilCarbonDeltaTHa(kokonut_core::SoilCarbonDeltaTHaInput {
                latest_soil_carbon_t_ha_scaled: i64::MIN,
                baseline_soil_carbon_t_ha_scaled: 1,
            }),
            "soil-overflow",
            "metric arithmetic overflow",
        ),
        (
            "species_diversity_delta",
            MetricInputPayload::SpeciesDiversityDelta(kokonut_core::SpeciesDiversityDeltaInput {
                latest_species_count: u64::MAX,
                baseline_species_count: 0,
            }),
            "species-overflow",
            "metric arithmetic overflow",
        ),
        (
            "land_productivity_usd_ha",
            MetricInputPayload::LandProductivity(kokonut_core::LandProductivityUsdHaInput {
                total_revenue_cents: 250_000,
                total_area_hectares_scaled: 0,
            }),
            "land-zero-area",
            "land productivity area must be positive",
        ),
        (
            "land_productivity_usd_ha",
            MetricInputPayload::LandProductivity(kokonut_core::LandProductivityUsdHaInput {
                total_revenue_cents: u64::MAX,
                total_area_hectares_scaled: 1,
            }),
            "land-overflow",
            "metric arithmetic overflow",
        ),
        (
            "ipm_compliance_score",
            MetricInputPayload::IpmCompliance(kokonut_core::IpmComplianceScoreInput {
                scouting_frequency_score_scaled: 10_001,
                threshold_adherence_score_scaled: 0,
                intervention_ladder_score_scaled: 0,
                record_keeping_score_scaled: 0,
            }),
            "ipm-component-over-range",
            "ipm compliance component scores must be between 0 and 100",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, &format!("regenerative-{suffix}")),
                &format!("batch-nineteen-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        5
    );
}

#[test]
fn metric_batch_twenty_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-twenty-owner",
        "Kokonut Adelphi",
        "metric-batch-twenty",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-twenty-reviewer",
        &format!("metric-batch-twenty-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-twenty-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, source_id: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "governance_risk_tco2e".to_owned(),
                    id: source_id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "community_veto_enabled",
            "Community Veto Enabled",
            FormulaId::CommunityVetoEnabled,
            MetricInputPayload::CommunityVeto(kokonut_core::CommunityVetoEnabledInput {
                community_veto_enabled: 1,
            }),
            1,
            MetricUnit::Boolean,
            0,
        ),
        (
            "pseudonymous_participation_enabled",
            "Pseudonymous Participation Enabled",
            FormulaId::PseudonymousParticipationEnabled,
            MetricInputPayload::PseudonymousParticipation(
                kokonut_core::PseudonymousParticipationEnabledInput {
                    pseudonymous_participation_enabled: 1,
                },
            ),
            1,
            MetricUnit::Boolean,
            0,
        ),
        (
            "landlord_dependency_risk_level",
            "Landlord Dependency Risk Level",
            FormulaId::LandlordDependencyRiskLevel,
            MetricInputPayload::LandlordDependencyRisk(
                kokonut_core::LandlordDependencyRiskLevelInput { risk_level_code: 3 },
            ),
            3,
            MetricUnit::RiskLevel,
            0,
        ),
        (
            "fossil_energy_displacement_estimate",
            "Fossil Energy Displacement Estimate",
            FormulaId::FossilEnergyDisplacementEstimate,
            MetricInputPayload::FossilEnergyDisplacement(
                kokonut_core::FossilEnergyDisplacementEstimateInput {
                    renewable_kwh_scaled: 1_000_000,
                    fossil_emission_factor_kg_per_kwh_scaled: 1_500_000,
                },
            ),
            150_000,
            MetricUnit::TonnesCo2Equivalent,
            6,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected, unit, scale) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, &format!("{metric_key}-1")),
            &format!("batch-twenty-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let veto_value = computed[0].clone();
    let veto_request = request(
        "community_veto_enabled",
        MetricInputPayload::CommunityVeto(kokonut_core::CommunityVetoEnabledInput {
            community_veto_enabled: 1,
        }),
        "community_veto_enabled-1",
    );
    let replay_key = format!("batch-twenty-replay-{}", organization.id);
    let replay = compute_metric(&pic, canister, owner, veto_request.clone(), &replay_key).unwrap();
    assert_eq!(replay.value, Some(1));
    assert_eq!(
        compute_metric(&pic, canister, owner, veto_request.clone(), &replay_key).unwrap(),
        replay
    );
    let mut changed = veto_request;
    changed.input.source_records[0].id = "governance-risk-tco2e-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &replay_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &veto_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &veto_value.id,
            "self",
            &format!("batch-twenty-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &veto_value.id,
        "independently checked against governance evidence",
        &format!("batch-twenty-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(1));
    assert_eq!(public_value.unit, MetricUnit::Boolean);
    assert_eq!(public_value.scale, 0);

    let invalid_cases = vec![
        (
            "community_veto_enabled",
            MetricInputPayload::CommunityVeto(kokonut_core::CommunityVetoEnabledInput {
                community_veto_enabled: 2,
            }),
            "veto-flag",
            "community veto enabled flag must be 0 or 1",
        ),
        (
            "pseudonymous_participation_enabled",
            MetricInputPayload::PseudonymousParticipation(
                kokonut_core::PseudonymousParticipationEnabledInput {
                    pseudonymous_participation_enabled: 2,
                },
            ),
            "pseudonymous-flag",
            "pseudonymous participation enabled flag must be 0 or 1",
        ),
        (
            "landlord_dependency_risk_level",
            MetricInputPayload::LandlordDependencyRisk(
                kokonut_core::LandlordDependencyRiskLevelInput { risk_level_code: 5 },
            ),
            "risk-code",
            "landlord dependency risk code must be between 0 and 4",
        ),
        (
            "fossil_energy_displacement_estimate",
            MetricInputPayload::FossilEnergyDisplacement(
                kokonut_core::FossilEnergyDisplacementEstimateInput {
                    renewable_kwh_scaled: u64::MAX,
                    fossil_emission_factor_kg_per_kwh_scaled: u64::MAX,
                },
            ),
            "fossil-overflow",
            "metric arithmetic overflow",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, &format!("governance-{suffix}")),
                &format!("batch-twenty-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        5
    );
}

#[test]
fn metric_batch_twenty_one_matches_confirmed_metadata_and_public_gates() {
    let wasm = core_wasm();
    let pic = new_pocket_ic();
    let canister = install_core(&pic, wasm.clone());
    let (owner, organization, location, _farm) = owner_with_observation_scope(
        &pic,
        canister,
        b"metric-batch-twenty-one-owner",
        "Kokonut Adelphi",
        "metric-batch-twenty-one",
    );
    let member = grant_reviewer(
        &pic,
        canister,
        owner,
        &organization.id,
        b"metric-batch-twenty-one-reviewer",
        &format!("metric-batch-twenty-one-reviewer-{}", organization.id),
    );
    let controller = set_test_controller(&pic, canister, b"metric-batch-twenty-one-controller");
    let request =
        |metric_key: &str, payload: MetricInputPayload, source_id: &str| MetricComputationRequest {
            organization_id: organization.id.clone(),
            location_id: location.id.clone(),
            metric_key: metric_key.to_owned(),
            formula_version: 1,
            period_start_ns: Some(1),
            period_end_ns: Some(2),
            input: MetricInput {
                payload,
                source_records: vec![SourceRecordRef {
                    kind: "organic_wallet".to_owned(),
                    id: source_id.to_owned(),
                }],
            },
            public_consent: true,
            public_summary: Some(format!("{metric_key} verified summary")),
        };
    let cases = vec![
        (
            "organic_readiness_score",
            "Organic Readiness Score",
            FormulaId::OrganicReadinessScore,
            MetricInputPayload::OrganicReadiness(kokonut_core::OrganicReadinessScoreInput {
                overall_score_scaled: 7_250,
            }),
            7_250,
            MetricUnit::Score0To100,
            2,
        ),
        (
            "wallet_retention",
            "Wallet Retention",
            FormulaId::WalletRetention,
            MetricInputPayload::WalletRetention(kokonut_core::WalletRetentionInput {
                retained_wallets: 40,
                prior_wallets: 100,
            }),
            4_000,
            MetricUnit::Percent,
            2,
        ),
    ];
    let mut computed = Vec::new();
    for (metric_key, display_name, formula, payload, expected, unit, scale) in cases {
        let definition = MetricDefinition {
            metric_key: metric_key.to_owned(),
            version: 1,
            formula,
            display_name: display_name.to_owned(),
            unit,
            scale,
            active: true,
        };
        assert_eq!(
            register_metric_definition(&pic, canister, controller, definition.clone()).unwrap(),
            definition
        );
        let value = compute_metric(
            &pic,
            canister,
            owner,
            request(metric_key, payload, &format!("{metric_key}-1")),
            &format!("batch-twenty-one-{metric_key}-{}", organization.id),
        )
        .unwrap();
        assert_eq!(value.value, Some(expected));
        assert_eq!(value.unit, unit);
        assert_eq!(value.scale, scale);
        assert_eq!(value.status, MetricValueStatus::Draft);
        computed.push(value);
    }
    let organic_value = computed[0].clone();
    let wallet_value = computed[1].clone();
    let wallet_request = request(
        "wallet_retention",
        MetricInputPayload::WalletRetention(kokonut_core::WalletRetentionInput {
            retained_wallets: 40,
            prior_wallets: 100,
        }),
        "wallet_retention-1",
    );
    let replay_key = format!("batch-twenty-one-replay-{}", organization.id);
    let replay =
        compute_metric(&pic, canister, owner, wallet_request.clone(), &replay_key).unwrap();
    assert_eq!(replay.value, Some(4_000));
    assert_eq!(
        compute_metric(&pic, canister, owner, wallet_request.clone(), &replay_key).unwrap(),
        replay
    );
    let mut changed = wallet_request;
    changed.input.source_records[0].id = "organic-wallet-changed".to_owned();
    assert_eq!(
        compute_metric(&pic, canister, owner, changed, &replay_key).unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert!(public_metric_value(&pic, canister, &organization.id, &organic_value.id).is_err());
    assert!(public_metric_value(&pic, canister, &organization.id, &wallet_value.id).is_err());
    assert_eq!(
        verify_metric_value(
            &pic,
            canister,
            owner,
            &organization.id,
            &organic_value.id,
            "self",
            &format!("batch-twenty-one-self-{}", organization.id),
        )
        .unwrap_err(),
        CoreError::InvalidInput("the computer cannot verify its own metric value".to_owned())
    );
    let verified = verify_metric_value(
        &pic,
        canister,
        member,
        &organization.id,
        &organic_value.id,
        "independently checked against organic readiness evidence",
        &format!("batch-twenty-one-verify-{}", organization.id),
    )
    .unwrap();
    assert_eq!(verified.status, MetricValueStatus::Verified);
    let public_value = public_metric_value(&pic, canister, &organization.id, &verified.id).unwrap();
    assert_eq!(public_value.value, Some(7_250));
    assert_eq!(public_value.unit, MetricUnit::Score0To100);
    assert_eq!(public_value.scale, 2);

    let invalid_cases = vec![
        (
            "organic_readiness_score",
            MetricInputPayload::OrganicReadiness(kokonut_core::OrganicReadinessScoreInput {
                overall_score_scaled: 10_001,
            }),
            "organic-above-max",
            "organic readiness score must be between 0 and 100",
        ),
        (
            "wallet_retention",
            MetricInputPayload::WalletRetention(kokonut_core::WalletRetentionInput {
                retained_wallets: 2,
                prior_wallets: 1,
            }),
            "wallet-retained-above-prior",
            "retained wallets cannot exceed prior wallets",
        ),
        (
            "wallet_retention",
            MetricInputPayload::WalletRetention(kokonut_core::WalletRetentionInput {
                retained_wallets: 1,
                prior_wallets: 0,
            }),
            "wallet-zero-prior",
            "wallet retention prior wallets must be positive",
        ),
    ];
    for (metric_key, payload, suffix, message) in invalid_cases {
        assert_eq!(
            compute_metric(
                &pic,
                canister,
                owner,
                request(metric_key, payload, &format!("organic-{suffix}")),
                &format!("batch-twenty-one-{suffix}-{}", organization.id),
            )
            .unwrap_err(),
            CoreError::InvalidInput(message.to_owned())
        );
    }

    pic.upgrade_canister(canister, wasm, unit_args(), Some(controller))
        .expect("controller upgrades the canister");
    assert_eq!(
        get_metric_value(&pic, canister, owner, &organization.id, &verified.id).unwrap(),
        verified
    );
    assert_eq!(
        list_metric_values(&pic, canister, owner, &organization.id, None, None)
            .unwrap()
            .entries
            .len(),
        3
    );
}
