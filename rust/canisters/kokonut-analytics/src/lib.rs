//! `kokonut_analytics` canister: governed projections, snapshots, exports,
//! and reconciliation. Core remains the identity/membership authority.
//!
//! Public output is limited to `analytics_public_projection`, which returns a
//! projection only after the kernel's published + public + consent + non-empty
//! summary checks pass. No arbitrary SQL, private source inference, provider,
//! chain write, or production claim.

use std::cell::RefCell;
use std::ops::Bound as RangeBound;

use candid::{CandidType, Principal};
use ic_cdk::{api, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    storable::Bound,
    DefaultMemoryImpl, StableBTreeMap, StableCell, Storable,
};
use kokonut_analytics::{
    checked_harvest_date, checked_traceability_date, forms_capital_summary_projection_key,
    harvest_loss_summary_projection_key, metric_values_summary_projection_key,
    parse_harvest_loss_summary_line, parse_metric_values_summary_line,
    provider_operations_summary_projection_key, traceability_summary_projection_key,
    true_cost_statement_projection_key, workflow_outbox_summary_projection_key, ExportFormat,
    ExportManifest, ExportStatus, FormsCapitalCapacityEntry, FormsCapitalDiversionEntry,
    FormsCapitalRiskEntry, FormsCapitalValuationEntry, Projection, ProjectionKind,
    ProjectionVisibility, ProviderOperationsConfigEntry, ProviderOperationsRequestEntry,
    PublicProjection, ReconciliationReport, ReportSnapshot, TraceabilitySummaryBatchEntry,
    TraceabilitySummaryCertificateEntry, TrueCostStatementSummarySnapshot,
    WorkflowOutboxEventEntry, WorkflowOutboxScheduleEntry,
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
    pub const PROJECTIONS: u8 = 1;
    pub const SNAPSHOTS: u8 = 2;
    pub const EXPORTS: u8 = 3;
    pub const IDEMPOTENCY_RECEIPTS: u8 = 4;
    pub const AUDIT_EVENTS: u8 = 5;
    pub const AUDIT_COUNTER: u8 = 6;
    pub const FORMS_CANISTER: u8 = 7;
    pub const PROVIDER_CANISTER: u8 = 8;
}

type Memory = VirtualMemory<DefaultMemoryImpl>;
type ApiResult<T> = Result<T, AnalyticsCanisterError>;

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AnalyticsCanisterError {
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

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Deserialize)]
enum FormsCanisterError {
    AnonymousCaller,
    InvalidInput(String),
    NotFound,
    AlreadyExists,
    IdempotencyConflict,
    StorageError,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum FormsCapitalSummaryRow {
    Valuation {
        valuation_key: String,
        form: String,
        period_start_ns: u64,
        period_end_ns: u64,
        quantity_scaled: i64,
        unit: String,
        total_value_cents: i64,
        valuation_method: String,
        status: String,
    },
    CapacityAssessment {
        assessment_key: String,
        form: String,
        period_start_ns: u64,
        period_end_ns: u64,
        stock_scaled: i64,
        output_capacity_scaled: i64,
        mobilization_pct_scaled: Option<i64>,
    },
    DiversionObservation {
        observation_key: String,
        form: String,
        period_start_ns: u64,
        period_end_ns: u64,
        consumption_cents: i64,
        reinvestment_cents: i64,
        diversion_index_scaled: Option<i64>,
    },
    CaptureRisk {
        risk_key: String,
        form: String,
        level: String,
    },
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Deserialize)]
enum ProviderCanisterError {
    AnonymousCaller,
    InvalidInput(String),
    NotFound,
    AlreadyExists,
    IdempotencyConflict,
    StorageError,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum WorkflowOutboxSummaryRow {
    Schedule {
        run_id: String,
        definition_id: String,
        due_at_ns: u64,
        attempts: u32,
        status: String,
        lease_expires_at_ns: Option<u64>,
        created_at_ns: u64,
        updated_at_ns: u64,
    },
    Outbox {
        event_id: String,
        idempotency_key: String,
        schema_version: u16,
        payload_digest: String,
        originating_workflow: Option<String>,
        status: String,
        attempts: u32,
        max_attempts: u32,
        due_at_ns: u64,
        poisoned: bool,
        lease_expires_at_ns: Option<u64>,
        created_at_ns: u64,
        updated_at_ns: u64,
        delivered_at_ns: Option<u64>,
        source_table: Option<String>,
        source_id: Option<String>,
    },
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum ProviderOperationsSummaryRow {
    ProviderConfig {
        provider_id: String,
        kind_name: String,
        enabled: bool,
        max_payload_bytes: u32,
        timeout_seconds: u32,
        created_at_ns: u64,
        updated_at_ns: u64,
    },
    ProviderRequest {
        provider_id: String,
        request_idempotency_key: String,
        operation: String,
        payload_digest: String,
        payload_bytes: u32,
        state: String,
        reconciliation_result: String,
        human_disposition: String,
        retry_decision: String,
        human_review_disposition: Option<String>,
        reviewed_at_ns: Option<u64>,
        recorded_at_ns: u64,
        observed_at_ns: u64,
    },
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
pub struct ProjectionInput {
    pub organization_id: String,
    pub location_id: String,
    pub projection_key: String,
    pub kind: ProjectionKind,
    pub visibility: ProjectionVisibility,
    pub source_digest: String,
    pub payload_digest: String,
    pub public_summary: Option<String>,
    pub public_consent: bool,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProjectionTransitionInput {
    pub organization_id: String,
    pub projection_key: String,
    pub reason: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SnapshotInput {
    pub organization_id: String,
    pub snapshot_key: String,
    pub projection_key: String,
    pub report_digest: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ExportManifestInput {
    pub organization_id: String,
    pub manifest_key: String,
    pub projection_key: String,
    pub format: ExportFormat,
    pub content_digest: String,
    pub record_count: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TrueCostStatementSummaryInput {
    pub organization_id: String,
    pub location_id: String,
    pub period_start_ns: Option<u64>,
    pub period_end_ns: Option<u64>,
    #[serde(default)]
    pub visibility: Option<ProjectionVisibility>,
    #[serde(default)]
    pub public_summary: Option<String>,
    #[serde(default)]
    pub public_consent: Option<bool>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MetricValuesSummaryInput {
    pub organization_id: String,
    pub location_id: String,
    pub period_start_ns: Option<u64>,
    pub period_end_ns: Option<u64>,
    #[serde(default)]
    pub visibility: Option<ProjectionVisibility>,
    #[serde(default)]
    pub public_summary: Option<String>,
    #[serde(default)]
    pub public_consent: Option<bool>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct HarvestLossSummaryInput {
    pub organization_id: String,
    pub location_id: String,
    pub harvest_date_from: Option<String>,
    pub harvest_date_to: Option<String>,
    #[serde(default)]
    pub visibility: Option<ProjectionVisibility>,
    #[serde(default)]
    pub public_summary: Option<String>,
    #[serde(default)]
    pub public_consent: Option<bool>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TraceabilitySummaryInput {
    pub organization_id: String,
    pub location_id: String,
    pub harvest_date_from: Option<String>,
    pub harvest_date_to: Option<String>,
    #[serde(default)]
    pub visibility: Option<ProjectionVisibility>,
    #[serde(default)]
    pub public_summary: Option<String>,
    #[serde(default)]
    pub public_consent: Option<bool>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Deserialize)]
struct CoreTraceabilityBatchSummaryEntry {
    batch_key: String,
    name: String,
    plot_id: Option<String>,
    crop_cycle_id: Option<String>,
    harvest_key: Option<String>,
    quantity: u64,
    unit: String,
    harvest_date: String,
    crop_name: Option<String>,
    variety: Option<String>,
    organic: Option<bool>,
    expiry_date: Option<String>,
    origin_farm_name: Option<String>,
    status: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Deserialize)]
struct CoreTraceabilityCertificateSummaryEntry {
    event_key: String,
    batch_key: String,
    certificate_key: String,
    name: String,
    issuing_body: String,
    certificate_number: Option<String>,
    issued_date: String,
    expiry_date: Option<String>,
    scope: Option<String>,
    scope_areas: Vec<String>,
    status: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Deserialize)]
struct CoreTraceabilityBatchCertificateSummarySnapshot {
    batches: Vec<CoreTraceabilityBatchSummaryEntry>,
    certificates: Vec<CoreTraceabilityCertificateSummaryEntry>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FormsCapitalSummaryInput {
    pub organization_id: String,
    pub location_id: String,
    #[serde(default)]
    pub visibility: Option<ProjectionVisibility>,
    #[serde(default)]
    pub public_summary: Option<String>,
    #[serde(default)]
    pub public_consent: Option<bool>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WorkflowOutboxSummaryInput {
    pub organization_id: String,
    #[serde(default)]
    pub visibility: Option<ProjectionVisibility>,
    #[serde(default)]
    pub public_summary: Option<String>,
    #[serde(default)]
    pub public_consent: Option<bool>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProviderOperationsSummaryInput {
    pub organization_id: String,
    pub location_id: String,
    #[serde(default)]
    pub visibility: Option<ProjectionVisibility>,
    #[serde(default)]
    pub public_summary: Option<String>,
    #[serde(default)]
    pub public_consent: Option<bool>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProjectionSourceDigest {
    pub projection_key: String,
    pub source_digest: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReconcileInput {
    pub organization_id: String,
    pub location_id: String,
    pub after_projection_key: Option<String>,
    pub limit: Option<u16>,
    pub source: Vec<ProjectionSourceDigest>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReconciliationResult {
    pub organization_id: String,
    pub location_id: String,
    pub report: ReconciliationReport,
    pub next_after_projection_key: Option<String>,
    pub scanned: u32,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AnalyticsAuditEntry {
    pub sequence: u64,
    pub actor: Principal,
    pub action: String,
    pub subject_id: String,
    pub occurred_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AnalyticsAuditPage {
    pub entries: Vec<AnalyticsAuditEntry>,
    pub next_after_sequence: Option<u64>,
    pub scanned: u32,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StorageState {
    pub first_supported_version: u16,
    pub current_record_version: u16,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ProjectionReceipt {
    input: ProjectionInput,
    result: Projection,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ProjectionTransitionReceipt {
    input: ProjectionTransitionInput,
    result: Projection,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct SnapshotReceipt {
    input: SnapshotInput,
    result: ReportSnapshot,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ExportReceipt {
    input: ExportManifestInput,
    result: ExportManifest,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct TrueCostStatementSummaryReceipt {
    input: TrueCostStatementSummaryInput,
    result: Projection,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct MetricValuesSummaryReceipt {
    input: MetricValuesSummaryInput,
    result: Projection,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct HarvestLossSummaryReceipt {
    input: HarvestLossSummaryInput,
    result: Projection,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct TraceabilitySummaryReceipt {
    input: TraceabilitySummaryInput,
    result: Projection,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct FormsCapitalSummaryReceipt {
    input: FormsCapitalSummaryInput,
    result: Projection,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct WorkflowOutboxSummaryReceipt {
    input: WorkflowOutboxSummaryInput,
    result: Projection,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ProviderOperationsSummaryReceipt {
    input: ProviderOperationsSummaryInput,
    result: Projection,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static CORE_CANISTER: RefCell<StableCell<Principal, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::CORE_CANISTER)), Principal::anonymous()))
    );
    static FORMS_CANISTER: RefCell<StableCell<Principal, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::FORMS_CANISTER)), Principal::anonymous()))
    );
    static PROVIDER_CANISTER: RefCell<StableCell<Principal, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::PROVIDER_CANISTER)), Principal::anonymous()))
    );
    static PROJECTIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::PROJECTIONS))))
    );
    static SNAPSHOTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::SNAPSHOTS))))
    );
    static EXPORTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::EXPORTS))))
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
    encode(payload).map_err(|_| AnalyticsCanisterError::StorageError)
}

