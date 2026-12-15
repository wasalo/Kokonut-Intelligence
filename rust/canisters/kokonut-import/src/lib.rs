//! `kokonut_import`: source-agnostic candidate import plans, dry-runs,
//! independent approval, client-mediated apply/rollback records, and
//! reconciliation.
//!
//! Core remains identity/membership authority. The canister calls the
//! configured core `integration_authorize` for the Import domain. It never
//! connects to a source, executes SQL, opens a URL, or writes a target
//! canister. Clients apply accepted records to targets with idempotent calls
//! and return target receipts; this canister records the complete apply or
//! rejects it without an execution record.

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
use kokonut_import::{
    ImportDryRun, ImportError, ImportPlan, ImportReconciliation, ImportRecordStatus, ImportSource,
};
use kokonut_policy::{role_grants, Capability};
use kokonut_storage::{decode_current, encode, CURRENT_RECORD_VERSION, FIRST_SUPPORTED_VERSION};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

const AUDIT_PAGE_DEFAULT: u16 = 25;
const AUDIT_PAGE_MAX: u16 = 100;
const MAX_IDEMPOTENCY_KEY_BYTES: usize = 128;
const MAX_TARGET_RECEIPTS: usize = 10_000;
const MAX_RECORD_BYTES: usize = 16 * 1024 * 1024;

mod memory_id {
    pub const CORE_CANISTER: u8 = 0;
    pub const PLANS: u8 = 1;
    pub const DRY_RUNS: u8 = 2;
    pub const EXECUTIONS: u8 = 3;
    pub const TOMBSTONES: u8 = 4;
    pub const IDEMPOTENCY_RECEIPTS: u8 = 5;
    pub const AUDIT_EVENTS: u8 = 6;
    pub const AUDIT_COUNTER: u8 = 7;
}

