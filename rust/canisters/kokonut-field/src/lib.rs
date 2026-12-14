//! `kokonut_field` canister: device identity, consent, offline capture, and
//! deterministic sync receipts. Core remains the identity/membership
//! authority; this canister never creates observations or external effects.

use std::cell::RefCell;
use std::ops::Bound as RangeBound;

use candid::{CandidType, Principal};
use ic_cdk::{api, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    storable::Bound,
    DefaultMemoryImpl, StableBTreeMap, StableCell, Storable,
};
use kokonut_edge::{EdgeEnvelope, EdgeReceipt, EdgeReceiptStatus};
use kokonut_evidence::{
    BlobManifest, EvidenceRecord, PruneDecision, RetentionPolicy, StorageProviderConfig,
    StorageProviderKind, MAX_BLOB_BYTES, MAX_CHUNKS,
};
use kokonut_field::{
    ConsentGrant, DeviceRegistration, OfflineCapture, SyncBatch, SyncReceipt, SyncStatus,
};
use kokonut_identity::MembershipRole;
use kokonut_policy::{role_grants, Capability};
use kokonut_storage::{decode_current, encode, CURRENT_RECORD_VERSION, FIRST_SUPPORTED_VERSION};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

const AUDIT_PAGE_DEFAULT: u16 = 25;
const AUDIT_PAGE_MAX: u16 = 100;
const MAX_IDEMPOTENCY_KEY_BYTES: usize = 128;

mod memory_id {
    pub const CORE_CANISTER: u8 = 0;
    pub const DEVICES: u8 = 1;
    pub const CONSENTS: u8 = 2;
    pub const CAPTURES: u8 = 3;
    pub const SYNC_RECEIPTS: u8 = 4;
    pub const EVIDENCE_RECORDS: u8 = 5;
    pub const IDEMPOTENCY_RECEIPTS: u8 = 6;
    pub const AUDIT_EVENTS: u8 = 7;
    pub const AUDIT_COUNTER: u8 = 8;
    pub const DEVICE_SEQUENCE: u8 = 9;
    pub const STORAGE_PROVIDERS: u8 = 10;
    pub const EDGE_RECEIPTS: u8 = 11;
}

type Memory = VirtualMemory<DefaultMemoryImpl>;
type ApiResult<T> = Result<T, FieldCanisterError>;

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum FieldCanisterError {
    AnonymousCaller,
    InvalidInput(String),
    NotFound,
    AlreadyExists,
    IdempotencyConflict,
    StorageError,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Deserialize)]
enum CoreError {
    AnonymousCaller,
    InvalidInput(String),
    NotFound,
    AlreadyExists,
    IdempotencyConflict,
    StorageError,
    UnsupportedRecordVersion(u16),
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum IntegrationDomain {
    Strategy,
    Analytics,
    Field,
    Import,
}

#[derive(Clone)]
struct StableBytes(Vec<u8>);

impl Storable for StableBytes {
    fn to_bytes(&self) -> std::borrow::Cow<'_, [u8]> {
        std::borrow::Cow::Borrowed(&self.0)
    }

    fn from_bytes(bytes: std::borrow::Cow<'_, [u8]>) -> Self {
        Self(bytes.into_owned())
    }

    fn into_bytes(self) -> Vec<u8> {
        self.0
    }

    const BOUND: Bound = Bound::Bounded {
        max_size: 64 * 1024,
        is_fixed_size: false,
    };
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DeviceInput {
    pub organization_id: String,
    pub location_id: String,
    pub device_id: String,
    pub public_key: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DeviceActionInput {
    pub organization_id: String,
    pub location_id: String,
    pub device_id: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ConsentInput {
    pub organization_id: String,
    pub location_id: String,
    pub consent_id: String,
    pub participant_id: String,
    pub purpose: String,
    pub scope: String,
    pub expires_at_ns: Option<u64>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ConsentRecord {
    pub location_id: String,
    pub consent: ConsentGrant,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ConsentRevokeInput {
    pub organization_id: String,
    pub location_id: String,
    pub consent_id: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StorageProviderInput {
    pub provider_id: String,
    pub kind: StorageProviderKind,
    pub enabled: bool,
    pub endpoint_ref: String,
    pub credential_ref: Option<String>,
    pub max_blob_bytes: u64,
    pub source_record: String,
    pub source_version: u32,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EvidenceRecordInput {
    pub organization_id: String,
    pub location_id: String,
    pub provider_id: String,
    pub evidence_ref: String,
    pub source_record: String,
    pub source_version: u32,
    pub manifest: BlobManifest,
    pub retention: RetentionPolicy,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EvidenceRecordEnvelope {
    pub provider_id: String,
    pub evidence: EvidenceRecord,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FieldAuditEntry {
    pub sequence: u64,
    pub actor: Principal,
    pub action: String,
    pub subject_id: String,
    pub occurred_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FieldAuditPage {
    pub entries: Vec<FieldAuditEntry>,
    pub next_after_sequence: Option<u64>,
    pub scanned: u32,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StorageState {
    pub first_supported_version: u16,
    pub current_record_version: u16,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct FieldReceipt<I, R> {
    input: I,
    result: R,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static CORE_CANISTER: RefCell<StableCell<Principal, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::CORE_CANISTER)), Principal::anonymous()))
    );
    static DEVICES: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::DEVICES))))
    );
    static CONSENTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::CONSENTS))))
    );
    static CAPTURES: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::CAPTURES))))
    );
    static SYNC_RECEIPTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::SYNC_RECEIPTS))))
    );
    static IDEMPOTENCY_RECEIPTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::IDEMPOTENCY_RECEIPTS))))
    );
    static AUDIT_EVENTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::AUDIT_EVENTS))))
    );
    static AUDIT_COUNTER: RefCell<StableCell<u64, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::AUDIT_COUNTER)), 0))
    );
    static DEVICE_SEQUENCE: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::DEVICE_SEQUENCE))))
    );
    static EVIDENCE_RECORDS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::EVIDENCE_RECORDS))))
    );
    static STORAGE_PROVIDERS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::STORAGE_PROVIDERS))))
    );
    static EDGE_RECEIPTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::EDGE_RECEIPTS))))
    );
}

