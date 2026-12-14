//! PocketIC coverage for field device, consent, and offline sync records.

use std::path::PathBuf;

use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_edge::{EdgeEnvelope, EdgeProtocol, EdgeReceipt, EdgeReceiptStatus};
use kokonut_evidence::{
    BlobManifest, EncryptionAlgorithm, EncryptionMetadata, PruneDecision, RetentionPolicy,
    StorageProviderKind,
};
use kokonut_field::{
    ConsentStatus, DeviceRegistration, DeviceStatus, OfflineCapture, SyncBatch, SyncReceipt,
    SyncStatus,
};
use kokonut_field_canister::{
    ConsentInput, ConsentRecord, ConsentRevokeInput, DeviceActionInput, DeviceInput,
    EvidenceRecordEnvelope, EvidenceRecordInput, FieldAuditPage, FieldCanisterError,
    StorageProviderInput,
};
use kokonut_identity::MembershipRole;
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;

type ApiResult<T> = Result<T, FieldCanisterError>;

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
            "cannot read the wasm at {}: {error}\nBuild it first with:\n  cargo build --release --target wasm32-unknown-unknown -p kokonut_core -p kokonut_field_canister",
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

fn device_input(organization_id: &str, location_id: &str, device_id: &str) -> DeviceInput {
    DeviceInput {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        device_id: device_id.to_owned(),
        public_key: "device-public-key".to_owned(),
    }
}

fn device_action(organization_id: &str, location_id: &str, device_id: &str) -> DeviceActionInput {
    DeviceActionInput {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        device_id: device_id.to_owned(),
    }
}

fn consent_input(
    organization_id: &str,
    location_id: &str,
    consent_id: &str,
    participant: Principal,
) -> ConsentInput {
    ConsentInput {
        organization_id: organization_id.to_owned(),
        location_id: location_id.to_owned(),
        consent_id: consent_id.to_owned(),
        participant_id: participant.to_text(),
        purpose: "field capture".to_owned(),
        scope: "observations".to_owned(),
        expires_at_ns: None,
    }
}

fn sync_batch(
    organization_id: &str,
    location_id: &str,
    device_id: &str,
    participant: Principal,
    consent_id: &str,
    sequence: u64,
    digest: &str,
) -> SyncBatch {
    SyncBatch {
        batch_id: format!("batch-{sequence}"),
        organization_id: organization_id.to_owned(),
        device_id: device_id.to_owned(),
        source_version: 1,
        captures: vec![OfflineCapture {
            capture_id: format!("capture-{sequence}"),
            device_id: device_id.to_owned(),
            organization_id: organization_id.to_owned(),
            location_id: location_id.to_owned(),
            participant_id: participant.to_text(),
            consent_id: consent_id.to_owned(),
            observation_id: format!("observation-{sequence}"),
            payload_digest: digest.to_owned(),
            sequence,
            captured_at_ns: u64::MAX,
            schema_version: 1,
            source_version: 1,
        }],
    }
}

