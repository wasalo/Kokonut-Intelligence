//! PocketIC coverage for the strategy/Delphi canister and core delegation.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_governance::{
    AdvisoryStatus, DelphiFacilitatorType, DelphiStudyStatus, DelphiVariation,
    StrategyObjectiveStatus,
};
use kokonut_identity::MembershipRole;
use kokonut_strategy_canister::{
    MinorityKeyInput, MinorityReportInput, MinorityReportRecord, MinorityReviewInput,
    ObjectiveInput, ObjectiveKeyInput, ObjectiveRecord, ObjectiveReviewInput, RecommendationInput,
    RecommendationKeyInput, RecommendationRecord, RecommendationReviewInput, StrategyAuditPage,
    StrategyError, StudyInput, StudyRecord, StudyTransitionInput,
};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;

type ApiResult<T> = Result<T, StrategyError>;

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
            "cannot read the wasm at {}: {error}\nBuild it first with:\n  cargo build --release --target wasm32-unknown-unknown -p kokonut_core -p kokonut_strategy_canister",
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

#[allow(dead_code)]
#[derive(candid::CandidType)]
enum IntegrationDomain {
    Strategy,
    Analytics,
    Field,
    Import,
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

fn study_input(organization_id: &str, location_id: &str, key: &str) -> StudyInput {
    StudyInput {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        study_key: key.to_owned(),
        title: "Soil health priorities".to_owned(),
        description: Some("Advisory only.".to_owned()),
        variation: DelphiVariation::RealTime,
        facilitator_type: DelphiFacilitatorType::Hybrid,
    }
}

fn recommendation_input(organization_id: &str, study_key: &str, key: &str) -> RecommendationInput {
    RecommendationInput {
        organization_id: organization_id.to_owned(),
        study_key: study_key.to_owned(),
        recommendation_key: key.to_owned(),
        title: "Increase cover crops".to_owned(),
        summary: "Advisory recommendation summary.".to_owned(),
        evidence_refs: vec!["evidence-1".to_owned()],
    }
}

fn minority_input(organization_id: &str, study_key: &str, key: &str) -> MinorityReportInput {
    MinorityReportInput {
        organization_id: organization_id.to_owned(),
        study_key: study_key.to_owned(),
        report_key: key.to_owned(),
        title: "Minority position".to_owned(),
        position_summary: "A different position.".to_owned(),
        rationale: "Documented rationale.".to_owned(),
        evidence_refs: vec!["evidence-minority".to_owned()],
        implications: Some("Implications.".to_owned()),
    }
}

fn objective_input(organization_id: &str, location_id: &str, key: &str) -> ObjectiveInput {
    ObjectiveInput {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        objective_key: key.to_owned(),
        title: "Improve soil organic matter".to_owned(),
        description: Some("Advisory objective.".to_owned()),
        owner_role_key: Some("steward".to_owned()),
        evidence_refs: vec!["evidence-objective".to_owned()],
    }
}

#[test]
fn strategy_records_enforce_delegation_independence_and_survive_upgrade() {
    let pic = new_pocket_ic();
    let core = install(&pic, wasm_from("KOKONUT_CORE_WASM", "kokonut_core.wasm"));
    let strategy = install(
        &pic,
        wasm_from("KOKONUT_STRATEGY_WASM", "kokonut_strategy_canister.wasm"),
    );
    let owner = user(b"strategy-owner");
    let member = user(b"strategy-member");
    let outsider = user(b"strategy-outsider");
    set_controller(&pic, core, owner);
    set_controller(&pic, strategy, owner);

    update::<Result<Principal, CoreError>>(
        &pic,
        core,
        owner,
        "configure_integration_canister",
        encode_args((IntegrationDomain::Strategy, strategy)).unwrap(),
    )
    .expect("core trusts strategy");
    update::<ApiResult<Principal>>(
        &pic,
        strategy,
        owner,
        "strategy_configure_core_canister",
        encode_args((core,)).unwrap(),
    )
    .expect("strategy trusts core");
    create_profile(&pic, core, owner);
    let organization = create_organization(&pic, core, owner, "Kokonut Adelphi", "strategy-org-1");
    let location = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "Adelphi North",
        "adelphi-north",
        "strategy-location-1",
    );
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "strategy-member-1",
    );

    let study = update::<ApiResult<StudyRecord>>(
        &pic,
        strategy,
        owner,
        "strategy_create_study",
        encode_args((
            study_input(&organization.id, &location.id, "study-1"),
            "study-key-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner creates study");
    assert_eq!(study.study.status, DelphiStudyStatus::Draft);
    assert_eq!(
        update::<ApiResult<StudyRecord>>(
            &pic,
            strategy,
            owner,
            "strategy_create_study",
            encode_args((
                study_input(&organization.id, &location.id, "study-1"),
                "study-key-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("study replay"),
        study
    );
    let mut changed_study = study_input(&organization.id, &location.id, "study-1");
    changed_study.title = "Changed title".to_owned();
    assert!(matches!(
        update::<ApiResult<StudyRecord>>(
            &pic,
            strategy,
            owner,
            "strategy_create_study",
            encode_args((changed_study, "study-key-1".to_owned())).unwrap(),
        ),
        Err(StrategyError::IdempotencyConflict)
    ));
    assert!(matches!(
        update::<ApiResult<StudyRecord>>(
            &pic,
            strategy,
            member,
            "strategy_create_study",
            encode_args((
                study_input(&organization.id, &location.id, "study-member"),
                "study-key-member".to_owned()
            ))
            .unwrap(),
        ),
        Err(StrategyError::NotFound)
    ));
    assert_eq!(
        update::<ApiResult<Vec<StudyRecord>>>(
            &pic,
            strategy,
            member,
            "strategy_list_studies",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(1u16)
            ))
            .unwrap(),
        )
        .expect("member reads studies"),
        vec![study.clone()]
    );
    assert!(matches!(
        update::<ApiResult<Vec<StudyRecord>>>(
            &pic,
            strategy,
            outsider,
            "strategy_list_studies",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(1u16)
            ))
            .unwrap(),
        ),
        Err(StrategyError::NotFound)
    ));
    let opened = update::<ApiResult<StudyRecord>>(
        &pic,
        strategy,
        owner,
        "strategy_open_study",
        encode_args((
            StudyTransitionInput {
                organization_id: organization.id.clone(),
                study_key: "study-1".to_owned(),
            },
            "study-open-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner opens study");
    assert_eq!(opened.study.status, DelphiStudyStatus::Open);
    assert!(matches!(
        update::<ApiResult<StudyRecord>>(
            &pic,
            strategy,
            member,
            "strategy_open_study",
            encode_args((
                StudyTransitionInput {
                    organization_id: organization.id.clone(),
                    study_key: "study-1".to_owned(),
                },
                "study-open-member".to_owned()
            ))
            .unwrap(),
        ),
        Err(StrategyError::NotFound)
    ));
    let closed = update::<ApiResult<StudyRecord>>(
        &pic,
        strategy,
        owner,
        "strategy_close_study",
        encode_args((
            StudyTransitionInput {
                organization_id: organization.id.clone(),
                study_key: "study-1".to_owned(),
            },
            "study-close-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner closes study");
    assert_eq!(closed.study.status, DelphiStudyStatus::Closed);

    let recommendation = update::<ApiResult<RecommendationRecord>>(
        &pic,
        strategy,
        owner,
        "strategy_create_recommendation",
        encode_args((
            recommendation_input(&organization.id, "study-1", "rec-1"),
            "rec-key-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner creates recommendation");
    assert_eq!(recommendation.recommendation.status, AdvisoryStatus::Draft);
    let submitted = update::<ApiResult<RecommendationRecord>>(
        &pic,
        strategy,
        owner,
        "strategy_submit_recommendation",
        encode_args((
            RecommendationKeyInput {
                organization_id: organization.id.clone(),
                study_key: "study-1".to_owned(),
                recommendation_key: "rec-1".to_owned(),
            },
            "rec-submit-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner submits recommendation");
    assert_eq!(submitted.recommendation.status, AdvisoryStatus::Submitted);
    assert!(matches!(
        update::<ApiResult<RecommendationRecord>>(
            &pic,
            strategy,
            owner,
            "strategy_verify_recommendation",
            encode_args((
                RecommendationReviewInput {
                    organization_id: organization.id.clone(),
                    study_key: "study-1".to_owned(),
                    recommendation_key: "rec-1".to_owned(),
                    reason: "self review".to_owned(),
                },
                "rec-verify-self".to_owned()
            ))
            .unwrap(),
        ),
        Err(StrategyError::InvalidInput(_))
    ));
    let verified = update::<ApiResult<RecommendationRecord>>(
        &pic,
        strategy,
        member,
        "strategy_verify_recommendation",
        encode_args((
            RecommendationReviewInput {
                organization_id: organization.id.clone(),
                study_key: "study-1".to_owned(),
                recommendation_key: "rec-1".to_owned(),
                reason: "independent review".to_owned(),
            },
            "rec-verify-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member verifies recommendation");
    assert_eq!(verified.recommendation.status, AdvisoryStatus::Verified);
    let published = update::<ApiResult<RecommendationRecord>>(
        &pic,
        strategy,
        member,
        "strategy_publish_recommendation",
        encode_args((
            RecommendationKeyInput {
                organization_id: organization.id.clone(),
                study_key: "study-1".to_owned(),
                recommendation_key: "rec-1".to_owned(),
            },
            "rec-publish-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member publishes verified recommendation");
    assert_eq!(published.recommendation.status, AdvisoryStatus::Published);
    assert_eq!(
        update::<ApiResult<Vec<RecommendationRecord>>>(
            &pic,
            strategy,
            member,
            "strategy_list_recommendations",
            encode_args((
                organization.id.clone(),
                "study-1".to_owned(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        )
        .expect("member lists recommendations"),
        vec![published.clone()]
    );

    let minority = update::<ApiResult<MinorityReportRecord>>(
        &pic,
        strategy,
        owner,
        "strategy_create_minority_report",
        encode_args((
            minority_input(&organization.id, "study-1", "minority-1"),
            "minority-key-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner creates minority report");
    assert_eq!(minority.report.status, AdvisoryStatus::Draft);
    let minority_submitted = update::<ApiResult<MinorityReportRecord>>(
        &pic,
        strategy,
        owner,
        "strategy_submit_minority_report",
        encode_args((
            MinorityKeyInput {
                organization_id: organization.id.clone(),
                study_key: "study-1".to_owned(),
                report_key: "minority-1".to_owned(),
            },
            "minority-submit-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner submits minority report");
    assert_eq!(minority_submitted.report.status, AdvisoryStatus::Submitted);
    let minority_verified = update::<ApiResult<MinorityReportRecord>>(
        &pic,
        strategy,
        member,
        "strategy_verify_minority_report",
        encode_args((
            MinorityReviewInput {
                organization_id: organization.id.clone(),
                study_key: "study-1".to_owned(),
                report_key: "minority-1".to_owned(),
                notes: "independent notes".to_owned(),
            },
            "minority-verify-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member verifies minority report");
    assert_eq!(minority_verified.report.status, AdvisoryStatus::Verified);
    let minority_published = update::<ApiResult<MinorityReportRecord>>(
        &pic,
        strategy,
        member,
        "strategy_publish_minority_report",
        encode_args((
            MinorityKeyInput {
                organization_id: organization.id.clone(),
                study_key: "study-1".to_owned(),
                report_key: "minority-1".to_owned(),
            },
            "minority-publish-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member publishes minority report");
    assert_eq!(minority_published.report.status, AdvisoryStatus::Published);

    let objective = update::<ApiResult<ObjectiveRecord>>(
        &pic,
        strategy,
        owner,
        "strategy_create_objective",
        encode_args((
            objective_input(&organization.id, &location.id, "objective-1"),
            "objective-key-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner creates objective");
    assert_eq!(objective.objective.status, StrategyObjectiveStatus::Draft);
    let objective_submitted = update::<ApiResult<ObjectiveRecord>>(
        &pic,
        strategy,
        owner,
        "strategy_submit_objective",
        encode_args((
            ObjectiveKeyInput {
                organization_id: organization.id.clone(),
                objective_key: "objective-1".to_owned(),
            },
            "objective-submit-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner submits objective");
    assert_eq!(
        objective_submitted.objective.status,
        StrategyObjectiveStatus::Submitted
    );
    let approved = update::<ApiResult<ObjectiveRecord>>(
        &pic,
        strategy,
        member,
        "strategy_approve_objective",
        encode_args((
            ObjectiveReviewInput {
                organization_id: organization.id.clone(),
                objective_key: "objective-1".to_owned(),
                reason: "independent approval".to_owned(),
            },
            "objective-approve-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member approves objective");
    assert_eq!(approved.objective.status, StrategyObjectiveStatus::Approved);
    let active = update::<ApiResult<ObjectiveRecord>>(
        &pic,
        strategy,
        owner,
        "strategy_activate_objective",
        encode_args((
            ObjectiveKeyInput {
                organization_id: organization.id.clone(),
                objective_key: "objective-1".to_owned(),
            },
            "objective-activate-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner activates objective");
    assert_eq!(active.objective.status, StrategyObjectiveStatus::Active);
    let completed = update::<ApiResult<ObjectiveRecord>>(
        &pic,
        strategy,
        owner,
        "strategy_complete_objective",
        encode_args((
            ObjectiveKeyInput {
                organization_id: organization.id.clone(),
                objective_key: "objective-1".to_owned(),
            },
            "objective-complete-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner completes objective");
    assert_eq!(
        completed.objective.status,
        StrategyObjectiveStatus::Completed
    );
    assert_eq!(
        update::<ApiResult<Vec<ObjectiveRecord>>>(
            &pic,
            strategy,
            member,
            "strategy_list_objectives",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        )
        .expect("member lists objectives"),
        vec![completed.clone()]
    );

    let audit = query::<ApiResult<StrategyAuditPage>>(
        &pic,
        strategy,
        owner,
        "strategy_list_audit",
        encode_args((None::<u64>, None::<u16>)).unwrap(),
    )
    .expect("controller reads strategy audit");
    for action in [
        "strategy_study_created",
        "strategy_study_opened",
        "strategy_study_closed",
        "strategy_recommendation_created",
        "strategy_recommendation_submitted",
        "strategy_recommendation_verified",
        "strategy_recommendation_published",
        "strategy_minority_created",
        "strategy_minority_submitted",
        "strategy_minority_verified",
        "strategy_minority_published",
        "strategy_objective_created",
        "strategy_objective_submitted",
        "strategy_objective_approved",
        "strategy_objective_activated",
        "strategy_objective_completed",
    ] {
        assert!(
            audit.entries.iter().any(|entry| entry.action == action),
            "missing audit action {action}"
        );
    }
    assert!(matches!(
        query::<ApiResult<StrategyAuditPage>>(
            &pic,
            strategy,
            member,
            "strategy_list_audit",
            encode_args((None::<u64>, None::<u16>)).unwrap(),
        ),
        Err(StrategyError::NotFound)
    ));

    pic.upgrade_canister(
        strategy,
        wasm_from("KOKONUT_STRATEGY_WASM", "kokonut_strategy_canister.wasm"),
        encode_args(()).unwrap(),
        Some(owner),
    )
    .expect("strategy state must survive upgrade");
    assert_eq!(
        update::<ApiResult<RecommendationRecord>>(
            &pic,
            strategy,
            member,
            "strategy_verify_recommendation",
            encode_args((
                RecommendationReviewInput {
                    organization_id: organization.id.clone(),
                    study_key: "study-1".to_owned(),
                    recommendation_key: "rec-1".to_owned(),
                    reason: "independent review".to_owned(),
                },
                "rec-verify-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("recommendation receipt survives upgrade"),
        verified
    );

    let _: CoreMembership = update::<Result<CoreMembership, CoreError>>(
        &pic,
        core,
        owner,
        "revoke_membership",
        encode_args((
            organization.id.clone(),
            member,
            "strategy-member-revoke-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner revokes member");
    assert!(matches!(
        update::<ApiResult<RecommendationRecord>>(
            &pic,
            strategy,
            member,
            "strategy_verify_recommendation",
            encode_args((
                RecommendationReviewInput {
                    organization_id: organization.id.clone(),
                    study_key: "study-1".to_owned(),
                    recommendation_key: "rec-1".to_owned(),
                    reason: "independent review".to_owned(),
                },
                "rec-verify-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(StrategyError::NotFound)
    ));
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "strategy-member-readd-1",
    );
    assert_eq!(
        update::<ApiResult<RecommendationRecord>>(
            &pic,
            strategy,
            member,
            "strategy_verify_recommendation",
            encode_args((
                RecommendationReviewInput {
                    organization_id: organization.id.clone(),
                    study_key: "study-1".to_owned(),
                    recommendation_key: "rec-1".to_owned(),
                    reason: "independent review".to_owned(),
                },
                "rec-verify-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("re-authorized reviewer replays the original decision"),
        verified
    );
}