fn encode_record<T: Serialize>(payload: &T) -> ApiResult<Vec<u8>> {
    encode(payload).map_err(|_| FieldCanisterError::StorageError)
}

fn decode<T: DeserializeOwned>(bytes: &[u8]) -> ApiResult<T> {
    decode_current(bytes).map_err(|_| FieldCanisterError::StorageError)
}

fn authenticated_caller() -> ApiResult<Principal> {
    let caller = api::msg_caller();
    if caller == Principal::anonymous() {
        return Err(FieldCanisterError::AnonymousCaller);
    }
    Ok(caller)
}

fn field_controller() -> ApiResult<Principal> {
    let caller = authenticated_caller()?;
    if !api::is_controller(&caller) {
        return Err(FieldCanisterError::NotFound);
    }
    Ok(caller)
}

fn validate_idempotency_key(key: &str) -> ApiResult<()> {
    if key.len() < 8
        || key.len() > MAX_IDEMPOTENCY_KEY_BYTES
        || !key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
    {
        return Err(FieldCanisterError::InvalidInput(
            "idempotency key must be 8–128 ASCII letters, digits, '-', '_' or '.'".to_owned(),
        ));
    }
    Ok(())
}

fn checked_id(value: &str, field: &str) -> ApiResult<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > 120 {
        return Err(FieldCanisterError::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
        )));
    }
    Ok(value.to_owned())
}

fn receipt_key(operation: &str, caller: Principal, key: &str) -> String {
    format!("{operation}:{}:{key}", caller.to_text())
}

fn device_key(organization_id: &str, device_id: &str) -> String {
    format!("device:{organization_id}:{device_id}")
}

fn consent_key(organization_id: &str, consent_id: &str) -> String {
    format!("consent:{organization_id}:{consent_id}")
}

fn capture_key(organization_id: &str, device_id: &str, capture_id: &str) -> String {
    format!("capture:{organization_id}:{device_id}:{capture_id}")
}

fn sync_key(organization_id: &str, device_id: &str, sequence: u64) -> String {
    format!("sync:{organization_id}:{device_id}:{sequence:020}")
}

fn evidence_key(organization_id: &str, evidence_ref: &str) -> String {
    format!("evidence:{organization_id}:{evidence_ref}")
}

fn edge_receipt_key(event_key: &str) -> String {
    format!("edge:{event_key}")
}

fn provider_key(provider_id: &str) -> String {
    format!("provider:{provider_id}")
}

fn device_sequence_key(organization_id: &str, device_id: &str) -> String {
    format!("device-sequence:{organization_id}:{device_id}")
}

fn audit_key(sequence: u64) -> String {
    format!("{sequence:020}")
}

fn record_audit(
    actor: Principal,
    action: &str,
    subject_id: &str,
    occurred_at_ns: u64,
) -> ApiResult<()> {
    let sequence = AUDIT_COUNTER.with(|counter| *counter.borrow().get());
    let next = sequence
        .checked_add(1)
        .ok_or(FieldCanisterError::StorageError)?;
    let event = FieldAuditEntry {
        sequence,
        actor,
        action: action.to_owned(),
        subject_id: subject_id.to_owned(),
        occurred_at_ns,
    };
    let bytes = encode_record(&event)?;
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next));
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(bytes));
    });
    Ok(())
}

async fn authorize(
    organization_id: &str,
    location_id: &str,
    principal: Principal,
    capability: Capability,
) -> ApiResult<MembershipRole> {
    let core = CORE_CANISTER.with(|cell| *cell.borrow().get());
    if core == Principal::anonymous() {
        return Err(FieldCanisterError::NotFound);
    }
    let response = ic_cdk::call::Call::unbounded_wait(core, "integration_authorize")
        .with_args(&(
            IntegrationDomain::Field,
            organization_id.to_owned(),
            location_id.to_owned(),
            principal,
        ))
        .await
        .map_err(|_| FieldCanisterError::NotFound)?;
    let result: Result<MembershipRole, CoreError> = response
        .candid()
        .map_err(|_| FieldCanisterError::NotFound)?;
    let role = result.map_err(|_| FieldCanisterError::NotFound)?;
    if role_grants(role, capability) {
        Ok(role)
    } else {
        Err(FieldCanisterError::NotFound)
    }
}

