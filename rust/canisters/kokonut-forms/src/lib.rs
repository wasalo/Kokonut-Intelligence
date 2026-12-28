//! `kokonut_forms` canister: canonical Forms of Capital + valuation registry.
//!
//! Identity and organization/location membership stay canonical in
//! `kokonut_core`. This canister calls the configured core canister's
//! `forms_authorize` method after an asynchronous boundary and writes only in
//! that callback. It never creates a second membership authority.
//!
//! Scope: canonical dictionary, valuation registry and human-gated lifecycle,
//! capacity/diversion/risk records, bounded reporting, and JSON exports with
//! idempotency, audit, and upgrade persistence. No credit, reward, token,
//! payment, external provider, or production claim.

use std::cell::RefCell;
use std::ops::Bound as RangeBound;

use candid::{CandidType, Principal};
use ic_cdk::{api, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    storable::Bound,
    DefaultMemoryImpl, StableBTreeMap, StableCell, Storable,
};
pub use kokonut_forms::{
    CapitalCapacityAssessment, CapitalCaptureRisk, CapitalDiversionObservation, CapitalForm,
    CapitalFormDefinition, CapitalRecordStatus, CapitalValuation,
};
use kokonut_identity::observation::sha256_hex;
use kokonut_identity::MembershipRole;
use kokonut_policy::{role_grants, Capability};
use kokonut_storage::{decode_current, encode, CURRENT_RECORD_VERSION, FIRST_SUPPORTED_VERSION};
pub use kokonut_true_cost::{UsdCents, ValuationMethod};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

const VALUATION_PREFIX: &str = "valuation:";
const DOMAIN_EXPORT_PREFIX: &str = "domain-export:";
const MAX_STORED_RECORD_BYTES: usize = 64 * 1024;
const AUDIT_PAGE_DEFAULT: u16 = 25;
const AUDIT_PAGE_MAX: u16 = 100;
const MAX_IDEMPOTENCY_KEY_BYTES: usize = 128;

mod memory_id {
    pub const VALUATIONS: u8 = 0;
    pub const IDEMPOTENCY_RECEIPTS: u8 = 1;
    pub const AUDIT_EVENTS: u8 = 2;
    pub const AUDIT_COUNTER: u8 = 3;
    pub const CORE_CANISTER: u8 = 4;
    pub const CAPACITY_ASSESSMENTS: u8 = 5;
    pub const DIVERSION_OBSERVATIONS: u8 = 6;
    pub const CAPTURE_RISKS: u8 = 7;
    pub const EXPORT_MANIFESTS: u8 = 8;
    pub const DOMAIN_EXPORT_MANIFESTS: u8 = 9;
    pub const ANALYTICS_CANISTER: u8 = 10;
}

