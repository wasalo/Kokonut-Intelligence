//! `kokonut-ops` canister: controller-only resource budgets + alert evaluation.
//!
//! Extracted from `kokonut_core` so the identity canister can stay within the
//! fixed artifact budget while the ops surface grows. This canister stores
//! configuration and audit records only. It has no top-up policy/request,
//! cycles transfer, controller mutation, network, or alert delivery.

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

use kokonut_ops::OpsError;
pub use kokonut_ops::{AlertLevel, ResourceAlert, ResourceBudget, ResourceKind};

const BUDGET_PREFIX: &str = "budget:";
const AUDIT_PAGE_DEFAULT: u16 = 25;
const AUDIT_PAGE_MAX: u16 = 100;
const MAX_IDEMPOTENCY_KEY_BYTES: usize = 128;

mod memory_id {
    pub const RESOURCE_BUDGETS: u8 = 0;
    pub const IDEMPOTENCY_RECEIPTS: u8 = 1;
    pub const AUDIT_EVENTS: u8 = 2;
    pub const AUDIT_COUNTER: u8 = 3;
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
pub struct OpsAuditEntry {
    pub sequence: u64,
    pub actor: Principal,
    pub action: String,
    pub subject_id: String,
    pub occurred_at_ns: u64,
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