fn load_device(organization_id: &str, device_id: &str) -> ApiResult<DeviceRegistration> {
    let bytes = DEVICES
        .with(|devices| {
            devices
                .borrow()
                .get(&device_key(organization_id, device_id))
        })
        .ok_or(FieldCanisterError::NotFound)?;
    decode(&bytes.0)
}

fn load_consent(organization_id: &str, consent_id: &str) -> ApiResult<ConsentRecord> {
    let bytes = CONSENTS
        .with(|consents| {
            consents
                .borrow()
                .get(&consent_key(organization_id, consent_id))
        })
        .ok_or(FieldCanisterError::NotFound)?;
    decode(&bytes.0)
}

fn list_records_filtered<T: DeserializeOwned, F: FnMut(&T) -> bool>(
    map: &StableBTreeMap<String, StableBytes, Memory>,
    prefix: &str,
    after_key: Option<String>,
    limit: usize,
    mut include: F,
) -> ApiResult<Vec<T>> {
    let start = match after_key {
        Some(key) => RangeBound::Excluded(key),
        None => RangeBound::Included(prefix.to_owned()),
    };
    let mut records = Vec::new();
    for entry in map
        .range((start, RangeBound::Unbounded))
        .take_while(|entry| entry.key().starts_with(prefix))
    {
        let record: T = decode(&entry.value().0)?;
        if include(&record) {
            records.push(record);
            if records.len() == limit {
                break;
            }
        }
    }
    Ok(records)
}

fn resolve_page_limit(limit: Option<u16>) -> ApiResult<usize> {
    match limit {
        None => Ok(usize::from(AUDIT_PAGE_DEFAULT)),
        Some(0) => Err(FieldCanisterError::InvalidInput(
            "limit must be between 1 and 100".to_owned(),
        )),
        Some(requested) if requested > AUDIT_PAGE_MAX => Err(FieldCanisterError::InvalidInput(
            format!("limit must be between 1 and {AUDIT_PAGE_MAX}"),
        )),
        Some(requested) => Ok(usize::from(requested)),
    }
}

#[update]
fn field_configure_core_canister(core: Principal) -> ApiResult<Principal> {
    let caller = field_controller()?;
    if core == Principal::anonymous() {
        return Err(FieldCanisterError::InvalidInput(
            "core canister must not be anonymous".to_owned(),
        ));
    }
    CORE_CANISTER.with(|cell| cell.borrow_mut().set(core));
    record_audit(
        caller,
        "field_core_canister_configured",
        &format!("core:{core}"),
        api::time(),
    )?;
    Ok(core)
}

#[query]
fn field_core_canister() -> ApiResult<Principal> {
    let _ = field_controller()?;
    Ok(CORE_CANISTER.with(|cell| *cell.borrow().get()))
}

#[query]
fn field_storage_state() -> StorageState {
    StorageState {
        first_supported_version: FIRST_SUPPORTED_VERSION,
        current_record_version: CURRENT_RECORD_VERSION,
    }
}