type Memory = VirtualMemory<DefaultMemoryImpl>;
type ApiResult<T> = Result<T, FormsError>;

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum FormsError {
    AnonymousCaller,
    InvalidInput(String),
    NotFound,
    AlreadyExists,
    IdempotencyConflict,
    StorageError,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapitalValuationInput {
    pub organization_id: String,
    pub valuation_key: String,
    pub form: CapitalForm,
    pub location_id: String,
    pub period_start_ns: u64,
    pub period_end_ns: u64,
    pub quantity_scaled: i64,
    pub unit: String,
    pub total_value: UsdCents,
    pub valuation_method: ValuationMethod,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
    pub evidence_refs: Vec<String>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapitalValuationRecord {
    pub organization_id: String,
    pub valuation: CapitalValuation,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapitalCapacityAssessmentInput {
    pub organization_id: String,
    pub assessment: CapitalCapacityAssessment,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapitalCapacityRecord {
    pub organization_id: String,
    pub assessment: CapitalCapacityAssessment,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapitalDiversionObservationInput {
    pub organization_id: String,
    pub observation: CapitalDiversionObservation,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapitalDiversionRecord {
    pub organization_id: String,
    pub observation: CapitalDiversionObservation,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapitalCaptureRiskInput {
    pub organization_id: String,
    pub risk: CapitalCaptureRisk,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapitalCaptureRiskRecord {
    pub organization_id: String,
    pub risk: CapitalCaptureRisk,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct CapitalCapacityReceipt {
    input: CapitalCapacityAssessmentInput,
    result: CapitalCapacityRecord,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct CapitalDiversionReceipt {
    input: CapitalDiversionObservationInput,
    result: CapitalDiversionRecord,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct CapitalCaptureRiskReceipt {
    input: CapitalCaptureRiskInput,
    result: CapitalCaptureRiskRecord,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FormsExportInput {
    pub manifest_key: String,
    pub organization_id: String,
    pub location_id: String,
    pub after_valuation_key: Option<String>,
    pub limit: Option<u16>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FormsExportManifest {
    pub manifest_key: String,
    pub organization_id: String,
    pub location_id: String,
    pub record_count: u32,
    pub first_valuation_key: Option<String>,
    pub last_valuation_key: Option<String>,
    pub next_after_valuation_key: Option<String>,
    pub content_digest: String,
    pub created_by: Principal,
    pub created_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FormsExportPage {
    pub manifest: FormsExportManifest,
    pub payload: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct FormsExportReceipt {
    input: FormsExportInput,
    result: FormsExportPage,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FormsExportWindow {
    pub count: u32,
    pub first_key: Option<String>,
    pub last_key: Option<String>,
    pub next_after_key: Option<String>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FormsDomainExportInput {
    pub manifest_key: String,
    pub organization_id: String,
    pub location_id: String,
    pub after_valuation_key: Option<String>,
    pub after_assessment_key: Option<String>,
    pub after_observation_key: Option<String>,
    pub after_risk_key: Option<String>,
    pub limit: Option<u16>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FormsDomainExportManifest {
    pub manifest_key: String,
    pub organization_id: String,
    pub location_id: String,
    pub record_count: u32,
    pub valuations: FormsExportWindow,
    pub capacity_assessments: FormsExportWindow,
    pub diversion_observations: FormsExportWindow,
    pub capture_risks: FormsExportWindow,
    pub content_digest: String,
    pub created_by: Principal,
    pub created_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FormsDomainExportPage {
    pub manifest: FormsDomainExportManifest,
    pub payload: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct FormsDomainExportPayload {
    organization_id: String,
    location_id: String,
    valuations: Vec<CapitalValuationRecord>,
    capacity_assessments: Vec<CapitalCapacityRecord>,
    diversion_observations: Vec<CapitalDiversionRecord>,
    capture_risks: Vec<CapitalCaptureRiskRecord>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct FormsDomainExportReceipt {
    input: FormsDomainExportInput,
    result: FormsDomainExportPage,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ValuationStatusCounts {
    pub draft: u32,
    pub verified: u32,
    pub published: u32,
    pub rejected: u32,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FormValuationSummary {
    pub form: CapitalForm,
    pub key: String,
    pub name: String,
    pub sort_order: u8,
    pub total: u32,
    pub status: ValuationStatusCounts,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapitalValuationReportPage {
    pub organization_id: String,
    pub location_id: String,
    pub entries: Vec<CapitalValuationRecord>,
    pub forms: Vec<FormValuationSummary>,
    pub status: ValuationStatusCounts,
    pub next_after_valuation_key: Option<String>,
    pub scanned: u32,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapitalValuationTransitionInput {
    pub organization_id: String,
    pub location_id: String,
    pub valuation_key: String,
    pub reason: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ValuationTransitionReceipt {
    input: CapitalValuationTransitionInput,
    result: CapitalValuationRecord,
}

#[derive(Clone, Copy)]
enum ValuationTransition {
    Verify,
    Reject,
    Rework,
    Publish,
}

impl ValuationTransition {
    fn operation(self) -> &'static str {
        match self {
            Self::Verify => "forms_verify_valuation",
            Self::Reject => "forms_reject_valuation",
            Self::Rework => "forms_rework_valuation",
            Self::Publish => "forms_publish_valuation",
        }
    }

    fn audit_action(self) -> &'static str {
        match self {
            Self::Verify => "forms_valuation_verified",
            Self::Reject => "forms_valuation_rejected",
            Self::Rework => "forms_valuation_reworked",
            Self::Publish => "forms_valuation_published",
        }
    }
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FormsAuditEntry {
    pub sequence: u64,
    pub actor: Principal,
    pub action: String,
    pub subject_id: String,
    pub occurred_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FormsAuditPage {
    pub entries: Vec<FormsAuditEntry>,
    pub next_after_sequence: Option<u64>,
    pub scanned: u32,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StorageState {
    pub first_supported_version: u16,
    pub current_record_version: u16,
}

/// Mirror of the core error variant used only to decode the delegation result.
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
        max_size: MAX_STORED_RECORD_BYTES as u32,
        is_fixed_size: false,
    };
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ValuationReceipt {
    input: CapitalValuationInput,
    result: CapitalValuationRecord,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static VALUATIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::VALUATIONS))))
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
    static CORE_CANISTER: RefCell<StableCell<Principal, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::CORE_CANISTER)), Principal::anonymous()))
    );
    static CAPACITY_ASSESSMENTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::CAPACITY_ASSESSMENTS))))
    );
    static DIVERSION_OBSERVATIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::DIVERSION_OBSERVATIONS))))
    );
    static CAPTURE_RISKS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::CAPTURE_RISKS))))
    );
    static EXPORT_MANIFESTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::EXPORT_MANIFESTS))))
    );
    static DOMAIN_EXPORT_MANIFESTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::DOMAIN_EXPORT_MANIFESTS))))
    );
    static ANALYTICS_CANISTER: RefCell<StableCell<Principal, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::ANALYTICS_CANISTER)), Principal::anonymous()))
    );
}

fn encode_record<T: Serialize>(payload: &T) -> ApiResult<Vec<u8>> {
    encode(payload).map_err(|_| FormsError::StorageError)
}

fn decode<T: DeserializeOwned>(bytes: &[u8]) -> ApiResult<T> {
    decode_current(bytes).map_err(|_| FormsError::StorageError)
}

fn authenticated_caller() -> ApiResult<Principal> {
    let caller = api::msg_caller();
    if caller == Principal::anonymous() {
        return Err(FormsError::AnonymousCaller);
    }
    Ok(caller)
}

fn forms_controller() -> ApiResult<Principal> {
    let caller = authenticated_caller()?;
    if !api::is_controller(&caller) {
        return Err(FormsError::NotFound);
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
        return Err(FormsError::InvalidInput(
            "idempotency key must be 8–128 ASCII letters, digits, '-', '_' or '.'".to_owned(),
        ));
    }
    Ok(())
}

fn checked_id(value: &str, field: &str) -> ApiResult<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > 120 {
        return Err(FormsError::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
        )));
    }
    Ok(value.to_owned())
}

fn valuation_storage_key(organization_id: &str, location_id: &str, valuation_key: &str) -> String {
    format!("{VALUATION_PREFIX}{organization_id}:{location_id}:{valuation_key}")
}

fn export_storage_key(organization_id: &str, location_id: &str, manifest_key: &str) -> String {
    format!("export:{organization_id}:{location_id}:{manifest_key}")
}

fn domain_export_storage_key(
    organization_id: &str,
    location_id: &str,
    manifest_key: &str,
) -> String {
    format!("{DOMAIN_EXPORT_PREFIX}{organization_id}:{location_id}:{manifest_key}")
}

fn assessment_storage_key(organization_id: &str, location_id: &str, key: &str) -> String {
    format!("assessment:{organization_id}:{location_id}:{key}")
}

fn diversion_storage_key(organization_id: &str, location_id: &str, key: &str) -> String {
    format!("diversion:{organization_id}:{location_id}:{key}")
}

fn capture_risk_storage_key(organization_id: &str, location_id: &str, key: &str) -> String {
    format!("capture-risk:{organization_id}:{location_id}:{key}")
}

fn insert_once<T: Serialize>(
    map: &mut StableBTreeMap<String, StableBytes, Memory>,
    key: String,
    value: &T,
) -> ApiResult<()> {
    if map.contains_key(&key) {
        return Err(FormsError::AlreadyExists);
    }
    let bytes = encode_record(value)?;
    map.insert(key, StableBytes(bytes));
    Ok(())
}

