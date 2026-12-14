//! `kokonut_strategy` canister: advisory governance strategy and Delphi records.
//!
//! Core remains the identity/organization/membership authority. This canister
//! calls the configured core `integration_authorize` method for the Strategy
//! domain after every asynchronous boundary and writes only in that callback.
//! It has no proposal execution, treasury action, external provider, chain
//! write, or autonomous agent authority.

use std::cell::RefCell;
use std::ops::Bound as RangeBound;

use candid::{CandidType, Principal};
use ic_cdk::{api, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    storable::Bound,
    DefaultMemoryImpl, StableBTreeMap, StableCell, Storable,
};
use kokonut_governance::{
    ActorContext, DelphiFacilitatorType, DelphiMinorityReport, DelphiRecommendation, DelphiStudy,
    DelphiVariation, StrategyObjective,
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
    pub const STUDIES: u8 = 1;
    pub const RECOMMENDATIONS: u8 = 2;
    pub const MINORITY_REPORTS: u8 = 3;
    pub const OBJECTIVES: u8 = 4;
    pub const IDEMPOTENCY_RECEIPTS: u8 = 5;
    pub const AUDIT_EVENTS: u8 = 6;
    pub const AUDIT_COUNTER: u8 = 7;
}

type Memory = VirtualMemory<DefaultMemoryImpl>;
type ApiResult<T> = Result<T, StrategyError>;

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum StrategyError {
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
pub struct StudyInput {
    pub organization_id: String,
    pub location_id: String,
    pub study_key: String,
    pub title: String,
    pub description: Option<String>,
    pub variation: DelphiVariation,
    pub facilitator_type: DelphiFacilitatorType,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StudyRecord {
    pub organization_id: String,
    pub study: DelphiStudy,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RecommendationInput {
    pub organization_id: String,
    pub study_key: String,
    pub recommendation_key: String,
    pub title: String,
    pub summary: String,
    pub evidence_refs: Vec<String>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RecommendationRecord {
    pub organization_id: String,
    pub recommendation: DelphiRecommendation,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MinorityReportInput {
    pub organization_id: String,
    pub study_key: String,
    pub report_key: String,
    pub title: String,
    pub position_summary: String,
    pub rationale: String,
    pub evidence_refs: Vec<String>,
    pub implications: Option<String>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MinorityReportRecord {
    pub organization_id: String,
    pub report: DelphiMinorityReport,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ObjectiveInput {
    pub organization_id: String,
    pub location_id: String,
    pub objective_key: String,
    pub title: String,
    pub description: Option<String>,
    pub owner_role_key: Option<String>,
    pub evidence_refs: Vec<String>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ObjectiveRecord {
    pub organization_id: String,
    pub location_id: String,
    pub objective: StrategyObjective,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StudyTransitionInput {
    pub organization_id: String,
    pub study_key: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RecommendationKeyInput {
    pub organization_id: String,
    pub study_key: String,
    pub recommendation_key: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RecommendationReviewInput {
    pub organization_id: String,
    pub study_key: String,
    pub recommendation_key: String,
    pub reason: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MinorityKeyInput {
    pub organization_id: String,
    pub study_key: String,
    pub report_key: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MinorityReviewInput {
    pub organization_id: String,
    pub study_key: String,
    pub report_key: String,
    pub notes: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ObjectiveKeyInput {
    pub organization_id: String,
    pub objective_key: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ObjectiveReviewInput {
    pub organization_id: String,
    pub objective_key: String,
    pub reason: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StrategyAuditEntry {
    pub sequence: u64,
    pub actor: Principal,
    pub action: String,
    pub subject_id: String,
    pub occurred_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StrategyAuditPage {
    pub entries: Vec<StrategyAuditEntry>,
    pub next_after_sequence: Option<u64>,
    pub scanned: u32,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StorageState {
    pub first_supported_version: u16,
    pub current_record_version: u16,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct StudyReceipt {
    input: StudyInput,
    result: StudyRecord,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct StudyTransitionReceipt {
    input: StudyTransitionInput,
    result: StudyRecord,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct RecommendationReceipt {
    input: RecommendationInput,
    result: RecommendationRecord,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct RecommendationKeyReceipt {
    input: RecommendationKeyInput,
    result: RecommendationRecord,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct RecommendationReviewReceipt {
    input: RecommendationReviewInput,
    result: RecommendationRecord,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct MinorityReceipt {
    input: MinorityReportInput,
    result: MinorityReportRecord,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct MinorityKeyReceipt {
    input: MinorityKeyInput,
    result: MinorityReportRecord,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct MinorityReviewReceipt {
    input: MinorityReviewInput,
    result: MinorityReportRecord,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ObjectiveReceipt {
    input: ObjectiveInput,
    result: ObjectiveRecord,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ObjectiveKeyReceipt {
    input: ObjectiveKeyInput,
    result: ObjectiveRecord,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ObjectiveReviewReceipt {
    input: ObjectiveReviewInput,
    result: ObjectiveRecord,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static CORE_CANISTER: RefCell<StableCell<Principal, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::CORE_CANISTER)), Principal::anonymous()))
    );
    static STUDIES: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::STUDIES))))
    );
    static RECOMMENDATIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::RECOMMENDATIONS))))
    );
    static MINORITY_REPORTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::MINORITY_REPORTS))))
    );
    static OBJECTIVES: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::OBJECTIVES))))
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
    encode(payload).map_err(|_| StrategyError::StorageError)
}

fn decode<T: DeserializeOwned>(bytes: &[u8]) -> ApiResult<T> {
    decode_current(bytes).map_err(|_| StrategyError::StorageError)
}

fn authenticated_caller() -> ApiResult<Principal> {
    let caller = api::msg_caller();
    if caller == Principal::anonymous() {
        return Err(StrategyError::AnonymousCaller);
    }
    Ok(caller)
}

fn strategy_controller() -> ApiResult<Principal> {
    let caller = authenticated_caller()?;
    if !api::is_controller(&caller) {
        return Err(StrategyError::NotFound);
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
        return Err(StrategyError::InvalidInput(
            "idempotency key must be 8–128 ASCII letters, digits, '-', '_' or '.'".to_owned(),
        ));
    }
    Ok(())
}

fn checked_id(value: &str, field: &str) -> ApiResult<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > 120 {
        return Err(StrategyError::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
        )));
    }
    Ok(value.to_owned())
}

fn receipt_key(operation: &str, caller: Principal, key: &str) -> String {
    format!("{operation}:{}:{key}", caller.to_text())
}

fn study_key(organization_id: &str, study_key: &str) -> String {
    format!("study:{organization_id}:{study_key}")
}

fn recommendation_key(organization_id: &str, study_key: &str, key: &str) -> String {
    format!("recommendation:{organization_id}:{study_key}:{key}")
}

fn minority_key(organization_id: &str, study_key: &str, key: &str) -> String {
    format!("minority:{organization_id}:{study_key}:{key}")
}

fn objective_key(organization_id: &str, key: &str) -> String {
    format!("objective:{organization_id}:{key}")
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
    let next = sequence.checked_add(1).ok_or(StrategyError::StorageError)?;
    let event = StrategyAuditEntry {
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
        return Err(StrategyError::NotFound);
    }
    let response = ic_cdk::call::Call::unbounded_wait(core, "integration_authorize")
        .with_args(&(
            IntegrationDomain::Strategy,
            organization_id.to_owned(),
            location_id.to_owned(),
            principal,
        ))
        .await
        .map_err(|_| StrategyError::NotFound)?;
    let result: Result<MembershipRole, CoreError> =
        response.candid().map_err(|_| StrategyError::NotFound)?;
    let role = result.map_err(|_| StrategyError::NotFound)?;
    if role_grants(role, capability) {
        Ok(())
    } else {
        Err(StrategyError::NotFound)
    }
}

fn load_study(organization_id: &str, key: &str) -> ApiResult<StudyRecord> {
    let bytes = STUDIES
        .with(|studies| studies.borrow().get(&study_key(organization_id, key)))
        .ok_or(StrategyError::NotFound)?;
    decode(&bytes.0)
}

fn load_recommendation(
    organization_id: &str,
    study_key_value: &str,
    key: &str,
) -> ApiResult<RecommendationRecord> {
    let bytes = RECOMMENDATIONS
        .with(|records| {
            records
                .borrow()
                .get(&recommendation_key(organization_id, study_key_value, key))
        })
        .ok_or(StrategyError::NotFound)?;
    decode(&bytes.0)
}

fn load_minority(
    organization_id: &str,
    study_key_value: &str,
    key: &str,
) -> ApiResult<MinorityReportRecord> {
    let bytes = MINORITY_REPORTS
        .with(|records| {
            records
                .borrow()
                .get(&minority_key(organization_id, study_key_value, key))
        })
        .ok_or(StrategyError::NotFound)?;
    decode(&bytes.0)
}

fn load_objective(organization_id: &str, key: &str) -> ApiResult<ObjectiveRecord> {
    let bytes = OBJECTIVES
        .with(|records| records.borrow().get(&objective_key(organization_id, key)))
        .ok_or(StrategyError::NotFound)?;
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
        Some(0) => Err(StrategyError::InvalidInput(
            "limit must be between 1 and 100".to_owned(),
        )),
        Some(requested) if requested > AUDIT_PAGE_MAX => Err(StrategyError::InvalidInput(format!(
            "limit must be between 1 and {AUDIT_PAGE_MAX}"
        ))),
        Some(requested) => Ok(usize::from(requested)),
    }
}

#[update]
async fn strategy_configure_core_canister(core: Principal) -> ApiResult<Principal> {
    let caller = strategy_controller()?;
    if core == Principal::anonymous() {
        return Err(StrategyError::InvalidInput(
            "core canister must not be anonymous".to_owned(),
        ));
    }
    CORE_CANISTER.with(|cell| cell.borrow_mut().set(core));
    record_audit(
        caller,
        "strategy_core_canister_configured",
        &format!("core:{core}"),
        api::time(),
    )?;
    Ok(core)
}

#[query]
fn strategy_core_canister() -> ApiResult<Principal> {
    let _ = strategy_controller()?;
    Ok(CORE_CANISTER.with(|cell| *cell.borrow().get()))
}

#[query]
fn strategy_storage_state() -> StorageState {
    StorageState {
        first_supported_version: FIRST_SUPPORTED_VERSION,
        current_record_version: CURRENT_RECORD_VERSION,
    }
}

#[update]
async fn strategy_create_study(
    input: StudyInput,
    idempotency_key: String,
) -> ApiResult<StudyRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = StudyInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        study_key: checked_id(&input.study_key, "study_key")?,
        title: input.title.trim().to_owned(),
        description: input
            .description
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty()),
        variation: input.variation,
        facilitator_type: input.facilitator_type,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key("strategy_create_study", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: StudyReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(StrategyError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let study = DelphiStudy::new(
        input.study_key.clone(),
        Some(input.location_id.clone()),
        input.title.clone(),
        input.description.clone(),
        input.variation,
        input.facilitator_type,
        caller.to_text(),
        api::time(),
    )
    .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    let key = study_key(&input.organization_id, &input.study_key);
    if STUDIES.with(|studies| studies.borrow().contains_key(&key)) {
        return Err(StrategyError::AlreadyExists);
    }
    let record = StudyRecord {
        organization_id: input.organization_id.clone(),
        study,
    };
    let receipt = StudyReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    STUDIES.with(|studies| {
        studies.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "strategy_study_created",
        &format!(
            "study:{}:{}",
            record.organization_id, record.study.study_key
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn strategy_list_studies(
    organization_id: String,
    location_id: String,
    after_study_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<StudyRecord>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_study_key
        .map(|key| checked_id(&key, "after_study_key"))
        .transpose()?
        .map(|key| study_key(&organization_id, &key));
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let prefix = format!("study:{organization_id}:");
    STUDIES.with(|studies| {
        let studies = studies.borrow();
        list_records_filtered(
            &studies,
            &prefix,
            after_key,
            limit,
            |record: &StudyRecord| {
                record.study.location_id.as_deref() == Some(location_id.as_str())
            },
        )
    })
}

#[update]
async fn strategy_open_study(
    input: StudyTransitionInput,
    idempotency_key: String,
) -> ApiResult<StudyRecord> {
    transition_study(input, idempotency_key, "strategy_open_study", "open").await
}

#[update]
async fn strategy_close_study(
    input: StudyTransitionInput,
    idempotency_key: String,
) -> ApiResult<StudyRecord> {
    transition_study(input, idempotency_key, "strategy_close_study", "close").await
}

async fn transition_study(
    input: StudyTransitionInput,
    idempotency_key: String,
    operation: &'static str,
    action: &'static str,
) -> ApiResult<StudyRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = StudyTransitionInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        study_key: checked_id(&input.study_key, "study_key")?,
    };
    let mut record = load_study(&input.organization_id, &input.study_key)?;
    let location_id = record
        .study
        .location_id
        .clone()
        .ok_or(StrategyError::NotFound)?;
    authorize(
        &input.organization_id,
        &location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key(operation, caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: StudyTransitionReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(StrategyError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let actor = ActorContext::human(caller)
        .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    if action == "open" {
        record.study.open(&actor, api::time())
    } else {
        record.study.close(&actor, api::time())
    }
    .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    let receipt = StudyTransitionReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    STUDIES.with(|studies| {
        studies.borrow_mut().insert(
            study_key(&record.organization_id, &record.study.study_key),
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
        if action == "open" {
            "strategy_study_opened"
        } else {
            "strategy_study_closed"
        },
        &format!(
            "study:{}:{}:{action}",
            record.organization_id, record.study.study_key
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn strategy_create_recommendation(
    input: RecommendationInput,
    idempotency_key: String,
) -> ApiResult<RecommendationRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = RecommendationInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        study_key: checked_id(&input.study_key, "study_key")?,
        recommendation_key: checked_id(&input.recommendation_key, "recommendation_key")?,
        title: input.title.trim().to_owned(),
        summary: input.summary.trim().to_owned(),
        evidence_refs: input
            .evidence_refs
            .into_iter()
            .map(|value| checked_id(&value, "evidence_ref"))
            .collect::<ApiResult<Vec<_>>>()?,
    };
    let study = load_study(&input.organization_id, &input.study_key)?;
    let location_id = study
        .study
        .location_id
        .clone()
        .ok_or(StrategyError::NotFound)?;
    authorize(
        &input.organization_id,
        &location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key("strategy_create_recommendation", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: RecommendationReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(StrategyError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = recommendation_key(
        &input.organization_id,
        &input.study_key,
        &input.recommendation_key,
    );
    if RECOMMENDATIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(StrategyError::AlreadyExists);
    }
    let recommendation = DelphiRecommendation::new(
        input.study_key.clone(),
        input.recommendation_key.clone(),
        input.title.clone(),
        input.summary.clone(),
        input.evidence_refs.clone(),
        caller.to_text(),
        api::time(),
    )
    .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    let record = RecommendationRecord {
        organization_id: input.organization_id.clone(),
        recommendation,
    };
    let receipt = RecommendationReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    RECOMMENDATIONS.with(|records| {
        records.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "strategy_recommendation_created",
        &format!(
            "recommendation:{}:{}:{}",
            record.organization_id,
            record.recommendation.study_key,
            record.recommendation.recommendation_key
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn strategy_list_recommendations(
    organization_id: String,
    study_key: String,
    after_recommendation_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<RecommendationRecord>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let study_key = checked_id(&study_key, "study_key")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_recommendation_key
        .map(|key| checked_id(&key, "after_recommendation_key"))
        .transpose()?
        .map(|key| recommendation_key(&organization_id, &study_key, &key));
    let study = load_study(&organization_id, &study_key)?;
    let location_id = study
        .study
        .location_id
        .clone()
        .ok_or(StrategyError::NotFound)?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let prefix = format!("recommendation:{organization_id}:{study_key}:");
    RECOMMENDATIONS.with(|records| {
        let records = records.borrow();
        list_records(&records, &prefix, after_key, limit)
    })
}

#[update]
async fn strategy_submit_recommendation(
    input: RecommendationKeyInput,
    idempotency_key: String,
) -> ApiResult<RecommendationRecord> {
    transition_recommendation_key(
        input,
        idempotency_key,
        "strategy_submit_recommendation",
        "submit",
    )
    .await
}

#[update]
async fn strategy_publish_recommendation(
    input: RecommendationKeyInput,
    idempotency_key: String,
) -> ApiResult<RecommendationRecord> {
    transition_recommendation_key(
        input,
        idempotency_key,
        "strategy_publish_recommendation",
        "publish",
    )
    .await
}

async fn transition_recommendation_key(
    input: RecommendationKeyInput,
    idempotency_key: String,
    operation: &'static str,
    action: &'static str,
) -> ApiResult<RecommendationRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = RecommendationKeyInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        study_key: checked_id(&input.study_key, "study_key")?,
        recommendation_key: checked_id(&input.recommendation_key, "recommendation_key")?,
    };
    let mut record = load_recommendation(
        &input.organization_id,
        &input.study_key,
        &input.recommendation_key,
    )?;
    let study = load_study(&input.organization_id, &input.study_key)?;
    let location_id = study
        .study
        .location_id
        .clone()
        .ok_or(StrategyError::NotFound)?;
    let capability = if action == "submit" {
        Capability::ManageGovernance
    } else {
        Capability::ReviewGovernance
    };
    authorize(&input.organization_id, &location_id, caller, capability).await?;
    let receipt_key = receipt_key(operation, caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: RecommendationKeyReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(StrategyError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let actor = ActorContext::human(caller)
        .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    if action == "submit" {
        record.recommendation.submit(&actor, api::time())
    } else {
        record.recommendation.publish(&actor, api::time())
    }
    .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    let receipt = RecommendationKeyReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    RECOMMENDATIONS.with(|records| {
        records.borrow_mut().insert(
            recommendation_key(
                &record.organization_id,
                &record.recommendation.study_key,
                &record.recommendation.recommendation_key,
            ),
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
        if action == "submit" {
            "strategy_recommendation_submitted"
        } else {
            "strategy_recommendation_published"
        },
        &format!(
            "recommendation:{}:{}:{}:{action}",
            record.organization_id,
            record.recommendation.study_key,
            record.recommendation.recommendation_key
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn strategy_verify_recommendation(
    input: RecommendationReviewInput,
    idempotency_key: String,
) -> ApiResult<RecommendationRecord> {
    transition_recommendation_review(
        input,
        idempotency_key,
        "strategy_verify_recommendation",
        "verify",
    )
    .await
}

#[update]
async fn strategy_reject_recommendation(
    input: RecommendationReviewInput,
    idempotency_key: String,
) -> ApiResult<RecommendationRecord> {
    transition_recommendation_review(
        input,
        idempotency_key,
        "strategy_reject_recommendation",
        "reject",
    )
    .await
}

#[update]
async fn strategy_rework_recommendation(
    input: RecommendationReviewInput,
    idempotency_key: String,
) -> ApiResult<RecommendationRecord> {
    transition_recommendation_review(
        input,
        idempotency_key,
        "strategy_rework_recommendation",
        "rework",
    )
    .await
}

async fn transition_recommendation_review(
    input: RecommendationReviewInput,
    idempotency_key: String,
    operation: &'static str,
    action: &'static str,
) -> ApiResult<RecommendationRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = RecommendationReviewInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        study_key: checked_id(&input.study_key, "study_key")?,
        recommendation_key: checked_id(&input.recommendation_key, "recommendation_key")?,
        reason: input.reason.trim().to_owned(),
    };
    let mut record = load_recommendation(
        &input.organization_id,
        &input.study_key,
        &input.recommendation_key,
    )?;
    let study = load_study(&input.organization_id, &input.study_key)?;
    let location_id = study
        .study
        .location_id
        .clone()
        .ok_or(StrategyError::NotFound)?;
    authorize(
        &input.organization_id,
        &location_id,
        caller,
        Capability::ReviewGovernance,
    )
    .await?;
    let receipt_key = receipt_key(operation, caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: RecommendationReviewReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(StrategyError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let actor = ActorContext::human(caller)
        .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    match action {
        "verify" => record
            .recommendation
            .verify(&actor, &input.reason, api::time()),
        "reject" => record
            .recommendation
            .reject(&actor, &input.reason, api::time()),
        _ => record
            .recommendation
            .rework(&actor, &input.reason, api::time()),
    }
    .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    let receipt = RecommendationReviewReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    RECOMMENDATIONS.with(|records| {
        records.borrow_mut().insert(
            recommendation_key(
                &record.organization_id,
                &record.recommendation.study_key,
                &record.recommendation.recommendation_key,
            ),
            StableBytes(bytes),
        );
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    let audit_action = match action {
        "verify" => "strategy_recommendation_verified",
        "reject" => "strategy_recommendation_rejected",
        _ => "strategy_recommendation_reworked",
    };
    record_audit(
        caller,
        audit_action,
        &format!(
            "recommendation:{}:{}:{}:{action}",
            record.organization_id,
            record.recommendation.study_key,
            record.recommendation.recommendation_key
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn strategy_create_minority_report(
    input: MinorityReportInput,
    idempotency_key: String,
) -> ApiResult<MinorityReportRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = MinorityReportInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        study_key: checked_id(&input.study_key, "study_key")?,
        report_key: checked_id(&input.report_key, "report_key")?,
        title: input.title.trim().to_owned(),
        position_summary: input.position_summary.trim().to_owned(),
        rationale: input.rationale.trim().to_owned(),
        evidence_refs: input
            .evidence_refs
            .into_iter()
            .map(|value| checked_id(&value, "evidence_ref"))
            .collect::<ApiResult<Vec<_>>>()?,
        implications: input
            .implications
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty()),
    };
    let study = load_study(&input.organization_id, &input.study_key)?;
    let location_id = study
        .study
        .location_id
        .clone()
        .ok_or(StrategyError::NotFound)?;
    authorize(
        &input.organization_id,
        &location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key("strategy_create_minority", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: MinorityReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(StrategyError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = minority_key(&input.organization_id, &input.study_key, &input.report_key);
    if MINORITY_REPORTS.with(|records| records.borrow().contains_key(&key)) {
        return Err(StrategyError::AlreadyExists);
    }
    let report = DelphiMinorityReport::new(
        input.study_key.clone(),
        input.report_key.clone(),
        input.title.clone(),
        input.position_summary.clone(),
        input.rationale.clone(),
        input.evidence_refs.clone(),
        input.implications.clone(),
        caller.to_text(),
        api::time(),
    )
    .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    let record = MinorityReportRecord {
        organization_id: input.organization_id.clone(),
        report,
    };
    let receipt = MinorityReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    MINORITY_REPORTS.with(|records| {
        records.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "strategy_minority_created",
        &format!(
            "minority:{}:{}:{}",
            record.organization_id, record.report.study_key, record.report.report_key
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn strategy_list_minority_reports(
    organization_id: String,
    study_key: String,
    after_report_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<MinorityReportRecord>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let study_key = checked_id(&study_key, "study_key")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_report_key
        .map(|key| checked_id(&key, "after_report_key"))
        .transpose()?
        .map(|key| minority_key(&organization_id, &study_key, &key));
    let study = load_study(&organization_id, &study_key)?;
    let location_id = study
        .study
        .location_id
        .clone()
        .ok_or(StrategyError::NotFound)?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let prefix = format!("minority:{organization_id}:{study_key}:");
    MINORITY_REPORTS.with(|records| {
        let records = records.borrow();
        list_records(&records, &prefix, after_key, limit)
    })
}

#[update]
async fn strategy_submit_minority_report(
    input: MinorityKeyInput,
    idempotency_key: String,
) -> ApiResult<MinorityReportRecord> {
    transition_minority_key(input, idempotency_key, "strategy_submit_minority", "submit").await
}

#[update]
async fn strategy_publish_minority_report(
    input: MinorityKeyInput,
    idempotency_key: String,
) -> ApiResult<MinorityReportRecord> {
    transition_minority_key(
        input,
        idempotency_key,
        "strategy_publish_minority",
        "publish",
    )
    .await
}

async fn transition_minority_key(
    input: MinorityKeyInput,
    idempotency_key: String,
    operation: &'static str,
    action: &'static str,
) -> ApiResult<MinorityReportRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = MinorityKeyInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        study_key: checked_id(&input.study_key, "study_key")?,
        report_key: checked_id(&input.report_key, "report_key")?,
    };
    let mut record = load_minority(&input.organization_id, &input.study_key, &input.report_key)?;
    let study = load_study(&input.organization_id, &input.study_key)?;
    let location_id = study
        .study
        .location_id
        .clone()
        .ok_or(StrategyError::NotFound)?;
    let capability = if action == "submit" {
        Capability::ManageGovernance
    } else {
        Capability::ReviewGovernance
    };
    authorize(&input.organization_id, &location_id, caller, capability).await?;
    let receipt_key = receipt_key(operation, caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: MinorityKeyReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(StrategyError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let actor = ActorContext::human(caller)
        .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    if action == "submit" {
        record.report.submit(&actor, api::time())
    } else {
        record.report.publish(&actor, api::time())
    }
    .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    let receipt = MinorityKeyReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    MINORITY_REPORTS.with(|records| {
        records.borrow_mut().insert(
            minority_key(
                &record.organization_id,
                &record.report.study_key,
                &record.report.report_key,
            ),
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
        if action == "submit" {
            "strategy_minority_submitted"
        } else {
            "strategy_minority_published"
        },
        &format!(
            "minority:{}:{}:{}:{action}",
            record.organization_id, record.report.study_key, record.report.report_key
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn strategy_verify_minority_report(
    input: MinorityReviewInput,
    idempotency_key: String,
) -> ApiResult<MinorityReportRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = MinorityReviewInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        study_key: checked_id(&input.study_key, "study_key")?,
        report_key: checked_id(&input.report_key, "report_key")?,
        notes: input.notes.trim().to_owned(),
    };
    let mut record = load_minority(&input.organization_id, &input.study_key, &input.report_key)?;
    let study = load_study(&input.organization_id, &input.study_key)?;
    let location_id = study
        .study
        .location_id
        .clone()
        .ok_or(StrategyError::NotFound)?;
    authorize(
        &input.organization_id,
        &location_id,
        caller,
        Capability::ReviewGovernance,
    )
    .await?;
    let receipt_key = receipt_key("strategy_verify_minority", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: MinorityReviewReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(StrategyError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let actor = ActorContext::human(caller)
        .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    record
        .report
        .verify(&actor, &input.notes, api::time())
        .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    let receipt = MinorityReviewReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    MINORITY_REPORTS.with(|records| {
        records.borrow_mut().insert(
            minority_key(
                &record.organization_id,
                &record.report.study_key,
                &record.report.report_key,
            ),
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
        "strategy_minority_verified",
        &format!(
            "minority:{}:{}:{}:verify",
            record.organization_id, record.report.study_key, record.report.report_key
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn strategy_create_objective(
    input: ObjectiveInput,
    idempotency_key: String,
) -> ApiResult<ObjectiveRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ObjectiveInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        objective_key: checked_id(&input.objective_key, "objective_key")?,
        title: input.title.trim().to_owned(),
        description: input
            .description
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty()),
        owner_role_key: input
            .owner_role_key
            .map(|value| checked_id(&value, "owner_role_key"))
            .transpose()?,
        evidence_refs: input
            .evidence_refs
            .into_iter()
            .map(|value| checked_id(&value, "evidence_ref"))
            .collect::<ApiResult<Vec<_>>>()?,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key("strategy_create_objective", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ObjectiveReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(StrategyError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = objective_key(&input.organization_id, &input.objective_key);
    if OBJECTIVES.with(|records| records.borrow().contains_key(&key)) {
        return Err(StrategyError::AlreadyExists);
    }
    let objective = StrategyObjective::new(
        input.objective_key.clone(),
        input.title.clone(),
        input.description.clone(),
        input.owner_role_key.clone(),
        input.evidence_refs.clone(),
        caller.to_text(),
        api::time(),
    )
    .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    let record = ObjectiveRecord {
        organization_id: input.organization_id.clone(),
        location_id: input.location_id.clone(),
        objective,
    };
    let receipt = ObjectiveReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    OBJECTIVES.with(|records| {
        records.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "strategy_objective_created",
        &format!(
            "objective:{}:{}",
            record.organization_id, record.objective.objective_key
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn strategy_list_objectives(
    organization_id: String,
    location_id: String,
    after_objective_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<ObjectiveRecord>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_objective_key
        .map(|key| checked_id(&key, "after_objective_key"))
        .transpose()?
        .map(|key| objective_key(&organization_id, &key));
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let prefix = format!("objective:{organization_id}:");
    OBJECTIVES.with(|records| {
        let records = records.borrow();
        list_records_filtered(
            &records,
            &prefix,
            after_key,
            limit,
            |record: &ObjectiveRecord| record.location_id == location_id,
        )
    })
}

#[update]
async fn strategy_submit_objective(
    input: ObjectiveKeyInput,
    idempotency_key: String,
) -> ApiResult<ObjectiveRecord> {
    transition_objective_key(
        input,
        idempotency_key,
        "strategy_submit_objective",
        "submit",
    )
    .await
}

#[update]
async fn strategy_activate_objective(
    input: ObjectiveKeyInput,
    idempotency_key: String,
) -> ApiResult<ObjectiveRecord> {
    transition_objective_key(
        input,
        idempotency_key,
        "strategy_activate_objective",
        "activate",
    )
    .await
}

#[update]
async fn strategy_complete_objective(
    input: ObjectiveKeyInput,
    idempotency_key: String,
) -> ApiResult<ObjectiveRecord> {
    transition_objective_key(
        input,
        idempotency_key,
        "strategy_complete_objective",
        "complete",
    )
    .await
}

async fn transition_objective_key(
    input: ObjectiveKeyInput,
    idempotency_key: String,
    operation: &'static str,
    action: &'static str,
) -> ApiResult<ObjectiveRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ObjectiveKeyInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        objective_key: checked_id(&input.objective_key, "objective_key")?,
    };
    let mut record = load_objective(&input.organization_id, &input.objective_key)?;
    authorize(
        &input.organization_id,
        &record.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key(operation, caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ObjectiveKeyReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(StrategyError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let actor = ActorContext::human(caller)
        .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    match action {
        "submit" => record.objective.submit(&actor, api::time()),
        "activate" => record.objective.activate(&actor, api::time()),
        _ => record.objective.complete(&actor, api::time()),
    }
    .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    let receipt = ObjectiveKeyReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    OBJECTIVES.with(|records| {
        records.borrow_mut().insert(
            objective_key(&record.organization_id, &record.objective.objective_key),
            StableBytes(bytes),
        );
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    let audit_action = match action {
        "submit" => "strategy_objective_submitted",
        "activate" => "strategy_objective_activated",
        _ => "strategy_objective_completed",
    };
    record_audit(
        caller,
        audit_action,
        &format!(
            "objective:{}:{}:{action}",
            record.organization_id, record.objective.objective_key
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn strategy_approve_objective(
    input: ObjectiveReviewInput,
    idempotency_key: String,
) -> ApiResult<ObjectiveRecord> {
    transition_objective_review(
        input,
        idempotency_key,
        "strategy_approve_objective",
        "approve",
    )
    .await
}

#[update]
async fn strategy_reject_objective(
    input: ObjectiveReviewInput,
    idempotency_key: String,
) -> ApiResult<ObjectiveRecord> {
    transition_objective_review(
        input,
        idempotency_key,
        "strategy_reject_objective",
        "reject",
    )
    .await
}

async fn transition_objective_review(
    input: ObjectiveReviewInput,
    idempotency_key: String,
    operation: &'static str,
    action: &'static str,
) -> ApiResult<ObjectiveRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ObjectiveReviewInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        objective_key: checked_id(&input.objective_key, "objective_key")?,
        reason: input.reason.trim().to_owned(),
    };
    let mut record = load_objective(&input.organization_id, &input.objective_key)?;
    authorize(
        &input.organization_id,
        &record.location_id,
        caller,
        Capability::ReviewGovernance,
    )
    .await?;
    let receipt_key = receipt_key(operation, caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ObjectiveReviewReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(StrategyError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let actor = ActorContext::human(caller)
        .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    if action == "approve" {
        record.objective.approve(&actor, &input.reason, api::time())
    } else {
        record.objective.reject(&actor, &input.reason, api::time())
    }
    .map_err(|error| StrategyError::InvalidInput(error.message()))?;
    let receipt = ObjectiveReviewReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    OBJECTIVES.with(|records| {
        records.borrow_mut().insert(
            objective_key(&record.organization_id, &record.objective.objective_key),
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
        if action == "approve" {
            "strategy_objective_approved"
        } else {
            "strategy_objective_rejected"
        },
        &format!(
            "objective:{}:{}:{action}",
            record.organization_id, record.objective.objective_key
        ),
        api::time(),
    )?;
    Ok(record)
}

#[query]
fn strategy_list_audit(
    after_sequence: Option<u64>,
    limit: Option<u16>,
) -> ApiResult<StrategyAuditPage> {
    let _ = strategy_controller()?;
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
        .map(|bytes| decode::<StrategyAuditEntry>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_sequence = if has_more {
        entries.last().map(|entry| entry.sequence)
    } else {
        None
    };
    Ok(StrategyAuditPage {
        entries,
        next_after_sequence,
        scanned,
    })
}
