//! PocketIC coverage for the `kokonut_forms` registry and core delegation.
//!
//! Two canisters are installed on one application subnet. Forms authorizes
//! every protected read/write by calling `kokonut_core.forms_authorize`; no
//! membership is duplicated in the Forms canister.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_forms_canister::{
    CapitalCapacityAssessment, CapitalCapacityAssessmentInput, CapitalCapacityRecord,
    CapitalCaptureRisk, CapitalCaptureRiskInput, CapitalCaptureRiskRecord,
    CapitalDiversionObservation, CapitalDiversionObservationInput, CapitalDiversionRecord,
    CapitalForm, CapitalFormDefinition, CapitalRecordStatus, CapitalValuationInput,
    CapitalValuationRecord, CapitalValuationReportPage, CapitalValuationTransitionInput,
    FormsAuditPage, FormsDomainExportInput, FormsDomainExportManifest, FormsDomainExportPage,
    FormsError, FormsExportInput, FormsExportManifest, FormsExportPage, UsdCents, ValuationMethod,
};
use kokonut_identity::MembershipRole;
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;

type ApiResult<T> = Result<T, FormsError>;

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
            "cannot read the wasm at {}: {error}\n\
             Build it first with:\n  \
             cargo build --release --target wasm32-unknown-unknown -p kokonut_core -p kokonut_forms_canister",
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

fn valuation_input(
    organization_id: &str,
    location_id: &str,
    valuation_key: &str,
) -> CapitalValuationInput {
    CapitalValuationInput {
        organization_id: organization_id.to_owned(),
        valuation_key: valuation_key.to_owned(),
        form: CapitalForm::Natural,
        location_id: location_id.to_owned(),
        period_start_ns: 1,
        period_end_ns: 2,
        quantity_scaled: 10,
        unit: "kg".to_owned(),
        total_value: UsdCents(1_000),
        valuation_method: ValuationMethod::MarketPrice,
        source_record: Some("source-1".to_owned()),
        source_version: Some(1),
        evidence_refs: vec!["evidence-1".to_owned()],
    }
}

fn forms_create(
    pic: &PocketIc,
    forms: Principal,
    caller: Principal,
    input: &CapitalValuationInput,
    key: &str,
) -> ApiResult<CapitalValuationRecord> {
    update::<ApiResult<CapitalValuationRecord>>(
        pic,
        forms,
        caller,
        "forms_create_valuation",
        encode_args((input.clone(), key.to_owned())).unwrap(),
    )
}

fn forms_get(
    pic: &PocketIc,
    forms: Principal,
    caller: Principal,
    organization_id: &str,
    location_id: &str,
    valuation_key: &str,
) -> ApiResult<CapitalValuationRecord> {
    update::<ApiResult<CapitalValuationRecord>>(
        pic,
        forms,
        caller,
        "forms_get_valuation",
        encode_args((
            organization_id.to_owned(),
            location_id.to_owned(),
            valuation_key.to_owned(),
        ))
        .unwrap(),
    )
}

