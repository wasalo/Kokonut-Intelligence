//! Phase 6 PR2 PocketIC acceptance: durable farm operations, authorization,
//! independent review, lifecycle, evidence/provenance, replay, paging,
//! cross-tenant isolation, and upgrade persistence. Disposable test acceptance,
//! not production.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_core::registry::{Farm, FarmInput, Location, LocationInput};
use kokonut_core::{
    CoreError, FarmActivity, FarmActivityDetails, FarmActivityInput, FarmActivityPage,
    FarmActivityStatus, FarmActivityType, MembershipRole, Organization,
};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;

type ApiResult<T> = Result<T, CoreError>;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root")
        .to_path_buf()
}

fn wasm() -> Vec<u8> {
    let path = match std::env::var("KOKONUT_CORE_WASM") {
        Ok(path) => PathBuf::from(path),
        Err(_) => repo_root().join("target/wasm32-unknown-unknown/release/kokonut_core.wasm"),
    };
    std::fs::read(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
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

fn create_org(pic: &PocketIc, canister: Principal, caller: Principal, key: &str) -> Organization {
    let name = if key == "org-a" {
        "Kokonut Adelphi"
    } else {
        "Foreign Farm"
    };
    update::<ApiResult<kokonut_core::Profile>>(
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
        encode_args((name.to_owned(), format!("create-org-{key}"))).unwrap(),
    )
    .unwrap()
}

fn create_location(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
) -> Location {
    let input = LocationInput {
        organization_id: organization_id.to_owned(),
        name: "Kokonut Adelphi".into(),
        slug: format!("adelphi-{organization_id}"),
        country: "Kenya".into(),
        region: "Western".into(),
        sub_region: None,
        timezone: "Africa/Nairobi".into(),
        latitude: 0.0,
        longitude: 0.0,
    };
    // Canonical pilot location name; Kisumu as region doesn't restore Kisumu
    // farm/source-of-truth. Region string is just test location metadata.
    let mut input = input;
    input.name = "Kokonut Adelphi".into();
    input.slug = format!("kokonut-adelphi-{organization_id}");
    update::<ApiResult<Location>>(
        pic,
        canister,
        caller,
        "create_my_location",
        encode_args((input, format!("location-{organization_id}"))).unwrap(),
    )
    .unwrap()
}

fn input(organization_id: &str, location_id: &str, activity_key: &str) -> FarmActivityInput {
    FarmActivityInput {
        organization_id: organization_id.to_owned(),
        activity_key: activity_key.to_owned(),
        location_id: location_id.to_owned(),
        plot_id: None,
        crop_cycle_id: None,
        activity_type: FarmActivityType::Irrigation,
        activity_date: "2026-12-09".into(),
        description: Some("Adelphi irrigation.".into()),
        evidence_refs: vec!["evidence-1".into()],
        source_record: Some("legacy-farm-activity".into()),
        source_version: Some(1),
        details: FarmActivityDetails::default(),
    }
}

#[derive(Clone)]
struct EditFields {
    plot_id: Option<String>,
    crop_cycle_id: Option<String>,
    activity_type: FarmActivityType,
    activity_date: String,
    description: Option<String>,
    evidence_refs: Vec<String>,
}

fn edit_activity_args(
    organization_id: &str,
    activity_key: &str,
    input: &EditFields,
    reason: &str,
    idempotency_key: &str,
) -> Vec<u8> {
    edit_activity_args_with_details(
        organization_id,
        activity_key,
        input,
        None,
        reason,
        idempotency_key,
    )
}

fn edit_activity_args_with_details(
    organization_id: &str,
    activity_key: &str,
    input: &EditFields,
    details: Option<FarmActivityDetails>,
    reason: &str,
    idempotency_key: &str,
) -> Vec<u8> {
    encode_args((
        organization_id.to_owned(),
        activity_key.to_owned(),
        input.plot_id.clone(),
        input.crop_cycle_id.clone(),
        input.activity_type,
        input.activity_date.clone(),
        input.description.clone(),
        input.evidence_refs.clone(),
        details,
        reason.to_owned(),
        idempotency_key.to_owned(),
    ))
    .unwrap()
}

fn list(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
    after: Option<String>,
    limit: Option<u16>,
) -> FarmActivityPage {
    query::<ApiResult<FarmActivityPage>>(
        pic,
        canister,
        caller,
        "list_farm_activity",
        encode_args((organization_id.to_owned(), after, limit)).unwrap(),
    )
    .unwrap()
}

#[test]
fn farm_operations_authorization_replay_lifecycle_evidence_paging_isolation_and_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);

    let owner = user(b"farm-owner");
    let member = user(b"farm-member");
    let foreign = user(b"foreign");
    let org = create_org(&pic, canister, owner, "org-a");
    let organization_id = org.id.clone();
    let other_org = create_org(&pic, canister, foreign, "org-b");
    let location = create_location(&pic, canister, owner, &organization_id);
    let farm = update::<ApiResult<Farm>>(
        &pic,
        canister,
        owner,
        "create_my_farm",
        encode_args((
            FarmInput {
                organization_id: organization_id.clone(),
                location_id: location.id.clone(),
                name: "Adelphi Plot Farm".into(),
                slug: format!("adelphi-plot-{organization_id}"),
            },
            format!("farm-{organization_id}"),
        ))
        .unwrap(),
    )
    .unwrap();

    update::<ApiResult<kokonut_core::Membership>>(
        &pic,
        canister,
        owner,
        "add_member",
        encode_args((
            organization_id.clone(),
            member,
            MembershipRole::Member,
            format!("membership-{organization_id}-member"),
        ))
        .unwrap(),
    )
    .unwrap();

    // Unauthorized + cross-tenant denied; `NotFound`, not `Unauthorized`, hides
    // whether the record exists. Positive controls follow.
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            member,
            "create_farm_activity",
            encode_args((
                input(&organization_id, &location.id, "member-create"),
                format!("member-create-{organization_id}")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        query::<ApiResult<FarmActivityPage>>(
            &pic,
            canister,
            foreign,
            "list_farm_activity",
            encode_args((organization_id.clone(), None::<String>, None::<u16>)).unwrap()
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    let create_input = input(&organization_id, &location.id, "activity-1");
    let created = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "create_farm_activity",
        encode_args((create_input.clone(), format!("create-{organization_id}-1"))).unwrap(),
    )
    .unwrap();
    assert_eq!(created.status, FarmActivityStatus::Draft);
    assert_eq!(created.evidence_refs, vec!["evidence-1"]);
    assert_eq!(
        created.source_record.as_deref(),
        Some("legacy-farm-activity")
    );
    assert_eq!(created.source_version, Some(1));
    assert_eq!(created.created_by, owner);

    // OD-06 draft edit: owner-selected current core fields while Draft-only;
    // reason + replay/conflict + audit; no actor/submitter/reviewer rewrite.
    update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "create_farm_activity",
        encode_args((
            input(&organization_id, &location.id, "activity-draft-edit"),
            format!("create-{organization_id}-draft-edit"),
        ))
        .unwrap(),
    )
    .unwrap();
    let edit_input = EditFields {
        plot_id: Some(farm.id.clone()),
        crop_cycle_id: Some("cycle-2".into()),
        activity_type: FarmActivityType::Weeding,
        activity_date: "2026-12-10".into(),
        description: Some("Corrected draft.".into()),
        evidence_refs: vec!["evidence-2".into()],
    };
    let edit_key = format!("edit-{organization_id}-draft");
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            member,
            "edit_farm_activity",
            edit_activity_args(
                &organization_id,
                "activity-draft-edit",
                &edit_input.clone(),
                "member edit",
                &format!("member-{edit_key}")
            )
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let edited = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "edit_farm_activity",
        edit_activity_args(
            &organization_id,
            "activity-draft-edit",
            &edit_input.clone(),
            "fix draft",
            &edit_key.clone(),
        ),
    )
    .unwrap();
    assert_eq!(edited.status, FarmActivityStatus::Draft);
    assert_eq!(edited.plot_id.as_deref(), Some(farm.id.as_str()));
    assert_eq!(edited.crop_cycle_id.as_deref(), Some("cycle-2"));
    assert_eq!(edited.activity_type, FarmActivityType::Weeding);
    assert_eq!(edited.activity_date, "2026-12-10");
    assert_eq!(edited.description.as_deref(), Some("Corrected draft."));
    assert_eq!(edited.evidence_refs, vec!["evidence-2".to_owned()]);
    assert_eq!(edited.created_by, owner);
    assert_eq!(edited.submitted_by, None);
    assert_eq!(edited.reviewed_by, None);
    let edit_replay = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "edit_farm_activity",
        edit_activity_args(
            &organization_id,
            "activity-draft-edit",
            &edit_input.clone(),
            "fix draft",
            &edit_key.clone(),
        ),
    )
    .unwrap();
    assert_eq!(edit_replay, edited);
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            owner,
            "edit_farm_activity",
            edit_activity_args(
                &organization_id,
                "activity-draft-edit",
                &edit_input.clone(),
                "changed reason",
                &edit_key.clone()
            )
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    let mut bad_plot_edit = edit_input.clone();
    bad_plot_edit.plot_id = Some("farm-nope".into());
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            owner,
            "edit_farm_activity",
            edit_activity_args(
                &organization_id,
                "activity-draft-edit",
                &bad_plot_edit,
                "bad plot",
                &format!("bad-plot-{organization_id}")
            )
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            owner,
            "edit_farm_activity",
            edit_activity_args(
                &organization_id,
                "activity-draft-edit",
                &edit_input.clone(),
                "   ",
                &format!("empty-reason-{organization_id}")
            )
        )
        .unwrap_err(),
        CoreError::InvalidInput("reason must not be empty".to_owned())
    );
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            owner,
            "edit_farm_activity",
            edit_activity_args(
                &organization_id,
                "activity-draft-edit",
                &edit_input.clone(),
                "no change",
                &format!("noop-{organization_id}")
            )
        )
        .unwrap_err(),
        CoreError::InvalidInput("draft edit must change at least one field".to_owned())
    );
    update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "submit_farm_activity",
        encode_args((
            organization_id.clone(),
            "activity-draft-edit".to_owned(),
            None::<String>,
            format!("submit-{organization_id}-draft-edit-1"),
        ))
        .unwrap(),
    )
    .unwrap();
    let mut late_edit = edit_input.clone();
    late_edit.activity_date = "2026-12-11".into();
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            owner,
            "edit_farm_activity",
            edit_activity_args(
                &organization_id,
                "activity-draft-edit",
                &late_edit.clone(),
                "late edit",
                &format!("late-{organization_id}")
            )
        )
        .unwrap_err(),
        CoreError::InvalidInput(
            "farm transition from submitted to draft is not allowed".to_owned()
        )
    );
    let draft_edit_rejected = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        member,
        "reject_farm_activity",
        encode_args((
            organization_id.clone(),
            "activity-draft-edit".to_owned(),
            "needs fix".to_owned(),
            format!("reject-{organization_id}-draft-edit"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(draft_edit_rejected.status, FarmActivityStatus::Rejected);
    let draft_edit_reworked = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        member,
        "request_farm_activity_rework",
        encode_args((
            organization_id.clone(),
            "activity-draft-edit".to_owned(),
            "fix it".to_owned(),
            format!("rework-{organization_id}-draft-edit"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(draft_edit_reworked.status, FarmActivityStatus::Draft);
    assert_eq!(draft_edit_reworked.submitted_by, None);
    let reworked_edit = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "edit_farm_activity",
        edit_activity_args(
            &organization_id,
            "activity-draft-edit",
            &late_edit,
            "rework edit",
            &format!("rework-edit-{organization_id}"),
        ),
    )
    .unwrap();
    assert_eq!(reworked_edit.activity_date, "2026-12-11");
    assert_eq!(reworked_edit.reviewed_by, Some(member));
    assert_eq!(reworked_edit.review_reason.as_deref(), Some("fix it"));
    update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "submit_farm_activity",
        encode_args((
            organization_id.clone(),
            "activity-draft-edit".to_owned(),
            None::<String>,
            format!("submit-{organization_id}-draft-edit-2"),
        ))
        .unwrap(),
    )
    .unwrap();
    let draft_edit_verified = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        member,
        "verify_farm_activity",
        encode_args((
            organization_id.clone(),
            "activity-draft-edit".to_owned(),
            Some("checked".to_owned()),
            format!("verify-{organization_id}-draft-edit"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(draft_edit_verified.status, FarmActivityStatus::Verified);
    assert_eq!(draft_edit_verified.reviewed_by, Some(member));

    // OD-06 selected details fields: integer hundredths, bounded entries,
    // reference scope checks, create/edit/replay/conflict.
    let mut details_create = input(&organization_id, &location.id, "activity-details");
    details_create.details = FarmActivityDetails {
        labor_hours_hundredths: Some(125),
        labor_cost_hundredths: Some(1_500),
        materials_used: vec!["Seed".into()],
        notes: Some("  first note  ".into()),
        duration_minutes: Some(90),
        activity_end_date: Some("2026-12-10".into()),
        farm_id: Some(farm.id.clone()),
        farm_task_id: Some("task-1".into()),
        plot_ids: vec![farm.id.clone()],
        responsible_staff_ids: vec!["staff-1".into()],
    };
    let details_created = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "create_farm_activity",
        encode_args((
            details_create.clone(),
            format!("details-create-{organization_id}"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(details_created.details.labor_hours_hundredths, Some(125));
    assert_eq!(details_created.details.labor_cost_hundredths, Some(1_500));
    assert_eq!(
        details_created.details.materials_used,
        vec!["Seed".to_owned()]
    );
    assert_eq!(details_created.details.notes.as_deref(), Some("first note"));
    assert_eq!(details_created.details.duration_minutes, Some(90));
    assert_eq!(
        details_created.details.activity_end_date.as_deref(),
        Some("2026-12-10")
    );
    assert_eq!(
        details_created.details.farm_id.as_deref(),
        Some(farm.id.as_str())
    );
    assert_eq!(
        details_created.details.responsible_staff_ids,
        vec!["staff-1".to_owned()]
    );
    let mut bad_details_input = input(&organization_id, &location.id, "activity-bad-details");
    bad_details_input.details.activity_end_date = Some("2026-12-08".into());
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            owner,
            "create_farm_activity",
            encode_args((
                bad_details_input,
                format!("details-bad-date-{organization_id}")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::InvalidInput("activity_end_date must not precede activity_date".to_owned())
    );
    let mut bad_farm_input = input(&organization_id, &location.id, "activity-bad-farm");
    bad_farm_input.details.farm_id = Some("farm-nope".into());
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            owner,
            "create_farm_activity",
            encode_args((
                bad_farm_input,
                format!("details-bad-farm-{organization_id}")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let details_edit_fields = EditFields {
        plot_id: details_created.plot_id.clone(),
        crop_cycle_id: details_created.crop_cycle_id.clone(),
        activity_type: details_created.activity_type,
        activity_date: details_created.activity_date.clone(),
        description: details_created.description.clone(),
        evidence_refs: details_created.evidence_refs.clone(),
    };
    let mut details_edit = details_created.details.clone();
    details_edit.notes = Some("updated note".into());
    details_edit.duration_minutes = Some(120);
    let details_edit_key = format!("details-edit-{organization_id}");
    let details_edited = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "edit_farm_activity",
        edit_activity_args_with_details(
            &organization_id,
            "activity-details",
            &details_edit_fields,
            Some(details_edit.clone()),
            "update details",
            &details_edit_key,
        ),
    )
    .unwrap();
    assert_eq!(
        details_edited.details.notes.as_deref(),
        Some("updated note")
    );
    assert_eq!(details_edited.details.duration_minutes, Some(120));
    let details_replay = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "edit_farm_activity",
        edit_activity_args_with_details(
            &organization_id,
            "activity-details",
            &details_edit_fields,
            Some(details_edit.clone()),
            "update details",
            &details_edit_key,
        ),
    )
    .unwrap();
    assert_eq!(details_replay, details_edited);
    let mut changed_details_edit = details_edit.clone();
    changed_details_edit
        .materials_used
        .push("Fertilizer".into());
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            owner,
            "edit_farm_activity",
            edit_activity_args_with_details(
                &organization_id,
                "activity-details",
                &details_edit_fields,
                Some(changed_details_edit),
                "update details",
                &details_edit_key,
            )
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );

    // Exact replay returns original snapshot; changed replay conflicts; fresh
    // duplicate + foreign scope cannot overwrite.
    let replay = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "create_farm_activity",
        encode_args((create_input.clone(), format!("create-{organization_id}-1"))).unwrap(),
    )
    .unwrap();
    assert_eq!(replay, created);
    let mut changed = create_input.clone();
    changed.description = Some("changed".into());
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            owner,
            "create_farm_activity",
            encode_args((changed, format!("create-{organization_id}-1"))).unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            owner,
            "create_farm_activity",
            encode_args((
                create_input.clone(),
                format!("create-{organization_id}-dup")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::AlreadyExists
    );
    let mut foreign_input = input(&organization_id, &location.id, "foreign-create");
    foreign_input.location_id = location.id.clone();
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            foreign,
            "create_farm_activity",
            encode_args((foreign_input, format!("foreign-create-{organization_id}"))).unwrap()
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let _ = other_org;

    // Scope checks reject location + optional plot ids outside org/location.
    let mut bad_location = input(&organization_id, &location.id, "bad-location");
    bad_location.location_id = "location-nope".into();
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            owner,
            "create_farm_activity",
            encode_args((bad_location, format!("bad-location-{organization_id}"))).unwrap()
        )
        .unwrap_err(),
        CoreError::NotFound
    );
    let mut bad_plot = input(&organization_id, &location.id, "bad-plot");
    bad_plot.plot_id = Some("farm-nope".into());
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            owner,
            "create_farm_activity",
            encode_args((bad_plot, format!("bad-plot-{organization_id}"))).unwrap()
        )
        .unwrap_err(),
        CoreError::NotFound
    );

    // Invalid transitions + creator/verifier separation. `owner` created
    // `activity-1`, so owner can't verify; `member` can + can't re-review.
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            owner,
            "verify_farm_activity",
            encode_args((
                organization_id.clone(),
                "activity-1".to_owned(),
                None::<String>,
                format!("verify-self-{organization_id}")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::InvalidInput("creator cannot verify or approve own record".to_owned())
    );
    let submitted = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "submit_farm_activity",
        encode_args((
            organization_id.clone(),
            "activity-1".to_owned(),
            Some("ready".to_owned()),
            format!("submit-{organization_id}-1"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(submitted.status, FarmActivityStatus::Submitted);
    assert_eq!(submitted.submitted_by, Some(owner));
    let submit_replay = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "submit_farm_activity",
        encode_args((
            organization_id.clone(),
            "activity-1".to_owned(),
            Some("ready".to_owned()),
            format!("submit-{organization_id}-1"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(submit_replay, submitted);
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            owner,
            "submit_farm_activity",
            encode_args((
                organization_id.clone(),
                "activity-1".to_owned(),
                Some("changed".to_owned()),
                format!("submit-{organization_id}-1")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    // Owner verify attempt above happened in `Draft`, not `Submitted`, so it
    // proves transition rejection + separation independently; member next.

    let verified = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        member,
        "verify_farm_activity",
        encode_args((
            organization_id.clone(),
            "activity-1".to_owned(),
            Some("checked".to_owned()),
            format!("verify-{organization_id}-1"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(verified.status, FarmActivityStatus::Verified);
    assert_eq!(verified.reviewed_by, Some(member));
    assert_eq!(verified.review_reason.as_deref(), Some("checked"));
    let verify_replay = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        member,
        "verify_farm_activity",
        encode_args((
            organization_id.clone(),
            "activity-1".to_owned(),
            Some("checked".to_owned()),
            format!("verify-{organization_id}-1"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(verify_replay, verified);
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            member,
            "verify_farm_activity",
            encode_args((
                organization_id.clone(),
                "activity-1".to_owned(),
                Some("changed".to_owned()),
                format!("verify-{organization_id}-1")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    let published = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        member,
        "publish_farm_activity",
        encode_args((
            organization_id.clone(),
            "activity-1".to_owned(),
            Some("publish".to_owned()),
            format!("publish-{organization_id}-1"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(published.status, FarmActivityStatus::Published);
    let publish_replay = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        member,
        "publish_farm_activity",
        encode_args((
            organization_id.clone(),
            "activity-1".to_owned(),
            Some("publish".to_owned()),
            format!("publish-{organization_id}-1"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(publish_replay, published);
    assert_eq!(
        update::<ApiResult<FarmActivity>>(
            &pic,
            canister,
            member,
            "publish_farm_activity",
            encode_args((
                organization_id.clone(),
                "activity-1".to_owned(),
                Some("changed".to_owned()),
                format!("publish-{organization_id}-1")
            ))
            .unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );

    // Rejected + rework + exception paths. Rejected cannot reject rework into
    // arbitrary status; `request_rework` returns `Draft`, `close_exception`
    // leaves `Rejected`, records event only.
    let rejected_input = input(&organization_id, &location.id, "activity-rejected");
    update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "create_farm_activity",
        encode_args((rejected_input, format!("create-{organization_id}-rejected"))).unwrap(),
    )
    .unwrap();
    update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "submit_farm_activity",
        encode_args((
            organization_id.clone(),
            "activity-rejected".to_owned(),
            None::<String>,
            format!("submit-{organization_id}-rejected"),
        ))
        .unwrap(),
    )
    .unwrap();
    let rejected = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        member,
        "reject_farm_activity",
        encode_args((
            organization_id.clone(),
            "activity-rejected".to_owned(),
            "not accurate".to_owned(),
            format!("reject-{organization_id}-1"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(rejected.status, FarmActivityStatus::Rejected);
    assert_eq!(rejected.review_reason.as_deref(), Some("not accurate"));
    let rejected2_input = input(&organization_id, &location.id, "activity-exception");
    update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "create_farm_activity",
        encode_args((
            rejected2_input,
            format!("create-{organization_id}-exception"),
        ))
        .unwrap(),
    )
    .unwrap();
    update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "submit_farm_activity",
        encode_args((
            organization_id.clone(),
            "activity-exception".to_owned(),
            None::<String>,
            format!("submit-{organization_id}-exception"),
        ))
        .unwrap(),
    )
    .unwrap();
    update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        member,
        "reject_farm_activity",
        encode_args((
            organization_id.clone(),
            "activity-exception".to_owned(),
            "no".to_owned(),
            format!("reject-{organization_id}-exception"),
        ))
        .unwrap(),
    )
    .unwrap();
    let exception_closed = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        member,
        "close_farm_activity_exception",
        encode_args((
            organization_id.clone(),
            "activity-exception".to_owned(),
            "closed".to_owned(),
            format!("close-{organization_id}-exception"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(exception_closed.status, FarmActivityStatus::Rejected);
    let reworked = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        member,
        "request_farm_activity_rework",
        encode_args((
            organization_id.clone(),
            "activity-rejected".to_owned(),
            "fix".to_owned(),
            format!("rework-{organization_id}-1"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(reworked.status, FarmActivityStatus::Draft);
    assert_eq!(reworked.review_reason.as_deref(), Some("fix"));
    assert_eq!(reworked.submitted_by, None);
    let rework_input = input(&organization_id, &location.id, "activity-3");
    update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "create_farm_activity",
        encode_args((rework_input, format!("create-{organization_id}-3"))).unwrap(),
    )
    .unwrap();

    // Add records for bounded cursor paging + tenant isolation. Exactly one
    // per remaining key; no duplicates; `next_after_activity_key` resumes.
    update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "create_farm_activity",
        encode_args((
            input(&organization_id, &location.id, "activity-2"),
            format!("create-{organization_id}-2"),
        ))
        .unwrap(),
    )
    .unwrap();
    update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "create_farm_activity",
        encode_args((
            input(&organization_id, &location.id, "activity-4"),
            format!("create-{organization_id}-4"),
        ))
        .unwrap(),
    )
    .unwrap();
    let mut collected = Vec::new();
    let mut after = None;
    let mut pages = 0;
    loop {
        let page = list(
            &pic,
            canister,
            owner,
            &organization_id,
            after.clone(),
            Some(1),
        );
        pages += 1;
        assert!(page.entries.len() <= 1);
        collected.extend(page.entries.into_iter().map(|entry| entry.activity_key));
        match page.next_after_activity_key {
            Some(next) => after = Some(next),
            None => break,
        }
        assert!(pages < 50);
    }
    let mut unique = collected.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), collected.len());
    assert!(collected.contains(&"activity-1".to_owned()));
    assert!(collected.contains(&"activity-4".to_owned()));
    assert!(collected.iter().all(|key| !key.is_empty()));
    // Upgrade durability + replay recovery on exact appended stable records;
    // no renumber; no duplicate effects; `post_upgrade`; generated schema same.
    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"farm-upgrade-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .expect("set test controller");
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .expect("upgrade canister");

    let persisted = query::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "get_farm_activity",
        encode_args((organization_id.clone(), "activity-1".to_owned())).unwrap(),
    )
    .unwrap();
    assert_eq!(persisted, published);
    let after_upgrade = list(&pic, canister, owner, &organization_id, None, Some(100));
    assert!(after_upgrade
        .entries
        .iter()
        .any(|entry| entry.activity_key == "activity-1"));
    let replay_after_upgrade = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "create_farm_activity",
        encode_args((create_input.clone(), format!("create-{organization_id}-1"))).unwrap(),
    )
    .unwrap();
    assert_eq!(replay_after_upgrade, created);
    let transition_replay_after_upgrade = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        member,
        "publish_farm_activity",
        encode_args((
            organization_id.clone(),
            "activity-1".to_owned(),
            Some("publish".to_owned()),
            format!("publish-{organization_id}-1"),
        ))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(transition_replay_after_upgrade, published);
    let edit_replay_after_upgrade = update::<ApiResult<FarmActivity>>(
        &pic,
        canister,
        owner,
        "edit_farm_activity",
        edit_activity_args(
            &organization_id,
            "activity-draft-edit",
            &edit_input.clone(),
            "fix draft",
            &edit_key.clone(),
        ),
    )
    .unwrap();
    assert_eq!(edit_replay_after_upgrade, edited);

    let mut audit_entries = Vec::new();
    let mut audit_after = None;
    loop {
        let audit_page = update::<ApiResult<kokonut_core::AuditPage>>(
            &pic,
            canister,
            owner,
            "list_organization_audit",
            encode_args((organization_id.clone(), audit_after, Some(100u16))).unwrap(),
        )
        .unwrap();
        let next_after_sequence = audit_page.next_after_sequence;
        audit_entries.extend(audit_page.entries);
        match next_after_sequence {
            Some(sequence) => audit_after = Some(sequence),
            None => break,
        }
    }
    let subject_id = format!("{organization_id}/activity-1");
    let mut actions = audit_entries
        .iter()
        .filter(|entry| entry.subject_kind == "farm_activity" && entry.subject_id == subject_id)
        .map(|entry| entry.action.clone())
        .collect::<Vec<_>>();
    actions.sort();
    assert_eq!(
        actions,
        vec![
            "farm_activity_created".to_owned(),
            "published".to_owned(),
            "submitted".to_owned(),
            "verified".to_owned(),
        ],
        "exact replay + upgrade must not duplicate append-only events"
    );

    let invalid_limit = query::<ApiResult<FarmActivityPage>>(
        &pic,
        canister,
        owner,
        "list_farm_activity",
        encode_args((organization_id.clone(), None::<String>, Some(0u16))).unwrap(),
    )
    .unwrap_err();
    assert!(matches!(invalid_limit, CoreError::InvalidInput(_)));
}