fn decode<T: DeserializeOwned>(bytes: &[u8]) -> ApiResult<T> {
    decode_current(bytes).map_err(|_| AnalyticsCanisterError::StorageError)
}

fn authenticated_caller() -> ApiResult<Principal> {
    let caller = api::msg_caller();
    if caller == Principal::anonymous() {
        return Err(AnalyticsCanisterError::AnonymousCaller);
    }
    Ok(caller)
}

fn analytics_controller() -> ApiResult<Principal> {
    let caller = authenticated_caller()?;
    if !api::is_controller(&caller) {
        return Err(AnalyticsCanisterError::NotFound);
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
        return Err(AnalyticsCanisterError::InvalidInput(
            "idempotency key must be 8–128 ASCII letters, digits, '-', '_' or '.'".to_owned(),
        ));
    }
    Ok(())
}

fn checked_id(value: &str, field: &str) -> ApiResult<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > 120 {
        return Err(AnalyticsCanisterError::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
        )));
    }
    Ok(value.to_owned())
}

fn checked_digest(value: &str, field: &str) -> ApiResult<String> {
    let value = value.trim();
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(AnalyticsCanisterError::InvalidInput(format!(
            "{field} must be 64 hex characters"
        )));
    }
    Ok(value.to_owned())
}

fn checked_summary_visibility(
    visibility: Option<ProjectionVisibility>,
    public_summary: Option<String>,
    public_consent: Option<bool>,
) -> ApiResult<(Option<ProjectionVisibility>, Option<String>, Option<bool>)> {
    let visibility = visibility.unwrap_or(ProjectionVisibility::Private);
    let public_consent = public_consent.unwrap_or(false);
    let (public_summary, public_consent) =
        kokonut_analytics::summary_visibility_metadata(visibility, public_summary, public_consent)
            .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    // Canonicalize wire defaults to None so old clients and generated opt
    // clients replay consistently against pre-upgrade and new receipts.
    let visibility = match visibility {
        ProjectionVisibility::Private => None,
        other => Some(other),
    };
    let public_consent = public_consent.then_some(true);
    Ok((visibility, public_summary, public_consent))
}

fn receipt_key(operation: &str, caller: Principal, key: &str) -> String {
    format!("{operation}:{}:{key}", caller.to_text())
}

fn projection_key(organization_id: &str, key: &str) -> String {
    format!("projection:{organization_id}:{key}")
}

fn snapshot_key(organization_id: &str, key: &str) -> String {
    format!("snapshot:{organization_id}:{key}")
}

fn export_key(organization_id: &str, key: &str) -> String {
    format!("export:{organization_id}:{key}")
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
        .ok_or(AnalyticsCanisterError::StorageError)?;
    let event = AnalyticsAuditEntry {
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
        return Err(AnalyticsCanisterError::NotFound);
    }
    let response = ic_cdk::call::Call::unbounded_wait(core, "integration_authorize")
        .with_args(&(
            IntegrationDomain::Analytics,
            organization_id.to_owned(),
            location_id.to_owned(),
            principal,
        ))
        .await
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    let result: Result<MembershipRole, CoreError> = response
        .candid()
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    let role = result.map_err(|_| AnalyticsCanisterError::NotFound)?;
    if role_grants(role, capability) {
        Ok(())
    } else {
        Err(AnalyticsCanisterError::NotFound)
    }
}

async fn authorize_organization(
    organization_id: &str,
    principal: Principal,
    capability: Capability,
) -> ApiResult<()> {
    let core = CORE_CANISTER.with(|cell| *cell.borrow().get());
    if core == Principal::anonymous() {
        return Err(AnalyticsCanisterError::NotFound);
    }
    let response = ic_cdk::call::Call::unbounded_wait(core, "integration_authorize_organization")
        .with_args(&(
            IntegrationDomain::Analytics,
            organization_id.to_owned(),
            principal,
        ))
        .await
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    let result: Result<MembershipRole, CoreError> = response
        .candid()
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    let role = result.map_err(|_| AnalyticsCanisterError::NotFound)?;
    if role_grants(role, capability) {
        Ok(())
    } else {
        Err(AnalyticsCanisterError::NotFound)
    }
}

async fn authorize_projection(
    organization_id: &str,
    location_id: Option<&str>,
    principal: Principal,
    capability: Capability,
) -> ApiResult<()> {
    match location_id {
        Some(location_id) => authorize(organization_id, location_id, principal, capability).await,
        None => authorize_organization(organization_id, principal, capability).await,
    }
}

fn load_projection(organization_id: &str, key: &str) -> ApiResult<Projection> {
    let bytes = PROJECTIONS
        .with(|records| records.borrow().get(&projection_key(organization_id, key)))
        .ok_or(AnalyticsCanisterError::NotFound)?;
    decode(&bytes.0)
}

async fn true_cost_statement_summary_snapshot(
    organization_id: &str,
    location_id: &str,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
    principal: Principal,
) -> ApiResult<TrueCostStatementSummarySnapshot> {
    let core = CORE_CANISTER.with(|cell| *cell.borrow().get());
    if core == Principal::anonymous() {
        return Err(AnalyticsCanisterError::NotFound);
    }
    let response =
        ic_cdk::call::Call::unbounded_wait(core, "analytics_true_cost_statement_summary")
            .with_args(&(
                organization_id.to_owned(),
                location_id.to_owned(),
                period_start_ns,
                period_end_ns,
                principal,
            ))
            .await
            .map_err(|_| AnalyticsCanisterError::NotFound)?;
    let result: Result<TrueCostStatementSummarySnapshot, CoreError> = response
        .candid()
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    match result {
        Ok(snapshot) => Ok(snapshot),
        Err(CoreError::InvalidInput(message)) => Err(AnalyticsCanisterError::InvalidInput(message)),
        Err(_) => Err(AnalyticsCanisterError::NotFound),
    }
}

async fn metric_values_summary_lines(
    organization_id: &str,
    location_id: &str,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
    principal: Principal,
) -> ApiResult<Vec<String>> {
    let core = CORE_CANISTER.with(|cell| *cell.borrow().get());
    if core == Principal::anonymous() {
        return Err(AnalyticsCanisterError::NotFound);
    }
    let response = ic_cdk::call::Call::unbounded_wait(core, "analytics_metric_values_summary")
        .with_args(&(
            organization_id.to_owned(),
            location_id.to_owned(),
            period_start_ns,
            period_end_ns,
            principal,
        ))
        .await
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    let result: Result<Vec<String>, CoreError> = response
        .candid()
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    match result {
        Ok(lines) => Ok(lines),
        Err(CoreError::InvalidInput(message)) => Err(AnalyticsCanisterError::InvalidInput(message)),
        Err(_) => Err(AnalyticsCanisterError::NotFound),
    }
}

async fn traceability_summary_snapshot(
    organization_id: &str,
    location_id: &str,
    harvest_date_from: Option<String>,
    harvest_date_to: Option<String>,
    principal: Principal,
) -> ApiResult<CoreTraceabilityBatchCertificateSummarySnapshot> {
    let core = CORE_CANISTER.with(|cell| *cell.borrow().get());
    if core == Principal::anonymous() {
        return Err(AnalyticsCanisterError::NotFound);
    }
    let response = ic_cdk::call::Call::unbounded_wait(core, "analytics_traceability_summary")
        .with_args(&(
            organization_id.to_owned(),
            location_id.to_owned(),
            harvest_date_from,
            harvest_date_to,
            principal,
        ))
        .await
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    let result: Result<CoreTraceabilityBatchCertificateSummarySnapshot, CoreError> = response
        .candid()
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    match result {
        Ok(snapshot) => Ok(snapshot),
        Err(CoreError::InvalidInput(message)) => Err(AnalyticsCanisterError::InvalidInput(message)),
        Err(_) => Err(AnalyticsCanisterError::NotFound),
    }
}

