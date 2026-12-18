//! Phase 8 OD-03 bio-factory source records phase 1 PocketIC acceptance. Disposable, no production.
use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_agent::{AgentCapability, AgentManifest, AgentResourceLimits, SchemaRef};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    AuditPage, BioFactoryBatch, BioFactoryBatchInput, BioFactoryBatchPage, BioInputProvenance,
    BioInputProvenanceInput, BioInputProvenancePage, BioOriginRegion, BioRecipe, BioRecipeInput,
    BioRecipePage, CoreError, Membership, MembershipRole, Organization, Profile,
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
    format!("bio-factory-{tag}")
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
        slug: format!("bio-factory-{tag}-{organization_id}"),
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
fn recipe_input(
    organization_id: &str,
    recipe_key: &str,
    location_id: Option<&str>,
) -> BioRecipeInput {
    BioRecipeInput {
        organization_id: organization_id.to_owned(),
        recipe_key: recipe_key.to_owned(),
        location_id: location_id.map(str::to_owned),
        evidence_refs: vec!["recipe-evidence".into()],
    }
}
fn create_recipe(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: BioRecipeInput,
    idem: &str,
) -> ApiResult<BioRecipe> {
    update::<ApiResult<BioRecipe>>(
        pic,
        canister,
        caller,
        "create_bio_recipe",
        encode_args((input, key(idem))).unwrap(),
    )
}
fn get_recipe(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    recipe_key: &str,
) -> ApiResult<BioRecipe> {
    query::<ApiResult<BioRecipe>>(
        pic,
        canister,
        caller,
        "get_bio_recipe",
        encode_args((organization_id.to_owned(), recipe_key.to_owned())).unwrap(),
    )
}
fn list_recipes(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after: Option<&str>,
    limit: Option<u16>,
) -> ApiResult<BioRecipePage> {
    query::<ApiResult<BioRecipePage>>(
        pic,
        canister,
        caller,
        "list_bio_recipes",
        encode_args((organization_id.to_owned(), after.map(str::to_owned), limit)).unwrap(),
    )
}
fn batch_input(
    organization_id: &str,
    batch_key: &str,
    location_id: Option<&str>,
    recipe_key: Option<&str>,
) -> BioFactoryBatchInput {
    BioFactoryBatchInput {
        organization_id: organization_id.to_owned(),
        batch_key: batch_key.to_owned(),
        location_id: location_id.map(str::to_owned),
        input_kg_hundredths: 1_000,
        output_kg_hundredths: 2_500,
        recipe_key: recipe_key.map(str::to_owned),
        evidence_refs: vec!["batch-evidence".into()],
    }
}
fn create_batch(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: BioFactoryBatchInput,
    idem: &str,
) -> ApiResult<BioFactoryBatch> {
    update::<ApiResult<BioFactoryBatch>>(
        pic,
        canister,
        caller,
        "create_bio_factory_batch",
        encode_args((input, key(idem))).unwrap(),
    )
}
fn get_batch(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    batch_key: &str,
) -> ApiResult<BioFactoryBatch> {
    query::<ApiResult<BioFactoryBatch>>(
        pic,
        canister,
        caller,
        "get_bio_factory_batch",
        encode_args((organization_id.to_owned(), batch_key.to_owned())).unwrap(),
    )
}
fn list_batches(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after: Option<&str>,
    limit: Option<u16>,
) -> ApiResult<BioFactoryBatchPage> {
    query::<ApiResult<BioFactoryBatchPage>>(
        pic,
        canister,
        caller,
        "list_bio_factory_batches",
        encode_args((organization_id.to_owned(), after.map(str::to_owned), limit)).unwrap(),
    )
}
fn input_provenance_input(
    organization_id: &str,
    input_key: &str,
    location_id: Option<&str>,
) -> BioInputProvenanceInput {
    BioInputProvenanceInput {
        organization_id: organization_id.to_owned(),
        input_key: input_key.to_owned(),
        location_id: location_id.map(str::to_owned),
        supplier_verified: true,
        origin_country: Some("Brazil".into()),
        origin_region: Some(BioOriginRegion::SouthAmerica),
        evidence_refs: vec!["input-evidence".into()],
    }
}
fn create_provenance(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    input: BioInputProvenanceInput,
    idem: &str,
) -> ApiResult<BioInputProvenance> {
    update::<ApiResult<BioInputProvenance>>(
        pic,
        canister,
        caller,
        "create_bio_input_provenance",
        encode_args((input, key(idem))).unwrap(),
    )
}
fn get_provenance(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    input_key: &str,
) -> ApiResult<BioInputProvenance> {
    query::<ApiResult<BioInputProvenance>>(
        pic,
        canister,
        caller,
        "get_bio_input_provenance",
        encode_args((organization_id.to_owned(), input_key.to_owned())).unwrap(),
    )
}
fn list_provenance(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after: Option<&str>,
    limit: Option<u16>,
) -> ApiResult<BioInputProvenancePage> {
    query::<ApiResult<BioInputProvenancePage>>(
        pic,
        canister,
        caller,
        "list_bio_input_provenance",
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
fn bio_factory_recipe_batch_and_input_provenance_create_get_list_isolation_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"bio-owner");
    let member = user(b"bio-member");
    let foreign = user(b"bio-foreign");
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

    let recipe_a_input = recipe_input(&organization_id, "recipe-a", Some(&owner_location.id));
    let recipe_a =
        create_recipe(&pic, canister, owner, recipe_a_input.clone(), "recipe-a").unwrap();
    assert_eq!(recipe_a.organization_id, organization_id);
    assert_eq!(recipe_a.recipe_key, "recipe-a");
    assert_eq!(
        recipe_a.location_id.as_deref(),
        Some(owner_location.id.as_str())
    );
    assert_eq!(recipe_a.evidence_refs, vec!["recipe-evidence".to_owned()]);
    assert_eq!(
        create_recipe(&pic, canister, owner, recipe_a_input.clone(), "recipe-a").unwrap(),
        recipe_a
    );
    let mut changed_recipe = recipe_a_input.clone();
    changed_recipe.evidence_refs = vec!["other".into()];
    assert_eq!(
        create_recipe(&pic, canister, owner, changed_recipe, "recipe-a").unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        create_recipe(
            &pic,
            canister,
            owner,
            recipe_a_input.clone(),
            "recipe-a-dup"
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );
    let mut bad_recipe_location = recipe_input(&organization_id, "recipe-bad-loc", Some("missing"));
    bad_recipe_location.location_id = Some("missing-location".into());
    assert_eq!(
        create_recipe(&pic, canister, owner, bad_recipe_location, "bad-recipe-loc").unwrap_err(),
        CoreError::NotFound
    );
    let mut foreign_recipe_location = recipe_input(
        &organization_id,
        "recipe-foreign-loc",
        Some(&foreign_location.id),
    );
    foreign_recipe_location.location_id = Some(foreign_location.id.clone());
    assert_eq!(
        create_recipe(
            &pic,
            canister,
            owner,
            foreign_recipe_location,
            "foreign-recipe-loc"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create_recipe(
            &pic,
            canister,
            member,
            recipe_input(&organization_id, "recipe-member", None),
            "member-recipe"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create_recipe(
            &pic,
            canister,
            foreign,
            recipe_input(&organization_id, "recipe-foreign", None),
            "foreign-recipe"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let recipe_b = create_recipe(
        &pic,
        canister,
        owner,
        recipe_input(&organization_id, "recipe-b", None),
        "recipe-b",
    )
    .unwrap();
    let recipe_c = create_recipe(
        &pic,
        canister,
        owner,
        recipe_input(&organization_id, "recipe-c", None),
        "recipe-c",
    )
    .unwrap();
    assert_eq!(recipe_b.evidence_refs.len(), 1);
    assert_eq!(recipe_c.recipe_key, "recipe-c");

    let recipe_page_one =
        list_recipes(&pic, canister, owner, &organization_id, None, Some(1)).unwrap();
    assert_eq!(recipe_page_one.entries.len(), 1);
    assert_eq!(recipe_page_one.entries[0].recipe_key, "recipe-a");
    assert_eq!(
        recipe_page_one.next_after_recipe_key.as_deref(),
        Some("recipe-a")
    );
    assert_eq!(recipe_page_one.scanned, 2);
    let recipe_page_two = list_recipes(
        &pic,
        canister,
        member,
        &organization_id,
        Some("recipe-a"),
        Some(1),
    )
    .unwrap();
    assert_eq!(recipe_page_two.entries[0].recipe_key, "recipe-b");
    assert_eq!(
        recipe_page_two.next_after_recipe_key.as_deref(),
        Some("recipe-b")
    );
    let recipe_page_three = list_recipes(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("recipe-b"),
        Some(1),
    )
    .unwrap();
    assert_eq!(recipe_page_three.entries[0].recipe_key, "recipe-c");
    assert_eq!(recipe_page_three.next_after_recipe_key, None);
    assert!(matches!(
        list_recipes(&pic, canister, owner, &organization_id, None, Some(0)).unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert_eq!(
        get_recipe(&pic, canister, owner, &organization_id, "recipe-a").unwrap(),
        recipe_a
    );
    assert_eq!(
        get_recipe(&pic, canister, owner, &organization_id, "missing").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_recipe(&pic, canister, foreign, &organization_id, "recipe-a").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_recipes(&pic, canister, foreign, &organization_id, None, None).unwrap_err(),
        CoreError::NotFound
    );

    let batch_a_input = batch_input(
        &organization_id,
        "batch-a",
        Some(&owner_location.id),
        Some("recipe-a"),
    );
    let batch_a = create_batch(&pic, canister, owner, batch_a_input.clone(), "batch-a").unwrap();
    assert_eq!(batch_a.organization_id, organization_id);
    assert_eq!(batch_a.batch_key, "batch-a");
    assert_eq!(
        batch_a.location_id.as_deref(),
        Some(owner_location.id.as_str())
    );
    assert_eq!(batch_a.input_kg_hundredths, 1_000);
    assert_eq!(batch_a.output_kg_hundredths, 2_500);
    assert_eq!(batch_a.recipe_key.as_deref(), Some("recipe-a"));
    assert_eq!(batch_a.evidence_refs, vec!["batch-evidence".to_owned()]);
    assert_eq!(
        create_batch(&pic, canister, owner, batch_a_input.clone(), "batch-a").unwrap(),
        batch_a
    );
    let mut changed_batch = batch_a_input.clone();
    changed_batch.output_kg_hundredths = 2_501;
    assert_eq!(
        create_batch(&pic, canister, owner, changed_batch, "batch-a").unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        create_batch(&pic, canister, owner, batch_a_input.clone(), "batch-a-dup").unwrap_err(),
        CoreError::AlreadyExists
    );
    let mut bad_recipe_link =
        batch_input(&organization_id, "batch-bad-recipe", None, Some("missing"));
    bad_recipe_link.recipe_key = Some("missing-recipe".into());
    assert_eq!(
        create_batch(&pic, canister, owner, bad_recipe_link, "bad-recipe-link").unwrap_err(),
        CoreError::NotFound
    );
    let mut bad_batch_location = batch_input(&organization_id, "batch-bad-loc", None, None);
    bad_batch_location.location_id = Some("missing-location".into());
    assert_eq!(
        create_batch(&pic, canister, owner, bad_batch_location, "bad-batch-loc").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create_batch(
            &pic,
            canister,
            member,
            batch_input(&organization_id, "batch-member", None, None),
            "member-batch"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create_batch(
            &pic,
            canister,
            foreign,
            batch_input(&organization_id, "batch-foreign", None, None),
            "foreign-batch"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let mut minimal_batch = batch_input(&organization_id, "batch-min", None, None);
    minimal_batch.evidence_refs = Vec::new();
    let batch_min = create_batch(&pic, canister, owner, minimal_batch, "batch-min").unwrap();
    assert_eq!(batch_min.location_id, None);
    assert_eq!(batch_min.recipe_key, None);
    assert!(batch_min.evidence_refs.is_empty());
    let batch_c = create_batch(
        &pic,
        canister,
        owner,
        batch_input(&organization_id, "batch-c", None, Some("recipe-b")),
        "batch-c",
    )
    .unwrap();
    assert_eq!(batch_c.recipe_key.as_deref(), Some("recipe-b"));

    let batch_page_one =
        list_batches(&pic, canister, owner, &organization_id, None, Some(1)).unwrap();
    assert_eq!(batch_page_one.entries.len(), 1);
    assert_eq!(batch_page_one.entries[0].batch_key, "batch-a");
    assert_eq!(
        batch_page_one.next_after_batch_key.as_deref(),
        Some("batch-a")
    );
    assert_eq!(batch_page_one.scanned, 2);
    let batch_page_two = list_batches(
        &pic,
        canister,
        member,
        &organization_id,
        Some("batch-a"),
        Some(1),
    )
    .unwrap();
    assert_eq!(batch_page_two.entries[0].batch_key, "batch-c");
    assert_eq!(
        batch_page_two.next_after_batch_key.as_deref(),
        Some("batch-c")
    );
    let batch_page_three = list_batches(
        &pic,
        canister,
        owner,
        &organization_id,
        Some("batch-c"),
        Some(1),
    )
    .unwrap();
    assert_eq!(batch_page_three.entries[0].batch_key, "batch-min");
    assert_eq!(batch_page_three.next_after_batch_key, None);
    assert_eq!(
        list_batches(&pic, canister, owner, &organization_id, None, Some(10))
            .unwrap()
            .entries
            .len(),
        3
    );
    assert!(matches!(
        list_batches(&pic, canister, owner, &organization_id, None, Some(0)).unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    assert_eq!(
        get_batch(&pic, canister, owner, &organization_id, "batch-a").unwrap(),
        batch_a
    );
    assert_eq!(
        get_batch(&pic, canister, owner, &organization_id, "missing").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_batch(&pic, canister, foreign, &organization_id, "batch-a").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_batches(&pic, canister, foreign, &organization_id, None, None).unwrap_err(),
        CoreError::NotFound
    );

    let input_a_input =
        input_provenance_input(&organization_id, "input-a", Some(&owner_location.id));
    let input_a =
        create_provenance(&pic, canister, owner, input_a_input.clone(), "input-a").unwrap();
    assert_eq!(input_a.organization_id, organization_id);
    assert_eq!(input_a.input_key, "input-a");
    assert_eq!(
        input_a.location_id.as_deref(),
        Some(owner_location.id.as_str())
    );
    assert!(input_a.supplier_verified);
    assert_eq!(input_a.origin_country.as_deref(), Some("Brazil"));
    assert_eq!(input_a.origin_region, Some(BioOriginRegion::SouthAmerica));
    assert_eq!(input_a.evidence_refs, vec!["input-evidence".to_owned()]);
    assert_eq!(
        create_provenance(&pic, canister, owner, input_a_input.clone(), "input-a").unwrap(),
        input_a
    );
    let mut changed_input = input_a_input.clone();
    changed_input.supplier_verified = false;
    assert_eq!(
        create_provenance(&pic, canister, owner, changed_input, "input-a").unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        create_provenance(&pic, canister, owner, input_a_input.clone(), "input-a-dup").unwrap_err(),
        CoreError::AlreadyExists
    );
    let mut bad_country = input_provenance_input(&organization_id, "input-bad-country", None);
    bad_country.origin_country = Some("c".repeat(101));
    assert!(matches!(
        create_provenance(&pic, canister, owner, bad_country, "bad-country").unwrap_err(),
        CoreError::InvalidInput(_)
    ));
    let mut bad_location = input_provenance_input(&organization_id, "input-bad-loc", None);
    bad_location.location_id = Some("missing-location".into());
    assert_eq!(
        create_provenance(&pic, canister, owner, bad_location, "bad-input-loc").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create_provenance(
            &pic,
            canister,
            member,
            input_provenance_input(&organization_id, "input-member", None),
            "member-input"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        create_provenance(
            &pic,
            canister,
            foreign,
            input_provenance_input(&organization_id, "input-foreign", None),
            "foreign-input"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let mut minimal_input = input_provenance_input(&organization_id, "input-b", None);
    minimal_input.supplier_verified = false;
    minimal_input.origin_country = None;
    minimal_input.origin_region = None;
    let input_b = create_provenance(&pic, canister, owner, minimal_input, "input-b").unwrap();
    assert!(!input_b.supplier_verified);
    assert_eq!(input_b.origin_country, None);
    assert_eq!(input_b.origin_region, None);
    let mut other_region = input_provenance_input(&organization_id, "input-c", None);
    other_region.origin_region = Some(BioOriginRegion::Other);
    let input_c = create_provenance(&pic, canister, owner, other_region, "input-c").unwrap();
    assert_eq!(input_c.origin_region, Some(BioOriginRegion::Other));

    let input_page_one =
        list_provenance(&pic, canister, owner, &organization_id, None, Some(1)).unwrap();
    assert_eq!(input_page_one.entries.len(), 1);
    assert_eq!(input_page_one.entries[0].input_key, "input-a");
    assert_eq!(
        input_page_one.next_after_input_key.as_deref(),
        Some("input-a")
    );
    assert_eq!(input_page_one.scanned, 2);
    let input_page_two = list_provenance(
        &pic,
        canister,
        member,
        &organization_id,
        Some("input-a"),
        Some(2),
    )
    .unwrap();
    assert_eq!(input_page_two.entries.len(), 2);
    assert_eq!(input_page_two.entries[0].input_key, "input-b");
    assert_eq!(input_page_two.entries[1].input_key, "input-c");
    assert_eq!(input_page_two.next_after_input_key, None);
    assert_eq!(
        get_provenance(&pic, canister, owner, &organization_id, "input-a").unwrap(),
        input_a
    );
    assert_eq!(
        get_provenance(&pic, canister, owner, &organization_id, "missing").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_provenance(&pic, canister, foreign, &organization_id, "input-a").unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_provenance(&pic, canister, foreign, &organization_id, None, None).unwrap_err(),
        CoreError::NotFound
    );
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "bio_recipe_created"
    ));
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "bio_factory_batch_created"
    ));
    assert!(audit_action_present(
        &pic,
        canister,
        owner,
        &organization_id,
        "bio_input_provenance_created"
    ));

    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"bio-upgrade-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    assert_eq!(
        get_recipe(&pic, canister, owner, &organization_id, "recipe-a").unwrap(),
        recipe_a
    );
    assert_eq!(
        get_batch(&pic, canister, owner, &organization_id, "batch-a").unwrap(),
        batch_a
    );
    assert_eq!(
        get_provenance(&pic, canister, owner, &organization_id, "input-a").unwrap(),
        input_a
    );
    assert_eq!(
        create_recipe(&pic, canister, owner, recipe_a_input, "recipe-a").unwrap(),
        recipe_a
    );
    assert_eq!(
        create_batch(&pic, canister, owner, batch_a_input, "batch-a").unwrap(),
        batch_a
    );
    assert_eq!(
        create_provenance(&pic, canister, owner, input_a_input, "input-a").unwrap(),
        input_a
    );
    assert_eq!(
        create_recipe(
            &pic,
            canister,
            owner,
            recipe_input(&organization_id, "recipe-after-upgrade", None),
            "recipe-after"
        )
        .unwrap()
        .recipe_key,
        "recipe-after-upgrade"
    );
}

#[test]
fn bio_factory_source_records_reject_registered_agents() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"bio-agent-owner");
    let registered_agent = user(b"bio-registered-agent");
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
    let recipe = create_recipe(
        &pic,
        canister,
        owner,
        recipe_input(&organization_id, "recipe-owner", None),
        "owner-recipe",
    )
    .unwrap();
    let batch = create_batch(
        &pic,
        canister,
        owner,
        batch_input(&organization_id, "batch-owner", None, Some("recipe-owner")),
        "owner-batch",
    )
    .unwrap();
    let provenance = create_provenance(
        &pic,
        canister,
        owner,
        input_provenance_input(&organization_id, "input-owner", None),
        "owner-input",
    )
    .unwrap();
    assert_eq!(
        create_recipe(
            &pic,
            canister,
            registered_agent,
            recipe_input(&organization_id, "recipe-agent", None),
            "agent-recipe"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_recipe(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            "recipe-owner"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_recipes(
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
        create_batch(
            &pic,
            canister,
            registered_agent,
            batch_input(&organization_id, "batch-agent", None, None),
            "agent-batch"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_batch(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            "batch-owner"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_batches(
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
        create_provenance(
            &pic,
            canister,
            registered_agent,
            input_provenance_input(&organization_id, "input-agent", None),
            "agent-input"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        get_provenance(
            &pic,
            canister,
            registered_agent,
            &organization_id,
            "input-owner"
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        list_provenance(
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
        get_recipe(&pic, canister, owner, &organization_id, "recipe-owner").unwrap(),
        recipe
    );
    assert_eq!(
        get_batch(&pic, canister, owner, &organization_id, "batch-owner").unwrap(),
        batch
    );
    assert_eq!(
        get_provenance(&pic, canister, owner, &organization_id, "input-owner").unwrap(),
        provenance
    );
}