type Memory = VirtualMemory<DefaultMemoryImpl>;
type ApiResult<T> = Result<T, ImportErrorCanister>;

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ImportErrorCanister {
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
        max_size: MAX_RECORD_BYTES as u32,
        is_fixed_size: false,
    };
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ImportPlanInput {
    pub organization_id: String,
    pub location_id: String,
    pub plan_key: String,
    pub source: ImportSource,
    pub mappings: Vec<kokonut_import::ImportMapping>,
    pub records: Vec<kokonut_import::ImportRecord>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ImportPlanRecord {
    pub organization_id: String,
    pub location_id: String,
    pub plan: ImportPlan,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TargetIdentity {
    pub target_kind: String,
    pub target_id: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ImportDryRunInput {
    pub organization_id: String,
    pub location_id: String,
    pub plan_key: String,
    pub existing_target_ids: Vec<TargetIdentity>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ImportDryRunRecord {
    pub organization_id: String,
    pub location_id: String,
    pub dry_run: ImportDryRun,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ImportDecisionInput {
    pub organization_id: String,
    pub location_id: String,
    pub plan_key: String,
    pub reason: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ImportTargetReceipt {
    pub record_key: String,
    pub target_kind: String,
    pub target_id: String,
    pub payload_digest: String,
    pub idempotency_key: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ImportApplyInput {
    pub organization_id: String,
    pub location_id: String,
    pub plan_key: String,
    pub target_receipts: Vec<ImportTargetReceipt>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ImportExecutionRecord {
    pub organization_id: String,
    pub location_id: String,
    pub plan_key: String,
    pub reconciliation: ImportReconciliation,
    pub target_receipts: Vec<ImportTargetReceipt>,
    pub executed_by: String,
    pub executed_at_ns: u64,
    pub rollback_receipts: Vec<ImportTargetReceipt>,
    pub rollback_reason: Option<String>,
    pub rolled_back_by: Option<String>,
    pub rolled_back_at_ns: Option<u64>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ImportRollbackInput {
    pub organization_id: String,
    pub location_id: String,
    pub plan_key: String,
    pub reason: String,
    pub target_receipts: Vec<ImportTargetReceipt>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ImportTombstone {
    pub organization_id: String,
    pub location_id: String,
    pub plan_key: String,
    pub record_key: String,
    pub target_kind: String,
    pub target_id: String,
    pub payload_digest: String,
    pub reason: String,
    pub rolled_back_by: String,
    pub rolled_back_at_ns: u64,
    pub idempotency_key: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ImportAuditEntry {
    pub sequence: u64,
    pub actor: Principal,
    pub action: String,
    pub subject_id: String,
    pub occurred_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ImportAuditPage {
    pub entries: Vec<ImportAuditEntry>,
    pub next_after_sequence: Option<u64>,
    pub scanned: u32,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StorageState {
    pub first_supported_version: u16,
    pub current_record_version: u16,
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
    static PLANS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|manager| manager.borrow().get(MemoryId::new(memory_id::PLANS))))
    );
    static DRY_RUNS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|manager| manager.borrow().get(MemoryId::new(memory_id::DRY_RUNS))))
    );
    static EXECUTIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|manager| manager.borrow().get(MemoryId::new(memory_id::EXECUTIONS))))
    );
    static TOMBSTONES: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|manager| manager.borrow().get(MemoryId::new(memory_id::TOMBSTONES))))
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
}

fn import_error(error: ImportError) -> ImportErrorCanister {
    ImportErrorCanister::InvalidInput(error.message())
}

fn encode_record<T: Serialize>(payload: &T) -> ApiResult<Vec<u8>> {
    let bytes = encode(payload).map_err(|_| ImportErrorCanister::StorageError)?;
    if bytes.len() > MAX_RECORD_BYTES {
        return Err(ImportErrorCanister::InvalidInput(
            "encoded import record exceeds the storage bound".to_owned(),
        ));
    }
    Ok(bytes)
}

fn decode<T: DeserializeOwned>(bytes: &[u8]) -> ApiResult<T> {
    decode_current(bytes).map_err(|_| ImportErrorCanister::StorageError)
}

fn authenticated_caller() -> ApiResult<Principal> {
    let caller = api::msg_caller();
    if caller == Principal::anonymous() {
        return Err(ImportErrorCanister::AnonymousCaller);
    }
    Ok(caller)
}

fn import_controller() -> ApiResult<Principal> {
    let caller = authenticated_caller()?;
    if !api::is_controller(&caller) {
        return Err(ImportErrorCanister::NotFound);
    }
    Ok(caller)
}

fn validate_idempotency_key(key: &str) -> ApiResult<()> {
    if key.len() < 8
        || key.len() > MAX_IDEMPOTENCY_KEY_BYTES
        || !key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
    {
        return Err(ImportErrorCanister::InvalidInput(
            "idempotency key must be 8–128 ASCII letters, digits, '-' or '_'".to_owned(),
        ));
    }
    Ok(())
}

fn checked_id(value: &str, field: &str) -> ApiResult<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > 120 {
        return Err(ImportErrorCanister::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
        )));
    }
    Ok(value.to_owned())
}

fn receipt_key(operation: &str, caller: Principal, key: &str) -> String {
    format!("{operation}:{}:{key}", caller.to_text())
}

fn plan_key(organization_id: &str, key: &str) -> String {
    format!("plan:{organization_id}:{key}")
}

fn execution_key(organization_id: &str, key: &str) -> String {
    format!("execution:{organization_id}:{key}")
}

fn tombstone_prefix(organization_id: &str, plan_key_value: &str) -> String {
    format!("tombstone:{organization_id}:{plan_key_value}:")
}