async fn forms_capital_summary_lines(
    organization_id: &str,
    location_id: &str,
    principal: Principal,
) -> ApiResult<Vec<String>> {
    let forms = FORMS_CANISTER.with(|cell| *cell.borrow().get());
    if forms == Principal::anonymous() {
        return Err(AnalyticsCanisterError::NotFound);
    }
    let response = ic_cdk::call::Call::unbounded_wait(forms, "forms_analytics_capital_summary")
        .with_args(&(
            organization_id.to_owned(),
            location_id.to_owned(),
            principal,
        ))
        .await
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    let result: Result<Vec<String>, FormsCanisterError> = response
        .candid()
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    match result {
        Ok(lines) => Ok(lines),
        Err(FormsCanisterError::InvalidInput(message)) => {
            Err(AnalyticsCanisterError::InvalidInput(message))
        }
        Err(_) => Err(AnalyticsCanisterError::NotFound),
    }
}

async fn workflow_outbox_summary_lines(
    organization_id: &str,
    principal: Principal,
) -> ApiResult<Vec<String>> {
    let core = CORE_CANISTER.with(|cell| *cell.borrow().get());
    if core == Principal::anonymous() {
        return Err(AnalyticsCanisterError::NotFound);
    }
    let response = ic_cdk::call::Call::unbounded_wait(core, "analytics_workflow_outbox_summary")
        .with_args(&(organization_id.to_owned(), principal))
        .await
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    let result: Result<Vec<String>, CoreError> = response
        .candid()
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    match result {
        Ok(lines) => Ok(lines),
        Err(CoreError::InvalidInput(message)) => Err(AnalyticsCanisterError::InvalidInput(message)),
        Err(_) => Err(AnalyticsCanisterError::NotFound),
    }
}

async fn provider_operations_summary_lines(
    organization_id: &str,
    location_id: &str,
    principal: Principal,
) -> ApiResult<Vec<String>> {
    let provider = PROVIDER_CANISTER.with(|cell| *cell.borrow().get());
    if provider == Principal::anonymous() {
        return Err(AnalyticsCanisterError::NotFound);
    }
    let response =
        ic_cdk::call::Call::unbounded_wait(provider, "provider_analytics_operations_summary")
            .with_args(&(
                organization_id.to_owned(),
                location_id.to_owned(),
                principal,
            ))
            .await
            .map_err(|_| AnalyticsCanisterError::NotFound)?;
    let result: Result<Vec<String>, ProviderCanisterError> = response
        .candid()
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    match result {
        Ok(lines) => Ok(lines),
        Err(ProviderCanisterError::InvalidInput(message)) => {
            Err(AnalyticsCanisterError::InvalidInput(message))
        }
        Err(_) => Err(AnalyticsCanisterError::NotFound),
    }
}

async fn harvest_loss_summary_lines(
    organization_id: &str,
    location_id: &str,
    harvest_date_from: Option<String>,
    harvest_date_to: Option<String>,
    principal: Principal,
) -> ApiResult<Vec<String>> {
    let core = CORE_CANISTER.with(|cell| *cell.borrow().get());
    if core == Principal::anonymous() {
        return Err(AnalyticsCanisterError::NotFound);
    }
    let response = ic_cdk::call::Call::unbounded_wait(core, "analytics_harvest_loss_summary")
        .with_args(&(
            organization_id.to_owned(),
            location_id.to_owned(),
            harvest_date_from,
            harvest_date_to,
            principal,
        ))
        .await
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    let result: Result<Vec<String>, CoreError> = response
        .candid()
        .map_err(|_| AnalyticsCanisterError::NotFound)?;
    match result {
        Ok(lines) => Ok(lines),
        Err(CoreError::InvalidInput(message)) => Err(AnalyticsCanisterError::InvalidInput(message)),
        Err(_) => Err(AnalyticsCanisterError::NotFound),
    }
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
        Some(0) => Err(AnalyticsCanisterError::InvalidInput(
            "limit must be between 1 and 100".to_owned(),
        )),
        Some(requested) if requested > AUDIT_PAGE_MAX => Err(AnalyticsCanisterError::InvalidInput(
            format!("limit must be between 1 and {AUDIT_PAGE_MAX}"),
        )),
        Some(requested) => Ok(usize::from(requested)),
    }
}

#[update]
async fn analytics_configure_core_canister(core: Principal) -> ApiResult<Principal> {
    let caller = analytics_controller()?;
    if core == Principal::anonymous() {
        return Err(AnalyticsCanisterError::InvalidInput(
            "core canister must not be anonymous".to_owned(),
        ));
    }
    CORE_CANISTER.with(|cell| cell.borrow_mut().set(core));
    record_audit(
        caller,
        "analytics_core_canister_configured",
        &format!("core:{core}"),
        api::time(),
    )?;
    Ok(core)
}

#[query]
fn analytics_core_canister() -> ApiResult<Principal> {
    let _ = analytics_controller()?;
    Ok(CORE_CANISTER.with(|cell| *cell.borrow().get()))
}

#[update]
async fn analytics_configure_forms_canister(forms: Principal) -> ApiResult<Principal> {
    let caller = analytics_controller()?;
    if forms == Principal::anonymous() {
        return Err(AnalyticsCanisterError::InvalidInput(
            "forms canister must not be anonymous".to_owned(),
        ));
    }
    FORMS_CANISTER.with(|cell| cell.borrow_mut().set(forms));
    record_audit(
        caller,
        "analytics_forms_canister_configured",
        &format!("forms:{forms}"),
        api::time(),
    )?;
    Ok(forms)
}

#[query]
fn analytics_forms_canister() -> ApiResult<Principal> {
    let _ = analytics_controller()?;
    Ok(FORMS_CANISTER.with(|cell| *cell.borrow().get()))
}

#[update]
async fn analytics_configure_provider_canister(provider: Principal) -> ApiResult<Principal> {
    let caller = analytics_controller()?;
    if provider == Principal::anonymous() {
        return Err(AnalyticsCanisterError::InvalidInput(
            "provider canister must not be anonymous".to_owned(),
        ));
    }
    PROVIDER_CANISTER.with(|cell| cell.borrow_mut().set(provider));
    record_audit(
        caller,
        "analytics_provider_canister_configured",
        &format!("provider:{provider}"),
        api::time(),
    )?;
    Ok(provider)
}

#[query]
fn analytics_provider_canister() -> ApiResult<Principal> {
    let _ = analytics_controller()?;
    Ok(PROVIDER_CANISTER.with(|cell| *cell.borrow().get()))
}

#[query]
fn analytics_storage_state() -> StorageState {
    StorageState {
        first_supported_version: FIRST_SUPPORTED_VERSION,
        current_record_version: CURRENT_RECORD_VERSION,
    }
}

#[update]
async fn analytics_create_projection(
    input: ProjectionInput,
    idempotency_key: String,
) -> ApiResult<Projection> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ProjectionInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        projection_key: checked_id(&input.projection_key, "projection_key")?,
        kind: input.kind,
        visibility: input.visibility,
        source_digest: checked_digest(&input.source_digest, "source_digest")?,
        payload_digest: checked_digest(&input.payload_digest, "payload_digest")?,
        public_summary: input
            .public_summary
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty()),
        public_consent: input.public_consent,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    if input.kind.is_summary() {
        return Err(AnalyticsCanisterError::InvalidInput(
            "summary projections must use their dedicated creation method".to_owned(),
        ));
    }
    let receipt_key = receipt_key("analytics_create_projection", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ProjectionReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = projection_key(&input.organization_id, &input.projection_key);
    if PROJECTIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    let projection = Projection::new(
        input.projection_key.clone(),
        input.organization_id.clone(),
        Some(input.location_id.clone()),
        input.kind,
        input.visibility,
        input.source_digest.clone(),
        input.payload_digest.clone(),
        input.public_summary.clone(),
        input.public_consent,
        caller.to_text(),
        api::time(),
    )
    .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    let receipt = ProjectionReceipt {
        input,
        result: projection.clone(),
    };
    let bytes = encode_record(&projection)?;
    let receipt_bytes = encode_record(&receipt)?;
    PROJECTIONS.with(|records| {
        records.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "analytics_projection_created",
        &format!(
            "projection:{}:{}",
            projection.organization_id, projection.projection_key
        ),
        api::time(),
    )?;
    Ok(projection)
}

#[update]
async fn analytics_create_true_cost_statement_summary(
    input: TrueCostStatementSummaryInput,
    idempotency_key: String,
) -> ApiResult<Projection> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let (visibility, public_summary, public_consent) =
        checked_summary_visibility(input.visibility, input.public_summary, input.public_consent)?;
    let input = TrueCostStatementSummaryInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        period_start_ns: input.period_start_ns,
        period_end_ns: input.period_end_ns,
        visibility,
        public_summary,
        public_consent,
    };
    if let (Some(start), Some(end)) = (input.period_start_ns, input.period_end_ns) {
        if start > end {
            return Err(AnalyticsCanisterError::InvalidInput(
                "period_start must not exceed period_end".to_owned(),
            ));
        }
    }
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key(
        "analytics_create_true_cost_statement_summary",
        caller,
        &idempotency_key,
    );
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: TrueCostStatementSummaryReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let summary_projection_key = true_cost_statement_projection_key(
        &input.organization_id,
        &input.location_id,
        input.period_start_ns,
        input.period_end_ns,
    );
    let key = projection_key(&input.organization_id, &summary_projection_key);
    if PROJECTIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    let snapshot = true_cost_statement_summary_snapshot(
        &input.organization_id,
        &input.location_id,
        input.period_start_ns,
        input.period_end_ns,
        caller,
    )
    .await?;
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: TrueCostStatementSummaryReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let digests = kokonut_analytics::true_cost_statement_summary_digests(
        &input.organization_id,
        &input.location_id,
        input.period_start_ns,
        input.period_end_ns,
        &snapshot,
    );
    let payload_digest = checked_digest(&digests.payload_digest, "payload_digest")?;
    let source_digest = checked_digest(&digests.source_digest, "source_digest")?;
    if PROJECTIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    let projection = Projection::new(
        summary_projection_key,
        input.organization_id.clone(),
        Some(input.location_id.clone()),
        ProjectionKind::TrueCostStatementSummary,
        input.visibility.unwrap_or(ProjectionVisibility::Private),
        source_digest,
        payload_digest,
        input.public_summary.clone(),
        input.public_consent.unwrap_or(false),
        caller.to_text(),
        api::time(),
    )
    .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    let receipt = TrueCostStatementSummaryReceipt {
        input,
        result: projection.clone(),
    };
    let bytes = encode_record(&projection)?;
    let receipt_bytes = encode_record(&receipt)?;
    PROJECTIONS.with(|records| {
        records.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "analytics_true_cost_statement_summary_created",
        &format!(
            "projection:{}:{}",
            projection.organization_id, projection.projection_key
        ),
        api::time(),
    )?;
    Ok(projection)
}

