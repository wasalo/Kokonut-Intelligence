//! Governed analytics projections, report snapshots + export manifests.
//!
//! Source PRD: `kokonut_analytics` read-optimized analytical projections and
//! certified public summaries; PostgreSQL/Kernel candidate remains legacy
//! migration source, not ICP truth. Public projections allowlisted; private
//! source evidence remains subject to consent and access policy. No arbitrary
//! SQL, no private source inference, no external provider, no production.
//! Rebuild + reconciliation + idempotency. No agent verify/publish/attest.

use candid::CandidType;
use kokonut_true_cost::{LedgerEntryStatus, TrueCostStatement};
pub use kokonut_true_cost::{TrueCostStatementSummaryEntry, TrueCostStatementSummarySnapshot};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum ProjectionVisibility {
    Private,
    Partner,
    Public,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum ProjectionStatus {
    Draft,
    Verified,
    Published,
    Rejected,
}
impl ProjectionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Verified => "verified",
            Self::Published => "published",
            Self::Rejected => "rejected",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum ProjectionKind {
    FarmSummary,
    MetricSummary,
    ImpactSummary,
    GovernanceSummary,
    PartnerReport,
    PrivateReport,
    ExportManifest,
    /// Phase 9 True cost statement summary (appended; never reorder).
    TrueCostStatementSummary,
    /// Phase 9 Metrics verified-values summary (appended; never reorder).
    VerifiedMetricValuesSummary,
    /// Phase 9 Harvest loss summary (appended; never reorder).
    HarvestLossSummary,
    /// Phase 9 Traceability batch/certificate summary (appended; never reorder).
    TraceabilityBatchCertificateSummary,
    /// Phase 9 Forms capital summary (appended; never reorder).
    FormsCapitalSummary,
    /// Phase 9 Workflow outbox summary (appended; never reorder).
    WorkflowOutboxSummary,
    /// Phase 9 Provider operations summary (appended; never reorder).
    ProviderOperationsSummary,
}
impl ProjectionKind {
    pub fn is_summary(self) -> bool {
        matches!(
            self,
            Self::TrueCostStatementSummary
                | Self::VerifiedMetricValuesSummary
                | Self::HarvestLossSummary
                | Self::TraceabilityBatchCertificateSummary
                | Self::FormsCapitalSummary
                | Self::WorkflowOutboxSummary
                | Self::ProviderOperationsSummary
        )
    }
}
pub const TRUE_COST_STATEMENT_SCOPE_SCHEMA: &str = "true_cost_statement_scope.v1";
pub const TRUE_COST_STATEMENT_PROJECTION_KEY_PREFIX: &str = "truecost-statement-v1:";

fn push_canonical_json_string(out: &mut String, value: &str) {
    out.push('"');
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0000}'..='\u{001f}' => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", character as u32);
            }
            other => out.push(other),
        }
    }
    out.push('"');
}

fn push_canonical_period(out: &mut String, value: Option<u64>) {
    match value {
        Some(value) => out.push_str(&value.to_string()),
        None => out.push_str("null"),
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

pub fn true_cost_statement_scope_json(
    organization_id: &str,
    location_id: &str,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, TRUE_COST_STATEMENT_SCOPE_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"period_start_ns\":");
    push_canonical_period(&mut out, period_start_ns);
    out.push_str(",\"period_end_ns\":");
    push_canonical_period(&mut out, period_end_ns);
    out.push('}');
    out
}

pub fn true_cost_statement_projection_key(
    organization_id: &str,
    location_id: &str,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
) -> String {
    let scope = true_cost_statement_scope_json(
        organization_id,
        location_id,
        period_start_ns,
        period_end_ns,
    );
    format!(
        "{TRUE_COST_STATEMENT_PROJECTION_KEY_PREFIX}{}",
        sha256_hex(scope.as_bytes())
    )
}

pub const TRUE_COST_STATEMENT_SOURCE_ENTRY_LIMIT: usize = 512;
pub const TRUE_COST_STATEMENT_SUMMARY_SCHEMA: &str = "true_cost_statement_summary.v1";
pub const TRUE_COST_STATEMENT_SOURCE_SCHEMA: &str = "true_cost_statement_source.v1";
pub const TRUE_COST_STATEMENT_SOURCE_METHOD: &str = "get_true_cost_statement";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrueCostStatementSummaryDigests {
    pub payload_digest: String,
    pub source_digest: String,
}

pub fn true_cost_statement_summary_payload_json(
    organization_id: &str,
    location_id: &str,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
    statement: &TrueCostStatement,
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, TRUE_COST_STATEMENT_SUMMARY_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"period_start_ns\":");
    push_canonical_period(&mut out, period_start_ns);
    out.push_str(",\"period_end_ns\":");
    push_canonical_period(&mut out, period_end_ns);
    out.push_str(",\"market_cost_cents\":\"");
    out.push_str(&statement.market_cost.0.to_string());
    out.push_str("\",\"market_revenue_cents\":\"");
    out.push_str(&statement.market_revenue.0.to_string());
    out.push_str("\",\"market_profit_cents\":\"");
    out.push_str(&statement.market_profit.0.to_string());
    out.push_str("\",\"hidden_costs_cents\":\"");
    out.push_str(&statement.hidden_costs.0.to_string());
    out.push_str("\",\"natural_capital_cents\":\"");
    out.push_str(&statement.natural_capital.0.to_string());
    out.push_str("\",\"social_capital_cents\":\"");
    out.push_str(&statement.social_capital.0.to_string());
    out.push_str("\",\"true_profit_cents\":\"");
    out.push_str(&statement.true_profit.0.to_string());
    out.push_str("\",\"source_entry_limit\":");
    out.push_str(&TRUE_COST_STATEMENT_SOURCE_ENTRY_LIMIT.to_string());
    out.push('}');
    out
}

pub fn true_cost_statement_source_json(
    organization_id: &str,
    location_id: &str,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
    entries: &[TrueCostStatementSummaryEntry],
) -> String {
    let mut included = entries
        .iter()
        .filter(|entry| {
            matches!(
                entry.status,
                LedgerEntryStatus::Verified | LedgerEntryStatus::Published
            )
        })
        .collect::<Vec<_>>();
    included.sort_by(|left, right| left.entry_key.as_bytes().cmp(right.entry_key.as_bytes()));
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, TRUE_COST_STATEMENT_SOURCE_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"period_start_ns\":");
    push_canonical_period(&mut out, period_start_ns);
    out.push_str(",\"period_end_ns\":");
    push_canonical_period(&mut out, period_end_ns);
    out.push_str(",\"source_method\":");
    push_canonical_json_string(&mut out, TRUE_COST_STATEMENT_SOURCE_METHOD);
    out.push_str(",\"source_entry_limit\":");
    out.push_str(&TRUE_COST_STATEMENT_SOURCE_ENTRY_LIMIT.to_string());
    out.push_str(",\"entries\":[");
    for (index, entry) in included.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        let status = match entry.status {
            LedgerEntryStatus::Published => "published",
            _ => "verified",
        };
        out.push_str("{\"entry_key\":");
        push_canonical_json_string(&mut out, &entry.entry_key);
        out.push_str(",\"kind\":");
        push_canonical_json_string(&mut out, entry.kind.as_str());
        out.push_str(",\"amount_cents\":\"");
        out.push_str(&entry.amount_cents.to_string());
        out.push_str("\",\"location_id\":");
        push_canonical_json_string(&mut out, &entry.location_id);
        out.push_str(",\"period_start_ns\":");
        out.push_str(&entry.period_start_ns.to_string());
        out.push_str(",\"period_end_ns\":");
        out.push_str(&entry.period_end_ns.to_string());
        out.push_str(",\"status\":");
        push_canonical_json_string(&mut out, status);
        out.push('}');
    }
    out.push_str("]}");
    out
}

pub fn true_cost_statement_summary_digests(
    organization_id: &str,
    location_id: &str,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
    snapshot: &TrueCostStatementSummarySnapshot,
) -> TrueCostStatementSummaryDigests {
    let payload = true_cost_statement_summary_payload_json(
        organization_id,
        location_id,
        period_start_ns,
        period_end_ns,
        &snapshot.statement,
    );
    let source = true_cost_statement_source_json(
        organization_id,
        location_id,
        period_start_ns,
        period_end_ns,
        &snapshot.entries,
    );
    TrueCostStatementSummaryDigests {
        payload_digest: sha256_hex(payload.as_bytes()),
        source_digest: sha256_hex(source.as_bytes()),
    }
}

pub const METRIC_VALUES_SUMMARY_SCOPE_SCHEMA: &str = "metrics_summary_scope.v1";
pub const METRIC_VALUES_SUMMARY_PROJECTION_KEY_PREFIX: &str = "metrics-summary-v1:";
pub const METRIC_VALUES_SUMMARY_SCHEMA: &str = "metrics_summary.v1";
pub const METRIC_VALUES_SUMMARY_SOURCE_SCHEMA: &str = "metrics_summary_source.v1";
pub const METRIC_VALUES_SUMMARY_SOURCE_METHOD: &str = "analytics_metric_values_summary";
pub const METRIC_VALUES_SUMMARY_SOURCE_ENTRY_LIMIT: usize = 512;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetricValuesSummaryEntry {
    pub value_id: String,
    pub metric_key: String,
    pub formula_version: u32,
    pub value: Option<i64>,
    pub unit: String,
    pub scale: u8,
    pub period_start_ns: Option<u64>,
    pub period_end_ns: Option<u64>,
    pub input_digest: String,
}

pub fn metric_values_summary_scope_json(
    organization_id: &str,
    location_id: &str,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, METRIC_VALUES_SUMMARY_SCOPE_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"period_start_ns\":");
    push_canonical_period(&mut out, period_start_ns);
    out.push_str(",\"period_end_ns\":");
    push_canonical_period(&mut out, period_end_ns);
    out.push('}');
    out
}

pub fn metric_values_summary_projection_key(
    organization_id: &str,
    location_id: &str,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
) -> String {
    let scope = metric_values_summary_scope_json(
        organization_id,
        location_id,
        period_start_ns,
        period_end_ns,
    );
    format!(
        "{METRIC_VALUES_SUMMARY_PROJECTION_KEY_PREFIX}{}",
        sha256_hex(scope.as_bytes())
    )
}

fn push_metric_values_summary_entry(out: &mut String, entry: &MetricValuesSummaryEntry) {
    out.push_str("{\"value_id\":");
    push_canonical_json_string(out, &entry.value_id);
    out.push_str(",\"metric_key\":");
    push_canonical_json_string(out, &entry.metric_key);
    out.push_str(",\"formula_version\":");
    out.push_str(&entry.formula_version.to_string());
    out.push_str(",\"value\":");
    match entry.value {
        Some(value) => {
            out.push('"');
            out.push_str(&value.to_string());
            out.push('"');
        }
        None => out.push_str("null"),
    }
    out.push_str(",\"unit\":");
    push_canonical_json_string(out, &entry.unit);
    out.push_str(",\"scale\":");
    out.push_str(&entry.scale.to_string());
    out.push_str(",\"period_start_ns\":");
    push_canonical_period(out, entry.period_start_ns);
    out.push_str(",\"period_end_ns\":");
    push_canonical_period(out, entry.period_end_ns);
    out.push_str(",\"input_digest\":");
    push_canonical_json_string(out, &entry.input_digest);
    out.push_str(",\"status\":\"verified\"}");
}

fn push_metric_values_summary_entries(out: &mut String, entries: &[MetricValuesSummaryEntry]) {
    let mut sorted = entries.iter().collect::<Vec<_>>();
    sorted.sort_by(|left, right| left.value_id.as_bytes().cmp(right.value_id.as_bytes()));
    out.push('[');
    for (index, entry) in sorted.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_metric_values_summary_entry(out, entry);
    }
    out.push(']');
}

pub fn metric_values_summary_payload_json(
    organization_id: &str,
    location_id: &str,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
    entries: &[MetricValuesSummaryEntry],
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, METRIC_VALUES_SUMMARY_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"period_start_ns\":");
    push_canonical_period(&mut out, period_start_ns);
    out.push_str(",\"period_end_ns\":");
    push_canonical_period(&mut out, period_end_ns);
    out.push_str(",\"source_entry_limit\":");
    out.push_str(&METRIC_VALUES_SUMMARY_SOURCE_ENTRY_LIMIT.to_string());
    out.push_str(",\"entries\":");
    push_metric_values_summary_entries(&mut out, entries);
    out.push('}');
    out
}

pub fn metric_values_summary_source_json(
    organization_id: &str,
    location_id: &str,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
    entries: &[MetricValuesSummaryEntry],
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, METRIC_VALUES_SUMMARY_SOURCE_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"period_start_ns\":");
    push_canonical_period(&mut out, period_start_ns);
    out.push_str(",\"period_end_ns\":");
    push_canonical_period(&mut out, period_end_ns);
    out.push_str(",\"source_method\":");
    push_canonical_json_string(&mut out, METRIC_VALUES_SUMMARY_SOURCE_METHOD);
    out.push_str(",\"source_entry_limit\":");
    out.push_str(&METRIC_VALUES_SUMMARY_SOURCE_ENTRY_LIMIT.to_string());
    out.push_str(",\"entries\":");
    push_metric_values_summary_entries(&mut out, entries);
    out.push('}');
    out
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetricValuesSummaryDigests {
    pub payload_digest: String,
    pub source_digest: String,
}

pub fn metric_values_summary_digests(
    organization_id: &str,
    location_id: &str,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
    entries: &[MetricValuesSummaryEntry],
) -> MetricValuesSummaryDigests {
    let payload = metric_values_summary_payload_json(
        organization_id,
        location_id,
        period_start_ns,
        period_end_ns,
        entries,
    );
    let source = metric_values_summary_source_json(
        organization_id,
        location_id,
        period_start_ns,
        period_end_ns,
        entries,
    );
    MetricValuesSummaryDigests {
        payload_digest: sha256_hex(payload.as_bytes()),
        source_digest: sha256_hex(source.as_bytes()),
    }
}

fn metric_summary_parse_error() -> AnalyticsError {
    AnalyticsError::InvalidInput("invalid metric summary source row".to_owned())
}

pub const HARVEST_LOSS_SUMMARY_SCOPE_SCHEMA: &str = "harvest_loss_summary_scope.v1";
pub const HARVEST_LOSS_SUMMARY_PROJECTION_KEY_PREFIX: &str = "harvest-loss-summary-v1:";
pub const HARVEST_LOSS_SUMMARY_SCHEMA: &str = "harvest_loss_summary.v1";
pub const HARVEST_LOSS_SUMMARY_SOURCE_SCHEMA: &str = "harvest_loss_summary_source.v1";
pub const HARVEST_LOSS_SUMMARY_SOURCE_METHOD: &str = "analytics_harvest_loss_summary";
pub const HARVEST_LOSS_SUMMARY_SOURCE_ENTRY_LIMIT: usize = 512;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestLossSummaryEntry {
    pub harvest_key: String,
    pub harvest_date: String,
    pub quantity: u64,
    pub unit: String,
    pub loss_quantity: Option<u64>,
    pub loss_estimated_value_hundredths: Option<u64>,
    pub loss_unit: Option<String>,
    pub status: String,
}

fn push_canonical_optional_string(out: &mut String, value: Option<&str>) {
    match value {
        Some(value) => push_canonical_json_string(out, value),
        None => out.push_str("null"),
    }
}

pub fn harvest_loss_summary_scope_json(
    organization_id: &str,
    location_id: &str,
    harvest_date_from: Option<&str>,
    harvest_date_to: Option<&str>,
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, HARVEST_LOSS_SUMMARY_SCOPE_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"harvest_date_from\":");
    push_canonical_optional_string(&mut out, harvest_date_from);
    out.push_str(",\"harvest_date_to\":");
    push_canonical_optional_string(&mut out, harvest_date_to);
    out.push('}');
    out
}

