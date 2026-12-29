//! PocketIC coverage for the bounded Forms capital summary reporting slice:
//! canonical digests, Verified/Published valuation filtering, all four Forms
//! families, Private-only visibility, replay/metadata gates, single/dual trust
//! configuration, registered-agent denial, audit and upgrade persistence.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_analytics::{
    ExportFormat, ExportManifest, Projection, ProjectionKind, ProjectionStatus,
    ProjectionVisibility, PublicProjection, ReportSnapshot,
};
use kokonut_analytics_canister::{
    AnalyticsAuditPage, AnalyticsCanisterError, ExportManifestInput, FormsCapitalSummaryInput,
    ProjectionInput, SnapshotInput,
};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{CoreError, Membership, MembershipRole, Organization, Profile};
use kokonut_forms_canister::{
    CapitalCapacityAssessment, CapitalCapacityAssessmentInput, CapitalCapacityRecord,
    CapitalCaptureRisk, CapitalCaptureRiskInput, CapitalCaptureRiskRecord,
    CapitalDiversionObservation, CapitalDiversionObservationInput, CapitalDiversionRecord,
    CapitalForm, CapitalValuationInput, CapitalValuationRecord, CapitalValuationTransitionInput,
    FormsError, UsdCents, ValuationMethod,
};
use kokonut_identity::observation::sha256_hex;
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
            "cannot read the wasm at {}: {error}\nBuild it first with:\n  cargo build --release --target wasm32-unknown-unknown -p kokonut_core -p kokonut_forms_canister -p kokonut_analytics_canister",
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