#[test]
fn field_devices_consent_and_sync_are_scoped_idempotent_and_survive_upgrade() {
    let pic = new_pocket_ic();
    let core = install(&pic, wasm_from("KOKONUT_CORE_WASM", "kokonut_core.wasm"));
    let field = install(
        &pic,
        wasm_from("KOKONUT_FIELD_WASM", "kokonut_field_canister.wasm"),
    );
    let owner = user(b"field-owner");
    let member = user(b"field-member");
    let outsider = user(b"field-outsider");
    set_controller(&pic, core, owner);
    set_controller(&pic, field, owner);

    update::<Result<Principal, CoreError>>(
        &pic,
        core,
        owner,
        "configure_integration_canister",
        encode_args((IntegrationDomain::Field, field)).unwrap(),
    )
    .expect("core trusts field");
    update::<ApiResult<Principal>>(
        &pic,
        field,
        owner,
        "field_configure_core_canister",
        encode_args((core,)).unwrap(),
    )
    .expect("field trusts core");
    create_profile(&pic, core, owner);
    let organization = create_organization(&pic, core, owner, "Kokonut Adelphi", "field-org-1");
    let location = create_location(
        &pic,
        core,
        owner,
        &organization.id,
        "Adelphi North",
        "adelphi-north",
        "field-location-1",
    );
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "field-member-1",
    );

    let pending = update::<ApiResult<DeviceRegistration>>(
        &pic,
        field,
        member,
        "field_register_device",
        encode_args((
            device_input(&organization.id, &location.id, "device-1"),
            "device-key-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member requests device registration");
    assert_eq!(pending.status, DeviceStatus::Pending);
    assert_eq!(pending.requested_by, member.to_text());
    assert!(matches!(
        update::<ApiResult<DeviceRegistration>>(
            &pic,
            field,
            member,
            "field_approve_device",
            encode_args((
                device_action(&organization.id, &location.id, "device-1"),
                "device-approve-self".to_owned()
            ))
            .unwrap(),
        ),
        Err(FieldCanisterError::NotFound)
    ));
    let active = update::<ApiResult<DeviceRegistration>>(
        &pic,
        field,
        owner,
        "field_approve_device",
        encode_args((
            device_action(&organization.id, &location.id, "device-1"),
            "device-approve-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner approves device");
    assert_eq!(active.status, DeviceStatus::Active);
    assert_eq!(active.approved_by, Some(owner.to_text()));
    assert_eq!(
        update::<ApiResult<Vec<DeviceRegistration>>>(
            &pic,
            field,
            member,
            "field_list_devices",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        )
        .expect("member lists devices"),
        vec![active.clone()]
    );
    assert!(matches!(
        update::<ApiResult<Vec<DeviceRegistration>>>(
            &pic,
            field,
            outsider,
            "field_list_devices",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        ),
        Err(FieldCanisterError::NotFound)
    ));

    let consent = update::<ApiResult<ConsentRecord>>(
        &pic,
        field,
        member,
        "field_create_consent",
        encode_args((
            consent_input(&organization.id, &location.id, "consent-1", member),
            "consent-key-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("participant grants own consent");
    assert_eq!(consent.consent.status, ConsentStatus::Granted);
    assert_eq!(
        update::<ApiResult<Vec<ConsentRecord>>>(
            &pic,
            field,
            member,
            "field_list_consents",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        )
        .expect("participant lists own consent"),
        vec![consent.clone()]
    );
    assert!(matches!(
        update::<ApiResult<ConsentRecord>>(
            &pic,
            field,
            owner,
            "field_create_consent",
            encode_args((
                consent_input(&organization.id, &location.id, "consent-owner", member),
                "consent-key-owner".to_owned()
            ))
            .unwrap(),
        ),
        Err(FieldCanisterError::InvalidInput(_))
    ));

    let batch = sync_batch(
        &organization.id,
        &location.id,
        "device-1",
        member,
        "consent-1",
        1,
        HASH_A,
    );
    let accepted = update::<ApiResult<Vec<SyncReceipt>>>(
        &pic,
        field,
        member,
        "field_sync_batch",
        encode_args((batch.clone(), "sync-key-1".to_owned())).unwrap(),
    )
    .expect("member syncs an offline capture");
    assert_eq!(accepted.len(), 1);
    assert_eq!(accepted[0].status, SyncStatus::Accepted);
    assert_eq!(accepted[0].observation_id, "observation-1");
    assert_eq!(
        update::<ApiResult<Vec<SyncReceipt>>>(
            &pic,
            field,
            member,
            "field_sync_batch",
            encode_args((batch.clone(), "sync-key-1".to_owned())).unwrap(),
        )
        .expect("sync replay"),
        accepted
    );
    let duplicate = update::<ApiResult<Vec<SyncReceipt>>>(
        &pic,
        field,
        member,
        "field_sync_batch",
        encode_args((batch.clone(), "sync-key-duplicate".to_owned())).unwrap(),
    )
    .expect("same capture under a new key is a duplicate");
    assert_eq!(duplicate[0].status, SyncStatus::Duplicate);
    let conflict = update::<ApiResult<Vec<SyncReceipt>>>(
        &pic,
        field,
        member,
        "field_sync_batch",
        encode_args((
            sync_batch(
                &organization.id,
                &location.id,
                "device-1",
                member,
                "consent-1",
                1,
                HASH_B,
            ),
            "sync-key-conflict".to_owned(),
        ))
        .unwrap(),
    )
    .expect("changed payload under stable sequence conflicts");
    assert_eq!(conflict[0].status, SyncStatus::Conflict);
    assert_eq!(
        update::<ApiResult<Vec<SyncReceipt>>>(
            &pic,
            field,
            member,
            "field_list_sync_receipts",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "device-1".to_owned(),
                None::<u64>,
                Some(10u16)
            ))
            .unwrap(),
        )
        .expect("member lists sync receipts"),
        vec![accepted[0].clone()]
    );
    assert_eq!(
        update::<ApiResult<Vec<OfflineCapture>>>(
            &pic,
            field,
            member,
            "field_list_captures",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "device-1".to_owned(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        )
        .expect("participant lists own captures")
        .len(),
        1
    );

    let audit = query::<ApiResult<FieldAuditPage>>(
        &pic,
        field,
        owner,
        "field_list_audit",
        encode_args((None::<u64>, None::<u16>)).unwrap(),
    )
    .expect("controller reads field audit");
    for action in [
        "field_device_registered",
        "field_device_approved",
        "field_consent_granted",
        "field_sync_batch",
    ] {
        assert!(
            audit.entries.iter().any(|entry| entry.action == action),
            "missing audit action {action}"
        );
    }
    assert!(matches!(
        query::<ApiResult<FieldAuditPage>>(
            &pic,
            field,
            member,
            "field_list_audit",
            encode_args((None::<u64>, None::<u16>)).unwrap(),
        ),
        Err(FieldCanisterError::NotFound)
    ));

    pic.upgrade_canister(
        field,
        wasm_from("KOKONUT_FIELD_WASM", "kokonut_field_canister.wasm"),
        encode_args(()).unwrap(),
        Some(owner),
    )
    .expect("field state must survive upgrade");
    assert_eq!(
        update::<ApiResult<Vec<SyncReceipt>>>(
            &pic,
            field,
            member,
            "field_sync_batch",
            encode_args((batch.clone(), "sync-key-1".to_owned())).unwrap(),
        )
        .expect("sync replay after upgrade"),
        accepted
    );

    let _: CoreMembership = update::<Result<CoreMembership, CoreError>>(
        &pic,
        core,
        owner,
        "revoke_membership",
        encode_args((
            organization.id.clone(),
            member,
            "field-member-revoke-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner revokes member");
    assert!(matches!(
        update::<ApiResult<Vec<SyncReceipt>>>(
            &pic,
            field,
            member,
            "field_sync_batch",
            encode_args((batch.clone(), "sync-key-1".to_owned())).unwrap(),
        ),
        Err(FieldCanisterError::NotFound)
    ));
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "field-member-readd-1",
    );
    assert_eq!(
        update::<ApiResult<Vec<SyncReceipt>>>(
            &pic,
            field,
            member,
            "field_sync_batch",
            encode_args((batch, "sync-key-1".to_owned())).unwrap(),
        )
        .expect("re-authorized member replays the original sync"),
        accepted
    );

    let revoked = update::<ApiResult<DeviceRegistration>>(
        &pic,
        field,
        owner,
        "field_revoke_device",
        encode_args((
            device_action(&organization.id, &location.id, "device-1"),
            "device-revoke-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner revokes device");
    assert_eq!(revoked.status, DeviceStatus::Revoked);
    let post_revocation_batch = sync_batch(
        &organization.id,
        &location.id,
        "device-1",
        member,
        "consent-1",
        2,
        HASH_A,
    );
    assert!(matches!(
        update::<ApiResult<Vec<SyncReceipt>>>(
            &pic,
            field,
            member,
            "field_sync_batch",
            encode_args((post_revocation_batch, "sync-key-revoked".to_owned())).unwrap(),
        ),
        Err(FieldCanisterError::InvalidInput(_))
    ));

    let withdrawn = update::<ApiResult<ConsentRecord>>(
        &pic,
        field,
        member,
        "field_revoke_consent",
        encode_args((
            ConsentRevokeInput {
                organization_id: organization.id.clone(),
                location_id: location.id.clone(),
                consent_id: "consent-1".to_owned(),
            },
            "consent-revoke-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("participant withdraws consent");
    assert_eq!(withdrawn.consent.status, ConsentStatus::Withdrawn);

    let provider = update::<ApiResult<kokonut_evidence::StorageProviderConfig>>(
        &pic,
        field,
        owner,
        "field_configure_storage_provider",
        encode_args((
            StorageProviderInput {
                provider_id: "provider-1".to_owned(),
                kind: StorageProviderKind::CanisterStable,
                enabled: true,
                endpoint_ref: "canister://field".to_owned(),
                credential_ref: None,
                max_blob_bytes: 1_048_576,
                source_record: "field-provider".to_owned(),
                source_version: 1,
            },
            "provider-key-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("controller configures storage provider");
    assert_eq!(provider.provider_id, "provider-1");
    assert_eq!(
        query::<ApiResult<Vec<kokonut_evidence::StorageProviderConfig>>>(
            &pic,
            field,
            owner,
            "field_list_storage_providers",
            encode_args((None::<String>, Some(10u16))).unwrap(),
        )
        .expect("controller lists storage providers"),
        vec![provider.clone()]
    );
    let manifest = BlobManifest {
        blob_id: "blob-1".to_owned(),
        plaintext_digest: HASH_A.to_owned(),
        ciphertext_digest: HASH_B.to_owned(),
        manifest_root: HASH_A.to_owned(),
        chunk_size: 128,
        chunk_count: 1,
        total_bytes: 128,
        chunk_digests: vec![HASH_A.to_owned()],
        encryption: EncryptionMetadata {
            algorithm: EncryptionAlgorithm::Aes256Gcm,
            key_ref: "key-1".to_owned(),
            nonce: "nonce-1".to_owned(),
            aad_digest: HASH_B.to_owned(),
        },
        created_at_ns: 1,
    };
    let evidence_input = EvidenceRecordInput {
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        provider_id: "provider-1".to_owned(),
        evidence_ref: "evidence-1".to_owned(),
        source_record: "field-source".to_owned(),
        source_version: 1,
        manifest,
        retention: RetentionPolicy {
            retain_until_ns: None,
            jurisdiction: None,
            legal_hold: true,
            reason: "legal hold".to_owned(),
        },
    };
    let evidence = update::<ApiResult<EvidenceRecordEnvelope>>(
        &pic,
        field,
        member,
        "field_create_evidence",
        encode_args((evidence_input.clone(), "evidence-key-1".to_owned())).unwrap(),
    )
    .expect("member records evidence manifest");
    assert_eq!(evidence.evidence.created_by, member.to_text());
    assert_eq!(
        update::<ApiResult<EvidenceRecordEnvelope>>(
            &pic,
            field,
            member,
            "field_create_evidence",
            encode_args((evidence_input.clone(), "evidence-key-1".to_owned())).unwrap(),
        )
        .expect("evidence replay"),
        evidence
    );
    assert_eq!(
        update::<ApiResult<EvidenceRecordEnvelope>>(
            &pic,
            field,
            member,
            "field_get_evidence",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "evidence-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("member reads evidence"),
        evidence
    );
    assert_eq!(
        update::<ApiResult<Vec<EvidenceRecordEnvelope>>>(
            &pic,
            field,
            member,
            "field_list_evidence",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        )
        .expect("member lists evidence"),
        vec![evidence.clone()]
    );
    assert_eq!(
        update::<ApiResult<PruneDecision>>(
            &pic,
            field,
            member,
            "field_evidence_prune_decision",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "evidence-1".to_owned()
            ))
            .unwrap(),
        )
        .expect("legal hold blocks pruning"),
        PruneDecision::BlockedLegalHold
    );

    let _: CoreMembership = update::<Result<CoreMembership, CoreError>>(
        &pic,
        core,
        owner,
        "revoke_membership",
        encode_args((
            organization.id.clone(),
            member,
            "field-evidence-revoke-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner revokes member");
    assert!(matches!(
        update::<ApiResult<EvidenceRecordEnvelope>>(
            &pic,
            field,
            member,
            "field_create_evidence",
            encode_args((evidence_input.clone(), "evidence-key-1".to_owned())).unwrap(),
        ),
        Err(FieldCanisterError::NotFound)
    ));
    add_member(
        &pic,
        core,
        owner,
        &organization.id,
        member,
        "field-evidence-readd-1",
    );
    assert_eq!(
        update::<ApiResult<EvidenceRecordEnvelope>>(
            &pic,
            field,
            member,
            "field_create_evidence",
            encode_args((evidence_input.clone(), "evidence-key-1".to_owned())).unwrap(),
        )
        .expect("re-authorized member replays evidence"),
        evidence
    );

    let _edge_device = update::<ApiResult<DeviceRegistration>>(
        &pic,
        field,
        member,
        "field_register_device",
        encode_args((
            device_input(&organization.id, &location.id, "device-edge"),
            "device-edge-key-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("member registers edge device");
    let edge_device = update::<ApiResult<DeviceRegistration>>(
        &pic,
        field,
        owner,
        "field_approve_device",
        encode_args((
            device_action(&organization.id, &location.id, "device-edge"),
            "device-edge-approve-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner approves edge device");
    assert_eq!(edge_device.status, DeviceStatus::Active);
    let envelope = EdgeEnvelope {
        payload_id: "payload-1".to_owned(),
        device_id: "device-edge".to_owned(),
        organization_id: organization.id.clone(),
        location_id: location.id.clone(),
        protocol: EdgeProtocol::HttpJson,
        schema_version: 1,
        source_version: 1,
        sequence: 1,
        payload_digest: HASH_A.to_owned(),
        payload_bytes: 128,
        captured_at_ns: u64::MAX,
        source_record: "sensor".to_owned(),
    };
    let accepted = update::<ApiResult<EdgeReceipt>>(
        &pic,
        field,
        member,
        "field_ingest_edge",
        encode_args((envelope.clone(), "edge-key-1".to_owned())).unwrap(),
    )
    .expect("member ingests edge envelope");
    assert_eq!(accepted.status, EdgeReceiptStatus::Accepted);
    assert_eq!(
        update::<ApiResult<EdgeReceipt>>(
            &pic,
            field,
            member,
            "field_ingest_edge",
            encode_args((envelope.clone(), "edge-key-1".to_owned())).unwrap(),
        )
        .expect("edge replay"),
        accepted
    );
    let duplicate = update::<ApiResult<EdgeReceipt>>(
        &pic,
        field,
        member,
        "field_ingest_edge",
        encode_args((envelope.clone(), "edge-key-duplicate".to_owned())).unwrap(),
    )
    .expect("same edge event is duplicate");
    assert_eq!(duplicate.status, EdgeReceiptStatus::Duplicate);
    let mut changed = envelope.clone();
    changed.payload_digest = HASH_B.to_owned();
    let conflict = update::<ApiResult<EdgeReceipt>>(
        &pic,
        field,
        member,
        "field_ingest_edge",
        encode_args((changed, "edge-key-conflict".to_owned())).unwrap(),
    )
    .expect("changed edge payload conflicts");
    assert_eq!(conflict.status, EdgeReceiptStatus::Conflict);
    assert_eq!(
        update::<ApiResult<Vec<EdgeReceipt>>>(
            &pic,
            field,
            member,
            "field_list_edge_receipts",
            encode_args((
                organization.id.clone(),
                location.id.clone(),
                "device-edge".to_owned(),
                None::<String>,
                Some(10u16)
            ))
            .unwrap(),
        )
        .expect("member lists edge receipts"),
        vec![accepted.clone()]
    );
    let _ = update::<ApiResult<DeviceRegistration>>(
        &pic,
        field,
        owner,
        "field_revoke_device",
        encode_args((
            device_action(&organization.id, &location.id, "device-edge"),
            "device-edge-revoke-1".to_owned(),
        ))
        .unwrap(),
    )
    .expect("owner revokes edge device");
    let mut after_revocation = envelope.clone();
    after_revocation.payload_id = "payload-2".to_owned();
    after_revocation.sequence = 2;
    assert!(matches!(
        update::<ApiResult<EdgeReceipt>>(
            &pic,
            field,
            member,
            "field_ingest_edge",
            encode_args((after_revocation, "edge-key-revoked".to_owned())).unwrap(),
        ),
        Err(FieldCanisterError::InvalidInput(_))
    ));
}
