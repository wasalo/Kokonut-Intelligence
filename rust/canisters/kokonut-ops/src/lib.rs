//! `kokonut-ops` canister: controller-only resource budgets + alert evaluation.
//!
//! Extracted from `kokonut_core` so the identity canister can stay within the
//! fixed artifact budget while the ops surface grows. This canister stores
//! configuration, audit, owner-gated top-up request records, and controller
//! recovery records only. It has no top-up execution, cycles transfer,
//! controller mutation, network, alert delivery, key custody, or live recovery
//! execution. Read-only chain observation configs/receipts/reorgs are
//! append-only records; no RPC, provider, signer, or transaction submission.

use std::cell::RefCell;
use std::ops::Bound as RangeBound;

use candid::{CandidType, Principal};
use ic_cdk::{api, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    storable::Bound,
    DefaultMemoryImpl, StableBTreeMap, StableCell, Storable,
};
use kokonut_storage::{decode_current, encode, CURRENT_RECORD_VERSION, FIRST_SUPPORTED_VERSION};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

use kokonut_chain_ops::{
    ChainConfig, ChainError, ChainFinality, ChainNetwork, ChainReadAllowlist, ChainReadOperation,
    ChainReadReceipt, ChainReadRequest, ChainReorg,
};
use kokonut_ops::OpsError;
pub use kokonut_ops::{
    AlertLevel, BreakGlassRequest, ControllerPolicy, OwnershipTransferRequest, RecoveryAction,
    RecoveryRequestStatus, ResourceAlert, ResourceBudget, ResourceKind, TopUpPolicy, TopUpRequest,
    TopUpStatus,
};

const BUDGET_PREFIX: &str = "budget:";
const TOP_UP_POLICY_PREFIX: &str = "topup-policy:";
const TOP_UP_REQUEST_PREFIX: &str = "topup-request:";
const CONTROLLER_POLICY_PREFIX: &str = "controller-policy:";
const BREAK_GLASS_PREFIX: &str = "break-glass:";
const OWNERSHIP_TRANSFER_PREFIX: &str = "ownership-transfer:";
const CHAIN_CONFIG_PREFIX: &str = "chain-config:";
const CHAIN_RECEIPT_PREFIX: &str = "chain-receipt:";
const CHAIN_REORG_PREFIX: &str = "chain-reorg:";
const AUDIT_PAGE_DEFAULT: u16 = 25;
const AUDIT_PAGE_MAX: u16 = 100;
const MAX_IDEMPOTENCY_KEY_BYTES: usize = 128;

mod memory_id {
    pub const RESOURCE_BUDGETS: u8 = 0;
    pub const IDEMPOTENCY_RECEIPTS: u8 = 1;
    pub const AUDIT_EVENTS: u8 = 2;
    pub const AUDIT_COUNTER: u8 = 3;
    pub const TOP_UP_POLICIES: u8 = 4;
    pub const TOP_UP_REQUESTS: u8 = 5;
    pub const CONTROLLER_POLICIES: u8 = 6;
    pub const BREAK_GLASS_REQUESTS: u8 = 7;
    pub const OWNERSHIP_TRANSFERS: u8 = 8;
    pub const CHAIN_CONFIGS: u8 = 9;
    pub const CHAIN_RECEIPTS: u8 = 10;
    pub const CHAIN_REORGS: u8 = 11;
}