fn tombstone_key(organization_id: &str, plan_key_value: &str, record_key: &str) -> String {
    format!(
        "{}{record_key}",
        tombstone_prefix(organization_id, plan_key_value)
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
        .ok_or(ImportErrorCanister::StorageError)?;
    let event = ImportAuditEntry {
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
        return Err(ImportErrorCanister::NotFound);
    }
    let response = ic_cdk::call::Call::unbounded_wait(core, "integration_authorize")
        .with_args(&(
            IntegrationDomain::Import,
            organization_id.to_owned(),
            location_id.to_owned(),
            principal,
        ))
        .await
        .map_err(|_| ImportErrorCanister::NotFound)?;
    let result: Result<MembershipRole, CoreError> = response
        .candid()
        .map_err(|_| ImportErrorCanister::NotFound)?;
    let role = result.map_err(|_| ImportErrorCanister::NotFound)?;
    if role_grants(role, capability) {
        Ok(())
    } else {
        Err(ImportErrorCanister::NotFound)
    }
}

fn load_plan(organization_id: &str, key: &str) -> ApiResult<ImportPlanRecord> {
    let bytes = PLANS
        .with(|plans| plans.borrow().get(&plan_key(organization_id, key)))
        .ok_or(ImportErrorCanister::NotFound)?;
    decode(&bytes.0)
}

fn load_dry_run(organization_id: &str, key: &str) -> ApiResult<ImportDryRunRecord> {
    let bytes = DRY_RUNS
        .with(|runs| runs.borrow().get(&plan_key(organization_id, key)))
        .ok_or(ImportErrorCanister::NotFound)?;
    decode(&bytes.0)
}

fn load_execution(organization_id: &str, key: &str) -> ApiResult<ImportExecutionRecord> {
    let bytes = EXECUTIONS
        .with(|executions| {
            executions
                .borrow()
                .get(&execution_key(organization_id, key))
        })
        .ok_or(ImportErrorCanister::NotFound)?;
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
        .take(limit + 1)
        .map(|entry| entry.value().clone())
        .collect();
    batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<T>(&bytes.0))
        .collect()
}

fn resolve_page_limit(limit: Option<u16>) -> ApiResult<usize> {
    match limit {
        None => Ok(usize::from(AUDIT_PAGE_DEFAULT)),
        Some(0) => Err(ImportErrorCanister::InvalidInput(
            "limit must be between 1 and 100".to_owned(),
        )),
        Some(requested) if requested > AUDIT_PAGE_MAX => Err(ImportErrorCanister::InvalidInput(
            format!("limit must be between 1 and {AUDIT_PAGE_MAX}"),
        )),
        Some(requested) => Ok(usize::from(requested)),
    }
}

