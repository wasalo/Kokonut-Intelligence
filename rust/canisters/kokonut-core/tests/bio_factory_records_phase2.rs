//! Phase 8 OD-03 bio-factory source records phase 2 PocketIC acceptance. Disposable, no production.
use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_agent::{AgentCapability, AgentManifest, AgentResourceLimits, SchemaRef};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    AuditPage, BioFactoryDistribution, BioFactoryDistributionInput, BioFactoryDistributionPage,
    BioFactoryQualityTest, BioFactoryQualityTestInput, BioFactoryQualityTestPage,
    BioQualityTestResult, BioRecipientType, CoreError, Membership, MembershipRole, Organization,
    Profile,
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
    format!("bio-factory-p2-{tag}")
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
        name: format!("Bio Factory {tag}"),
        slug: format!("bio-factory-p2-{tag}-{organization_id}"),
        country: "Brazil".into(),
        region: "South America".into(),
        sub_region: None,
        timezone: "America/Sao_Paulo".into(),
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
fn distribution_input(
    organization_id: &str,
    distribution_key: &str,
    location_id: Option<&str>,
) -> BioFactoryDistributionInput {
    BioFactoryDistributionInput {
        organization_id: organization_id.to_owned(),
        distribution_key: distribution_key.to_owned(),
        location_id: location_id.map(str::to_owned),
        recipient_ref: Some("recipient-ref-1".into()),
        recipient_type: BioRecipientType::Cooperative,
        evidence_refs: vec!["distribution-evidence".into()],
    }
}
fn create_distribution(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: BioFactoryDistributionInput,
    idem: &str,
) -> ApiResult<BioFactoryDistribution> {
    update::<ApiResult<BioFactoryDistribution>>(
        pic,
        canister,
        caller,
        "create_bio_factory_distribution",
        encode_args((input, key(idem))).unwrap(),
    )
}
fn get_distribution(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    distribution_key: &str,
) -> ApiResult<BioFactoryDistribution> {
    query::<ApiResult<BioFactoryDistribution>>(
        pic,
        canister,
        caller,
        "get_bio_factory_distribution",
        encode_args((organization_id.to_owned(), distribution_key.to_owned())).unwrap(),
    )
}
fn list_distributions(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after: Option<&str>,
    limit: Option<u16>,
) -> ApiResult<BioFactoryDistributionPage> {
    query::<ApiResult<BioFactoryDistributionPage>>(
        pic,
        canister,
        caller,
        "list_bio_factory_distributions",
        encode_args((organization_id.to_owned(), after.map(str::to_owned), limit)).unwrap(),
    )
}
fn quality_input(
    organization_id: &str,
    test_key: &str,
    location_id: Option<&str>,
) -> BioFactoryQualityTestInput {
    BioFactoryQualityTestInput {
        organization_id: organization_id.to_owned(),
        test_key: test_key.to_owned(),
        location_id: location_id.map(str::to_owned),
        pass_fail: BioQualityTestResult::Pass,
        evidence_refs: vec!["test-evidence".into()],
    }
}
fn create_quality(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: BioFactoryQualityTestInput,
    idem: &str,
) -> ApiResult<BioFactoryQualityTest> {
    update::<ApiResult<BioFactoryQualityTest>>(
        pic,
        canister,
        caller,
        "create_bio_factory_quality_test",
        encode_args((input, key(idem))).unwrap(),
    )
}
fn get_quality(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    test_key: &str,
) -> ApiResult<BioFactoryQualityTest> {
    query::<ApiResult<BioFactoryQualityTest>>(
        pic,
        canister,
        caller,
        "get_bio_factory_quality_test",
        encode_args((organization_id.to_owned(), test_key.to_owned())).unwrap(),
    )
}
fn list_quality(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after: Option<&str>,
    limit: Option<u16>,
) -> ApiResult<BioFactoryQualityTestPage> {
    query::<ApiResult<BioFactoryQualityTestPage>>(
        pic,
        canister,
        caller,
        "list_bio_factory_quality_tests",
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
fn bio_factory_distribution_and_quality_test_create_get_list_isolation_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"bio-p2-owner");
    let member = user(b"bio-p2-member");
    let foreign = user(b"bio-p2-foreign");
    let organization = org(&pic, canister, owner, "Kokonut Adelphi", "org-a");
    let organization_id = organization.id.clone();
    let foreign_organization = org(&pic, canister, foreign, "Foreign", "org-b");
    let foreign_organization_id = foreign_organization.id.clone();
    let owner_location = location(&pic, canister, owner, &organization_id, "a");
    let foreign_location = location(&pic, canister, foreign, &foreign_organization_id, "foreign");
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

    let distribution_a_input =
        distribution_input(&organization_id, "distribution-a", Some(&owner_location.id));
    let distribution_a = create_distribution(
        &pic,
        canister,
        owner,
        distribution_a_input.clone(),
        "distribution-a",
    )
    .unwrap();
    assert_eq!(distribution_a.organization_id, organization_id);
    assert_eq!(distribution_a.distribution_key, "distribution-a");
    assert_eq!(
        distribution_a.location_id.as_deref(),
        Some(owner_location.id.as_str())
    );
    assert_eq!(
        distribution_a.recipient_ref.as_deref(),
        Some("recipient-ref-1")
    );
    assert_eq!(distribution_a.recipient_type, BioRecipientType::Cooperative);
    assert_eq!(
        distribution_a.evidence_refs,
        vec!["distribution-evidence".to_owned()]
    );
    assert_eq!(
        create_distribution(
            &pic,
            canister,
            owner,
            distribution_a_input.clone(),
            "distribution-a"
        )
        .unwrap(),
        distribution_a
    );
    let mut changed_distribution = distribution_a_input.clone();
    changed_distribution.recipient_ref = Some("other-ref".into());
    assert_eq!(
        create_distribution(
            &pic,
            canister,
            owner,
            changed_distribution,
            "distribution-a"
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        create_distribution(
            &pic,
            canister,
            owner,
            distribution_a_input.clone(),
            "distribution-a-dup"
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );
    let mut bad_recipient_ref = distribution_input(&organization_id, "bad-recipient", None);
    bad_recipient_ref.recipient_ref = Some("r".repeat(121));
    assert!(matches!(
        create_distribution(&pic, canister, owner, bad_recipient_ref, "bad-recipient").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut empty_recipient_ref = distribution_input(&organization_id, "empty-recipient", None);
    empty_recipient_ref.recipient_ref = Some(" ".into());
    assert!(matches!(
        create_distribution(
            &pic,
            canister,
            owner,
            empty_recipient_ref,
            "empty-recipient"
        )
        .unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_distribution_location = distribution_input(&organization_id, "bad-location", None);
    bad_distribution_location.location_id = Some("missing-location".into());
    assert_eq!(
        create_distribution(
            &pic,
            canister,
            owner,
            bad_distribution_location,
            "bad-distribution-location"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let mut foreign_distribution_location =
        distribution_input(&organization_id, "foreign-location", None);
    foreign_distribution_location.location_id = Some(foreign_location.id.clone());
    assert_eq!(
        create_distribution(
            &pic,
            canister,
            owner,
            foreign_distribution_location,
            "foreign-distribution-location"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create_distribution(
            &pic,
            canister,
            member,
            distribution_input(&organization_id, "member-distribution", None),
            "member-distribution"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create_distribution(
            &pic,
            canister,
            foreign,
            distribution_input(&organization_id, "foreign-distribution", None),
            "foreign-distribution"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let mut minimal_distribution = distribution_input(&organization_id, "distribution-b", None);
    minimal_distribution.recipient_ref = None;
    minimal_distribution.recipient_type = BioRecipientType::Other;
    let distribution_b = create_distribution(
        &pic,
        canister,
        owner,
        minimal_distribution,
        "distribution-b",
    )
    .unwrap();
    assert_eq!(distribution_b.recipient_ref, None);
    assert_eq!(distribution_b.recipient_type, BioRecipientType::Other);
    let mut distribution_c_input = distribution_input(&organization_id, "distribution-c", None);
    distribution_c_input.recipient_type = BioRecipientType::FarmInternal;
    let distribution_c = create_distribution(
        &pic,
        canister,
        owner,
        distribution_c_input,
        "distribution-c",
    )
    .unwrap();
    assert_eq!(
        distribution_c.recipient_type,
        BioRecipientType::FarmInternal
    );

    let distribution_page_one =
        list_distributions(&pic, canister, owner, &organization_id, None, Some(1)).unwrap();
    assert_eq!(distribution_page_one.entries.len(), 1);
    assert_eq!(
        distribution_page_one.entries[0].distribution_key,
        "distribution-a"
    );
    assert_eq!(
        distribution_page_one.next_after_distribution_key.as_deref(),
        Some("distribution-a")
    );
    assert_eq!(distribution_page_one.scanned, 2);
    let distribution_page_two = list_distributions(
        &pic,
        canister,
        member,
        &organization_id,
        Some("distribution-a"),
        Some(1),
    )
    .unwrap();
    assert_eq!(
        distribution_page_two.entries[0].distribution_key,
        "distribution-b"
    );
    assert_eq!(
        distribution_page_two.next_after_distribution_key.as_deref(),
        Some("distribution-b")
    );
    let distribution_page_three = list_distributions(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("distribution-b"),
        Some(1),
    )
    .unwrap();
    assert_eq!(
        distribution_page_three.entries[0].distribution_key,
        "distribution-c"
    );
    assert_eq!(distribution_page_three.next_after_distribution_key, None);
    assert!(matches!(
        list_distributions(&pic, canister, owner, &organization_id, None, Some(0)).unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert_eq!(
        get_distribution(&pic, canister, owner, &organization_id, "distribution-a").unwrap(),
        distribution_a
    );
    assert_eq!(
        get_distribution(&pic, canister, owner, &organization_id, "missing").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_distribution(&pic, canister, foreign, &organization_id, "distribution-a").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_distributions(&pic, canister, foreign, &organization_id, None, None).unwrap_err(),
        CoreError::NotFound
    );

    let test_a_input = quality_input(&organization_id, "test-a", Some(&owner_location.id));
    let test_a = create_quality(&pic, canister, owner, test_a_input.clone(), "test-a").unwrap();
    assert_eq!(test_a.organization_id, organization_id);
    assert_eq!(test_a.test_key, "test-a");
    assert_eq!(
        test_a.location_id.as_deref(),
        Some(owner_location.id.as_str())
    );
    assert_eq!(test_a.pass_fail, BioQualityTestResult::Pass);
    assert_eq!(test_a.evidence_refs, vec!["test-evidence".to_owned()]);
    assert_eq!(
        create_quality(&pic, canister, owner, test_a_input.clone(), "test-a").unwrap(),
        test_a
    );
    let mut changed_test = test_a_input.clone();
    changed_test.pass_fail = BioQualityTestResult::Fail;
    assert_eq!(
        create_quality(&pic, canister, owner, changed_test, "test-a").unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        create_quality(&pic, canister, owner, test_a_input.clone(), "test-a-dup").unwrap_err(),
        CoreError::AlreadyExists
    );
    let mut bad_test_location = quality_input(&organization_id, "test-bad-loc", None);
    bad_test_location.location_id = Some("missing-location".into());
    assert_eq!(
        create_quality(&pic, canister, owner, bad_test_location, "bad-test-loc").unwrap_err(),
        CoreError::NotFound
    );
    let mut foreign_test_location = quality_input(&organization_id, "test-foreign-loc", None);
    foreign_test_location.location_id = Some(foreign_location.id.clone());
    assert_eq!(
        create_quality(
            &pic,
            canister,
            owner,
            foreign_test_location,
            "foreign-test-loc"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create_quality(
            &pic,
            canister,
            member,
            quality_input(&organization_id, "test-member", None),
            "member-test"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create_quality(
            &pic,
            canister,
            foreign,
            quality_input(&organization_id, "test-foreign", None),
            "foreign-test"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let mut test_b_input = quality_input(&organization_id, "test-b", None);
    test_b_input.pass_fail = BioQualityTestResult::Fail;
    let test_b = create_quality(&pic, canister, owner, test_b_input, "test-b").unwrap();
    assert_eq!(test_b.pass_fail, BioQualityTestResult::Fail);
    let mut test_c_input = quality_input(&organization_id, "test-c", None);
    test_c_input.pass_fail = BioQualityTestResult::Marginal;
    let test_c = create_quality(&pic, canister, owner, test_c_input, "test-c").unwrap();
    assert_eq!(test_c.pass_fail, BioQualityTestResult::Marginal);
    let mut test_d_input = quality_input(&organization_id, "test-d", None);
    test_d_input.pass_fail = BioQualityTestResult::Pending;
    let test_d = create_quality(&pic, canister, owner, test_d_input, "test-d").unwrap();
    assert_eq!(test_d.pass_fail, BioQualityTestResult::Pending);

    let test_page_one =
        list_quality(&pic, canister, owner, &organization_id, None, Some(1)).unwrap();
    assert_eq!(test_page_one.entries.len(), 1);
    assert_eq!(test_page_one.entries[0].test_key, "test-a");
    assert_eq!(test_page_one.next_after_test_key.as_deref(), Some("test-a"));
    assert_eq!(test_page_one.scanned, 2);
    let test_page_two = list_quality(
        &pic,
        canister,
        member,
        &organization_id,
        Some("test-a"),
        Some(1),
    )
    .unwrap();
    assert_eq!(test_page_two.entries[0].test_key, "test-b");
    assert_eq!(test_page_two.next_after_test_key.as_deref(), Some("test-b"));
    let test_page_three = list_quality(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("test-b"),
        Some(2),
    )
    .unwrap();
    assert_eq!(test_page_three.entries.len(), 2);
    assert_eq!(test_page_three.entries[0].test_key, "test-c");
    assert_eq!(test_page_three.entries[1].test_key, "test-d");
    assert_eq!(test_page_three.next_after_test_key, None);
    assert!(matches!(
        list_quality(&pic, canister, owner, &organization_id, None, Some(0)).unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert_eq!(
        get_quality(&pic, canister, owner, &organization_id, "test-a").unwrap(),
        test_a
    );
    assert_eq!(
        get_quality(&pic, canister, owner, &organization_id, "missing").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_quality(&pic, canister, foreign, &organization_id, "test-a").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_quality(&pic, canister, foreign, &organization_id, None, None).unwrap_err(),
        CoreError::NotFound
    );
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "bio_factory_distribution_created"
    ));
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "bio_factory_quality_test_created"
    ));

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"bio-p2-upgrade-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        get_distribution(&pic, canister, owner, &organization_id, "distribution-a").unwrap(),
        distribution_a
    );
    assert_eq!(
        get_quality(&pic, canister, owner, &organization_id, "test-a").unwrap(),
        test_a
    );
    assert_eq!(
        create_distribution(
            &pic,
            canister,
            owner,
            distribution_a_input,
            "distribution-a"
        )
        .unwrap(),
        distribution_a
    );
    assert_eq!(
        create_quality(&pic, canister, owner, test_a_input, "test-a").unwrap(),
        test_a
    );
    assert_eq!(
        create_distribution(
            &pic,
            canister,
            owner,
            distribution_input(&organization_id, "distribution-after", None),
            "distribution-after"
        )
        .unwrap()
        .distribution_key,
        "distribution-after"
    );
}

#[test]
fn bio_factory_phase2_records_reject_registered_agents() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"bio-p2-agent-owner");
    let registered_agent = user(b"bio-p2-registered-agent");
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
    let distribution = create_distribution(
        &pic,
        canister,
        owner,
        distribution_input(&organization_id, "distribution-owner", None),
        "owner-distribution",
    )
    .unwrap();
    let quality = create_quality(
        &pic,
        canister,
        owner,
        quality_input(&organization_id, "test-owner", None),
        "owner-test",
    )
    .unwrap();
    assert_eq!(
        create_distribution(
            &pic,
            canister,
            registered_agent,
            distribution_input(&organization_id, "distribution-agent", None),
            "agent-distribution"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_distribution(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            "distribution-owner"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_distributions(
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
        create_quality(
            &pic,
            canister,
            registered_agent,
            quality_input(&organization_id, "test-agent", None),
            "agent-test"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_quality(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            "test-owner"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_quality(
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
        get_distribution(
            &pic,
            canister,
            owner,
            &organization_id,
            "distribution-owner"
        )
        .unwrap(),
        distribution
    );
    assert_eq!(
        get_quality(&pic, canister, owner, &organization_id, "test-owner").unwrap(),
        quality
    );
}
