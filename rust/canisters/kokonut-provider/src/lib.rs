//! `kokonut_provider`: provider configurations, typed requests, deterministic
//! sandbox receipts, reconciliation, idempotency, and audit in a separate
//! canister.
//!
//! Core remains the identity/membership authority and owns its workflow outbox
//! unchanged. This canister never polls or mutates core outbox state. Clients
//! read core outbox state through existing methods, submit typed provider
//! requests here with stable idempotency keys, and record receipts through the
//! human-gated path. Only the deterministic sandbox transport is wired; no
//! live provider, network call, arbitrary URL, credential, or external effect.

use std::cell::RefCell;
use std::ops::Bound as RangeBound;

use candid::{CandidType, Principal};
use ic_cdk::{api, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    storable::Bound,
    DefaultMemoryImpl, StableBTreeMap, StableCell, Storable,
};
use kokonut_identity::MembershipRole;
use kokonut_policy::{role_grants, Capability};
use kokonut_storage::{decode_current, encode, CURRENT_RECORD_VERSION, FIRST_SUPPORTED_VERSION};
use kokonut_workflow::adapter::{AdapterDeliveryState, HumanDisposition};
use kokonut_workflow::provider::{
    ProviderAllowlist, ProviderConfig, ProviderError, ProviderRequest,
};
use kokonut_workflow::provider_sandbox::{
    DeterministicSandbox, ProviderRequestSpec, ProviderRetryDecision, SandboxProviderTransport,
    SandboxResponse,
};
use kokonut_workflow::MAX_REASON_BYTES;
use serde::{de::DeserializeOwned, Deserialize, Serialize};

const AUDIT_PAGE_DEFAULT: u16 = 25;
const AUDIT_PAGE_MAX: u16 = 100;
const MAX_IDEMPOTENCY_KEY_BYTES: usize = 128;
const MAX_RECORD_BYTES: usize = 256 * 1024;

mod memory_id {
    pub const CORE_CANISTER: u8 = 0;
    pub const CONFIGS: u8 = 1;
    pub const REQUESTS: u8 = 2;
    pub const IDEMPOTENCY_RECEIPTS: u8 = 3;
    pub const AUDIT_EVENTS: u8 = 4;
    pub const AUDIT_COUNTER: u8 = 5;
    pub const ANALYTICS_CANISTER: u8 = 6;
}

type Memory = VirtualMemory<DefaultMemoryImpl>;
type ApiResult<T> = Result<T, ProviderCanisterError>;

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ProviderCanisterError {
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
    Provider,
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
        max_size: MAX_RECORD_BYTES as u32,
        is_fixed_size: false,
    };
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProviderConfigInput {
    pub organization_id: String,
    pub location_id: String,
    pub config: ProviderConfig,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProviderConfigRecord {
    pub organization_id: String,
    pub location_id: String,
    pub config: ProviderConfig,
    pub created_by: String,
    pub created_at_ns: u64,
    pub updated_by: String,
    pub updated_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProviderRequestInput {
    pub organization_id: String,
    pub location_id: String,
    pub request: ProviderRequest,
    pub request_spec: ProviderRequestSpec,
    pub outcome: AdapterDeliveryState,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProviderHumanReview {
    pub disposition: HumanDisposition,
    pub reason: String,
    pub reviewed_by: String,
    pub reviewed_at_ns: u64,
    pub idempotency_key: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProviderRequestRecord {
    pub organization_id: String,
    pub location_id: String,
    pub request: ProviderRequest,
    pub request_spec: ProviderRequestSpec,
    pub response: SandboxResponse,
    pub retry_decision: ProviderRetryDecision,
    pub recorded_by: String,
    pub recorded_at_ns: u64,
    pub human_review: Option<ProviderHumanReview>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProviderDispositionInput {
    pub organization_id: String,
    pub location_id: String,
    pub provider_id: String,
    pub request_idempotency_key: String,
    pub disposition: HumanDisposition,
    pub reason: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProviderAuditEntry {
    pub sequence: u64,
    pub actor: Principal,
    pub action: String,
    pub subject_id: String,
    pub occurred_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProviderAuditPage {
    pub entries: Vec<ProviderAuditEntry>,
    pub next_after_sequence: Option<u64>,
    pub scanned: u32,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StorageState {
    pub first_supported_version: u16,
    pub current_record_version: u16,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ProviderReceipt<I, R> {
    input: I,
    result: R,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));
    static CORE_CANISTER: RefCell<StableCell<Principal, Memory>> = RefCell::new(
        StableCell::init(
            MEMORY_MANAGER.with(|manager| manager.borrow().get(MemoryId::new(memory_id::CORE_CANISTER))),
            Principal::anonymous(),
        )
    );
    static CONFIGS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|manager| manager.borrow().get(MemoryId::new(memory_id::CONFIGS))))
    );
    static REQUESTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|manager| manager.borrow().get(MemoryId::new(memory_id::REQUESTS))))
    );
    static IDEMPOTENCY_RECEIPTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|manager| manager.borrow().get(MemoryId::new(memory_id::IDEMPOTENCY_RECEIPTS))))
    );
    static AUDIT_EVENTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|manager| manager.borrow().get(MemoryId::new(memory_id::AUDIT_EVENTS))))
    );
    static AUDIT_COUNTER: RefCell<StableCell<u64, Memory>> = RefCell::new(
        StableCell::init(
            MEMORY_MANAGER.with(|manager| manager.borrow().get(MemoryId::new(memory_id::AUDIT_COUNTER))),
            0,
        )
    );
    static ANALYTICS_CANISTER: RefCell<StableCell<Principal, Memory>> = RefCell::new(
        StableCell::init(
            MEMORY_MANAGER.with(|manager| manager.borrow().get(MemoryId::new(memory_id::ANALYTICS_CANISTER))),
            Principal::anonymous(),
        )
    );
}