fn list_record_page<T: DeserializeOwned>(
    map: &StableBTreeMap<String, StableBytes, Memory>,
    prefix: &str,
    after_key: Option<String>,
    limit: usize,
) -> ApiResult<(Vec<T>, bool)> {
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
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<T>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    Ok((entries, has_more))
}

fn list_records<T: DeserializeOwned>(
    map: &StableBTreeMap<String, StableBytes, Memory>,
    prefix: &str,
    after_key: Option<String>,
    limit: usize,
) -> ApiResult<Vec<T>> {
    list_record_page(map, prefix, after_key, limit).map(|(entries, _)| entries)
}

fn export_window<T>(
    entries: &[T],
    has_more: bool,
    key: impl Fn(&T) -> String,
) -> FormsExportWindow {
    let first_key = entries.first().map(&key);
    let last_key = entries.last().map(&key);
    let next_after_key = if has_more { last_key.clone() } else { None };
    FormsExportWindow {
        count: entries.len() as u32,
        first_key,
        last_key,
        next_after_key,
    }
}

fn ensure_storable_size(bytes: &[u8], label: &str) -> ApiResult<()> {
    if bytes.len() > MAX_STORED_RECORD_BYTES {
        return Err(FormsError::InvalidInput(format!(
            "{label} exceeds the {MAX_STORED_RECORD_BYTES}-byte stable record limit; reduce the page limit"
        )));
    }
    Ok(())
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
    let next = sequence.checked_add(1).ok_or(FormsError::StorageError)?;
    let event = FormsAuditEntry {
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
        return Err(FormsError::NotFound);
    }
    let response = ic_cdk::call::Call::unbounded_wait(core, "forms_authorize")
        .with_args(&(
            organization_id.to_owned(),
            location_id.to_owned(),
            principal,
        ))
        .await
        .map_err(|_| FormsError::NotFound)?;
    let result: Result<MembershipRole, CoreError> =
        response.candid().map_err(|_| FormsError::NotFound)?;
    let role = result.map_err(|_| FormsError::NotFound)?;
    if role_grants(role, capability) {
        Ok(())
    } else {
        Err(FormsError::NotFound)
    }
}

#[update]
fn forms_configure_core_canister(core: Principal) -> ApiResult<Principal> {
    let caller = forms_controller()?;
    if core == Principal::anonymous() {
        return Err(FormsError::InvalidInput(
            "core canister must not be anonymous".to_owned(),
        ));
    }
    CORE_CANISTER.with(|cell| cell.borrow_mut().set(core));
    record_audit(
        caller,
        "forms_core_canister_configured",
        &format!("core:{core}"),
        api::time(),
    )?;
    Ok(core)
}

#[query]
fn forms_core_canister() -> ApiResult<Principal> {
    let _ = forms_controller()?;
    Ok(CORE_CANISTER.with(|cell| *cell.borrow().get()))
}

#[update]
fn forms_configure_analytics_canister(analytics: Principal) -> ApiResult<Principal> {
    let caller = forms_controller()?;
    if analytics == Principal::anonymous() {
        return Err(FormsError::InvalidInput(
            "analytics canister must not be anonymous".to_owned(),
        ));
    }
    ANALYTICS_CANISTER.with(|cell| cell.borrow_mut().set(analytics));
    record_audit(
        caller,
        "forms_analytics_canister_configured",
        &format!("analytics:{analytics}"),
        api::time(),
    )?;
    Ok(analytics)
}

#[query]
fn forms_analytics_canister() -> ApiResult<Principal> {
    let _ = forms_controller()?;
    Ok(ANALYTICS_CANISTER.with(|cell| *cell.borrow().get()))
}

fn forms_summary_json_line(value: serde_json::Value) -> ApiResult<String> {
    serde_json::to_string(&value)
        .map_err(|_| FormsError::InvalidInput("summary row encoding failed".to_owned()))
}