#[update]
async fn analytics_create_metric_values_summary(
    input: MetricValuesSummaryInput,
    idempotency_key: String,
) -> ApiResult<Projection> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let (visibility, public_summary, public_consent) =
        checked_summary_visibility(input.visibility, input.public_summary, input.public_consent)?;
    let input = MetricValuesSummaryInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        period_start_ns: input.period_start_ns,
        period_end_ns: input.period_end_ns,
        visibility,
        public_summary,
        public_consent,
    };
    if let (Some(start), Some(end)) = (input.period_start_ns, input.period_end_ns) {
        if start > end {
            return Err(AnalyticsCanisterError::InvalidInput(
                "period_start must not exceed period_end".to_owned(),
            ));
        }
    }
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key(
        "analytics_create_metric_values_summary",
        caller,
        &idempotency_key,
    );
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: MetricValuesSummaryReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let summary_projection_key = metric_values_summary_projection_key(
        &input.organization_id,
        &input.location_id,
        input.period_start_ns,
        input.period_end_ns,
    );
    let key = projection_key(&input.organization_id, &summary_projection_key);
    if PROJECTIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    let lines = metric_values_summary_lines(
        &input.organization_id,
        &input.location_id,
        input.period_start_ns,
        input.period_end_ns,
        caller,
    )
    .await?;
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: MetricValuesSummaryReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let entries = lines
        .iter()
        .map(|line| parse_metric_values_summary_line(line))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    let digests = kokonut_analytics::metric_values_summary_digests(
        &input.organization_id,
        &input.location_id,
        input.period_start_ns,
        input.period_end_ns,
        &entries,
    );
    let payload_digest = checked_digest(&digests.payload_digest, "payload_digest")?;
    let source_digest = checked_digest(&digests.source_digest, "source_digest")?;
    if PROJECTIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    let projection = Projection::new(
        summary_projection_key,
        input.organization_id.clone(),
        Some(input.location_id.clone()),
        ProjectionKind::VerifiedMetricValuesSummary,
        input.visibility.unwrap_or(ProjectionVisibility::Private),
        source_digest,
        payload_digest,
        input.public_summary.clone(),
        input.public_consent.unwrap_or(false),
        caller.to_text(),
        api::time(),
    )
    .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    let receipt = MetricValuesSummaryReceipt {
        input,
        result: projection.clone(),
    };
    let bytes = encode_record(&projection)?;
    let receipt_bytes = encode_record(&receipt)?;
    PROJECTIONS.with(|records| {
        records.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "analytics_metric_values_summary_created",
        &format!(
            "projection:{}:{}",
            projection.organization_id, projection.projection_key
        ),
        api::time(),
    )?;
    Ok(projection)
}

#[update]
async fn analytics_create_harvest_loss_summary(
    input: HarvestLossSummaryInput,
    idempotency_key: String,
) -> ApiResult<Projection> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let (visibility, public_summary, public_consent) =
        checked_summary_visibility(input.visibility, input.public_summary, input.public_consent)?;
    let harvest_date_from = input
        .harvest_date_from
        .as_deref()
        .map(checked_harvest_date)
        .transpose()
        .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    let harvest_date_to = input
        .harvest_date_to
        .as_deref()
        .map(checked_harvest_date)
        .transpose()
        .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    if let (Some(from), Some(to)) = (&harvest_date_from, &harvest_date_to) {
        if from > to {
            return Err(AnalyticsCanisterError::InvalidInput(
                "harvest_date_from must not exceed harvest_date_to".to_owned(),
            ));
        }
    }
    let input = HarvestLossSummaryInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        harvest_date_from,
        harvest_date_to,
        visibility,
        public_summary,
        public_consent,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key(
        "analytics_create_harvest_loss_summary",
        caller,
        &idempotency_key,
    );
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: HarvestLossSummaryReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let summary_projection_key = harvest_loss_summary_projection_key(
        &input.organization_id,
        &input.location_id,
        input.harvest_date_from.as_deref(),
        input.harvest_date_to.as_deref(),
    );
    let key = projection_key(&input.organization_id, &summary_projection_key);
    if PROJECTIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    let lines = harvest_loss_summary_lines(
        &input.organization_id,
        &input.location_id,
        input.harvest_date_from.clone(),
        input.harvest_date_to.clone(),
        caller,
    )
    .await?;
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: HarvestLossSummaryReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let entries = lines
        .iter()
        .map(|line| parse_harvest_loss_summary_line(line))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    let digests = kokonut_analytics::harvest_loss_summary_digests(
        &input.organization_id,
        &input.location_id,
        input.harvest_date_from.as_deref(),
        input.harvest_date_to.as_deref(),
        &entries,
    );
    let payload_digest = checked_digest(&digests.payload_digest, "payload_digest")?;
    let source_digest = checked_digest(&digests.source_digest, "source_digest")?;
    if PROJECTIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    let projection = Projection::new(
        summary_projection_key,
        input.organization_id.clone(),
        Some(input.location_id.clone()),
        ProjectionKind::HarvestLossSummary,
        input.visibility.unwrap_or(ProjectionVisibility::Private),
        source_digest,
        payload_digest,
        input.public_summary.clone(),
        input.public_consent.unwrap_or(false),
        caller.to_text(),
        api::time(),
    )
    .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    let receipt = HarvestLossSummaryReceipt {
        input,
        result: projection.clone(),
    };
    let bytes = encode_record(&projection)?;
    let receipt_bytes = encode_record(&receipt)?;
    PROJECTIONS.with(|records| {
        records.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "analytics_harvest_loss_summary_created",
        &format!(
            "projection:{}:{}",
            projection.organization_id, projection.projection_key
        ),
        api::time(),
    )?;
    Ok(projection)
}

#[update]
async fn analytics_create_traceability_summary(
    input: TraceabilitySummaryInput,
    idempotency_key: String,
) -> ApiResult<Projection> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let (visibility, public_summary, public_consent) =
        checked_summary_visibility(input.visibility, input.public_summary, input.public_consent)?;
    let harvest_date_from = input
        .harvest_date_from
        .as_deref()
        .map(checked_traceability_date)
        .transpose()
        .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    let harvest_date_to = input
        .harvest_date_to
        .as_deref()
        .map(checked_traceability_date)
        .transpose()
        .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    if let (Some(from), Some(to)) = (&harvest_date_from, &harvest_date_to) {
        if from > to {
            return Err(AnalyticsCanisterError::InvalidInput(
                "harvest_date_from must not exceed harvest_date_to".to_owned(),
            ));
        }
    }
    let input = TraceabilitySummaryInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        harvest_date_from,
        harvest_date_to,
        visibility,
        public_summary,
        public_consent,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key(
        "analytics_create_traceability_summary",
        caller,
        &idempotency_key,
    );
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: TraceabilitySummaryReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let summary_projection_key = traceability_summary_projection_key(
        &input.organization_id,
        &input.location_id,
        input.harvest_date_from.as_deref(),
        input.harvest_date_to.as_deref(),
    );
    let key = projection_key(&input.organization_id, &summary_projection_key);
    if PROJECTIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    let snapshot = traceability_summary_snapshot(
        &input.organization_id,
        &input.location_id,
        input.harvest_date_from.clone(),
        input.harvest_date_to.clone(),
        caller,
    )
    .await?;
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: TraceabilitySummaryReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let batches = snapshot
        .batches
        .into_iter()
        .map(|entry| TraceabilitySummaryBatchEntry {
            batch_key: entry.batch_key,
            name: entry.name,
            plot_id: entry.plot_id,
            crop_cycle_id: entry.crop_cycle_id,
            harvest_key: entry.harvest_key,
            quantity: entry.quantity,
            unit: entry.unit,
            harvest_date: entry.harvest_date,
            crop_name: entry.crop_name,
            variety: entry.variety,
            organic: entry.organic,
            expiry_date: entry.expiry_date,
            origin_farm_name: entry.origin_farm_name,
            status: entry.status,
        })
        .collect::<Vec<_>>();
    let certificates = snapshot
        .certificates
        .into_iter()
        .map(|entry| TraceabilitySummaryCertificateEntry {
            event_key: entry.event_key,
            batch_key: entry.batch_key,
            certificate_key: entry.certificate_key,
            name: entry.name,
            issuing_body: entry.issuing_body,
            certificate_number: entry.certificate_number,
            issued_date: entry.issued_date,
            expiry_date: entry.expiry_date,
            scope: entry.scope,
            scope_areas: entry.scope_areas,
            status: entry.status,
        })
        .collect::<Vec<_>>();
    let digests = kokonut_analytics::traceability_summary_digests(
        &input.organization_id,
        &input.location_id,
        input.harvest_date_from.as_deref(),
        input.harvest_date_to.as_deref(),
        &batches,
        &certificates,
    );
    let payload_digest = checked_digest(&digests.payload_digest, "payload_digest")?;
    let source_digest = checked_digest(&digests.source_digest, "source_digest")?;
    if PROJECTIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    let projection = Projection::new(
        summary_projection_key,
        input.organization_id.clone(),
        Some(input.location_id.clone()),
        ProjectionKind::TraceabilityBatchCertificateSummary,
        input.visibility.unwrap_or(ProjectionVisibility::Private),
        source_digest,
        payload_digest,
        input.public_summary.clone(),
        input.public_consent.unwrap_or(false),
        caller.to_text(),
        api::time(),
    )
    .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    let receipt = TraceabilitySummaryReceipt {
        input,
        result: projection.clone(),
    };
    let bytes = encode_record(&projection)?;
    let receipt_bytes = encode_record(&receipt)?;
    PROJECTIONS.with(|records| {
        records.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "analytics_traceability_summary_created",
        &format!(
            "projection:{}:{}",
            projection.organization_id, projection.projection_key
        ),
        api::time(),
    )?;
    Ok(projection)
}