fn validate_receipts(
    accepted: &[kokonut_import::ImportRecordResult],
    receipts: &[ImportTargetReceipt],
) -> ApiResult<()> {
    if receipts.is_empty() || receipts.len() > MAX_TARGET_RECEIPTS {
        return Err(ImportErrorCanister::InvalidInput(
            "target receipts must contain 1–10000 entries".to_owned(),
        ));
    }
    if receipts.len() != accepted.len() {
        return Err(ImportErrorCanister::InvalidInput(
            "every accepted record requires exactly one target receipt".to_owned(),
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    for receipt in receipts {
        checked_id(&receipt.record_key, "record_key")?;
        checked_id(&receipt.target_kind, "target_kind")?;
        checked_id(&receipt.target_id, "target_id")?;
        checked_id(&receipt.idempotency_key, "idempotency_key")?;
        if receipt.payload_digest.len() != 64
            || !receipt
                .payload_digest
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(ImportErrorCanister::InvalidInput(
                "payload_digest must be 64 hex characters".to_owned(),
            ));
        }
        if !seen.insert(receipt.record_key.clone()) {
            return Err(ImportErrorCanister::InvalidInput(
                "duplicate target receipt record_key".to_owned(),
            ));
        }
        let expected = accepted
            .iter()
            .find(|result| result.record_key == receipt.record_key)
            .ok_or_else(|| {
                ImportErrorCanister::InvalidInput(
                    "receipt does not match an accepted record".to_owned(),
                )
            })?;
        if expected.target_kind != receipt.target_kind
            || expected.target_id.as_deref() != Some(receipt.target_id.as_str())
            || expected.payload_digest != receipt.payload_digest
        {
            return Err(ImportErrorCanister::InvalidInput(
                "target receipt does not match the dry-run result".to_owned(),
            ));
        }
    }
    Ok(())
}

#[update]
fn import_configure_core_canister(core: Principal) -> ApiResult<Principal> {
    let caller = import_controller()?;
    if core == Principal::anonymous() {
        return Err(ImportErrorCanister::InvalidInput(
            "core canister must not be anonymous".to_owned(),
        ));
    }
    CORE_CANISTER.with(|cell| cell.borrow_mut().set(core));
    record_audit(
        caller,
        "import_core_configured",
        &format!("import/core/{core}"),
        api::time(),
    )?;
    Ok(core)
}

#[query]
fn import_core_canister() -> ApiResult<Principal> {
    let _ = import_controller()?;
    Ok(CORE_CANISTER.with(|cell| *cell.borrow().get()))
}

#[query]
fn import_storage_state() -> StorageState {
    StorageState {
        first_supported_version: FIRST_SUPPORTED_VERSION,
        current_record_version: CURRENT_RECORD_VERSION,
    }
}

#[update]
async fn import_create_plan(
    input: ImportPlanInput,
    idempotency_key: String,
) -> ApiResult<ImportPlanRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ImportPlanInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        plan_key: checked_id(&input.plan_key, "plan_key")?,
        source: input.source,
        mappings: input.mappings,
        records: input.records,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key("import_create_plan", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ImportReceipt<ImportPlanInput, ImportPlanRecord> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(ImportErrorCanister::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    if input.source.tenant_scope != input.organization_id {
        return Err(ImportErrorCanister::InvalidInput(
            "source tenant_scope must match organization_id".to_owned(),
        ));
    }
    let plan = ImportPlan::new(
        input.plan_key.clone(),
        input.source.clone(),
        input.mappings.clone(),
        input.records.clone(),
        caller.to_text(),
        api::time(),
    )
    .map_err(import_error)?;
    let record = ImportPlanRecord {
        organization_id: input.organization_id.clone(),
        location_id: input.location_id.clone(),
        plan,
    };
    let key = plan_key(&input.organization_id, &input.plan_key);
    if PLANS.with(|plans| plans.borrow().contains_key(&key)) {
        return Err(ImportErrorCanister::AlreadyExists);
    }
    let receipt = ImportReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    PLANS.with(|plans| {
        plans.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "import_plan_created",
        &format!("plan:{}:{}", record.organization_id, record.plan.plan_key),
        api::time(),
    )?;
    Ok(record)
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ImportReceipt<I, R> {
    input: I,
    result: R,
}

#[update]
async fn import_get_plan(
    organization_id: String,
    location_id: String,
    plan_key_value: String,
) -> ApiResult<ImportPlanRecord> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let plan_key_value = checked_id(&plan_key_value, "plan_key")?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let record = load_plan(&organization_id, &plan_key_value)?;
    if record.location_id != location_id {
        return Err(ImportErrorCanister::NotFound);
    }
    Ok(record)
}

#[update]
async fn import_list_plans(
    organization_id: String,
    location_id: String,
    after_plan_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<ImportPlanRecord>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_plan_key
        .map(|key| checked_id(&key, "after_plan_key"))
        .transpose()?
        .map(|key| plan_key(&organization_id, &key));
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let prefix = format!("plan:{organization_id}:");
    PLANS.with(|plans| {
        let plans = plans.borrow();
        let records: Vec<ImportPlanRecord> = list_records(&plans, &prefix, after_key, limit)?;
        Ok(records
            .into_iter()
            .filter(|record| record.location_id == location_id)
            .collect())
    })
}

#[update]
async fn import_dry_run(
    input: ImportDryRunInput,
    idempotency_key: String,
) -> ApiResult<ImportDryRunRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ImportDryRunInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        plan_key: checked_id(&input.plan_key, "plan_key")?,
        existing_target_ids: input.existing_target_ids,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key("import_dry_run", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ImportReceipt<ImportDryRunInput, ImportDryRunRecord> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(ImportErrorCanister::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    if input.existing_target_ids.len() > MAX_TARGET_RECEIPTS {
        return Err(ImportErrorCanister::InvalidInput(
            "too many existing target ids".to_owned(),
        ));
    }
    let mut existing = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for target in &input.existing_target_ids {
        let kind = checked_id(&target.target_kind, "target_kind")?;
        let id = checked_id(&target.target_id, "target_id")?;
        if !seen.insert((kind.clone(), id.clone())) {
            return Err(ImportErrorCanister::InvalidInput(
                "duplicate existing target identity".to_owned(),
            ));
        }
        existing.push((kind, id));
    }
    let plan = load_plan(&input.organization_id, &input.plan_key)?;
    if plan.location_id != input.location_id {
        return Err(ImportErrorCanister::NotFound);
    }
    if EXECUTIONS.with(|executions| {
        executions
            .borrow()
            .contains_key(&execution_key(&input.organization_id, &input.plan_key))
    }) {
        return Err(ImportErrorCanister::InvalidInput(
            "executed plans cannot be dry-run again".to_owned(),
        ));
    }
    let dry_run = ImportDryRun::execute(&plan.plan, &existing).map_err(import_error)?;
    let record = ImportDryRunRecord {
        organization_id: input.organization_id.clone(),
        location_id: input.location_id.clone(),
        dry_run,
    };
    let receipt = ImportReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    DRY_RUNS.with(|runs| {
        runs.borrow_mut().insert(
            plan_key(&record.organization_id, &record.dry_run.plan_key),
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
        "import_dry_run_recorded",
        &format!(
            "plan:{}:{}:{}:{}:{}",
            record.organization_id,
            record.dry_run.plan_key,
            record.dry_run.accepted,
            record.dry_run.rejected,
            record.dry_run.conflicts
        ),
        api::time(),
    )?;
    Ok(record)
}

async fn decide_plan(
    input: ImportDecisionInput,
    idempotency_key: String,
    approve: bool,
) -> ApiResult<ImportPlanRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ImportDecisionInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        plan_key: checked_id(&input.plan_key, "plan_key")?,
        reason: input.reason.trim().to_owned(),
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ReviewGovernance,
    )
    .await?;
    let operation = if approve {
        "import_approve_plan"
    } else {
        "import_reject_plan"
    };
    let receipt_key = receipt_key(operation, caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ImportReceipt<ImportDecisionInput, ImportPlanRecord> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(ImportErrorCanister::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let mut record = load_plan(&input.organization_id, &input.plan_key)?;
    if record.location_id != input.location_id {
        return Err(ImportErrorCanister::NotFound);
    }
    if approve {
        record
            .plan
            .approval
            .approve(&caller.to_text(), &input.reason, api::time())
            .map_err(import_error)?;
    } else {
        record
            .plan
            .approval
            .reject(&caller.to_text(), &input.reason, api::time())
            .map_err(import_error)?;
    }
    let receipt = ImportReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    PLANS.with(|plans| {
        plans.borrow_mut().insert(
            plan_key(&record.organization_id, &record.plan.plan_key),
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
            "import_plan_approved"
        } else {
            "import_plan_rejected"
        },
        &format!("plan:{}:{}", record.organization_id, record.plan.plan_key),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn import_approve_plan(
    input: ImportDecisionInput,
    idempotency_key: String,
) -> ApiResult<ImportPlanRecord> {
    decide_plan(input, idempotency_key, true).await
}

#[update]
async fn import_reject_plan(
    input: ImportDecisionInput,
    idempotency_key: String,
) -> ApiResult<ImportPlanRecord> {
    decide_plan(input, idempotency_key, false).await
}

#[update]
async fn import_apply(
    input: ImportApplyInput,
    idempotency_key: String,
) -> ApiResult<ImportExecutionRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ImportApplyInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        plan_key: checked_id(&input.plan_key, "plan_key")?,
        target_receipts: input.target_receipts,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key("import_apply", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ImportReceipt<ImportApplyInput, ImportExecutionRecord> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(ImportErrorCanister::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = execution_key(&input.organization_id, &input.plan_key);
    if EXECUTIONS.with(|executions| executions.borrow().contains_key(&key)) {
        return Err(ImportErrorCanister::AlreadyExists);
    }
    let plan = load_plan(&input.organization_id, &input.plan_key)?;
    if plan.location_id != input.location_id {
        return Err(ImportErrorCanister::NotFound);
    }
    let dry_run = load_dry_run(&input.organization_id, &input.plan_key)?;
    if dry_run.location_id != input.location_id {
        return Err(ImportErrorCanister::NotFound);
    }
    let accepted: Vec<kokonut_import::ImportRecordResult> = dry_run
        .dry_run
        .results
        .iter()
        .filter(|result| result.status == ImportRecordStatus::Pending)
        .cloned()
        .collect();
    validate_receipts(&accepted, &input.target_receipts)?;
    let reconciliation =
        ImportReconciliation::apply(dry_run.dry_run, plan.plan.approval.clone(), api::time())
            .map_err(import_error)?;
    let record = ImportExecutionRecord {
        organization_id: input.organization_id.clone(),
        location_id: input.location_id.clone(),
        plan_key: input.plan_key.clone(),
        reconciliation,
        target_receipts: input.target_receipts.clone(),
        executed_by: caller.to_text(),
        executed_at_ns: api::time(),
        rollback_receipts: Vec::new(),
        rollback_reason: None,
        rolled_back_by: None,
        rolled_back_at_ns: None,
    };
    let receipt = ImportReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    EXECUTIONS.with(|executions| {
        executions.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "import_apply_recorded",
        &format!(
            "plan:{}:{}:{}",
            record.organization_id, record.plan_key, record.reconciliation.applied
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn import_get_execution(
    organization_id: String,
    location_id: String,
    plan_key_value: String,
) -> ApiResult<ImportExecutionRecord> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let plan_key_value = checked_id(&plan_key_value, "plan_key")?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let record = load_execution(&organization_id, &plan_key_value)?;
    if record.location_id != location_id {
        return Err(ImportErrorCanister::NotFound);
    }
    Ok(record)
}

#[update]
async fn import_list_executions(
    organization_id: String,
    location_id: String,
    after_plan_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<ImportExecutionRecord>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_plan_key
        .map(|key| checked_id(&key, "after_plan_key"))
        .transpose()?
        .map(|key| execution_key(&organization_id, &key));
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let prefix = format!("execution:{organization_id}:");
    EXECUTIONS.with(|executions| {
        let executions = executions.borrow();
        let records: Vec<ImportExecutionRecord> =
            list_records(&executions, &prefix, after_key, limit)?;
        Ok(records
            .into_iter()
            .filter(|record| record.location_id == location_id)
            .collect())
    })
}

#[update]
async fn import_rollback(
    input: ImportRollbackInput,
    idempotency_key: String,
) -> ApiResult<ImportExecutionRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ImportRollbackInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        plan_key: checked_id(&input.plan_key, "plan_key")?,
        reason: input.reason.trim().to_owned(),
        target_receipts: input.target_receipts,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ReviewGovernance,
    )
    .await?;
    let receipt_key = receipt_key("import_rollback", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ImportReceipt<ImportRollbackInput, ImportExecutionRecord> = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(ImportErrorCanister::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let mut record = load_execution(&input.organization_id, &input.plan_key)?;
    if record.location_id != input.location_id {
        return Err(ImportErrorCanister::NotFound);
    }
    if record.rolled_back_at_ns.is_some() {
        return Err(ImportErrorCanister::InvalidInput(
            "import already rolled back".to_owned(),
        ));
    }
    let plan = load_plan(&input.organization_id, &input.plan_key)?;
    if plan.plan.approval.approved_by.as_deref() != Some(caller.to_text().as_str()) {
        return Err(ImportErrorCanister::InvalidInput(
            "rollback requires original independent approver".to_owned(),
        ));
    }
    let accepted: Vec<kokonut_import::ImportRecordResult> = record
        .reconciliation
        .dry_run
        .results
        .iter()
        .filter(|result| result.status == ImportRecordStatus::Pending)
        .cloned()
        .collect();
    validate_receipts(&accepted, &input.target_receipts)?;
    let now = api::time();
    let mut tombstones = Vec::new();
    for receipt in &input.target_receipts {
        let tombstone = ImportTombstone {
            organization_id: input.organization_id.clone(),
            location_id: input.location_id.clone(),
            plan_key: input.plan_key.clone(),
            record_key: receipt.record_key.clone(),
            target_kind: receipt.target_kind.clone(),
            target_id: receipt.target_id.clone(),
            payload_digest: receipt.payload_digest.clone(),
            reason: input.reason.clone(),
            rolled_back_by: caller.to_text(),
            rolled_back_at_ns: now,
            idempotency_key: receipt.idempotency_key.clone(),
        };
        let key = tombstone_key(&input.organization_id, &input.plan_key, &receipt.record_key);
        if TOMBSTONES.with(|tombstones| tombstones.borrow().contains_key(&key)) {
            return Err(ImportErrorCanister::AlreadyExists);
        }
        tombstones.push((key, tombstone));
    }
    record.reconciliation = record
        .reconciliation
        .rollback(&caller.to_text(), &input.reason, now)
        .map_err(import_error)?;
    record.rollback_receipts = input.target_receipts.clone();
    record.rollback_reason = Some(input.reason.clone());
    record.rolled_back_by = Some(caller.to_text());
    record.rolled_back_at_ns = Some(now);
    let receipt = ImportReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    for (key, tombstone) in tombstones {
        let bytes = encode_record(&tombstone)?;
        TOMBSTONES.with(|tombstones| {
            tombstones.borrow_mut().insert(key, StableBytes(bytes));
        });
    }
    EXECUTIONS.with(|executions| {
        executions.borrow_mut().insert(
            execution_key(&record.organization_id, &record.plan_key),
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
        "import_rollback_recorded",
        &format!("plan:{}:{}", record.organization_id, record.plan_key),
        now,
    )?;
    Ok(record)
}

#[update]
async fn import_get_tombstone(
    organization_id: String,
    location_id: String,
    plan_key_value: String,
    record_key: String,
) -> ApiResult<ImportTombstone> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let plan_key_value = checked_id(&plan_key_value, "plan_key")?;
    let record_key = checked_id(&record_key, "record_key")?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let bytes = TOMBSTONES
        .with(|tombstones| {
            tombstones.borrow().get(&tombstone_key(
                &organization_id,
                &plan_key_value,
                &record_key,
            ))
        })
        .ok_or(ImportErrorCanister::NotFound)?;
    let record: ImportTombstone = decode(&bytes.0)?;
    if record.location_id != location_id {
        return Err(ImportErrorCanister::NotFound);
    }
    Ok(record)
}

#[update]
async fn import_list_tombstones(
    organization_id: String,
    location_id: String,
    plan_key_value: String,
    after_record_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<ImportTombstone>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let plan_key_value = checked_id(&plan_key_value, "plan_key")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_record_key
        .map(|key| checked_id(&key, "after_record_key"))
        .transpose()?
        .map(|key| tombstone_key(&organization_id, &plan_key_value, &key));
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let prefix = tombstone_prefix(&organization_id, &plan_key_value);
    TOMBSTONES.with(|tombstones| {
        let tombstones = tombstones.borrow();
        let records: Vec<ImportTombstone> = list_records(&tombstones, &prefix, after_key, limit)?;
        Ok(records
            .into_iter()
            .filter(|record| record.location_id == location_id)
            .collect())
    })
}

#[query]
fn import_list_audit(
    after_sequence: Option<u64>,
    limit: Option<u16>,
) -> ApiResult<ImportAuditPage> {
    let _ = import_controller()?;
    let limit = resolve_page_limit(limit)?;
    let start = match after_sequence {
        Some(sequence) => RangeBound::Excluded(audit_key(sequence)),
        None => RangeBound::Included(audit_key(0)),
    };
    let entries = AUDIT_EVENTS.with(|events| {
        let events = events.borrow();
        events
            .range((start, RangeBound::Unbounded))
            .take(limit)
            .map(|entry| decode::<ImportAuditEntry>(&entry.value().0))
            .collect::<ApiResult<Vec<_>>>()
    })?;
    let next_after_sequence = if entries.len() == limit {
        entries.last().map(|entry| entry.sequence)
    } else {
        None
    };
    Ok(ImportAuditPage {
        entries,
        next_after_sequence,
        scanned: limit as u32,
    })
}