/// Analytics reporting source: one bounded metadata-only snapshot of the four
/// Forms record families at one location (first 512 raw records per family),
/// returning JSON metadata rows for the configured Analytics integration
/// canister on behalf of the authenticated report requester. Valuations include
/// only Verified/Published statuses; no formulas, aggregation, descriptions,
/// evidence or actor fields are exposed.
#[update]
async fn forms_analytics_capital_summary(
    organization_id: String,
    location_id: String,
    principal: Principal,
) -> ApiResult<Vec<String>> {
    let caller = api::msg_caller();
    let analytics = ANALYTICS_CANISTER.with(|cell| *cell.borrow().get());
    if analytics == Principal::anonymous() || caller != analytics {
        return Err(FormsError::NotFound);
    }
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    authorize(
        &organization_id,
        &location_id,
        principal,
        Capability::ReadRegistry,
    )
    .await?;
    let mut rows = Vec::new();
    let valuation_prefix = format!("{VALUATION_PREFIX}{organization_id}:{location_id}:");
    VALUATIONS.with(|valuations| -> ApiResult<()> {
        let valuations = valuations.borrow();
        for entry in valuations
            .range((
                RangeBound::Included(valuation_prefix.clone()),
                RangeBound::Unbounded,
            ))
            .take_while(|entry| entry.key().starts_with(&valuation_prefix))
            .take(512)
        {
            let record = decode::<CapitalValuationRecord>(&entry.value().0)?;
            let expected_key = valuation_storage_key(
                &record.organization_id,
                &record.valuation.location_id,
                &record.valuation.valuation_key,
            );
            if expected_key != *entry.key() {
                return Err(FormsError::InvalidInput(
                    "stored valuation record key does not match its stored scope".to_owned(),
                ));
            }
            if record.organization_id != organization_id
                || record.valuation.location_id != location_id
            {
                continue;
            }
            let status = match record.valuation.status {
                CapitalRecordStatus::Verified => "verified",
                CapitalRecordStatus::Published => "published",
                _ => continue,
            };
            rows.push(forms_summary_json_line(serde_json::json!({
                "kind": "valuation",
                "valuation_key": record.valuation.valuation_key,
                "form": record.valuation.form.key(),
                "period_start_ns": record.valuation.period_start_ns,
                "period_end_ns": record.valuation.period_end_ns,
                "quantity_scaled": record.valuation.quantity_scaled,
                "unit": record.valuation.unit,
                "total_value_cents": record.valuation.total_value.0,
                "valuation_method": record.valuation.valuation_method.as_str(),
                "status": status,
            }))?);
        }
        Ok(())
    })?;
    let assessment_prefix = format!("assessment:{organization_id}:{location_id}:");
    CAPACITY_ASSESSMENTS.with(|assessments| -> ApiResult<()> {
        let assessments = assessments.borrow();
        for entry in assessments
            .range((
                RangeBound::Included(assessment_prefix.clone()),
                RangeBound::Unbounded,
            ))
            .take_while(|entry| entry.key().starts_with(&assessment_prefix))
            .take(512)
        {
            let record = decode::<CapitalCapacityRecord>(&entry.value().0)?;
            let expected_key = assessment_storage_key(
                &record.organization_id,
                &record.assessment.location_id,
                &record.assessment.assessment_key,
            );
            if expected_key != *entry.key() {
                return Err(FormsError::InvalidInput(
                    "stored capacity assessment record key does not match its stored scope"
                        .to_owned(),
                ));
            }
            if record.organization_id != organization_id
                || record.assessment.location_id != location_id
            {
                continue;
            }
            rows.push(forms_summary_json_line(serde_json::json!({
                "kind": "capacity_assessment",
                "assessment_key": record.assessment.assessment_key,
                "form": record.assessment.form.key(),
                "period_start_ns": record.assessment.period_start_ns,
                "period_end_ns": record.assessment.period_end_ns,
                "stock_scaled": record.assessment.stock_scaled,
                "output_capacity_scaled": record.assessment.output_capacity_scaled,
                "mobilization_pct_scaled": record.assessment.mobilization_pct_scaled,
            }))?);
        }
        Ok(())
    })?;
    let diversion_prefix = format!("diversion:{organization_id}:{location_id}:");
    DIVERSION_OBSERVATIONS.with(|observations| -> ApiResult<()> {
        let observations = observations.borrow();
        for entry in observations
            .range((
                RangeBound::Included(diversion_prefix.clone()),
                RangeBound::Unbounded,
            ))
            .take_while(|entry| entry.key().starts_with(&diversion_prefix))
            .take(512)
        {
            let record = decode::<CapitalDiversionRecord>(&entry.value().0)?;
            let expected_key = diversion_storage_key(
                &record.organization_id,
                &record.observation.location_id,
                &record.observation.observation_key,
            );
            if expected_key != *entry.key() {
                return Err(FormsError::InvalidInput(
                    "stored diversion observation record key does not match its stored scope"
                        .to_owned(),
                ));
            }
            if record.organization_id != organization_id
                || record.observation.location_id != location_id
            {
                continue;
            }
            rows.push(forms_summary_json_line(serde_json::json!({
                "kind": "diversion_observation",
                "observation_key": record.observation.observation_key,
                "form": record.observation.form.key(),
                "period_start_ns": record.observation.period_start_ns,
                "period_end_ns": record.observation.period_end_ns,
                "consumption_cents": record.observation.consumption.0,
                "reinvestment_cents": record.observation.reinvestment.0,
                "diversion_index_scaled": record.observation.diversion_index_scaled,
            }))?);
        }
        Ok(())
    })?;
    let risk_prefix = format!("capture-risk:{organization_id}:{location_id}:");
    CAPTURE_RISKS.with(|risks| -> ApiResult<()> {
        let risks = risks.borrow();
        for entry in risks
            .range((
                RangeBound::Included(risk_prefix.clone()),
                RangeBound::Unbounded,
            ))
            .take_while(|entry| entry.key().starts_with(&risk_prefix))
            .take(512)
        {
            let record = decode::<CapitalCaptureRiskRecord>(&entry.value().0)?;
            let expected_key = capture_risk_storage_key(
                &record.organization_id,
                &record.risk.location_id,
                &record.risk.risk_key,
            );
            if expected_key != *entry.key() {
                return Err(FormsError::InvalidInput(
                    "stored capture risk record key does not match its stored scope".to_owned(),
                ));
            }
            if record.organization_id != organization_id || record.risk.location_id != location_id {
                continue;
            }
            rows.push(forms_summary_json_line(serde_json::json!({
                "kind": "capture_risk",
                "risk_key": record.risk.risk_key,
                "form": record.risk.form.key(),
                "level": record.risk.level,
            }))?);
        }
        Ok(())
    })?;
    Ok(rows)
}

#[query]
fn forms_list_capital_forms() -> Vec<CapitalFormDefinition> {
    CapitalForm::ALL
        .into_iter()
        .map(CapitalFormDefinition::from)
        .collect()
}

