//! PocketIC coverage for the provider canister: configs, typed requests,
//! deterministic sandbox receipts, independent disposition, paging, audit,
//! replay/conflict, cross-tenant denial, and upgrade persistence.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_identity::MembershipRole;
use kokonut_provider_canister::{
    ProviderAuditPage, ProviderCanisterError, ProviderConfigInput, ProviderConfigRecord,
    ProviderDispositionInput, ProviderRequestInput, ProviderRequestRecord,
};
use kokonut_workflow::adapter::{AdapterDeliveryState, HumanDisposition, ReconciliationResult};
use kokonut_workflow::provider::{
    ProviderConfig, ProviderKind, ProviderOperation, ProviderRequest,
};
use kokonut_workflow::provider_sandbox::{HttpMethod, ProviderRequestSpec, ProviderRetryDecision};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;

type ApiResult<T> = Result<T, ProviderCanisterError>;

const HASH_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const HASH_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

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
            "cannot read the wasm at {}: {error}\nBuild it first with:\n  cargo build --release --target wasm32-unknown-unknown -p kokonut_core -p kokonut_provider_canister",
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
    Provider,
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

fn revoke_member(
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
        "revoke_membership",
        encode_args((organization_id.to_owned(), member, key.to_owned())).unwrap(),
    )
    .expect("membership revoked");
}

fn config_input(
    organization_id: &str,
    location_id: &str,
    provider_id: &str,
    kind: ProviderKind,
) -> ProviderConfigInput {
    ProviderConfigInput {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        config: ProviderConfig {
            provider_id: provider_id.to_owned(),
            kind,
            enabled: true,
            endpoint_ref: "endpoint-ref".to_owned(),
            credential_ref: Some("credential-ref".to_owned()),
            max_payload_bytes: 4096,
            timeout_seconds: 30,
            source_record: "source-record".to_owned(),
            source_version: 1,
        },
    }
}

fn request_input(
    organization_id: &str,
    location_id: &str,
    provider_id: &str,
    request_key: &str,
    outcome: AdapterDeliveryState,
) -> ProviderRequestInput {
    ProviderRequestInput {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        request: ProviderRequest {
            provider_id: provider_id.to_owned(),
            operation: ProviderOperation::Deliver,
            tenant_scope: organization_id.to_owned(),
            idempotency_key: request_key.to_owned(),
            source_record: "source-record".to_owned(),
            source_version: 1,
            payload_digest: HASH_A.to_owned(),
            payload_bytes: 128,
            credential_ref: Some("credential-ref".to_owned()),
        },
        request_spec: ProviderRequestSpec {
            method: HttpMethod::Post,
            path: "/v1/alerts".to_owned(),
            header_names: vec!["content-type".to_owned()],
            body_digest: HASH_B.to_owned(),
        },
        outcome,
    }
}

fn register_config(
    pic: &PocketIc,
    provider: Principal,
    caller: Principal,
    input: ProviderConfigInput,
    key: &str,
) -> ApiResult<ProviderConfigRecord> {
    update::<ApiResult<ProviderConfigRecord>>(
        pic,
        provider,
        caller,
        "provider_register_config",
        encode_args((input, key.to_owned())).unwrap(),
    )
}