#[update]
async fn analytics_create_forms_capital_summary(
    input: FormsCapitalSummaryInput,
    idempotency_key: String,
) -> ApiResult<Projection> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let (visibility, public_summary, public_consent) =
        checked_summary_visibility(input.visibility, input.public_summary, input.public_consent)?;
    let input = FormsCapitalSummaryInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        visibility,
        public_summary,
        public_consent,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key(
        "analytics_create_forms_capital_summary",
        caller,
        &idempotency_key,
    );
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: FormsCapitalSummaryReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let summary_projection_key =
        forms_capital_summary_projection_key(&input.organization_id, &input.location_id);
    let key = projection_key(&input.organization_id, &summary_projection_key);
    if PROJECTIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    let lines =
        forms_capital_summary_lines(&input.organization_id, &input.location_id, caller).await?;
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: FormsCapitalSummaryReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let mut valuations = Vec::new();
    let mut capacity_assessments = Vec::new();
    let mut diversion_observations = Vec::new();
    let mut capture_risks = Vec::new();
    for line in lines {
        let row: FormsCapitalSummaryRow = serde_json::from_str(&line).map_err(|_| {
            AnalyticsCanisterError::InvalidInput("invalid forms summary source row".to_owned())
        })?;
        match row {
            FormsCapitalSummaryRow::Valuation {
                valuation_key,
                form,
                period_start_ns,
                period_end_ns,
                quantity_scaled,
                unit,
                total_value_cents,
                valuation_method,
                status,
            } => {
                if !matches!(status.as_str(), "verified" | "published") {
                    return Err(AnalyticsCanisterError::InvalidInput(
                        "invalid forms valuation summary status".to_owned(),
                    ));
                }
                valuations.push(FormsCapitalValuationEntry {
                    valuation_key,
                    form,
                    period_start_ns,
                    period_end_ns,
                    quantity_scaled,
                    unit,
                    total_value_cents,
                    valuation_method,
                    status,
                });
            }
            FormsCapitalSummaryRow::CapacityAssessment {
                assessment_key,
                form,
                period_start_ns,
                period_end_ns,
                stock_scaled,
                output_capacity_scaled,
                mobilization_pct_scaled,
            } => capacity_assessments.push(FormsCapitalCapacityEntry {
                assessment_key,
                form,
                period_start_ns,
                period_end_ns,
                stock_scaled,
                output_capacity_scaled,
                mobilization_pct_scaled,
            }),
            FormsCapitalSummaryRow::DiversionObservation {
                observation_key,
                form,
                period_start_ns,
                period_end_ns,
                consumption_cents,
                reinvestment_cents,
                diversion_index_scaled,
            } => diversion_observations.push(FormsCapitalDiversionEntry {
                observation_key,
                form,
                period_start_ns,
                period_end_ns,
                consumption_cents,
                reinvestment_cents,
                diversion_index_scaled,
            }),
            FormsCapitalSummaryRow::CaptureRisk {
                risk_key,
                form,
                level,
            } => capture_risks.push(FormsCapitalRiskEntry {
                risk_key,
                form,
                level,
            }),
        }
    }
    let digests = kokonut_analytics::forms_capital_summary_digests(
        &input.organization_id,
        &input.location_id,
        &valuations,
        &capacity_assessments,
        &diversion_observations,
        &capture_risks,
    );
    let payload_digest = checked_digest(&digests.payload_digest, "payload_digest")?;
    let source_digest = checked_digest(&digests.source_digest, "source_digest")?;
    if PROJECTIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    let projection = Projection::new(
        summary_projection_key,
        input.organization_id.clone(),
        Some(input.location_id.clone()),
        ProjectionKind::FormsCapitalSummary,
        input.visibility.unwrap_or(ProjectionVisibility::Private),
        source_digest,
        payload_digest,
        input.public_summary.clone(),
        input.public_consent.unwrap_or(false),
        caller.to_text(),
        api::time(),
    )
    .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    let receipt = FormsCapitalSummaryReceipt {
        input,
        result: projection.clone(),
    };
    let bytes = encode_record(&projection)?;
    let receipt_bytes = encode_record(&receipt)?;
    PROJECTIONS.with(|records| {
        records.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "analytics_forms_capital_summary_created",
        &format!(
            "projection:{}:{}",
            projection.organization_id, projection.projection_key
        ),
        api::time(),
    )?;
    Ok(projection)
}

#[update]
async fn analytics_create_workflow_outbox_summary(
    input: WorkflowOutboxSummaryInput,
    idempotency_key: String,
) -> ApiResult<Projection> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let (visibility, public_summary, public_consent) =
        checked_summary_visibility(input.visibility, input.public_summary, input.public_consent)?;
    let input = WorkflowOutboxSummaryInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        visibility,
        public_summary,
        public_consent,
    };
    authorize_organization(&input.organization_id, caller, Capability::ManageGovernance).await?;
    let receipt_key = receipt_key(
        "analytics_create_workflow_outbox_summary",
        caller,
        &idempotency_key,
    );
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: WorkflowOutboxSummaryReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let summary_projection_key = workflow_outbox_summary_projection_key(&input.organization_id);
    let key = projection_key(&input.organization_id, &summary_projection_key);
    if PROJECTIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    let lines = workflow_outbox_summary_lines(&input.organization_id, caller).await?;
    authorize_organization(&input.organization_id, caller, Capability::ManageGovernance).await?;
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: WorkflowOutboxSummaryReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let mut schedules = Vec::new();
    let mut outbox = Vec::new();
    for line in lines {
        let row: WorkflowOutboxSummaryRow = serde_json::from_str(&line).map_err(|_| {
            AnalyticsCanisterError::InvalidInput("invalid workflow summary source row".to_owned())
        })?;
        match row {
            WorkflowOutboxSummaryRow::Schedule {
                run_id,
                definition_id,
                due_at_ns,
                attempts,
                status,
                lease_expires_at_ns,
                created_at_ns,
                updated_at_ns,
            } => {
                if !matches!(
                    status.as_str(),
                    "pending"
                        | "leased"
                        | "retry_scheduled"
                        | "delivered"
                        | "dead_lettered"
                        | "discarded"
                ) {
                    return Err(AnalyticsCanisterError::InvalidInput(
                        "invalid workflow summary status".to_owned(),
                    ));
                }
                schedules.push(WorkflowOutboxScheduleEntry {
                    run_id,
                    definition_id,
                    due_at_ns,
                    attempts,
                    status,
                    lease_expires_at_ns,
                    created_at_ns,
                    updated_at_ns,
                });
            }
            WorkflowOutboxSummaryRow::Outbox {
                event_id,
                idempotency_key,
                schema_version,
                payload_digest,
                originating_workflow,
                status,
                attempts,
                max_attempts,
                due_at_ns,
                poisoned,
                lease_expires_at_ns,
                created_at_ns,
                updated_at_ns,
                delivered_at_ns,
                source_table,
                source_id,
            } => {
                if !matches!(
                    status.as_str(),
                    "pending"
                        | "leased"
                        | "retry_scheduled"
                        | "delivered"
                        | "dead_lettered"
                        | "discarded"
                ) {
                    return Err(AnalyticsCanisterError::InvalidInput(
                        "invalid workflow summary status".to_owned(),
                    ));
                }
                outbox.push(WorkflowOutboxEventEntry {
                    event_id,
                    idempotency_key,
                    schema_version,
                    payload_digest,
                    originating_workflow,
                    status,
                    attempts,
                    max_attempts,
                    due_at_ns,
                    poisoned,
                    lease_expires_at_ns,
                    created_at_ns,
                    updated_at_ns,
                    delivered_at_ns,
                    source_table,
                    source_id,
                });
            }
        }
    }
    let digests = kokonut_analytics::workflow_outbox_summary_digests(
        &input.organization_id,
        &schedules,
        &outbox,
    );
    let payload_digest = checked_digest(&digests.payload_digest, "payload_digest")?;
    let source_digest = checked_digest(&digests.source_digest, "source_digest")?;
    if PROJECTIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    let projection = Projection::new(
        summary_projection_key,
        input.organization_id.clone(),
        None,
        ProjectionKind::WorkflowOutboxSummary,
        input.visibility.unwrap_or(ProjectionVisibility::Private),
        source_digest,
        payload_digest,
        input.public_summary.clone(),
        input.public_consent.unwrap_or(false),
        caller.to_text(),
        api::time(),
    )
    .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    let receipt = WorkflowOutboxSummaryReceipt {
        input,
        result: projection.clone(),
    };
    let bytes = encode_record(&projection)?;
    let receipt_bytes = encode_record(&receipt)?;
    PROJECTIONS.with(|records| {
        records.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "analytics_workflow_outbox_summary_created",
        &format!(
            "projection:{}:{}",
            projection.organization_id, projection.projection_key
        ),
        api::time(),
    )?;
    Ok(projection)
}

