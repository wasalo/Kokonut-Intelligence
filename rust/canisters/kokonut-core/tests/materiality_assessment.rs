//! Phase 8 T5 materiality-assessment PocketIC acceptance. Disposable, no production.
use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_agent::{AgentCapability, AgentManifest, AgentResourceLimits, SchemaRef};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    AuditPage, CoreError, MaterialityAssessment, MaterialityAssessmentInput,
    MaterialityAssessmentPage, MaterialityAssessmentStatus, MaterialityPriorityLevel,
    MaterialityStakeholderGroup, MaterialityTopicCategory, Membership, MembershipRole,
    Organization, Profile,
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
    format!("materiality-{tag}")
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
fn assessment_input(
    organization_id: &str,
    location_id: &str,
    assessment_key: &str,
) -> MaterialityAssessmentInput {
    MaterialityAssessmentInput {
        organization_id: organization_id.to_owned(),
        assessment_key: assessment_key.to_owned(),
        location_id: location_id.to_owned(),
        assessment_date: "2026-12-19".into(),
        stakeholder_group: MaterialityStakeholderGroup::Farmers,
        material_topic: "Soil health".into(),
        topic_category: MaterialityTopicCategory::Environmental,
        importance_to_stakeholder: 4,
        importance_to_business: 4,
        current_performance: Some(3),
    }
}
fn create(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: MaterialityAssessmentInput,
    idem: &str,
) -> ApiResult<MaterialityAssessment> {
    update::<ApiResult<MaterialityAssessment>>(
        pic,
        canister,
        caller,
        "create_materiality_assessment",
        encode_args((input, key(idem))).unwrap(),
    )
}
#[allow(clippy::too_many_arguments)]
fn publish(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    assessment_key: &str,
    reason: &str,
    evidence_refs: Vec<String>,
    idem: &str,
) -> ApiResult<MaterialityAssessment> {
    update::<ApiResult<MaterialityAssessment>>(
        pic,
        canister,
        caller,
        "publish_materiality_assessment",
        encode_args((
            organization_id.to_owned(),
            assessment_key.to_owned(),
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
    assessment_key: &str,
) -> ApiResult<MaterialityAssessment> {
    query::<ApiResult<MaterialityAssessment>>(
        pic,
        canister,
        caller,
        "get_materiality_assessment",
        encode_args((organization_id.to_owned(), assessment_key.to_owned())).unwrap(),
    )
}
fn list(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after: Option<&str>,
    limit: Option<u16>,
) -> ApiResult<MaterialityAssessmentPage> {
    query::<ApiResult<MaterialityAssessmentPage>>(
        pic,
        canister,
        caller,
        "list_materiality_assessments",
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
fn materiality_assessment_create_publish_priority_paging_isolation_and_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"ma-owner");
    let member = user(b"ma-member");
    let foreign = user(b"ma-foreign");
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

    let input_a = assessment_input(&organization_id, &location_a.id, "assessment-a");
    let created_a = create(&pic, canister, owner, input_a.clone(), "create-a").unwrap();
    assert_eq!(created_a.organization_id, organization_id);
    assert_eq!(created_a.assessment_key, "assessment-a");
    assert_eq!(created_a.location_id, location_a.id);
    assert_eq!(created_a.assessment_date, "2026-12-19");
    assert_eq!(
        created_a.stakeholder_group,
        MaterialityStakeholderGroup::Farmers
    );
    assert_eq!(created_a.material_topic, "Soil health");
    assert_eq!(
        created_a.topic_category,
        MaterialityTopicCategory::Environmental
    );
    assert_eq!(created_a.importance_to_stakeholder, 4);
    assert_eq!(created_a.importance_to_business, 4);
    assert_eq!(created_a.current_performance, Some(3));
    assert_eq!(created_a.priority_level, MaterialityPriorityLevel::High);
    assert_eq!(created_a.status, MaterialityAssessmentStatus::Draft);
    assert_eq!(created_a.created_by, owner);
    assert!(created_a.created_at_ns > 0);
    assert_eq!(
        create(&pic, canister, owner, input_a.clone(), "create-a").unwrap(),
        created_a
    );
    let mut changed_create = input_a.clone();
    changed_create.importance_to_business = 5;
    assert_eq!(
        create(&pic, canister, owner, changed_create, "create-a").unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        create(&pic, canister, owner, input_a.clone(), "create-a-dup").unwrap_err(),
        CoreError::AlreadyExists
    );

    let mut bad_topic = assessment_input(&organization_id, &location_b.id, "bad-topic");
    bad_topic.material_topic = "x".repeat(201);
    assert!(matches!(
        create(&pic, canister, owner, bad_topic, "bad-topic").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut blank_topic = assessment_input(&organization_id, &location_b.id, "blank-topic");
    blank_topic.material_topic = " ".into();
    assert!(matches!(
        create(&pic, canister, owner, blank_topic, "blank-topic").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_date = assessment_input(&organization_id, &location_b.id, "bad-date");
    bad_date.assessment_date = "2026-1-1".into();
    assert!(matches!(
        create(&pic, canister, owner, bad_date, "bad-date").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_stakeholder = assessment_input(&organization_id, &location_b.id, "bad-stakeholder");
    bad_stakeholder.importance_to_stakeholder = 0;
    assert_eq!(
        create(&pic, canister, owner, bad_stakeholder, "bad-stakeholder").unwrap_err(),
        CoreError::InvalidInput("importance_to_stakeholder must be between 1 and 5".to_owned())
    );
    let mut bad_business = assessment_input(&organization_id, &location_b.id, "bad-business");
    bad_business.importance_to_business = 6;
    assert_eq!(
        create(&pic, canister, owner, bad_business, "bad-business").unwrap_err(),
        CoreError::InvalidInput("importance_to_business must be between 1 and 5".to_owned())
    );
    let mut bad_performance = assessment_input(&organization_id, &location_b.id, "bad-performance");
    bad_performance.current_performance = Some(0);
    assert_eq!(
        create(&pic, canister, owner, bad_performance, "bad-performance").unwrap_err(),
        CoreError::InvalidInput("current_performance must be between 1 and 5".to_owned())
    );
    let mut bad_location = assessment_input(&organization_id, &location_b.id, "bad-location");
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
            assessment_input(&organization_id, &location_b.id, "member-create"),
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
            assessment_input(&organization_id, &location_b.id, "foreign-create"),
            "foreign-create"
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let mut low = assessment_input(&organization_id, &location_a.id, "assessment-b");
    low.importance_to_stakeholder = 2;
    low.importance_to_business = 2;
    low.current_performance = None;
    let created_b = create(&pic, canister, owner, low, "create-b").unwrap();
    assert_eq!(created_b.priority_level, MaterialityPriorityLevel::Low);
    assert_eq!(created_b.current_performance, None);
    let mut medium = assessment_input(&organization_id, &location_b.id, "assessment-c");
    medium.stakeholder_group = MaterialityStakeholderGroup::Workers;
    medium.topic_category = MaterialityTopicCategory::Social;
    medium.importance_to_stakeholder = 3;
    medium.importance_to_business = 4;
    let created_c = create(&pic, canister, owner, medium, "create-c").unwrap();
    assert_eq!(created_c.priority_level, MaterialityPriorityLevel::Medium);
    assert_eq!(created_c.status, MaterialityAssessmentStatus::Draft);

    let page_one = list(&pic, canister, owner, &organization_id, None, Some(1)).unwrap();
    assert_eq!(page_one.entries.len(), 1);
    assert_eq!(page_one.entries[0].assessment_key, "assessment-a");
    assert_eq!(
        page_one.next_after_assessment_key.as_deref(),
        Some("assessment-a")
    );
    assert_eq!(page_one.scanned, 2);
    let page_two = list(
        &pic,
        canister,
        member,
        &organization_id,
        Some("assessment-a"),
        Some(1),
    )
    .unwrap();
    assert_eq!(page_two.entries.len(), 1);
    assert_eq!(page_two.entries[0].assessment_key, "assessment-b");
    assert_eq!(
        page_two.next_after_assessment_key.as_deref(),
        Some("assessment-b")
    );
    let page_three = list(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("assessment-b"),
        Some(1),
    )
    .unwrap();
    assert_eq!(page_three.entries.len(), 1);
    assert_eq!(page_three.entries[0].assessment_key, "assessment-c");
    assert_eq!(page_three.next_after_assessment_key, None);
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
        get(&pic, canister, owner, &organization_id, "assessment-a").unwrap(),
        created_a
    );
    assert_eq!(
        get(&pic, canister, member, &organization_id, "assessment-a").unwrap(),
        created_a
    );
    assert_eq!(
        get(&pic, canister, owner, &organization_id, "missing").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get(&pic, canister, foreign, &organization_id, "assessment-a").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list(&pic, canister, foreign, &organization_id, None, None).unwrap_err(),
        CoreError::NotFound
    );

    let publish_args = (
        organization_id.clone(),
        "assessment-a".to_owned(),
        "reviewed and approved for publication".to_owned(),
        vec!["matrix-review".to_owned()],
    );
    let published = update::<ApiResult<MaterialityAssessment>>(
        &pic,
        canister,
        owner,
        "publish_materiality_assessment",
        encode_args((
            publish_args.0.clone(),
            publish_args.1.clone(),
            publish_args.2.clone(),
            publish_args.3.clone(),
            key("publish-a"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(published.status, MaterialityAssessmentStatus::Published);
    assert_eq!(published.priority_level, MaterialityPriorityLevel::High);
    assert_eq!(published.assessment_key, "assessment-a");
    let replay_publish = update::<ApiResult<MaterialityAssessment>>(
        &pic,
        canister,
        owner,
        "publish_materiality_assessment",
        encode_args((
            publish_args.0.clone(),
            publish_args.1.clone(),
            publish_args.2.clone(),
            publish_args.3.clone(),
            key("publish-a"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(replay_publish, published);
    for (reason, evidence) in [
        ("changed reason".to_owned(), publish_args.3.clone()),
        (publish_args.2.clone(), vec!["other-review".to_owned()]),
    ] {
        assert_eq!(
            update::<ApiResult<MaterialityAssessment>>(
                &pic,
                canister,
                owner,
                "publish_materiality_assessment",
                encode_args((
                    publish_args.0.clone(),
                    publish_args.1.clone(),
                    reason,
                    evidence,
                    key("publish-a"),
                ))
                .unwrap(),
            )
            .unwrap_err(),
            CoreError::IdempotencyConflict
        );
    }
    assert_eq!(
        publish(
            &pic,
            canister,
            owner,
            &organization_id,
            "assessment-a",
            "again",
            Vec::new(),
            "publish-a-again"
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "materiality assessment transition from published to published is not allowed"
                .to_owned()
        )
    );
    for (caller, idem) in [(member, "publish-member"), (foreign, "publish-foreign")] {
        assert_eq!(
            publish(
                &pic,
                canister,
                caller,
                &organization_id,
                "assessment-b",
                "denied",
                Vec::new(),
                idem
            )
            .unwrap_err(),
            CoreError::NotFound
        );
    }
    assert!(matches!(
        publish(
            &pic,
            canister,
            owner,
            &organization_id,
            "assessment-b",
            " ",
            Vec::new(),
            "publish-empty-reason"
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(matches!(
        publish(
            &pic,
            canister,
            owner,
            &organization_id,
            "assessment-b",
            "reason",
            vec!["e".to_owned(); 33],
            "publish-too-many-evidence"
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(matches!(
        publish(
            &pic,
            canister,
            owner,
            &organization_id,
            "assessment-b",
            "reason",
            vec!["e".repeat(121)],
            "publish-long-evidence"
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "materiality_assessment_created"
    ));
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "materiality_assessment_published"
    ));

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"ma-upgrade-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        get(&pic, canister, owner, &organization_id, "assessment-a").unwrap(),
        published
    );
    assert_eq!(
        create(&pic, canister, owner, input_a.clone(), "create-a").unwrap(),
        created_a
    );
    assert_eq!(
        publish(
            &pic,
            canister,
            owner,
            &organization_id,
            "assessment-a",
            "reviewed and approved for publication",
            vec!["matrix-review".to_owned()],
            "publish-a"
        )
        .unwrap(),
        published
    );
    assert_eq!(
        create(
            &pic,
            canister,
            owner,
            assessment_input(&organization_id, &location_b.id, "assessment-after-upgrade"),
            "create-after-upgrade",
        )
        .unwrap()
        .status,
        MaterialityAssessmentStatus::Draft
    );
    let after_upgrade = list(&pic, canister, owner, &organization_id, None, Some(10)).unwrap();
    assert_eq!(after_upgrade.entries.len(), 4);
    assert_eq!(after_upgrade.entries[0].assessment_key, "assessment-a");
    assert_eq!(
        after_upgrade.entries[1].assessment_key,
        "assessment-after-upgrade"
    );
    assert_eq!(after_upgrade.entries[2].assessment_key, "assessment-b");
    assert_eq!(after_upgrade.entries[3].assessment_key, "assessment-c");
}

#[test]
fn materiality_assessment_rejects_registered_agents() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"ma-agent-owner");
    let registered_agent = user(b"ma-registered-agent");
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
    let input = assessment_input(&organization_id, &location.id, "assessment-agent");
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
            "assessment-agent"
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
        publish(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            "assessment-agent",
            "denied",
            Vec::new(),
            "agent-publish"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get(&pic, canister, owner, &organization_id, "assessment-agent").unwrap(),
        created
    );
}