#[test]
fn provider_canister_is_authorized_replayed_reconciled_and_survives_upgrade() {
    let pic = new_pocket_ic();
    let core = install(&pic, wasm_from("KOKONUT_CORE_WASM", "kokonut_core.wasm"));
    let provider = install(
        &pic,
        wasm_from("KOKONUT_PROVIDER_WASM", "kokonut_provider_canister.wasm"),
    );
    let owner = user(b"provider-owner");
    let member = user(b"provider-member");
    let outsider = user(b"provider-outsider");
    let other_owner = user(b"provider-other-owner");
    set_controller(&pic, core, owner);
    set_controller(&pic, provider, owner);

    update::<Result<Principal, CoreError>>(
        &pic,
        core,
        owner,
        "configure_integration_canister",
        encode_args((IntegrationDomain::Provider, provider)).unwrap(),
    )
    .expect("core trusts provider");
    update::<ApiResult<Principal>>(
        &pic,
        provider,
        owner,
        "provider_configure_core_canister",
        encode_args((core,)).unwrap(),
    )
    .expect("provider trusts core");
    assert!(matches!(
        query::<ApiResult<Principal>>(
            &pic,
            provider,
            outsider,
            "provider_core_canister",
            encode_args(()).unwrap(),
        ),
        Err(ProviderCanisterError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<Principal>>(
            &pic,
            provider,
            owner,
            "provider_configure_core_canister",
            encode_args((Principal::anonymous(),)).unwrap(),
        ),
        Err(ProviderCanisterError::InvalidInput(_))
    ));

    create_profile(&pic, core, owner);
    let organization = create_organization(&pic, core, owner, "Kokonut Adelphi", "provider-org-1");
    let location = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "Adelphi North",
        "adelphi-north",
        "provider-location-1",
    );
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "provider-member-1",
    );
    create_profile(&pic, core, other_owner);
    let other_organization =
        create_organization(&pic, core, other_owner, "Other Org", "provider-org-2");
    let other_location = create_location(
        &pic,
        core,
        other_owner,
        &other_organization.id,
        "Other North",
        "other-north",
        "provider-location-2",
    );

    assert!(matches!(
        register_config(
            &pic,
            provider,
            outsider,
            config_input(
                &organization.id,
                &location.id,
                "provider-1",
                ProviderKind::WebhookAlert
            ),
            "config-key-outsider"
        ),
        Err(ProviderCanisterError::NotFound)
    ));
    assert!(matches!(
        register_config(
            &pic,
            provider,
            member,
            config_input(
                &organization.id,
                &location.id,
                "provider-1",
                ProviderKind::WebhookAlert
            ),
            "config-key-member"
        ),
        Err(ProviderCanisterError::NotFound)
    ));
    let first_config = register_config(
        &pic,
        provider,
        owner,
        config_input(
            &organization.id,
            &location.id,
            "provider-1",
            ProviderKind::WebhookAlert,
        ),
        "config-key-1",
    )
    .expect("owner registers config");
    assert_eq!(first_config.config.provider_id, "provider-1");
    assert_eq!(first_config.created_by, owner.to_text());
    assert_eq!(
        register_config(
            &pic,
            provider,
            owner,
            config_input(
                &organization.id,
                &location.id,
                "provider-1",
                ProviderKind::WebhookAlert,
            ),
            "config-key-1"
        )
        .expect("config replay"),
        first_config
    );
    let mut changed_config = config_input(
        &organization.id,
        &location.id,
        "provider-1",
        ProviderKind::WebhookAlert,
    );
    changed_config.config.timeout_seconds = 60;
    assert!(matches!(
        register_config(&pic, provider, owner, changed_config, "config-key-1"),
        Err(ProviderCanisterError::IdempotencyConflict)
    ));
    assert!(matches!(
        register_config(
            &pic,
            provider,
            owner,
            config_input(
                &organization.id,
                &location.id,
                "provider-1",
                ProviderKind::WebhookAlert
            ),
            "config-key-duplicate"
        ),
        Err(ProviderCanisterError::AlreadyExists)
    ));
    let second_config = register_config(
        &pic,
        provider,
        owner,
        config_input(
            &organization.id,
            &location.id,
            "provider-2",
            ProviderKind::EmailNotification,
        ),
        "config-key-2",
    )
    .expect("second config");
    assert_eq!(
        update::<ApiResult<Vec<ProviderConfigRecord>>>(
            &pic,
            provider,
            member,
            "provider_list_configs",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(1u16)
            ))
            .unwrap(),
        )
        .expect("member pages configs"),
        vec![first_config.clone()]
    );
    assert_eq!(
        update::<ApiResult<Vec<ProviderConfigRecord>>>(
            &pic,
            provider,
            member,
            "provider_list_configs",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                Some("provider-1".to_owned()),
                Some(1u16)
            ))
            .unwrap(),
        )
        .expect("second config page"),
        vec![second_config.clone()]
    );
    assert!(matches!(
        update::<ApiResult<Vec<ProviderConfigRecord>>>(
            &pic,
            provider,
            member,
            "provider_list_configs",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(0u16)
            ))
            .unwrap(),
        ),
        Err(ProviderCanisterError::InvalidInput(_))
    ));
    assert_eq!(
        update::<ApiResult<ProviderConfigRecord>>(
            &pic,
            provider,
            member,
            "provider_get_config",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "provider-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("member reads config"),
        first_config
    );
    assert!(matches!(
        update::<ApiResult<ProviderConfigRecord>>(
            &pic,
            provider,
            other_owner,
            "provider_get_config",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "provider-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(ProviderCanisterError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<ProviderConfigRecord>>(
            &pic,
            provider,
            owner,
            "provider_get_config",
            encode_args((
                other_organization.id.clone(),
                other_location.id.clone(),
                "provider-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(ProviderCanisterError::NotFound)
    ));

    let mut update_input = config_input(
        &organization.id,
        &location.id,
        "provider-1",
        ProviderKind::WebhookAlert,
    );
    update_input.config.timeout_seconds = 60;
    let updated_config = update::<ApiResult<ProviderConfigRecord>>(
        &pic,
        provider,
        owner,
        "provider_update_config",
        encode_args((update_input.clone(), "config-update-1".to_owned())).unwrap(),
    )
    .expect("owner updates config");
    assert_eq!(updated_config.config.timeout_seconds, 60);
    assert_eq!(updated_config.updated_by, owner.to_text());
    assert_eq!(
        update::<ApiResult<ProviderConfigRecord>>(
            &pic,
            provider,
            owner,
            "provider_update_config",
            encode_args((update_input, "config-update-1".to_owned())).unwrap(),
        )
        .expect("config update replay"),
        updated_config
    );

    let mut disabled_config = config_input(
        &organization.id,
        &location.id,
        "provider-2",
        ProviderKind::EmailNotification,
    );
    disabled_config.config.enabled = false;
    update::<ApiResult<ProviderConfigRecord>>(
        &pic,
        provider,
        owner,
        "provider_update_config",
        encode_args((disabled_config, "config-update-2".to_owned())).unwrap(),
    )
    .expect("owner disables second config");

    let confirmed_input = request_input(
        &organization.id,
        &location.id,
        "provider-1",
        "request-1",
        AdapterDeliveryState::Confirmed,
    );
    assert!(matches!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            member,
            "provider_submit_request",
            encode_args((confirmed_input.clone(), "submit-key-member".to_owned())).unwrap(),
        ),
        Err(ProviderCanisterError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            owner,
            "provider_submit_request",
            encode_args((
                request_input(
                    &organization.id,
                    &location.id,
                    "provider-2",
                    "request-disabled",
                    AdapterDeliveryState::Confirmed
                ),
                "submit-key-disabled".to_owned()
            ))
            .unwrap(),
        ),
        Err(ProviderCanisterError::InvalidInput(_))
    ));
    let mut wrong_tenant = confirmed_input.clone();
    wrong_tenant.request.tenant_scope = other_organization.id.clone();
    assert!(matches!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            owner,
            "provider_submit_request",
            encode_args((wrong_tenant, "submit-key-tenant".to_owned())).unwrap(),
        ),
        Err(ProviderCanisterError::InvalidInput(_))
    ));
    let confirmed = update::<ApiResult<ProviderRequestRecord>>(
        &pic,
        provider,
        owner,
        "provider_submit_request",
        encode_args((confirmed_input.clone(), "submit-key-1".to_owned())).unwrap(),
    )
    .expect("owner submits confirmed request");
    assert_eq!(
        confirmed.response.provider_response.state,
        AdapterDeliveryState::Confirmed
    );
    assert_eq!(confirmed.retry_decision, ProviderRetryDecision::NoRetry);
    assert_eq!(
        confirmed.response.provider_response.human_disposition,
        HumanDisposition::NotRequired
    );
    assert_eq!(
        confirmed.response.provider_response.reconciliation_result,
        ReconciliationResult::Confirmed
    );
    assert!(confirmed
        .response
        .provider_response
        .external_reference
        .as_deref()
        .is_some_and(|reference| reference.starts_with("sandbox://")));
    assert!(confirmed.human_review.is_none());
    assert_eq!(confirmed.recorded_by, owner.to_text());
    assert_eq!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            owner,
            "provider_submit_request",
            encode_args((confirmed_input.clone(), "submit-key-1".to_owned())).unwrap(),
        )
        .expect("request replay"),
        confirmed
    );
    let mut changed_request = confirmed_input.clone();
    changed_request.request.payload_bytes = 256;
    assert!(matches!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            owner,
            "provider_submit_request",
            encode_args((changed_request, "submit-key-1".to_owned())).unwrap(),
        ),
        Err(ProviderCanisterError::IdempotencyConflict)
    ));
    assert_eq!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            owner,
            "provider_submit_request",
            encode_args((confirmed_input.clone(), "submit-key-2".to_owned())).unwrap(),
        )
        .expect("stable request key returns existing record"),
        confirmed
    );
    let mut conflicting_outcome = confirmed_input;
    conflicting_outcome.outcome = AdapterDeliveryState::RetryableFailure;
    assert!(matches!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            owner,
            "provider_submit_request",
            encode_args((conflicting_outcome, "submit-key-3".to_owned())).unwrap(),
        ),
        Err(ProviderCanisterError::IdempotencyConflict)
    ));

    let retryable = update::<ApiResult<ProviderRequestRecord>>(
        &pic,
        provider,
        owner,
        "provider_submit_request",
        encode_args((
            request_input(
                &organization.id,
                &location.id,
                "provider-1",
                "request-2",
                AdapterDeliveryState::RetryableFailure,
            ),
            "submit-key-4".to_owned(),
        ))
        .unwrap(),
    )
    .expect("retryable request");
    assert_eq!(retryable.retry_decision, ProviderRetryDecision::Retry);
    assert_eq!(
        retryable.response.provider_response.human_disposition,
        HumanDisposition::Required
    );
    assert_eq!(
        retryable.response.provider_response.reconciliation_result,
        ReconciliationResult::RequiresHuman
    );

    let requires_human = update::<ApiResult<ProviderRequestRecord>>(
        &pic,
        provider,
        owner,
        "provider_submit_request",
        encode_args((
            request_input(
                &organization.id,
                &location.id,
                "provider-1",
                "request-3",
                AdapterDeliveryState::RequiresHuman,
            ),
            "submit-key-5".to_owned(),
        ))
        .unwrap(),
    )
    .expect("requires-human request");
    assert_eq!(requires_human.retry_decision, ProviderRetryDecision::Human);
    assert_eq!(
        requires_human.response.provider_response.human_disposition,
        HumanDisposition::PendingReview
    );

    assert_eq!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            member,
            "provider_get_request",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "provider-1".to_owned(),
                "request-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("member reads request"),
        confirmed
    );
    assert!(matches!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            other_owner,
            "provider_get_request",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "provider-1".to_owned(),
                "request-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(ProviderCanisterError::NotFound)
    ));
    let request_page = update::<ApiResult<Vec<ProviderRequestRecord>>>(
        &pic,
        provider,
        member,
        "provider_list_requests",
        encode_args((
            organization.id.clone(),
            location.id.clone(),
            "provider-1".to_owned(),
            None::<String>,
            Some(1u16),
        ))
        .unwrap(),
    )
    .expect("member pages requests");
    assert_eq!(request_page, vec![confirmed.clone()]);
    let next_page = update::<ApiResult<Vec<ProviderRequestRecord>>>(
        &pic,
        provider,
        member,
        "provider_list_requests",
        encode_args((
            organization.id.clone(),
            location.id.clone(),
            "provider-1".to_owned(),
            Some("request-1".to_owned()),
            Some(1u16),
        ))
        .unwrap(),
    )
    .expect("second request page");
    assert_eq!(next_page, vec![retryable.clone()]);

    assert!(matches!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            owner,
            "provider_record_disposition",
            encode_args((
                ProviderDispositionInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    provider_id: "provider-1".to_owned(),
                    request_idempotency_key: "request-1".to_owned(),
                    disposition: HumanDisposition::Rejected,
                    reason: "self review".to_owned(),
                },
                "disposition-self-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(ProviderCanisterError::InvalidInput(_))
    ));
    assert!(matches!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            member,
            "provider_record_disposition",
            encode_args((
                ProviderDispositionInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    provider_id: "provider-1".to_owned(),
                    request_idempotency_key: "request-1".to_owned(),
                    disposition: HumanDisposition::Rejected,
                    reason: "not required".to_owned(),
                },
                "disposition-not-required-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(ProviderCanisterError::InvalidInput(_))
    ));
    assert!(matches!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            member,
            "provider_record_disposition",
            encode_args((
                ProviderDispositionInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    provider_id: "provider-1".to_owned(),
                    request_idempotency_key: "request-3".to_owned(),
                    disposition: HumanDisposition::ApprovedReplay,
                    reason: "not retryable".to_owned(),
                },
                "disposition-invalid-retry-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(ProviderCanisterError::InvalidInput(_))
    ));
    let disposition_input = ProviderDispositionInput {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        provider_id: "provider-1".to_owned(),
        request_idempotency_key: "request-2".to_owned(),
        disposition: HumanDisposition::ApprovedReplay,
        reason: "independent replay decision".to_owned(),
    };
    let reviewed = update::<ApiResult<ProviderRequestRecord>>(
        &pic,
        provider,
        member,
        "provider_record_disposition",
        encode_args((disposition_input.clone(), "disposition-key-1".to_owned())).unwrap(),
    )
    .expect("member independently disposes retryable request");
    let human_review = reviewed.human_review.as_ref().expect("human review");
    assert_eq!(human_review.disposition, HumanDisposition::ApprovedReplay);
    assert_eq!(human_review.reviewed_by, member.to_text());
    assert_eq!(human_review.reason, "independent replay decision");
    assert_eq!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            member,
            "provider_record_disposition",
            encode_args((disposition_input.clone(), "disposition-key-1".to_owned())).unwrap(),
        )
        .expect("disposition replay"),
        reviewed
    );
    let mut changed_disposition = disposition_input;
    changed_disposition.reason = "changed reason".to_owned();
    assert!(matches!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            member,
            "provider_record_disposition",
            encode_args((changed_disposition, "disposition-key-1".to_owned())).unwrap(),
        ),
        Err(ProviderCanisterError::IdempotencyConflict)
    ));
    assert!(matches!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            member,
            "provider_record_disposition",
            encode_args((
                ProviderDispositionInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    provider_id: "provider-1".to_owned(),
                    request_idempotency_key: "request-2".to_owned(),
                    disposition: HumanDisposition::Rejected,
                    reason: "second decision".to_owned(),
                },
                "disposition-key-2".to_owned()
            ))
            .unwrap(),
        ),
        Err(ProviderCanisterError::InvalidInput(_))
    ));
    assert!(matches!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            outsider,
            "provider_record_disposition",
            encode_args((
                ProviderDispositionInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    provider_id: "provider-1".to_owned(),
                    request_idempotency_key: "request-3".to_owned(),
                    disposition: HumanDisposition::Rejected,
                    reason: "outsider".to_owned(),
                },
                "disposition-outsider-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(ProviderCanisterError::NotFound)
    ));

    let audit = query::<ApiResult<ProviderAuditPage>>(
        &pic,
        provider,
        owner,
        "provider_list_audit",
        encode_args((None::<u64>, None::<u16>)).unwrap(),
    )
    .expect("controller reads provider audit");
    for action in [
        "provider_core_configured",
        "provider_config_registered",
        "provider_config_updated",
        "provider_request_recorded",
        "provider_disposition_recorded",
    ] {
        assert!(
            audit.entries.iter().any(|entry| entry.action == action),
            "missing audit action {action}"
        );
    }
    let audit_page = query::<ApiResult<ProviderAuditPage>>(
        &pic,
        provider,
        owner,
        "provider_list_audit",
        encode_args((None::<u64>, Some(2u16))).unwrap(),
    )
    .expect("audit page");
    assert_eq!(audit_page.entries.len(), 2);
    assert_eq!(
        audit_page.next_after_sequence,
        audit_page.entries.last().map(|entry| entry.sequence)
    );
    assert!(matches!(
        query::<ApiResult<ProviderAuditPage>>(
            &pic,
            provider,
            member,
            "provider_list_audit",
            encode_args((None::<u64>, None::<u16>)).unwrap(),
        ),
        Err(ProviderCanisterError::NotFound)
    ));

    pic.upgrade_canister(
        provider,
        wasm_from("KOKONUT_PROVIDER_WASM", "kokonut_provider_canister.wasm"),
        encode_args(()).unwrap(),
        Some(owner),
    )
    .expect("provider state must survive upgrade");
    assert_eq!(
        update::<ApiResult<ProviderConfigRecord>>(
            &pic,
            provider,
            member,
            "provider_get_config",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "provider-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("config survives upgrade"),
        updated_config
    );
    assert_eq!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            member,
            "provider_get_request",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "provider-1".to_owned(),
                "request-2".to_owned()
            ))
            .unwrap(),
        )
        .expect("request and disposition survive upgrade"),
        reviewed
    );
    assert_eq!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            member,
            "provider_record_disposition",
            encode_args((
                ProviderDispositionInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    provider_id: "provider-1".to_owned(),
                    request_idempotency_key: "request-2".to_owned(),
                    disposition: HumanDisposition::ApprovedReplay,
                    reason: "independent replay decision".to_owned(),
                },
                "disposition-key-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("disposition receipt survives upgrade"),
        reviewed
    );

    revoke_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "provider-member-revoke-1",
    );
    assert!(matches!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            member,
            "provider_get_request",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "provider-1".to_owned(),
                "request-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(ProviderCanisterError::NotFound)
    ));
    assert!(matches!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            member,
            "provider_record_disposition",
            encode_args((
                ProviderDispositionInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    provider_id: "provider-1".to_owned(),
                    request_idempotency_key: "request-2".to_owned(),
                    disposition: HumanDisposition::ApprovedReplay,
                    reason: "independent replay decision".to_owned(),
                },
                "disposition-key-1".to_owned()
            ))
            .unwrap(),
        ),
        Err(ProviderCanisterError::NotFound)
    ));
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "provider-member-readd-1",
    );
    assert_eq!(
        update::<ApiResult<ProviderRequestRecord>>(
            &pic,
            provider,
            member,
            "provider_record_disposition",
            encode_args((
                ProviderDispositionInput {
                    organization_id: organization.id.clone(),
                    location_id: location.id.clone(),
                    provider_id: "provider-1".to_owned(),
                    request_idempotency_key: "request-2".to_owned(),
                    disposition: HumanDisposition::ApprovedReplay,
                    reason: "independent replay decision".to_owned(),
                },
                "disposition-key-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("re-authorized reviewer replays original disposition"),
        reviewed
    );
}