type Memory = VirtualMemory<DefaultMemoryImpl>;
type ApiResult<T> = Result<T, CanisterError>;

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum CanisterError {
    AnonymousCaller,
    InvalidInput(String),
    NotFound,
    AlreadyExists,
    IdempotencyConflict,
    StorageError,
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
pub struct ChainReadConfig {
    pub config_id: String,
    pub network: ChainNetwork,
    pub chain_id: u64,
    pub rpc_ref: String,
    pub finality_confirmations: u32,
    pub enabled: bool,
    pub source_record: String,
    pub source_version: u32,
}

impl ChainReadConfig {
    fn checked(mut self) -> Result<Self, ChainError> {
        self.config_id = checked_id(&self.config_id, "config_id")
            .map_err(|error| ChainError::InvalidInput(format!("{error:?}")))?;
        let config = ChainConfig {
            network: self.network,
            chain_id: self.chain_id,
            rpc_ref: self.rpc_ref.clone(),
            finality_confirmations: self.finality_confirmations,
            enabled: self.enabled,
            writes_enabled: false,
            source_record: self.source_record.clone(),
            source_version: self.source_version,
        }
        .checked()?;
        self.rpc_ref = config.rpc_ref;
        self.source_record = config.source_record;
        Ok(self)
    }

    fn chain_config(&self) -> ChainConfig {
        ChainConfig {
            network: self.network,
            chain_id: self.chain_id,
            rpc_ref: self.rpc_ref.clone(),
            finality_confirmations: self.finality_confirmations,
            enabled: self.enabled,
            writes_enabled: false,
            source_record: self.source_record.clone(),
            source_version: self.source_version,
        }
    }
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ChainReadObservationInput {
    pub config_id: String,
    pub request_id: String,
    pub network: ChainNetwork,
    pub operation: ChainReadOperation,
    pub target: String,
    pub block_number: Option<u64>,
    pub idempotency_key: String,
    pub source_record: String,
    pub source_version: u32,
    pub observed_block_number: u64,
    pub block_hash: String,
    pub state_root: Option<String>,
    pub confirmations: u32,
    pub response_digest: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ChainReadObservation {
    pub config_id: String,
    pub request: ChainReadRequest,
    pub receipt: ChainReadReceipt,
    pub finality: ChainFinality,
    pub observed_by: Principal,
    pub recorded_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ChainReorgInput {
    pub network: ChainNetwork,
    pub block_number: u64,
    pub old_block_hash: String,
    pub new_block_hash: String,
    pub reason: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ChainReorgRecord {
    pub reorg_key: String,
    pub reorg: ChainReorg,
    pub recorded_by: Principal,
    pub recorded_at_ns: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ChainReceipt<I, R> {
    input: I,
    result: R,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OpsAuditEntry {
    pub sequence: u64,
    pub actor: Principal,
    pub action: String,
    pub subject_id: String,
    pub occurred_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TopUpRequestInput {
    pub request_id: String,
    pub policy_id: String,
    pub canister: String,
    pub amount: u64,
    pub reason: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TopUpRequestRecord {
    pub request: TopUpRequest,
    pub policy_id: String,
    pub policy: TopUpPolicy,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct TopUpRequestReceipt {
    input: TopUpRequestInput,
    result: TopUpRequestRecord,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct TopUpDecisionReceipt {
    request_id: String,
    result: TopUpRequestRecord,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ControllerPolicyInput {
    pub policy_id: String,
    pub organization_id: String,
    pub controllers: Vec<Principal>,
    pub threshold: u8,
    pub recovery_principal: Principal,
    pub reason_digest: String,
    pub expires_at_ns: Option<u64>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BreakGlassInput {
    pub request_id: String,
    pub organization_id: String,
    pub policy_id: String,
    pub case_digest: String,
    pub allowed_actions: Vec<RecoveryAction>,
    pub expires_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BreakGlassRecord {
    pub policy_id: String,
    pub request: BreakGlassRequest,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OwnershipTransferInput {
    pub transfer_id: String,
    pub organization_id: String,
    pub policy_id: String,
    pub current_owner: Principal,
    pub new_owner: Principal,
    pub reason_digest: String,
    pub expires_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OwnershipTransferRecord {
    pub policy_id: String,
    pub request: OwnershipTransferRequest,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct RecoveryReceipt<I, R> {
    input: I,
    result: R,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OpsAuditPage {
    pub entries: Vec<OpsAuditEntry>,
    pub next_after_sequence: Option<u64>,
    pub scanned: u32,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static RESOURCE_BUDGETS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::RESOURCE_BUDGETS))))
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
    static TOP_UP_POLICIES: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::TOP_UP_POLICIES))))
    );
    static TOP_UP_REQUESTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::TOP_UP_REQUESTS))))
    );
    static CONTROLLER_POLICIES: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::CONTROLLER_POLICIES))))
    );
    static BREAK_GLASS_REQUESTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::BREAK_GLASS_REQUESTS))))
    );
    static OWNERSHIP_TRANSFERS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::OWNERSHIP_TRANSFERS))))
    );
    static CHAIN_CONFIGS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::CHAIN_CONFIGS))))
    );
    static CHAIN_RECEIPTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::CHAIN_RECEIPTS))))
    );
    static CHAIN_REORGS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::CHAIN_REORGS))))
    );
}

fn encode_record<T: Serialize>(payload: &T) -> ApiResult<Vec<u8>> {
    encode(payload).map_err(|_| CanisterError::StorageError)
}

fn decode<T: DeserializeOwned>(bytes: &[u8]) -> ApiResult<T> {
    decode_current(bytes).map_err(|_| CanisterError::StorageError)
}

fn ops_controller() -> ApiResult<Principal> {
    let caller = api::msg_caller();
    if caller == Principal::anonymous() {
        return Err(CanisterError::AnonymousCaller);
    }
    if !api::is_controller(&caller) {
        return Err(CanisterError::NotFound);
    }
    Ok(caller)
}

fn ops_error(error: OpsError) -> CanisterError {
    CanisterError::InvalidInput(error.message())
}

fn recovery_error(error: kokonut_ops::RecoveryError) -> CanisterError {
    CanisterError::InvalidInput(error.message())
}

fn chain_error(error: ChainError) -> CanisterError {
    CanisterError::InvalidInput(error.message())
}

fn validate_idempotency_key(key: &str) -> ApiResult<()> {
    if key.len() < 8
        || key.len() > MAX_IDEMPOTENCY_KEY_BYTES
        || !key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
    {
        return Err(CanisterError::InvalidInput(
            "idempotency key must be 8–128 ASCII letters, digits, '-' or '_'".to_owned(),
        ));
    }
    Ok(())
}

fn checked_id(value: &str, field: &str) -> ApiResult<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > 120 {
        return Err(CanisterError::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
        )));
    }
    Ok(value.to_owned())
}

fn budget_key(budget_id: &str) -> String {
    format!("{BUDGET_PREFIX}{budget_id}")
}
fn controller_policy_key(policy_id: &str) -> String {
    format!("{CONTROLLER_POLICY_PREFIX}{policy_id}")
}

fn break_glass_key(request_id: &str) -> String {
    format!("{BREAK_GLASS_PREFIX}{request_id}")
}

fn ownership_transfer_key(transfer_id: &str) -> String {
    format!("{OWNERSHIP_TRANSFER_PREFIX}{transfer_id}")
}

fn top_up_policy_key(policy_id: &str) -> String {
    format!("{TOP_UP_POLICY_PREFIX}{policy_id}")
}

fn top_up_request_key(request_id: &str) -> String {
    format!("{TOP_UP_REQUEST_PREFIX}{request_id}")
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
        .take(limit)
        .map(|bytes| decode::<T>(&bytes.0))
        .collect()
}