#[update]
async fn analytics_create_provider_operations_summary(
    input: ProviderOperationsSummaryInput,
    idempotency_key: String,
) -> ApiResult<Projection> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let (visibility, public_summary, public_consent) =
        checked_summary_visibility(input.visibility, input.public_summary, input.public_consent)?;
    let input = ProviderOperationsSummaryInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        location_id: checked_id(&input.location_id, "location_id")?,
        visibility,
        public_summary,
        public_consent,
    };
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key(
        "analytics_create_provider_operations_summary",
        caller,
        &idempotency_key,
    );
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ProviderOperationsSummaryReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let summary_projection_key =
        provider_operations_summary_projection_key(&input.organization_id, &input.location_id);
    let key = projection_key(&input.organization_id, &summary_projection_key);
    if PROJECTIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    let lines =
        provider_operations_summary_lines(&input.organization_id, &input.location_id, caller)
            .await?;
    authorize(
        &input.organization_id,
        &input.location_id,
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ProviderOperationsSummaryReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let mut configs = Vec::new();
    let mut requests = Vec::new();
    for line in lines {
        let row: ProviderOperationsSummaryRow = serde_json::from_str(&line).map_err(|_| {
            AnalyticsCanisterError::InvalidInput("invalid provider summary source row".to_owned())
        })?;
        match row {
            ProviderOperationsSummaryRow::ProviderConfig {
                provider_id,
                kind_name,
                enabled,
                max_payload_bytes,
                timeout_seconds,
                created_at_ns,
                updated_at_ns,
            } => {
                if !matches!(
                    kind_name.as_str(),
                    "webhook_alert" | "email_notification" | "chain_read"
                ) {
                    return Err(AnalyticsCanisterError::InvalidInput(
                        "invalid provider summary config kind".to_owned(),
                    ));
                }
                configs.push(ProviderOperationsConfigEntry {
                    provider_id,
                    kind: kind_name,
                    enabled,
                    max_payload_bytes,
                    timeout_seconds,
                    created_at_ns,
                    updated_at_ns,
                });
            }
            ProviderOperationsSummaryRow::ProviderRequest {
                provider_id,
                request_idempotency_key,
                operation,
                payload_digest,
                payload_bytes,
                state,
                reconciliation_result,
                human_disposition,
                retry_decision,
                human_review_disposition,
                reviewed_at_ns,
                recorded_at_ns,
                observed_at_ns,
            } => {
                if !matches!(operation.as_str(), "deliver" | "query")
                    || !matches!(retry_decision.as_str(), "retry" | "no_retry" | "human")
                    || !matches!(
                        state.as_str(),
                        "confirmed"
                            | "retryable_failure"
                            | "permanent_failure"
                            | "poisoned"
                            | "requires_human"
                            | "unknown"
                    )
                    || !matches!(
                        reconciliation_result.as_str(),
                        "not_required"
                            | "confirmed"
                            | "not_found"
                            | "conflict"
                            | "unknown"
                            | "requires_human"
                            | "rejected"
                    )
                    || !matches!(
                        human_disposition.as_str(),
                        "not_required"
                            | "pending_review"
                            | "required"
                            | "approved_replay"
                            | "rejected"
                            | "discarded"
                            | "human_intervention"
                    )
                {
                    return Err(AnalyticsCanisterError::InvalidInput(
                        "invalid provider summary request state".to_owned(),
                    ));
                }
                if let Some(disposition) = human_review_disposition.as_deref() {
                    if !matches!(
                        disposition,
                        "not_required"
                            | "pending_review"
                            | "required"
                            | "approved_replay"
                            | "rejected"
                            | "discarded"
                            | "human_intervention"
                    ) {
                        return Err(AnalyticsCanisterError::InvalidInput(
                            "invalid provider summary review disposition".to_owned(),
                        ));
                    }
                }
                requests.push(ProviderOperationsRequestEntry {
                    provider_id,
                    request_idempotency_key,
                    operation,
                    payload_digest,
                    payload_bytes,
                    state,
                    reconciliation_result,
                    human_disposition,
                    retry_decision,
                    human_review_disposition,
                    reviewed_at_ns,
                    recorded_at_ns,
                    observed_at_ns,
                });
            }
        }
    }
    let digests = kokonut_analytics::provider_operations_summary_digests(
        &input.organization_id,
        &input.location_id,
        &configs,
        &requests,
    );
    let payload_digest = checked_digest(&digests.payload_digest, "payload_digest")?;
    let source_digest = checked_digest(&digests.source_digest, "source_digest")?;
    if PROJECTIONS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    let projection = Projection::new(
        summary_projection_key,
        input.organization_id.clone(),
        Some(input.location_id.clone()),
        ProjectionKind::ProviderOperationsSummary,
        input.visibility.unwrap_or(ProjectionVisibility::Private),
        source_digest,
        payload_digest,
        input.public_summary.clone(),
        input.public_consent.unwrap_or(false),
        caller.to_text(),
        api::time(),
    )
    .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    let receipt = ProviderOperationsSummaryReceipt {
        input,
        result: projection.clone(),
    };
    let bytes = encode_record(&projection)?;
    let receipt_bytes = encode_record(&receipt)?;
    PROJECTIONS.with(|records| {
        records.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "analytics_provider_operations_summary_created",
        &format!(
            "projection:{}:{}",
            projection.organization_id, projection.projection_key
        ),
        api::time(),
    )?;
    Ok(projection)
}

#[update]
async fn analytics_list_projections(
    organization_id: String,
    location_id: String,
    after_projection_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<Projection>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_projection_key
        .map(|key| checked_id(&key, "after_projection_key"))
        .transpose()?
        .map(|key| projection_key(&organization_id, &key));
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let prefix = format!("projection:{organization_id}:");
    PROJECTIONS.with(|records| {
        let records = records.borrow();
        list_records_filtered(
            &records,
            &prefix,
            after_key,
            limit,
            |record: &Projection| {
                record.location_id.as_deref() == Some(location_id.as_str())
                    || record.location_id.is_none()
            },
        )
    })
}

#[update]
async fn analytics_get_projection(
    organization_id: String,
    location_id: String,
    projection_key: String,
) -> ApiResult<Projection> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let location_id = checked_id(&location_id, "location_id")?;
    let projection_key = checked_id(&projection_key, "projection_key")?;
    let projection = load_projection(&organization_id, &projection_key)?;
    authorize_projection(
        &organization_id,
        projection.location_id.as_deref(),
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    if let Some(projection_location) = projection.location_id.as_deref() {
        if projection_location != location_id.as_str() {
            return Err(AnalyticsCanisterError::NotFound);
        }
    }
    Ok(projection)
}

#[update]
async fn analytics_verify_projection(
    input: ProjectionTransitionInput,
    idempotency_key: String,
) -> ApiResult<Projection> {
    transition_projection(input, idempotency_key, "verify").await
}

#[update]
async fn analytics_reject_projection(
    input: ProjectionTransitionInput,
    idempotency_key: String,
) -> ApiResult<Projection> {
    transition_projection(input, idempotency_key, "reject").await
}

#[update]
async fn analytics_publish_projection(
    input: ProjectionTransitionInput,
    idempotency_key: String,
) -> ApiResult<Projection> {
    transition_projection(input, idempotency_key, "publish").await
}

async fn transition_projection(
    input: ProjectionTransitionInput,
    idempotency_key: String,
    action: &'static str,
) -> ApiResult<Projection> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ProjectionTransitionInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        projection_key: checked_id(&input.projection_key, "projection_key")?,
        reason: input.reason.trim().to_owned(),
    };
    let mut projection = load_projection(&input.organization_id, &input.projection_key)?;
    authorize_projection(
        &input.organization_id,
        projection.location_id.as_deref(),
        caller,
        Capability::ReviewGovernance,
    )
    .await?;
    let operation = match action {
        "verify" => "analytics_verify_projection",
        "reject" => "analytics_reject_projection",
        _ => "analytics_publish_projection",
    };
    let receipt_key = receipt_key(operation, caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ProjectionTransitionReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let reviewer = caller.to_text();
    match action {
        "verify" => projection.verify(&reviewer, &input.reason, api::time()),
        "reject" => projection.reject(&reviewer, &input.reason, api::time()),
        _ => projection.publish(&reviewer, &input.reason, api::time()),
    }
    .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    let receipt = ProjectionTransitionReceipt {
        input,
        result: projection.clone(),
    };
    let bytes = encode_record(&projection)?;
    let receipt_bytes = encode_record(&receipt)?;
    PROJECTIONS.with(|records| {
        records.borrow_mut().insert(
            projection_key(&projection.organization_id, &projection.projection_key),
            StableBytes(bytes),
        );
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    let audit_action = match action {
        "verify" => "analytics_projection_verified",
        "reject" => "analytics_projection_rejected",
        _ => "analytics_projection_published",
    };
    record_audit(
        caller,
        audit_action,
        &format!(
            "projection:{}:{}:{action}",
            projection.organization_id, projection.projection_key
        ),
        api::time(),
    )?;
    Ok(projection)
}

#[update]
async fn analytics_retract_projection(
    input: ProjectionTransitionInput,
    idempotency_key: String,
) -> ApiResult<Projection> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ProjectionTransitionInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        projection_key: checked_id(&input.projection_key, "projection_key")?,
        reason: input.reason.trim().to_owned(),
    };
    let authorization_projection = load_projection(&input.organization_id, &input.projection_key)?;
    authorize_projection(
        &input.organization_id,
        authorization_projection.location_id.as_deref(),
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    // The authorization call is an await point. Reload after it returns so a
    // concurrent transition/retraction cannot be overwritten from stale state.
    let mut projection = load_projection(&input.organization_id, &input.projection_key)?;
    if !projection.kind.is_summary() {
        return Err(AnalyticsCanisterError::InvalidInput(
            "retract is limited to summary projections".to_owned(),
        ));
    }
    let receipt_key = receipt_key("analytics_retract_projection", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ProjectionTransitionReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    projection
        .retract(&caller.to_text(), &input.reason, api::time())
        .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    let receipt = ProjectionTransitionReceipt {
        input,
        result: projection.clone(),
    };
    let bytes = encode_record(&projection)?;
    let receipt_bytes = encode_record(&receipt)?;
    PROJECTIONS.with(|records| {
        records.borrow_mut().insert(
            projection_key(&projection.organization_id, &projection.projection_key),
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
        "analytics_projection_retracted",
        &format!(
            "projection:{}:{}:retract",
            projection.organization_id, projection.projection_key
        ),
        api::time(),
    )?;
    Ok(projection)
}

#[query]
fn analytics_public_projection(
    organization_id: String,
    projection_key_value: String,
) -> Option<PublicProjection> {
    let key = projection_key_value.trim();
    let organization_id = organization_id.trim();
    if key.is_empty() || organization_id.is_empty() {
        return None;
    }
    let bytes =
        PROJECTIONS.with(|records| records.borrow().get(&projection_key(organization_id, key)))?;
    let projection: Projection = decode_current(&bytes.0).ok()?;
    projection.public_projection()
}

#[update]
async fn analytics_create_snapshot(
    input: SnapshotInput,
    idempotency_key: String,
) -> ApiResult<ReportSnapshot> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = SnapshotInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        snapshot_key: checked_id(&input.snapshot_key, "snapshot_key")?,
        projection_key: checked_id(&input.projection_key, "projection_key")?,
        report_digest: checked_digest(&input.report_digest, "report_digest")?,
    };
    let projection = load_projection(&input.organization_id, &input.projection_key)?;
    authorize_projection(
        &input.organization_id,
        projection.location_id.as_deref(),
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key("analytics_create_snapshot", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: SnapshotReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = snapshot_key(&input.organization_id, &input.snapshot_key);
    if SNAPSHOTS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    if matches!(
        projection.kind,
        ProjectionKind::TrueCostStatementSummary
            | ProjectionKind::VerifiedMetricValuesSummary
            | ProjectionKind::HarvestLossSummary
            | ProjectionKind::TraceabilityBatchCertificateSummary
            | ProjectionKind::FormsCapitalSummary
            | ProjectionKind::WorkflowOutboxSummary
            | ProjectionKind::ProviderOperationsSummary
    ) && input.report_digest != projection.payload_digest
    {
        return Err(AnalyticsCanisterError::InvalidInput(
            "summary report_digest must equal payload_digest".to_owned(),
        ));
    }
    let snapshot = ReportSnapshot {
        snapshot_key: input.snapshot_key.clone(),
        projection_key: input.projection_key.clone(),
        source_digest: projection.source_digest.clone(),
        payload_digest: projection.payload_digest.clone(),
        report_digest: input.report_digest.clone(),
        created_at_ns: api::time(),
    }
    .checked()
    .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    if !snapshot.matches(&projection) {
        return Err(AnalyticsCanisterError::InvalidInput(
            "snapshot does not match projection".to_owned(),
        ));
    }
    let receipt = SnapshotReceipt {
        input,
        result: snapshot.clone(),
    };
    let bytes = encode_record(&snapshot)?;
    let receipt_bytes = encode_record(&receipt)?;
    SNAPSHOTS.with(|records| {
        records.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "analytics_snapshot_created",
        &format!(
            "snapshot:{}:{}",
            projection.organization_id, snapshot.snapshot_key
        ),
        api::time(),
    )?;
    Ok(snapshot)
}

#[update]
async fn analytics_list_snapshots(
    organization_id: String,
    projection_key: String,
    after_snapshot_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<ReportSnapshot>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let projection_key = checked_id(&projection_key, "projection_key")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_snapshot_key
        .map(|key| checked_id(&key, "after_snapshot_key"))
        .transpose()?
        .map(|key| snapshot_key(&organization_id, &key));
    let projection = load_projection(&organization_id, &projection_key)?;
    authorize_projection(
        &organization_id,
        projection.location_id.as_deref(),
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let prefix = format!("snapshot:{organization_id}:");
    SNAPSHOTS.with(|records| {
        let records = records.borrow();
        list_records_filtered(
            &records,
            &prefix,
            after_key,
            limit,
            |record: &ReportSnapshot| record.projection_key == projection_key,
        )
    })
}

#[update]
async fn analytics_create_export_manifest(
    input: ExportManifestInput,
    idempotency_key: String,
) -> ApiResult<ExportManifest> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(&idempotency_key)?;
    let input = ExportManifestInput {
        organization_id: checked_id(&input.organization_id, "organization_id")?,
        manifest_key: checked_id(&input.manifest_key, "manifest_key")?,
        projection_key: checked_id(&input.projection_key, "projection_key")?,
        format: input.format,
        content_digest: checked_digest(&input.content_digest, "content_digest")?,
        record_count: input.record_count,
    };
    let projection = load_projection(&input.organization_id, &input.projection_key)?;
    authorize_projection(
        &input.organization_id,
        projection.location_id.as_deref(),
        caller,
        Capability::ManageGovernance,
    )
    .await?;
    let receipt_key = receipt_key("analytics_create_export", caller, &idempotency_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: ExportReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(AnalyticsCanisterError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let key = export_key(&input.organization_id, &input.manifest_key);
    if EXPORTS.with(|records| records.borrow().contains_key(&key)) {
        return Err(AnalyticsCanisterError::AlreadyExists);
    }
    if matches!(
        projection.kind,
        ProjectionKind::TrueCostStatementSummary
            | ProjectionKind::VerifiedMetricValuesSummary
            | ProjectionKind::HarvestLossSummary
            | ProjectionKind::TraceabilityBatchCertificateSummary
            | ProjectionKind::FormsCapitalSummary
            | ProjectionKind::WorkflowOutboxSummary
            | ProjectionKind::ProviderOperationsSummary
    ) && (input.format != ExportFormat::Json || input.record_count != 1)
    {
        return Err(AnalyticsCanisterError::InvalidInput(
            "summary export manifest must be Json with record_count 1".to_owned(),
        ));
    }
    let manifest = ExportManifest {
        manifest_key: input.manifest_key.clone(),
        projection_key: input.projection_key.clone(),
        format: input.format,
        content_digest: input.content_digest.clone(),
        record_count: input.record_count,
        status: ExportStatus::Ready,
        created_by: caller.to_text(),
        created_at_ns: api::time(),
    }
    .checked()
    .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    manifest
        .verify_against(&projection)
        .map_err(|error| AnalyticsCanisterError::InvalidInput(error.message()))?;
    let receipt = ExportReceipt {
        input,
        result: manifest.clone(),
    };
    let bytes = encode_record(&manifest)?;
    let receipt_bytes = encode_record(&receipt)?;
    EXPORTS.with(|records| {
        records.borrow_mut().insert(key, StableBytes(bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    record_audit(
        caller,
        "analytics_export_manifest_created",
        &format!(
            "export:{}:{}",
            projection.organization_id, manifest.manifest_key
        ),
        api::time(),
    )?;
    Ok(manifest)
}

#[update]
async fn analytics_list_export_manifests(
    organization_id: String,
    projection_key: String,
    after_manifest_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<Vec<ExportManifest>> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&organization_id, "organization_id")?;
    let projection_key = checked_id(&projection_key, "projection_key")?;
    let limit = resolve_page_limit(limit)?;
    let after_key = after_manifest_key
        .map(|key| checked_id(&key, "after_manifest_key"))
        .transpose()?
        .map(|key| export_key(&organization_id, &key));
    let projection = load_projection(&organization_id, &projection_key)?;
    authorize_projection(
        &organization_id,
        projection.location_id.as_deref(),
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let prefix = format!("export:{organization_id}:");
    EXPORTS.with(|records| {
        let records = records.borrow();
        list_records_filtered(
            &records,
            &prefix,
            after_key,
            limit,
            |record: &ExportManifest| record.projection_key == projection_key,
        )
    })
}

#[update]
async fn analytics_reconcile(input: ReconcileInput) -> ApiResult<ReconciliationResult> {
    let caller = authenticated_caller()?;
    let organization_id = checked_id(&input.organization_id, "organization_id")?;
    let location_id = checked_id(&input.location_id, "location_id")?;
    let limit = resolve_page_limit(input.limit)?;
    if input.source.len() > limit {
        return Err(AnalyticsCanisterError::InvalidInput(
            "source set exceeds the requested page limit".to_owned(),
        ));
    }
    let mut source = Vec::with_capacity(input.source.len());
    for entry in input.source {
        source.push((
            checked_id(&entry.projection_key, "projection_key")?,
            checked_digest(&entry.source_digest, "source_digest")?,
        ));
    }
    let after_key = input
        .after_projection_key
        .map(|key| checked_id(&key, "after_projection_key"))
        .transpose()?
        .map(|key| projection_key(&organization_id, &key));
    authorize(
        &organization_id,
        &location_id,
        caller,
        Capability::ReadGovernance,
    )
    .await?;
    let prefix = format!("projection:{organization_id}:");
    let projections = PROJECTIONS.with(|records| {
        let records = records.borrow();
        list_records_filtered(
            &records,
            &prefix,
            after_key,
            limit,
            |record: &Projection| record.location_id.as_deref() == Some(location_id.as_str()),
        )
    })?;
    let next_after_projection_key = projections
        .last()
        .map(|projection| projection.projection_key.clone());
    let report = kokonut_analytics::reconcile(&source, &projections);
    Ok(ReconciliationResult {
        organization_id,
        location_id,
        report,
        next_after_projection_key,
        scanned: projections.len() as u32,
    })
}

#[query]
fn analytics_list_audit(
    after_sequence: Option<u64>,
    limit: Option<u16>,
) -> ApiResult<AnalyticsAuditPage> {
    let _ = analytics_controller()?;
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
        .map(|bytes| decode::<AnalyticsAuditEntry>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_sequence = if has_more {
        entries.last().map(|entry| entry.sequence)
    } else {
        None
    };
    Ok(AnalyticsAuditPage {
        entries,
        next_after_sequence,
        scanned,
    })
}

#[cfg(test)]
mod legacy_summary_receipt_tests {
    use super::*;
    use serde::{de::DeserializeOwned, Serialize};

    #[derive(CandidType, Serialize)]
    struct LegacyTrueCostStatementSummaryInput {
        organization_id: String,
        location_id: String,
        period_start_ns: Option<u64>,
        period_end_ns: Option<u64>,
    }

    #[derive(CandidType, Serialize)]
    struct LegacyMetricValuesSummaryInput {
        organization_id: String,
        location_id: String,
        period_start_ns: Option<u64>,
        period_end_ns: Option<u64>,
    }

    #[derive(CandidType, Serialize)]
    struct LegacyHarvestLossSummaryInput {
        organization_id: String,
        location_id: String,
        harvest_date_from: Option<String>,
        harvest_date_to: Option<String>,
    }

    #[derive(CandidType, Serialize)]
    struct LegacyTraceabilitySummaryInput {
        organization_id: String,
        location_id: String,
        harvest_date_from: Option<String>,
        harvest_date_to: Option<String>,
    }

    #[derive(CandidType, Serialize)]
    struct LegacyFormsCapitalSummaryInput {
        organization_id: String,
        location_id: String,
    }

    #[derive(CandidType, Serialize)]
    struct LegacyWorkflowOutboxSummaryInput {
        organization_id: String,
    }

    #[derive(CandidType, Serialize)]
    struct LegacyProviderOperationsSummaryInput {
        organization_id: String,
        location_id: String,
    }

    #[derive(CandidType, Serialize)]
    struct LegacyTrueCostStatementSummaryReceipt {
        input: LegacyTrueCostStatementSummaryInput,
        result: Projection,
    }

    fn decode_legacy<T: Serialize, U: DeserializeOwned>(legacy: &T) -> U {
        let bytes = encode_record(legacy).expect("legacy receipt encodes");
        decode(&bytes).expect("legacy receipt decodes with visibility defaults")
    }

    fn sample_projection(kind: ProjectionKind) -> Projection {
        Projection::new(
            "legacy-key".to_owned(),
            "org-legacy".to_owned(),
            Some("loc-legacy".to_owned()),
            kind,
            ProjectionVisibility::Private,
            "a".repeat(64),
            "b".repeat(64),
            None,
            false,
            "owner".to_owned(),
            1,
        )
        .expect("sample projection is valid")
    }

    #[test]
    fn legacy_summary_receipts_decode_with_private_defaults() {
        let true_cost: TrueCostStatementSummaryInput =
            decode_legacy(&LegacyTrueCostStatementSummaryInput {
                organization_id: "org-legacy".to_owned(),
                location_id: "loc-legacy".to_owned(),
                period_start_ns: Some(1),
                period_end_ns: Some(2),
            });
        assert_eq!(true_cost.visibility, None);
        assert_eq!(true_cost.public_summary, None);
        assert_eq!(true_cost.public_consent, None);

        let metric_values: MetricValuesSummaryInput =
            decode_legacy(&LegacyMetricValuesSummaryInput {
                organization_id: "org-legacy".to_owned(),
                location_id: "loc-legacy".to_owned(),
                period_start_ns: None,
                period_end_ns: None,
            });
        assert_eq!(metric_values.visibility, None);
        assert_eq!(metric_values.public_summary, None);
        assert_eq!(metric_values.public_consent, None);

        let harvest_loss: HarvestLossSummaryInput = decode_legacy(&LegacyHarvestLossSummaryInput {
            organization_id: "org-legacy".to_owned(),
            location_id: "loc-legacy".to_owned(),
            harvest_date_from: None,
            harvest_date_to: None,
        });
        assert_eq!(harvest_loss.visibility, None);
        assert_eq!(harvest_loss.public_summary, None);
        assert_eq!(harvest_loss.public_consent, None);

        let traceability: TraceabilitySummaryInput =
            decode_legacy(&LegacyTraceabilitySummaryInput {
                organization_id: "org-legacy".to_owned(),
                location_id: "loc-legacy".to_owned(),
                harvest_date_from: Some("2026-01-01".to_owned()),
                harvest_date_to: None,
            });
        assert_eq!(traceability.visibility, None);
        assert_eq!(traceability.public_summary, None);
        assert_eq!(traceability.public_consent, None);

        let forms_capital: FormsCapitalSummaryInput =
            decode_legacy(&LegacyFormsCapitalSummaryInput {
                organization_id: "org-legacy".to_owned(),
                location_id: "loc-legacy".to_owned(),
            });
        assert_eq!(forms_capital.visibility, None);
        assert_eq!(forms_capital.public_summary, None);
        assert_eq!(forms_capital.public_consent, None);

        let workflow_outbox: WorkflowOutboxSummaryInput =
            decode_legacy(&LegacyWorkflowOutboxSummaryInput {
                organization_id: "org-legacy".to_owned(),
            });
        assert_eq!(workflow_outbox.visibility, None);
        assert_eq!(workflow_outbox.public_summary, None);
        assert_eq!(workflow_outbox.public_consent, None);

        let provider_operations: ProviderOperationsSummaryInput =
            decode_legacy(&LegacyProviderOperationsSummaryInput {
                organization_id: "org-legacy".to_owned(),
                location_id: "loc-legacy".to_owned(),
            });
        assert_eq!(provider_operations.visibility, None);
        assert_eq!(provider_operations.public_summary, None);
        assert_eq!(provider_operations.public_consent, None);

        let legacy_receipt = LegacyTrueCostStatementSummaryReceipt {
            input: LegacyTrueCostStatementSummaryInput {
                organization_id: "org-legacy".to_owned(),
                location_id: "loc-legacy".to_owned(),
                period_start_ns: Some(1),
                period_end_ns: Some(2),
            },
            result: sample_projection(ProjectionKind::TrueCostStatementSummary),
        };
        let decoded: TrueCostStatementSummaryReceipt = decode_legacy(&legacy_receipt);
        assert_eq!(decoded.input.visibility, None);
        assert_eq!(decoded.input.public_summary, None);
        assert_eq!(decoded.input.public_consent, None);
        assert_eq!(decoded.result, legacy_receipt.result);
    }

    #[test]
    fn legacy_summary_wire_requests_decode_with_defaults() {
        let true_cost: TrueCostStatementSummaryInput =
            legacy_wire_decode(LegacyTrueCostStatementSummaryInput {
                organization_id: "org-legacy".to_owned(),
                location_id: "loc-legacy".to_owned(),
                period_start_ns: Some(1),
                period_end_ns: Some(2),
            });
        assert_eq!(true_cost.visibility, None);
        assert_eq!(true_cost.public_summary, None);
        assert_eq!(true_cost.public_consent, None);

        let metric_values: MetricValuesSummaryInput =
            legacy_wire_decode(LegacyMetricValuesSummaryInput {
                organization_id: "org-legacy".to_owned(),
                location_id: "loc-legacy".to_owned(),
                period_start_ns: None,
                period_end_ns: None,
            });
        assert_eq!(metric_values.visibility, None);
        assert_eq!(metric_values.public_consent, None);

        let harvest_loss: HarvestLossSummaryInput =
            legacy_wire_decode(LegacyHarvestLossSummaryInput {
                organization_id: "org-legacy".to_owned(),
                location_id: "loc-legacy".to_owned(),
                harvest_date_from: None,
                harvest_date_to: None,
            });
        assert_eq!(harvest_loss.visibility, None);
        assert_eq!(harvest_loss.public_consent, None);

        let traceability: TraceabilitySummaryInput =
            legacy_wire_decode(LegacyTraceabilitySummaryInput {
                organization_id: "org-legacy".to_owned(),
                location_id: "loc-legacy".to_owned(),
                harvest_date_from: None,
                harvest_date_to: None,
            });
        assert_eq!(traceability.visibility, None);
        assert_eq!(traceability.public_consent, None);

        let forms_capital: FormsCapitalSummaryInput =
            legacy_wire_decode(LegacyFormsCapitalSummaryInput {
                organization_id: "org-legacy".to_owned(),
                location_id: "loc-legacy".to_owned(),
            });
        assert_eq!(forms_capital.visibility, None);
        assert_eq!(forms_capital.public_consent, None);

        let workflow_outbox: WorkflowOutboxSummaryInput =
            legacy_wire_decode(LegacyWorkflowOutboxSummaryInput {
                organization_id: "org-legacy".to_owned(),
            });
        assert_eq!(workflow_outbox.visibility, None);
        assert_eq!(workflow_outbox.public_consent, None);

        let provider_operations: ProviderOperationsSummaryInput =
            legacy_wire_decode(LegacyProviderOperationsSummaryInput {
                organization_id: "org-legacy".to_owned(),
                location_id: "loc-legacy".to_owned(),
            });
        assert_eq!(provider_operations.visibility, None);
        assert_eq!(provider_operations.public_consent, None);
    }

    fn legacy_wire_decode<T: CandidType, U: DeserializeOwned + CandidType>(legacy: T) -> U {
        let bytes = candid::encode_one(legacy).expect("legacy Candid request encodes");
        candid::decode_one(&bytes).expect("legacy Candid request decodes to expanded input")
    }
}