fn update_ignore(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    method: &str,
    payload: Vec<u8>,
) {
    pic.update_call(canister, caller, method, payload)
        .unwrap_or_else(|reject| panic!("{method} was rejected: {reject:?}"));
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

#[derive(candid::CandidType)]
enum AgentCapability {
    GovernanceSnapshotRead,
}

#[derive(candid::CandidType)]
struct SchemaRef {
    name: String,
    version: u32,
    digest: String,
}

#[derive(candid::CandidType)]
struct AgentResourceLimits {
    max_instructions: u64,
    max_cycles: u64,
    max_output_bytes: u32,
    max_tool_calls: u32,
}

#[derive(candid::CandidType)]
struct AgentManifest {
    version: u32,
    capabilities: Vec<AgentCapability>,
    input_schema: SchemaRef,
    output_schema: SchemaRef,
    max_resource_limits: AgentResourceLimits,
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

#[allow(clippy::too_many_arguments)]
fn valuation_input(
    organization_id: &str,
    valuation_key: &str,
    form: CapitalForm,
    location_id: &str,
    period_start_ns: u64,
    period_end_ns: u64,
    quantity_scaled: i64,
    unit: &str,
    total_value_cents: i64,
    valuation_method: ValuationMethod,
) -> CapitalValuationInput {
    CapitalValuationInput {
        organization_id: organization_id.to_owned(),
        valuation_key: valuation_key.to_owned(),
        form,
        location_id: location_id.to_owned(),
        period_start_ns,
        period_end_ns,
        quantity_scaled,
        unit: unit.to_owned(),
        total_value: UsdCents(total_value_cents),
        valuation_method,
        source_record: Some("private-source".to_owned()),
        source_version: Some(1),
        evidence_refs: vec!["private-evidence".to_owned()],
    }
}

fn create_valuation(
    pic: &PocketIc,
    forms: Principal,
    caller: Principal,
    input: CapitalValuationInput,
    key: &str,
) -> CapitalValuationRecord {
    update::<Result<CapitalValuationRecord, FormsError>>(
        pic,
        forms,
        caller,
        "forms_create_valuation",
        encode_args((input, key.to_owned())).unwrap(),
    )
    .expect("create valuation")
}

#[allow(clippy::too_many_arguments)]
fn transition_valuation(
    pic: &PocketIc,
    forms: Principal,
    caller: Principal,
    method: &str,
    organization_id: &str,
    location_id: &str,
    valuation_key: &str,
    reason: &str,
    key: &str,
) {
    update::<Result<CapitalValuationRecord, FormsError>>(
        pic,
        forms,
        caller,
        method,
        encode_args((
            CapitalValuationTransitionInput {
                organization_id: organization_id.to_owned(),
                location_id: location_id.to_owned(),
                valuation_key: valuation_key.to_owned(),
                reason: reason.to_owned(),
            },
            key.to_owned(),
        ))
        .unwrap(),
    )
    .expect("valuation transition");
}

fn expected_digests(
    organization_id: &str,
    location_id: &str,
    valuations: &[&str],
    capacity_assessments: &[&str],
    diversion_observations: &[&str],
    capture_risks: &[&str],
) -> (String, String) {
    let valuations = valuations.join(",");
    let capacity_assessments = capacity_assessments.join(",");
    let diversion_observations = diversion_observations.join(",");
    let capture_risks = capture_risks.join(",");
    let payload = format!(
        "{{\"schema\":\"forms_capital_summary.v1\",\"organization_id\":\"{organization_id}\",\"location_id\":\"{location_id}\",\"source_entry_limit\":512,\"valuations\":[{valuations}],\"capacity_assessments\":[{capacity_assessments}],\"diversion_observations\":[{diversion_observations}],\"capture_risks\":[{capture_risks}]}}"
    );
    let source = format!(
        "{{\"schema\":\"forms_capital_summary_source.v1\",\"organization_id\":\"{organization_id}\",\"location_id\":\"{location_id}\",\"source_method\":\"forms_analytics_capital_summary\",\"source_entry_limit\":512,\"valuations\":[{valuations}],\"capacity_assessments\":[{capacity_assessments}],\"diversion_observations\":[{diversion_observations}],\"capture_risks\":[{capture_risks}]}}"
    );
    (
        sha256_hex(payload.as_bytes()),
        sha256_hex(source.as_bytes()),
    )
}

#[test]
fn forms_capital_summary_reporting_enforces_scope_visibility_metadata_replay_and_upgrade() {
    let pic = new_pocket_ic();
    let core = install(&pic, wasm_from("KOKONUT_CORE_WASM", "kokonut_core.wasm"));
    let forms = install(
        &pic,
        wasm_from("KOKONUT_FORMS_WASM", "kokonut_forms_canister.wasm"),
    );
    let analytics = install(
        &pic,
        wasm_from("KOKONUT_ANALYTICS_WASM", "kokonut_analytics_canister.wasm"),
    );
    let owner = user(b"forms-summary-owner");
    let member = user(b"forms-summary-member");
    let outsider = user(b"forms-summary-outsider");
    let agent = user(b"forms-summary-agent");
    set_controller(&pic, core, owner);
    set_controller(&pic, forms, owner);
    set_controller(&pic, analytics, owner);
    update::<Result<Principal, CoreError>>(
        &pic,
        core,
        owner,
        "configure_forms_canister",
        encode_args((forms,)).unwrap(),
    )
    .expect("core trusts forms");
    update::<Result<Principal, CoreError>>(
        &pic,
        core,
        owner,
        "configure_integration_canister",
        encode_args((IntegrationDomain::Analytics, analytics)).unwrap(),
    )
    .expect("core trusts analytics");
    assert!(matches!(
        update::<Result<Principal, FormsError>>(
            &pic,
            forms,
            member,
            "forms_configure_analytics_canister",
            encode_args((analytics,)).unwrap(),
        ),
        Err(FormsError::NotFound)
    ));
    update::<ApiResult<Principal>>(
        &pic,
        forms,
        owner,
        "forms_configure_analytics_canister",
        encode_args((analytics,)).unwrap(),
    )
    .expect("forms trusts analytics");
    update::<ApiResult<Principal>>(
        &pic,
        forms,
        owner,
        "forms_configure_core_canister",
        encode_args((core,)).unwrap(),
    )
    .expect("forms trusts core");
    assert_eq!(
        query::<ApiResult<Principal>>(
            &pic,
            forms,
            owner,
            "forms_analytics_canister",
            encode_args(()).unwrap(),
        )
        .expect("controller reads forms analytics principal"),
        analytics
    );
    assert!(matches!(
        query::<Result<Principal, FormsError>>(
            &pic,
            forms,
            member,
            "forms_analytics_canister",
            encode_args(()).unwrap(),
        ),
        Err(FormsError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<Principal>>(
            &pic,
            analytics,
            member,
            "analytics_configure_forms_canister",
            encode_args((forms,)).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    assert_eq!(
        update::<ApiResult<Principal>>(
            &pic,
            analytics,
            owner,
            "analytics_configure_forms_canister",
            encode_args((forms,)).unwrap(),
        )
        .expect("analytics trusts forms"),
        forms
    );
    update::<ApiResult<Principal>>(
        &pic,
        analytics,
        owner,
        "analytics_configure_core_canister",
        encode_args((core,)).unwrap(),
    )
    .expect("analytics trusts core");
    assert_eq!(
        query::<ApiResult<Principal>>(
            &pic,
            analytics,
            owner,
            "analytics_forms_canister",
            encode_args(()).unwrap(),
        )
        .expect("controller reads analytics forms principal"),
        forms
    );
    create_profile(&pic, core, owner);
    create_profile(&pic, core, member);
    create_profile(&pic, core, outsider);
    let organization = create_organization(&pic, core, owner, "Kokonut Adelphi", "forms-org-1");
    let other_organization =
        create_organization(&pic, core, outsider, "Foreign Farm", "forms-org-2");
    let location = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "adelphi-north",
        "forms-location-1",
    );
    let south = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "adelphi-south",
        "forms-location-2",
    );
    let other_location = create_location(
        &pic,
        core,
        outsider,
        &other_organization.id,
        "foreign-north",
        "forms-location-3",
    );
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "forms-member-1",
    );

    let _valuation_one = create_valuation(
        &pic,
        forms,
        owner,
        valuation_input(
            &organization.id,
            "valuation-1",
            CapitalForm::Natural,
            &location.id,
            1,
            2,
            1500,
            "kg",
            12500,
            ValuationMethod::MarketPrice,
        ),
        "forms-val-1-create",
    );
    transition_valuation(
        &pic,
        forms,
        member,
        "forms_verify_valuation",
        &organization.id,
        &location.id,
        "valuation-1",
        "independent review",
        "forms-val-1-verify",
    );
    let _valuation_two = create_valuation(
        &pic,
        forms,
        owner,
        valuation_input(
            &organization.id,
            "valuation-2",
            CapitalForm::Social,
            &location.id,
            3,
            4,
            900,
            "hours",
            5000,
            ValuationMethod::WillingnessToPay,
        ),
        "forms-val-2-create",
    );
    transition_valuation(
        &pic,
        forms,
        member,
        "forms_verify_valuation",
        &organization.id,
        &location.id,
        "valuation-2",
        "independent review",
        "forms-val-2-verify",
    );
    transition_valuation(
        &pic,
        forms,
        member,
        "forms_publish_valuation",
        &organization.id,
        &location.id,
        "valuation-2",
        "publish private report",
        "forms-val-2-publish",
    );
    let _valuation_draft = create_valuation(
        &pic,
        forms,
        owner,
        valuation_input(
            &organization.id,
            "valuation-draft",
            CapitalForm::Natural,
            &location.id,
            5,
            6,
            100,
            "kg",
            100,
            ValuationMethod::MarketPrice,
        ),
        "forms-val-draft-create",
    );
    let _valuation_rejected = create_valuation(
        &pic,
        forms,
        owner,
        valuation_input(
            &organization.id,
            "valuation-rejected",
            CapitalForm::Social,
            &location.id,
            7,
            8,
            200,
            "hours",
            200,
            ValuationMethod::MarketPrice,
        ),
        "forms-val-rejected-create",
    );
    transition_valuation(
        &pic,
        forms,
        member,
        "forms_reject_valuation",
        &organization.id,
        &location.id,
        "valuation-rejected",
        "reject draft",
        "forms-val-rejected-reject",
    );
    let _valuation_south = create_valuation(
        &pic,
        forms,
        owner,
        valuation_input(
            &organization.id,
            "valuation-south",
            CapitalForm::Natural,
            &south.id,
            1,
            2,
            300,
            "kg",
            300,
            ValuationMethod::MarketPrice,
        ),
        "forms-val-south-create",
    );
    transition_valuation(
        &pic,
        forms,
        member,
        "forms_verify_valuation",
        &organization.id,
        &south.id,
        "valuation-south",
        "independent review",
        "forms-val-south-verify",
    );
    let assessment_one = update::<Result<CapitalCapacityRecord, FormsError>>(
        &pic,
        forms,
        owner,
        "forms_create_capacity_assessment",
        encode_args((
            CapitalCapacityAssessmentInput {
                organization_id: organization.id.clone(),
                assessment: CapitalCapacityAssessment {
                    assessment_key: "assessment-1".to_owned(),
                    form: CapitalForm::Natural,
                    location_id: location.id.clone(),
                    period_start_ns: 1,
                    period_end_ns: 2,
                    stock_scaled: 100,
                    output_capacity_scaled: 50,
                    mobilization_pct_scaled: Some(25),
                    evidence_refs: vec!["private-evidence".to_owned()],
                    source_record: Some("private-source".to_owned()),
                    source_version: Some(1),
                },
            },
            "forms-assessment-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("assessment one");
    assert_eq!(assessment_one.assessment.assessment_key, "assessment-1");
    update::<Result<CapitalCapacityRecord, FormsError>>(
        &pic,
        forms,
        owner,
        "forms_create_capacity_assessment",
        encode_args((
            CapitalCapacityAssessmentInput {
                organization_id: organization.id.clone(),
                assessment: CapitalCapacityAssessment {
                    assessment_key: "assessment-2".to_owned(),
                    form: CapitalForm::Human,
                    location_id: location.id.clone(),
                    period_start_ns: 3,
                    period_end_ns: 4,
                    stock_scaled: 500,
                    output_capacity_scaled: 150,
                    mobilization_pct_scaled: None,
                    evidence_refs: vec![],
                    source_record: None,
                    source_version: None,
                },
            },
            "forms-assessment-2".to_owned(),
        ))
        .unwrap(),
    )
    .expect("assessment two");
    update::<Result<CapitalDiversionRecord, FormsError>>(
        &pic,
        forms,
        owner,
        "forms_create_diversion_observation",
        encode_args((
            CapitalDiversionObservationInput {
                organization_id: organization.id.clone(),
                observation: CapitalDiversionObservation {
                    observation_key: format!("observation-{}", 1),
                    form: CapitalForm::Financial,
                    location_id: location.id.clone(),
                    period_start_ns: 1,
                    period_end_ns: 2,
                    consumption: UsdCents(1000),
                    reinvestment: UsdCents(250),
                    diversion_index_scaled: Some(25),
                    evidence_refs: vec!["private-evidence".to_owned()],
                    source_record: Some("private-source".to_owned()),
                    source_version: Some(1),
                },
            },
            "forms-diversion-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("diversion one");
    update::<Result<CapitalCaptureRiskRecord, FormsError>>(
        &pic,
        forms,
        owner,
        "forms_create_capture_risk",
        encode_args((
            CapitalCaptureRiskInput {
                organization_id: organization.id.clone(),
                risk: CapitalCaptureRisk {
                    risk_key: "risk-1".to_owned(),
                    form: CapitalForm::Manufactured,
                    location_id: location.id.clone(),
                    level: "high".to_owned(),
                    description: "private risk description".to_owned(),
                    evidence_refs: vec!["private-evidence".to_owned()],
                    source_record: Some("private-source".to_owned()),
                    source_version: Some(1),
                },
            },
            "forms-risk-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("risk one");

    let manifest = AgentManifest {
        version: 1,
        capabilities: vec![AgentCapability::GovernanceSnapshotRead],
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
    };
    update_ignore(
        &pic,
        core,
        owner,
        "register_agent",
        encode_args((agent, manifest, "forms-agent-register".to_owned())).unwrap(),
    );
    assert!(matches!(
        update::<Result<Vec<String>, FormsError>>(
            &pic,
            forms,
            owner,
            "forms_analytics_capital_summary",
            encode_args((organization.id.clone(), location.id.clone(), owner,)).unwrap(),
        ),
        Err(FormsError::NotFound)
    ));
    assert!(matches!(
        update::<Result<Vec<String>, FormsError>>(
            &pic,
            forms,
            analytics,
            "forms_analytics_capital_summary",
            encode_args((organization.id.clone(), location.id.clone(), outsider,)).unwrap(),
        ),
        Err(FormsError::NotFound)
    ));
    assert!(matches!(
        update::<Result<Vec<String>, FormsError>>(
            &pic,
            forms,
            analytics,
            "forms_analytics_capital_summary",
            encode_args((organization.id.clone(), location.id.clone(), agent)).unwrap(),
        ),
        Err(FormsError::NotFound)
    ));

    let input = FormsCapitalSummaryInput {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        visibility: Some(ProjectionVisibility::Private),
        public_summary: None,
        public_consent: Some(false),
    };
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_forms_capital_summary",
            encode_args((
                FormsCapitalSummaryInput {
                    visibility: Some(ProjectionVisibility::Public),
                    public_summary: Some("missing consent".to_owned()),
                    public_consent: Some(false),
                    ..input.clone()
                },
                "forms-summary-visibility-bad-public".to_owned()
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_create_forms_capital_summary",
            encode_args((input.clone(), "forms-summary-member".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            outsider,
            "analytics_create_forms_capital_summary",
            encode_args((input.clone(), "forms-summary-outsider".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));
    let scope_json = format!(
        "{{\"schema\":\"forms_capital_summary_scope.v1\",\"organization_id\":\"{}\",\"location_id\":\"{}\"}}",
        organization.id, location.id
    );
    let expected_key = format!("forms-capital-v1:{}", sha256_hex(scope_json.as_bytes()));
    assert_eq!(expected_key.len(), 81);
    let projection = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        owner,
        "analytics_create_forms_capital_summary",
        encode_args((input.clone(), "forms-summary-create-1".to_owned())).unwrap(),
    )
    .expect("owner creates forms summary");
    assert_eq!(projection.projection_key, expected_key);
    assert_eq!(projection.kind, ProjectionKind::FormsCapitalSummary);
    assert_eq!(projection.visibility, ProjectionVisibility::Private);
    assert_eq!(projection.status, ProjectionStatus::Draft);
    assert_eq!(projection.public_summary, None);
    assert!(!projection.public_consent);
    let valuation_one = "{\"valuation_key\":\"valuation-1\",\"form\":\"natural\",\"period_start_ns\":1,\"period_end_ns\":2,\"quantity_scaled\":\"1500\",\"unit\":\"kg\",\"total_value_cents\":\"12500\",\"valuation_method\":\"market_price\",\"status\":\"verified\"}";
    let valuation_two = "{\"valuation_key\":\"valuation-2\",\"form\":\"social\",\"period_start_ns\":3,\"period_end_ns\":4,\"quantity_scaled\":\"900\",\"unit\":\"hours\",\"total_value_cents\":\"5000\",\"valuation_method\":\"willingness_to_pay\",\"status\":\"published\"}";
    let assessment_one = "{\"assessment_key\":\"assessment-1\",\"form\":\"natural\",\"period_start_ns\":1,\"period_end_ns\":2,\"stock_scaled\":\"100\",\"output_capacity_scaled\":\"50\",\"mobilization_pct_scaled\":\"25\"}";
    let assessment_two = "{\"assessment_key\":\"assessment-2\",\"form\":\"human\",\"period_start_ns\":3,\"period_end_ns\":4,\"stock_scaled\":\"500\",\"output_capacity_scaled\":\"150\",\"mobilization_pct_scaled\":null}";
    let observation_one = "{\"observation_key\":\"observation-1\",\"form\":\"financial\",\"period_start_ns\":1,\"period_end_ns\":2,\"consumption_cents\":\"1000\",\"reinvestment_cents\":\"250\",\"diversion_index_scaled\":\"25\"}";
    let risk_one = "{\"risk_key\":\"risk-1\",\"form\":\"manufactured\",\"level\":\"high\"}";
    let (payload_digest, source_digest) = expected_digests(
        &organization.id,
        &location.id,
        &[valuation_one, valuation_two],
        &[assessment_one, assessment_two],
        &[observation_one],
        &[risk_one],
    );
    assert_eq!(projection.payload_digest, payload_digest);
    assert_eq!(projection.source_digest, source_digest);
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_forms_capital_summary",
            encode_args((input.clone(), "forms-summary-create-1".to_owned())).unwrap(),
        )
        .expect("exact replay"),
        projection
    );
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_forms_capital_summary",
            encode_args((
                FormsCapitalSummaryInput {
                    organization_id: organization.id.clone(),
                    location_id: south.id.clone(),
                    visibility: Some(ProjectionVisibility::Private),
                    public_summary: None,
                    public_consent: Some(false),
                },
                "forms-summary-create-1".to_owned()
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
            "analytics_create_forms_capital_summary",
            encode_args((input.clone(), "forms-summary-duplicate".to_owned())).unwrap(),
        ),
        Err(AnalyticsCanisterError::AlreadyExists)
    ));
    assert!(matches!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            owner,
            "analytics_create_projection",
            encode_args((
                ProjectionInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    projection_key: "generic-forms-summary-forbidden".to_owned(),
                    kind: ProjectionKind::FormsCapitalSummary,
                    visibility: ProjectionVisibility::Private,
                    source_digest: projection.source_digest.clone(),
                    payload_digest: projection.payload_digest.clone(),
                    public_summary: None,
                    public_consent: false,
                },
                "forms-summary-generic-create".to_owned()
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
            kokonut_analytics_canister::ProjectionTransitionInput {
                organization_id: organization.id.clone(),
                projection_key: projection.projection_key.clone(),
                reason: "independent review".to_owned(),
            },
            "forms-summary-verify-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member verifies");
    assert_eq!(verified.status, ProjectionStatus::Verified);
    let published = update::<ApiResult<Projection>>(
        &pic,
        analytics,
        member,
        "analytics_publish_projection",
        encode_args((
            kokonut_analytics_canister::ProjectionTransitionInput {
                organization_id: organization.id.clone(),
                projection_key: projection.projection_key.clone(),
                reason: "publish private summary".to_owned(),
            },
            "forms-summary-publish-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member publishes private summary");
    assert!(query::<Option<PublicProjection>>(
        &pic,
        analytics,
        outsider,
        "analytics_public_projection",
        encode_args((organization.id.clone(), projection.projection_key.clone())).unwrap(),
    )
    .is_none());
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_get_projection",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                projection.projection_key.clone(),
            ))
            .unwrap(),
        )
        .expect("member reads private summary"),
        published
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
                projection.projection_key.clone(),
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
            "analytics_get_projection",
            encode_args((
                other_organization.id.clone(),
                other_location.id.clone(),
                projection.projection_key.clone(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::NotFound)
    ));

    let snapshot = update::<ApiResult<ReportSnapshot>>(
        &pic,
        analytics,
        owner,
        "analytics_create_snapshot",
        encode_args((
            SnapshotInput {
                organization_id: organization.id.clone(),
                snapshot_key: "forms-summary-snapshot-1".to_owned(),
                projection_key: projection.projection_key.clone(),
                report_digest: projection.payload_digest.clone(),
            },
            "forms-summary-snapshot-key".to_owned(),
        ))
        .unwrap(),
    )
    .expect("snapshot matches payload digest");
    assert_eq!(snapshot.report_digest, projection.payload_digest);
    assert!(matches!(
        update::<ApiResult<ReportSnapshot>>(
            &pic,
            analytics,
            owner,
            "analytics_create_snapshot",
            encode_args((
                SnapshotInput {
                    organization_id: organization.id.clone(),
                    snapshot_key: "forms-summary-snapshot-bad".to_owned(),
                    projection_key: projection.projection_key.clone(),
                    report_digest: projection.source_digest.clone(),
                },
                "forms-summary-snapshot-bad-key".to_owned(),
            ))
            .unwrap(),
        ),
        Err(AnalyticsCanisterError::InvalidInput(_))
    ));
    let manifest = update::<ApiResult<ExportManifest>>(
        &pic,
        analytics,
        owner,
        "analytics_create_export_manifest",
        encode_args((
            ExportManifestInput {
                organization_id: organization.id.clone(),
                manifest_key: "forms-summary-export-1".to_owned(),
                projection_key: projection.projection_key.clone(),
                format: ExportFormat::Json,
                content_digest: projection.payload_digest.clone(),
                record_count: 1,
            },
            "forms-summary-export-key".to_owned(),
        ))
        .unwrap(),
    )
    .expect("metadata-only Json export manifest");
    assert_eq!(manifest.content_digest, projection.payload_digest);
    assert_eq!(manifest.record_count, 1);
    for (manifest_key, format, record_count) in [
        ("forms-summary-export-csv", ExportFormat::Csv, 1),
        ("forms-summary-export-two", ExportFormat::Json, 2),
    ] {
        assert!(matches!(
            update::<ApiResult<ExportManifest>>(
                &pic,
                analytics,
                owner,
                "analytics_create_export_manifest",
                encode_args((
                    ExportManifestInput {
                        organization_id: organization.id.clone(),
                        manifest_key: manifest_key.to_owned(),
                        projection_key: projection.projection_key.clone(),
                        format,
                        content_digest: projection.payload_digest.clone(),
                        record_count,
                    },
                    format!("{manifest_key}-key"),
                ))
                .unwrap(),
            ),
            Err(AnalyticsCanisterError::InvalidInput(_))
        ));
    }
    assert_eq!(
        update::<ApiResult<Vec<ExportManifest>>>(
            &pic,
            analytics,
            member,
            "analytics_list_export_manifests",
            encode_args((
                organization.id.clone(),
                projection.projection_key.clone(),
                None::<String>,
                Some(10u16),
            ))
            .unwrap(),
        )
        .expect("member lists exports"),
        vec![manifest]
    );

    let audit = query::<ApiResult<AnalyticsAuditPage>>(
        &pic,
        analytics,
        owner,
        "analytics_list_audit",
        encode_args((None::<u64>, None::<u16>)).unwrap(),
    )
    .expect("controller reads audit");
    for action in [
        "analytics_forms_canister_configured",
        "analytics_forms_capital_summary_created",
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
    let forms_audit = query::<Result<kokonut_forms_canister::FormsAuditPage, FormsError>>(
        &pic,
        forms,
        owner,
        "forms_list_audit",
        encode_args((None::<u64>, None::<u16>)).unwrap(),
    )
    .expect("controller reads forms audit");
    assert!(forms_audit
        .entries
        .iter()
        .any(|entry| entry.action == "forms_analytics_canister_configured"));

    pic.upgrade_canister(
        forms,
        wasm_from("KOKONUT_FORMS_WASM", "kokonut_forms_canister.wasm"),
        encode_args(()).unwrap(),
        Some(owner),
    )
    .expect("forms upgrades");
    pic.upgrade_canister(
        analytics,
        wasm_from("KOKONUT_ANALYTICS_WASM", "kokonut_analytics_canister.wasm"),
        encode_args(()).unwrap(),
        Some(owner),
    )
    .expect("analytics upgrades");
    assert_eq!(
        update::<ApiResult<Projection>>(
            &pic,
            analytics,
            member,
            "analytics_get_projection",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                projection.projection_key.clone(),
            ))
            .unwrap(),
        )
        .expect("forms summary projection survives upgrade"),
        published
    );
    assert_eq!(
        query::<ApiResult<Principal>>(
            &pic,
            analytics,
            owner,
            "analytics_forms_canister",
            encode_args(()).unwrap(),
        )
        .expect("forms trust survives analytics upgrade"),
        forms
    );
}