pub fn harvest_loss_summary_projection_key(
    organization_id: &str,
    location_id: &str,
    harvest_date_from: Option<&str>,
    harvest_date_to: Option<&str>,
) -> String {
    let scope = harvest_loss_summary_scope_json(
        organization_id,
        location_id,
        harvest_date_from,
        harvest_date_to,
    );
    format!(
        "{HARVEST_LOSS_SUMMARY_PROJECTION_KEY_PREFIX}{}",
        sha256_hex(scope.as_bytes())
    )
}

fn push_harvest_loss_summary_entry(out: &mut String, entry: &HarvestLossSummaryEntry) {
    out.push_str("{\"harvest_key\":");
    push_canonical_json_string(out, &entry.harvest_key);
    out.push_str(",\"harvest_date\":");
    push_canonical_json_string(out, &entry.harvest_date);
    out.push_str(",\"quantity\":\"");
    out.push_str(&entry.quantity.to_string());
    out.push_str("\",\"unit\":");
    push_canonical_json_string(out, &entry.unit);
    out.push_str(",\"loss_quantity\":");
    match entry.loss_quantity {
        Some(value) => {
            out.push('"');
            out.push_str(&value.to_string());
            out.push('"');
        }
        None => out.push_str("null"),
    }
    out.push_str(",\"loss_estimated_value_hundredths\":");
    match entry.loss_estimated_value_hundredths {
        Some(value) => {
            out.push('"');
            out.push_str(&value.to_string());
            out.push('"');
        }
        None => out.push_str("null"),
    }
    out.push_str(",\"loss_unit\":");
    push_canonical_optional_string(out, entry.loss_unit.as_deref());
    out.push_str(",\"status\":");
    push_canonical_json_string(out, &entry.status);
    out.push('}');
}

fn push_harvest_loss_summary_entries(out: &mut String, entries: &[HarvestLossSummaryEntry]) {
    let mut sorted = entries.iter().collect::<Vec<_>>();
    sorted.sort_by(|left, right| {
        left.harvest_key
            .as_bytes()
            .cmp(right.harvest_key.as_bytes())
    });
    out.push('[');
    for (index, entry) in sorted.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_harvest_loss_summary_entry(out, entry);
    }
    out.push(']');
}

pub fn harvest_loss_summary_payload_json(
    organization_id: &str,
    location_id: &str,
    harvest_date_from: Option<&str>,
    harvest_date_to: Option<&str>,
    entries: &[HarvestLossSummaryEntry],
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, HARVEST_LOSS_SUMMARY_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"harvest_date_from\":");
    push_canonical_optional_string(&mut out, harvest_date_from);
    out.push_str(",\"harvest_date_to\":");
    push_canonical_optional_string(&mut out, harvest_date_to);
    out.push_str(",\"source_entry_limit\":");
    out.push_str(&HARVEST_LOSS_SUMMARY_SOURCE_ENTRY_LIMIT.to_string());
    out.push_str(",\"entries\":");
    push_harvest_loss_summary_entries(&mut out, entries);
    out.push('}');
    out
}

pub fn harvest_loss_summary_source_json(
    organization_id: &str,
    location_id: &str,
    harvest_date_from: Option<&str>,
    harvest_date_to: Option<&str>,
    entries: &[HarvestLossSummaryEntry],
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, HARVEST_LOSS_SUMMARY_SOURCE_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"harvest_date_from\":");
    push_canonical_optional_string(&mut out, harvest_date_from);
    out.push_str(",\"harvest_date_to\":");
    push_canonical_optional_string(&mut out, harvest_date_to);
    out.push_str(",\"source_method\":");
    push_canonical_json_string(&mut out, HARVEST_LOSS_SUMMARY_SOURCE_METHOD);
    out.push_str(",\"source_entry_limit\":");
    out.push_str(&HARVEST_LOSS_SUMMARY_SOURCE_ENTRY_LIMIT.to_string());
    out.push_str(",\"entries\":");
    push_harvest_loss_summary_entries(&mut out, entries);
    out.push('}');
    out
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestLossSummaryDigests {
    pub payload_digest: String,
    pub source_digest: String,
}

pub fn harvest_loss_summary_digests(
    organization_id: &str,
    location_id: &str,
    harvest_date_from: Option<&str>,
    harvest_date_to: Option<&str>,
    entries: &[HarvestLossSummaryEntry],
) -> HarvestLossSummaryDigests {
    let payload = harvest_loss_summary_payload_json(
        organization_id,
        location_id,
        harvest_date_from,
        harvest_date_to,
        entries,
    );
    let source = harvest_loss_summary_source_json(
        organization_id,
        location_id,
        harvest_date_from,
        harvest_date_to,
        entries,
    );
    HarvestLossSummaryDigests {
        payload_digest: sha256_hex(payload.as_bytes()),
        source_digest: sha256_hex(source.as_bytes()),
    }
}

fn harvest_summary_parse_error() -> AnalyticsError {
    AnalyticsError::InvalidInput("invalid harvest loss summary source row".to_owned())
}

fn valid_harvest_calendar_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if !bytes
        .iter()
        .enumerate()
        .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
    {
        return false;
    }
    let Ok(year) = value[0..4].parse::<u32>() else {
        return false;
    };
    let Ok(month) = value[5..7].parse::<u32>() else {
        return false;
    };
    let Ok(day) = value[8..10].parse::<u32>() else {
        return false;
    };
    if year == 0 || !(1..=12).contains(&month) || day == 0 {
        return false;
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    day <= max_day
}

pub fn checked_harvest_date(value: &str) -> Result<String, AnalyticsError> {
    let value = value.trim();
    if !valid_harvest_calendar_date(value) {
        return Err(AnalyticsError::InvalidInput(
            "harvest date must be a valid YYYY-MM-DD date".to_owned(),
        ));
    }
    Ok(value.to_owned())
}

pub fn parse_harvest_loss_summary_line(
    line: &str,
) -> Result<HarvestLossSummaryEntry, AnalyticsError> {
    let (length, rest) = line
        .split_once(':')
        .ok_or_else(harvest_summary_parse_error)?;
    let key_len = length
        .parse::<usize>()
        .map_err(|_| harvest_summary_parse_error())?;
    if key_len == 0 || !rest.is_char_boundary(key_len) {
        return Err(harvest_summary_parse_error());
    }
    let harvest_key = &rest[..key_len];
    if rest.as_bytes().get(key_len) != Some(&b'|') {
        return Err(harvest_summary_parse_error());
    }
    let fields = rest[key_len + 1..].split('|').collect::<Vec<_>>();
    if fields.len() != 7 || fields[0].is_empty() || fields[1].is_empty() || fields[2].is_empty() {
        return Err(harvest_summary_parse_error());
    }
    let quantity = fields[1]
        .parse::<u64>()
        .map_err(|_| harvest_summary_parse_error())?;
    let loss_quantity = if fields[3].is_empty() {
        None
    } else {
        Some(
            fields[3]
                .parse::<u64>()
                .map_err(|_| harvest_summary_parse_error())?,
        )
    };
    let loss_estimated_value_hundredths = if fields[4].is_empty() {
        None
    } else {
        Some(
            fields[4]
                .parse::<u64>()
                .map_err(|_| harvest_summary_parse_error())?,
        )
    };
    let loss_unit = if fields[5].is_empty() {
        None
    } else {
        Some(fields[5].to_owned())
    };
    let status = match fields[6] {
        "verified" | "published" => fields[6].to_owned(),
        _ => return Err(harvest_summary_parse_error()),
    };
    Ok(HarvestLossSummaryEntry {
        harvest_key: harvest_key.to_owned(),
        harvest_date: fields[0].to_owned(),
        quantity,
        unit: fields[2].to_owned(),
        loss_quantity,
        loss_estimated_value_hundredths,
        loss_unit,
        status,
    })
}

pub const TRACEABILITY_SUMMARY_SCOPE_SCHEMA: &str = "traceability_summary_scope.v1";
pub const TRACEABILITY_SUMMARY_PROJECTION_KEY_PREFIX: &str = "traceability-summary-v1:";
pub const TRACEABILITY_SUMMARY_SCHEMA: &str = "traceability_summary.v1";
pub const TRACEABILITY_SUMMARY_SOURCE_SCHEMA: &str = "traceability_summary_source.v1";
pub const TRACEABILITY_SUMMARY_SOURCE_METHOD: &str = "analytics_traceability_summary";
pub const TRACEABILITY_SUMMARY_SOURCE_ENTRY_LIMIT: usize = 512;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraceabilitySummaryBatchEntry {
    pub batch_key: String,
    pub name: String,
    pub plot_id: Option<String>,
    pub crop_cycle_id: Option<String>,
    pub harvest_key: Option<String>,
    pub quantity: u64,
    pub unit: String,
    pub harvest_date: String,
    pub crop_name: Option<String>,
    pub variety: Option<String>,
    pub organic: Option<bool>,
    pub expiry_date: Option<String>,
    pub origin_farm_name: Option<String>,
    pub status: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraceabilitySummaryCertificateEntry {
    pub event_key: String,
    pub batch_key: String,
    pub certificate_key: String,
    pub name: String,
    pub issuing_body: String,
    pub certificate_number: Option<String>,
    pub issued_date: String,
    pub expiry_date: Option<String>,
    pub scope: Option<String>,
    pub scope_areas: Vec<String>,
    pub status: String,
}

fn push_canonical_optional_bool(out: &mut String, value: Option<bool>) {
    match value {
        Some(true) => out.push_str("true"),
        Some(false) => out.push_str("false"),
        None => out.push_str("null"),
    }
}

pub fn traceability_summary_scope_json(
    organization_id: &str,
    location_id: &str,
    harvest_date_from: Option<&str>,
    harvest_date_to: Option<&str>,
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, TRACEABILITY_SUMMARY_SCOPE_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"harvest_date_from\":");
    push_canonical_optional_string(&mut out, harvest_date_from);
    out.push_str(",\"harvest_date_to\":");
    push_canonical_optional_string(&mut out, harvest_date_to);
    out.push('}');
    out
}

pub fn traceability_summary_projection_key(
    organization_id: &str,
    location_id: &str,
    harvest_date_from: Option<&str>,
    harvest_date_to: Option<&str>,
) -> String {
    let scope = traceability_summary_scope_json(
        organization_id,
        location_id,
        harvest_date_from,
        harvest_date_to,
    );
    format!(
        "{TRACEABILITY_SUMMARY_PROJECTION_KEY_PREFIX}{}",
        sha256_hex(scope.as_bytes())
    )
}

fn push_traceability_batch_entry(out: &mut String, entry: &TraceabilitySummaryBatchEntry) {
    out.push_str("{\"batch_key\":");
    push_canonical_json_string(out, &entry.batch_key);
    out.push_str(",\"name\":");
    push_canonical_json_string(out, &entry.name);
    out.push_str(",\"plot_id\":");
    push_canonical_optional_string(out, entry.plot_id.as_deref());
    out.push_str(",\"crop_cycle_id\":");
    push_canonical_optional_string(out, entry.crop_cycle_id.as_deref());
    out.push_str(",\"harvest_key\":");
    push_canonical_optional_string(out, entry.harvest_key.as_deref());
    out.push_str(",\"quantity\":\"");
    out.push_str(&entry.quantity.to_string());
    out.push_str("\",\"unit\":");
    push_canonical_json_string(out, &entry.unit);
    out.push_str(",\"harvest_date\":");
    push_canonical_json_string(out, &entry.harvest_date);
    out.push_str(",\"crop_name\":");
    push_canonical_optional_string(out, entry.crop_name.as_deref());
    out.push_str(",\"variety\":");
    push_canonical_optional_string(out, entry.variety.as_deref());
    out.push_str(",\"organic\":");
    push_canonical_optional_bool(out, entry.organic);
    out.push_str(",\"expiry_date\":");
    push_canonical_optional_string(out, entry.expiry_date.as_deref());
    out.push_str(",\"origin_farm_name\":");
    push_canonical_optional_string(out, entry.origin_farm_name.as_deref());
    out.push_str(",\"status\":");
    push_canonical_json_string(out, &entry.status);
    out.push('}');
}

fn push_traceability_certificate_entry(
    out: &mut String,
    entry: &TraceabilitySummaryCertificateEntry,
) {
    out.push_str("{\"event_key\":");
    push_canonical_json_string(out, &entry.event_key);
    out.push_str(",\"batch_key\":");
    push_canonical_json_string(out, &entry.batch_key);
    out.push_str(",\"certificate_key\":");
    push_canonical_json_string(out, &entry.certificate_key);
    out.push_str(",\"name\":");
    push_canonical_json_string(out, &entry.name);
    out.push_str(",\"issuing_body\":");
    push_canonical_json_string(out, &entry.issuing_body);
    out.push_str(",\"certificate_number\":");
    push_canonical_optional_string(out, entry.certificate_number.as_deref());
    out.push_str(",\"issued_date\":");
    push_canonical_json_string(out, &entry.issued_date);
    out.push_str(",\"expiry_date\":");
    push_canonical_optional_string(out, entry.expiry_date.as_deref());
    out.push_str(",\"scope\":");
    push_canonical_optional_string(out, entry.scope.as_deref());
    out.push_str(",\"scope_areas\":[");
    for (index, area) in entry.scope_areas.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_canonical_json_string(out, area);
    }
    out.push_str("],\"status\":");
    push_canonical_json_string(out, &entry.status);
    out.push('}');
}

fn push_traceability_summary_arrays(
    out: &mut String,
    batches: &[TraceabilitySummaryBatchEntry],
    certificates: &[TraceabilitySummaryCertificateEntry],
) {
    let mut sorted_batches = batches.iter().collect::<Vec<_>>();
    sorted_batches.sort_by(|left, right| left.batch_key.as_bytes().cmp(right.batch_key.as_bytes()));
    out.push_str("\"batches\":[");
    for (index, entry) in sorted_batches.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_traceability_batch_entry(out, entry);
    }
    out.push_str("],\"certificates\":[");
    let mut sorted_certificates = certificates.iter().collect::<Vec<_>>();
    sorted_certificates
        .sort_by(|left, right| left.event_key.as_bytes().cmp(right.event_key.as_bytes()));
    for (index, entry) in sorted_certificates.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_traceability_certificate_entry(out, entry);
    }
    out.push(']');
}

pub fn traceability_summary_payload_json(
    organization_id: &str,
    location_id: &str,
    harvest_date_from: Option<&str>,
    harvest_date_to: Option<&str>,
    batches: &[TraceabilitySummaryBatchEntry],
    certificates: &[TraceabilitySummaryCertificateEntry],
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, TRACEABILITY_SUMMARY_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"harvest_date_from\":");
    push_canonical_optional_string(&mut out, harvest_date_from);
    out.push_str(",\"harvest_date_to\":");
    push_canonical_optional_string(&mut out, harvest_date_to);
    out.push_str(",\"source_entry_limit\":");
    out.push_str(&TRACEABILITY_SUMMARY_SOURCE_ENTRY_LIMIT.to_string());
    out.push(',');
    push_traceability_summary_arrays(&mut out, batches, certificates);
    out.push('}');
    out
}

