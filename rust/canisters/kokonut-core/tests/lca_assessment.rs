//! Phase 8 T5 LCA-assessment PocketIC acceptance. Disposable, no production.
use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_agent::{AgentCapability, AgentManifest, AgentResourceLimits, SchemaRef};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    AuditPage, CoreError, LcaAssessment, LcaAssessmentInput, LcaAssessmentPage,
    LcaAssessmentStatus, LcaLifecycleStage, Membership, MembershipRole, Organization, Profile,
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
    format!("lca-{tag}")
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
fn lca_input(organization_id: &str, location_id: &str, assessment_key: &str) -> LcaAssessmentInput {
    LcaAssessmentInput {
        organization_id: organization_id.to_owned(),
        assessment_key: assessment_key.to_owned(),
        location_id: location_id.to_owned(),
        crop_cycle_id: Some("cycle-1".into()),
        assessment_date: "2026-12-23".into(),
        lifecycle_stage: LcaLifecycleStage::InputProduction,
        input_type: "Synthetic fertilizer".into(),
        unit: "kg".into(),
        quantity_scaled: 1_234_500,
        carbon_footprint_kg_co2e_scaled: Some(9_876),
        water_footprint_liters_scaled: Some(2_500_000),
        energy_footprint_kwh_scaled: Some(700),
        waste_generated_kg_scaled: None,
        source_record_ids: vec!["source-1".into()],
    }
}
fn create(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: LcaAssessmentInput,
    idem: &str,
) -> ApiResult<LcaAssessment> {
    update::<ApiResult<LcaAssessment>>(
        pic,
        canister,
        caller,
        "create_lca_assessment",
        encode_args((input, key(idem))).unwrap(),
    )
}
#[allow(clippy::too_many_arguments)]
fn update_status(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    assessment_key: &str,
    new_status: LcaAssessmentStatus,
    reason: &str,
    evidence_refs: Vec<String>,
    idem: &str,
) -> ApiResult<LcaAssessment> {
    update::<ApiResult<LcaAssessment>>(
        pic,
        canister,
        caller,
        "update_lca_assessment_status",
        encode_args((
            organization_id.to_owned(),
            assessment_key.to_owned(),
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
    assessment_key: &str,
) -> ApiResult<LcaAssessment> {
    query::<ApiResult<LcaAssessment>>(
        pic,
        canister,
        caller,
        "get_lca_assessment",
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
) -> ApiResult<LcaAssessmentPage> {
    query::<ApiResult<LcaAssessmentPage>>(
        pic,
        canister,
        caller,
        "list_lca_assessments",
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
fn lca_assessment_create_status_paging_isolation_and_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"lca-owner");
    let member = user(b"lca-member");
    let foreign = user(b"lca-foreign");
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

    let input_a = lca_input(&organization_id, &location_a.id, "assessment-a");
    let created_a = create(&pic, canister, owner, input_a.clone(), "create-a").unwrap();
    assert_eq!(created_a.organization_id, organization_id);
    assert_eq!(created_a.assessment_key, "assessment-a");
    assert_eq!(created_a.location_id, location_a.id);
    assert_eq!(created_a.crop_cycle_id.as_deref(), Some("cycle-1"));
    assert_eq!(created_a.assessment_date, "2026-12-23");
    assert_eq!(
        created_a.lifecycle_stage,
        LcaLifecycleStage::InputProduction
    );
    assert_eq!(created_a.input_type, "Synthetic fertilizer");
    assert_eq!(created_a.unit, "kg");
    assert_eq!(created_a.quantity_scaled, 1_234_500);
    assert_eq!(created_a.carbon_footprint_kg_co2e_scaled, Some(9_876));
    assert_eq!(created_a.water_footprint_liters_scaled, Some(2_500_000));
    assert_eq!(created_a.energy_footprint_kwh_scaled, Some(700));
    assert_eq!(created_a.waste_generated_kg_scaled, None);
    assert_eq!(created_a.source_record_ids, vec!["source-1".to_owned()]);
    assert_eq!(created_a.status, LcaAssessmentStatus::Draft);
    assert_eq!(created_a.created_by, owner);
    assert!(created_a.created_at_ns > 0);
    assert_eq!(
        create(&pic, canister, owner, input_a.clone(), "create-a").unwrap(),
        created_a
    );
    let mut changed_create = input_a.clone();
    changed_create.quantity_scaled = 1_234_501;
    assert_eq!(
        create(&pic, canister, owner, changed_create, "create-a").unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        create(&pic, canister, owner, input_a.clone(), "create-a-dup").unwrap_err(),
        CoreError::AlreadyExists
    );

    let mut bad_input = lca_input(&organization_id, &location_b.id, "bad-input");
    bad_input.input_type = "x".repeat(201);
    assert!(matches!(
        create(&pic, canister, owner, bad_input, "bad-input-type").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut blank_input = lca_input(&organization_id, &location_b.id, "blank-input");
    blank_input.input_type = " ".into();
    assert!(matches!(
        create(&pic, canister, owner, blank_input, "blank-input-type").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_unit = lca_input(&organization_id, &location_b.id, "bad-unit");
    bad_unit.unit = "x".repeat(51);
    assert!(matches!(
        create(&pic, canister, owner, bad_unit, "bad-unit").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_date = lca_input(&organization_id, &location_b.id, "bad-date");
    bad_date.assessment_date = "2026-1-1".into();
    assert!(matches!(
        create(&pic, canister, owner, bad_date, "bad-date").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_quantity = lca_input(&organization_id, &location_b.id, "bad-quantity");
    bad_quantity.quantity_scaled = 1_000_000_000_000;
    assert_eq!(
        create(&pic, canister, owner, bad_quantity, "bad-quantity").unwrap_err(),
        CoreError::InvalidInput("quantity_scaled must be between 0 and 999999999999".to_owned())
    );
    for (field, setter) in [
        (
            "carbon_footprint_kg_co2e_scaled",
            (|input: &mut LcaAssessmentInput| {
                input.carbon_footprint_kg_co2e_scaled = Some(1_000_000_000_000);
            }) as fn(&mut LcaAssessmentInput),
        ),
        ("water_footprint_liters_scaled", |input| {
            input.water_footprint_liters_scaled = Some(1_000_000_000_000);
        }),
        ("energy_footprint_kwh_scaled", |input| {
            input.energy_footprint_kwh_scaled = Some(1_000_000_000_000);
        }),
        ("waste_generated_kg_scaled", |input| {
            input.waste_generated_kg_scaled = Some(1_000_000_000_000);
        }),
    ] {
        let mut bad = lca_input(&organization_id, &location_b.id, "bad-footprint");
        setter(&mut bad);
        assert_eq!(
            create(&pic, canister, owner, bad, &format!("bad-{field}")).unwrap_err(),
            CoreError::InvalidInput(format!("{field} must be between 0 and 999999999999"))
        );
    }
    let mut bad_refs = lca_input(&organization_id, &location_b.id, "bad-refs");
    bad_refs.source_record_ids = vec!["s".into(); 33];
    assert_eq!(
        create(&pic, canister, owner, bad_refs, "bad-refs").unwrap_err(),
        CoreError::InvalidInput("too many source_record_ids".to_owned())
    );
    let mut long_ref = lca_input(&organization_id, &location_b.id, "long-ref");
    long_ref.source_record_ids = vec!["s".repeat(121)];
    assert!(matches!(
        create(&pic, canister, owner, long_ref, "long-ref").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_crop_cycle = lca_input(&organization_id, &location_b.id, "bad-crop-cycle");
    bad_crop_cycle.crop_cycle_id = Some(" ".into());
    assert!(matches!(
        create(&pic, canister, owner, bad_crop_cycle, "bad-crop-cycle").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_location = lca_input(&organization_id, &location_b.id, "bad-location");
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
            lca_input(&organization_id, &location_b.id, "member-create"),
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
            lca_input(&organization_id, &location_b.id, "foreign-create"),
            "foreign-create"
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let mut second = lca_input(&organization_id, &location_a.id, "assessment-b");
    second.crop_cycle_id = None;
    second.lifecycle_stage = LcaLifecycleStage::Cultivation;
    second.unit = "hectares".into();
    second.quantity_scaled = 0;
    second.carbon_footprint_kg_co2e_scaled = None;
    second.water_footprint_liters_scaled = None;
    second.energy_footprint_kwh_scaled = None;
    second.waste_generated_kg_scaled = Some(0);
    second.source_record_ids = Vec::new();
    let created_b = create(&pic, canister, owner, second, "create-b").unwrap();
    assert_eq!(created_b.crop_cycle_id, None);
    assert_eq!(created_b.quantity_scaled, 0);
    assert_eq!(created_b.waste_generated_kg_scaled, Some(0));
    assert_eq!(created_b.status, LcaAssessmentStatus::Draft);
    let mut third = lca_input(&organization_id, &location_b.id, "assessment-c");
    third.lifecycle_stage = LcaLifecycleStage::Transport;
    let created_c = create(&pic, canister, owner, third, "create-c").unwrap();
    assert_eq!(created_c.lifecycle_stage, LcaLifecycleStage::Transport);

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

    let verified = update_status(
        &pic,
        canister,
        owner,
        &organization_id,
        "assessment-a",
        LcaAssessmentStatus::Verified,
        "independently checked against LCA evidence",
        vec!["lca-review".into()],
        "verify-a",
    )
    .unwrap();
    assert_eq!(verified.status, LcaAssessmentStatus::Verified);
    assert_eq!(verified.quantity_scaled, 1_234_500);
    assert_eq!(
        update_status(
            &pic,
            canister,
            owner,
            &organization_id,
            "assessment-a",
            LcaAssessmentStatus::Verified,
            "independently checked against LCA evidence",
            vec!["lca-review".into()],
            "verify-a",
        )
        .unwrap(),
        verified
    );
    assert_eq!(
        update_status(
            &pic,
            canister,
            owner,
            &organization_id,
            "assessment-a",
            LcaAssessmentStatus::Published,
            "independently checked against LCA evidence",
            vec!["lca-review".into()],
            "verify-a",
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update_status(
            &pic,
            canister,
            owner,
            &organization_id,
            "assessment-b",
            LcaAssessmentStatus::Published,
            "trying to skip verified",
            Vec::new(),
            "skip-b",
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "lca assessment transition from draft to published is not allowed".to_owned()
        )
    );
    assert_eq!(
        update_status(
            &pic,
            canister,
            owner,
            &organization_id,
            "assessment-a",
            LcaAssessmentStatus::Draft,
            "trying backward",
            Vec::new(),
            "backward-a",
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "lca assessment transition from verified to draft is not allowed".to_owned()
        )
    );
    let published = update_status(
        &pic,
        canister,
        owner,
        &organization_id,
        "assessment-a",
        LcaAssessmentStatus::Published,
        "reviewed and approved for publication",
        vec!["lca-publish-review".into()],
        "publish-a",
    )
    .unwrap();
    assert_eq!(published.status, LcaAssessmentStatus::Published);
    assert_eq!(published.assessment_key, "assessment-a");
    assert_eq!(
        update_status(
            &pic,
            canister,
            owner,
            &organization_id,
            "assessment-a",
            LcaAssessmentStatus::Published,
            "again",
            Vec::new(),
            "publish-a-again",
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "lca assessment transition from published to published is not allowed".to_owned()
        )
    );
    for (caller, idem) in [(member, "update-member"), (foreign, "update-foreign")] {
        assert_eq!(
            update_status(
                &pic,
                canister,
                caller,
                &organization_id,
                "assessment-b",
                LcaAssessmentStatus::Verified,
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
            "assessment-b",
            LcaAssessmentStatus::Verified,
            " ",
            Vec::new(),
            "empty-reason",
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
            "assessment-b",
            LcaAssessmentStatus::Verified,
            "reason",
            vec!["e".to_owned(); 33],
            "too-many-evidence",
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
            "assessment-b",
            LcaAssessmentStatus::Verified,
            "reason",
            vec!["e".repeat(121)],
            "long-evidence",
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "lca_assessment_created"
    ));
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "lca_assessment_status_updated"
    ));

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"lca-upgrade-controller");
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
        update_status(
            &pic,
            canister,
            owner,
            &organization_id,
            "assessment-a",
            LcaAssessmentStatus::Published,
            "reviewed and approved for publication",
            vec!["lca-publish-review".into()],
            "publish-a",
        )
        .unwrap(),
        published
    );
    assert_eq!(
        create(
            &pic,
            canister,
            owner,
            lca_input(&organization_id, &location_b.id, "assessment-after-upgrade"),
            "create-after-upgrade",
        )
        .unwrap()
        .status,
        LcaAssessmentStatus::Draft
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
fn lca_assessment_rejects_registered_agents() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"lca-agent-owner");
    let registered_agent = user(b"lca-registered-agent");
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
    let input = lca_input(&organization_id, &location.id, "assessment-agent");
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
        update_status(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            "assessment-agent",
            LcaAssessmentStatus::Verified,
            "denied",
            Vec::new(),
            "agent-update"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get(&pic, canister, owner, &organization_id, "assessment-agent").unwrap(),
        created
    );
}
