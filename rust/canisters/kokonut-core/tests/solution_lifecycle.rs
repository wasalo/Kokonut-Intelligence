//! Phase 8 OD-09 solution lifecycle first-slice PocketIC acceptance. Disposable, no production.
use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_agent::{AgentCapability, AgentManifest, AgentResourceLimits, SchemaRef};
use kokonut_core::{
    AuditPage, CoreError, Membership, MembershipRole, Organization, Profile, Solution,
    SolutionInput, SolutionLifecycleEvent, SolutionLifecycleEventInput, SolutionLifecycleEventPage,
    SolutionPage, SolutionReversibility, SolutionRiskClass, SolutionStage, SolutionStatus,
    SolutionType,
};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;
use std::path::PathBuf;
type ApiResult<T> = Result<T, CoreError>;
fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .unwrap()
        .to_path_buf()
}
fn wasm() -> Vec<u8> {
    let path = match std::env::var("KOKONUT_CORE_WASM") {
        Ok(path) => PathBuf::from(path),
        Err(_) => repo_root().join("target/wasm32-unknown-unknown/release/kokonut_core.wasm"),
    };
    std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}
fn new_pic() -> PocketIc {
    let mut builder = PocketIcBuilder::new().with_application_subnet();
    let server = repo_root().join("target/pocket-ic-bin/pocket-ic");
    if let Ok(path) = std::env::var("POCKET_IC_BIN") {
        builder = builder.with_server_binary(PathBuf::from(path));
    } else if server.exists() {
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
    args: Vec<u8>,
) -> T {
    let response = pic
        .update_call(canister, caller, method, args)
        .unwrap_or_else(|e| panic!("{method} rejected: {e:?}"));
    decode_one(&response).unwrap_or_else(|e| panic!("{method} decode: {e}"))
}
fn query<T: CandidType + DeserializeOwned>(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    method: &str,
    args: Vec<u8>,
) -> T {
    let response = pic
        .query_call(canister, caller, method, args)
        .unwrap_or_else(|e| panic!("{method} rejected: {e:?}"));
    decode_one(&response).unwrap_or_else(|e| panic!("{method} decode: {e}"))
}
fn key(tag: &str) -> String {
    format!("solution-slice-{tag}")
}
fn org(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    name: &str,
    idem: &str,
) -> Organization {
    update::<ApiResult<Profile>>(
        pic,
        canister,
        caller,
        "create_my_profile",
        encode_args(()).unwrap(),
    )
    .unwrap();
    update::<ApiResult<Organization>>(
        pic,
        canister,
        caller,
        "create_organization",
        encode_args((name.to_owned(), key(idem))).unwrap(),
    )
    .unwrap()
}
fn solution_input(organization_id: &str, solution_key: &str, canonical_key: &str) -> SolutionInput {
    SolutionInput {
        organization_id: organization_id.to_owned(),
        solution_key: solution_key.to_owned(),
        canonical_key: canonical_key.to_owned(),
        name: "Agroforestry practice".into(),
        solution_type: SolutionType::Practice,
        problem_statement: "Soil degradation".into(),
        theory_of_change: Some("Tree cover improves soil".into()),
        baseline_alternative: Some("Monoculture".into()),
        reversibility: Some(SolutionReversibility::High),
        risk_class: Some(SolutionRiskClass::Critical),
        supersedes_solution_key: None,
    }
}
fn create_solution(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: SolutionInput,
    idem: &str,
) -> ApiResult<Solution> {
    update::<ApiResult<Solution>>(
        pic,
        canister,
        caller,
        "create_solution",
        encode_args((input, key(idem))).unwrap(),
    )
}
fn get_solution(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    solution_key: &str,
) -> ApiResult<Solution> {
    query::<ApiResult<Solution>>(
        pic,
        canister,
        caller,
        "get_solution",
        encode_args((organization_id.to_owned(), solution_key.to_owned())).unwrap(),
    )
}
fn list_solutions(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after: Option<&str>,
    limit: Option<u16>,
) -> ApiResult<SolutionPage> {
    query::<ApiResult<SolutionPage>>(
        pic,
        canister,
        caller,
        "list_solutions",
        encode_args((organization_id.to_owned(), after.map(str::to_owned), limit)).unwrap(),
    )
}
fn event_input(
    organization_id: &str,
    solution_key: &str,
    event_key: &str,
) -> SolutionLifecycleEventInput {
    SolutionLifecycleEventInput {
        organization_id: organization_id.to_owned(),
        event_key: event_key.to_owned(),
        solution_key: solution_key.to_owned(),
        to_stage: SolutionStage::Discovered,
        rationale: "Initial discovery".into(),
        evidence_refs: vec!["evidence-1".into(), "evidence-2".into()],
    }
}
fn record_event(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: SolutionLifecycleEventInput,
    idem: &str,
) -> ApiResult<SolutionLifecycleEvent> {
    update::<ApiResult<SolutionLifecycleEvent>>(
        pic,
        canister,
        caller,
        "record_solution_lifecycle_event",
        encode_args((input, key(idem))).unwrap(),
    )
}
fn list_events(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    solution_key: Option<&str>,
    after: Option<&str>,
    limit: Option<u16>,
) -> ApiResult<SolutionLifecycleEventPage> {
    query::<ApiResult<SolutionLifecycleEventPage>>(
        pic,
        canister,
        caller,
        "list_solution_lifecycle_events",
        encode_args((
            organization_id.to_owned(),
            solution_key.map(str::to_owned),
            after.map(str::to_owned),
            limit,
        ))
        .unwrap(),
    )
}
fn audit_action_present(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    action: &str,
) -> bool {
    let mut after = None;
    loop {
        let page = update::<ApiResult<AuditPage>>(
            pic,
            canister,
            caller,
            "list_organization_audit",
            encode_args((organization_id.to_owned(), after, Some(100u16))).unwrap(),
        )
        .unwrap();
        if page.entries.iter().any(|entry| entry.action == action) {
            return true;
        }
        match page.next_after_sequence {
            Some(sequence) => after = Some(sequence),
            None => return false,
        }
    }
}

#[test]
fn solution_identity_events_validation_paging_isolation_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"solution-owner");
    let member = user(b"solution-member");
    let foreign = user(b"solution-foreign");
    let organization = org(&pic, canister, owner, "Kokonut Adelphi", "org-a");
    let organization_id = organization.id.clone();
    let foreign_organization = org(&pic, canister, foreign, "Foreign", "org-b");
    let foreign_organization_id = foreign_organization.id.clone();
    update::<ApiResult<Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization_id.clone(),
            member,
            MembershipRole::Member,
            key("member"),
        ))
        .unwrap(),
    )
    .unwrap();

    let mut minimal = solution_input(&organization_id, "solution-a", "canonical-a");
    minimal.theory_of_change = None;
    minimal.baseline_alternative = None;
    minimal.reversibility = None;
    minimal.risk_class = None;
    let created_a = create_solution(&pic, canister, owner, minimal.clone(), "solution-a").unwrap();
    assert_eq!(created_a.organization_id, organization_id);
    assert_eq!(created_a.solution_key, "solution-a");
    assert_eq!(created_a.canonical_key, "canonical-a");
    assert_eq!(created_a.name, "Agroforestry practice");
    assert_eq!(created_a.solution_type, SolutionType::Practice);
    assert_eq!(created_a.problem_statement, "Soil degradation");
    assert_eq!(created_a.theory_of_change, None);
    assert_eq!(created_a.baseline_alternative, None);
    assert_eq!(created_a.current_stage, SolutionStage::Discovered);
    assert_eq!(created_a.reversibility, SolutionReversibility::Medium);
    assert_eq!(created_a.risk_class, SolutionRiskClass::Medium);
    assert_eq!(created_a.status, SolutionStatus::Active);
    assert_eq!(created_a.supersedes_solution_key, None);
    assert_eq!(created_a.created_by, owner);
    assert_eq!(created_a.owner, owner);
    assert!(created_a.created_at_ns > 0);
    assert_eq!(created_a.updated_at_ns, created_a.created_at_ns);
    assert_eq!(
        create_solution(&pic, canister, owner, minimal.clone(), "solution-a").unwrap(),
        created_a
    );
    let mut changed_solution = minimal.clone();
    changed_solution.name = "Changed".into();
    assert_eq!(
        create_solution(&pic, canister, owner, changed_solution, "solution-a").unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        create_solution(
            &pic,
            canister,
            owner,
            solution_input(&organization_id, "solution-a", "canonical-other"),
            "solution-a-dup"
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );
    assert_eq!(
        create_solution(
            &pic,
            canister,
            owner,
            solution_input(&organization_id, "solution-other", "canonical-a"),
            "canonical-a-dup"
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );

    let mut full = solution_input(&organization_id, "solution-b", "canonical-b");
    full.solution_type = SolutionType::DataProduct;
    full.reversibility = Some(SolutionReversibility::Low);
    full.risk_class = Some(SolutionRiskClass::Critical);
    full.supersedes_solution_key = Some("solution-a".into());
    let created_b = create_solution(&pic, canister, owner, full, "solution-b").unwrap();
    assert_eq!(created_b.solution_type, SolutionType::DataProduct);
    assert_eq!(created_b.reversibility, SolutionReversibility::Low);
    assert_eq!(created_b.risk_class, SolutionRiskClass::Critical);
    assert_eq!(
        created_b.supersedes_solution_key.as_deref(),
        Some("solution-a")
    );
    let created_c = create_solution(
        &pic,
        canister,
        owner,
        solution_input(&organization_id, "solution-c", "canonical-c"),
        "solution-c",
    )
    .unwrap();
    assert_eq!(created_c.status, SolutionStatus::Active);

    let foreign_solution = create_solution(
        &pic,
        canister,
        foreign,
        solution_input(&foreign_organization_id, "solution-a", "canonical-a"),
        "foreign-solution-a",
    )
    .unwrap();
    assert_eq!(foreign_solution.organization_id, foreign_organization_id);

    let mut bad_supersedes = solution_input(
        &organization_id,
        "solution-bad-super",
        "canonical-bad-super",
    );
    bad_supersedes.supersedes_solution_key = Some("missing-solution".into());
    assert_eq!(
        create_solution(&pic, canister, owner, bad_supersedes, "bad-super").unwrap_err(),
        CoreError::NotFound
    );
    let mut foreign_supersedes = solution_input(
        &foreign_organization_id,
        "solution-foreign-super",
        "canonical-foreign-super",
    );
    foreign_supersedes.supersedes_solution_key = Some("missing-foreign-solution".into());
    assert_eq!(
        create_solution(&pic, canister, foreign, foreign_supersedes, "foreign-super").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create_solution(
            &pic,
            canister,
            foreign,
            solution_input(
                &organization_id,
                "solution-foreign-create",
                "canonical-foreign-create"
            ),
            "foreign-create"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create_solution(
            &pic,
            canister,
            member,
            solution_input(&organization_id, "solution-member", "canonical-member"),
            "member-create"
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let mut long_canonical = solution_input(
        &organization_id,
        "solution-long-canonical",
        "canonical-long-canonical",
    );
    long_canonical.canonical_key = "c".repeat(161);
    assert!(matches!(
        create_solution(&pic, canister, owner, long_canonical, "long-canonical").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut long_name = solution_input(
        &organization_id,
        "solution-long-name",
        "canonical-long-name",
    );
    long_name.name = "n".repeat(256);
    assert!(matches!(
        create_solution(&pic, canister, owner, long_name, "long-name").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut empty_problem = solution_input(
        &organization_id,
        "solution-empty-problem",
        "canonical-empty-problem",
    );
    empty_problem.problem_statement = " ".into();
    assert!(matches!(
        create_solution(&pic, canister, owner, empty_problem, "empty-problem").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut long_theory = solution_input(
        &organization_id,
        "solution-long-theory",
        "canonical-long-theory",
    );
    long_theory.theory_of_change = Some("t".repeat(4_097));
    assert!(matches!(
        create_solution(&pic, canister, owner, long_theory, "long-theory").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut long_baseline = solution_input(
        &organization_id,
        "solution-long-baseline",
        "canonical-long-baseline",
    );
    long_baseline.baseline_alternative = Some("b".repeat(4_097));
    assert!(matches!(
        create_solution(&pic, canister, owner, long_baseline, "long-baseline").unwrap_err(),
        CoreError::InvalidInput(_)
    ));

    let solution_page_one =
        list_solutions(&pic, canister, owner, &organization_id, None, Some(1)).unwrap();
    assert_eq!(solution_page_one.entries.len(), 1);
    assert_eq!(solution_page_one.entries[0].solution_key, "solution-a");
    assert_eq!(
        solution_page_one.next_after_solution_key.as_deref(),
        Some("solution-a")
    );
    assert_eq!(solution_page_one.scanned, 2);
    let solution_page_two = list_solutions(
        &pic,
        canister,
        member,
        &organization_id,
        Some("solution-a"),
        Some(1),
    )
    .unwrap();
    assert_eq!(solution_page_two.entries.len(), 1);
    assert_eq!(solution_page_two.entries[0].solution_key, "solution-b");
    assert_eq!(
        solution_page_two.next_after_solution_key.as_deref(),
        Some("solution-b")
    );
    let solution_page_three = list_solutions(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("solution-b"),
        Some(1),
    )
    .unwrap();
    assert_eq!(solution_page_three.entries.len(), 1);
    assert_eq!(solution_page_three.entries[0].solution_key, "solution-c");
    assert_eq!(solution_page_three.next_after_solution_key, None);
    assert!(matches!(
        list_solutions(&pic, canister, owner, &organization_id, None, Some(0)).unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert_eq!(
        get_solution(&pic, canister, owner, &organization_id, "solution-a").unwrap(),
        created_a
    );
    assert_eq!(
        get_solution(&pic, canister, owner, &organization_id, "missing").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_solution(&pic, canister, foreign, &organization_id, "solution-a").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_solutions(&pic, canister, foreign, &organization_id, None, None).unwrap_err(),
        CoreError::NotFound
    );

    let event_a_input = event_input(&organization_id, "solution-a", "event-a");
    let event_a = record_event(&pic, canister, owner, event_a_input.clone(), "event-a").unwrap();
    assert_eq!(event_a.organization_id, organization_id);
    assert_eq!(event_a.event_key, "event-a");
    assert_eq!(event_a.solution_key, "solution-a");
    assert_eq!(event_a.to_stage, SolutionStage::Discovered);
    assert_eq!(event_a.rationale, "Initial discovery");
    assert_eq!(
        event_a.evidence_refs,
        vec!["evidence-1".to_owned(), "evidence-2".to_owned()]
    );
    assert_eq!(event_a.actor, owner);
    assert!(event_a.created_at_ns > 0);
    assert_eq!(
        record_event(&pic, canister, owner, event_a_input.clone(), "event-a").unwrap(),
        event_a
    );
    let mut changed_event = event_a_input.clone();
    changed_event.rationale = "Changed".into();
    assert_eq!(
        record_event(&pic, canister, owner, changed_event, "event-a").unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        record_event(&pic, canister, owner, event_a_input.clone(), "event-a-dup").unwrap_err(),
        CoreError::AlreadyExists
    );
    let event_b = record_event(
        &pic,
        canister,
        owner,
        event_input(&organization_id, "solution-a", "event-b"),
        "event-b",
    )
    .unwrap();
    assert_eq!(event_b.event_key, "event-b");
    let event_c = record_event(
        &pic,
        canister,
        owner,
        event_input(&organization_id, "solution-b", "event-c"),
        "event-c",
    )
    .unwrap();
    assert_eq!(event_c.event_key, "event-c");

    assert_eq!(
        record_event(
            &pic,
            canister,
            owner,
            event_input(&organization_id, "missing-solution", "event-missing"),
            "missing-solution"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        record_event(
            &pic,
            canister,
            member,
            event_input(&organization_id, "solution-a", "event-member"),
            "event-member"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        record_event(
            &pic,
            canister,
            foreign,
            event_input(&organization_id, "solution-a", "event-foreign"),
            "event-foreign"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let mut empty_rationale = event_input(&organization_id, "solution-a", "event-empty");
    empty_rationale.rationale = " ".into();
    assert!(matches!(
        record_event(&pic, canister, owner, empty_rationale, "event-empty").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut long_rationale = event_input(&organization_id, "solution-a", "event-long");
    long_rationale.rationale = "r".repeat(4_097);
    assert!(matches!(
        record_event(&pic, canister, owner, long_rationale, "event-long").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut too_many_evidence = event_input(&organization_id, "solution-a", "event-evidence");
    too_many_evidence.evidence_refs = vec!["e".to_owned(); 33];
    assert!(matches!(
        record_event(&pic, canister, owner, too_many_evidence, "event-evidence").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut long_evidence = event_input(&organization_id, "solution-a", "event-long-evidence");
    long_evidence.evidence_refs = vec!["e".repeat(121)];
    assert!(matches!(
        record_event(&pic, canister, owner, long_evidence, "event-long-evidence").unwrap_err(),
        CoreError::InvalidInput(_)
    ));

    let event_page_one =
        list_events(&pic, canister, owner, &organization_id, None, None, Some(1)).unwrap();
    assert_eq!(event_page_one.entries.len(), 1);
    assert_eq!(event_page_one.entries[0].event_key, "event-a");
    assert_eq!(
        event_page_one.next_after_event_key.as_deref(),
        Some("event-a")
    );
    assert_eq!(event_page_one.scanned, 2);
    let event_page_two = list_events(
        &pic,
        canister,
        member,
        &organization_id,
        None,
        Some("event-a"),
        Some(2),
    )
    .unwrap();
    assert_eq!(event_page_two.entries.len(), 2);
    assert_eq!(event_page_two.entries[0].event_key, "event-b");
    assert_eq!(event_page_two.entries[1].event_key, "event-c");
    assert_eq!(event_page_two.next_after_event_key, None);
    let solution_a_page_one = list_events(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("solution-a"),
        None,
        Some(1),
    )
    .unwrap();
    assert_eq!(solution_a_page_one.entries.len(), 1);
    assert_eq!(solution_a_page_one.entries[0].event_key, "event-a");
    assert_eq!(
        solution_a_page_one.next_after_event_key.as_deref(),
        Some("event-a")
    );
    let solution_a_page_two = list_events(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("solution-a"),
        Some("event-a"),
        Some(1),
    )
    .unwrap();
    assert_eq!(solution_a_page_two.entries.len(), 1);
    assert_eq!(solution_a_page_two.entries[0].event_key, "event-b");
    assert_eq!(solution_a_page_two.next_after_event_key, None);
    let solution_b_list = list_events(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("solution-b"),
        None,
        None,
    )
    .unwrap();
    assert_eq!(solution_b_list.entries.len(), 1);
    assert_eq!(solution_b_list.entries[0].event_key, "event-c");
    assert!(list_events(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("missing-solution"),
        None,
        None
    )
    .unwrap()
    .entries
    .is_empty());
    assert!(matches!(
        list_events(&pic, canister, owner, &organization_id, None, None, Some(0)).unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert_eq!(
        list_events(&pic, canister, foreign, &organization_id, None, None, None).unwrap_err(),
        CoreError::NotFound
    );
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "solution_created"
    ));
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "solution_lifecycle_event_recorded"
    ));

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"solution-upgrade-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        get_solution(&pic, canister, owner, &organization_id, "solution-a").unwrap(),
        created_a
    );
    assert_eq!(
        create_solution(&pic, canister, owner, minimal, "solution-a").unwrap(),
        created_a
    );
    assert_eq!(
        create_solution(
            &pic,
            canister,
            owner,
            solution_input(&organization_id, "solution-after-upgrade", "canonical-a"),
            "canonical-after-upgrade"
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );
    assert_eq!(
        record_event(&pic, canister, owner, event_a_input, "event-a").unwrap(),
        event_a
    );
    let persisted_events = list_events(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("solution-a"),
        None,
        Some(10),
    )
    .unwrap();
    assert_eq!(persisted_events.entries.len(), 2);
    let event_d = record_event(
        &pic,
        canister,
        owner,
        event_input(&organization_id, "solution-a", "event-d"),
        "event-d",
    )
    .unwrap();
    assert_eq!(event_d.event_key, "event-d");
    assert_eq!(
        list_events(
            &pic,
            canister,
            owner,
            &organization_id,
            Some("solution-a"),
            None,
            Some(10)
        )
        .unwrap()
        .entries
        .len(),
        3
    );
}

#[test]
fn solution_lifecycle_rejects_registered_agents() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"solution-agent-owner");
    let registered_agent = user(b"solution-registered-agent");
    let organization = org(&pic, canister, owner, "Kokonut Adelphi", "agent-org");
    let organization_id = organization.id.clone();
    update::<ApiResult<Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization_id.clone(),
            registered_agent,
            MembershipRole::Member,
            key("agent-member"),
        ))
        .unwrap(),
    )
    .unwrap();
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
    update::<ApiResult<kokonut_agent::AgentRegistration>>(
        &pic,
        canister,
        owner,
        "register_agent",
        encode_args((registered_agent, manifest, key("agent-register"))).unwrap(),
    )
    .unwrap();
    let created = create_solution(
        &pic,
        canister,
        owner,
        solution_input(&organization_id, "solution-owner", "canonical-owner"),
        "owner-solution",
    )
    .unwrap();
    let event_owner = record_event(
        &pic,
        canister,
        owner,
        event_input(&organization_id, "solution-owner", "event-owner"),
        "owner-event",
    )
    .unwrap();
    assert_eq!(
        create_solution(
            &pic,
            canister,
            registered_agent,
            solution_input(&organization_id, "solution-agent", "canonical-agent"),
            "agent-solution"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_solution(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            "solution-owner"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_solutions(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            None,
            None
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        record_event(
            &pic,
            canister,
            registered_agent,
            event_input(&organization_id, "solution-owner", "event-agent"),
            "agent-event"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_events(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            None,
            None,
            None
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_solution(&pic, canister, owner, &organization_id, "solution-owner").unwrap(),
        created
    );
    assert_eq!(
        list_events(
            &pic,
            canister,
            owner,
            &organization_id,
            Some("solution-owner"),
            None,
            None
        )
        .unwrap()
        .entries,
        vec![event_owner]
    );
}