#[update]
async fn field_register_device(
    input: DeviceInput,
    idempotency_key: String,
) -> ApiResult<DeviceRegistration> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = DeviceInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        device_id: checked_id(&input.device_id, "device_id")?,
        public_key: checked_id(&input.public_key, "public_key")?,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let receipt_key = receipt_key("field_register_device", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: FieldReceipt<DeviceInput, DeviceRegistration> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(FieldCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = device_key(&input.organization_id, &input.device_id);
    if DEVICES.with(|devices| devices.borrow().contains_key(&key)) {
        return Err(FieldCanisterError::AlreadyExists);
    }
    let device = DeviceRegistration::new(
        input.device_id.clone(),
        input.organization_id.clone(),
        input.location_id.clone(),
        input.public_key.clone(),
        caller.to_text(),
        api::time(),
    )
    .map_err(|error| FieldCanisterError::InvalidInput(error.message()))?;
    let receipt = FieldReceipt {
        input,
        result: device.clone(),
    };
    let bytes = encode_record(&device)?;
    let receipt_bytes = encode_record(&receipt)?;
    DEVICES.with(|devices| {
        devices.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "field_device_registered",
        &format!("device:{}:{}", device.organization_id, device.device_id),
        api::time(),
    )?;
    Ok(device)
}

#[update]
async fn field_approve_device(
    input: DeviceActionInput,
    idempotency_key: String,
) -> ApiResult<DeviceRegistration> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = DeviceActionInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        device_id: checked_id(&input.device_id, "device_id")?,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageRegistry,
    )
    .await?;
    let receipt_key = receipt_key("field_approve_device", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: FieldReceipt<DeviceActionInput, DeviceRegistration> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(FieldCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let mut device = load_device(&input.organization_id, &input.device_id)?;
    if device.location_id != input.location_id {
        return Err(FieldCanisterError::NotFound);
    }
    device
        .approve(&caller.to_text(), api::time())
        .map_err(|error| FieldCanisterError::InvalidInput(error.message()))?;
    let receipt = FieldReceipt {
        input,
        result: device.clone(),
    };
    let bytes = encode_record(&device)?;
    let receipt_bytes = encode_record(&receipt)?;
    DEVICES.with(|devices| {
        devices.borrow_mut().insert(
            device_key(&device.organization_id, &device.device_id),
            StableBytes(bytes),
        );
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "field_device_approved",
        &format!("device:{}:{}", device.organization_id, device.device_id),
        api::time(),
    )?;
    Ok(device)
}

#[update]
async fn field_revoke_device(
    input: DeviceActionInput,
    idempotency_key: String,
) -> ApiResult<DeviceRegistration> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = DeviceActionInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        device_id: checked_id(&input.device_id, "device_id")?,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageRegistry,
    )
    .await?;
    let receipt_key = receipt_key("field_revoke_device", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: FieldReceipt<DeviceActionInput, DeviceRegistration> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(FieldCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let mut device = load_device(&input.organization_id, &input.device_id)?;
    if device.location_id != input.location_id {
        return Err(FieldCanisterError::NotFound);
    }
    device
        .revoke(&caller.to_text(), api::time())
        .map_err(|error| FieldCanisterError::InvalidInput(error.message()))?;
    let receipt = FieldReceipt {
        input,
        result: device.clone(),
    };
    let bytes = encode_record(&device)?;
    let receipt_bytes = encode_record(&receipt)?;
    DEVICES.with(|devices| {
        devices.borrow_mut().insert(
            device_key(&device.organization_id, &device.device_id),
            StableBytes(bytes),
        );
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "field_device_revoked",
        &format!("device:{}:{}", device.organization_id, device.device_id),
        api::time(),
    )?;
    Ok(device)
}

#[update]
async fn field_get_device(
    organization_id: String,
    location_id: String,
    device_id: String,
) -> ApiResult<DeviceRegistration> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let device_id = checked_id(&device_id, "device_id")?;
    let device = load_device(&organization_id, &device_id)?;
    if device.location_id != location_id {
        return Err(FieldCanisterError::NotFound);
    }
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    Ok(device)
}

#[update]
async fn field_list_devices(
    organization_id: String,
    location_id: String,
    after_device_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<DeviceRegistration>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_device_id
        .map(|key| checked_id(&key, "after_device_id"))
        .transpose()?
        .map(|key| device_key(&organization_id, &key));
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let prefix = format!("device:{organization_id}:");
    DEVICES.with(|devices| {
        let devices = devices.borrow();
        list_records_filtered(
            &devices,
            &prefix,
            after_key,
            limit,
            |record: &DeviceRegistration| record.location_id == location_id,
        )
    })
}

#[update]
async fn field_create_consent(
    input: ConsentInput,
    idempotency_key: String,
) -> ApiResult<ConsentRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ConsentInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        consent_id: checked_id(&input.consent_id, "consent_id")?,
        participant_id: checked_id(&input.participant_id, "participant_id")?,
        purpose: input.purpose.trim().to_owned(),
        scope: checked_id(&input.scope, "scope")?,
        expires_at_ns: input.expires_at_ns,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    if input.participant_id != caller.to_text() {
        return Err(FieldCanisterError::InvalidInput(
            "a participant can only grant their own consent".to_owned(),
        ));
    }
    let receipt_key = receipt_key("field_create_consent", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: FieldReceipt<ConsentInput, ConsentRecord> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(FieldCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = consent_key(&input.organization_id, &input.consent_id);
    if CONSENTS.with(|consents| consents.borrow().contains_key(&key)) {
        return Err(FieldCanisterError::AlreadyExists);
    }
    let mut consent = ConsentGrant::new(
        input.consent_id.clone(),
        input.organization_id.clone(),
        input.participant_id.clone(),
        input.purpose.clone(),
        input.scope.clone(),
    )
    .map_err(|error| FieldCanisterError::InvalidInput(error.message()))?;
    consent
        .grant(api::time(), input.expires_at_ns)
        .map_err(|error| FieldCanisterError::InvalidInput(error.message()))?;
    let record = ConsentRecord {
        location_id: input.location_id.clone(),
        consent,
    };
    let receipt = FieldReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    CONSENTS.with(|consents| {
        consents.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "field_consent_granted",
        &format!(
            "consent:{}:{}:{}",
            record.consent.organization_id,
            record.consent.participant_id,
            record.consent.consent_id
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn field_revoke_consent(
    input: ConsentRevokeInput,
    idempotency_key: String,
) -> ApiResult<ConsentRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ConsentRevokeInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        consent_id: checked_id(&input.consent_id, "consent_id")?,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let mut record = load_consent(&input.organization_id, &input.consent_id)?;
    if record.location_id != input.location_id || record.consent.participant_id != caller.to_text()
    {
        return Err(FieldCanisterError::NotFound);
    }
    let receipt_key = receipt_key("field_revoke_consent", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: FieldReceipt<ConsentRevokeInput, ConsentRecord> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(FieldCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    record
        .consent
        .revoke(api::time())
        .map_err(|error| FieldCanisterError::InvalidInput(error.message()))?;
    let receipt = FieldReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    CONSENTS.with(|consents| {
        consents.borrow_mut().insert(
            consent_key(&record.consent.organization_id, &record.consent.consent_id),
            StableBytes(bytes),
        );
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "field_consent_withdrawn",
        &format!(
            "consent:{}:{}:{}",
            record.consent.organization_id,
            record.consent.participant_id,
            record.consent.consent_id
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn field_list_consents(
    organization_id: String,
    location_id: String,
    after_consent_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<ConsentRecord>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_consent_id
        .map(|key| checked_id(&key, "after_consent_id"))
        .transpose()?
        .map(|key| consent_key(&organization_id, &key));
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let prefix = format!("consent:{organization_id}:");
    let caller_text = caller.to_text();
    CONSENTS.with(|consents| {
        let consents = consents.borrow();
        list_records_filtered(
            &consents,
            &prefix,
            after_key,
            limit,
            |record: &ConsentRecord| {
                record.location_id == location_id && record.consent.participant_id == caller_text
            },
        )
    })
}

#[update]
fn field_configure_storage_provider(
    input: StorageProviderInput,
    idempotency_key: String,
) -> ApiResult<StorageProviderConfig> {
    let caller = field_controller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = StorageProviderInput {
        provider_id: checked_id(&input.provider_id, "provider_id")?,
        kind: input.kind,
        enabled: input.enabled,
        endpoint_ref: checked_id(&input.endpoint_ref, "endpoint_ref")?,
        credential_ref: input
            .credential_ref
            .map(|value| checked_id(&value, "credential_ref"))
            .transpose()?,
        max_blob_bytes: input.max_blob_bytes,
        source_record: checked_id(&input.source_record, "source_record")?,
        source_version: input.source_version,
    };
    let receipt_key = receipt_key("field_configure_storage_provider", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: FieldReceipt<StorageProviderInput, StorageProviderConfig> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(FieldCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let provider = StorageProviderConfig {
        provider_id: input.provider_id.clone(),
        kind: input.kind,
        enabled: input.enabled,
        endpoint_ref: input.endpoint_ref.clone(),
        credential_ref: input.credential_ref.clone(),
        max_blob_bytes: input.max_blob_bytes,
        source_record: input.source_record.clone(),
        source_version: input.source_version,
    }
    .checked()
    .map_err(|error| FieldCanisterError::InvalidInput(error.message()))?;
    let key = provider_key(&provider.provider_id);
    let receipt = FieldReceipt {
        input,
        result: provider.clone(),
    };
    let bytes = encode_record(&provider)?;
    let receipt_bytes = encode_record(&receipt)?;
    STORAGE_PROVIDERS.with(|providers| {
        providers.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "field_storage_provider_configured",
        &format!("provider:{}", provider.provider_id),
        api::time(),
    )?;
    Ok(provider)
}

#[query]
fn field_get_storage_provider(provider_id: String) -> ApiResult<StorageProviderConfig> {
    let _ = field_controller()?;
    let provider_id = checked_id(&provider_id, "provider_id")?;
    let bytes = STORAGE_PROVIDERS
        .with(|providers| providers.borrow().get(&provider_key(&provider_id)))
        .ok_or(FieldCanisterError::NotFound)?;
    decode(&bytes.0)
}

#[query]
fn field_list_storage_providers(
    after_provider_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<StorageProviderConfig>> {
    let _ = field_controller()?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_provider_id
        .map(|id| checked_id(&id, "after_provider_id"))
        .transpose()?
        .map(|id| provider_key(&id));
    STORAGE_PROVIDERS.with(|providers| {
        let providers = providers.borrow();
        list_records_filtered(&providers, "provider:", after_key, limit, |_| true)
    })
}

fn validate_manifest(manifest: &BlobManifest) -> ApiResult<()> {
    checked_id(&manifest.blob_id, "manifest.blob_id")?;
    if manifest.chunk_size == 0
        || manifest.chunk_count == 0
        || usize::try_from(manifest.chunk_count)
            .ok()
            .is_none_or(|count| count > MAX_CHUNKS)
        || manifest.chunk_digests.len() != manifest.chunk_count as usize
    {
        return Err(FieldCanisterError::InvalidInput(
            "manifest chunk metadata is invalid".to_owned(),
        ));
    }
    if manifest.total_bytes == 0 || manifest.total_bytes > MAX_BLOB_BYTES {
        return Err(FieldCanisterError::InvalidInput(
            "manifest total_bytes is out of bounds".to_owned(),
        ));
    }
    for (field, value) in [
        ("plaintext_digest", &manifest.plaintext_digest),
        ("ciphertext_digest", &manifest.ciphertext_digest),
        ("manifest_root", &manifest.manifest_root),
    ] {
        if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(FieldCanisterError::InvalidInput(format!(
                "{field} must be 64 hex characters"
            )));
        }
    }
    for digest in &manifest.chunk_digests {
        if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(FieldCanisterError::InvalidInput(
                "chunk digest must be 64 hex characters".to_owned(),
            ));
        }
    }
    manifest
        .encryption
        .clone()
        .checked()
        .map_err(|error| FieldCanisterError::InvalidInput(error.message()))?;
    Ok(())
}

#[update]
async fn field_create_evidence(
    input: EvidenceRecordInput,
    idempotency_key: String,
) -> ApiResult<EvidenceRecordEnvelope> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = EvidenceRecordInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        provider_id: checked_id(&input.provider_id, "provider_id")?,
        evidence_ref: checked_id(&input.evidence_ref, "evidence_ref")?,
        source_record: checked_id(&input.source_record, "source_record")?,
        source_version: input.source_version,
        manifest: input.manifest,
        retention: input.retention,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let receipt_key = receipt_key("field_create_evidence", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: FieldReceipt<EvidenceRecordInput, EvidenceRecordEnvelope> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(FieldCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let provider_bytes = STORAGE_PROVIDERS
        .with(|providers| providers.borrow().get(&provider_key(&input.provider_id)))
        .ok_or(FieldCanisterError::NotFound)?;
    let provider: StorageProviderConfig = decode(&provider_bytes.0)?;
    if !provider.enabled {
        return Err(FieldCanisterError::InvalidInput(
            "storage provider is disabled".to_owned(),
        ));
    }
    validate_manifest(&input.manifest)?;
    if input.manifest.total_bytes > provider.max_blob_bytes {
        return Err(FieldCanisterError::InvalidInput(
            "manifest exceeds provider max_blob_bytes".to_owned(),
        ));
    }
    let key = evidence_key(&input.organization_id, &input.evidence_ref);
    if EVIDENCE_RECORDS.with(|records| records.borrow().contains_key(&key)) {
        return Err(FieldCanisterError::AlreadyExists);
    }
    let record = EvidenceRecord {
        organization_id: input.organization_id.clone(),
        location_id: Some(input.location_id.clone()),
        evidence_ref: input.evidence_ref.clone(),
        source_record: input.source_record.clone(),
        source_version: input.source_version,
        manifest: input.manifest.clone(),
        retention: input.retention.clone(),
        created_by: caller.to_text(),
        created_at_ns: api::time(),
    }
    .checked()
    .map_err(|error| FieldCanisterError::InvalidInput(error.message()))?;
    let envelope = EvidenceRecordEnvelope {
        provider_id: input.provider_id.clone(),
        evidence: record,
    };
    let receipt = FieldReceipt {
        input,
        result: envelope.clone(),
    };
    let bytes = encode_record(&envelope)?;
    let receipt_bytes = encode_record(&receipt)?;
    EVIDENCE_RECORDS.with(|records| {
        records.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "field_evidence_recorded",
        &format!(
            "evidence:{}:{}",
            envelope.evidence.organization_id, envelope.evidence.evidence_ref
        ),
        api::time(),
    )?;
    Ok(envelope)
}

#[update]
async fn field_get_evidence(
    organization_id: String,
    location_id: String,
    evidence_ref: String,
) -> ApiResult<EvidenceRecordEnvelope> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let evidence_ref = checked_id(&evidence_ref, "evidence_ref")?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let bytes = EVIDENCE_RECORDS
        .with(|records| {
            records
                .borrow()
                .get(&evidence_key(&organization_id, &evidence_ref))
        })
        .ok_or(FieldCanisterError::NotFound)?;
    let envelope: EvidenceRecordEnvelope = decode(&bytes.0)?;
    if envelope.evidence.location_id.as_deref() != Some(location_id.as_str()) {
        return Err(FieldCanisterError::NotFound);
    }
    Ok(envelope)
}

#[update]
async fn field_list_evidence(
    organization_id: String,
    location_id: String,
    after_evidence_ref: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<EvidenceRecordEnvelope>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_evidence_ref
        .map(|key| checked_id(&key, "after_evidence_ref"))
        .transpose()?
        .map(|key| evidence_key(&organization_id, &key));
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let prefix = format!("evidence:{organization_id}:");
    EVIDENCE_RECORDS.with(|records| {
        let records = records.borrow();
        list_records_filtered(
            &records,
            &prefix,
            after_key,
            limit,
            |record: &EvidenceRecordEnvelope| {
                record.evidence.location_id.as_deref() == Some(location_id.as_str())
            },
        )
    })
}

#[update]
async fn field_evidence_prune_decision(
    organization_id: String,
    location_id: String,
    evidence_ref: String,
) -> ApiResult<PruneDecision> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let evidence_ref = checked_id(&evidence_ref, "evidence_ref")?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let bytes = EVIDENCE_RECORDS
        .with(|records| {
            records
                .borrow()
                .get(&evidence_key(&organization_id, &evidence_ref))
        })
        .ok_or(FieldCanisterError::NotFound)?;
    let envelope: EvidenceRecordEnvelope = decode(&bytes.0)?;
    if envelope.evidence.location_id.as_deref() != Some(location_id.as_str()) {
        return Err(FieldCanisterError::NotFound);
    }
    Ok(envelope.evidence.retention.prune_decision(api::time()))
}

#[update]
async fn field_ingest_edge(
    envelope: EdgeEnvelope,
    idempotency_key: String,
) -> ApiResult<EdgeReceipt> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let envelope = envelope
        .checked()
        .map_err(|error| FieldCanisterError::InvalidInput(error.message()))?;
    let organization_id = checked_id(&envelope.organization_id, "organization_id")?;
    let location_id = checked_id(&envelope.location_id, "location_id")?;
    let device_id = checked_id(&envelope.device_id, "device_id")?;
    let device = load_device(&organization_id, &device_id)?;
    if device.location_id != location_id {
        return Err(FieldCanisterError::NotFound);
    }
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let receipt_key = receipt_key("field_ingest_edge", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: FieldReceipt<EdgeEnvelope, EdgeReceipt> = decode(&bytes.0)?;
        if receipt.input != envelope {
            return Err(FieldCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    if !device.is_active() {
        return Err(FieldCanisterError::InvalidInput(
            "edge device is not active".to_owned(),
        ));
    }
    let event_key = envelope.event_key();
    let storage_key = edge_receipt_key(&event_key);
    if let Some(bytes) = EDGE_RECEIPTS.with(|receipts| receipts.borrow().get(&storage_key)) {
        let existing: EdgeReceipt = decode(&bytes.0)?;
        let mut result = existing.clone();
        if existing.payload_digest == envelope.payload_digest {
            result.status = EdgeReceiptStatus::Duplicate;
        } else {
            result.status = EdgeReceiptStatus::Conflict;
            result.reason = Some("payload changed under stable event ID".to_owned());
        }
        let receipt = FieldReceipt {
            input: envelope,
            result: result.clone(),
        };
        let receipt_bytes = encode_record(&receipt)?;
        IDEMPOTENCY_RECEIPTS.with(|receipts| {
            receipts
                .borrow_mut()
                .insert(receipt_key, StableBytes(receipt_bytes));
        });
        return Ok(result);
    }
    let now = api::time();
    let receipt = EdgeReceipt {
        receipt_id: format!(
            "{}:{}:{}",
            envelope.organization_id, envelope.device_id, envelope.sequence
        ),
        event_key: event_key.clone(),
        organization_id: envelope.organization_id.clone(),
        device_id: envelope.device_id.clone(),
        payload_id: envelope.payload_id.clone(),
        payload_digest: envelope.payload_digest.clone(),
        schema_version: envelope.schema_version,
        source_version: envelope.source_version,
        sequence: envelope.sequence,
        status: EdgeReceiptStatus::Accepted,
        reason: None,
        received_at_ns: now,
    };
    let stored = FieldReceipt {
        input: envelope,
        result: receipt.clone(),
    };
    let bytes = encode_record(&receipt)?;
    let receipt_bytes = encode_record(&stored)?;
    EDGE_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(storage_key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "field_edge_ingested",
        &format!("edge:{event_key}"),
        now,
    )?;
    Ok(receipt)
}

#[update]
async fn field_list_edge_receipts(
    organization_id: String,
    location_id: String,
    device_id: String,
    after_event_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<EdgeReceipt>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let device_id = checked_id(&device_id, "device_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_event_key
        .map(|key| checked_id(&key, "after_event_key"))
        .transpose()?
        .map(|key| edge_receipt_key(&key));
    let device = load_device(&organization_id, &device_id)?;
    if device.location_id != location_id {
        return Err(FieldCanisterError::NotFound);
    }
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let prefix = "edge:".to_owned();
    EDGE_RECEIPTS.with(|receipts| {
        let receipts = receipts.borrow();
        list_records_filtered(
            &receipts,
            &prefix,
            after_key,
            limit,
            |record: &EdgeReceipt| {
                record.organization_id == organization_id && record.device_id == device_id
            },
        )
    })
}

#[update]
async fn field_sync_batch(
    batch: SyncBatch,
    idempotency_key: String,
) -> ApiResult<Vec<SyncReceipt>> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let batch = batch
        .checked()
        .map_err(|error| FieldCanisterError::InvalidInput(error.message()))?;
    let organization_id = checked_id(&batch.organization_id, "organization_id")?;
    let device_id = checked_id(&batch.device_id, "device_id")?;
    let device = load_device(&organization_id, &device_id)?;
    authorize(
        &organization_id,
        &device.location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let receipt_key = receipt_key("field_sync_batch", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: FieldReceipt<SyncBatch, Vec<SyncReceipt>> = decode(&bytes.0)?;
        if receipt.input != batch {
            return Err(FieldCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    if !device.is_active() {
        return Err(FieldCanisterError::InvalidInput(
            "device is not active".to_owned(),
        ));
    }
    let caller_text = caller.to_text();
    let now = api::time();
    let mut decisions: Vec<(OfflineCapture, SyncReceipt)> = Vec::new();
    let mut max_sequence = DEVICE_SEQUENCE
        .with(|sequences| {
            sequences
                .borrow()
                .get(&device_sequence_key(&organization_id, &device_id))
        })
        .map(|bytes| decode::<u64>(&bytes.0))
        .transpose()?
        .unwrap_or(0);
    for capture in &batch.captures {
        if capture.organization_id != organization_id
            || capture.device_id != device_id
            || capture.location_id != device.location_id
            || capture.participant_id != caller_text
        {
            return Err(FieldCanisterError::InvalidInput(
                "capture scope does not match the batch, device, or caller".to_owned(),
            ));
        }
        let receipt_id = format!(
            "{}:{}:{}:{}",
            organization_id, device_id, capture.sequence, capture.capture_id
        );
        let existing = SYNC_RECEIPTS.with(|receipts| {
            receipts
                .borrow()
                .get(&sync_key(&organization_id, &device_id, capture.sequence))
        });
        if let Some(bytes) = existing {
            let existing: SyncReceipt = decode(&bytes.0)?;
            let mut receipt = existing.clone();
            if existing.payload_digest == capture.payload_digest {
                receipt.status = SyncStatus::Duplicate;
            } else {
                receipt.status = SyncStatus::Conflict;
                receipt.reason = Some("payload changed under stable event ID".to_owned());
            }
            decisions.push((capture.clone(), receipt));
            continue;
        }
        let consent = load_consent(&organization_id, &capture.consent_id)?;
        if consent.location_id != capture.location_id
            || !consent.consent.is_valid_at(
                &organization_id,
                &capture.participant_id,
                capture.captured_at_ns,
            )
        {
            return Err(FieldCanisterError::InvalidInput(
                "consent is missing, expired, withdrawn, or out of scope".to_owned(),
            ));
        }
        if capture.sequence <= max_sequence {
            return Err(FieldCanisterError::InvalidInput(
                "capture sequence must increase per device".to_owned(),
            ));
        }
        max_sequence = capture.sequence;
        let receipt = SyncReceipt {
            receipt_id,
            organization_id: organization_id.clone(),
            device_id: device_id.clone(),
            capture_id: capture.capture_id.clone(),
            observation_id: capture.observation_id.clone(),
            payload_digest: capture.payload_digest.clone(),
            sequence: capture.sequence,
            source_version: capture.source_version,
            status: SyncStatus::Accepted,
            reason: None,
            received_at_ns: now,
        };
        decisions.push((capture.clone(), receipt));
    }

    let mut receipts = Vec::with_capacity(decisions.len());
    for (capture, receipt) in decisions {
        if receipt.status == SyncStatus::Accepted {
            let capture_key = capture_key(&organization_id, &device_id, &capture.capture_id);
            if CAPTURES.with(|captures| captures.borrow().contains_key(&capture_key)) {
                return Err(FieldCanisterError::AlreadyExists);
            }
            let capture_bytes = encode_record(&capture)?;
            CAPTURES.with(|captures| {
                captures
                    .borrow_mut()
                    .insert(capture_key, StableBytes(capture_bytes));
            });
            let sequence_bytes = encode_record(&capture.sequence)?;
            DEVICE_SEQUENCE.with(|sequences| {
                sequences.borrow_mut().insert(
                    device_sequence_key(&organization_id, &device_id),
                    StableBytes(sequence_bytes),
                );
            });
            let receipt_bytes = encode_record(&receipt)?;
            SYNC_RECEIPTS.with(|receipts| {
                receipts.borrow_mut().insert(
                    sync_key(&organization_id, &device_id, receipt.sequence),
                    StableBytes(receipt_bytes),
                );
            });
        }
        receipts.push(receipt);
    }
    let receipt = FieldReceipt {
        input: batch,
        result: receipts.clone(),
    };
    let receipt_bytes = encode_record(&receipt)?;
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "field_sync_batch",
        &format!(
            "sync:{}:{}:{}:{}",
            organization_id,
            device_id,
            receipts.len(),
            now
        ),
        now,
    )?;
    Ok(receipts)
}

#[update]
async fn field_list_sync_receipts(
    organization_id: String,
    location_id: String,
    device_id: String,
    after_sequence: Option<u64>,
    limit: Option<u16>,
) -> ApiResult<Vec<SyncReceipt>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let device_id = checked_id(&device_id, "device_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_sequence.map(|sequence| sync_key(&organization_id, &device_id, sequence));
    let device = load_device(&organization_id, &device_id)?;
    if device.location_id != location_id {
        return Err(FieldCanisterError::NotFound);
    }
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let prefix = format!("sync:{organization_id}:{device_id}:");
    SYNC_RECEIPTS.with(|receipts| {
        let receipts = receipts.borrow();
        list_records_filtered(&receipts, &prefix, after_key, limit, |_| true)
    })
}

#[update]
async fn field_list_captures(
    organization_id: String,
    location_id: String,
    device_id: String,
    after_capture_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<OfflineCapture>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let device_id = checked_id(&device_id, "device_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_capture_id
        .map(|key| checked_id(&key, "after_capture_id"))
        .transpose()?
        .map(|key| capture_key(&organization_id, &device_id, &key));
    let device = load_device(&organization_id, &device_id)?;
    if device.location_id != location_id {
        return Err(FieldCanisterError::NotFound);
    }
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let prefix = format!("capture:{organization_id}:{device_id}:");
    let caller_text = caller.to_text();
    CAPTURES.with(|captures| {
        let captures = captures.borrow();
        list_records_filtered(
            &captures,
            &prefix,
            after_key,
            limit,
            |record: &OfflineCapture| record.participant_id == caller_text,
        )
    })
}

#[query]
fn field_list_audit(after_sequence: Option<u64>, limit: Option<u16>) -> ApiResult<FieldAuditPage> {
    let _ = field_controller()?;
    let limit = resolve_page_limit(limit)?;
    let start = match after_sequence {
        Some(sequence) => RangeBound::Excluded(audit_key(sequence)),
        None => RangeBound::Included(audit_key(0)),
    };
    let batch: Vec<StableBytes> = AUDIT_EVENTS.with(|events| {
        let events = events.borrow();
        events
            .range((start, RangeBound::Unbounded))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<FieldAuditEntry>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_sequence = if has_more {
        entries.last().map(|entry| entry.sequence)
    } else {
        None
    };
    Ok(FieldAuditPage {
        entries,
        next_after_sequence,
        scanned,
    })
}
