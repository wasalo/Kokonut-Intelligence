//! Phase 8 T5 living-wage benchmark PocketIC acceptance. Disposable, no production.
use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_agent::{AgentCapability, AgentManifest, AgentResourceLimits, SchemaRef};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    AuditPage, CoreError, LivingWageBenchmark, LivingWageBenchmarkInput, LivingWageBenchmarkPage,
    LivingWageBenchmarkStatus, Membership, MembershipRole, Organization, Profile,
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
    format!("living-wage-{tag}")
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
fn benchmark_input(
    organization_id: &str,
    location_id: &str,
    benchmark_key: &str,
) -> LivingWageBenchmarkInput {
    LivingWageBenchmarkInput {
        organization_id: organization_id.to_owned(),
        benchmark_key: benchmark_key.to_owned(),
        location_id: location_id.to_owned(),
        benchmark_date: "2026-12-17".into(),
        country: "Kenya".into(),
        living_wage_hourly_usd: 250,
        minimum_wage_hourly_usd: Some(150),
        source: Some("synthetic-benchmark".into()),
    }
}
fn create(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: LivingWageBenchmarkInput,
    idem: &str,
) -> ApiResult<LivingWageBenchmark> {
    update::<ApiResult<LivingWageBenchmark>>(
        pic,
        canister,
        caller,
        "create_living_wage_benchmark",
        encode_args((input, key(idem))).unwrap(),
    )
}
#[allow(clippy::too_many_arguments)]
fn supersede(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    benchmark_key: &str,
    reason: &str,
    evidence_refs: Vec<String>,
    idem: &str,
) -> ApiResult<LivingWageBenchmark> {
    update::<ApiResult<LivingWageBenchmark>>(
        pic,
        canister,
        caller,
        "supersede_living_wage_benchmark",
        encode_args((
            organization_id.to_owned(),
            benchmark_key.to_owned(),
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
    benchmark_key: &str,
) -> ApiResult<LivingWageBenchmark> {
    query::<ApiResult<LivingWageBenchmark>>(
        pic,
        canister,
        caller,
        "get_living_wage_benchmark",
        encode_args((organization_id.to_owned(), benchmark_key.to_owned())).unwrap(),
    )
}
fn list(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after: Option<&str>,
    limit: Option<u16>,
) -> ApiResult<LivingWageBenchmarkPage> {
    query::<ApiResult<LivingWageBenchmarkPage>>(
        pic,
        canister,
        caller,
        "list_living_wage_benchmarks",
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
fn living_wage_benchmark_create_supersede_paging_isolation_and_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"lw-owner");
    let member = user(b"lw-member");
    let foreign = user(b"lw-foreign");
    let organization = org(&pic, canister, owner, "Kokonut Adelphi", "org-a");
    let organization_id = organization.id.clone();
    let location_a = location(&pic, canister, owner, &organization_id, "a");
    let location_b = location(&pic, canister, owner, &organization_id, "b");
    let location_c = location(&pic, canister, owner, &organization_id, "c");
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

    let input_a = benchmark_input(&organization_id, &location_a.id, "benchmark-a");
    let created_a = create(&pic, canister, owner, input_a.clone(), "create-a").unwrap();
    assert_eq!(created_a.organization_id, organization_id);
    assert_eq!(created_a.benchmark_key, "benchmark-a");
    assert_eq!(created_a.location_id, location_a.id);
    assert_eq!(created_a.benchmark_date, "2026-12-17");
    assert_eq!(created_a.country, "Kenya");
    assert_eq!(created_a.living_wage_hourly_usd, 250);
    assert_eq!(created_a.minimum_wage_hourly_usd, Some(150));
    assert_eq!(created_a.source.as_deref(), Some("synthetic-benchmark"));
    assert_eq!(created_a.status, LivingWageBenchmarkStatus::Active);
    assert_eq!(created_a.created_by, owner);
    assert!(created_a.created_at_ns > 0);
    assert_eq!(
        create(&pic, canister, owner, input_a.clone(), "create-a").unwrap(),
        created_a
    );
    let mut changed_create = input_a.clone();
    changed_create.living_wage_hourly_usd = 251;
    assert_eq!(
        create(&pic, canister, owner, changed_create, "create-a").unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        create(&pic, canister, owner, input_a.clone(), "create-a-dup").unwrap_err(),
        CoreError::AlreadyExists
    );
    assert_eq!(
        create(
            &pic,
            canister,
            owner,
            benchmark_input(&organization_id, &location_a.id, "benchmark-a2"),
            "create-a2"
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );

    let mut bad_country = benchmark_input(&organization_id, &location_b.id, "bad-country");
    bad_country.country = "x".repeat(101);
    assert!(matches!(
        create(&pic, canister, owner, bad_country, "bad-country").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_source = benchmark_input(&organization_id, &location_b.id, "bad-source");
    bad_source.source = Some("s".repeat(201));
    assert!(matches!(
        create(&pic, canister, owner, bad_source, "bad-source").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_date = benchmark_input(&organization_id, &location_b.id, "bad-date");
    bad_date.benchmark_date = "2026-1-1".into();
    assert!(matches!(
        create(&pic, canister, owner, bad_date, "bad-date").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_wage = benchmark_input(&organization_id, &location_b.id, "bad-wage");
    bad_wage.living_wage_hourly_usd = 0;
    assert_eq!(
        create(&pic, canister, owner, bad_wage, "bad-wage").unwrap_err(),
        CoreError::InvalidInput("living_wage_hourly_usd must be positive".to_owned())
    );
    let mut bad_minimum = benchmark_input(&organization_id, &location_b.id, "bad-minimum");
    bad_minimum.minimum_wage_hourly_usd = Some(-1);
    assert_eq!(
        create(&pic, canister, owner, bad_minimum, "bad-minimum").unwrap_err(),
        CoreError::InvalidInput("minimum_wage_hourly_usd must be positive".to_owned())
    );
    let mut bad_location = benchmark_input(&organization_id, &location_b.id, "bad-location");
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
            benchmark_input(&organization_id, &location_b.id, "member-create"),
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
            benchmark_input(&organization_id, &location_b.id, "foreign-create"),
            "foreign-create"
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let mut minimal = benchmark_input(&organization_id, &location_b.id, "benchmark-b");
    minimal.minimum_wage_hourly_usd = None;
    minimal.source = None;
    let created_b = create(&pic, canister, owner, minimal, "create-b").unwrap();
    assert_eq!(created_b.minimum_wage_hourly_usd, None);
    assert_eq!(created_b.source, None);
    let created_c = create(
        &pic,
        canister,
        owner,
        benchmark_input(&organization_id, &location_c.id, "benchmark-c"),
        "create-c",
    )
    .unwrap();
    assert_eq!(created_c.status, LivingWageBenchmarkStatus::Active);

    let page_one = list(&pic, canister, owner, &organization_id, None, Some(1)).unwrap();
    assert_eq!(page_one.entries.len(), 1);
    assert_eq!(page_one.entries[0].benchmark_key, "benchmark-a");
    assert_eq!(
        page_one.next_after_benchmark_key.as_deref(),
        Some("benchmark-a")
    );
    assert_eq!(page_one.scanned, 2);
    let page_two = list(
        &pic,
        canister,
        member,
        &organization_id,
        Some("benchmark-a"),
        Some(1),
    )
    .unwrap();
    assert_eq!(page_two.entries.len(), 1);
    assert_eq!(page_two.entries[0].benchmark_key, "benchmark-b");
    assert_eq!(
        page_two.next_after_benchmark_key.as_deref(),
        Some("benchmark-b")
    );
    let page_three = list(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("benchmark-b"),
        Some(1),
    )
    .unwrap();
    assert_eq!(page_three.entries.len(), 1);
    assert_eq!(page_three.entries[0].benchmark_key, "benchmark-c");
    assert_eq!(page_three.next_after_benchmark_key, None);
    assert!(!page_three.entries.is_empty());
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
        get(&pic, canister, owner, &organization_id, "benchmark-a").unwrap(),
        created_a
    );
    assert_eq!(
        get(&pic, canister, owner, &organization_id, "missing").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get(&pic, canister, foreign, &organization_id, "benchmark-a").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list(&pic, canister, foreign, &organization_id, None, None).unwrap_err(),
        CoreError::NotFound
    );

    let supersede_args = (
        organization_id.clone(),
        "benchmark-a".to_owned(),
        "superseded by newer benchmark".to_owned(),
        vec!["policy-doc".to_owned()],
    );
    let superseded = update::<ApiResult<LivingWageBenchmark>>(
        &pic,
        canister,
        owner,
        "supersede_living_wage_benchmark",
        encode_args((
            supersede_args.0.clone(),
            supersede_args.1.clone(),
            supersede_args.2.clone(),
            supersede_args.3.clone(),
            key("supersede-a"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(superseded.status, LivingWageBenchmarkStatus::Superseded);
    assert_eq!(superseded.benchmark_key, "benchmark-a");
    let replay_supersede = update::<ApiResult<LivingWageBenchmark>>(
        &pic,
        canister,
        owner,
        "supersede_living_wage_benchmark",
        encode_args((
            supersede_args.0.clone(),
            supersede_args.1.clone(),
            supersede_args.2.clone(),
            supersede_args.3.clone(),
            key("supersede-a"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(replay_supersede, superseded);
    assert_eq!(
        update::<ApiResult<LivingWageBenchmark>>(
            &pic,
            canister,
            owner,
            "supersede_living_wage_benchmark",
            encode_args((
                supersede_args.0.clone(),
                supersede_args.1.clone(),
                "changed reason".to_owned(),
                supersede_args.3.clone(),
                key("supersede-a"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<LivingWageBenchmark>>(
            &pic,
            canister,
            owner,
            "supersede_living_wage_benchmark",
            encode_args((
                supersede_args.0.clone(),
                supersede_args.1.clone(),
                supersede_args.2.clone(),
                vec!["other-doc".to_owned()],
                key("supersede-a"),
            ))
            .unwrap(),
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        supersede(
            &pic,
            canister,
            owner,
            &organization_id,
            "benchmark-a",
            "again",
            Vec::new(),
            "supersede-a-again"
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "living-wage benchmark transition from superseded to superseded is not allowed"
                .to_owned()
        )
    );
    assert_eq!(
        supersede(
            &pic,
            canister,
            member,
            &organization_id,
            "benchmark-b",
            "denied",
            Vec::new(),
            "supersede-member"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        supersede(
            &pic,
            canister,
            foreign,
            &organization_id,
            "benchmark-b",
            "denied",
            Vec::new(),
            "supersede-foreign"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert!(matches!(
        supersede(
            &pic,
            canister,
            owner,
            &organization_id,
            "benchmark-b",
            " ",
            Vec::new(),
            "supersede-empty-reason"
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(matches!(
        supersede(
            &pic,
            canister,
            owner,
            &organization_id,
            "benchmark-b",
            "reason",
            vec!["e".to_owned(); 33],
            "supersede-too-many-evidence"
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert!(matches!(
        supersede(
            &pic,
            canister,
            owner,
            &organization_id,
            "benchmark-b",
            "reason",
            vec!["e".repeat(121)],
            "supersede-long-evidence"
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let replacement = create(
        &pic,
        canister,
        owner,
        benchmark_input(&organization_id, &location_a.id, "benchmark-a-new"),
        "create-a-new",
    )
    .unwrap();
    assert_eq!(replacement.status, LivingWageBenchmarkStatus::Active);
    assert_eq!(
        create(
            &pic,
            canister,
            owner,
            benchmark_input(&organization_id, &location_a.id, "benchmark-a-other"),
            "create-a-other"
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );
    assert_eq!(
        get(&pic, canister, owner, &organization_id, "benchmark-a")
            .unwrap()
            .status,
        LivingWageBenchmarkStatus::Superseded
    );
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "living_wage_benchmark_created"
    ));
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "living_wage_benchmark_superseded"
    ));

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"lw-upgrade-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        get(&pic, canister, owner, &organization_id, "benchmark-a").unwrap(),
        superseded
    );
    assert_eq!(
        get(&pic, canister, owner, &organization_id, "benchmark-a-new").unwrap(),
        replacement
    );
    assert_eq!(
        create(&pic, canister, owner, input_a, "create-a").unwrap(),
        created_a
    );
    assert_eq!(
        supersede(
            &pic,
            canister,
            owner,
            &organization_id,
            "benchmark-a",
            "superseded by newer benchmark",
            vec!["policy-doc".to_owned()],
            "supersede-a"
        )
        .unwrap(),
        superseded
    );
    assert_eq!(
        create(
            &pic,
            canister,
            owner,
            benchmark_input(&organization_id, &location_a.id, "benchmark-after-upgrade"),
            "create-after-upgrade"
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );
    assert_eq!(
        supersede(
            &pic,
            canister,
            owner,
            &organization_id,
            "benchmark-a-new",
            "updated after upgrade",
            vec!["newer-doc".to_owned()],
            "supersede-a-new"
        )
        .unwrap()
        .status,
        LivingWageBenchmarkStatus::Superseded
    );
    let after_upgrade = list(&pic, canister, owner, &organization_id, None, Some(10)).unwrap();
    assert_eq!(after_upgrade.entries.len(), 4);
    assert_eq!(after_upgrade.entries[0].benchmark_key, "benchmark-a");
    assert_eq!(after_upgrade.entries[1].benchmark_key, "benchmark-a-new");
    assert_eq!(after_upgrade.entries[2].benchmark_key, "benchmark-b");
    assert_eq!(after_upgrade.entries[3].benchmark_key, "benchmark-c");
}

#[test]
fn living_wage_benchmark_rejects_registered_agents() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"lw-agent-owner");
    let registered_agent = user(b"lw-registered-agent");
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
    let input = benchmark_input(&organization_id, &location.id, "benchmark-agent");
    assert_eq!(
        create(&pic, canister, registered_agent, input, "agent-create").unwrap_err(),
        CoreError::NotFound
    );
    let created = create(
        &pic,
        canister,
        owner,
        benchmark_input(&organization_id, &location.id, "benchmark-owner"),
        "owner-create",
    )
    .unwrap();
    assert_eq!(
        get(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            "benchmark-owner"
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
        supersede(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            "benchmark-owner",
            "denied",
            Vec::new(),
            "agent-supersede"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get(&pic, canister, owner, &organization_id, "benchmark-owner").unwrap(),
        created
    );
}