fn forms_list(
    pic: &PocketIc,
    forms: Principal,
    caller: Principal,
    organization_id: &str,
    location_id: &str,
    after: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<CapitalValuationRecord>> {
    update::<ApiResult<Vec<CapitalValuationRecord>>>(
        pic,
        forms,
        caller,
        "forms_list_valuations",
        encode_args((
            organization_id.to_owned(),
            location_id.to_owned(),
            after,
            limit,
        ))
        .unwrap(),
    )
}

#[allow(clippy::too_many_arguments)]
fn forms_transition(
    pic: &PocketIc,
    forms: Principal,
    caller: Principal,
    method: &str,
    organization_id: &str,
    location_id: &str,
    valuation_key: &str,
    reason: &str,
    key: &str,
) -> ApiResult<CapitalValuationRecord> {
    let input = CapitalValuationTransitionInput {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        valuation_key: valuation_key.to_owned(),
        reason: reason.to_owned(),
    };
    update::<ApiResult<CapitalValuationRecord>>(
        pic,
        forms,
        caller,
        method,
        encode_args((input, key.to_owned())).unwrap(),
    )
}

fn forms_audit(pic: &PocketIc, forms: Principal, caller: Principal) -> FormsAuditPage {
    query::<ApiResult<FormsAuditPage>>(
        pic,
        forms,
        caller,
        "forms_list_audit",
        encode_args((None::<u64>, None::<u16>)).unwrap(),
    )
    .expect("forms audit")
}

#[test]
fn dictionary_and_valuation_registry_use_core_delegation_and_survive_upgrade() {
    let pic = new_pocket_ic();
    let core = install(&pic, wasm_from("KOKONUT_CORE_WASM", "kokonut_core.wasm"));
    let forms = install(
        &pic,
        wasm_from("KOKONUT_FORMS_WASM", "kokonut_forms_canister.wasm"),
    );
    let owner = user(b"forms-owner");
    let member = user(b"forms-member");
    let outsider = user(b"forms-outsider");
    set_controller(&pic, core, owner);
    set_controller(&pic, forms, owner);

    // Core trusts the Forms canister; Forms trusts the core canister.
    update::<ApiResult<Principal>>(
        &pic,
        core,
        owner,
        "configure_forms_canister",
        encode_args((forms,)).unwrap(),
    )
    .expect("core delegation config");
    update::<ApiResult<Principal>>(
        &pic,
        forms,
        owner,
        "forms_configure_core_canister",
        encode_args((core,)).unwrap(),
    )
    .expect("forms core config");
    assert_eq!(
        query::<ApiResult<Principal>>(
            &pic,
            forms,
            owner,
            "forms_core_canister",
            encode_args(()).unwrap(),
        )
        .expect("core config read"),
        core
    );
    assert!(matches!(
        query::<ApiResult<Principal>>(
            &pic,
            forms,
            outsider,
            "forms_core_canister",
            encode_args(()).unwrap(),
        ),
        Err(FormsError::NotFound)
    ));

    create_profile(&pic, core, owner);
    let organization = create_organization(&pic, core, owner, "Kokonut Adelphi", "forms-org-1");
    let location = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "Adelphi North",
        "adelphi-north",
        "forms-location-1",
    );
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "forms-member-1",
    );

    let forms_dictionary = query::<Vec<CapitalFormDefinition>>(
        &pic,
        forms,
        outsider,
        "forms_list_capital_forms",
        encode_args(()).unwrap(),
    );
    assert_eq!(forms_dictionary.len(), 8);
    assert_eq!(forms_dictionary[0].key, "natural");
    assert_eq!(forms_dictionary[7].key, "spiritual");
    assert_eq!(forms_dictionary[7].name, "Spiritual");
    assert_eq!(forms_dictionary[7].sort_order, 8);

    let input = valuation_input(&organization.id, &location.id, "valuation-1");
    let created = forms_create(&pic, forms, owner, &input, "valuation-key-1")
        .expect("owner creates valuation");
    assert_eq!(created.organization_id, organization.id);
    assert_eq!(created.valuation.valuation_key, "valuation-1");
    assert_eq!(created.valuation.status, CapitalRecordStatus::Draft);
    assert_eq!(created.valuation.created_by, owner.to_text());
    assert_eq!(
        forms_create(&pic, forms, owner, &input, "valuation-key-1")
            .expect("exact replay returns original"),
        created
    );
    let mut changed = input.clone();
    changed.quantity_scaled = 11;
    assert!(matches!(
        forms_create(&pic, forms, owner, &changed, "valuation-key-1"),
        Err(FormsError::IdempotencyConflict)
    ));
    assert!(matches!(
        forms_create(&pic, forms, owner, &input, "valuation-key-other"),
        Err(FormsError::AlreadyExists)
    ));
    assert!(matches!(
        forms_create(&pic, forms, member, &input, "valuation-key-member"),
        Err(FormsError::NotFound)
    ));
    assert!(matches!(
        forms_create(&pic, forms, outsider, &input, "valuation-key-outsider"),
        Err(FormsError::NotFound)
    ));

    assert_eq!(
        forms_get(
            &pic,
            forms,
            member,
            &organization.id,
            &location.id,
            "valuation-1"
        )
        .expect("member reads valuation"),
        created
    );
    assert_eq!(
        forms_list(
            &pic,
            forms,
            member,
            &organization.id,
            &location.id,
            None,
            Some(1),
        )
        .expect("member lists valuations"),
        vec![created.clone()]
    );
    assert!(matches!(
        forms_get(
            &pic,
            forms,
            outsider,
            &organization.id,
            &location.id,
            "valuation-1"
        ),
        Err(FormsError::NotFound)
    ));
    assert!(matches!(
        forms_get(
            &pic,
            forms,
            member,
            &organization.id,
            "loc-ffffffffffffffff",
            "valuation-1"
        ),
        Err(FormsError::NotFound)
    ));

    let audit = forms_audit(&pic, forms, owner);
    assert_eq!(
        audit
            .entries
            .iter()
            .filter(|entry| entry.action == "forms_valuation_created")
            .count(),
        1,
        "replay must not duplicate audit"
    );

    pic.upgrade_canister(
        forms,
        wasm_from("KOKONUT_FORMS_WASM", "kokonut_forms_canister.wasm"),
        encode_args(()).unwrap(),
        Some(owner),
    )
    .expect("forms upgrade");
    assert_eq!(
        forms_get(
            &pic,
            forms,
            member,
            &organization.id,
            &location.id,
            "valuation-1"
        )
        .expect("valuation survives upgrade"),
        created
    );
    assert_eq!(
        forms_create(&pic, forms, owner, &input, "valuation-key-1")
            .expect("receipt survives upgrade"),
        created
    );
    let audit_after_upgrade = forms_audit(&pic, forms, owner);
    assert_eq!(
        &audit_after_upgrade.entries[..audit.entries.len()],
        &audit.entries[..],
        "upgrade must preserve audit history"
    );

    let successor = user(b"forms-successor-controller");
    set_controller(&pic, forms, successor);
    let successor_audit = forms_audit(&pic, forms, successor);
    assert_eq!(
        successor_audit
            .entries
            .iter()
            .filter(|entry| entry.action == "forms_valuation_created")
            .count(),
        1,
        "successor controller reads the forms audit"
    );

    // Lifecycle: owner creates, member reviews/publishes, owner cannot review
    // their own record, and transitions are replay-safe and upgrade-safe.
    assert!(matches!(
        forms_transition(
            &pic,
            forms,
            owner,
            "forms_verify_valuation",
            &organization.id,
            &location.id,
            "valuation-1",
            "self review must fail",
            "verify-self",
        ),
        Err(FormsError::InvalidInput(_))
    ));
    let second_input = valuation_input(&organization.id, &location.id, "valuation-2");
    let second = forms_create(&pic, forms, owner, &second_input, "valuation-key-2")
        .expect("second valuation");
    assert_eq!(second.valuation.status, CapitalRecordStatus::Draft);
    let verified = forms_transition(
        &pic,
        forms,
        member,
        "forms_verify_valuation",
        &organization.id,
        &location.id,
        "valuation-2",
        "independent review",
        "verify-2",
    )
    .expect("member verifies owner valuation");
    assert_eq!(verified.valuation.status, CapitalRecordStatus::Verified);
    assert_eq!(verified.valuation.reviewed_by, Some(member.to_text()));
    assert_eq!(
        forms_transition(
            &pic,
            forms,
            member,
            "forms_verify_valuation",
            &organization.id,
            &location.id,
            "valuation-2",
            "independent review",
            "verify-2",
        )
        .expect("verification replay"),
        verified
    );
    assert!(matches!(
        forms_transition(
            &pic,
            forms,
            member,
            "forms_verify_valuation",
            &organization.id,
            &location.id,
            "valuation-2",
            "changed reason",
            "verify-2",
        ),
        Err(FormsError::IdempotencyConflict)
    ));
    let published = forms_transition(
        &pic,
        forms,
        member,
        "forms_publish_valuation",
        &organization.id,
        &location.id,
        "valuation-2",
        "publish reviewed valuation",
        "publish-2",
    )
    .expect("member publishes verified valuation");
    assert_eq!(published.valuation.status, CapitalRecordStatus::Published);
    assert!(matches!(
        forms_transition(
            &pic,
            forms,
            owner,
            "forms_reject_valuation",
            &organization.id,
            &location.id,
            "valuation-2",
            "published records are terminal",
            "reject-published",
        ),
        Err(FormsError::InvalidInput(_))
    ));

    let third_input = valuation_input(&organization.id, &location.id, "valuation-3");
    forms_create(&pic, forms, owner, &third_input, "valuation-key-3").expect("third valuation");
    let rejected = forms_transition(
        &pic,
        forms,
        member,
        "forms_reject_valuation",
        &organization.id,
        &location.id,
        "valuation-3",
        "needs rework",
        "reject-3",
    )
    .expect("member rejects");
    assert_eq!(rejected.valuation.status, CapitalRecordStatus::Rejected);
    let reworked = forms_transition(
        &pic,
        forms,
        member,
        "forms_rework_valuation",
        &organization.id,
        &location.id,
        "valuation-3",
        "reworked for review",
        "rework-3",
    )
    .expect("member reworks");
    assert_eq!(reworked.valuation.status, CapitalRecordStatus::Draft);
    let reverified = forms_transition(
        &pic,
        forms,
        member,
        "forms_verify_valuation",
        &organization.id,
        &location.id,
        "valuation-3",
        "re-reviewed",
        "verify-3",
    )
    .expect("member verifies reworked valuation");
    assert_eq!(reverified.valuation.status, CapitalRecordStatus::Verified);
    assert_eq!(
        forms_transition(
            &pic,
            forms,
            outsider,
            "forms_publish_valuation",
            &organization.id,
            &location.id,
            "valuation-3",
            "outsider publish",
            "publish-outsider",
        )
        .unwrap_err(),
        FormsError::NotFound
    );
    let republished = forms_transition(
        &pic,
        forms,
        member,
        "forms_publish_valuation",
        &organization.id,
        &location.id,
        "valuation-3",
        "publish after rework",
        "publish-3",
    )
    .expect("member publishes after rework");
    assert_eq!(republished.valuation.status, CapitalRecordStatus::Published);

    pic.upgrade_canister(
        forms,
        wasm_from("KOKONUT_FORMS_WASM", "kokonut_forms_canister.wasm"),
        encode_args(()).unwrap(),
        Some(successor),
    )
    .expect("forms upgrade after lifecycle");
    assert_eq!(
        forms_get(
            &pic,
            forms,
            member,
            &organization.id,
            &location.id,
            "valuation-2"
        )
        .expect("published valuation survives upgrade")
        .valuation
        .status,
        CapitalRecordStatus::Published
    );
    assert_eq!(
        forms_transition(
            &pic,
            forms,
            member,
            "forms_publish_valuation",
            &organization.id,
            &location.id,
            "valuation-2",
            "publish reviewed valuation",
            "publish-2",
        )
        .expect("publish receipt survives upgrade"),
        published
    );
    assert_eq!(
        forms_get(
            &pic,
            forms,
            member,
            &organization.id,
            &location.id,
            "valuation-3"
        )
        .expect("reworked valuation survives upgrade")
        .valuation
        .status,
        CapitalRecordStatus::Published
    );
    let lifecycle_audit = forms_audit(&pic, forms, successor);
    for action in [
        "forms_valuation_verified",
        "forms_valuation_rejected",
        "forms_valuation_reworked",
        "forms_valuation_published",
    ] {
        assert!(
            lifecycle_audit
                .entries
                .iter()
                .any(|entry| entry.action == action),
            "missing {action} audit"
        );
    }

    // Capacity, diversion, and capture-risk records share the same delegated
    // authorization, replay, paging, and upgrade guarantees.
    let capacity_input = CapitalCapacityAssessmentInput {
        organization_id: organization.id.clone(),
        assessment: CapitalCapacityAssessment {
            assessment_key: "capacity-1".to_owned(),
            form: CapitalForm::Natural,
            location_id: location.id.clone(),
            period_start_ns: 1,
            period_end_ns: 2,
            stock_scaled: 100,
            output_capacity_scaled: 80,
            mobilization_pct_scaled: Some(50),
            evidence_refs: vec!["evidence-capacity".to_owned()],
            source_record: Some("source-capacity".to_owned()),
            source_version: Some(1),
        },
    };
    let capacity = update::<ApiResult<CapitalCapacityRecord>>(
        &pic,
        forms,
        owner,
        "forms_create_capacity_assessment",
        encode_args((capacity_input.clone(), "capacity-key-1".to_owned())).unwrap(),
    )
    .expect("owner creates capacity assessment");
    assert_eq!(capacity.assessment.assessment_key, "capacity-1");
    assert_eq!(
        update::<ApiResult<CapitalCapacityRecord>>(
            &pic,
            forms,
            owner,
            "forms_create_capacity_assessment",
            encode_args((capacity_input.clone(), "capacity-key-1".to_owned())).unwrap(),
        )
        .expect("capacity replay"),
        capacity
    );
    assert!(matches!(
        update::<ApiResult<CapitalCapacityRecord>>(
            &pic,
            forms,
            member,
            "forms_create_capacity_assessment",
            encode_args((capacity_input.clone(), "capacity-key-member".to_owned())).unwrap(),
        ),
        Err(FormsError::NotFound)
    ));
    assert_eq!(
        update::<ApiResult<Vec<CapitalCapacityRecord>>>(
            &pic,
            forms,
            member,
            "forms_list_capacity_assessments",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(1u16)
            ))
            .unwrap(),
        )
        .expect("member lists capacity"),
        vec![capacity.clone()]
    );

    let diversion_input = CapitalDiversionObservationInput {
        organization_id: organization.id.clone(),
        observation: CapitalDiversionObservation {
            observation_key: "diversion-1".to_owned(),
            form: CapitalForm::Social,
            location_id: location.id.clone(),
            period_start_ns: 1,
            period_end_ns: 2,
            consumption: UsdCents(10),
            reinvestment: UsdCents(4),
            diversion_index_scaled: Some(6),
            evidence_refs: vec!["evidence-diversion".to_owned()],
            source_record: Some("source-diversion".to_owned()),
            source_version: Some(1),
        },
    };
    let diversion = update::<ApiResult<CapitalDiversionRecord>>(
        &pic,
        forms,
        owner,
        "forms_create_diversion_observation",
        encode_args((diversion_input.clone(), "diversion-key-1".to_owned())).unwrap(),
    )
    .expect("owner creates diversion observation");
    assert_eq!(
        update::<ApiResult<CapitalDiversionRecord>>(
            &pic,
            forms,
            owner,
            "forms_create_diversion_observation",
            encode_args((diversion_input.clone(), "diversion-key-1".to_owned())).unwrap(),
        )
        .expect("diversion replay"),
        diversion
    );
    assert_eq!(
        update::<ApiResult<Vec<CapitalDiversionRecord>>>(
            &pic,
            forms,
            member,
            "forms_list_diversion_observations",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(1u16)
            ))
            .unwrap(),
        )
        .expect("member lists diversion"),
        vec![diversion.clone()]
    );

    let risk_input = CapitalCaptureRiskInput {
        organization_id: organization.id.clone(),
        risk: CapitalCaptureRisk {
            risk_key: "risk-1".to_owned(),
            form: CapitalForm::Cultural,
            location_id: location.id.clone(),
            level: "medium".to_owned(),
            description: "capture risk description".to_owned(),
            evidence_refs: vec!["evidence-risk".to_owned()],
            source_record: Some("source-risk".to_owned()),
            source_version: Some(1),
        },
    };
    let risk = update::<ApiResult<CapitalCaptureRiskRecord>>(
        &pic,
        forms,
        owner,
        "forms_create_capture_risk",
        encode_args((risk_input.clone(), "risk-key-1".to_owned())).unwrap(),
    )
    .expect("owner creates capture risk");
    assert_eq!(
        update::<ApiResult<CapitalCaptureRiskRecord>>(
            &pic,
            forms,
            owner,
            "forms_create_capture_risk",
            encode_args((risk_input.clone(), "risk-key-1".to_owned())).unwrap(),
        )
        .expect("capture risk replay"),
        risk
    );
    assert_eq!(
        update::<ApiResult<Vec<CapitalCaptureRiskRecord>>>(
            &pic,
            forms,
            member,
            "forms_list_capture_risks",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(1u16)
            ))
            .unwrap(),
        )
        .expect("member lists capture risk"),
        vec![risk.clone()]
    );
    assert!(matches!(
        update::<ApiResult<Vec<CapitalCaptureRiskRecord>>>(
            &pic,
            forms,
            outsider,
            "forms_list_capture_risks",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(1u16)
            ))
            .unwrap(),
        ),
        Err(FormsError::NotFound)
    ));

    pic.upgrade_canister(
        forms,
        wasm_from("KOKONUT_FORMS_WASM", "kokonut_forms_canister.wasm"),
        encode_args(()).unwrap(),
        Some(successor),
    )
    .expect("forms upgrade after assessments");
    assert_eq!(
        update::<ApiResult<CapitalCapacityRecord>>(
            &pic,
            forms,
            owner,
            "forms_create_capacity_assessment",
            encode_args((capacity_input, "capacity-key-1".to_owned())).unwrap(),
        )
        .expect("capacity receipt survives upgrade"),
        capacity
    );
    assert_eq!(
        update::<ApiResult<CapitalDiversionRecord>>(
            &pic,
            forms,
            owner,
            "forms_create_diversion_observation",
            encode_args((diversion_input, "diversion-key-1".to_owned())).unwrap(),
        )
        .expect("diversion receipt survives upgrade"),
        diversion
    );
    assert_eq!(
        update::<ApiResult<CapitalCaptureRiskRecord>>(
            &pic,
            forms,
            owner,
            "forms_create_capture_risk",
            encode_args((risk_input, "risk-key-1".to_owned())).unwrap(),
        )
        .expect("capture risk receipt survives upgrade"),
        risk
    );
    let assessment_audit = forms_audit(&pic, forms, successor);
    for action in [
        "forms_capacity_assessment_created",
        "forms_diversion_observation_created",
        "forms_capture_risk_created",
    ] {
        assert!(
            assessment_audit
                .entries
                .iter()
                .any(|entry| entry.action == action),
            "missing {action} audit"
        );
    }

    // Bounded report page: counts are for the returned page only, not a
    // global total or a financial aggregation.
    let report = update::<ApiResult<CapitalValuationReportPage>>(
        &pic,
        forms,
        member,
        "forms_valuation_report",
        encode_args((
            organization.id.clone(),
            location.id.clone(),
            None::<String>,
            Some(10u16),
        ))
        .unwrap(),
    )
    .expect("member reads valuation report");
    assert_eq!(report.entries.len(), 3);
    assert_eq!(report.scanned, 3);
    assert_eq!(report.next_after_valuation_key, None);
    assert_eq!(report.status.draft, 1);
    assert_eq!(report.status.verified, 0);
    assert_eq!(report.status.published, 2);
    assert_eq!(report.status.rejected, 0);
    let natural = report
        .forms
        .iter()
        .find(|summary| summary.form == CapitalForm::Natural)
        .expect("natural summary");
    assert_eq!(natural.total, 3);
    assert_eq!(natural.status.draft, 1);
    assert_eq!(natural.status.published, 2);
    let spiritual = report
        .forms
        .iter()
        .find(|summary| summary.form == CapitalForm::Spiritual)
        .expect("spiritual summary");
    assert_eq!(spiritual.total, 0);

    let first_page = update::<ApiResult<CapitalValuationReportPage>>(
        &pic,
        forms,
        member,
        "forms_valuation_report",
        encode_args((
            organization.id.clone(),
            location.id.clone(),
            None::<String>,
            Some(1u16),
        ))
        .unwrap(),
    )
    .expect("first report page");
    assert_eq!(first_page.entries.len(), 1);
    assert_eq!(
        first_page.next_after_valuation_key.as_deref(),
        Some("valuation-1")
    );
    assert_eq!(first_page.status.draft, 1);
    let second_page = update::<ApiResult<CapitalValuationReportPage>>(
        &pic,
        forms,
        member,
        "forms_valuation_report",
        encode_args((
            organization.id.clone(),
            location.id.clone(),
            Some("valuation-1".to_owned()),
            Some(1u16),
        ))
        .unwrap(),
    )
    .expect("second report page");
    assert_eq!(second_page.entries.len(), 1);
    assert_eq!(
        second_page.next_after_valuation_key.as_deref(),
        Some("valuation-2")
    );
    assert_eq!(second_page.status.published, 1);
    assert!(matches!(
        update::<ApiResult<CapitalValuationReportPage>>(
            &pic,
            forms,
            outsider,
            "forms_valuation_report",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        ),
        Err(FormsError::NotFound)
    ));

    // Bounded JSON export: the manifest digest covers the exact returned
    // payload, and replay/upgrade return the same payload and manifest.
    let export_input = FormsExportInput {
        manifest_key: "export-1".to_owned(),
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        after_valuation_key: None,
        limit: Some(10),
    };
    let export = update::<ApiResult<FormsExportPage>>(
        &pic,
        forms,
        member,
        "forms_create_export_manifest",
        encode_args((export_input.clone(), "export-key-1".to_owned())).unwrap(),
    )
    .expect("member exports valuations");
    assert_eq!(export.manifest.record_count, 3);
    assert_eq!(
        export.manifest.content_digest,
        kokonut_identity::observation::sha256_hex(export.payload.as_bytes())
    );
    assert!(export.payload.contains("valuation-1"));
    assert!(export.payload.contains("valuation-2"));
    assert!(export.payload.contains("valuation-3"));
    assert_eq!(
        update::<ApiResult<FormsExportPage>>(
            &pic,
            forms,
            member,
            "forms_create_export_manifest",
            encode_args((export_input.clone(), "export-key-1".to_owned())).unwrap(),
        )
        .expect("export replay"),
        export
    );
    let mut changed_export = export_input.clone();
    changed_export.limit = Some(2);
    assert!(matches!(
        update::<ApiResult<FormsExportPage>>(
            &pic,
            forms,
            member,
            "forms_create_export_manifest",
            encode_args((changed_export, "export-key-1".to_owned())).unwrap(),
        ),
        Err(FormsError::IdempotencyConflict)
    ));
    assert!(matches!(
        update::<ApiResult<FormsExportPage>>(
            &pic,
            forms,
            member,
            "forms_create_export_manifest",
            encode_args((export_input.clone(), "export-key-other".to_owned())).unwrap(),
        ),
        Err(FormsError::AlreadyExists)
    ));
    assert_eq!(
        update::<ApiResult<Vec<FormsExportManifest>>>(
            &pic,
            forms,
            member,
            "forms_list_export_manifests",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        )
        .expect("member lists export manifests"),
        vec![export.manifest.clone()]
    );
    assert!(matches!(
        update::<ApiResult<Vec<FormsExportManifest>>>(
            &pic,
            forms,
            outsider,
            "forms_list_export_manifests",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        ),
        Err(FormsError::NotFound)
    ));

    // Domain export includes every Forms record family. The limit applies per
    // family; each family has its own cursor and manifest window.
    let domain_input = FormsDomainExportInput {
        manifest_key: "domain-export-1".to_owned(),
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        after_valuation_key: None,
        after_assessment_key: None,
        after_observation_key: None,
        after_risk_key: None,
        limit: Some(10),
    };
    let domain_export = update::<ApiResult<FormsDomainExportPage>>(
        &pic,
        forms,
        member,
        "forms_create_domain_export_manifest",
        encode_args((domain_input.clone(), "domain-export-key-1".to_owned())).unwrap(),
    )
    .expect("member exports all Forms records");
    assert_eq!(domain_export.manifest.record_count, 6);
    assert_eq!(domain_export.manifest.valuations.count, 3);
    assert_eq!(
        domain_export.manifest.valuations.first_key.as_deref(),
        Some("valuation-1")
    );
    assert_eq!(
        domain_export.manifest.valuations.last_key.as_deref(),
        Some("valuation-3")
    );
    assert_eq!(domain_export.manifest.valuations.next_after_key, None);
    assert_eq!(domain_export.manifest.capacity_assessments.count, 1);
    assert_eq!(
        domain_export
            .manifest
            .capacity_assessments
            .first_key
            .as_deref(),
        Some("capacity-1")
    );
    assert_eq!(domain_export.manifest.diversion_observations.count, 1);
    assert_eq!(domain_export.manifest.capture_risks.count, 1);
    assert_eq!(
        domain_export.manifest.content_digest,
        kokonut_identity::observation::sha256_hex(domain_export.payload.as_bytes())
    );
    let payload: serde_json::Value =
        serde_json::from_str(&domain_export.payload).expect("domain export payload is JSON");
    assert_eq!(payload["valuations"].as_array().map(Vec::len), Some(3));
    assert_eq!(
        payload["capacity_assessments"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(
        payload["diversion_observations"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(payload["capture_risks"].as_array().map(Vec::len), Some(1));
    assert!(domain_export.payload.contains("capacity-1"));
    assert!(domain_export.payload.contains("diversion-1"));
    assert!(domain_export.payload.contains("risk-1"));
    assert_eq!(
        update::<ApiResult<FormsDomainExportPage>>(
            &pic,
            forms,
            member,
            "forms_create_domain_export_manifest",
            encode_args((domain_input.clone(), "domain-export-key-1".to_owned())).unwrap(),
        )
        .expect("domain export replay"),
        domain_export
    );
    let mut changed_domain_input = domain_input.clone();
    changed_domain_input.limit = Some(1);
    assert!(matches!(
        update::<ApiResult<FormsDomainExportPage>>(
            &pic,
            forms,
            member,
            "forms_create_domain_export_manifest",
            encode_args((changed_domain_input, "domain-export-key-1".to_owned())).unwrap(),
        ),
        Err(FormsError::IdempotencyConflict)
    ));
    assert!(matches!(
        update::<ApiResult<FormsDomainExportPage>>(
            &pic,
            forms,
            member,
            "forms_create_domain_export_manifest",
            encode_args((domain_input.clone(), "domain-export-key-other".to_owned())).unwrap(),
        ),
        Err(FormsError::AlreadyExists)
    ));

    let page_input = FormsDomainExportInput {
        manifest_key: "domain-export-page".to_owned(),
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        after_valuation_key: None,
        after_assessment_key: None,
        after_observation_key: None,
        after_risk_key: None,
        limit: Some(1),
    };
    let page = update::<ApiResult<FormsDomainExportPage>>(
        &pic,
        forms,
        member,
        "forms_create_domain_export_manifest",
        encode_args((page_input.clone(), "domain-export-page-key".to_owned())).unwrap(),
    )
    .expect("per-family domain export page");
    assert_eq!(page.manifest.record_count, 4);
    assert_eq!(page.manifest.valuations.count, 1);
    assert_eq!(
        page.manifest.valuations.next_after_key.as_deref(),
        Some("valuation-1")
    );
    assert_eq!(page.manifest.capacity_assessments.count, 1);
    assert_eq!(page.manifest.capacity_assessments.next_after_key, None);
    assert_eq!(page.manifest.diversion_observations.count, 1);
    assert_eq!(page.manifest.capture_risks.count, 1);

    let second_page_input = FormsDomainExportInput {
        manifest_key: "domain-export-page-2".to_owned(),
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        after_valuation_key: Some("valuation-1".to_owned()),
        after_assessment_key: Some("capacity-1".to_owned()),
        after_observation_key: Some("diversion-1".to_owned()),
        after_risk_key: Some("risk-1".to_owned()),
        limit: Some(1),
    };
    let second_page = update::<ApiResult<FormsDomainExportPage>>(
        &pic,
        forms,
        member,
        "forms_create_domain_export_manifest",
        encode_args((
            second_page_input.clone(),
            "domain-export-page-key-2".to_owned(),
        ))
        .unwrap(),
    )
    .expect("independent domain export cursors");
    assert_eq!(second_page.manifest.record_count, 1);
    assert_eq!(second_page.manifest.valuations.count, 1);
    assert_eq!(
        second_page.manifest.valuations.first_key.as_deref(),
        Some("valuation-2")
    );
    assert_eq!(
        second_page.manifest.valuations.next_after_key.as_deref(),
        Some("valuation-2")
    );
    assert_eq!(second_page.manifest.capacity_assessments.count, 0);
    assert_eq!(second_page.manifest.diversion_observations.count, 0);
    assert_eq!(second_page.manifest.capture_risks.count, 0);

    let domain_manifests = update::<ApiResult<Vec<FormsDomainExportManifest>>>(
        &pic,
        forms,
        member,
        "forms_list_domain_export_manifests",
        encode_args((
            organization.id.clone(),
            location.id.clone(),
            None::<String>,
            Some(10u16),
        ))
        .unwrap(),
    )
    .expect("member lists domain export manifests");
    assert_eq!(
        domain_manifests,
        vec![
            domain_export.manifest.clone(),
            page.manifest.clone(),
            second_page.manifest.clone()
        ]
    );
    assert!(matches!(
        update::<ApiResult<FormsDomainExportPage>>(
            &pic,
            forms,
            outsider,
            "forms_create_domain_export_manifest",
            encode_args((domain_input.clone(), "domain-export-key-out".to_owned())).unwrap(),
        ),
        Err(FormsError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<Vec<FormsDomainExportManifest>>>(
            &pic,
            forms,
            outsider,
            "forms_list_domain_export_manifests",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        ),
        Err(FormsError::NotFound)
    ));

    pic.upgrade_canister(
        forms,
        wasm_from("KOKONUT_FORMS_WASM", "kokonut_forms_canister.wasm"),
        encode_args(()).unwrap(),
        Some(successor),
    )
    .expect("forms upgrade after export");
    assert_eq!(
        update::<ApiResult<FormsExportPage>>(
            &pic,
            forms,
            member,
            "forms_create_export_manifest",
            encode_args((export_input.clone(), "export-key-1".to_owned())).unwrap(),
        )
        .expect("export replay after upgrade"),
        export
    );
    assert_eq!(
        update::<ApiResult<FormsDomainExportPage>>(
            &pic,
            forms,
            member,
            "forms_create_domain_export_manifest",
            encode_args((domain_input.clone(), "domain-export-key-1".to_owned())).unwrap(),
        )
        .expect("domain export replay after upgrade"),
        domain_export
    );
    assert_eq!(
        update::<ApiResult<FormsDomainExportPage>>(
            &pic,
            forms,
            member,
            "forms_create_domain_export_manifest",
            encode_args((page_input.clone(), "domain-export-page-key".to_owned())).unwrap(),
        )
        .expect("domain export page replay after upgrade"),
        page
    );
    assert_eq!(
        update::<ApiResult<FormsDomainExportPage>>(
            &pic,
            forms,
            member,
            "forms_create_domain_export_manifest",
            encode_args((
                second_page_input.clone(),
                "domain-export-page-key-2".to_owned()
            ))
            .unwrap(),
        )
        .expect("second domain export page replay after upgrade"),
        second_page
    );
    assert_eq!(
        update::<ApiResult<Vec<FormsDomainExportManifest>>>(
            &pic,
            forms,
            member,
            "forms_list_domain_export_manifests",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        )
        .expect("domain export manifests after upgrade"),
        vec![
            domain_export.manifest.clone(),
            page.manifest.clone(),
            second_page.manifest.clone()
        ]
    );
    let export_audit = forms_audit(&pic, forms, successor);
    assert!(export_audit
        .entries
        .iter()
        .any(|entry| entry.action == "forms_domain_export_manifest_created"));

    // Revocation is point-in-time: an old idempotency key must not become a
    // read capability after the member loses ReadRegistry/ReviewEvidence.
    let revoked: CoreMembership = update::<Result<CoreMembership, CoreError>>(
        &pic,
        core,
        owner,
        "revoke_membership",
        encode_args((
            organization.id.clone(),
            member,
            "forms-member-revoke-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner revokes member");
    assert_eq!(revoked.principal_id, member);
    assert!(matches!(
        forms_transition(
            &pic,
            forms,
            member,
            "forms_verify_valuation",
            &organization.id,
            &location.id,
            "valuation-2",
            "independent review",
            "verify-2",
        ),
        Err(FormsError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<FormsExportPage>>(
            &pic,
            forms,
            member,
            "forms_create_export_manifest",
            encode_args((export_input.clone(), "export-key-1".to_owned())).unwrap(),
        ),
        Err(FormsError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<FormsDomainExportPage>>(
            &pic,
            forms,
            member,
            "forms_create_domain_export_manifest",
            encode_args((domain_input.clone(), "domain-export-key-1".to_owned())).unwrap(),
        ),
        Err(FormsError::NotFound)
    ));

    // Re-granting the same role restores the normal idempotent replay path;
    // the receipts were never a second membership authority.
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "forms-member-readd-1",
    );
    assert_eq!(
        forms_transition(
            &pic,
            forms,
            member,
            "forms_verify_valuation",
            &organization.id,
            &location.id,
            "valuation-2",
            "independent review",
            "verify-2",
        )
        .expect("re-authorized reviewer replays the original decision"),
        verified
    );
    assert_eq!(
        update::<ApiResult<FormsExportPage>>(
            &pic,
            forms,
            member,
            "forms_create_export_manifest",
            encode_args((export_input, "export-key-1".to_owned())).unwrap(),
        )
        .expect("re-authorized reader replays the original export"),
        export
    );
    assert_eq!(
        update::<ApiResult<FormsDomainExportPage>>(
            &pic,
            forms,
            member,
            "forms_create_domain_export_manifest",
            encode_args((domain_input, "domain-export-key-1".to_owned())).unwrap(),
        )
        .expect("re-authorized reader replays the original domain export"),
        domain_export
    );
}