fn receipt_key(operation: &str, caller: Principal, key: &str) -> String {
    format!("{operation}:{}:{key}", caller.to_text())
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
    let next = sequence.checked_add(1).ok_or(CanisterError::StorageError)?;
    let event = OpsAuditEntry {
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

#[update]
fn ops_configure_resource_budget(
    budget: ResourceBudget,
    idempotency_key: String,
) -> ApiResult<ResourceBudget> {
    let caller = ops_controller()?;
    validate_idempotency_key(&idempotency_key)?;
    let budget = budget.checked().map_err(ops_error)?;
    let receipt_key = receipt_key("ops_resource_budget_configure", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ResourceBudget = decode(&bytes.0)?;
        if receipt != budget {
            return Err(CanisterError::IdempotencyConflict);
        }
        return Ok(receipt);
    }
    let key = budget_key(&budget.budget_id);
    if RESOURCE_BUDGETS.with(|budgets| budgets.borrow().contains_key(&key)) {
        return Err(CanisterError::AlreadyExists);
    }
    let bytes = encode_record(&budget)?;
    let receipt_bytes = bytes.clone();
    RESOURCE_BUDGETS.with(|budgets| {
        budgets.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "ops_resource_budget_configured",
        &format!("ops/resource-budget/{}", budget.budget_id),
        api::time(),
    )?;
    Ok(budget)
}

#[query]
fn ops_list_resource_budgets(
    after_budget_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<ResourceBudget>> {
    let _ = ops_controller()?;
    let limit = resolve_page_limit(limit)?;
    let after_budget_id = after_budget_id
        .map(|id| checked_id(&id, "after_budget_id"))
        .transpose()?;
    let start = match after_budget_id.as_deref() {
        Some(id) => RangeBound::Excluded(budget_key(id)),
        None => RangeBound::Included(BUDGET_PREFIX.to_owned()),
    };
    let batch: Vec<StableBytes> = RESOURCE_BUDGETS.with(|budgets| {
        let budgets = budgets.borrow();
        budgets
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(BUDGET_PREFIX))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<ResourceBudget>(&bytes.0))
        .collect()
}

#[query]
fn ops_evaluate_resource_budget(budget_id: String, usage: u64) -> ApiResult<ResourceAlert> {
    let _ = ops_controller()?;
    let budget_id = checked_id(&budget_id, "budget_id")?;
    let bytes = RESOURCE_BUDGETS
        .with(|budgets| budgets.borrow().get(&budget_key(&budget_id)))
        .ok_or(CanisterError::NotFound)?;
    let budget: ResourceBudget = decode(&bytes.0)?;
    Ok(budget.evaluate(usage))
}

#[query]
fn ops_list_audit(after_sequence: Option<u64>, limit: Option<u16>) -> ApiResult<OpsAuditPage> {
    let _ = ops_controller()?;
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
        .map(|bytes| decode::<OpsAuditEntry>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_sequence = if has_more {
        entries.last().map(|entry| entry.sequence)
    } else {
        None
    };
    Ok(OpsAuditPage {
        entries,
        next_after_sequence,
        scanned,
    })
}

fn resolve_page_limit(limit: Option<u16>) -> ApiResult<usize> {
    match limit {
        None => Ok(usize::from(AUDIT_PAGE_DEFAULT)),
        Some(0) => Err(CanisterError::InvalidInput(
            "limit must be between 1 and 100".to_owned(),
        )),
        Some(requested) if requested > AUDIT_PAGE_MAX => Err(CanisterError::InvalidInput(format!(
            "limit must be between 1 and {AUDIT_PAGE_MAX}"
        ))),
        Some(requested) => Ok(usize::from(requested)),
    }
}

#[update]
fn ops_configure_top_up_policy(
    policy: TopUpPolicy,
    idempotency_key: String,
) -> ApiResult<TopUpPolicy> {
    let caller = ops_controller()?;
    validate_idempotency_key(&idempotency_key)?;
    let policy = policy.checked().map_err(ops_error)?;
    let receipt_key = receipt_key("ops_top_up_policy_configure", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: TopUpPolicy = decode(&bytes.0)?;
        if receipt != policy {
            return Err(CanisterError::IdempotencyConflict);
        }
        return Ok(receipt);
    }
    let key = top_up_policy_key(&policy.policy_id);
    if TOP_UP_POLICIES.with(|policies| policies.borrow().contains_key(&key)) {
        return Err(CanisterError::AlreadyExists);
    }
    let bytes = encode_record(&policy)?;
    let receipt_bytes = bytes.clone();
    TOP_UP_POLICIES.with(|policies| {
        policies.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "ops_top_up_policy_configured",
        &format!("ops/top-up-policy/{}", policy.policy_id),
        api::time(),
    )?;
    Ok(policy)
}

#[query]
fn ops_get_top_up_policy(policy_id: String) -> ApiResult<TopUpPolicy> {
    let _ = ops_controller()?;
    let policy_id = checked_id(&policy_id, "policy_id")?;
    let bytes = TOP_UP_POLICIES
        .with(|policies| policies.borrow().get(&top_up_policy_key(&policy_id)))
        .ok_or(CanisterError::NotFound)?;
    decode(&bytes.0)
}

#[query]
fn ops_list_top_up_policies(
    after_policy_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<TopUpPolicy>> {
    let _ = ops_controller()?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_policy_id
        .map(|id| checked_id(&id, "after_policy_id"))
        .transpose()?
        .map(|id| top_up_policy_key(&id));
    TOP_UP_POLICIES.with(|policies| {
        let policies = policies.borrow();
        list_records(&policies, TOP_UP_POLICY_PREFIX, after_key, limit)
    })
}

#[update]
fn ops_request_top_up(
    input: TopUpRequestInput,
    idempotency_key: String,
) -> ApiResult<TopUpRequestRecord> {
    let caller = ops_controller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = TopUpRequestInput {
        request_id: checked_id(&input.request_id, "request_id")?,
        policy_id: checked_id(&input.policy_id, "policy_id")?,
        canister: checked_id(&input.canister, "canister")?,
        amount: input.amount,
        reason: input.reason.trim().to_owned(),
    };
    if input.reason.is_empty() || input.reason.len() > 4096 {
        return Err(CanisterError::InvalidInput(
            "reason must contain 1–4096 UTF-8 bytes".to_owned(),
        ));
    }
    let receipt_key = receipt_key("ops_top_up_request", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: TopUpRequestReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let policy_bytes = TOP_UP_POLICIES
        .with(|policies| policies.borrow().get(&top_up_policy_key(&input.policy_id)))
        .ok_or(CanisterError::NotFound)?;
    let policy: TopUpPolicy = decode(&policy_bytes.0)?;
    // This canister has no execution or observed top-up history. Passing
    // `None` is deliberate: an approval record is not a completed top-up and
    // must not be used to fabricate cooldown state.
    let request = TopUpRequest::new(
        input.request_id.clone(),
        input.canister.clone(),
        input.amount,
        input.reason.clone(),
        caller.to_text(),
        idempotency_key,
        api::time(),
        &policy,
        None,
    )
    .map_err(ops_error)?;
    let key = top_up_request_key(&request.request_id);
    if TOP_UP_REQUESTS.with(|requests| requests.borrow().contains_key(&key)) {
        return Err(CanisterError::AlreadyExists);
    }
    let record = TopUpRequestRecord {
        request: request.clone(),
        policy_id: input.policy_id.clone(),
        policy,
    };
    let receipt = TopUpRequestReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    TOP_UP_REQUESTS.with(|requests| {
        requests.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "ops_top_up_requested",
        &format!("ops/top-up-request/{}", request.request_id),
        api::time(),
    )?;
    Ok(record)
}

fn decide_top_up(
    request_id: String,
    idempotency_key: String,
    approve: bool,
) -> ApiResult<TopUpRequestRecord> {
    let caller = ops_controller()?;
    validate_idempotency_key(&idempotency_key)?;
    let request_id = checked_id(&request_id, "request_id")?;
    let operation = if approve {
        "ops_top_up_approve"
    } else {
        "ops_top_up_reject"
    };
    let receipt_key = receipt_key(operation, caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: TopUpDecisionReceipt = decode(&bytes.0)?;
        if receipt.request_id != request_id {
            return Err(CanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = top_up_request_key(&request_id);
    let bytes = TOP_UP_REQUESTS
        .with(|requests| requests.borrow().get(&key))
        .ok_or(CanisterError::NotFound)?;
    let mut record: TopUpRequestRecord = decode(&bytes.0)?;
    let now = api::time();
    // No top-up execution exists in this canister, so there is no observed
    // last top-up timestamp. Re-evaluate the immutable request snapshot only.
    if !record
        .policy
        .permits(&record.request.canister, record.request.amount, None, now)
    {
        return Err(CanisterError::InvalidInput(
            "stored top-up policy no longer permits this request".to_owned(),
        ));
    }
    if approve {
        record.request.approve(&caller.to_text(), now)
    } else {
        record.request.reject(&caller.to_text(), now)
    }
    .map_err(ops_error)?;
    let receipt = TopUpDecisionReceipt {
        request_id,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    TOP_UP_REQUESTS.with(|requests| {
        requests.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        if approve {
            "ops_top_up_approved"
        } else {
            "ops_top_up_rejected"
        },
        &format!("ops/top-up-request/{}", record.request.request_id),
        now,
    )?;
    Ok(record)
}

#[update]
fn ops_approve_top_up(
    request_id: String,
    idempotency_key: String,
) -> ApiResult<TopUpRequestRecord> {
    decide_top_up(request_id, idempotency_key, true)
}

#[update]
fn ops_reject_top_up(request_id: String, idempotency_key: String) -> ApiResult<TopUpRequestRecord> {
    decide_top_up(request_id, idempotency_key, false)
}

#[query]
fn ops_get_top_up_request(request_id: String) -> ApiResult<TopUpRequestRecord> {
    let _ = ops_controller()?;
    let request_id = checked_id(&request_id, "request_id")?;
    let bytes = TOP_UP_REQUESTS
        .with(|requests| requests.borrow().get(&top_up_request_key(&request_id)))
        .ok_or(CanisterError::NotFound)?;
    decode(&bytes.0)
}

#[query]
fn ops_list_top_up_requests(
    after_request_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<TopUpRequestRecord>> {
    let _ = ops_controller()?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_request_id
        .map(|id| checked_id(&id, "after_request_id"))
        .transpose()?
        .map(|id| top_up_request_key(&id));
    TOP_UP_REQUESTS.with(|requests| {
        let requests = requests.borrow();
        list_records(&requests, TOP_UP_REQUEST_PREFIX, after_key, limit)
    })
}

#[update]
fn ops_create_controller_policy(
    input: ControllerPolicyInput,
    idempotency_key: String,
) -> ApiResult<ControllerPolicy> {
    let caller = ops_controller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ControllerPolicyInput {
        policy_id: checked_id(&input.policy_id, "policy_id")?,
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        controllers: input.controllers,
        threshold: input.threshold,
        recovery_principal: input.recovery_principal,
        reason_digest: input.reason_digest.trim().to_owned(),
        expires_at_ns: input.expires_at_ns,
    };
    let receipt_key = receipt_key("ops_controller_policy_create", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: RecoveryReceipt<ControllerPolicyInput, ControllerPolicy> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = controller_policy_key(&input.policy_id);
    if CONTROLLER_POLICIES.with(|policies| policies.borrow().contains_key(&key)) {
        return Err(CanisterError::AlreadyExists);
    }
    let policy = ControllerPolicy {
        policy_id: input.policy_id.clone(),
        organization_id: input.organization_id.clone(),
        controllers: input.controllers.clone(),
        threshold: input.threshold,
        recovery_principal: input.recovery_principal,
        reason_digest: input.reason_digest.clone(),
        configured_by: caller,
        configured_at_ns: api::time(),
        expires_at_ns: input.expires_at_ns,
        revoked_at_ns: None,
    }
    .checked()
    .map_err(recovery_error)?;
    let receipt = RecoveryReceipt {
        input,
        result: policy.clone(),
    };
    let bytes = encode_record(&policy)?;
    let receipt_bytes = encode_record(&receipt)?;
    CONTROLLER_POLICIES.with(|policies| {
        policies.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "ops_controller_policy_created",
        &format!("ops/controller-policy/{}", policy.policy_id),
        api::time(),
    )?;
    Ok(policy)
}

#[query]
fn ops_get_controller_policy(policy_id: String) -> ApiResult<ControllerPolicy> {
    let _ = ops_controller()?;
    let policy_id = checked_id(&policy_id, "policy_id")?;
    let bytes = CONTROLLER_POLICIES
        .with(|policies| policies.borrow().get(&controller_policy_key(&policy_id)))
        .ok_or(CanisterError::NotFound)?;
    decode(&bytes.0)
}

#[query]
fn ops_list_controller_policies(
    after_policy_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<ControllerPolicy>> {
    let _ = ops_controller()?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_policy_id
        .map(|id| checked_id(&id, "after_policy_id"))
        .transpose()?
        .map(|id| controller_policy_key(&id));
    CONTROLLER_POLICIES.with(|policies| {
        let policies = policies.borrow();
        list_records(&policies, CONTROLLER_POLICY_PREFIX, after_key, limit)
    })
}

#[update]
fn ops_revoke_controller_policy(
    policy_id: String,
    idempotency_key: String,
) -> ApiResult<ControllerPolicy> {
    let caller = ops_controller()?;
    validate_idempotency_key(&idempotency_key)?;
    let policy_id = checked_id(&policy_id, "policy_id")?;
    let receipt_key = receipt_key("ops_controller_policy_revoke", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: RecoveryReceipt<String, ControllerPolicy> = decode(&bytes.0)?;
        if receipt.input != policy_id {
            return Err(CanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = controller_policy_key(&policy_id);
    let bytes = CONTROLLER_POLICIES
        .with(|policies| policies.borrow().get(&key))
        .ok_or(CanisterError::NotFound)?;
    let mut policy: ControllerPolicy = decode(&bytes.0)?;
    policy.revoke(caller, api::time()).map_err(recovery_error)?;
    let receipt = RecoveryReceipt {
        input: policy_id,
        result: policy.clone(),
    };
    let bytes = encode_record(&policy)?;
    let receipt_bytes = encode_record(&receipt)?;
    CONTROLLER_POLICIES.with(|policies| {
        policies.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "ops_controller_policy_revoked",
        &format!("ops/controller-policy/{}", policy.policy_id),
        api::time(),
    )?;
    Ok(policy)
}

fn load_break_glass(request_id: &str) -> ApiResult<BreakGlassRecord> {
    let bytes = BREAK_GLASS_REQUESTS
        .with(|requests| requests.borrow().get(&break_glass_key(request_id)))
        .ok_or(CanisterError::NotFound)?;
    decode(&bytes.0)
}

#[update]
fn ops_create_break_glass(
    input: BreakGlassInput,
    idempotency_key: String,
) -> ApiResult<BreakGlassRecord> {
    let caller = ops_controller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = BreakGlassInput {
        request_id: checked_id(&input.request_id, "request_id")?,
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        policy_id: checked_id(&input.policy_id, "policy_id")?,
        case_digest: input.case_digest.trim().to_owned(),
        allowed_actions: input.allowed_actions,
        expires_at_ns: input.expires_at_ns,
    };
    let receipt_key = receipt_key("ops_break_glass_create", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: RecoveryReceipt<BreakGlassInput, BreakGlassRecord> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = break_glass_key(&input.request_id);
    if BREAK_GLASS_REQUESTS.with(|requests| requests.borrow().contains_key(&key)) {
        return Err(CanisterError::AlreadyExists);
    }
    let policy_bytes = CONTROLLER_POLICIES
        .with(|policies| {
            policies
                .borrow()
                .get(&controller_policy_key(&input.policy_id))
        })
        .ok_or(CanisterError::NotFound)?;
    let policy: ControllerPolicy = decode(&policy_bytes.0)?;
    let request = BreakGlassRequest::new(
        input.request_id.clone(),
        input.organization_id.clone(),
        &policy,
        input.case_digest.clone(),
        caller,
        input.allowed_actions.clone(),
        input.expires_at_ns,
        api::time(),
    )
    .map_err(recovery_error)?;
    let record = BreakGlassRecord {
        policy_id: input.policy_id.clone(),
        request,
    };
    let receipt = RecoveryReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    BREAK_GLASS_REQUESTS.with(|requests| {
        requests.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "ops_break_glass_requested",
        &format!("ops/break-glass/{}", record.request.request_id),
        api::time(),
    )?;
    Ok(record)
}

#[query]
fn ops_get_break_glass(request_id: String) -> ApiResult<BreakGlassRecord> {
    let _ = ops_controller()?;
    let request_id = checked_id(&request_id, "request_id")?;
    load_break_glass(&request_id)
}

#[query]
fn ops_list_break_glass(
    after_request_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<BreakGlassRecord>> {
    let _ = ops_controller()?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_request_id
        .map(|id| checked_id(&id, "after_request_id"))
        .transpose()?
        .map(|id| break_glass_key(&id));
    BREAK_GLASS_REQUESTS.with(|requests| {
        let requests = requests.borrow();
        list_records(&requests, BREAK_GLASS_PREFIX, after_key, limit)
    })
}

fn decide_break_glass(
    request_id: String,
    idempotency_key: String,
    action: &'static str,
) -> ApiResult<BreakGlassRecord> {
    let caller = ops_controller()?;
    validate_idempotency_key(&idempotency_key)?;
    let request_id = checked_id(&request_id, "request_id")?;
    let receipt_key = receipt_key(
        match action {
            "approve" => "ops_break_glass_approve",
            "reject" => "ops_break_glass_reject",
            _ => "ops_break_glass_revoke",
        },
        caller,
        &idempotency_key,
    );
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: RecoveryReceipt<String, BreakGlassRecord> = decode(&bytes.0)?;
        if receipt.input != request_id {
            return Err(CanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let mut record = load_break_glass(&request_id)?;
    let policy_bytes = CONTROLLER_POLICIES
        .with(|policies| {
            policies
                .borrow()
                .get(&controller_policy_key(&record.policy_id))
        })
        .ok_or(CanisterError::NotFound)?;
    let policy: ControllerPolicy = decode(&policy_bytes.0)?;
    let now = api::time();
    match action {
        "approve" => record.request.approve(caller, &policy, now),
        "reject" => record.request.reject(caller, &policy, now),
        _ => record.request.revoke(caller, &policy, now),
    }
    .map_err(recovery_error)?;
    let receipt = RecoveryReceipt {
        input: request_id,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    BREAK_GLASS_REQUESTS.with(|requests| {
        requests.borrow_mut().insert(
            break_glass_key(&record.request.request_id),
            StableBytes(bytes),
        );
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    let audit_action = match action {
        "approve" => "ops_break_glass_approved",
        "reject" => "ops_break_glass_rejected",
        _ => "ops_break_glass_revoked",
    };
    record_audit(
        caller,
        audit_action,
        &format!("ops/break-glass/{}", record.request.request_id),
        now,
    )?;
    Ok(record)
}

#[update]
fn ops_approve_break_glass(
    request_id: String,
    idempotency_key: String,
) -> ApiResult<BreakGlassRecord> {
    decide_break_glass(request_id, idempotency_key, "approve")
}

#[update]
fn ops_reject_break_glass(
    request_id: String,
    idempotency_key: String,
) -> ApiResult<BreakGlassRecord> {
    decide_break_glass(request_id, idempotency_key, "reject")
}

#[update]
fn ops_revoke_break_glass(
    request_id: String,
    idempotency_key: String,
) -> ApiResult<BreakGlassRecord> {
    decide_break_glass(request_id, idempotency_key, "revoke")
}

fn load_ownership_transfer(transfer_id: &str) -> ApiResult<OwnershipTransferRecord> {
    let bytes = OWNERSHIP_TRANSFERS
        .with(|transfers| transfers.borrow().get(&ownership_transfer_key(transfer_id)))
        .ok_or(CanisterError::NotFound)?;
    decode(&bytes.0)
}

#[update]
fn ops_create_ownership_transfer(
    input: OwnershipTransferInput,
    idempotency_key: String,
) -> ApiResult<OwnershipTransferRecord> {
    let caller = ops_controller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = OwnershipTransferInput {
        transfer_id: checked_id(&input.transfer_id, "transfer_id")?,
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        policy_id: checked_id(&input.policy_id, "policy_id")?,
        current_owner: input.current_owner,
        new_owner: input.new_owner,
        reason_digest: input.reason_digest.trim().to_owned(),
        expires_at_ns: input.expires_at_ns,
    };
    let receipt_key = receipt_key("ops_ownership_transfer_create", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: RecoveryReceipt<OwnershipTransferInput, OwnershipTransferRecord> =
            decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = ownership_transfer_key(&input.transfer_id);
    if OWNERSHIP_TRANSFERS.with(|transfers| transfers.borrow().contains_key(&key)) {
        return Err(CanisterError::AlreadyExists);
    }
    let policy_bytes = CONTROLLER_POLICIES
        .with(|policies| {
            policies
                .borrow()
                .get(&controller_policy_key(&input.policy_id))
        })
        .ok_or(CanisterError::NotFound)?;
    let policy: ControllerPolicy = decode(&policy_bytes.0)?;
    if policy.organization_id != input.organization_id {
        return Err(CanisterError::InvalidInput(
            "policy organization mismatch".to_owned(),
        ));
    }
    let request = OwnershipTransferRequest::new(
        input.transfer_id.clone(),
        input.organization_id.clone(),
        input.current_owner,
        input.new_owner,
        input.reason_digest.clone(),
        caller,
        input.expires_at_ns,
        api::time(),
    )
    .map_err(recovery_error)?;
    let record = OwnershipTransferRecord {
        policy_id: input.policy_id.clone(),
        request,
    };
    let receipt = RecoveryReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    OWNERSHIP_TRANSFERS.with(|transfers| {
        transfers.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "ops_ownership_transfer_requested",
        &format!("ops/ownership-transfer/{}", record.request.transfer_id),
        api::time(),
    )?;
    Ok(record)
}

#[query]
fn ops_get_ownership_transfer(transfer_id: String) -> ApiResult<OwnershipTransferRecord> {
    let _ = ops_controller()?;
    let transfer_id = checked_id(&transfer_id, "transfer_id")?;
    load_ownership_transfer(&transfer_id)
}

#[query]
fn ops_list_ownership_transfers(
    after_transfer_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<OwnershipTransferRecord>> {
    let _ = ops_controller()?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_transfer_id
        .map(|id| checked_id(&id, "after_transfer_id"))
        .transpose()?
        .map(|id| ownership_transfer_key(&id));
    OWNERSHIP_TRANSFERS.with(|transfers| {
        let transfers = transfers.borrow();
        list_records(&transfers, OWNERSHIP_TRANSFER_PREFIX, after_key, limit)
    })
}

fn decide_ownership_transfer(
    transfer_id: String,
    idempotency_key: String,
    approve: bool,
) -> ApiResult<OwnershipTransferRecord> {
    let caller = ops_controller()?;
    validate_idempotency_key(&idempotency_key)?;
    let transfer_id = checked_id(&transfer_id, "transfer_id")?;
    let receipt_key = receipt_key(
        if approve {
            "ops_ownership_transfer_approve"
        } else {
            "ops_ownership_transfer_reject"
        },
        caller,
        &idempotency_key,
    );
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: RecoveryReceipt<String, OwnershipTransferRecord> = decode(&bytes.0)?;
        if receipt.input != transfer_id {
            return Err(CanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let mut record = load_ownership_transfer(&transfer_id)?;
    let policy_bytes = CONTROLLER_POLICIES
        .with(|policies| {
            policies
                .borrow()
                .get(&controller_policy_key(&record.policy_id))
        })
        .ok_or(CanisterError::NotFound)?;
    let policy: ControllerPolicy = decode(&policy_bytes.0)?;
    let now = api::time();
    if approve {
        record.request.approve(caller, &policy, now)
    } else {
        record.request.reject(caller, &policy, now)
    }
    .map_err(recovery_error)?;
    let receipt = RecoveryReceipt {
        input: transfer_id,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    OWNERSHIP_TRANSFERS.with(|transfers| {
        transfers.borrow_mut().insert(
            ownership_transfer_key(&record.request.transfer_id),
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
        if approve {
            "ops_ownership_transfer_approved"
        } else {
            "ops_ownership_transfer_rejected"
        },
        &format!("ops/ownership-transfer/{}", record.request.transfer_id),
        now,
    )?;
    Ok(record)
}

#[update]
fn ops_approve_ownership_transfer(
    transfer_id: String,
    idempotency_key: String,
) -> ApiResult<OwnershipTransferRecord> {
    decide_ownership_transfer(transfer_id, idempotency_key, true)
}

#[update]
fn ops_reject_ownership_transfer(
    transfer_id: String,
    idempotency_key: String,
) -> ApiResult<OwnershipTransferRecord> {
    decide_ownership_transfer(transfer_id, idempotency_key, false)
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StorageState {
    pub first_supported_version: u16,
    pub current_record_version: u16,
}

#[query]
fn storage_state() -> StorageState {
    StorageState {
        first_supported_version: FIRST_SUPPORTED_VERSION,
        current_record_version: CURRENT_RECORD_VERSION,
    }
}

fn chain_config_key(config_id: &str) -> String {
    format!("{CHAIN_CONFIG_PREFIX}{config_id}")
}

fn chain_receipt_key(request_id: &str) -> String {
    format!("{CHAIN_RECEIPT_PREFIX}{request_id}")
}

fn chain_reorg_key(reorg: &ChainReorg) -> String {
    format!(
        "{CHAIN_REORG_PREFIX}{}:{}:{}:{}",
        reorg.network.as_str(),
        reorg.block_number,
        reorg.old_block_hash,
        reorg.new_block_hash
    )
}

#[update]
fn ops_configure_chain_read(
    config: ChainReadConfig,
    idempotency_key: String,
) -> ApiResult<ChainReadConfig> {
    let caller = ops_controller()?;
    validate_idempotency_key(&idempotency_key)?;
    let config = config.checked().map_err(chain_error)?;
    let receipt_key = receipt_key("ops_chain_config_configure", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ChainReceipt<ChainReadConfig, ChainReadConfig> = decode(&bytes.0)?;
        if receipt.input != config {
            return Err(CanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = chain_config_key(&config.config_id);
    if CHAIN_CONFIGS.with(|configs| configs.borrow().contains_key(&key)) {
        return Err(CanisterError::AlreadyExists);
    }
    let receipt = ChainReceipt {
        input: config.clone(),
        result: config.clone(),
    };
    let bytes = encode_record(&config)?;
    let receipt_bytes = encode_record(&receipt)?;
    CHAIN_CONFIGS.with(|configs| {
        configs.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "ops_chain_config_recorded",
        &format!("ops/chain-config/{}", config.config_id),
        api::time(),
    )?;
    Ok(config)
}

#[query]
fn ops_list_chain_reads(
    after_config_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<ChainReadConfig>> {
    let _ = ops_controller()?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_config_id
        .map(|id| checked_id(&id, "after_config_id"))
        .transpose()?
        .map(|id| chain_config_key(&id));
    CHAIN_CONFIGS.with(|configs| {
        let configs = configs.borrow();
        list_records(&configs, CHAIN_CONFIG_PREFIX, after_key, limit)
    })
}

#[update]
fn ops_record_chain_receipt(
    input: ChainReadObservationInput,
    idempotency_key: String,
) -> ApiResult<ChainReadObservation> {
    let caller = ops_controller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ChainReadObservationInput {
        config_id: checked_id(&input.config_id, "config_id")?,
        request_id: checked_id(&input.request_id, "request_id")?,
        network: input.network,
        operation: input.operation,
        target: checked_id(&input.target, "target")?,
        block_number: input.block_number,
        idempotency_key: checked_id(&input.idempotency_key, "idempotency_key")?,
        source_record: checked_id(&input.source_record, "source_record")?,
        source_version: input.source_version,
        observed_block_number: input.observed_block_number,
        block_hash: input.block_hash.clone(),
        state_root: input.state_root.clone(),
        confirmations: input.confirmations,
        response_digest: input.response_digest.clone(),
    };
    let receipt_key = receipt_key("ops_chain_receipt_record", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ChainReceipt<ChainReadObservationInput, ChainReadObservation> =
            decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let config_bytes = CHAIN_CONFIGS
        .with(|configs| configs.borrow().get(&chain_config_key(&input.config_id)))
        .ok_or(CanisterError::NotFound)?;
    let config: ChainReadConfig = decode(&config_bytes.0)?;
    if config.network != input.network {
        return Err(CanisterError::InvalidInput(
            "receipt network does not match config".to_owned(),
        ));
    }
    let chain_config = config.chain_config();
    let allowlist = ChainReadAllowlist {
        networks: vec![chain_config.clone()],
    }
    .checked()
    .map_err(chain_error)?;
    let request = ChainReadRequest {
        request_id: input.request_id.clone(),
        network: input.network,
        operation: input.operation,
        target: input.target.clone(),
        block_number: input.block_number,
        idempotency_key: input.idempotency_key.clone(),
        source_record: input.source_record.clone(),
        source_version: input.source_version,
    }
    .checked(&allowlist)
    .map_err(chain_error)?;
    let now = api::time();
    let receipt = ChainReadReceipt {
        request_id: request.request_id.clone(),
        network: request.network,
        operation: request.operation,
        target: request.target.clone(),
        block_number: input.observed_block_number,
        block_hash: input.block_hash.clone(),
        state_root: input.state_root.clone(),
        confirmations: input.confirmations,
        response_digest: input.response_digest.clone(),
        source_record: request.source_record.clone(),
        source_version: request.source_version,
        observed_at_ns: now,
    }
    .checked(&chain_config, &request)
    .map_err(chain_error)?;
    let observation = ChainReadObservation {
        config_id: input.config_id.clone(),
        request: request.clone(),
        finality: receipt.finality(&chain_config),
        receipt,
        observed_by: caller,
        recorded_at_ns: now,
    };
    let key = chain_receipt_key(&request.request_id);
    if CHAIN_RECEIPTS.with(|receipts| receipts.borrow().contains_key(&key)) {
        return Err(CanisterError::AlreadyExists);
    }
    let receipt_record = ChainReceipt {
        input,
        result: observation.clone(),
    };
    let bytes = encode_record(&observation)?;
    let receipt_bytes = encode_record(&receipt_record)?;
    CHAIN_RECEIPTS.with(|receipts| {
        receipts.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "ops_chain_receipt_recorded",
        &format!(
            "ops/chain-receipt/{}/{}",
            observation.request.network.as_str(),
            observation.request.request_id
        ),
        now,
    )?;
    Ok(observation)
}

#[query]
fn ops_list_chain_receipts(
    after_request_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<ChainReadObservation>> {
    let _ = ops_controller()?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_request_id
        .map(|id| checked_id(&id, "after_request_id"))
        .transpose()?
        .map(|id| chain_receipt_key(&id));
    CHAIN_RECEIPTS.with(|receipts| {
        let receipts = receipts.borrow();
        list_records(&receipts, CHAIN_RECEIPT_PREFIX, after_key, limit)
    })
}

#[update]
fn ops_record_chain_reorg(
    input: ChainReorgInput,
    idempotency_key: String,
) -> ApiResult<ChainReorgRecord> {
    let caller = ops_controller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ChainReorgInput {
        network: input.network,
        block_number: input.block_number,
        old_block_hash: input.old_block_hash.clone(),
        new_block_hash: input.new_block_hash.clone(),
        reason: input.reason,
    };
    let receipt_key = receipt_key("ops_chain_reorg_record", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ChainReceipt<ChainReorgInput, ChainReorgRecord> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let now = api::time();
    let reorg = ChainReorg {
        network: input.network,
        block_number: input.block_number,
        old_block_hash: input.old_block_hash.clone(),
        new_block_hash: input.new_block_hash.clone(),
        detected_at_ns: now,
        reason: input.reason.clone(),
    }
    .checked()
    .map_err(chain_error)?;
    let key = chain_reorg_key(&reorg);
    if CHAIN_REORGS.with(|reorgs| reorgs.borrow().contains_key(&key)) {
        return Err(CanisterError::AlreadyExists);
    }
    let record = ChainReorgRecord {
        reorg_key: key.clone(),
        reorg: reorg.clone(),
        recorded_by: caller,
        recorded_at_ns: now,
    };
    let receipt = ChainReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    CHAIN_REORGS.with(|reorgs| {
        reorgs.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "ops_chain_reorg_recorded",
        &format!(
            "ops/chain-reorg/{}/{}",
            reorg.network.as_str(),
            reorg.block_number
        ),
        now,
    )?;
    Ok(record)
}

#[query]
fn ops_list_chain_reorgs(
    after_reorg_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<ChainReorgRecord>> {
    let _ = ops_controller()?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_reorg_key
        .map(|key| checked_id(&key, "after_reorg_key"))
        .transpose()?;
    CHAIN_REORGS.with(|reorgs| {
        let reorgs = reorgs.borrow();
        list_records(&reorgs, CHAIN_REORG_PREFIX, after_key, limit)
    })
}