#[update]
async fn forms_create_valuation(
    input: CapitalValuationInput,
    idempotency_key: String,
) -> ApiResult<CapitalValuationRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = CapitalValuationInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        valuation_key: checked_id(&input.valuation_key, "valuation_key")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        ..input
    };
    // Authorization is point-in-time and must precede replay. A removed
    // member must not read a prior receipt back through an idempotent call.
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageRegistry,
    )
    .await?;
    let receipt_key = receipt_key("forms_create_valuation", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ValuationReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(FormsError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let valuation = CapitalValuation::new(
        input.valuation_key.clone(),
        input.form,
        input.location_id.clone(),
        input.period_start_ns,
        input.period_end_ns,
        input.quantity_scaled,
        input.unit.clone(),
        input.total_value,
        input.valuation_method,
        input.source_record.clone(),
        input.source_version,
        input.evidence_refs.clone(),
        caller.to_text(),
        api::time(),
    )
    .map_err(|error| FormsError::InvalidInput(error.message()))?;
    let key = valuation_storage_key(
        &input.organization_id,
        &input.location_id,
        &input.valuation_key,
    );
    if VALUATIONS.with(|valuations| valuations.borrow().contains_key(&key)) {
        return Err(FormsError::AlreadyExists);
    }
    let result = CapitalValuationRecord {
        organization_id: input.organization_id.clone(),
        valuation,
    };
    let receipt = ValuationReceipt {
        input,
        result: result.clone(),
    };
    let bytes = encode_record(&result)?;
    let receipt_bytes = encode_record(&receipt)?;
    VALUATIONS.with(|valuations| {
        valuations.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "forms_valuation_created",
        &format!(
            "valuation:{}:{}",
            result.organization_id, result.valuation.valuation_key
        ),
        api::time(),
    )?;
    Ok(result)
}

#[update]
async fn forms_get_valuation(
    organization_id: String,
    location_id: String,
    valuation_key: String,
) -> ApiResult<CapitalValuationRecord> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let valuation_key = checked_id(&valuation_key, "valuation_key")?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let key = valuation_storage_key(&organization_id, &location_id, &valuation_key);
    let bytes = VALUATIONS
        .with(|valuations| valuations.borrow().get(&key))
        .ok_or(FormsError::NotFound)?;
    decode(&bytes.0)
}

#[update]
async fn forms_list_valuations(
    organization_id: String,
    location_id: String,
    after_valuation_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<CapitalValuationRecord>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_valuation_key = after_valuation_key
        .map(|key| checked_id(&key, "after_valuation_key"))
        .transpose()?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let prefix = format!("{VALUATION_PREFIX}{organization_id}:{location_id}:");
    let start = match after_valuation_key.as_deref() {
        Some(key) => {
            RangeBound::Excluded(valuation_storage_key(&organization_id, &location_id, key))
        }
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = VALUATIONS.with(|valuations| {
        let valuations = valuations.borrow();
        valuations
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<CapitalValuationRecord>(&bytes.0))
        .collect()
}

async fn transition_valuation(
    caller: Principal,
    input: CapitalValuationTransitionInput,
    idempotency_key: String,
    transition: ValuationTransition,
) -> ApiResult<CapitalValuationRecord> {
    validate_idempotency_key(&idempotency_key)?;
    let input = CapitalValuationTransitionInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        valuation_key: checked_id(&input.valuation_key, "valuation_key")?,
        reason: input.reason,
    };
    // Re-check the reviewer's current role before returning an old decision.
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ReviewEvidence,
    )
    .await?;
    let receipt_key = receipt_key(transition.operation(), caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ValuationTransitionReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(FormsError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = valuation_storage_key(
        &input.organization_id,
        &input.location_id,
        &input.valuation_key,
    );
    let bytes = VALUATIONS
        .with(|valuations| valuations.borrow().get(&key))
        .ok_or(FormsError::NotFound)?;
    let mut record: CapitalValuationRecord = decode(&bytes.0)?;
    let now = api::time();
    let reviewer = caller.to_text();
    let result = match transition {
        ValuationTransition::Verify => record.valuation.verify(&reviewer, &input.reason, now),
        ValuationTransition::Reject => record.valuation.reject(&reviewer, &input.reason, now),
        ValuationTransition::Rework => record.valuation.rework(&reviewer, &input.reason, now),
        ValuationTransition::Publish => record.valuation.publish(&reviewer, now),
    };
    result.map_err(|error| FormsError::InvalidInput(error.message()))?;
    let receipt = ValuationTransitionReceipt {
        input,
        result: record.clone(),
    };
    let bytes = encode_record(&record)?;
    let receipt_bytes = encode_record(&receipt)?;
    VALUATIONS.with(|valuations| {
        valuations.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        transition.audit_action(),
        &format!(
            "valuation:{}:{}",
            record.organization_id, record.valuation.valuation_key
        ),
        now,
    )?;
    Ok(record)
}

#[update]
async fn forms_verify_valuation(
    input: CapitalValuationTransitionInput,
    idempotency_key: String,
) -> ApiResult<CapitalValuationRecord> {
    let caller = authenticated_caller()?;
    transition_valuation(caller, input, idempotency_key, ValuationTransition::Verify).await
}

#[update]
async fn forms_reject_valuation(
    input: CapitalValuationTransitionInput,
    idempotency_key: String,
) -> ApiResult<CapitalValuationRecord> {
    let caller = authenticated_caller()?;
    transition_valuation(caller, input, idempotency_key, ValuationTransition::Reject).await
}

#[update]
async fn forms_rework_valuation(
    input: CapitalValuationTransitionInput,
    idempotency_key: String,
) -> ApiResult<CapitalValuationRecord> {
    let caller = authenticated_caller()?;
    transition_valuation(caller, input, idempotency_key, ValuationTransition::Rework).await
}

#[update]
async fn forms_publish_valuation(
    input: CapitalValuationTransitionInput,
    idempotency_key: String,
) -> ApiResult<CapitalValuationRecord> {
    let caller = authenticated_caller()?;
    transition_valuation(caller, input, idempotency_key, ValuationTransition::Publish).await
}

#[update]
async fn forms_create_capacity_assessment(
    input: CapitalCapacityAssessmentInput,
    idempotency_key: String,
) -> ApiResult<CapitalCapacityRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let organization_id = checked_id(&input.organization_id, "organization_id")?;
    let assessment = input
        .assessment
        .checked()
        .map_err(|error| FormsError::InvalidInput(error.message()))?;
    let input = CapitalCapacityAssessmentInput {
        organization_id: organization_id.clone(),
        assessment,
    };
    authorize(
        &organization_id,
        &input.assessment.location_id,
        caller,
        Capability::ManageRegistry,
    )
    .await?;
    let receipt_key = receipt_key("forms_create_capacity_assessment", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: CapitalCapacityReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(FormsError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let record = CapitalCapacityRecord {
        organization_id: organization_id.clone(),
        assessment: input.assessment.clone(),
    };
    let key = assessment_storage_key(
        &organization_id,
        &input.assessment.location_id,
        &input.assessment.assessment_key,
    );
    CAPACITY_ASSESSMENTS.with(|map| {
        let mut map = map.borrow_mut();
        insert_once(&mut map, key, &record)
    })?;
    let receipt = CapitalCapacityReceipt {
        input,
        result: record.clone(),
    };
    let receipt_bytes = encode_record(&receipt)?;
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "forms_capacity_assessment_created",
        &format!(
            "assessment:{}:{}",
            record.organization_id, record.assessment.assessment_key
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn forms_list_capacity_assessments(
    organization_id: String,
    location_id: String,
    after_assessment_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<CapitalCapacityRecord>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_assessment_key = after_assessment_key
        .map(|key| checked_id(&key, "after_assessment_key"))
        .transpose()?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let prefix = format!("assessment:{organization_id}:{location_id}:");
    let after_key = after_assessment_key
        .map(|key| assessment_storage_key(&organization_id, &location_id, &key));
    CAPACITY_ASSESSMENTS.with(|map| {
        let map = map.borrow();
        list_records(&map, &prefix, after_key, limit)
    })
}

#[update]
async fn forms_create_diversion_observation(
    input: CapitalDiversionObservationInput,
    idempotency_key: String,
) -> ApiResult<CapitalDiversionRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let organization_id = checked_id(&input.organization_id, "organization_id")?;
    let observation = input
        .observation
        .checked()
        .map_err(|error| FormsError::InvalidInput(error.message()))?;
    let input = CapitalDiversionObservationInput {
        organization_id: organization_id.clone(),
        observation,
    };
    authorize(
        &organization_id,
        &input.observation.location_id,
        caller,
        Capability::ManageRegistry,
    )
    .await?;
    let receipt_key = receipt_key(
        "forms_create_diversion_observation",
        caller,
        &idempotency_key,
    );
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: CapitalDiversionReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(FormsError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let record = CapitalDiversionRecord {
        organization_id: organization_id.clone(),
        observation: input.observation.clone(),
    };
    let key = diversion_storage_key(
        &organization_id,
        &input.observation.location_id,
        &input.observation.observation_key,
    );
    DIVERSION_OBSERVATIONS.with(|map| {
        let mut map = map.borrow_mut();
        insert_once(&mut map, key, &record)
    })?;
    let receipt = CapitalDiversionReceipt {
        input,
        result: record.clone(),
    };
    let receipt_bytes = encode_record(&receipt)?;
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "forms_diversion_observation_created",
        &format!(
            "diversion:{}:{}",
            record.organization_id, record.observation.observation_key
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn forms_list_diversion_observations(
    organization_id: String,
    location_id: String,
    after_observation_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<CapitalDiversionRecord>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_observation_key = after_observation_key
        .map(|key| checked_id(&key, "after_observation_key"))
        .transpose()?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let prefix = format!("diversion:{organization_id}:{location_id}:");
    let after_key = after_observation_key
        .map(|key| diversion_storage_key(&organization_id, &location_id, &key));
    DIVERSION_OBSERVATIONS.with(|map| {
        let map = map.borrow();
        list_records(&map, &prefix, after_key, limit)
    })
}

#[update]
async fn forms_create_capture_risk(
    input: CapitalCaptureRiskInput,
    idempotency_key: String,
) -> ApiResult<CapitalCaptureRiskRecord> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let organization_id = checked_id(&input.organization_id, "organization_id")?;
    let risk = input
        .risk
        .checked()
        .map_err(|error| FormsError::InvalidInput(error.message()))?;
    let input = CapitalCaptureRiskInput {
        organization_id: organization_id.clone(),
        risk,
    };
    authorize(
        &organization_id,
        &input.risk.location_id,
        caller,
        Capability::ManageRegistry,
    )
    .await?;
    let receipt_key = receipt_key("forms_create_capture_risk", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: CapitalCaptureRiskReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(FormsError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let record = CapitalCaptureRiskRecord {
        organization_id: organization_id.clone(),
        risk: input.risk.clone(),
    };
    let key = capture_risk_storage_key(
        &organization_id,
        &input.risk.location_id,
        &input.risk.risk_key,
    );
    CAPTURE_RISKS.with(|map| {
        let mut map = map.borrow_mut();
        insert_once(&mut map, key, &record)
    })?;
    let receipt = CapitalCaptureRiskReceipt {
        input,
        result: record.clone(),
    };
    let receipt_bytes = encode_record(&receipt)?;
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "forms_capture_risk_created",
        &format!(
            "capture-risk:{}:{}",
            record.organization_id, record.risk.risk_key
        ),
        api::time(),
    )?;
    Ok(record)
}

#[update]
async fn forms_list_capture_risks(
    organization_id: String,
    location_id: String,
    after_risk_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<CapitalCaptureRiskRecord>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_risk_key = after_risk_key
        .map(|key| checked_id(&key, "after_risk_key"))
        .transpose()?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let prefix = format!("capture-risk:{organization_id}:{location_id}:");
    let after_key =
        after_risk_key.map(|key| capture_risk_storage_key(&organization_id, &location_id, &key));
    CAPTURE_RISKS.with(|map| {
        let map = map.borrow();
        list_records(&map, &prefix, after_key, limit)
    })
}

fn count_statuses(
    entries: &[CapitalValuationRecord],
    form: Option<CapitalForm>,
) -> ValuationStatusCounts {
    let mut counts = ValuationStatusCounts {
        draft: 0,
        verified: 0,
        published: 0,
        rejected: 0,
    };
    for record in entries {
        if form.is_some_and(|form| record.valuation.form != form) {
            continue;
        }
        match record.valuation.status {
            CapitalRecordStatus::Draft => counts.draft += 1,
            CapitalRecordStatus::Verified => counts.verified += 1,
            CapitalRecordStatus::Published => counts.published += 1,
            CapitalRecordStatus::Rejected => counts.rejected += 1,
        }
    }
    counts
}

#[update]
async fn forms_valuation_report(
    organization_id: String,
    location_id: String,
    after_valuation_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<CapitalValuationReportPage> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_valuation_key = after_valuation_key
        .map(|key| checked_id(&key, "after_valuation_key"))
        .transpose()?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let prefix = format!("{VALUATION_PREFIX}{organization_id}:{location_id}:");
    let start = match after_valuation_key.as_deref() {
        Some(key) => {
            RangeBound::Excluded(valuation_storage_key(&organization_id, &location_id, key))
        }
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = VALUATIONS.with(|valuations| {
        let valuations = valuations.borrow();
        valuations
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<CapitalValuationRecord>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_valuation_key = if has_more {
        entries
            .last()
            .map(|record| record.valuation.valuation_key.clone())
    } else {
        None
    };
    let status = count_statuses(&entries, None);
    let forms = CapitalForm::ALL
        .into_iter()
        .map(|form| {
            let status = count_statuses(&entries, Some(form));
            let total = status.draft + status.verified + status.published + status.rejected;
            let definition = CapitalFormDefinition::from(form);
            FormValuationSummary {
                form,
                key: definition.key,
                name: definition.name,
                sort_order: definition.sort_order,
                total,
                status,
            }
        })
        .collect();
    Ok(CapitalValuationReportPage {
        organization_id,
        location_id,
        entries,
        forms,
        status,
        next_after_valuation_key,
        scanned,
    })
}

#[update]
async fn forms_create_export_manifest(
    input: FormsExportInput,
    idempotency_key: String,
) -> ApiResult<FormsExportPage> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let limit = resolve_page_limit(input.limit)?;
    let input = FormsExportInput {
        manifest_key: checked_id(&input.manifest_key, "manifest_key")?,
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        after_valuation_key: input
            .after_valuation_key
            .map(|key| checked_id(&key, "after_valuation_key"))
            .transpose()?,
        limit: Some(limit as u16),
    };
    // Export payloads are private. Reauthorize before replay so revocation
    // cannot be bypassed with an old idempotency key.
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let receipt_key = receipt_key("forms_create_export_manifest", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: FormsExportReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(FormsError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let prefix = format!(
        "{VALUATION_PREFIX}{}:{}:",
        input.organization_id, input.location_id
    );
    let start = match input.after_valuation_key.as_deref() {
        Some(key) => RangeBound::Excluded(valuation_storage_key(
            &input.organization_id,
            &input.location_id,
            key,
        )),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = VALUATIONS.with(|valuations| {
        let valuations = valuations.borrow();
        valuations
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<CapitalValuationRecord>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let first_valuation_key = entries
        .first()
        .map(|record| record.valuation.valuation_key.clone());
    let last_valuation_key = entries
        .last()
        .map(|record| record.valuation.valuation_key.clone());
    let next_after_valuation_key = if has_more {
        last_valuation_key.clone()
    } else {
        None
    };
    let payload = serde_json::to_string(&entries)
        .map_err(|_| FormsError::InvalidInput("export payload encoding failed".to_owned()))?;
    let manifest = FormsExportManifest {
        manifest_key: input.manifest_key.clone(),
        organization_id: input.organization_id.clone(),
        location_id: input.location_id.clone(),
        record_count: entries.len() as u32,
        first_valuation_key,
        last_valuation_key,
        next_after_valuation_key,
        content_digest: sha256_hex(payload.as_bytes()),
        created_by: caller,
        created_at_ns: api::time(),
    };
    let result = FormsExportPage { manifest, payload };
    let key = export_storage_key(
        &input.organization_id,
        &input.location_id,
        &input.manifest_key,
    );
    if EXPORT_MANIFESTS.with(|manifests| manifests.borrow().contains_key(&key)) {
        return Err(FormsError::AlreadyExists);
    }
    let receipt = FormsExportReceipt {
        input,
        result: result.clone(),
    };
    let bytes = encode_record(&result)?;
    let receipt_bytes = encode_record(&receipt)?;
    ensure_storable_size(&bytes, "export page")?;
    ensure_storable_size(&receipt_bytes, "export receipt")?;
    EXPORT_MANIFESTS.with(|manifests| {
        manifests.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "forms_export_manifest_created",
        &format!(
            "export:{}:{}",
            result.manifest.organization_id, result.manifest.manifest_key
        ),
        api::time(),
    )?;
    Ok(result)
}

#[update]
async fn forms_create_domain_export_manifest(
    input: FormsDomainExportInput,
    idempotency_key: String,
) -> ApiResult<FormsDomainExportPage> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let limit = resolve_page_limit(input.limit)?;
    let input = FormsDomainExportInput {
        manifest_key: checked_id(&input.manifest_key, "manifest_key")?,
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        after_valuation_key: input
            .after_valuation_key
            .map(|key| checked_id(&key, "after_valuation_key"))
            .transpose()?,
        after_assessment_key: input
            .after_assessment_key
            .map(|key| checked_id(&key, "after_assessment_key"))
            .transpose()?,
        after_observation_key: input
            .after_observation_key
            .map(|key| checked_id(&key, "after_observation_key"))
            .transpose()?,
        after_risk_key: input
            .after_risk_key
            .map(|key| checked_id(&key, "after_risk_key"))
            .transpose()?,
        limit: Some(limit as u16),
    };
    // The payload is private. Authorize before replay so a revoked member
    // cannot recover it with an old idempotency key.
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let receipt_key = receipt_key(
        "forms_create_domain_export_manifest",
        caller,
        &idempotency_key,
    );
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: FormsDomainExportReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(FormsError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let valuation_prefix = format!(
        "{VALUATION_PREFIX}{}:{}:",
        input.organization_id, input.location_id
    );
    let assessment_prefix = format!(
        "assessment:{}:{}:",
        input.organization_id, input.location_id
    );
    let diversion_prefix = format!("diversion:{}:{}:", input.organization_id, input.location_id);
    let risk_prefix = format!(
        "capture-risk:{}:{}:",
        input.organization_id, input.location_id
    );
    let (valuations, valuations_more): (Vec<CapitalValuationRecord>, bool) =
        VALUATIONS.with(|map| {
            let map = map.borrow();
            list_record_page(
                &map,
                &valuation_prefix,
                input.after_valuation_key.as_deref().map(|key| {
                    valuation_storage_key(&input.organization_id, &input.location_id, key)
                }),
                limit,
            )
        })?;
    let (assessments, assessments_more): (Vec<CapitalCapacityRecord>, bool) = CAPACITY_ASSESSMENTS
        .with(|map| {
            let map = map.borrow();
            list_record_page(
                &map,
                &assessment_prefix,
                input.after_assessment_key.as_deref().map(|key| {
                    assessment_storage_key(&input.organization_id, &input.location_id, key)
                }),
                limit,
            )
        })?;
    let (diversions, diversions_more): (Vec<CapitalDiversionRecord>, bool) = DIVERSION_OBSERVATIONS
        .with(|map| {
            let map = map.borrow();
            list_record_page(
                &map,
                &diversion_prefix,
                input.after_observation_key.as_deref().map(|key| {
                    diversion_storage_key(&input.organization_id, &input.location_id, key)
                }),
                limit,
            )
        })?;
    let (risks, risks_more): (Vec<CapitalCaptureRiskRecord>, bool) = CAPTURE_RISKS.with(|map| {
        let map = map.borrow();
        list_record_page(
            &map,
            &risk_prefix,
            input.after_risk_key.as_deref().map(|key| {
                capture_risk_storage_key(&input.organization_id, &input.location_id, key)
            }),
            limit,
        )
    })?;

    let valuation_window = export_window(&valuations, valuations_more, |record| {
        record.valuation.valuation_key.clone()
    });
    let assessment_window = export_window(&assessments, assessments_more, |record| {
        record.assessment.assessment_key.clone()
    });
    let diversion_window = export_window(&diversions, diversions_more, |record| {
        record.observation.observation_key.clone()
    });
    let risk_window = export_window(&risks, risks_more, |record| record.risk.risk_key.clone());
    let record_count = valuation_window.count
        + assessment_window.count
        + diversion_window.count
        + risk_window.count;
    let payload = serde_json::to_string(&FormsDomainExportPayload {
        organization_id: input.organization_id.clone(),
        location_id: input.location_id.clone(),
        valuations,
        capacity_assessments: assessments,
        diversion_observations: diversions,
        capture_risks: risks,
    })
    .map_err(|_| FormsError::InvalidInput("export payload encoding failed".to_owned()))?;
    let manifest = FormsDomainExportManifest {
        manifest_key: input.manifest_key.clone(),
        organization_id: input.organization_id.clone(),
        location_id: input.location_id.clone(),
        record_count,
        valuations: valuation_window,
        capacity_assessments: assessment_window,
        diversion_observations: diversion_window,
        capture_risks: risk_window,
        content_digest: sha256_hex(payload.as_bytes()),
        created_by: caller,
        created_at_ns: api::time(),
    };
    let result = FormsDomainExportPage { manifest, payload };
    let key = domain_export_storage_key(
        &input.organization_id,
        &input.location_id,
        &input.manifest_key,
    );
    if DOMAIN_EXPORT_MANIFESTS.with(|manifests| manifests.borrow().contains_key(&key)) {
        return Err(FormsError::AlreadyExists);
    }
    let receipt = FormsDomainExportReceipt {
        input,
        result: result.clone(),
    };
    let bytes = encode_record(&result)?;
    let receipt_bytes = encode_record(&receipt)?;
    ensure_storable_size(&bytes, "domain export page")?;
    ensure_storable_size(&receipt_bytes, "domain export receipt")?;
    DOMAIN_EXPORT_MANIFESTS.with(|manifests| {
        manifests.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "forms_domain_export_manifest_created",
        &format!(
            "domain-export:{}:{}:{}",
            result.manifest.organization_id,
            result.manifest.location_id,
            result.manifest.manifest_key
        ),
        api::time(),
    )?;
    Ok(result)
}

#[update]
async fn forms_list_domain_export_manifests(
    organization_id: String,
    location_id: String,
    after_manifest_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<FormsDomainExportManifest>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_manifest_key = after_manifest_key
        .map(|key| checked_id(&key, "after_manifest_key"))
        .transpose()?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let prefix = format!("{DOMAIN_EXPORT_PREFIX}{organization_id}:{location_id}:");
    let after_key = after_manifest_key
        .map(|key| domain_export_storage_key(&organization_id, &location_id, &key));
    let pages = DOMAIN_EXPORT_MANIFESTS.with(|map| {
        let map = map.borrow();
        list_records::<FormsDomainExportPage>(&map, &prefix, after_key, limit)
    })?;
    Ok(pages.into_iter().map(|page| page.manifest).collect())
}

#[update]
async fn forms_list_export_manifests(
    organization_id: String,
    location_id: String,
    after_manifest_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<FormsExportManifest>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_manifest_key = after_manifest_key
        .map(|key| checked_id(&key, "after_manifest_key"))
        .transpose()?;
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadRegistry,
    )
    .await?;
    let prefix = format!("export:{organization_id}:{location_id}:");
    let after_key =
        after_manifest_key.map(|key| export_storage_key(&organization_id, &location_id, &key));
    let pages = EXPORT_MANIFESTS.with(|map| {
        let map = map.borrow();
        list_records::<FormsExportPage>(&map, &prefix, after_key, limit)
    })?;
    Ok(pages.into_iter().map(|page| page.manifest).collect())
}

#[query]
fn forms_list_audit(after_sequence: Option<u64>, limit: Option<u16>) -> ApiResult<FormsAuditPage> {
    let _ = forms_controller()?;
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
        .map(|bytes| decode::<FormsAuditEntry>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_sequence = if has_more {
        entries.last().map(|entry| entry.sequence)
    } else {
        None
    };
    Ok(FormsAuditPage {
        entries,
        next_after_sequence,
        scanned,
    })
}

#[query]
fn forms_storage_state() -> StorageState {
    StorageState {
        first_supported_version: FIRST_SUPPORTED_VERSION,
        current_record_version: CURRENT_RECORD_VERSION,
    }
}

fn resolve_page_limit(limit: Option<u16>) -> ApiResult<usize> {
    match limit {
        None => Ok(usize::from(AUDIT_PAGE_DEFAULT)),
        Some(0) => Err(FormsError::InvalidInput(
            "limit must be between 1 and 100".to_owned(),
        )),
        Some(requested) if requested > AUDIT_PAGE_MAX => Err(FormsError::InvalidInput(format!(
            "limit must be between 1 and {AUDIT_PAGE_MAX}"
        ))),
        Some(requested) => Ok(usize::from(requested)),
    }
}

#[allow(dead_code)]
fn _status_is_draft(status: CapitalRecordStatus) -> bool {
    status == CapitalRecordStatus::Draft
}
