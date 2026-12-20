//! Phase 8 T5 worker-safety observation PocketIC acceptance. Disposable, no production.
use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_agent::{AgentCapability, AgentManifest, AgentResourceLimits, SchemaRef};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    AuditPage, CoreError, Membership, MembershipRole, Organization, Profile,
    WorkerSafetyIncidentType, WorkerSafetyObservation, WorkerSafetyObservationInput,
    WorkerSafetyObservationPage, WorkerSafetyObservationStatus, WorkerSafetySeverity,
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
    format!("worker-safety-{tag}")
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
fn location(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    tag: &str,
) -> Location {
    let input = LocationInput {
        organization_id: organization_id.to_owned(),
        name: format!("Kokonut Adelphi {tag}"),
        slug: format!("kokonut-adelphi-{tag}-{organization_id}"),
        country: "Kenya".into(),
        region: "Western".into(),
        sub_region: None,
        timezone: "Africa/Nairobi".into(),
        latitude: 0.0,
        longitude: 0.0,
    };
    update::<ApiResult<Location>>(
        pic,
        canister,
        caller,
        "create_my_location",
        encode_args((input, key(&format!("location-{tag}")))).unwrap(),
    )
    .unwrap()
}
fn observation_input(
    organization_id: &str,
    location_id: &str,
    observation_key: &str,
) -> WorkerSafetyObservationInput {
    WorkerSafetyObservationInput {
        organization_id: organization_id.to_owned(),
        observation_key: observation_key.to_owned(),
        location_id: location_id.to_owned(),
        observation_date: "2026-12-17".into(),
        incident_type: WorkerSafetyIncidentType::Injury,
        severity: WorkerSafetySeverity::Moderate,
        days_lost: 3,
        medical_cost_cents: 1_250,
    }
}
fn create(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: WorkerSafetyObservationInput,
    idem: &str,
) -> ApiResult<WorkerSafetyObservation> {
    update::<ApiResult<WorkerSafetyObservation>>(
        pic,
        canister,
        caller,
        "create_worker_safety_observation",
        encode_args((input, key(idem))).unwrap(),
    )
}
#[allow(clippy::too_many_arguments)]
fn update_status(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    observation_key: &str,
    new_status: WorkerSafetyObservationStatus,
    reason: &str,
    evidence_refs: Vec<String>,
    idem: &str,
) -> ApiResult<WorkerSafetyObservation> {
    update::<ApiResult<WorkerSafetyObservation>>(
        pic,
        canister,
        caller,
        "update_worker_safety_observation_status",
        encode_args((
            organization_id.to_owned(),
            observation_key.to_owned(),
            new_status,
            reason.to_owned(),
            evidence_refs,
            key(idem),
        ))
        .unwrap(),
    )
}
fn get(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    observation_key: &str,
) -> ApiResult<WorkerSafetyObservation> {
    query::<ApiResult<WorkerSafetyObservation>>(
        pic,
        canister,
        caller,
        "get_worker_safety_observation",
        encode_args((organization_id.to_owned(), observation_key.to_owned())).unwrap(),
    )
}
fn list(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after: Option<&str>,
    limit: Option<u16>,
) -> ApiResult<WorkerSafetyObservationPage> {
    query::<ApiResult<WorkerSafetyObservationPage>>(
        pic,
        canister,
        caller,
        "list_worker_safety_observations",
        encode_args((organization_id.to_owned(), after.map(str::to_owned), limit)).unwrap(),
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
fn worker_safety_observation_create_transition_paging_isolation_and_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"ws-owner");
    let member = user(b"ws-member");
    let foreign = user(b"ws-foreign");
    let organization = org(&pic, canister, owner, "Kokonut Adelphi", "org-a");
    let organization_id = organization.id.clone();
    let location_a = location(&pic, canister, owner, &organization_id, "a");
    let location_b = location(&pic, canister, owner, &organization_id, "b");
    let _foreign_org = org(&pic, canister, foreign, "Foreign", "org-b");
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

    let input_a = observation_input(&organization_id, &location_a.id, "observation-a");
    let created_a = create(&pic, canister, owner, input_a.clone(), "create-a").unwrap();
    assert_eq!(created_a.organization_id, organization_id);
    assert_eq!(created_a.observation_key, "observation-a");
    assert_eq!(created_a.location_id, location_a.id);
    assert_eq!(created_a.observation_date, "2026-12-17");
    assert_eq!(created_a.incident_type, WorkerSafetyIncidentType::Injury);
    assert_eq!(created_a.severity, WorkerSafetySeverity::Moderate);
    assert_eq!(created_a.days_lost, 3);
    assert_eq!(created_a.medical_cost_cents, 1_250);
    assert_eq!(created_a.status, WorkerSafetyObservationStatus::Open);
    assert_eq!(created_a.created_by, owner);
    assert!(created_a.created_at_ns > 0);
    assert_eq!(
        create(&pic, canister, owner, input_a.clone(), "create-a").unwrap(),
        created_a
    );
    let mut changed_create = input_a.clone();
    changed_create.medical_cost_cents = 1_251;
    assert_eq!(
        create(&pic, canister, owner, changed_create, "create-a").unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        create(&pic, canister, owner, input_a.clone(), "create-a-dup").unwrap_err(),
        CoreError::AlreadyExists
    );

    let mut bad_key = observation_input(&organization_id, &location_b.id, "x".repeat(121).as_str());
    assert!(matches!(
        create(&pic, canister, owner, bad_key.clone(), "bad-key").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    bad_key.observation_key = "bad-key".into();
    let mut bad_date = bad_key.clone();
    bad_date.observation_date = "2026-1-1".into();
    assert!(matches!(
        create(&pic, canister, owner, bad_date, "bad-date").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_cost = bad_key.clone();
    bad_cost.medical_cost_cents = -1;
    assert_eq!(
        create(&pic, canister, owner, bad_cost, "bad-cost").unwrap_err(),
        CoreError::InvalidInput("medical_cost_cents must be non-negative".to_owned())
    );
    let mut bad_location = bad_key.clone();
    bad_location.location_id = "missing-location".into();
    assert_eq!(
        create(&pic, canister, owner, bad_location, "bad-location").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create(
            &pic,
            canister,
            member,
            observation_input(&organization_id, &location_b.id, "member-create"),
            "member-create"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create(
            &pic,
            canister,
            foreign,
            observation_input(&organization_id, &location_b.id, "foreign-create"),
            "foreign-create"
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let second = observation_input(&organization_id, &location_a.id, "observation-b");
    let created_b = create(&pic, canister, owner, second.clone(), "create-b").unwrap();
    assert_eq!(created_b.status, WorkerSafetyObservationStatus::Open);
    let third = observation_input(&organization_id, &location_b.id, "observation-c");
    let created_c = create(&pic, canister, owner, third, "create-c").unwrap();
    assert_eq!(created_c.status, WorkerSafetyObservationStatus::Open);

    let page_one = list(&pic, canister, owner, &organization_id, None, Some(1)).unwrap();
    assert_eq!(page_one.entries.len(), 1);
    assert_eq!(page_one.entries[0].observation_key, "observation-a");
    assert_eq!(
        page_one.next_after_observation_key.as_deref(),
        Some("observation-a")
    );
    assert_eq!(page_one.scanned, 2);
    let page_two = list(
        &pic,
        canister,
        member,
        &organization_id,
        Some("observation-a"),
        Some(1),
    )
    .unwrap();
    assert_eq!(page_two.entries.len(), 1);
    assert_eq!(page_two.entries[0].observation_key, "observation-b");
    assert_eq!(
        page_two.next_after_observation_key.as_deref(),
        Some("observation-b")
    );
    let page_three = list(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("observation-b"),
        Some(1),
    )
    .unwrap();
    assert_eq!(page_three.entries.len(), 1);
    assert_eq!(page_three.entries[0].observation_key, "observation-c");
    assert_eq!(page_three.next_after_observation_key, None);
    assert_eq!(
        list(&pic, canister, owner, &organization_id, None, Some(10))
            .unwrap()
            .entries
            .len(),
        3
    );
    assert!(matches!(
        list(&pic, canister, owner, &organization_id, None, Some(0)).unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert_eq!(
        get(&pic, canister, owner, &organization_id, "observation-a").unwrap(),
        created_a
    );
    assert_eq!(
        get(&pic, canister, member, &organization_id, "observation-a").unwrap(),
        created_a
    );
    assert_eq!(
        get(&pic, canister, owner, &organization_id, "missing").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get(&pic, canister, foreign, &organization_id, "observation-a").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list(&pic, canister, foreign, &organization_id, None, None).unwrap_err(),
        CoreError::NotFound
    );

    let investigating = update_status(
        &pic,
        canister,
        owner,
        &organization_id,
        "observation-a",
        WorkerSafetyObservationStatus::Investigating,
        "initial investigation opened",
        vec!["incident-report".to_owned()],
        "status-a-investigating",
    )
    .unwrap();
    assert_eq!(
        investigating.status,
        WorkerSafetyObservationStatus::Investigating
    );
    assert_eq!(
        update_status(
            &pic,
            canister,
            owner,
            &organization_id,
            "observation-a",
            WorkerSafetyObservationStatus::Investigating,
            "initial investigation opened",
            vec!["incident-report".to_owned()],
            "status-a-investigating",
        )
        .unwrap(),
        investigating
    );
    for (status, reason, evidence) in [
        (
            WorkerSafetyObservationStatus::Resolved,
            "initial investigation opened",
            vec!["incident-report".to_owned()],
        ),
        (
            WorkerSafetyObservationStatus::Investigating,
            "changed reason",
            vec!["incident-report".to_owned()],
        ),
        (
            WorkerSafetyObservationStatus::Investigating,
            "initial investigation opened",
            vec!["other-report".to_owned()],
        ),
    ] {
        assert_eq!(
            update_status(
                &pic,
                canister,
                owner,
                &organization_id,
                "observation-a",
                status,
                reason,
                evidence,
                "status-a-investigating",
            )
            .unwrap_err(),
            CoreError::IdempotencyConflict
        );
    }
    assert_eq!(
        update_status(
            &pic,
            canister,
            owner,
            &organization_id,
            "observation-a",
            WorkerSafetyObservationStatus::Open,
            "backward",
            Vec::new(),
            "status-a-backward",
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "worker-safety observation transition from investigating to open is not allowed"
                .to_owned()
        )
    );
    assert_eq!(
        update_status(
            &pic,
            canister,
            owner,
            &organization_id,
            "observation-a",
            WorkerSafetyObservationStatus::Investigating,
            "same",
            Vec::new(),
            "status-a-same",
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "worker-safety observation transition from investigating to investigating is not allowed"
                .to_owned()
        )
    );
    let resolved = update_status(
        &pic,
        canister,
        owner,
        &organization_id,
        "observation-a",
        WorkerSafetyObservationStatus::Resolved,
        "corrective action verified",
        vec!["corrective-action".to_owned()],
        "status-a-resolved",
    )
    .unwrap();
    assert_eq!(resolved.status, WorkerSafetyObservationStatus::Resolved);
    let closed = update_status(
        &pic,
        canister,
        owner,
        &organization_id,
        "observation-a",
        WorkerSafetyObservationStatus::Closed,
        "closed after review",
        Vec::new(),
        "status-a-closed",
    )
    .unwrap();
    assert_eq!(closed.status, WorkerSafetyObservationStatus::Closed);
    assert_eq!(
        update_status(
            &pic,
            canister,
            owner,
            &organization_id,
            "observation-a",
            WorkerSafetyObservationStatus::Closed,
            "again",
            Vec::new(),
            "status-a-closed-again",
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "worker-safety observation transition from closed to closed is not allowed".to_owned()
        )
    );
    let skipped = update_status(
        &pic,
        canister,
        owner,
        &organization_id,
        "observation-b",
        WorkerSafetyObservationStatus::Resolved,
        "directly resolved",
        vec!["resolution-note".to_owned()],
        "status-b-resolved",
    )
    .unwrap();
    assert_eq!(skipped.status, WorkerSafetyObservationStatus::Resolved);
    assert_eq!(
        update_status(
            &pic,
            canister,
            owner,
            &organization_id,
            "observation-b",
            WorkerSafetyObservationStatus::Closed,
            "closed",
            Vec::new(),
            "status-b-closed",
        )
        .unwrap()
        .status,
        WorkerSafetyObservationStatus::Closed
    );
    for (caller, idem) in [(member, "member-update"), (foreign, "foreign-update")] {
        assert_eq!(
            update_status(
                &pic,
                canister,
                caller,
                &organization_id,
                "observation-c",
                WorkerSafetyObservationStatus::Resolved,
                "denied",
                Vec::new(),
                idem,
            )
            .unwrap_err(),
            CoreError::NotFound
        );
    }
    assert!(matches!(
        update_status(
            &pic,
            canister,
            owner,
            &organization_id,
            "observation-c",
            WorkerSafetyObservationStatus::Resolved,
            " ",
            Vec::new(),
            "status-c-empty-reason",
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(matches!(
        update_status(
            &pic,
            canister,
            owner,
            &organization_id,
            "observation-c",
            WorkerSafetyObservationStatus::Resolved,
            "reason",
            vec!["e".to_owned(); 33],
            "status-c-too-many-evidence",
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(matches!(
        update_status(
            &pic,
            canister,
            owner,
            &organization_id,
            "observation-c",
            WorkerSafetyObservationStatus::Resolved,
            "reason",
            vec!["e".repeat(121)],
            "status-c-long-evidence",
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "worker_safety_observation_created"
    ));
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "worker_safety_observation_status_updated"
    ));

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"ws-upgrade-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        get(&pic, canister, owner, &organization_id, "observation-a").unwrap(),
        closed
    );
    assert_eq!(
        get(&pic, canister, owner, &organization_id, "observation-b")
            .unwrap()
            .status,
        WorkerSafetyObservationStatus::Closed
    );
    assert_eq!(
        create(&pic, canister, owner, input_a.clone(), "create-a").unwrap(),
        created_a
    );
    assert_eq!(
        update_status(
            &pic,
            canister,
            owner,
            &organization_id,
            "observation-a",
            WorkerSafetyObservationStatus::Closed,
            "closed after review",
            Vec::new(),
            "status-a-closed",
        )
        .unwrap(),
        closed
    );
    assert_eq!(
        create(
            &pic,
            canister,
            owner,
            observation_input(
                &organization_id,
                &location_b.id,
                "observation-after-upgrade"
            ),
            "create-after-upgrade",
        )
        .unwrap()
        .status,
        WorkerSafetyObservationStatus::Open
    );
    let after_upgrade = list(&pic, canister, owner, &organization_id, None, Some(10)).unwrap();
    assert_eq!(after_upgrade.entries.len(), 4);
    assert_eq!(after_upgrade.entries[0].observation_key, "observation-a");
    assert_eq!(
        after_upgrade.entries[1].observation_key,
        "observation-after-upgrade"
    );
    assert_eq!(after_upgrade.entries[2].observation_key, "observation-b");
    assert_eq!(after_upgrade.entries[3].observation_key, "observation-c");
}

#[test]
fn worker_safety_observation_rejects_registered_agents() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"ws-agent-owner");
    let registered_agent = user(b"ws-registered-agent");
    let organization = org(&pic, canister, owner, "Kokonut Adelphi", "agent-org");
    let organization_id = organization.id.clone();
    let location = location(&pic, canister, owner, &organization_id, "agent");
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
    let input = observation_input(&organization_id, &location.id, "observation-agent");
    assert_eq!(
        create(
            &pic,
            canister,
            registered_agent,
            input.clone(),
            "agent-create"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let created = create(&pic, canister, owner, input, "owner-create").unwrap();
    assert_eq!(
        get(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            "observation-agent"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list(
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
        update_status(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            "observation-agent",
            WorkerSafetyObservationStatus::Investigating,
            "denied",
            Vec::new(),
            "agent-update"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get(&pic, canister, owner, &organization_id, "observation-agent").unwrap(),
        created
    );
}