fn provider_error(error: ProviderError) -> ProviderCanisterError {
    ProviderCanisterError::InvalidInput(error.message())
}

fn encode_record<T: Serialize>(payload: &T) -> ApiResult<Vec<u8>> {
    let bytes = encode(payload).map_err(|_| ProviderCanisterError::StorageError)?;
    if bytes.len() > MAX_RECORD_BYTES {
        return Err(ProviderCanisterError::InvalidInput(
            "encoded provider record exceeds the storage bound".to_owned(),
        ));
    }
    Ok(bytes)
}

fn decode<T: DeserializeOwned>(bytes: &[u8]) -> ApiResult<T> {
    decode_current(bytes).map_err(|_| ProviderCanisterError::StorageError)
}

fn authenticated_caller() -> ApiResult<Principal> {
    let caller = api::msg_caller();
    if caller == Principal::anonymous() {
        return Err(ProviderCanisterError::AnonymousCaller);
    }
    Ok(caller)
}

fn provider_controller() -> ApiResult<Principal> {
    let caller = authenticated_caller()?;
    if !api::is_controller(&caller) {
        return Err(ProviderCanisterError::NotFound);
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
        return Err(ProviderCanisterError::InvalidInput(
            "idempotency key must be 8–128 ASCII letters, digits, '-', '_' or '.'".to_owned(),
        ));
    }
    Ok(())
}

fn checked_id(value: &str, field: &str) -> ApiResult<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > 120 {
        return Err(ProviderCanisterError::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
        )));
    }
    Ok(value.to_owned())
}

fn checked_reason(value: &str) -> ApiResult<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > MAX_REASON_BYTES {
        return Err(ProviderCanisterError::InvalidInput(format!(
            "reason must contain 1–{MAX_REASON_BYTES} UTF-8 bytes"
        )));
    }
    Ok(value.to_owned())
}

fn checked_config_input(input: ProviderConfigInput) -> ApiResult<ProviderConfigInput> {
    Ok(ProviderConfigInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        config: input.config.checked().map_err(provider_error)?,
    })
}

fn checked_request_input(input: ProviderRequestInput) -> ApiResult<ProviderRequestInput> {
    Ok(ProviderRequestInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        request: input.request,
        request_spec: input.request_spec,
        outcome: input.outcome,
    })
}