pub fn traceability_summary_source_json(
    organization_id: &str,
    location_id: &str,
    harvest_date_from: Option<&str>,
    harvest_date_to: Option<&str>,
    batches: &[TraceabilitySummaryBatchEntry],
    certificates: &[TraceabilitySummaryCertificateEntry],
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, TRACEABILITY_SUMMARY_SOURCE_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"harvest_date_from\":");
    push_canonical_optional_string(&mut out, harvest_date_from);
    out.push_str(",\"harvest_date_to\":");
    push_canonical_optional_string(&mut out, harvest_date_to);
    out.push_str(",\"source_method\":");
    push_canonical_json_string(&mut out, TRACEABILITY_SUMMARY_SOURCE_METHOD);
    out.push_str(",\"source_entry_limit\":");
    out.push_str(&TRACEABILITY_SUMMARY_SOURCE_ENTRY_LIMIT.to_string());
    out.push(',');
    push_traceability_summary_arrays(&mut out, batches, certificates);
    out.push('}');
    out
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraceabilitySummaryDigests {
    pub payload_digest: String,
    pub source_digest: String,
}

pub fn traceability_summary_digests(
    organization_id: &str,
    location_id: &str,
    harvest_date_from: Option<&str>,
    harvest_date_to: Option<&str>,
    batches: &[TraceabilitySummaryBatchEntry],
    certificates: &[TraceabilitySummaryCertificateEntry],
) -> TraceabilitySummaryDigests {
    let payload = traceability_summary_payload_json(
        organization_id,
        location_id,
        harvest_date_from,
        harvest_date_to,
        batches,
        certificates,
    );
    let source = traceability_summary_source_json(
        organization_id,
        location_id,
        harvest_date_from,
        harvest_date_to,
        batches,
        certificates,
    );
    TraceabilitySummaryDigests {
        payload_digest: sha256_hex(payload.as_bytes()),
        source_digest: sha256_hex(source.as_bytes()),
    }
}

pub fn checked_traceability_date(value: &str) -> Result<String, AnalyticsError> {
    let value = value.trim();
    if !valid_harvest_calendar_date(value) {
        return Err(AnalyticsError::InvalidInput(
            "traceability date must be a valid YYYY-MM-DD date".to_owned(),
        ));
    }
    Ok(value.to_owned())
}

pub const FORMS_CAPITAL_SUMMARY_SCOPE_SCHEMA: &str = "forms_capital_summary_scope.v1";
pub const FORMS_CAPITAL_SUMMARY_PROJECTION_KEY_PREFIX: &str = "forms-capital-v1:";
pub const FORMS_CAPITAL_SUMMARY_SCHEMA: &str = "forms_capital_summary.v1";
pub const FORMS_CAPITAL_SUMMARY_SOURCE_SCHEMA: &str = "forms_capital_summary_source.v1";
pub const FORMS_CAPITAL_SUMMARY_SOURCE_METHOD: &str = "forms_analytics_capital_summary";
pub const FORMS_CAPITAL_SUMMARY_SOURCE_ENTRY_LIMIT: usize = 512;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormsCapitalValuationEntry {
    pub valuation_key: String,
    pub form: String,
    pub period_start_ns: u64,
    pub period_end_ns: u64,
    pub quantity_scaled: i64,
    pub unit: String,
    pub total_value_cents: i64,
    pub valuation_method: String,
    pub status: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormsCapitalCapacityEntry {
    pub assessment_key: String,
    pub form: String,
    pub period_start_ns: u64,
    pub period_end_ns: u64,
    pub stock_scaled: i64,
    pub output_capacity_scaled: i64,
    pub mobilization_pct_scaled: Option<i64>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormsCapitalDiversionEntry {
    pub observation_key: String,
    pub form: String,
    pub period_start_ns: u64,
    pub period_end_ns: u64,
    pub consumption_cents: i64,
    pub reinvestment_cents: i64,
    pub diversion_index_scaled: Option<i64>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormsCapitalRiskEntry {
    pub risk_key: String,
    pub form: String,
    pub level: String,
}

fn push_canonical_optional_i64(out: &mut String, value: Option<i64>) {
    match value {
        Some(value) => {
            out.push('"');
            out.push_str(&value.to_string());
            out.push('"');
        }
        None => out.push_str("null"),
    }
}

pub fn forms_capital_summary_scope_json(organization_id: &str, location_id: &str) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, FORMS_CAPITAL_SUMMARY_SCOPE_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push('}');
    out
}

pub fn forms_capital_summary_projection_key(organization_id: &str, location_id: &str) -> String {
    let scope = forms_capital_summary_scope_json(organization_id, location_id);
    format!(
        "{FORMS_CAPITAL_SUMMARY_PROJECTION_KEY_PREFIX}{}",
        sha256_hex(scope.as_bytes())
    )
}

fn push_forms_capital_valuation_entry(out: &mut String, entry: &FormsCapitalValuationEntry) {
    out.push_str("{\"valuation_key\":");
    push_canonical_json_string(out, &entry.valuation_key);
    out.push_str(",\"form\":");
    push_canonical_json_string(out, &entry.form);
    out.push_str(",\"period_start_ns\":");
    out.push_str(&entry.period_start_ns.to_string());
    out.push_str(",\"period_end_ns\":");
    out.push_str(&entry.period_end_ns.to_string());
    out.push_str(",\"quantity_scaled\":\"");
    out.push_str(&entry.quantity_scaled.to_string());
    out.push_str("\",\"unit\":");
    push_canonical_json_string(out, &entry.unit);
    out.push_str(",\"total_value_cents\":\"");
    out.push_str(&entry.total_value_cents.to_string());
    out.push_str("\",\"valuation_method\":");
    push_canonical_json_string(out, &entry.valuation_method);
    out.push_str(",\"status\":");
    push_canonical_json_string(out, &entry.status);
    out.push('}');
}

fn push_forms_capital_capacity_entry(out: &mut String, entry: &FormsCapitalCapacityEntry) {
    out.push_str("{\"assessment_key\":");
    push_canonical_json_string(out, &entry.assessment_key);
    out.push_str(",\"form\":");
    push_canonical_json_string(out, &entry.form);
    out.push_str(",\"period_start_ns\":");
    out.push_str(&entry.period_start_ns.to_string());
    out.push_str(",\"period_end_ns\":");
    out.push_str(&entry.period_end_ns.to_string());
    out.push_str(",\"stock_scaled\":\"");
    out.push_str(&entry.stock_scaled.to_string());
    out.push_str("\",\"output_capacity_scaled\":\"");
    out.push_str(&entry.output_capacity_scaled.to_string());
    out.push_str("\",\"mobilization_pct_scaled\":");
    push_canonical_optional_i64(out, entry.mobilization_pct_scaled);
    out.push('}');
}

fn push_forms_capital_diversion_entry(out: &mut String, entry: &FormsCapitalDiversionEntry) {
    out.push_str("{\"observation_key\":");
    push_canonical_json_string(out, &entry.observation_key);
    out.push_str(",\"form\":");
    push_canonical_json_string(out, &entry.form);
    out.push_str(",\"period_start_ns\":");
    out.push_str(&entry.period_start_ns.to_string());
    out.push_str(",\"period_end_ns\":");
    out.push_str(&entry.period_end_ns.to_string());
    out.push_str(",\"consumption_cents\":\"");
    out.push_str(&entry.consumption_cents.to_string());
    out.push_str("\",\"reinvestment_cents\":\"");
    out.push_str(&entry.reinvestment_cents.to_string());
    out.push_str("\",\"diversion_index_scaled\":");
    push_canonical_optional_i64(out, entry.diversion_index_scaled);
    out.push('}');
}

fn push_forms_capital_risk_entry(out: &mut String, entry: &FormsCapitalRiskEntry) {
    out.push_str("{\"risk_key\":");
    push_canonical_json_string(out, &entry.risk_key);
    out.push_str(",\"form\":");
    push_canonical_json_string(out, &entry.form);
    out.push_str(",\"level\":");
    push_canonical_json_string(out, &entry.level);
    out.push('}');
}

fn push_forms_capital_summary_arrays(
    out: &mut String,
    valuations: &[FormsCapitalValuationEntry],
    capacity_assessments: &[FormsCapitalCapacityEntry],
    diversion_observations: &[FormsCapitalDiversionEntry],
    capture_risks: &[FormsCapitalRiskEntry],
) {
    let mut sorted_valuations = valuations.iter().collect::<Vec<_>>();
    sorted_valuations.sort_by(|left, right| {
        left.valuation_key
            .as_bytes()
            .cmp(right.valuation_key.as_bytes())
    });
    out.push_str("\"valuations\":[");
    for (index, entry) in sorted_valuations.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_forms_capital_valuation_entry(out, entry);
    }
    out.push_str("],\"capacity_assessments\":[");
    let mut sorted_capacity = capacity_assessments.iter().collect::<Vec<_>>();
    sorted_capacity.sort_by(|left, right| {
        left.assessment_key
            .as_bytes()
            .cmp(right.assessment_key.as_bytes())
    });
    for (index, entry) in sorted_capacity.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_forms_capital_capacity_entry(out, entry);
    }
    out.push_str("],\"diversion_observations\":[");
    let mut sorted_diversions = diversion_observations.iter().collect::<Vec<_>>();
    sorted_diversions.sort_by(|left, right| {
        left.observation_key
            .as_bytes()
            .cmp(right.observation_key.as_bytes())
    });
    for (index, entry) in sorted_diversions.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_forms_capital_diversion_entry(out, entry);
    }
    out.push_str("],\"capture_risks\":[");
    let mut sorted_risks = capture_risks.iter().collect::<Vec<_>>();
    sorted_risks.sort_by(|left, right| left.risk_key.as_bytes().cmp(right.risk_key.as_bytes()));
    for (index, entry) in sorted_risks.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_forms_capital_risk_entry(out, entry);
    }
    out.push(']');
}

pub fn forms_capital_summary_payload_json(
    organization_id: &str,
    location_id: &str,
    valuations: &[FormsCapitalValuationEntry],
    capacity_assessments: &[FormsCapitalCapacityEntry],
    diversion_observations: &[FormsCapitalDiversionEntry],
    capture_risks: &[FormsCapitalRiskEntry],
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, FORMS_CAPITAL_SUMMARY_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"source_entry_limit\":");
    out.push_str(&FORMS_CAPITAL_SUMMARY_SOURCE_ENTRY_LIMIT.to_string());
    out.push(',');
    push_forms_capital_summary_arrays(
        &mut out,
        valuations,
        capacity_assessments,
        diversion_observations,
        capture_risks,
    );
    out.push('}');
    out
}

pub fn forms_capital_summary_source_json(
    organization_id: &str,
    location_id: &str,
    valuations: &[FormsCapitalValuationEntry],
    capacity_assessments: &[FormsCapitalCapacityEntry],
    diversion_observations: &[FormsCapitalDiversionEntry],
    capture_risks: &[FormsCapitalRiskEntry],
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, FORMS_CAPITAL_SUMMARY_SOURCE_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"source_method\":");
    push_canonical_json_string(&mut out, FORMS_CAPITAL_SUMMARY_SOURCE_METHOD);
    out.push_str(",\"source_entry_limit\":");
    out.push_str(&FORMS_CAPITAL_SUMMARY_SOURCE_ENTRY_LIMIT.to_string());
    out.push(',');
    push_forms_capital_summary_arrays(
        &mut out,
        valuations,
        capacity_assessments,
        diversion_observations,
        capture_risks,
    );
    out.push('}');
    out
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormsCapitalSummaryDigests {
    pub payload_digest: String,
    pub source_digest: String,
}

pub fn forms_capital_summary_digests(
    organization_id: &str,
    location_id: &str,
    valuations: &[FormsCapitalValuationEntry],
    capacity_assessments: &[FormsCapitalCapacityEntry],
    diversion_observations: &[FormsCapitalDiversionEntry],
    capture_risks: &[FormsCapitalRiskEntry],
) -> FormsCapitalSummaryDigests {
    let payload = forms_capital_summary_payload_json(
        organization_id,
        location_id,
        valuations,
        capacity_assessments,
        diversion_observations,
        capture_risks,
    );
    let source = forms_capital_summary_source_json(
        organization_id,
        location_id,
        valuations,
        capacity_assessments,
        diversion_observations,
        capture_risks,
    );
    FormsCapitalSummaryDigests {
        payload_digest: sha256_hex(payload.as_bytes()),
        source_digest: sha256_hex(source.as_bytes()),
    }
}

pub const WORKFLOW_OUTBOX_SUMMARY_SCOPE_SCHEMA: &str = "workflows_outbox_scope.v1";
pub const WORKFLOW_OUTBOX_SUMMARY_PROJECTION_KEY_PREFIX: &str = "workflows-outbox-v1:";
pub const WORKFLOW_OUTBOX_SUMMARY_SCHEMA: &str = "workflows_outbox.v1";
pub const WORKFLOW_OUTBOX_SUMMARY_SOURCE_SCHEMA: &str = "workflows_outbox_source.v1";
pub const WORKFLOW_OUTBOX_SUMMARY_SOURCE_METHOD: &str = "analytics_workflow_outbox_summary";
pub const WORKFLOW_OUTBOX_SUMMARY_SOURCE_ENTRY_LIMIT: usize = 512;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkflowOutboxScheduleEntry {
    pub run_id: String,
    pub definition_id: String,
    pub due_at_ns: u64,
    pub attempts: u32,
    pub status: String,
    pub lease_expires_at_ns: Option<u64>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkflowOutboxEventEntry {
    pub event_id: String,
    pub idempotency_key: String,
    pub schema_version: u16,
    pub payload_digest: String,
    pub originating_workflow: Option<String>,
    pub status: String,
    pub attempts: u32,
    pub max_attempts: u32,
    pub due_at_ns: u64,
    pub poisoned: bool,
    pub lease_expires_at_ns: Option<u64>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
    pub delivered_at_ns: Option<u64>,
    pub source_table: Option<String>,
    pub source_id: Option<String>,
}

fn push_canonical_bool(out: &mut String, value: bool) {
    out.push_str(if value { "true" } else { "false" });
}

pub fn workflow_outbox_summary_scope_json(organization_id: &str) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, WORKFLOW_OUTBOX_SUMMARY_SCOPE_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push('}');
    out
}

pub fn workflow_outbox_summary_projection_key(organization_id: &str) -> String {
    let scope = workflow_outbox_summary_scope_json(organization_id);
    format!(
        "{WORKFLOW_OUTBOX_SUMMARY_PROJECTION_KEY_PREFIX}{}",
        sha256_hex(scope.as_bytes())
    )
}

fn push_workflow_schedule_entry(out: &mut String, entry: &WorkflowOutboxScheduleEntry) {
    out.push_str("{\"run_id\":");
    push_canonical_json_string(out, &entry.run_id);
    out.push_str(",\"definition_id\":");
    push_canonical_json_string(out, &entry.definition_id);
    out.push_str(",\"due_at_ns\":");
    out.push_str(&entry.due_at_ns.to_string());
    out.push_str(",\"attempts\":");
    out.push_str(&entry.attempts.to_string());
    out.push_str(",\"status\":");
    push_canonical_json_string(out, &entry.status);
    out.push_str(",\"lease_expires_at_ns\":");
    push_canonical_period(out, entry.lease_expires_at_ns);
    out.push_str(",\"created_at_ns\":");
    out.push_str(&entry.created_at_ns.to_string());
    out.push_str(",\"updated_at_ns\":");
    out.push_str(&entry.updated_at_ns.to_string());
    out.push('}');
}

