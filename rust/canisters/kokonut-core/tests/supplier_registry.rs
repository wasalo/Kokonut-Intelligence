//! Phase 8 OD-09 procurement supplier slice PocketIC acceptance. Disposable, no production.
use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_agent::{AgentCapability, AgentManifest, AgentResourceLimits, SchemaRef};
use kokonut_core::{
    AuditPage, CoreError, Membership, MembershipRole, Organization, Profile, SupplierProfile,
    SupplierProfileInput, SupplierProfilePage, SupplierQualityAssessment,
    SupplierQualityAssessmentInput, SupplierQualityAssessmentPage, SupplierStatus,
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
    format!("supplier-slice-{tag}")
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
fn supplier_input(organization_id: &str, supplier_key: &str) -> SupplierProfileInput {
    SupplierProfileInput {
        organization_id: organization_id.to_owned(),
        supplier_key: supplier_key.to_owned(),
        name: "Acme Supplies".into(),
        supplier_type: Some("cooperative".into()),
        product_categories: vec!["seed".into(), "fertilizer".into()],
        quality_rating: Some(7_500),
        reliability_score: Some(8_000),
        delivery_lead_time_days: Some(5),
        payment_terms: Some("net30".into()),
        status: Some(SupplierStatus::Suspended),
    }
}
fn create_supplier(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: SupplierProfileInput,
    idem: &str,
) -> ApiResult<SupplierProfile> {
    update::<ApiResult<SupplierProfile>>(
        pic,
        canister,
        caller,
        "create_supplier_profile",
        encode_args((input, key(idem))).unwrap(),
    )
}
fn get_supplier(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    supplier_key: &str,
) -> ApiResult<SupplierProfile> {
    query::<ApiResult<SupplierProfile>>(
        pic,
        canister,
        caller,
        "get_supplier_profile",
        encode_args((organization_id.to_owned(), supplier_key.to_owned())).unwrap(),
    )
}
fn list_suppliers(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after: Option<&str>,
    limit: Option<u16>,
) -> ApiResult<SupplierProfilePage> {
    query::<ApiResult<SupplierProfilePage>>(
        pic,
        canister,
        caller,
        "list_supplier_profiles",
        encode_args((organization_id.to_owned(), after.map(str::to_owned), limit)).unwrap(),
    )
}
fn assessment_input(
    organization_id: &str,
    supplier_key: &str,
    assessment_key: &str,
) -> SupplierQualityAssessmentInput {
    SupplierQualityAssessmentInput {
        organization_id: organization_id.to_owned(),
        assessment_key: assessment_key.to_owned(),
        supplier_key: supplier_key.to_owned(),
        assessment_date: "2026-12-17".into(),
        delivery_timeliness_score: Some(8_000),
        product_quality_score: Some(7_500),
        pricing_fairness_score: Some(9_000),
        communication_score: Some(7_000),
        overall_score: Some(8_500),
        notes: Some("Quarterly review".into()),
    }
}
fn create_assessment(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: SupplierQualityAssessmentInput,
    idem: &str,
) -> ApiResult<SupplierQualityAssessment> {
    update::<ApiResult<SupplierQualityAssessment>>(
        pic,
        canister,
        caller,
        "create_supplier_quality_assessment",
        encode_args((input, key(idem))).unwrap(),
    )
}
fn get_assessment(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    assessment_key: &str,
) -> ApiResult<SupplierQualityAssessment> {
    query::<ApiResult<SupplierQualityAssessment>>(
        pic,
        canister,
        caller,
        "get_supplier_quality_assessment",
        encode_args((organization_id.to_owned(), assessment_key.to_owned())).unwrap(),
    )
}
fn list_assessments(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    supplier_key: Option<&str>,
    after: Option<&str>,
    limit: Option<u16>,
) -> ApiResult<SupplierQualityAssessmentPage> {
    query::<ApiResult<SupplierQualityAssessmentPage>>(
        pic,
        canister,
        caller,
        "list_supplier_quality_assessments",
        encode_args((
            organization_id.to_owned(),
            supplier_key.map(str::to_owned),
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
fn supplier_profiles_and_quality_assessments_create_list_validation_isolation_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"supplier-owner");
    let member = user(b"supplier-member");
    let foreign = user(b"supplier-foreign");
    let organization = org(&pic, canister, owner, "Kokonut Adelphi", "org-a");
    let organization_id = organization.id.clone();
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

    let input_a = supplier_input(&organization_id, "supplier-a");
    let created_a = create_supplier(&pic, canister, owner, input_a.clone(), "supplier-a").unwrap();
    assert_eq!(created_a.organization_id, organization_id);
    assert_eq!(created_a.supplier_key, "supplier-a");
    assert_eq!(created_a.name, "Acme Supplies");
    assert_eq!(created_a.supplier_type.as_deref(), Some("cooperative"));
    assert_eq!(
        created_a.product_categories,
        vec!["seed".to_owned(), "fertilizer".to_owned()]
    );
    assert_eq!(created_a.quality_rating, 7_500);
    assert_eq!(created_a.reliability_score, 8_000);
    assert_eq!(created_a.delivery_lead_time_days, 5);
    assert_eq!(created_a.payment_terms.as_deref(), Some("net30"));
    assert_eq!(created_a.status, SupplierStatus::Suspended);
    assert_eq!(
        create_supplier(&pic, canister, owner, input_a.clone(), "supplier-a").unwrap(),
        created_a
    );
    let mut changed_supplier = input_a.clone();
    changed_supplier.name = "Changed".into();
    assert_eq!(
        create_supplier(&pic, canister, owner, changed_supplier, "supplier-a").unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        create_supplier(&pic, canister, owner, input_a.clone(), "supplier-a-dup").unwrap_err(),
        CoreError::AlreadyExists
    );

    let mut defaults = supplier_input(&organization_id, "supplier-b");
    defaults.name = "Defaults Supplier".into();
    defaults.supplier_type = None;
    defaults.product_categories = Vec::new();
    defaults.quality_rating = None;
    defaults.reliability_score = None;
    defaults.delivery_lead_time_days = None;
    defaults.payment_terms = None;
    defaults.status = None;
    let created_b = create_supplier(&pic, canister, owner, defaults, "supplier-b").unwrap();
    assert_eq!(created_b.supplier_type, None);
    assert!(created_b.product_categories.is_empty());
    assert_eq!(created_b.quality_rating, 5_000);
    assert_eq!(created_b.reliability_score, 5_000);
    assert_eq!(created_b.delivery_lead_time_days, 7);
    assert_eq!(created_b.payment_terms, None);
    assert_eq!(created_b.status, SupplierStatus::Active);

    let mut boundary = supplier_input(&organization_id, "supplier-c");
    boundary.name = "Boundary Supplier".into();
    boundary.quality_rating = Some(10_000);
    boundary.reliability_score = Some(0);
    boundary.status = Some(SupplierStatus::Blacklisted);
    let created_c = create_supplier(&pic, canister, owner, boundary, "supplier-c").unwrap();
    assert_eq!(created_c.quality_rating, 10_000);
    assert_eq!(created_c.reliability_score, 0);
    assert_eq!(created_c.status, SupplierStatus::Blacklisted);

    let mut bad_name = supplier_input(&organization_id, "bad-name");
    bad_name.name = "x".repeat(256);
    assert!(matches!(
        create_supplier(&pic, canister, owner, bad_name, "bad-name").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_type = supplier_input(&organization_id, "bad-type");
    bad_type.supplier_type = Some("t".repeat(101));
    assert!(matches!(
        create_supplier(&pic, canister, owner, bad_type, "bad-type").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_terms = supplier_input(&organization_id, "bad-terms");
    bad_terms.payment_terms = Some("p".repeat(101));
    assert!(matches!(
        create_supplier(&pic, canister, owner, bad_terms, "bad-terms").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_categories = supplier_input(&organization_id, "bad-categories");
    bad_categories.product_categories = vec!["category".to_owned(); 33];
    assert!(matches!(
        create_supplier(&pic, canister, owner, bad_categories, "bad-categories").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut long_category = supplier_input(&organization_id, "long-category");
    long_category.product_categories = vec!["c".repeat(121)];
    assert!(matches!(
        create_supplier(&pic, canister, owner, long_category, "long-category").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut empty_category = supplier_input(&organization_id, "empty-category");
    empty_category.product_categories = vec![" ".to_owned()];
    assert!(matches!(
        create_supplier(&pic, canister, owner, empty_category, "empty-category").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_quality = supplier_input(&organization_id, "bad-quality");
    bad_quality.quality_rating = Some(10_001);
    assert!(matches!(
        create_supplier(&pic, canister, owner, bad_quality, "bad-quality").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_reliability = supplier_input(&organization_id, "bad-reliability");
    bad_reliability.reliability_score = Some(10_001);
    assert!(matches!(
        create_supplier(&pic, canister, owner, bad_reliability, "bad-reliability").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert_eq!(
        create_supplier(
            &pic,
            canister,
            member,
            supplier_input(&organization_id, "member-supplier"),
            "member-supplier"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create_supplier(
            &pic,
            canister,
            foreign,
            supplier_input(&organization_id, "foreign-supplier"),
            "foreign-supplier"
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let supplier_page_one =
        list_suppliers(&pic, canister, owner, &organization_id, None, Some(1)).unwrap();
    assert_eq!(supplier_page_one.entries.len(), 1);
    assert_eq!(supplier_page_one.entries[0].supplier_key, "supplier-a");
    assert_eq!(
        supplier_page_one.next_after_supplier_key.as_deref(),
        Some("supplier-a")
    );
    assert_eq!(supplier_page_one.scanned, 2);
    let supplier_page_two = list_suppliers(
        &pic,
        canister,
        member,
        &organization_id,
        Some("supplier-a"),
        Some(1),
    )
    .unwrap();
    assert_eq!(supplier_page_two.entries.len(), 1);
    assert_eq!(supplier_page_two.entries[0].supplier_key, "supplier-b");
    assert_eq!(
        supplier_page_two.next_after_supplier_key.as_deref(),
        Some("supplier-b")
    );
    let supplier_page_three = list_suppliers(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("supplier-b"),
        Some(1),
    )
    .unwrap();
    assert_eq!(supplier_page_three.entries.len(), 1);
    assert_eq!(supplier_page_three.entries[0].supplier_key, "supplier-c");
    assert_eq!(supplier_page_three.next_after_supplier_key, None);
    assert!(matches!(
        list_suppliers(&pic, canister, owner, &organization_id, None, Some(0)).unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert_eq!(
        get_supplier(&pic, canister, owner, &organization_id, "supplier-a").unwrap(),
        created_a
    );
    assert_eq!(
        get_supplier(&pic, canister, owner, &organization_id, "missing").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_supplier(&pic, canister, foreign, &organization_id, "supplier-a").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_suppliers(&pic, canister, foreign, &organization_id, None, None).unwrap_err(),
        CoreError::NotFound
    );

    let assessment_a_input = assessment_input(&organization_id, "supplier-a", "assessment-a");
    let assessment_a = create_assessment(
        &pic,
        canister,
        owner,
        assessment_a_input.clone(),
        "assessment-a",
    )
    .unwrap();
    assert_eq!(assessment_a.organization_id, organization_id);
    assert_eq!(assessment_a.assessment_key, "assessment-a");
    assert_eq!(assessment_a.supplier_key, "supplier-a");
    assert_eq!(assessment_a.assessment_date, "2026-12-17");
    assert_eq!(assessment_a.delivery_timeliness_score, Some(8_000));
    assert_eq!(assessment_a.product_quality_score, Some(7_500));
    assert_eq!(assessment_a.pricing_fairness_score, Some(9_000));
    assert_eq!(assessment_a.communication_score, Some(7_000));
    assert_eq!(assessment_a.overall_score, Some(8_500));
    assert_eq!(assessment_a.notes.as_deref(), Some("Quarterly review"));
    assert_eq!(assessment_a.actor, owner);
    assert!(assessment_a.created_at_ns > 0);
    assert_eq!(
        create_assessment(
            &pic,
            canister,
            owner,
            assessment_a_input.clone(),
            "assessment-a"
        )
        .unwrap(),
        assessment_a
    );
    let mut changed_assessment = assessment_a_input.clone();
    changed_assessment.overall_score = Some(8_000);
    assert_eq!(
        create_assessment(&pic, canister, owner, changed_assessment, "assessment-a").unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        create_assessment(
            &pic,
            canister,
            owner,
            assessment_a_input.clone(),
            "assessment-a-dup"
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );

    let mut minimal_assessment = assessment_input(&organization_id, "supplier-a", "assessment-b");
    minimal_assessment.assessment_date = "2026-12-18".into();
    minimal_assessment.delivery_timeliness_score = None;
    minimal_assessment.product_quality_score = None;
    minimal_assessment.pricing_fairness_score = None;
    minimal_assessment.communication_score = None;
    minimal_assessment.overall_score = None;
    minimal_assessment.notes = None;
    let assessment_b =
        create_assessment(&pic, canister, owner, minimal_assessment, "assessment-b").unwrap();
    assert_eq!(assessment_b.delivery_timeliness_score, None);
    assert_eq!(assessment_b.product_quality_score, None);
    assert_eq!(assessment_b.pricing_fairness_score, None);
    assert_eq!(assessment_b.communication_score, None);
    assert_eq!(assessment_b.overall_score, None);
    assert_eq!(assessment_b.notes, None);
    let mut assessment_c_input = assessment_input(&organization_id, "supplier-b", "assessment-c");
    assessment_c_input.overall_score = Some(10_000);
    let assessment_c =
        create_assessment(&pic, canister, owner, assessment_c_input, "assessment-c").unwrap();
    assert_eq!(assessment_c.overall_score, Some(10_000));

    let mut bad_date = assessment_input(&organization_id, "supplier-a", "bad-date");
    bad_date.assessment_date = "2026-1-1".into();
    assert!(matches!(
        create_assessment(&pic, canister, owner, bad_date, "bad-date").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_score = assessment_input(&organization_id, "supplier-a", "bad-score");
    bad_score.delivery_timeliness_score = Some(10_001);
    assert!(matches!(
        create_assessment(&pic, canister, owner, bad_score, "bad-score").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_notes = assessment_input(&organization_id, "supplier-a", "bad-notes");
    bad_notes.notes = Some("n".repeat(4_097));
    assert!(matches!(
        create_assessment(&pic, canister, owner, bad_notes, "bad-notes").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut empty_notes = assessment_input(&organization_id, "supplier-a", "empty-notes");
    empty_notes.notes = Some(" ".into());
    assert!(matches!(
        create_assessment(&pic, canister, owner, empty_notes, "empty-notes").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert_eq!(
        create_assessment(
            &pic,
            canister,
            owner,
            assessment_input(&organization_id, "missing-supplier", "missing-supplier"),
            "missing-supplier"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create_assessment(
            &pic,
            canister,
            member,
            assessment_input(&organization_id, "supplier-a", "member-assessment"),
            "member-assessment"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create_assessment(
            &pic,
            canister,
            foreign,
            assessment_input(&organization_id, "supplier-a", "foreign-assessment"),
            "foreign-assessment"
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let assessment_page_one =
        list_assessments(&pic, canister, owner, &organization_id, None, None, Some(1)).unwrap();
    assert_eq!(assessment_page_one.entries.len(), 1);
    assert_eq!(
        assessment_page_one.entries[0].assessment_key,
        "assessment-a"
    );
    assert_eq!(
        assessment_page_one.next_after_assessment_key.as_deref(),
        Some("assessment-a")
    );
    assert_eq!(assessment_page_one.scanned, 2);
    let assessment_page_two = list_assessments(
        &pic,
        canister,
        member,
        &organization_id,
        None,
        Some("assessment-a"),
        Some(2),
    )
    .unwrap();
    assert_eq!(assessment_page_two.entries.len(), 2);
    assert_eq!(
        assessment_page_two.entries[0].assessment_key,
        "assessment-b"
    );
    assert_eq!(
        assessment_page_two.entries[1].assessment_key,
        "assessment-c"
    );
    assert_eq!(assessment_page_two.next_after_assessment_key, None);
    let supplier_a_page_one = list_assessments(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("supplier-a"),
        None,
        Some(1),
    )
    .unwrap();
    assert_eq!(supplier_a_page_one.entries.len(), 1);
    assert_eq!(
        supplier_a_page_one.entries[0].assessment_key,
        "assessment-a"
    );
    assert_eq!(
        supplier_a_page_one.next_after_assessment_key.as_deref(),
        Some("assessment-a")
    );
    let supplier_a_page_two = list_assessments(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("supplier-a"),
        Some("assessment-a"),
        Some(1),
    )
    .unwrap();
    assert_eq!(supplier_a_page_two.entries.len(), 1);
    assert_eq!(
        supplier_a_page_two.entries[0].assessment_key,
        "assessment-b"
    );
    assert_eq!(supplier_a_page_two.next_after_assessment_key, None);
    let supplier_b_list = list_assessments(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("supplier-b"),
        None,
        None,
    )
    .unwrap();
    assert_eq!(supplier_b_list.entries.len(), 1);
    assert_eq!(supplier_b_list.entries[0].assessment_key, "assessment-c");
    let missing_supplier_list = list_assessments(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("missing-supplier"),
        None,
        None,
    )
    .unwrap();
    assert!(missing_supplier_list.entries.is_empty());
    assert!(matches!(
        list_assessments(&pic, canister, owner, &organization_id, None, None, Some(0)).unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert_eq!(
        get_assessment(&pic, canister, owner, &organization_id, "assessment-a").unwrap(),
        assessment_a
    );
    assert_eq!(
        get_assessment(&pic, canister, owner, &organization_id, "missing").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_assessment(&pic, canister, foreign, &organization_id, "assessment-a").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_assessments(&pic, canister, foreign, &organization_id, None, None, None).unwrap_err(),
        CoreError::NotFound
    );
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "supplier_profile_created"
    ));
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "supplier_quality_assessment_created"
    ));

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"supplier-upgrade-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        get_supplier(&pic, canister, owner, &organization_id, "supplier-a").unwrap(),
        created_a
    );
    assert_eq!(
        get_assessment(&pic, canister, owner, &organization_id, "assessment-a").unwrap(),
        assessment_a
    );
    assert_eq!(
        create_supplier(&pic, canister, owner, input_a, "supplier-a").unwrap(),
        created_a
    );
    assert_eq!(
        create_assessment(&pic, canister, owner, assessment_a_input, "assessment-a").unwrap(),
        assessment_a
    );
    assert_eq!(
        create_supplier(
            &pic,
            canister,
            owner,
            supplier_input(&organization_id, "supplier-a"),
            "supplier-a-after-upgrade"
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );
    let persisted_filter = list_assessments(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("supplier-a"),
        None,
        Some(10),
    )
    .unwrap();
    assert_eq!(persisted_filter.entries.len(), 2);
    let mut post_upgrade = assessment_input(&organization_id, "supplier-a", "assessment-d");
    post_upgrade.assessment_date = "2026-12-19".into();
    let assessment_d =
        create_assessment(&pic, canister, owner, post_upgrade, "assessment-d").unwrap();
    assert_eq!(assessment_d.assessment_key, "assessment-d");
    assert_eq!(
        list_assessments(
            &pic,
            canister,
            owner,
            &organization_id,
            Some("supplier-a"),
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
fn supplier_registry_rejects_registered_agents() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"supplier-agent-owner");
    let registered_agent = user(b"supplier-registered-agent");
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
    let created = create_supplier(
        &pic,
        canister,
        owner,
        supplier_input(&organization_id, "supplier-owner"),
        "owner-supplier",
    )
    .unwrap();
    let assessment = create_assessment(
        &pic,
        canister,
        owner,
        assessment_input(&organization_id, "supplier-owner", "assessment-owner"),
        "owner-assessment",
    )
    .unwrap();
    assert_eq!(
        create_supplier(
            &pic,
            canister,
            registered_agent,
            supplier_input(&organization_id, "supplier-agent"),
            "agent-supplier"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_supplier(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            "supplier-owner"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_suppliers(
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
        create_assessment(
            &pic,
            canister,
            registered_agent,
            assessment_input(&organization_id, "supplier-owner", "assessment-agent"),
            "agent-assessment"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_assessment(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            "assessment-owner"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_assessments(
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
        get_supplier(&pic, canister, owner, &organization_id, "supplier-owner").unwrap(),
        created
    );
    assert_eq!(
        get_assessment(&pic, canister, owner, &organization_id, "assessment-owner").unwrap(),
        assessment
    );
}