fn checked_disposition_input(
    input: ProviderDispositionInput,
) -> ApiResult<ProviderDispositionInput> {
    Ok(ProviderDispositionInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        provider_id: checked_id(&input.provider_id, "provider_id")?,
        request_idempotency_key: checked_id(
            &input.request_idempotency_key,
            "request_idempotency_key",
        )?,
        disposition: input.disposition,
        reason: checked_reason(&input.reason)?,
    })
}

fn receipt_key(operation: &str, caller: Principal, key: &str) -> String {
    format!("{operation}:{}:{key}", caller.to_text())
}

fn config_prefix(organization_id: &str, location_id: &str) -> String {
    format!("config:{organization_id}:{location_id}:")
}

fn config_key(organization_id: &str, location_id: &str, provider_id: &str) -> String {
    format!(
        "{}{provider_id}",
        config_prefix(organization_id, location_id)
    )
}

fn request_prefix(organization_id: &str, location_id: &str, provider_id: &str) -> String {
    format!("request:{organization_id}:{location_id}:{provider_id}:")
}

fn request_key(
    organization_id: &str,
    location_id: &str,
    provider_id: &str,
    request_idempotency_key: &str,
) -> String {
    format!(
        "{}{request_idempotency_key}",
        request_prefix(organization_id, location_id, provider_id)
    )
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
        .ok_or(ProviderCanisterError::StorageError)?;
    let event = ProviderAuditEntry {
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
) -> ApiResult<()> {
    let core = CORE_CANISTER.with(|cell| *cell.borrow().get());
    if core == Principal::anonymous() {
        return Err(ProviderCanisterError::NotFound);
    }
    let response = ic_cdk::call::Call::unbounded_wait(core, "integration_authorize")
        .with_args(&(
            IntegrationDomain::Provider,
            organization_id.to_owned(),
            location_id.to_owned(),
            principal,
        ))
        .await
        .map_err(|_| ProviderCanisterError::NotFound)?;
    let result: Result<MembershipRole, CoreError> = response
        .candid()
        .map_err(|_| ProviderCanisterError::NotFound)?;
    let role = result.map_err(|_| ProviderCanisterError::NotFound)?;
    if role_grants(role, capability) {
        Ok(())
    } else {
        Err(ProviderCanisterError::NotFound)
    }
}

fn load_config(
    organization_id: &str,
    location_id: &str,
    provider_id: &str,
) -> ApiResult<ProviderConfigRecord> {
    let bytes = CONFIGS
        .with(|configs| {
            configs
                .borrow()
                .get(&config_key(organization_id, location_id, provider_id))
        })
        .ok_or(ProviderCanisterError::NotFound)?;
    decode(&bytes.0)
}

fn load_request(
    organization_id: &str,
    location_id: &str,
    provider_id: &str,
    request_idempotency_key: &str,
) -> ApiResult<ProviderRequestRecord> {
    let bytes = REQUESTS
        .with(|requests| {
            requests.borrow().get(&request_key(
                organization_id,
                location_id,
                provider_id,
                request_idempotency_key,
            ))
        })
        .ok_or(ProviderCanisterError::NotFound)?;
    decode(&bytes.0)
}

fn list_records<T: DeserializeOwned>(
    map: &StableBTreeMap<String, StableBytes, Memory>,
    prefix: &str,
    after_key: Option<String>,
    limit: usize,
) -> ApiResult<Vec<T>> {
    let start = match after_key {
        Some(key) => RangeBound::Excluded(key),
        None => RangeBound::Included(prefix.to_owned()),
    };
    let batch: Vec<StableBytes> = map
        .range((start, RangeBound::Unbounded))
        .take_while(|entry| entry.key().starts_with(prefix))
        .take(limit)
        .map(|entry| entry.value().clone())
        .collect();
    batch
        .into_iter()
        .map(|bytes| decode::<T>(&bytes.0))
        .collect()
}

fn resolve_page_limit(limit: Option<u16>) -> ApiResult<usize> {
    match limit {
        None => Ok(usize::from(AUDIT_PAGE_DEFAULT)),
        Some(0) => Err(ProviderCanisterError::InvalidInput(
            "limit must be between 1 and 100".to_owned(),
        )),
        Some(requested) if requested > AUDIT_PAGE_MAX => Err(ProviderCanisterError::InvalidInput(
            format!("limit must be between 1 and {AUDIT_PAGE_MAX}"),
        )),
        Some(requested) => Ok(usize::from(requested)),
    }
}

fn validate_disposition(
    record: &ProviderRequestRecord,
    disposition: HumanDisposition,
) -> ApiResult<()> {
    if record.response.provider_response.human_disposition == HumanDisposition::NotRequired {
        return Err(ProviderCanisterError::InvalidInput(
            "provider request requires no human disposition".to_owned(),
        ));
    }
    if record.human_review.is_some() {
        return Err(ProviderCanisterError::InvalidInput(
            "provider request already has a human disposition".to_owned(),
        ));
    }
    match disposition {
        HumanDisposition::ApprovedReplay => {
            if record.retry_decision != ProviderRetryDecision::Retry {
                return Err(ProviderCanisterError::InvalidInput(
                    "approved_replay requires a retryable provider failure".to_owned(),
                ));
            }
            Ok(())
        }
        HumanDisposition::Rejected
        | HumanDisposition::Discarded
        | HumanDisposition::HumanIntervention => Ok(()),
        _ => Err(ProviderCanisterError::InvalidInput(
            "provider disposition must be approved_replay, rejected, discarded, or human_intervention"
                .to_owned(),
        )),
    }
}

#[update]
fn provider_configure_core_canister(core: Principal) -> ApiResult<Principal> {
    let caller = provider_controller()?;
    if core == Principal::anonymous() {
        return Err(ProviderCanisterError::InvalidInput(
            "core canister must not be anonymous".to_owned(),
        ));
    }
    CORE_CANISTER.with(|cell| cell.borrow_mut().set(core));
    record_audit(
        caller,
        "provider_core_configured",
        &format!("provider/core/{core}"),
        api::time(),
    )?;
    Ok(core)
}

#[query]
fn provider_core_canister() -> ApiResult<Principal> {
    let _ = provider_controller()?;
    Ok(CORE_CANISTER.with(|cell| *cell.borrow().get()))
}

#[update]
fn provider_configure_analytics_canister(analytics: Principal) -> ApiResult<Principal> {
    let caller = provider_controller()?;
    if analytics == Principal::anonymous() {
        return Err(ProviderCanisterError::InvalidInput(
            "analytics canister must not be anonymous".to_owned(),
        ));
    }
    ANALYTICS_CANISTER.with(|cell| cell.borrow_mut().set(analytics));
    record_audit(
        caller,
        "provider_analytics_canister_configured",
        &format!("provider/analytics/{analytics}"),
        api::time(),
    )?;
    Ok(analytics)
}

#[query]
fn provider_analytics_canister() -> ApiResult<Principal> {
    let _ = provider_controller()?;
    Ok(ANALYTICS_CANISTER.with(|cell| *cell.borrow().get()))
}

#[query]
fn provider_storage_state() -> StorageState {
    StorageState {
        first_supported_version: FIRST_SUPPORTED_VERSION,
        current_record_version: CURRENT_RECORD_VERSION,
    }
}

#[update]
async fn provider_register_config(
    input: ProviderConfigInput,
    idempotency_key: String,
) -> ApiResult<ProviderConfigRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = checked_config_input(input)?;
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key("provider_register_config", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ProviderReceipt<ProviderConfigInput, ProviderConfigRecord> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(ProviderCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = config_key(
        &input.organization_id,
        &input.location_id,
        &input.config.provider_id,
    );
    if CONFIGS.with(|configs| configs.borrow().contains_key(&key)) {
        return Err(ProviderCanisterError::AlreadyExists);
    }
    let now = api::time();
    let actor = caller.to_text();
    let record = ProviderConfigRecord {
        organization_id: input.organization_id.clone(),
        location_id: input.location_id.clone(),
        config: input.config.clone(),
        created_by: actor.clone(),
        created_at_ns: now,
        updated_by: actor,
        updated_at_ns: now,
    };
    let receipt = ProviderReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    CONFIGS.with(|configs| {
        configs.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "provider_config_registered",
        &format!(
            "config:{}:{}:{}",
            record.organization_id, record.location_id, record.config.provider_id
        ),
        now,
    )?;
    Ok(record)
}

#[update]
async fn provider_update_config(
    input: ProviderConfigInput,
    idempotency_key: String,
) -> ApiResult<ProviderConfigRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = checked_config_input(input)?;
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key("provider_update_config", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ProviderReceipt<ProviderConfigInput, ProviderConfigRecord> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(ProviderCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = config_key(
        &input.organization_id,
        &input.location_id,
        &input.config.provider_id,
    );
    let mut record = load_config(
        &input.organization_id,
        &input.location_id,
        &input.config.provider_id,
    )?;
    let now = api::time();
    let actor = caller.to_text();
    record.config = input.config.clone();
    record.updated_by = actor;
    record.updated_at_ns = now;
    let receipt = ProviderReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    CONFIGS.with(|configs| {
        configs.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "provider_config_updated",
        &format!(
            "config:{}:{}:{}",
            record.organization_id, record.location_id, record.config.provider_id
        ),
        now,
    )?;
    Ok(record)
}

#[update]
async fn provider_get_config(
    organization_id: String,
    location_id: String,
    provider_id: String,
) -> ApiResult<ProviderConfigRecord> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let provider_id = checked_id(&provider_id, "provider_id")?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let record = load_config(&organization_id, &location_id, &provider_id)?;
    if record.organization_id != organization_id
        || record.location_id != location_id
        || record.config.provider_id != provider_id
    {
        return Err(ProviderCanisterError::NotFound);
    }
    Ok(record)
}

#[update]
async fn provider_list_configs(
    organization_id: String,
    location_id: String,
    after_provider_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<ProviderConfigRecord>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_provider_id
        .map(|provider_id| checked_id(&provider_id, "after_provider_id"))
        .transpose()?
        .map(|provider_id| config_key(&organization_id, &location_id, &provider_id));
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let prefix = config_prefix(&organization_id, &location_id);
    CONFIGS.with(|configs| {
        let configs = configs.borrow();
        list_records(&configs, &prefix, after_key, limit)
    })
}

#[update]
async fn provider_submit_request(
    input: ProviderRequestInput,
    idempotency_key: String,
) -> ApiResult<ProviderRequestRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = checked_request_input(input)?;
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key("provider_submit_request", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ProviderReceipt<ProviderRequestInput, ProviderRequestRecord> =
            decode(&bytes.0)?;
        if receipt.input != input {
            return Err(ProviderCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    if input.request.tenant_scope.trim() != input.organization_id {
        return Err(ProviderCanisterError::InvalidInput(
            "request tenant_scope must match organization_id".to_owned(),
        ));
    }
    let request_spec = input
        .request_spec
        .clone()
        .checked()
        .map_err(provider_error)?;
    let provider_id = checked_id(&input.request.provider_id, "provider_id")?;
    let config_record = load_config(&input.organization_id, &input.location_id, &provider_id)?;
    let allowlist = ProviderAllowlist {
        providers: vec![config_record.config.clone()],
    }
    .checked()
    .map_err(provider_error)?;
    let request = input
        .request
        .clone()
        .checked(&allowlist)
        .map_err(provider_error)?;
    let response = DeterministicSandbox {
        outcome: input.outcome,
    }
    .execute(&request, &request_spec)
    .map_err(provider_error)?;
    response
        .verify(&request, &request_spec)
        .map_err(provider_error)?;
    let retry_decision = ProviderRetryDecision::for_state(response.provider_response.state);
    let record = ProviderRequestRecord {
        organization_id: input.organization_id.clone(),
        location_id: input.location_id.clone(),
        request: request.clone(),
        request_spec: request_spec.clone(),
        response: response.clone(),
        retry_decision,
        recorded_by: caller.to_text(),
        recorded_at_ns: api::time(),
        human_review: None,
    };
    let business_key = request_key(
        &input.organization_id,
        &input.location_id,
        &request.provider_id,
        &request.idempotency_key,
    );
    if let Some(bytes) = REQUESTS.with(|requests| requests.borrow().get(&business_key)) {
        let existing: ProviderRequestRecord = decode(&bytes.0)?;
        if existing.request == record.request
            && existing.request_spec == record.request_spec
            && existing.response == record.response
        {
            return Ok(existing);
        }
        return Err(ProviderCanisterError::IdempotencyConflict);
    }
    let receipt = ProviderReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    REQUESTS.with(|requests| {
        requests
            .borrow_mut()
            .insert(business_key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "provider_request_recorded",
        &format!(
            "request:{}:{}:{}:{}",
            record.organization_id,
            record.location_id,
            record.request.provider_id,
            record.request.idempotency_key
        ),
        record.recorded_at_ns,
    )?;
    Ok(record)
}

#[update]
async fn provider_get_request(
    organization_id: String,
    location_id: String,
    provider_id: String,
    request_idempotency_key: String,
) -> ApiResult<ProviderRequestRecord> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let provider_id = checked_id(&provider_id, "provider_id")?;
    let request_idempotency_key = checked_id(&request_idempotency_key, "request_idempotency_key")?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let record = load_request(
        &organization_id,
        &location_id,
        &provider_id,
        &request_idempotency_key,
    )?;
    if record.organization_id != organization_id
        || record.location_id != location_id
        || record.request.provider_id != provider_id
        || record.request.idempotency_key != request_idempotency_key
    {
        return Err(ProviderCanisterError::NotFound);
    }
    Ok(record)
}

#[update]
async fn provider_list_requests(
    organization_id: String,
    location_id: String,
    provider_id: String,
    after_request_idempotency_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<ProviderRequestRecord>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let provider_id = checked_id(&provider_id, "provider_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_request_idempotency_key
        .map(|key| checked_id(&key, "after_request_idempotency_key"))
        .transpose()?
        .map(|key| request_key(&organization_id, &location_id, &provider_id, &key));
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let prefix = request_prefix(&organization_id, &location_id, &provider_id);
    REQUESTS.with(|requests| {
        let requests = requests.borrow();
        list_records(&requests, &prefix, after_key, limit)
    })
}

#[update]
async fn provider_record_disposition(
    input: ProviderDispositionInput,
    idempotency_key: String,
) -> ApiResult<ProviderRequestRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = checked_disposition_input(input)?;
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ReviewGovernance,
    )
    .await?;
    let receipt_key = receipt_key("provider_record_disposition", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ProviderReceipt<ProviderDispositionInput, ProviderRequestRecord> =
            decode(&bytes.0)?;
        if receipt.input != input {
            return Err(ProviderCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let mut record = load_request(
        &input.organization_id,
        &input.location_id,
        &input.provider_id,
        &input.request_idempotency_key,
    )?;
    if record.location_id != input.location_id
        || record.request.provider_id != input.provider_id
        || record.request.idempotency_key != input.request_idempotency_key
    {
        return Err(ProviderCanisterError::NotFound);
    }
    if record.recorded_by == caller.to_text() {
        return Err(ProviderCanisterError::InvalidInput(
            "human disposition requires an independent reviewer".to_owned(),
        ));
    }
    validate_disposition(&record, input.disposition)?;
    let now = api::time();
    record.human_review = Some(ProviderHumanReview {
        disposition: input.disposition,
        reason: input.reason.clone(),
        reviewed_by: caller.to_text(),
        reviewed_at_ns: now,
        idempotency_key: idempotency_key.clone(),
    });
    let receipt = ProviderReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    let key = request_key(
        &record.organization_id,
        &record.location_id,
        &record.request.provider_id,
        &record.request.idempotency_key,
    );
    REQUESTS.with(|requests| {
        requests.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "provider_disposition_recorded",
        &format!(
            "request:{}:{}:{}:{}",
            record.organization_id,
            record.location_id,
            record.request.provider_id,
            record.request.idempotency_key
        ),
        now,
    )?;
    Ok(record)
}

fn provider_summary_json_line(value: serde_json::Value) -> ApiResult<String> {
    serde_json::to_string(&value)
        .map_err(|_| ProviderCanisterError::InvalidInput("summary row encoding failed".to_owned()))
}

/// Analytics reporting source: one bounded metadata-only snapshot of provider
/// configs and deterministic sandbox request receipts at one location (first
/// 512 raw records per family), returned as fixed JSON metadata rows for the
/// configured Analytics integration canister on behalf of the authenticated
/// report requester.
#[update]
async fn provider_analytics_operations_summary(
    organization_id: String,
    location_id: String,
    principal: Principal,
) -> ApiResult<Vec<String>> {
    let caller = api::msg_caller();
    let analytics = ANALYTICS_CANISTER.with(|cell| *cell.borrow().get());
    if analytics == Principal::anonymous() || caller != analytics {
        return Err(ProviderCanisterError::NotFound);
    }
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    authorize(
        &organization_id,
        &location_id,
        principal,
        Capability::ReadGovernance,
    )
    .await?;
    let mut rows = Vec::new();
    let config_prefix = config_prefix(&organization_id, &location_id);
    CONFIGS.with(|configs| -> ApiResult<()> {
        let configs = configs.borrow();
        for entry in configs
            .range((
                RangeBound::Included(config_prefix.clone()),
                RangeBound::Unbounded,
            ))
            .take_while(|entry| entry.key().starts_with(&config_prefix))
            .take(512)
        {
            let record = decode::<ProviderConfigRecord>(&entry.value().0)?;
            if record.organization_id != organization_id || record.location_id != location_id {
                return Err(ProviderCanisterError::InvalidInput(
                    "stored provider config scope does not match the requested summary".to_owned(),
                ));
            }
            rows.push(provider_summary_json_line(serde_json::json!({
                "kind": "provider_config",
                "provider_id": record.config.provider_id,
                "kind_name": record.config.kind.as_str(),
                "enabled": record.config.enabled,
                "max_payload_bytes": record.config.max_payload_bytes,
                "timeout_seconds": record.config.timeout_seconds,
                "created_at_ns": record.created_at_ns,
                "updated_at_ns": record.updated_at_ns,
            }))?);
        }
        Ok(())
    })?;
    let request_scan_prefix = format!("request:{organization_id}:{location_id}:");
    REQUESTS.with(|requests| -> ApiResult<()> {
        let requests = requests.borrow();
        for entry in requests
            .range((RangeBound::Included(request_scan_prefix.clone()), RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&request_scan_prefix))
            .take(512)
        {
            let record = decode::<ProviderRequestRecord>(&entry.value().0)?;
            if record.organization_id != organization_id || record.location_id != location_id {
                return Err(ProviderCanisterError::InvalidInput(
                    "stored provider request scope does not match the requested summary".to_owned(),
                ));
            }
            let operation = match record.request.operation {
                kokonut_workflow::provider::ProviderOperation::Deliver => "deliver",
                kokonut_workflow::provider::ProviderOperation::Query => "query",
            };
            let retry_decision = match record.retry_decision {
                ProviderRetryDecision::Retry => "retry",
                ProviderRetryDecision::NoRetry => "no_retry",
                ProviderRetryDecision::Human => "human",
            };
            rows.push(provider_summary_json_line(serde_json::json!({
                "kind": "provider_request",
                "provider_id": record.request.provider_id,
                "request_idempotency_key": record.request.idempotency_key,
                "operation": operation,
                "payload_digest": record.request.payload_digest,
                "payload_bytes": record.request.payload_bytes,
                "state": record.response.provider_response.state.as_str(),
                "reconciliation_result": record.response.provider_response.reconciliation_result.as_str(),
                "human_disposition": record.response.provider_response.human_disposition.as_str(),
                "retry_decision": retry_decision,
                "human_review_disposition": record.human_review.as_ref().map(|review| review.disposition.as_str().to_owned()),
                "reviewed_at_ns": record.human_review.as_ref().map(|review| review.reviewed_at_ns),
                "recorded_at_ns": record.recorded_at_ns,
                "observed_at_ns": record.response.provider_response.observed_at_ns,
            }))?);
        }
        Ok(())
    })?;
    Ok(rows)
}

#[query]
fn provider_list_audit(
    after_sequence: Option<u64>,
    limit: Option<u16>,
) -> ApiResult<ProviderAuditPage> {
    let _ = provider_controller()?;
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
        .map(|bytes| decode::<ProviderAuditEntry>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_sequence = if has_more {
        entries.last().map(|entry| entry.sequence)
    } else {
        None
    };
    Ok(ProviderAuditPage {
        entries,
        next_after_sequence,
        scanned,
    })
}