fn push_workflow_outbox_entry(out: &mut String, entry: &WorkflowOutboxEventEntry) {
    out.push_str("{\"event_id\":");
    push_canonical_json_string(out, &entry.event_id);
    out.push_str(",\"idempotency_key\":");
    push_canonical_json_string(out, &entry.idempotency_key);
    out.push_str(",\"schema_version\":");
    out.push_str(&entry.schema_version.to_string());
    out.push_str(",\"payload_digest\":");
    push_canonical_json_string(out, &entry.payload_digest);
    out.push_str(",\"originating_workflow\":");
    push_canonical_optional_string(out, entry.originating_workflow.as_deref());
    out.push_str(",\"status\":");
    push_canonical_json_string(out, &entry.status);
    out.push_str(",\"attempts\":");
    out.push_str(&entry.attempts.to_string());
    out.push_str(",\"max_attempts\":");
    out.push_str(&entry.max_attempts.to_string());
    out.push_str(",\"due_at_ns\":");
    out.push_str(&entry.due_at_ns.to_string());
    out.push_str(",\"poisoned\":");
    push_canonical_bool(out, entry.poisoned);
    out.push_str(",\"lease_expires_at_ns\":");
    push_canonical_period(out, entry.lease_expires_at_ns);
    out.push_str(",\"created_at_ns\":");
    out.push_str(&entry.created_at_ns.to_string());
    out.push_str(",\"updated_at_ns\":");
    out.push_str(&entry.updated_at_ns.to_string());
    out.push_str(",\"delivered_at_ns\":");
    push_canonical_period(out, entry.delivered_at_ns);
    out.push_str(",\"source_table\":");
    push_canonical_optional_string(out, entry.source_table.as_deref());
    out.push_str(",\"source_id\":");
    push_canonical_optional_string(out, entry.source_id.as_deref());
    out.push('}');
}

fn push_workflow_outbox_summary_arrays(
    out: &mut String,
    schedules: &[WorkflowOutboxScheduleEntry],
    outbox: &[WorkflowOutboxEventEntry],
) {
    let mut sorted_schedules = schedules.iter().collect::<Vec<_>>();
    sorted_schedules.sort_by(|left, right| left.run_id.as_bytes().cmp(right.run_id.as_bytes()));
    out.push_str("\"schedules\":[");
    for (index, entry) in sorted_schedules.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_workflow_schedule_entry(out, entry);
    }
    out.push_str("],\"outbox\":[");
    let mut sorted_outbox = outbox.iter().collect::<Vec<_>>();
    sorted_outbox.sort_by(|left, right| left.event_id.as_bytes().cmp(right.event_id.as_bytes()));
    for (index, entry) in sorted_outbox.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_workflow_outbox_entry(out, entry);
    }
    out.push(']');
}

pub fn workflow_outbox_summary_payload_json(
    organization_id: &str,
    schedules: &[WorkflowOutboxScheduleEntry],
    outbox: &[WorkflowOutboxEventEntry],
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, WORKFLOW_OUTBOX_SUMMARY_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"source_entry_limit\":");
    out.push_str(&WORKFLOW_OUTBOX_SUMMARY_SOURCE_ENTRY_LIMIT.to_string());
    out.push(',');
    push_workflow_outbox_summary_arrays(&mut out, schedules, outbox);
    out.push('}');
    out
}

pub fn workflow_outbox_summary_source_json(
    organization_id: &str,
    schedules: &[WorkflowOutboxScheduleEntry],
    outbox: &[WorkflowOutboxEventEntry],
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, WORKFLOW_OUTBOX_SUMMARY_SOURCE_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"source_method\":");
    push_canonical_json_string(&mut out, WORKFLOW_OUTBOX_SUMMARY_SOURCE_METHOD);
    out.push_str(",\"source_entry_limit\":");
    out.push_str(&WORKFLOW_OUTBOX_SUMMARY_SOURCE_ENTRY_LIMIT.to_string());
    out.push(',');
    push_workflow_outbox_summary_arrays(&mut out, schedules, outbox);
    out.push('}');
    out
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkflowOutboxSummaryDigests {
    pub payload_digest: String,
    pub source_digest: String,
}

pub fn workflow_outbox_summary_digests(
    organization_id: &str,
    schedules: &[WorkflowOutboxScheduleEntry],
    outbox: &[WorkflowOutboxEventEntry],
) -> WorkflowOutboxSummaryDigests {
    let payload = workflow_outbox_summary_payload_json(organization_id, schedules, outbox);
    let source = workflow_outbox_summary_source_json(organization_id, schedules, outbox);
    WorkflowOutboxSummaryDigests {
        payload_digest: sha256_hex(payload.as_bytes()),
        source_digest: sha256_hex(source.as_bytes()),
    }
}

pub const PROVIDER_OPERATIONS_SUMMARY_SCOPE_SCHEMA: &str = "provider_operations_scope.v1";
pub const PROVIDER_OPERATIONS_SUMMARY_PROJECTION_KEY_PREFIX: &str = "provider-operations-v1:";
pub const PROVIDER_OPERATIONS_SUMMARY_SCHEMA: &str = "provider_operations.v1";
pub const PROVIDER_OPERATIONS_SUMMARY_SOURCE_SCHEMA: &str = "provider_operations_source.v1";
pub const PROVIDER_OPERATIONS_SUMMARY_SOURCE_METHOD: &str = "provider_analytics_operations_summary";
pub const PROVIDER_OPERATIONS_SUMMARY_SOURCE_ENTRY_LIMIT: usize = 512;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProviderOperationsConfigEntry {
    pub provider_id: String,
    pub kind: String,
    pub enabled: bool,
    pub max_payload_bytes: u32,
    pub timeout_seconds: u32,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProviderOperationsRequestEntry {
    pub provider_id: String,
    pub request_idempotency_key: String,
    pub operation: String,
    pub payload_digest: String,
    pub payload_bytes: u32,
    pub state: String,
    pub reconciliation_result: String,
    pub human_disposition: String,
    pub retry_decision: String,
    pub human_review_disposition: Option<String>,
    pub reviewed_at_ns: Option<u64>,
    pub recorded_at_ns: u64,
    pub observed_at_ns: u64,
}

pub fn provider_operations_summary_scope_json(organization_id: &str, location_id: &str) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, PROVIDER_OPERATIONS_SUMMARY_SCOPE_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push('}');
    out
}

pub fn provider_operations_summary_projection_key(
    organization_id: &str,
    location_id: &str,
) -> String {
    let scope = provider_operations_summary_scope_json(organization_id, location_id);
    format!(
        "{PROVIDER_OPERATIONS_SUMMARY_PROJECTION_KEY_PREFIX}{}",
        sha256_hex(scope.as_bytes())
    )
}

fn push_provider_config_entry(out: &mut String, entry: &ProviderOperationsConfigEntry) {
    out.push_str("{\"provider_id\":");
    push_canonical_json_string(out, &entry.provider_id);
    out.push_str(",\"kind\":");
    push_canonical_json_string(out, &entry.kind);
    out.push_str(",\"enabled\":");
    push_canonical_bool(out, entry.enabled);
    out.push_str(",\"max_payload_bytes\":");
    out.push_str(&entry.max_payload_bytes.to_string());
    out.push_str(",\"timeout_seconds\":");
    out.push_str(&entry.timeout_seconds.to_string());
    out.push_str(",\"created_at_ns\":");
    out.push_str(&entry.created_at_ns.to_string());
    out.push_str(",\"updated_at_ns\":");
    out.push_str(&entry.updated_at_ns.to_string());
    out.push('}');
}

fn push_provider_request_entry(out: &mut String, entry: &ProviderOperationsRequestEntry) {
    out.push_str("{\"provider_id\":");
    push_canonical_json_string(out, &entry.provider_id);
    out.push_str(",\"request_idempotency_key\":");
    push_canonical_json_string(out, &entry.request_idempotency_key);
    out.push_str(",\"operation\":");
    push_canonical_json_string(out, &entry.operation);
    out.push_str(",\"payload_digest\":");
    push_canonical_json_string(out, &entry.payload_digest);
    out.push_str(",\"payload_bytes\":");
    out.push_str(&entry.payload_bytes.to_string());
    out.push_str(",\"state\":");
    push_canonical_json_string(out, &entry.state);
    out.push_str(",\"reconciliation_result\":");
    push_canonical_json_string(out, &entry.reconciliation_result);
    out.push_str(",\"human_disposition\":");
    push_canonical_json_string(out, &entry.human_disposition);
    out.push_str(",\"retry_decision\":");
    push_canonical_json_string(out, &entry.retry_decision);
    out.push_str(",\"human_review_disposition\":");
    push_canonical_optional_string(out, entry.human_review_disposition.as_deref());
    out.push_str(",\"reviewed_at_ns\":");
    push_canonical_period(out, entry.reviewed_at_ns);
    out.push_str(",\"recorded_at_ns\":");
    out.push_str(&entry.recorded_at_ns.to_string());
    out.push_str(",\"observed_at_ns\":");
    out.push_str(&entry.observed_at_ns.to_string());
    out.push('}');
}

fn push_provider_operations_summary_arrays(
    out: &mut String,
    configs: &[ProviderOperationsConfigEntry],
    requests: &[ProviderOperationsRequestEntry],
) {
    let mut sorted_configs = configs.iter().collect::<Vec<_>>();
    sorted_configs.sort_by(|left, right| {
        left.provider_id
            .as_bytes()
            .cmp(right.provider_id.as_bytes())
    });
    out.push_str("\"configs\":[");
    for (index, entry) in sorted_configs.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_provider_config_entry(out, entry);
    }
    out.push_str("],\"requests\":[");
    let mut sorted_requests = requests.iter().collect::<Vec<_>>();
    sorted_requests.sort_by(|left, right| {
        left.provider_id
            .as_bytes()
            .cmp(right.provider_id.as_bytes())
            .then_with(|| {
                left.request_idempotency_key
                    .as_bytes()
                    .cmp(right.request_idempotency_key.as_bytes())
            })
    });
    for (index, entry) in sorted_requests.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_provider_request_entry(out, entry);
    }
    out.push(']');
}

pub fn provider_operations_summary_payload_json(
    organization_id: &str,
    location_id: &str,
    configs: &[ProviderOperationsConfigEntry],
    requests: &[ProviderOperationsRequestEntry],
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, PROVIDER_OPERATIONS_SUMMARY_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"source_entry_limit\":");
    out.push_str(&PROVIDER_OPERATIONS_SUMMARY_SOURCE_ENTRY_LIMIT.to_string());
    out.push(',');
    push_provider_operations_summary_arrays(&mut out, configs, requests);
    out.push('}');
    out
}

pub fn provider_operations_summary_source_json(
    organization_id: &str,
    location_id: &str,
    configs: &[ProviderOperationsConfigEntry],
    requests: &[ProviderOperationsRequestEntry],
) -> String {
    let mut out = String::from("{\"schema\":");
    push_canonical_json_string(&mut out, PROVIDER_OPERATIONS_SUMMARY_SOURCE_SCHEMA);
    out.push_str(",\"organization_id\":");
    push_canonical_json_string(&mut out, organization_id);
    out.push_str(",\"location_id\":");
    push_canonical_json_string(&mut out, location_id);
    out.push_str(",\"source_method\":");
    push_canonical_json_string(&mut out, PROVIDER_OPERATIONS_SUMMARY_SOURCE_METHOD);
    out.push_str(",\"source_entry_limit\":");
    out.push_str(&PROVIDER_OPERATIONS_SUMMARY_SOURCE_ENTRY_LIMIT.to_string());
    out.push(',');
    push_provider_operations_summary_arrays(&mut out, configs, requests);
    out.push('}');
    out
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProviderOperationsSummaryDigests {
    pub payload_digest: String,
    pub source_digest: String,
}

pub fn provider_operations_summary_digests(
    organization_id: &str,
    location_id: &str,
    configs: &[ProviderOperationsConfigEntry],
    requests: &[ProviderOperationsRequestEntry],
) -> ProviderOperationsSummaryDigests {
    let payload =
        provider_operations_summary_payload_json(organization_id, location_id, configs, requests);
    let source =
        provider_operations_summary_source_json(organization_id, location_id, configs, requests);
    ProviderOperationsSummaryDigests {
        payload_digest: sha256_hex(payload.as_bytes()),
        source_digest: sha256_hex(source.as_bytes()),
    }
}

pub fn parse_metric_values_summary_line(
    line: &str,
) -> Result<MetricValuesSummaryEntry, AnalyticsError> {
    let parts = line.split('|').collect::<Vec<_>>();
    if parts.len() != 9
        || parts[0].is_empty()
        || parts[1].is_empty()
        || parts[4].is_empty()
        || parts[8].is_empty()
    {
        return Err(metric_summary_parse_error());
    }
    let formula_version = parts[2]
        .parse::<u32>()
        .map_err(|_| metric_summary_parse_error())?;
    let value = if parts[3].is_empty() {
        None
    } else {
        Some(
            parts[3]
                .parse::<i64>()
                .map_err(|_| metric_summary_parse_error())?,
        )
    };
    let scale = parts[5]
        .parse::<u8>()
        .map_err(|_| metric_summary_parse_error())?;
    let period_start_ns = if parts[6].is_empty() {
        None
    } else {
        Some(
            parts[6]
                .parse::<u64>()
                .map_err(|_| metric_summary_parse_error())?,
        )
    };
    let period_end_ns = if parts[7].is_empty() {
        None
    } else {
        Some(
            parts[7]
                .parse::<u64>()
                .map_err(|_| metric_summary_parse_error())?,
        )
    };
    Ok(MetricValuesSummaryEntry {
        value_id: parts[0].to_owned(),
        metric_key: parts[1].to_owned(),
        formula_version,
        value,
        unit: parts[4].to_owned(),
        scale,
        period_start_ns,
        period_end_ns,
        input_digest: parts[8].to_owned(),
    })
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct Projection {
    pub projection_key: String,
    pub organization_id: String,
    pub location_id: Option<String>,
    pub kind: ProjectionKind,
    pub visibility: ProjectionVisibility,
    pub source_digest: String,
    pub payload_digest: String,
    pub public_summary: Option<String>,
    pub public_consent: bool,
    pub status: ProjectionStatus,
    pub created_by: String,
    pub reviewed_by: Option<String>,
    pub review_reason: Option<String>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}
impl Projection {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        projection_key: String,
        organization_id: String,
        location_id: Option<String>,
        kind: ProjectionKind,
        visibility: ProjectionVisibility,
        source_digest: String,
        payload_digest: String,
        public_summary: Option<String>,
        public_consent: bool,
        created_by: String,
        now_ns: u64,
    ) -> Result<Self, AnalyticsError> {
        let projection_key = id(&projection_key, "projection_key")?;
        let organization_id = id(&organization_id, "organization_id")?;
        let location_id = match location_id {
            Some(v) => Some(id(&v, "location_id")?),
            None => None,
        };
        let source_digest = digest(&source_digest, "source_digest")?;
        let payload_digest = digest(&payload_digest, "payload_digest")?;
        let public_summary = match public_summary {
            Some(v) => Some(text(&v, "public_summary", 4096)?),
            None => None,
        };
        let created_by = id(&created_by, "created_by")?;
        if public_consent && visibility != ProjectionVisibility::Public {
            return Err(AnalyticsError::InvalidInput(
                "public consent only applies to public visibility".to_owned(),
            ));
        }
        Ok(Self {
            projection_key,
            organization_id,
            location_id,
            kind,
            visibility,
            source_digest,
            payload_digest,
            public_summary,
            public_consent,
            status: ProjectionStatus::Draft,
            created_by,
            reviewed_by: None,
            review_reason: None,
            created_at_ns: now_ns,
            updated_at_ns: now_ns,
        })
    }
    pub fn verify(
        &mut self,
        reviewer: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), AnalyticsError> {
        let reviewer = id(reviewer, "reviewer")?;
        if reviewer == self.created_by {
            return Err(AnalyticsError::SelfReview);
        }
        let reason = text(reason, "reason", 4096)?;
        if self.status != ProjectionStatus::Draft {
            return Err(AnalyticsError::InvalidTransition {
                from: self.status.as_str(),
                to: "verified",
            });
        }
        self.status = ProjectionStatus::Verified;
        self.reviewed_by = Some(reviewer);
        self.review_reason = Some(reason);
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn publish(
        &mut self,
        publisher: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), AnalyticsError> {
        let publisher = id(publisher, "publisher")?;
        if publisher == self.created_by {
            return Err(AnalyticsError::SelfReview);
        }
        let reason = text(reason, "reason", 4096)?;
        if self.status != ProjectionStatus::Verified {
            return Err(AnalyticsError::InvalidTransition {
                from: self.status.as_str(),
                to: "published",
            });
        }
        if self.visibility == ProjectionVisibility::Public
            && (!self.public_consent
                || self
                    .public_summary
                    .as_deref()
                    .map(str::trim)
                    .is_none_or(str::is_empty))
        {
            return Err(AnalyticsError::InvalidInput(
                "public projection requires explicit consent + non-empty public summary".to_owned(),
            ));
        }
        self.status = ProjectionStatus::Published;
        self.reviewed_by = Some(publisher);
        self.review_reason = Some(reason);
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn reject(
        &mut self,
        reviewer: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), AnalyticsError> {
        let reviewer = id(reviewer, "reviewer")?;
        if reviewer == self.created_by {
            return Err(AnalyticsError::SelfReview);
        }
        let reason = text(reason, "reason", 4096)?;
        if self.status != ProjectionStatus::Draft && self.status != ProjectionStatus::Verified {
            return Err(AnalyticsError::InvalidTransition {
                from: self.status.as_str(),
                to: "rejected",
            });
        }
        self.status = ProjectionStatus::Rejected;
        self.reviewed_by = Some(reviewer);
        self.review_reason = Some(reason);
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn retract(
        &mut self,
        actor: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), AnalyticsError> {
        let actor = id(actor, "retractor")?;
        let reason = text(reason, "reason", 4096)?;
        if self.status != ProjectionStatus::Published {
            return Err(AnalyticsError::InvalidTransition {
                from: self.status.as_str(),
                to: "rejected",
            });
        }
        self.status = ProjectionStatus::Rejected;
        self.reviewed_by = Some(actor);
        self.review_reason = Some(reason);
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn public_projection(&self) -> Option<PublicProjection> {
        if self.status != ProjectionStatus::Published
            || self.visibility != ProjectionVisibility::Public
            || !self.public_consent
        {
            return None;
        }
        let summary = self.public_summary.as_ref()?;
        if summary.trim().is_empty() {
            return None;
        }
        Some(PublicProjection {
            projection_key: self.projection_key.clone(),
            organization_id: self.organization_id.clone(),
            location_id: self.location_id.clone(),
            kind: self.kind,
            source_digest: self.source_digest.clone(),
            payload_digest: self.payload_digest.clone(),
            public_summary: summary.clone(),
            published_at_ns: self.updated_at_ns,
        })
    }
    pub fn is_public_safe(&self) -> bool {
        self.public_projection().is_some()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct PublicProjection {
    pub projection_key: String,
    pub organization_id: String,
    pub location_id: Option<String>,
    pub kind: ProjectionKind,
    pub source_digest: String,
    pub payload_digest: String,
    pub public_summary: String,
    pub published_at_ns: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ReportSnapshot {
    pub snapshot_key: String,
    pub projection_key: String,
    pub source_digest: String,
    pub payload_digest: String,
    pub report_digest: String,
    pub created_at_ns: u64,
}
impl ReportSnapshot {
    pub fn checked(mut self) -> Result<Self, AnalyticsError> {
        self.snapshot_key = id(&self.snapshot_key, "snapshot_key")?;
        self.projection_key = id(&self.projection_key, "projection_key")?;
        self.source_digest = digest(&self.source_digest, "source_digest")?;
        self.payload_digest = digest(&self.payload_digest, "payload_digest")?;
        self.report_digest = digest(&self.report_digest, "report_digest")?;
        Ok(self)
    }
    pub fn matches(&self, projection: &Projection) -> bool {
        self.projection_key == projection.projection_key
            && self.source_digest == projection.source_digest
            && self.payload_digest == projection.payload_digest
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum ExportFormat {
    Json,
    Csv,
    Pdf,
    Zip,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum ExportStatus {
    Pending,
    Ready,
    Failed,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ExportManifest {
    pub manifest_key: String,
    pub projection_key: String,
    pub format: ExportFormat,
    pub content_digest: String,
    pub record_count: u64,
    pub status: ExportStatus,
    pub created_by: String,
    pub created_at_ns: u64,
}
impl ExportManifest {
    pub fn checked(mut self) -> Result<Self, AnalyticsError> {
        self.manifest_key = id(&self.manifest_key, "manifest_key")?;
        self.projection_key = id(&self.projection_key, "projection_key")?;
        self.content_digest = digest(&self.content_digest, "content_digest")?;
        if self.record_count == 0 {
            return Err(AnalyticsError::InvalidInput(
                "export record_count must be at least 1".to_owned(),
            ));
        }
        self.created_by = id(&self.created_by, "created_by")?;
        Ok(self)
    }
    pub fn verify_against(&self, projection: &Projection) -> Result<(), AnalyticsError> {
        if self.projection_key != projection.projection_key {
            return Err(AnalyticsError::InvalidInput(
                "export projection mismatch".to_owned(),
            ));
        }
        if self.status != ExportStatus::Ready {
            return Err(AnalyticsError::InvalidInput(
                "export must be Ready".to_owned(),
            ));
        }
        if self.content_digest != projection.payload_digest {
            return Err(AnalyticsError::InvalidInput(
                "export digest mismatch".to_owned(),
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ProjectionPage {
    pub entries: Vec<Projection>,
    pub next_after_projection_key: Option<String>,
    pub scanned: u32,
}
pub fn page(
    entries: Vec<Projection>,
    after_projection_key: Option<&str>,
    limit: usize,
) -> Result<ProjectionPage, AnalyticsError> {
    if limit == 0 || limit > 100 {
        return Err(AnalyticsError::InvalidInput(
            "limit must be 1..=100".to_owned(),
        ));
    }
    let mut sorted = entries;
    sorted.sort_by(|a, b| a.projection_key.cmp(&b.projection_key));
    let filtered = sorted
        .into_iter()
        .filter(|entry| {
            after_projection_key.is_none_or(|after| entry.projection_key.as_str() > after)
        })
        .take(limit + 1)
        .collect::<Vec<_>>();
    let scanned = filtered.len() as u32;
    let has_more = filtered.len() > limit;
    let entries = filtered.into_iter().take(limit).collect::<Vec<_>>();
    let next_after_projection_key = if has_more {
        entries.last().map(|entry| entry.projection_key.clone())
    } else {
        None
    };
    Ok(ProjectionPage {
        entries,
        next_after_projection_key,
        scanned,
    })
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ReconciliationReport {
    pub source_count: u64,
    pub projection_count: u64,
    pub missing: Vec<String>,
    pub stale: Vec<String>,
}
/// `source` is the expected source-digest set, keyed by projection key.
/// `rebuilt` are current projections. No arbitrary SQL; missing + stale are
/// reported, not hidden. Digest equality detects drift.
pub fn reconcile(source: &[(String, String)], rebuilt: &[Projection]) -> ReconciliationReport {
    let source_count = source.len() as u64;
    let projection_count = rebuilt.len() as u64;
    let mut missing = Vec::new();
    let mut stale = Vec::new();
    for (key, digest) in source {
        match rebuilt
            .iter()
            .find(|projection| &projection.projection_key == key)
        {
            None => missing.push(key.clone()),
            Some(projection) => {
                if &projection.source_digest != digest {
                    stale.push(key.clone())
                }
            }
        }
    }
    missing.sort();
    stale.sort();
    ReconciliationReport {
        source_count,
        projection_count,
        missing,
        stale,
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AnalyticsError {
    InvalidInput(String),
    InvalidTransition {
        from: &'static str,
        to: &'static str,
    },
    SelfReview,
}
impl AnalyticsError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(m) => m.clone(),
            Self::InvalidTransition { from, to } => {
                format!("analytics transition {from}->{to} is not allowed")
            }
            Self::SelfReview => "creator cannot verify or publish own projection".to_owned(),
        }
    }
}
fn id(value: &str, field: &str) -> Result<String, AnalyticsError> {
    let v = value.trim();
    if v.is_empty() || v.len() > 120 {
        return Err(AnalyticsError::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn text(value: &str, field: &str, max: usize) -> Result<String, AnalyticsError> {
    let v = value.trim();
    if v.is_empty() || v.len() > max {
        return Err(AnalyticsError::InvalidInput(format!(
            "{field} must contain 1–{max} UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn digest(value: &str, field: &str) -> Result<String, AnalyticsError> {
    let v = value.trim();
    if v.len() != 64 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(AnalyticsError::InvalidInput(format!(
            "{field} must be 64 hex characters"
        )));
    }
    Ok(v.to_owned())
}

pub fn summary_visibility_metadata(
    visibility: ProjectionVisibility,
    public_summary: Option<String>,
    public_consent: bool,
) -> Result<(Option<String>, bool), AnalyticsError> {
    match visibility {
        ProjectionVisibility::Private | ProjectionVisibility::Partner => {
            if public_consent {
                return Err(AnalyticsError::InvalidInput(
                    "public consent only applies to public visibility".to_owned(),
                ));
            }
            if public_summary.is_some() {
                return Err(AnalyticsError::InvalidInput(
                    "public summary only applies to public visibility".to_owned(),
                ));
            }
            Ok((None, false))
        }
        ProjectionVisibility::Public => {
            if !public_consent {
                return Err(AnalyticsError::InvalidInput(
                    "public summary requires explicit public consent".to_owned(),
                ));
            }
            let summary = public_summary.ok_or_else(|| {
                AnalyticsError::InvalidInput(
                    "public summary must contain 1–4096 UTF-8 bytes".to_owned(),
                )
            })?;
            let summary = text(&summary, "public_summary", 4096)?;
            Ok((Some(summary), true))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: u64 = 1_700_000_000_000_000_000;
    const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const HASH2: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    fn projection(
        visibility: ProjectionVisibility,
        consent: bool,
        summary: Option<&str>,
    ) -> Projection {
        Projection::new(
            "projection-1".into(),
            "org-1".into(),
            Some("location-1".into()),
            ProjectionKind::ImpactSummary,
            visibility,
            HASH.into(),
            HASH2.into(),
            summary.map(str::to_owned),
            consent,
            "creator".into(),
            NOW,
        )
        .unwrap()
    }
    #[test]
    fn public_requires_verified_consent_summary_and_publication() {
        let mut private = projection(ProjectionVisibility::Private, false, None);
        private.verify("reviewer", "verified", NOW + 1).unwrap();
        private.publish("publisher", "published", NOW + 2).unwrap();
        assert!(private.public_projection().is_none());
        let mut no_consent = projection(ProjectionVisibility::Public, false, Some("summary"));
        no_consent.verify("reviewer", "verified", NOW + 1).unwrap();
        assert!(no_consent
            .publish("publisher", "published", NOW + 2)
            .is_err());
        let mut no_summary = projection(ProjectionVisibility::Public, true, None);
        no_summary.verify("reviewer", "verified", NOW + 1).unwrap();
        assert!(no_summary
            .publish("publisher", "published", NOW + 2)
            .is_err());
        let mut public = projection(ProjectionVisibility::Public, true, Some("Public summary."));
        assert!(public.public_projection().is_none());
        public.verify("reviewer", "verified", NOW + 1).unwrap();
        assert!(public.public_projection().is_none());
        public.publish("publisher", "published", NOW + 2).unwrap();
        let public = public.public_projection().unwrap();
        assert_eq!(public.projection_key, "projection-1");
        assert_eq!(public.public_summary, "Public summary.");
        assert!(!public.source_digest.is_empty());
        assert!(!public.payload_digest.is_empty());
    }
    #[test]
    fn summary_visibility_metadata_enforces_visibility_rules() {
        assert_eq!(
            summary_visibility_metadata(ProjectionVisibility::Private, None, false).unwrap(),
            (None, false)
        );
        assert_eq!(
            summary_visibility_metadata(ProjectionVisibility::Partner, None, false).unwrap(),
            (None, false)
        );
        assert!(matches!(
            summary_visibility_metadata(ProjectionVisibility::Private, Some("x".into()), false),
            Err(AnalyticsError::InvalidInput(_))
        ));
        assert!(matches!(
            summary_visibility_metadata(ProjectionVisibility::Partner, None, true),
            Err(AnalyticsError::InvalidInput(_))
        ));
        assert!(matches!(
            summary_visibility_metadata(ProjectionVisibility::Public, None, true),
            Err(AnalyticsError::InvalidInput(_))
        ));
        assert!(matches!(
            summary_visibility_metadata(ProjectionVisibility::Public, Some("x".into()), false),
            Err(AnalyticsError::InvalidInput(_))
        ));
        assert!(matches!(
            summary_visibility_metadata(ProjectionVisibility::Public, Some("   ".into()), true),
            Err(AnalyticsError::InvalidInput(_))
        ));
        assert!(matches!(
            summary_visibility_metadata(ProjectionVisibility::Public, Some("x".repeat(4097)), true),
            Err(AnalyticsError::InvalidInput(_))
        ));
        assert_eq!(
            summary_visibility_metadata(
                ProjectionVisibility::Public,
                Some("  Public summary.  ".into()),
                true
            )
            .unwrap(),
            (Some("Public summary.".into()), true)
        );
    }

    #[test]
    fn summary_kinds_and_retract_only_published() {
        assert!(ProjectionKind::TrueCostStatementSummary.is_summary());
        assert!(ProjectionKind::VerifiedMetricValuesSummary.is_summary());
        assert!(ProjectionKind::HarvestLossSummary.is_summary());
        assert!(ProjectionKind::TraceabilityBatchCertificateSummary.is_summary());
        assert!(ProjectionKind::FormsCapitalSummary.is_summary());
        assert!(ProjectionKind::WorkflowOutboxSummary.is_summary());
        assert!(ProjectionKind::ProviderOperationsSummary.is_summary());
        assert!(!ProjectionKind::ImpactSummary.is_summary());
        assert!(!ProjectionKind::PartnerReport.is_summary());

        let mut p = projection(ProjectionVisibility::Private, false, None);
        assert!(matches!(
            p.retract("owner", "withdraw", NOW + 1),
            Err(AnalyticsError::InvalidTransition { .. })
        ));
        p.verify("reviewer", "ok", NOW + 1).unwrap();
        assert!(matches!(
            p.retract("owner", "withdraw", NOW + 2),
            Err(AnalyticsError::InvalidTransition { .. })
        ));
        p.publish("publisher", "ok", NOW + 2).unwrap();
        assert!(p.retract("owner", "   ", NOW + 3).is_err());
        p.retract("owner", "withdraw consent", NOW + 3).unwrap();
        assert_eq!(p.status, ProjectionStatus::Rejected);
        assert_eq!(p.reviewed_by.as_deref(), Some("owner"));
        assert_eq!(p.review_reason.as_deref(), Some("withdraw consent"));
        assert!(p.public_projection().is_none());
    }

    #[test]
    fn independent_review_and_invalid_transition() {
        let mut p = projection(ProjectionVisibility::Private, false, None);
        assert!(matches!(
            p.verify("creator", "self", NOW + 1),
            Err(AnalyticsError::SelfReview)
        ));
        assert!(matches!(
            p.publish("creator", "self", NOW + 1),
            Err(AnalyticsError::SelfReview)
        ));
        let before = p.clone();
        assert!(p.publish("publisher", "early", NOW + 1).is_err());
        assert_eq!(p, before);
        p.verify("reviewer", "ok", NOW + 1).unwrap();
        let before = p.clone();
        assert!(p.verify("reviewer", "again", NOW + 2).is_err());
        assert_eq!(p, before);
        p.reject("reviewer", "no", NOW + 2).unwrap();
        assert_eq!(p.status, ProjectionStatus::Rejected);
    }
    #[test]
    fn snapshots_exports_and_reconciliation_detect_missing_stale_and_mismatches() {
        let mut p = projection(ProjectionVisibility::Private, false, None);
        p.verify("reviewer", "ok", NOW + 1).unwrap();
        let snapshot = ReportSnapshot {
            snapshot_key: "snap-1".into(),
            projection_key: p.projection_key.clone(),
            source_digest: p.source_digest.clone(),
            payload_digest: p.payload_digest.clone(),
            report_digest: HASH.into(),
            created_at_ns: NOW,
        }
        .checked()
        .unwrap();
        assert!(snapshot.matches(&p));
        let mut wrong = snapshot.clone();
        wrong.payload_digest = HASH.into();
        assert!(!wrong.matches(&p));
        let export = ExportManifest {
            manifest_key: "export-1".into(),
            projection_key: p.projection_key.clone(),
            format: ExportFormat::Json,
            content_digest: p.payload_digest.clone(),
            record_count: 10,
            status: ExportStatus::Ready,
            created_by: "creator".into(),
            created_at_ns: NOW,
        }
        .checked()
        .unwrap();
        export.verify_against(&p).unwrap();
        let report = reconcile(
            &[(p.projection_key.clone(), p.source_digest.clone())],
            std::slice::from_ref(&p),
        );
        assert!(report.missing.is_empty());
        assert!(report.stale.is_empty());
        let mut stale = projection(ProjectionVisibility::Private, false, None);
        stale.source_digest = HASH2.into();
        let report = reconcile(
            &[(p.projection_key.clone(), p.source_digest.clone())],
            std::slice::from_ref(&stale),
        );
        assert_eq!(report.stale, vec![p.projection_key.clone()]);
        let report = reconcile(&[], std::slice::from_ref(&p));
        assert!(report.missing.is_empty());
    }
    #[test]
    fn paging_bounded_sorted_no_duplicates() {
        let a = projection(ProjectionVisibility::Private, false, None);
        let mut b = projection(ProjectionVisibility::Private, false, None);
        b.projection_key = "projection-0".into();
        let page_result = page(vec![a.clone(), b.clone()], None, 1).unwrap();
        assert_eq!(page_result.entries.len(), 1);
        assert_eq!(page_result.entries[0].projection_key, "projection-0");
        assert_eq!(
            page_result.next_after_projection_key.as_deref(),
            Some("projection-0")
        );
        let next = page(vec![a.clone(), b.clone()], Some("projection-0"), 1).unwrap();
        assert_eq!(next.entries.len(), 1);
        assert_eq!(next.entries[0].projection_key, "projection-1");
        assert_eq!(next.next_after_projection_key, None);
        assert!(page(vec![a, b], None, 0).is_err());
    }
    #[test]
    fn raw_private_payload_is_not_in_public_projection_and_invalid_digest_rejected() {
        let private = projection(ProjectionVisibility::Private, false, Some("private secret"));
        assert!(private.public_projection().is_none());
        let bad = Projection::new(
            "p".into(),
            "org".into(),
            None,
            ProjectionKind::PrivateReport,
            ProjectionVisibility::Private,
            "short".into(),
            HASH.into(),
            None,
            false,
            "creator".into(),
            NOW,
        );
        assert!(bad.is_err());
    }

    #[test]
    fn true_cost_statement_scope_key_and_kind_vectors() {
        let scope = true_cost_statement_scope_json("org-1", "location-1", Some(100), Some(200));
        assert_eq!(
            scope,
            "{\"schema\":\"true_cost_statement_scope.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"period_start_ns\":100,\"period_end_ns\":200}"
        );
        let key = true_cost_statement_projection_key("org-1", "location-1", Some(100), Some(200));
        assert_eq!(
            key,
            "truecost-statement-v1:d5ce449582242746693ec285951e1ec74452b5cdf1258077f5051b50892d60c8"
        );
        assert_eq!(key.len(), 86);
        assert_eq!(
            true_cost_statement_projection_key("org-1", "location-1", None, None),
            "truecost-statement-v1:627fba9cd3bb923d14e2cb0e9ed81e3351abf40a7cff78344cc13ffbe3fb2a6a"
        );
        let mut projection = projection(ProjectionVisibility::Private, false, None);
        projection.kind = ProjectionKind::TrueCostStatementSummary;
        assert!(projection.public_projection().is_none());
    }

    #[test]
    fn true_cost_statement_scope_json_escapes_strings() {
        let scope = true_cost_statement_scope_json("org\"\\\n\u{e9}", "location\\\t", None, None);
        assert_eq!(
            scope,
            "{\"schema\":\"true_cost_statement_scope.v1\",\"organization_id\":\"org\\\"\\\\\\u000a\u{e9}\",\"location_id\":\"location\\\\\\u0009\",\"period_start_ns\":null,\"period_end_ns\":null}"
        );
    }

    #[test]
    fn true_cost_statement_summary_canonical_payload_source_and_digest_vectors() {
        use kokonut_true_cost::{LedgerEntryKind, UsdCents};
        let snapshot = TrueCostStatementSummarySnapshot {
            statement: TrueCostStatement {
                market_cost: UsdCents(1_000),
                market_revenue: UsdCents(1_500),
                market_profit: UsdCents(500),
                hidden_costs: UsdCents(450),
                natural_capital: UsdCents(0),
                social_capital: UsdCents(0),
                true_profit: UsdCents(50),
            },
            entries: vec![
                TrueCostStatementSummaryEntry {
                    entry_key: "cost".into(),
                    kind: LedgerEntryKind::MarketCost,
                    amount_cents: 1_000,
                    location_id: "location-1".into(),
                    period_start_ns: 1,
                    period_end_ns: 2,
                    status: LedgerEntryStatus::Verified,
                },
                TrueCostStatementSummaryEntry {
                    entry_key: "hidden".into(),
                    kind: LedgerEntryKind::HiddenCost,
                    amount_cents: 450,
                    location_id: "location-1".into(),
                    period_start_ns: 1,
                    period_end_ns: 2,
                    status: LedgerEntryStatus::Verified,
                },
                TrueCostStatementSummaryEntry {
                    entry_key: "revenue".into(),
                    kind: LedgerEntryKind::MarketRevenue,
                    amount_cents: 1_500,
                    location_id: "location-1".into(),
                    period_start_ns: 1,
                    period_end_ns: 2,
                    status: LedgerEntryStatus::Published,
                },
                TrueCostStatementSummaryEntry {
                    entry_key: "draft".into(),
                    kind: LedgerEntryKind::HiddenCost,
                    amount_cents: 999,
                    location_id: "location-1".into(),
                    period_start_ns: 1,
                    period_end_ns: 2,
                    status: LedgerEntryStatus::Draft,
                },
                TrueCostStatementSummaryEntry {
                    entry_key: "rejected".into(),
                    kind: LedgerEntryKind::SocialCapital,
                    amount_cents: 777,
                    location_id: "location-1".into(),
                    period_start_ns: 1,
                    period_end_ns: 2,
                    status: LedgerEntryStatus::Rejected,
                },
            ],
        };
        let payload = true_cost_statement_summary_payload_json(
            "org-1",
            "location-1",
            Some(100),
            Some(200),
            &snapshot.statement,
        );
        assert_eq!(
            payload,
            "{\"schema\":\"true_cost_statement_summary.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"period_start_ns\":100,\"period_end_ns\":200,\"market_cost_cents\":\"1000\",\"market_revenue_cents\":\"1500\",\"market_profit_cents\":\"500\",\"hidden_costs_cents\":\"450\",\"natural_capital_cents\":\"0\",\"social_capital_cents\":\"0\",\"true_profit_cents\":\"50\",\"source_entry_limit\":512}"
        );
        let source = true_cost_statement_source_json(
            "org-1",
            "location-1",
            Some(100),
            Some(200),
            &snapshot.entries,
        );
        assert_eq!(
            source,
            "{\"schema\":\"true_cost_statement_source.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"period_start_ns\":100,\"period_end_ns\":200,\"source_method\":\"get_true_cost_statement\",\"source_entry_limit\":512,\"entries\":[{\"entry_key\":\"cost\",\"kind\":\"market_cost\",\"amount_cents\":\"1000\",\"location_id\":\"location-1\",\"period_start_ns\":1,\"period_end_ns\":2,\"status\":\"verified\"},{\"entry_key\":\"hidden\",\"kind\":\"hidden_cost\",\"amount_cents\":\"450\",\"location_id\":\"location-1\",\"period_start_ns\":1,\"period_end_ns\":2,\"status\":\"verified\"},{\"entry_key\":\"revenue\",\"kind\":\"market_revenue\",\"amount_cents\":\"1500\",\"location_id\":\"location-1\",\"period_start_ns\":1,\"period_end_ns\":2,\"status\":\"published\"}]}"
        );
        let digests = true_cost_statement_summary_digests(
            "org-1",
            "location-1",
            Some(100),
            Some(200),
            &snapshot,
        );
        assert_eq!(
            digests.payload_digest,
            "8ecce3a0da5291ea8943579e5a1e281e6b0a06b935cc363515e9bddd052f0257"
        );
        assert_eq!(
            digests.source_digest,
            "79f03d85d13be457677b787718d50ebbe81a2cf1ed62ad5f0af5b40a44c9c962"
        );
    }

    #[test]
    fn true_cost_statement_summary_json_escaping_and_absent_periods() {
        use kokonut_true_cost::UsdCents;
        let snapshot = TrueCostStatementSummarySnapshot {
            statement: TrueCostStatement {
                market_cost: UsdCents(0),
                market_revenue: UsdCents(0),
                market_profit: UsdCents(0),
                hidden_costs: UsdCents(0),
                natural_capital: UsdCents(0),
                social_capital: UsdCents(0),
                true_profit: UsdCents(0),
            },
            entries: vec![],
        };
        let payload = true_cost_statement_summary_payload_json(
            "org\"\\\n\u{e9}",
            "location\\\t",
            None,
            None,
            &snapshot.statement,
        );
        assert_eq!(
            payload,
            "{\"schema\":\"true_cost_statement_summary.v1\",\"organization_id\":\"org\\\"\\\\\\u000a\u{e9}\",\"location_id\":\"location\\\\\\u0009\",\"period_start_ns\":null,\"period_end_ns\":null,\"market_cost_cents\":\"0\",\"market_revenue_cents\":\"0\",\"market_profit_cents\":\"0\",\"hidden_costs_cents\":\"0\",\"natural_capital_cents\":\"0\",\"social_capital_cents\":\"0\",\"true_profit_cents\":\"0\",\"source_entry_limit\":512}"
        );
        let source = true_cost_statement_source_json("org", "loc", None, None, &snapshot.entries);
        assert_eq!(
            source,
            "{\"schema\":\"true_cost_statement_source.v1\",\"organization_id\":\"org\",\"location_id\":\"loc\",\"period_start_ns\":null,\"period_end_ns\":null,\"source_method\":\"get_true_cost_statement\",\"source_entry_limit\":512,\"entries\":[]}"
        );
    }

    #[test]
    fn metric_values_summary_scope_key_payload_source_and_digest_vectors() {
        let scope = metric_values_summary_scope_json("org-1", "location-1", Some(100), Some(200));
        assert_eq!(
            scope,
            "{\"schema\":\"metrics_summary_scope.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"period_start_ns\":100,\"period_end_ns\":200}"
        );
        let key = metric_values_summary_projection_key("org-1", "location-1", Some(100), Some(200));
        assert_eq!(
            key,
            "metrics-summary-v1:4a64ca0dec2852004eeff506349b4fa080d1c6c4e853aaaec23a6cd7b530d6c4"
        );
        assert_eq!(key.len(), 83);
        assert_eq!(
            metric_values_summary_projection_key("org-1", "location-1", None, None),
            "metrics-summary-v1:22f58be01494d64b7db698217493219e87ec8049071a92b2d90eadc7a151ff19"
        );
        let entries = vec![
            MetricValuesSummaryEntry {
                value_id: "metric-0000000000000002".into(),
                metric_key: "loss_rate_pct".into(),
                formula_version: 1,
                value: Some(666),
                unit: "percent".into(),
                scale: 2,
                period_start_ns: Some(1),
                period_end_ns: Some(2),
                input_digest: "a".repeat(64),
            },
            MetricValuesSummaryEntry {
                value_id: "metric-0000000000000001".into(),
                metric_key: "loss_rate_pct".into(),
                formula_version: 1,
                value: None,
                unit: "percent".into(),
                scale: 2,
                period_start_ns: None,
                period_end_ns: None,
                input_digest: "b".repeat(64),
            },
        ];
        let payload = metric_values_summary_payload_json(
            "org-1",
            "location-1",
            Some(100),
            Some(200),
            &entries,
        );
        assert_eq!(
            payload,
            format!(
                "{{\"schema\":\"metrics_summary.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"period_start_ns\":100,\"period_end_ns\":200,\"source_entry_limit\":512,\"entries\":[{{\"value_id\":\"metric-0000000000000001\",\"metric_key\":\"loss_rate_pct\",\"formula_version\":1,\"value\":null,\"unit\":\"percent\",\"scale\":2,\"period_start_ns\":null,\"period_end_ns\":null,\"input_digest\":\"{}\",\"status\":\"verified\"}},{{\"value_id\":\"metric-0000000000000002\",\"metric_key\":\"loss_rate_pct\",\"formula_version\":1,\"value\":\"666\",\"unit\":\"percent\",\"scale\":2,\"period_start_ns\":1,\"period_end_ns\":2,\"input_digest\":\"{}\",\"status\":\"verified\"}}]}}",
                "b".repeat(64),
                "a".repeat(64)
            )
        );
        let source = metric_values_summary_source_json(
            "org-1",
            "location-1",
            Some(100),
            Some(200),
            &entries,
        );
        assert_eq!(
            source,
            format!(
                "{{\"schema\":\"metrics_summary_source.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"period_start_ns\":100,\"period_end_ns\":200,\"source_method\":\"analytics_metric_values_summary\",\"source_entry_limit\":512,\"entries\":[{{\"value_id\":\"metric-0000000000000001\",\"metric_key\":\"loss_rate_pct\",\"formula_version\":1,\"value\":null,\"unit\":\"percent\",\"scale\":2,\"period_start_ns\":null,\"period_end_ns\":null,\"input_digest\":\"{}\",\"status\":\"verified\"}},{{\"value_id\":\"metric-0000000000000002\",\"metric_key\":\"loss_rate_pct\",\"formula_version\":1,\"value\":\"666\",\"unit\":\"percent\",\"scale\":2,\"period_start_ns\":1,\"period_end_ns\":2,\"input_digest\":\"{}\",\"status\":\"verified\"}}]}}",
                "b".repeat(64),
                "a".repeat(64)
            )
        );
        let digests =
            metric_values_summary_digests("org-1", "location-1", Some(100), Some(200), &entries);
        assert_eq!(
            digests.payload_digest,
            "da6e27fa25e6071bc9f84a3c10d4a49a80101e133c5fc696f202da6b03783d63"
        );
        assert_eq!(
            digests.source_digest,
            "f247da9c0e9311fa4a57a19542fee1380953ac24b249a64fefb22c2bd90618bc"
        );
        assert_eq!(
            parse_metric_values_summary_line(&format!(
                "metric-0000000000000001|loss_rate_pct|1||percent|2|||{}",
                "b".repeat(64)
            ))
            .unwrap(),
            entries[1]
        );
        assert_eq!(
            parse_metric_values_summary_line(&format!(
                "metric-0000000000000002|loss_rate_pct|1|666|percent|2|1|2|{}",
                "a".repeat(64)
            ))
            .unwrap(),
            entries[0]
        );
        assert!(parse_metric_values_summary_line("bad|row").is_err());
        let mut projection = projection(ProjectionVisibility::Private, false, None);
        projection.kind = ProjectionKind::VerifiedMetricValuesSummary;
        assert!(projection.public_projection().is_none());
    }

    #[test]
    fn harvest_loss_summary_scope_key_payload_source_and_digest_vectors() {
        let scope = harvest_loss_summary_scope_json(
            "org-1",
            "location-1",
            Some("2026-01-01"),
            Some("2026-12-31"),
        );
        assert_eq!(
            scope,
            "{\"schema\":\"harvest_loss_summary_scope.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"harvest_date_from\":\"2026-01-01\",\"harvest_date_to\":\"2026-12-31\"}"
        );
        let key = harvest_loss_summary_projection_key(
            "org-1",
            "location-1",
            Some("2026-01-01"),
            Some("2026-12-31"),
        );
        assert_eq!(
            key,
            "harvest-loss-summary-v1:fd0d0ac847a5eb3ac10604cb8d4d2cb196fc356c8afda4bd123317652deb7671"
        );
        assert_eq!(key.len(), 88);
        assert_eq!(
            harvest_loss_summary_projection_key("org-1", "location-1", None, None),
            "harvest-loss-summary-v1:9892fb83419b5b719a907b9b23370327ebdeb2642e93ea482a655ad9b31d6294"
        );
        let entries = vec![
            HarvestLossSummaryEntry {
                harvest_key: "harvest-2".into(),
                harvest_date: "2026-03-15".into(),
                quantity: 1500,
                unit: "kg".into(),
                loss_quantity: Some(100),
                loss_estimated_value_hundredths: Some(2500),
                loss_unit: Some("kg".into()),
                status: "published".into(),
            },
            HarvestLossSummaryEntry {
                harvest_key: "harvest-1".into(),
                harvest_date: "2026-02-01".into(),
                quantity: 900,
                unit: "tonnes".into(),
                loss_quantity: None,
                loss_estimated_value_hundredths: None,
                loss_unit: None,
                status: "verified".into(),
            },
        ];
        let payload = harvest_loss_summary_payload_json(
            "org-1",
            "location-1",
            Some("2026-01-01"),
            Some("2026-12-31"),
            &entries,
        );
        assert_eq!(
            payload,
            "{\"schema\":\"harvest_loss_summary.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"harvest_date_from\":\"2026-01-01\",\"harvest_date_to\":\"2026-12-31\",\"source_entry_limit\":512,\"entries\":[{\"harvest_key\":\"harvest-1\",\"harvest_date\":\"2026-02-01\",\"quantity\":\"900\",\"unit\":\"tonnes\",\"loss_quantity\":null,\"loss_estimated_value_hundredths\":null,\"loss_unit\":null,\"status\":\"verified\"},{\"harvest_key\":\"harvest-2\",\"harvest_date\":\"2026-03-15\",\"quantity\":\"1500\",\"unit\":\"kg\",\"loss_quantity\":\"100\",\"loss_estimated_value_hundredths\":\"2500\",\"loss_unit\":\"kg\",\"status\":\"published\"}]}"
        );
        let source = harvest_loss_summary_source_json(
            "org-1",
            "location-1",
            Some("2026-01-01"),
            Some("2026-12-31"),
            &entries,
        );
        assert_eq!(
            source,
            "{\"schema\":\"harvest_loss_summary_source.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"harvest_date_from\":\"2026-01-01\",\"harvest_date_to\":\"2026-12-31\",\"source_method\":\"analytics_harvest_loss_summary\",\"source_entry_limit\":512,\"entries\":[{\"harvest_key\":\"harvest-1\",\"harvest_date\":\"2026-02-01\",\"quantity\":\"900\",\"unit\":\"tonnes\",\"loss_quantity\":null,\"loss_estimated_value_hundredths\":null,\"loss_unit\":null,\"status\":\"verified\"},{\"harvest_key\":\"harvest-2\",\"harvest_date\":\"2026-03-15\",\"quantity\":\"1500\",\"unit\":\"kg\",\"loss_quantity\":\"100\",\"loss_estimated_value_hundredths\":\"2500\",\"loss_unit\":\"kg\",\"status\":\"published\"}]}"
        );
        let digests = harvest_loss_summary_digests(
            "org-1",
            "location-1",
            Some("2026-01-01"),
            Some("2026-12-31"),
            &entries,
        );
        assert_eq!(
            digests.payload_digest,
            "fe1aa2d2fc923214ea5a538a1705dfa563c203d6700a57158bee20fd1c17d8cd"
        );
        assert_eq!(
            digests.source_digest,
            "118543346942b26823ee1f233c821ab0a4cf04775cad918515964579040319bb"
        );
        let weird_key = "harvest|α:1";
        let line = format!(
            "{}:{}|2026-02-01|900|tonnes||||verified",
            weird_key.len(),
            weird_key
        );
        let parsed = parse_harvest_loss_summary_line(&line).unwrap();
        assert_eq!(parsed.harvest_key, weird_key);
        assert_eq!(parsed.quantity, 900);
        assert_eq!(parsed.loss_quantity, None);
        assert_eq!(parsed.status, "verified");
        assert!(parse_harvest_loss_summary_line("1:a|bad").is_err());
        assert_eq!(checked_harvest_date(" 2028-02-29 ").unwrap(), "2028-02-29");
        assert!(checked_harvest_date("2027-02-29").is_err());
        assert!(checked_harvest_date("0000-01-01").is_err());
        let mut projection = projection(ProjectionVisibility::Private, false, None);
        projection.kind = ProjectionKind::HarvestLossSummary;
        assert!(projection.public_projection().is_none());
    }

    #[test]
    fn traceability_summary_scope_key_payload_source_and_digest_vectors() {
        let scope = traceability_summary_scope_json(
            "org-1",
            "location-1",
            Some("2026-01-01"),
            Some("2026-12-31"),
        );
        assert_eq!(
            scope,
            "{\"schema\":\"traceability_summary_scope.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"harvest_date_from\":\"2026-01-01\",\"harvest_date_to\":\"2026-12-31\"}"
        );
        let key = traceability_summary_projection_key(
            "org-1",
            "location-1",
            Some("2026-01-01"),
            Some("2026-12-31"),
        );
        assert_eq!(
            key,
            "traceability-summary-v1:85c6e523dcf047f4f4727bea967d2816ca9d2fbf0877bc61761e6c5b0639e955"
        );
        assert_eq!(key.len(), 88);
        assert_eq!(
            traceability_summary_projection_key("org-1", "location-1", None, None),
            "traceability-summary-v1:24f9b88307f1985b5f04e8323e4b93f242054feb0d21f3f4fff78095cd4a03bf"
        );
        let batches = vec![
            TraceabilitySummaryBatchEntry {
                batch_key: "batch-2".into(),
                name: "Adelphi lot 2".into(),
                plot_id: Some("plot-1".into()),
                crop_cycle_id: None,
                harvest_key: None,
                quantity: 1500,
                unit: "kg".into(),
                harvest_date: "2026-03-15".into(),
                crop_name: None,
                variety: Some("white".into()),
                organic: Some(false),
                expiry_date: Some("2026-06-30".into()),
                origin_farm_name: Some("Adelphi Farm".into()),
                status: "delivered".into(),
            },
            TraceabilitySummaryBatchEntry {
                batch_key: "batch-1".into(),
                name: "Adelphi lot 1".into(),
                plot_id: None,
                crop_cycle_id: Some("cycle-1".into()),
                harvest_key: Some("harvest-1".into()),
                quantity: 900,
                unit: "tonnes".into(),
                harvest_date: "2026-02-01".into(),
                crop_name: Some("maize".into()),
                variety: None,
                organic: Some(true),
                expiry_date: None,
                origin_farm_name: None,
                status: "active".into(),
            },
        ];
        let certificates = vec![
            TraceabilitySummaryCertificateEntry {
                event_key: "batch-2:certificate:cert:2".into(),
                batch_key: "batch-2".into(),
                certificate_key: "cert-2".into(),
                name: "Export cert".into(),
                issuing_body: "KEBS".into(),
                certificate_number: Some("KE-42".into()),
                issued_date: "2026-02-01".into(),
                expiry_date: Some("2026-12-31".into()),
                scope: Some("export".into()),
                scope_areas: vec!["north".into(), "south".into()],
                status: "verified".into(),
            },
            TraceabilitySummaryCertificateEntry {
                event_key: "batch-1:certificate:cert:1".into(),
                batch_key: "batch-1".into(),
                certificate_key: "cert-1".into(),
                name: "Organic cert".into(),
                issuing_body: "KCB".into(),
                certificate_number: None,
                issued_date: "2026-01-15".into(),
                expiry_date: None,
                scope: None,
                scope_areas: vec![],
                status: "pending".into(),
            },
        ];
        let payload = traceability_summary_payload_json(
            "org-1",
            "location-1",
            Some("2026-01-01"),
            Some("2026-12-31"),
            &batches,
            &certificates,
        );
        assert_eq!(
            payload,
            "{\"schema\":\"traceability_summary.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"harvest_date_from\":\"2026-01-01\",\"harvest_date_to\":\"2026-12-31\",\"source_entry_limit\":512,\"batches\":[{\"batch_key\":\"batch-1\",\"name\":\"Adelphi lot 1\",\"plot_id\":null,\"crop_cycle_id\":\"cycle-1\",\"harvest_key\":\"harvest-1\",\"quantity\":\"900\",\"unit\":\"tonnes\",\"harvest_date\":\"2026-02-01\",\"crop_name\":\"maize\",\"variety\":null,\"organic\":true,\"expiry_date\":null,\"origin_farm_name\":null,\"status\":\"active\"},{\"batch_key\":\"batch-2\",\"name\":\"Adelphi lot 2\",\"plot_id\":\"plot-1\",\"crop_cycle_id\":null,\"harvest_key\":null,\"quantity\":\"1500\",\"unit\":\"kg\",\"harvest_date\":\"2026-03-15\",\"crop_name\":null,\"variety\":\"white\",\"organic\":false,\"expiry_date\":\"2026-06-30\",\"origin_farm_name\":\"Adelphi Farm\",\"status\":\"delivered\"}],\"certificates\":[{\"event_key\":\"batch-1:certificate:cert:1\",\"batch_key\":\"batch-1\",\"certificate_key\":\"cert-1\",\"name\":\"Organic cert\",\"issuing_body\":\"KCB\",\"certificate_number\":null,\"issued_date\":\"2026-01-15\",\"expiry_date\":null,\"scope\":null,\"scope_areas\":[],\"status\":\"pending\"},{\"event_key\":\"batch-2:certificate:cert:2\",\"batch_key\":\"batch-2\",\"certificate_key\":\"cert-2\",\"name\":\"Export cert\",\"issuing_body\":\"KEBS\",\"certificate_number\":\"KE-42\",\"issued_date\":\"2026-02-01\",\"expiry_date\":\"2026-12-31\",\"scope\":\"export\",\"scope_areas\":[\"north\",\"south\"],\"status\":\"verified\"}]}"
        );
        let source = traceability_summary_source_json(
            "org-1",
            "location-1",
            Some("2026-01-01"),
            Some("2026-12-31"),
            &batches,
            &certificates,
        );
        assert_eq!(
            source,
            "{\"schema\":\"traceability_summary_source.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"harvest_date_from\":\"2026-01-01\",\"harvest_date_to\":\"2026-12-31\",\"source_method\":\"analytics_traceability_summary\",\"source_entry_limit\":512,\"batches\":[{\"batch_key\":\"batch-1\",\"name\":\"Adelphi lot 1\",\"plot_id\":null,\"crop_cycle_id\":\"cycle-1\",\"harvest_key\":\"harvest-1\",\"quantity\":\"900\",\"unit\":\"tonnes\",\"harvest_date\":\"2026-02-01\",\"crop_name\":\"maize\",\"variety\":null,\"organic\":true,\"expiry_date\":null,\"origin_farm_name\":null,\"status\":\"active\"},{\"batch_key\":\"batch-2\",\"name\":\"Adelphi lot 2\",\"plot_id\":\"plot-1\",\"crop_cycle_id\":null,\"harvest_key\":null,\"quantity\":\"1500\",\"unit\":\"kg\",\"harvest_date\":\"2026-03-15\",\"crop_name\":null,\"variety\":\"white\",\"organic\":false,\"expiry_date\":\"2026-06-30\",\"origin_farm_name\":\"Adelphi Farm\",\"status\":\"delivered\"}],\"certificates\":[{\"event_key\":\"batch-1:certificate:cert:1\",\"batch_key\":\"batch-1\",\"certificate_key\":\"cert-1\",\"name\":\"Organic cert\",\"issuing_body\":\"KCB\",\"certificate_number\":null,\"issued_date\":\"2026-01-15\",\"expiry_date\":null,\"scope\":null,\"scope_areas\":[],\"status\":\"pending\"},{\"event_key\":\"batch-2:certificate:cert:2\",\"batch_key\":\"batch-2\",\"certificate_key\":\"cert-2\",\"name\":\"Export cert\",\"issuing_body\":\"KEBS\",\"certificate_number\":\"KE-42\",\"issued_date\":\"2026-02-01\",\"expiry_date\":\"2026-12-31\",\"scope\":\"export\",\"scope_areas\":[\"north\",\"south\"],\"status\":\"verified\"}]}"
        );
        let digests = traceability_summary_digests(
            "org-1",
            "location-1",
            Some("2026-01-01"),
            Some("2026-12-31"),
            &batches,
            &certificates,
        );
        assert_eq!(
            digests.payload_digest,
            "7d349fb6b315fc188451acbcecb356944ec9fb752744cb1879357ecb2601677e"
        );
        assert_eq!(
            digests.source_digest,
            "31813e19220870e97a174dc98a7f5c66b97fb7e985f35a77715315d33433902f"
        );
        assert_eq!(
            checked_traceability_date(" 2028-02-29 ").unwrap(),
            "2028-02-29"
        );
        assert!(checked_traceability_date("2027-02-29").is_err());
        assert!(checked_traceability_date("0000-01-01").is_err());
        let mut projection = projection(ProjectionVisibility::Private, false, None);
        projection.kind = ProjectionKind::TraceabilityBatchCertificateSummary;
        assert!(projection.public_projection().is_none());
    }
    #[test]
    fn forms_capital_summary_scope_key_payload_source_and_digest_vectors() {
        let scope = forms_capital_summary_scope_json("org-1", "location-1");
        assert_eq!(
            scope,
            "{\"schema\":\"forms_capital_summary_scope.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\"}"
        );
        let key = forms_capital_summary_projection_key("org-1", "location-1");
        assert_eq!(
            key,
            "forms-capital-v1:73375e8b48a4676bf15ef9c2d26fa08cce414be3914dfc351a711ef19715eeef"
        );
        assert_eq!(key.len(), 81);
        let valuations = vec![
            FormsCapitalValuationEntry {
                valuation_key: "valuation-2".into(),
                form: "social".into(),
                period_start_ns: 3,
                period_end_ns: 4,
                quantity_scaled: 900,
                unit: "hours".into(),
                total_value_cents: 5000,
                valuation_method: "willingness_to_pay".into(),
                status: "verified".into(),
            },
            FormsCapitalValuationEntry {
                valuation_key: "valuation-1".into(),
                form: "natural".into(),
                period_start_ns: 1,
                period_end_ns: 2,
                quantity_scaled: 1500,
                unit: "kg".into(),
                total_value_cents: 12500,
                valuation_method: "market_price".into(),
                status: "published".into(),
            },
        ];
        let capacity_assessments = vec![
            FormsCapitalCapacityEntry {
                assessment_key: "assessment-2".into(),
                form: "human".into(),
                period_start_ns: 3,
                period_end_ns: 4,
                stock_scaled: 500,
                output_capacity_scaled: 150,
                mobilization_pct_scaled: None,
            },
            FormsCapitalCapacityEntry {
                assessment_key: "assessment-1".into(),
                form: "natural".into(),
                period_start_ns: 1,
                period_end_ns: 2,
                stock_scaled: 100,
                output_capacity_scaled: 50,
                mobilization_pct_scaled: Some(25),
            },
        ];
        let diversion_observations = vec![FormsCapitalDiversionEntry {
            observation_key: format!("observation-{}", 1),
            form: "financial".into(),
            period_start_ns: 1,
            period_end_ns: 2,
            consumption_cents: 1000,
            reinvestment_cents: 250,
            diversion_index_scaled: Some(25),
        }];
        let capture_risks = vec![FormsCapitalRiskEntry {
            risk_key: "risk-1".into(),
            form: "manufactured".into(),
            level: "high".into(),
        }];
        let payload = forms_capital_summary_payload_json(
            "org-1",
            "location-1",
            &valuations,
            &capacity_assessments,
            &diversion_observations,
            &capture_risks,
        );
        assert_eq!(
            payload,
            "{\"schema\":\"forms_capital_summary.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"source_entry_limit\":512,\"valuations\":[{\"valuation_key\":\"valuation-1\",\"form\":\"natural\",\"period_start_ns\":1,\"period_end_ns\":2,\"quantity_scaled\":\"1500\",\"unit\":\"kg\",\"total_value_cents\":\"12500\",\"valuation_method\":\"market_price\",\"status\":\"published\"},{\"valuation_key\":\"valuation-2\",\"form\":\"social\",\"period_start_ns\":3,\"period_end_ns\":4,\"quantity_scaled\":\"900\",\"unit\":\"hours\",\"total_value_cents\":\"5000\",\"valuation_method\":\"willingness_to_pay\",\"status\":\"verified\"}],\"capacity_assessments\":[{\"assessment_key\":\"assessment-1\",\"form\":\"natural\",\"period_start_ns\":1,\"period_end_ns\":2,\"stock_scaled\":\"100\",\"output_capacity_scaled\":\"50\",\"mobilization_pct_scaled\":\"25\"},{\"assessment_key\":\"assessment-2\",\"form\":\"human\",\"period_start_ns\":3,\"period_end_ns\":4,\"stock_scaled\":\"500\",\"output_capacity_scaled\":\"150\",\"mobilization_pct_scaled\":null}],\"diversion_observations\":[{\"observation_key\":\"observation-1\",\"form\":\"financial\",\"period_start_ns\":1,\"period_end_ns\":2,\"consumption_cents\":\"1000\",\"reinvestment_cents\":\"250\",\"diversion_index_scaled\":\"25\"}],\"capture_risks\":[{\"risk_key\":\"risk-1\",\"form\":\"manufactured\",\"level\":\"high\"}]}"
        );
        let source = forms_capital_summary_source_json(
            "org-1",
            "location-1",
            &valuations,
            &capacity_assessments,
            &diversion_observations,
            &capture_risks,
        );
        assert_eq!(
            source,
            "{\"schema\":\"forms_capital_summary_source.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"source_method\":\"forms_analytics_capital_summary\",\"source_entry_limit\":512,\"valuations\":[{\"valuation_key\":\"valuation-1\",\"form\":\"natural\",\"period_start_ns\":1,\"period_end_ns\":2,\"quantity_scaled\":\"1500\",\"unit\":\"kg\",\"total_value_cents\":\"12500\",\"valuation_method\":\"market_price\",\"status\":\"published\"},{\"valuation_key\":\"valuation-2\",\"form\":\"social\",\"period_start_ns\":3,\"period_end_ns\":4,\"quantity_scaled\":\"900\",\"unit\":\"hours\",\"total_value_cents\":\"5000\",\"valuation_method\":\"willingness_to_pay\",\"status\":\"verified\"}],\"capacity_assessments\":[{\"assessment_key\":\"assessment-1\",\"form\":\"natural\",\"period_start_ns\":1,\"period_end_ns\":2,\"stock_scaled\":\"100\",\"output_capacity_scaled\":\"50\",\"mobilization_pct_scaled\":\"25\"},{\"assessment_key\":\"assessment-2\",\"form\":\"human\",\"period_start_ns\":3,\"period_end_ns\":4,\"stock_scaled\":\"500\",\"output_capacity_scaled\":\"150\",\"mobilization_pct_scaled\":null}],\"diversion_observations\":[{\"observation_key\":\"observation-1\",\"form\":\"financial\",\"period_start_ns\":1,\"period_end_ns\":2,\"consumption_cents\":\"1000\",\"reinvestment_cents\":\"250\",\"diversion_index_scaled\":\"25\"}],\"capture_risks\":[{\"risk_key\":\"risk-1\",\"form\":\"manufactured\",\"level\":\"high\"}]}"
        );
        let digests = forms_capital_summary_digests(
            "org-1",
            "location-1",
            &valuations,
            &capacity_assessments,
            &diversion_observations,
            &capture_risks,
        );
        assert_eq!(
            digests.payload_digest,
            "69c90849cb3e82883ed0bd9046fb41e832ea6307196ccd2e8752c50d214a398e"
        );
        assert_eq!(
            digests.source_digest,
            "cbc7196c33060f911978754d0257847c440b25bf185d715e1e6c523d001aa59f"
        );
        let mut projection = projection(ProjectionVisibility::Private, false, None);
        projection.kind = ProjectionKind::FormsCapitalSummary;
        assert!(projection.public_projection().is_none());
    }
    #[test]
    fn workflow_outbox_summary_scope_key_payload_source_and_digest_vectors() {
        let scope = workflow_outbox_summary_scope_json("org-1");
        assert_eq!(
            scope,
            "{\"schema\":\"workflows_outbox_scope.v1\",\"organization_id\":\"org-1\"}"
        );
        let key = workflow_outbox_summary_projection_key("org-1");
        assert_eq!(
            key,
            "workflows-outbox-v1:4d6d9abeda43eed97f3870a9efa65bd1d4987315eb24a507c9fa95f389ffedff"
        );
        assert_eq!(key.len(), 84);
        let schedules = vec![
            WorkflowOutboxScheduleEntry {
                run_id: "run-2".into(),
                definition_id: "definition-2".into(),
                due_at_ns: 200,
                attempts: 1,
                status: "leased".into(),
                lease_expires_at_ns: Some(250),
                created_at_ns: 20,
                updated_at_ns: 30,
            },
            WorkflowOutboxScheduleEntry {
                run_id: "run-1".into(),
                definition_id: "definition-1".into(),
                due_at_ns: 100,
                attempts: 0,
                status: "pending".into(),
                lease_expires_at_ns: None,
                created_at_ns: 10,
                updated_at_ns: 10,
            },
        ];
        let outbox = vec![
            WorkflowOutboxEventEntry {
                event_id: "e-2".into(),
                idempotency_key: "idem-2".into(),
                schema_version: 1,
                payload_digest: "b".repeat(64),
                originating_workflow: Some("workflow-1".into()),
                status: "delivered".into(),
                attempts: 2,
                max_attempts: 3,
                due_at_ns: 200,
                poisoned: false,
                lease_expires_at_ns: None,
                created_at_ns: 20,
                updated_at_ns: 40,
                delivered_at_ns: Some(40),
                source_table: Some("workflow_schedule".into()),
                source_id: Some("run-1".into()),
            },
            WorkflowOutboxEventEntry {
                event_id: "e-1".into(),
                idempotency_key: "idem-1".into(),
                schema_version: 1,
                payload_digest: "a".repeat(64),
                originating_workflow: None,
                status: "pending".into(),
                attempts: 0,
                max_attempts: 3,
                due_at_ns: 100,
                poisoned: false,
                lease_expires_at_ns: None,
                created_at_ns: 10,
                updated_at_ns: 10,
                delivered_at_ns: None,
                source_table: None,
                source_id: None,
            },
        ];
        let payload = workflow_outbox_summary_payload_json("org-1", &schedules, &outbox);
        assert_eq!(
            payload,
            format!(
                "{{\"schema\":\"workflows_outbox.v1\",\"organization_id\":\"org-1\",\"source_entry_limit\":512,\"schedules\":[{{\"run_id\":\"run-1\",\"definition_id\":\"definition-1\",\"due_at_ns\":100,\"attempts\":0,\"status\":\"pending\",\"lease_expires_at_ns\":null,\"created_at_ns\":10,\"updated_at_ns\":10}},{{\"run_id\":\"run-2\",\"definition_id\":\"definition-2\",\"due_at_ns\":200,\"attempts\":1,\"status\":\"leased\",\"lease_expires_at_ns\":250,\"created_at_ns\":20,\"updated_at_ns\":30}}],\"outbox\":[{{\"event_id\":\"e-1\",\"idempotency_key\":\"idem-1\",\"schema_version\":1,\"payload_digest\":\"{}\",\"originating_workflow\":null,\"status\":\"pending\",\"attempts\":0,\"max_attempts\":3,\"due_at_ns\":100,\"poisoned\":false,\"lease_expires_at_ns\":null,\"created_at_ns\":10,\"updated_at_ns\":10,\"delivered_at_ns\":null,\"source_table\":null,\"source_id\":null}},{{\"event_id\":\"e-2\",\"idempotency_key\":\"idem-2\",\"schema_version\":1,\"payload_digest\":\"{}\",\"originating_workflow\":\"workflow-1\",\"status\":\"delivered\",\"attempts\":2,\"max_attempts\":3,\"due_at_ns\":200,\"poisoned\":false,\"lease_expires_at_ns\":null,\"created_at_ns\":20,\"updated_at_ns\":40,\"delivered_at_ns\":40,\"source_table\":\"workflow_schedule\",\"source_id\":\"run-1\"}}]}}",
                "a".repeat(64),
                "b".repeat(64)
            )
        );
        let source = workflow_outbox_summary_source_json("org-1", &schedules, &outbox);
        assert!(source.starts_with(
            "{\"schema\":\"workflows_outbox_source.v1\",\"organization_id\":\"org-1\",\"source_method\":\"analytics_workflow_outbox_summary\",\"source_entry_limit\":512,\"schedules\":["
        ));
        let digests = workflow_outbox_summary_digests("org-1", &schedules, &outbox);
        assert_eq!(
            digests.payload_digest,
            "3389fd9c9b481827bc99542e9d8dac46c6e7990dc7500ea7b6c03b5e5d886b53"
        );
        assert_eq!(
            digests.source_digest,
            "b16b44c6b08ed6fd28523dad2b42c86f81cd765bbda9436e25b82450389cf137"
        );
        let mut projection = projection(ProjectionVisibility::Private, false, None);
        projection.kind = ProjectionKind::WorkflowOutboxSummary;
        assert!(projection.public_projection().is_none());
    }

    #[test]
    fn provider_operations_summary_scope_key_payload_source_and_digest_vectors() {
        let scope = provider_operations_summary_scope_json("org-1", "location-1");
        assert_eq!(
            scope,
            "{\"schema\":\"provider_operations_scope.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\"}"
        );
        let key = provider_operations_summary_projection_key("org-1", "location-1");
        assert_eq!(
            key,
            "provider-operations-v1:47bf4197cc400eedf4ef8c01c554be6e768dec4465b0de8d8413575c097ffeb3"
        );
        assert_eq!(key.len(), 87);
        let configs = vec![
            ProviderOperationsConfigEntry {
                provider_id: "provider-2".into(),
                kind: "chain_read".into(),
                enabled: false,
                max_payload_bytes: 1024,
                timeout_seconds: 5,
                created_at_ns: 20,
                updated_at_ns: 30,
            },
            ProviderOperationsConfigEntry {
                provider_id: "provider-1".into(),
                kind: "webhook_alert".into(),
                enabled: true,
                max_payload_bytes: 4096,
                timeout_seconds: 30,
                created_at_ns: 10,
                updated_at_ns: 10,
            },
        ];
        let requests = vec![
            ProviderOperationsRequestEntry {
                provider_id: "provider-2".into(),
                request_idempotency_key: "idem-2".into(),
                operation: "query".into(),
                payload_digest: "d".repeat(64),
                payload_bytes: 256,
                state: "requires_human".into(),
                reconciliation_result: "unknown".into(),
                human_disposition: "required".into(),
                retry_decision: "human".into(),
                human_review_disposition: Some("approved_replay".into()),
                reviewed_at_ns: Some(220),
                recorded_at_ns: 200,
                observed_at_ns: 201,
            },
            ProviderOperationsRequestEntry {
                provider_id: "provider-1".into(),
                request_idempotency_key: "idem-1".into(),
                operation: "deliver".into(),
                payload_digest: "c".repeat(64),
                payload_bytes: 512,
                state: "confirmed".into(),
                reconciliation_result: "not_required".into(),
                human_disposition: "not_required".into(),
                retry_decision: "no_retry".into(),
                human_review_disposition: None,
                reviewed_at_ns: None,
                recorded_at_ns: 100,
                observed_at_ns: 101,
            },
        ];
        let payload =
            provider_operations_summary_payload_json("org-1", "location-1", &configs, &requests);
        assert_eq!(
            payload,
            format!(
                "{{\"schema\":\"provider_operations.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"source_entry_limit\":512,\"configs\":[{{\"provider_id\":\"provider-1\",\"kind\":\"webhook_alert\",\"enabled\":true,\"max_payload_bytes\":4096,\"timeout_seconds\":30,\"created_at_ns\":10,\"updated_at_ns\":10}},{{\"provider_id\":\"provider-2\",\"kind\":\"chain_read\",\"enabled\":false,\"max_payload_bytes\":1024,\"timeout_seconds\":5,\"created_at_ns\":20,\"updated_at_ns\":30}}],\"requests\":[{{\"provider_id\":\"provider-1\",\"request_idempotency_key\":\"idem-1\",\"operation\":\"deliver\",\"payload_digest\":\"{}\",\"payload_bytes\":512,\"state\":\"confirmed\",\"reconciliation_result\":\"not_required\",\"human_disposition\":\"not_required\",\"retry_decision\":\"no_retry\",\"human_review_disposition\":null,\"reviewed_at_ns\":null,\"recorded_at_ns\":100,\"observed_at_ns\":101}},{{\"provider_id\":\"provider-2\",\"request_idempotency_key\":\"idem-2\",\"operation\":\"query\",\"payload_digest\":\"{}\",\"payload_bytes\":256,\"state\":\"requires_human\",\"reconciliation_result\":\"unknown\",\"human_disposition\":\"required\",\"retry_decision\":\"human\",\"human_review_disposition\":\"approved_replay\",\"reviewed_at_ns\":220,\"recorded_at_ns\":200,\"observed_at_ns\":201}}]}}",
                "c".repeat(64),
                "d".repeat(64)
            )
        );
        let source =
            provider_operations_summary_source_json("org-1", "location-1", &configs, &requests);
        assert!(source.starts_with(
            "{\"schema\":\"provider_operations_source.v1\",\"organization_id\":\"org-1\",\"location_id\":\"location-1\",\"source_method\":\"provider_analytics_operations_summary\",\"source_entry_limit\":512,\"configs\":["
        ));
        let digests =
            provider_operations_summary_digests("org-1", "location-1", &configs, &requests);
        assert_eq!(
            digests.payload_digest,
            "ca3ac96a47fca374c80b47f376c3ff45f5dc0552a34decf44073e7881eae3183"
        );
        assert_eq!(
            digests.source_digest,
            "c6077dabbf33969fdfe96f0521ed5e3d650e2041d49ad4c21cf1ae662d70b4a0"
        );
        let mut projection = projection(ProjectionVisibility::Private, false, None);
        projection.kind = ProjectionKind::ProviderOperationsSummary;
        assert!(projection.public_projection().is_none());
    }
}
