//! Pure true-cost accounting: checked USD-cent arithmetic, verified inputs,
//! independent human verification, append-only lifecycle + reconciliation.
//!
//! Repository rule `services/analytics/true_cost_accounting.py`:
//! `market_profit = revenue - costs`;
//! `true_profit = market_profit - hidden_costs + natural_capital + social_capital`.
//! Inputs must be verified/published in the legacy query; no agents verify;
//! no currency conversion, no float, no 8 Forms, no credit, no payment, no
//! attestation, no reserve spend, no automatic valuation, no production claim.

use serde::{Deserialize, Serialize};

pub const MAX_ID_BYTES: usize = 120;
pub const MAX_TEXT_BYTES: usize = 4_096;
pub const MAX_EVIDENCE_REFS: usize = 32;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TrueCostError {
    InvalidInput(String),
    InvalidTransition {
        from: &'static str,
        to: &'static str,
    },
    Overflow,
    SelfReview,
    OverAllocated,
}

impl TrueCostError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(m) => m.clone(),
            Self::InvalidTransition { from, to } => {
                format!("true-cost transition {from}->{to} is not allowed")
            }
            Self::Overflow => "true-cost arithmetic overflow".to_owned(),
            Self::SelfReview => "creator cannot verify or approve own record".to_owned(),
            Self::OverAllocated => "allocated amount cannot exceed source amount".to_owned(),
        }
    }
}

fn text(value: &str, field: &str, max: usize) -> Result<String, TrueCostError> {
    let v = value.trim();
    if v.is_empty() || v.len() > max {
        return Err(TrueCostError::InvalidInput(format!(
            "{field} must contain 1–{max} UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn id(value: &str, field: &str) -> Result<String, TrueCostError> {
    text(value, field, MAX_ID_BYTES)
}
fn optional_id(value: Option<String>, field: &str) -> Result<Option<String>, TrueCostError> {
    match value {
        Some(v) => Ok(Some(id(&v, field)?)),
        None => Ok(None),
    }
}
fn evidence(refs: Vec<String>) -> Result<Vec<String>, TrueCostError> {
    if refs.len() > MAX_EVIDENCE_REFS {
        return Err(TrueCostError::InvalidInput(
            "too many evidence refs".to_owned(),
        ));
    }
    refs.into_iter().map(|v| id(&v, "evidence_ref")).collect()
}
fn version(value: Option<u32>) -> Result<Option<u32>, TrueCostError> {
    if value == Some(0) {
        return Err(TrueCostError::InvalidInput(
            "source_version must be at least 1".to_owned(),
        ));
    }
    Ok(value)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct UsdCents(pub i64);
impl UsdCents {
    pub fn new(cents: i64) -> Self {
        Self(cents)
    }
    pub fn checked_add(self, other: Self) -> Result<Self, TrueCostError> {
        self.0
            .checked_add(other.0)
            .map(Self)
            .ok_or(TrueCostError::Overflow)
    }
    pub fn checked_sub(self, other: Self) -> Result<Self, TrueCostError> {
        self.0
            .checked_sub(other.0)
            .map(Self)
            .ok_or(TrueCostError::Overflow)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum LedgerEntryKind {
    MarketCost,
    MarketRevenue,
    HiddenCost,
    NaturalCapital,
    SocialCapital,
}
impl LedgerEntryKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MarketCost => "market_cost",
            Self::MarketRevenue => "market_revenue",
            Self::HiddenCost => "hidden_cost",
            Self::NaturalCapital => "natural_capital",
            Self::SocialCapital => "social_capital",
        }
    }
}
#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, candid::CandidType,
)]
pub enum LedgerEntryStatus {
    #[default]
    Draft,
    Verified,
    Published,
    Rejected,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum CostCategory {
    Pollution,
    Health,
    Social,
    Environmental,
    Knowledge,
    Intergenerational,
    Other,
}
impl CostCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pollution => "pollution",
            Self::Health => "health",
            Self::Social => "social",
            Self::Environmental => "environmental",
            Self::Knowledge => "knowledge",
            Self::Intergenerational => "intergenerational",
            Self::Other => "other",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum ValuationMethod {
    MarketPrice,
    ReplacementCost,
    DamageCost,
    WillingnessToPay,
    SocialCostOfCarbon,
    BenefitTransfer,
    IntegratedValuation,
    Other,
}
impl ValuationMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MarketPrice => "market_price",
            Self::ReplacementCost => "replacement_cost",
            Self::DamageCost => "damage_cost",
            Self::WillingnessToPay => "willingness_to_pay",
            Self::SocialCostOfCarbon => "social_cost_of_carbon",
            Self::BenefitTransfer => "benefit_transfer",
            Self::IntegratedValuation => "integrated_valuation",
            Self::Other => "other",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct LedgerEntry {
    pub entry_key: String,
    pub kind: LedgerEntryKind,
    pub amount: UsdCents,
    pub location_id: String,
    pub period_start_ns: u64,
    pub period_end_ns: u64,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
    pub evidence_refs: Vec<String>,
    pub cost_category: Option<CostCategory>,
    pub valuation_method: ValuationMethod,
    pub description: Option<String>,
    #[serde(default)]
    pub cost_subcategory: Option<String>,
    #[serde(default)]
    pub affected_population: Option<String>,
    #[serde(default)]
    pub uncertainty_level: Option<String>,
    #[serde(default)]
    pub source_system: Option<String>,
    #[serde(default)]
    pub source_id: Option<String>,
    #[serde(default)]
    pub updated_by: Option<String>,
    pub status: LedgerEntryStatus,
    pub created_by: String,
    pub submitted_by: Option<String>,
    pub reviewed_by: Option<String>,
    pub review_reason: Option<String>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}
impl LedgerEntry {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        entry_key: String,
        kind: LedgerEntryKind,
        amount: UsdCents,
        location_id: String,
        period_start_ns: u64,
        period_end_ns: u64,
        source_record: Option<String>,
        source_version: Option<u32>,
        evidence_refs: Vec<String>,
        cost_category: Option<CostCategory>,
        valuation_method: ValuationMethod,
        description: Option<String>,
        created_by: String,
        created_at_ns: u64,
    ) -> Result<Self, TrueCostError> {
        let entry_key = id(&entry_key, "entry_key")?;
        let location_id = id(&location_id, "location_id")?;
        let source_record = optional_id(source_record, "source_record")?;
        let source_version = version(source_version)?;
        let evidence_refs = evidence(evidence_refs)?;
        let description = match description {
            Some(v) => Some(text(&v, "description", MAX_TEXT_BYTES)?),
            None => None,
        };
        let created_by = id(&created_by, "created_by")?;
        if period_start_ns > period_end_ns {
            return Err(TrueCostError::InvalidInput(
                "period_start must not exceed period_end".to_owned(),
            ));
        }
        if kind == LedgerEntryKind::MarketCost || kind == LedgerEntryKind::MarketRevenue {
            if cost_category.is_some() {
                return Err(TrueCostError::InvalidInput(
                    "market entries cannot have cost_category".to_owned(),
                ));
            }
        } else if cost_category.is_none() {
            return Err(TrueCostError::InvalidInput(
                "non-market entries require cost_category".to_owned(),
            ));
        }
        Ok(Self {
            entry_key,
            kind,
            amount,
            location_id,
            period_start_ns,
            period_end_ns,
            source_record,
            source_version,
            evidence_refs,
            cost_category,
            valuation_method,
            description,
            cost_subcategory: None,
            affected_population: None,
            uncertainty_level: None,
            source_system: None,
            source_id: None,
            updated_by: None,
            status: LedgerEntryStatus::Draft,
            created_by,
            submitted_by: None,
            reviewed_by: None,
            review_reason: None,
            created_at_ns,
            updated_at_ns: created_at_ns,
        })
    }
    fn step(
        &mut self,
        to: LedgerEntryStatus,
        actor: &str,
        reason: Option<&str>,
        now_ns: u64,
    ) -> Result<(), TrueCostError> {
        let actor = id(actor, "actor")?;
        let from = self.status;
        let allowed = match to {
            LedgerEntryStatus::Verified => from == LedgerEntryStatus::Draft,
            LedgerEntryStatus::Published => from == LedgerEntryStatus::Verified,
            LedgerEntryStatus::Rejected => {
                from == LedgerEntryStatus::Draft || from == LedgerEntryStatus::Verified
            }
            LedgerEntryStatus::Draft => from == LedgerEntryStatus::Rejected,
        };
        if !allowed {
            return Err(TrueCostError::InvalidTransition {
                from: format_status(from),
                to: format_status(to),
            });
        }
        if let Some(reason) = reason {
            text(reason, "reason", MAX_TEXT_BYTES)?;
        }
        self.status = to;
        self.updated_at_ns = now_ns;
        let _ = actor;
        Ok(())
    }
    pub fn verify(
        &mut self,
        reviewer: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), TrueCostError> {
        let reviewer = id(reviewer, "reviewer")?;
        if reviewer == self.created_by || self.submitted_by.as_deref() == Some(reviewer.as_str()) {
            return Err(TrueCostError::SelfReview);
        }
        let reason = text(reason, "reason", MAX_TEXT_BYTES)?;
        self.step(
            LedgerEntryStatus::Verified,
            &reviewer,
            Some(&reason),
            now_ns,
        )?;
        self.reviewed_by = Some(reviewer);
        self.review_reason = Some(reason);
        Ok(())
    }
    pub fn reject(
        &mut self,
        reviewer: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), TrueCostError> {
        let reviewer = id(reviewer, "reviewer")?;
        if reviewer == self.created_by || self.submitted_by.as_deref() == Some(reviewer.as_str()) {
            return Err(TrueCostError::SelfReview);
        }
        let reason = text(reason, "reason", MAX_TEXT_BYTES)?;
        self.step(
            LedgerEntryStatus::Rejected,
            &reviewer,
            Some(&reason),
            now_ns,
        )?;
        self.reviewed_by = Some(reviewer);
        self.review_reason = Some(reason);
        Ok(())
    }
    pub fn rework(
        &mut self,
        reviewer: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), TrueCostError> {
        let reviewer = id(reviewer, "reviewer")?;
        if reviewer == self.created_by {
            return Err(TrueCostError::SelfReview);
        }
        let reason = text(reason, "reason", MAX_TEXT_BYTES)?;
        self.step(LedgerEntryStatus::Draft, &reviewer, Some(&reason), now_ns)?;
        self.reviewed_by = Some(reviewer);
        self.review_reason = Some(reason);
        self.submitted_by = None;
        Ok(())
    }
    pub fn publish(&mut self, publisher: &str, now_ns: u64) -> Result<(), TrueCostError> {
        let publisher = id(publisher, "publisher")?;
        if publisher == self.created_by {
            return Err(TrueCostError::SelfReview);
        }
        if self.status != LedgerEntryStatus::Verified {
            return Err(TrueCostError::InvalidTransition {
                from: format_status(self.status),
                to: "published",
            });
        }
        self.step(LedgerEntryStatus::Published, &publisher, None, now_ns)
    }
    pub fn is_verified_for_inclusion(&self) -> bool {
        matches!(
            self.status,
            LedgerEntryStatus::Verified | LedgerEntryStatus::Published
        )
    }
}
fn format_status(status: LedgerEntryStatus) -> &'static str {
    match status {
        LedgerEntryStatus::Draft => "draft",
        LedgerEntryStatus::Verified => "verified",
        LedgerEntryStatus::Published => "published",
        LedgerEntryStatus::Rejected => "rejected",
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct TrueCostStatement {
    pub market_cost: UsdCents,
    pub market_revenue: UsdCents,
    pub market_profit: UsdCents,
    pub hidden_costs: UsdCents,
    pub natural_capital: UsdCents,
    pub social_capital: UsdCents,
    pub true_profit: UsdCents,
}
impl TrueCostStatement {
    pub fn from_entries<'a, I>(entries: I) -> Result<Self, TrueCostError>
    where
        I: IntoIterator<Item = &'a LedgerEntry>,
    {
        let mut market_cost = 0i64;
        let mut market_revenue = 0i64;
        let mut hidden_costs = 0i64;
        let mut natural_capital = 0i64;
        let mut social_capital = 0i64;
        for entry in entries {
            if !entry.is_verified_for_inclusion() {
                continue;
            }
            match entry.kind {
                LedgerEntryKind::MarketCost => {
                    market_cost = market_cost
                        .checked_add(entry.amount.0)
                        .ok_or(TrueCostError::Overflow)?
                }
                LedgerEntryKind::MarketRevenue => {
                    market_revenue = market_revenue
                        .checked_add(entry.amount.0)
                        .ok_or(TrueCostError::Overflow)?
                }
                LedgerEntryKind::HiddenCost => {
                    hidden_costs = hidden_costs
                        .checked_add(entry.amount.0)
                        .ok_or(TrueCostError::Overflow)?
                }
                LedgerEntryKind::NaturalCapital => {
                    natural_capital = natural_capital
                        .checked_add(entry.amount.0)
                        .ok_or(TrueCostError::Overflow)?
                }
                LedgerEntryKind::SocialCapital => {
                    social_capital = social_capital
                        .checked_add(entry.amount.0)
                        .ok_or(TrueCostError::Overflow)?
                }
            }
        }
        let market_profit = market_revenue
            .checked_sub(market_cost)
            .ok_or(TrueCostError::Overflow)?;
        let true_profit = market_profit
            .checked_sub(hidden_costs)
            .and_then(|v| v.checked_add(natural_capital))
            .and_then(|v| v.checked_add(social_capital))
            .ok_or(TrueCostError::Overflow)?;
        Ok(Self {
            market_cost: UsdCents(market_cost),
            market_revenue: UsdCents(market_revenue),
            market_profit: UsdCents(market_profit),
            hidden_costs: UsdCents(hidden_costs),
            natural_capital: UsdCents(natural_capital),
            social_capital: UsdCents(social_capital),
            true_profit: UsdCents(true_profit),
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct TrueCostStatementSummaryEntry {
    pub entry_key: String,
    pub kind: LedgerEntryKind,
    pub amount_cents: i64,
    pub location_id: String,
    pub period_start_ns: u64,
    pub period_end_ns: u64,
    pub status: LedgerEntryStatus,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct TrueCostStatementSummarySnapshot {
    pub statement: TrueCostStatement,
    pub entries: Vec<TrueCostStatementSummaryEntry>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct CostAllocation {
    pub allocation_key: String,
    pub source_entry_key: String,
    pub target_entry_key: String,
    pub amount: UsdCents,
    pub reason: String,
    pub evidence_refs: Vec<String>,
    pub allocated_by: String,
}
impl CostAllocation {
    pub fn checked(mut self) -> Result<Self, TrueCostError> {
        self.allocation_key = id(&self.allocation_key, "allocation_key")?;
        self.source_entry_key = id(&self.source_entry_key, "source_entry_key")?;
        self.target_entry_key = id(&self.target_entry_key, "target_entry_key")?;
        self.reason = text(&self.reason, "reason", MAX_TEXT_BYTES)?;
        self.evidence_refs = evidence(self.evidence_refs)?;
        self.allocated_by = id(&self.allocated_by, "allocated_by")?;
        Ok(self)
    }
    pub fn validate_against(
        &self,
        source: &LedgerEntry,
        existing_allocations: Vec<&CostAllocation>,
    ) -> Result<(), TrueCostError> {
        if self.source_entry_key != source.entry_key {
            return Err(TrueCostError::InvalidInput(
                "allocation source mismatch".to_owned(),
            ));
        }
        if !source.is_verified_for_inclusion() {
            return Err(TrueCostError::InvalidInput(
                "allocation requires verified source".to_owned(),
            ));
        }
        let mut total = self.amount.0;
        for allocation in existing_allocations {
            if allocation.source_entry_key == self.source_entry_key {
                total = total
                    .checked_add(allocation.amount.0)
                    .ok_or(TrueCostError::Overflow)?;
            }
        }
        if total > source.amount.0 {
            return Err(TrueCostError::OverAllocated);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct Budget {
    pub budget_key: String,
    pub period_start_ns: u64,
    pub period_end_ns: u64,
    pub planned: UsdCents,
    pub actual: UsdCents,
    pub reason: String,
    pub approved_by: String,
}
impl Budget {
    pub fn checked(mut self) -> Result<Self, TrueCostError> {
        self.budget_key = id(&self.budget_key, "budget_key")?;
        if self.period_start_ns > self.period_end_ns {
            return Err(TrueCostError::InvalidInput(
                "budget period invalid".to_owned(),
            ));
        }
        self.reason = text(&self.reason, "reason", MAX_TEXT_BYTES)?;
        self.approved_by = id(&self.approved_by, "approved_by")?;
        Ok(self)
    }
    pub fn variance(&self) -> Result<UsdCents, TrueCostError> {
        self.actual.checked_sub(self.planned)
    }
    pub fn exhausted(&self) -> bool {
        self.actual.0 > self.planned.0
    }
}

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, candid::CandidType,
)]
pub enum CapitalFlowType {
    Investment,
    Depletion,
    Regeneration,
    #[default]
    Transfer,
}
impl CapitalFlowType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Investment => "investment",
            Self::Depletion => "depletion",
            Self::Regeneration => "regeneration",
            Self::Transfer => "transfer",
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct CapitalFlow {
    pub flow_key: String,
    pub from: String,
    pub to: String,
    pub amount: UsdCents,
    pub reason: String,
    pub evidence_refs: Vec<String>,
    #[serde(default)]
    pub location_id: Option<String>,
    #[serde(default)]
    pub flow_type: CapitalFlowType,
    #[serde(default)]
    pub status: LedgerEntryStatus,
    #[serde(default)]
    pub source_record: Option<String>,
    #[serde(default)]
    pub created_by: String,
    #[serde(default)]
    pub created_at_ns: u64,
    pub approved_by: String,
}
impl CapitalFlow {
    pub fn checked(mut self) -> Result<Self, TrueCostError> {
        self.flow_key = id(&self.flow_key, "flow_key")?;
        self.from = id(&self.from, "from")?;
        self.to = id(&self.to, "to")?;
        self.reason = text(&self.reason, "reason", MAX_TEXT_BYTES)?;
        self.evidence_refs = evidence(self.evidence_refs)?;
        self.location_id = optional_id(self.location_id, "location_id")?;
        self.source_record = optional_id(self.source_record, "source_record")?;
        self.created_by = id(&self.created_by, "created_by")?;
        self.approved_by = id(&self.approved_by, "approved_by")?;
        Ok(self)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum ReserveStatus {
    Proposed,
    Approved,
    Rejected,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct Reserve {
    pub reserve_key: String,
    pub amount: UsdCents,
    pub status: ReserveStatus,
    pub reason: String,
    pub proposed_by: String,
    pub approved_by: Option<String>,
}
impl Reserve {
    pub fn new(
        reserve_key: String,
        amount: UsdCents,
        reason: String,
        proposed_by: String,
    ) -> Result<Self, TrueCostError> {
        Ok(Self {
            reserve_key: id(&reserve_key, "reserve_key")?,
            amount,
            status: ReserveStatus::Proposed,
            reason: text(&reason, "reason", MAX_TEXT_BYTES)?,
            proposed_by: id(&proposed_by, "proposed_by")?,
            approved_by: None,
        })
    }
    pub fn approve(&mut self, reviewer: &str) -> Result<(), TrueCostError> {
        let reviewer = id(reviewer, "reviewer")?;
        if reviewer == self.proposed_by {
            return Err(TrueCostError::SelfReview);
        }
        if self.status != ReserveStatus::Proposed {
            return Err(TrueCostError::InvalidTransition {
                from: "proposed",
                to: "approved",
            });
        }
        self.status = ReserveStatus::Approved;
        self.approved_by = Some(reviewer);
        Ok(())
    }
    pub fn reject(&mut self, reviewer: &str) -> Result<(), TrueCostError> {
        let reviewer = id(reviewer, "reviewer")?;
        if reviewer == self.proposed_by {
            return Err(TrueCostError::SelfReview);
        }
        if self.status != ReserveStatus::Proposed {
            return Err(TrueCostError::InvalidTransition {
                from: "proposed",
                to: "rejected",
            });
        }
        self.status = ReserveStatus::Rejected;
        self.approved_by = None;
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct Reconciliation {
    pub reconciliation_key: String,
    pub expected: UsdCents,
    pub actual: UsdCents,
    pub reason: String,
    pub reviewed_by: String,
}
impl Reconciliation {
    pub fn checked(mut self) -> Result<Self, TrueCostError> {
        self.reconciliation_key = id(&self.reconciliation_key, "reconciliation_key")?;
        self.reason = text(&self.reason, "reason", MAX_TEXT_BYTES)?;
        self.reviewed_by = id(&self.reviewed_by, "reviewed_by")?;
        Ok(self)
    }
    pub fn variance(&self) -> Result<UsdCents, TrueCostError> {
        self.actual.checked_sub(self.expected)
    }
    pub fn balanced(&self) -> bool {
        self.expected == self.actual
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: u64 = 1_700_000_000_000_000_000;
    fn entry(key: &str, kind: LedgerEntryKind, cents: i64) -> LedgerEntry {
        let cat = if matches!(
            kind,
            LedgerEntryKind::MarketCost | LedgerEntryKind::MarketRevenue
        ) {
            None
        } else {
            Some(CostCategory::Environmental)
        };
        LedgerEntry::new(
            key.to_owned(),
            kind,
            UsdCents(cents),
            "location-1".to_owned(),
            1,
            2,
            Some("legacy-true-cost".to_owned()),
            Some(1),
            vec!["evidence-1".to_owned()],
            cat,
            ValuationMethod::MarketPrice,
            Some("True-cost row.".to_owned()),
            "creator".to_owned(),
            NOW,
        )
        .unwrap()
    }
    #[test]
    fn statement_matches_verified_legacy_true_cost_formula_and_excludes_unverified() {
        let mut market_cost = entry("cost", LedgerEntryKind::MarketCost, 1_000);
        let mut market_revenue = entry("revenue", LedgerEntryKind::MarketRevenue, 1_500);
        let mut hidden = entry("hidden", LedgerEntryKind::HiddenCost, 450);
        let mut natural = entry("natural", LedgerEntryKind::NaturalCapital, 273_325);
        let mut social = entry("social", LedgerEntryKind::SocialCapital, 240_000);
        let draft = entry("draft-hidden", LedgerEntryKind::HiddenCost, 999_999);
        for value in [
            &mut market_cost,
            &mut market_revenue,
            &mut hidden,
            &mut natural,
            &mut social,
        ] {
            value.verify("reviewer", "verified", NOW + 1).unwrap();
        }
        let statement = TrueCostStatement::from_entries([
            &market_cost,
            &market_revenue,
            &hidden,
            &natural,
            &social,
            &draft,
        ])
        .unwrap();
        assert_eq!(statement.market_cost, UsdCents(1_000));
        assert_eq!(statement.market_revenue, UsdCents(1_500));
        assert_eq!(statement.market_profit, UsdCents(500));
        assert_eq!(statement.hidden_costs, UsdCents(450));
        assert_eq!(statement.natural_capital, UsdCents(273_325));
        assert_eq!(statement.social_capital, UsdCents(240_000));
        assert_eq!(statement.true_profit, UsdCents(513_375));
        assert!(draft.status == LedgerEntryStatus::Draft);
    }
    #[test]
    fn statement_supports_negative_true_profit_and_no_change_for_verified_market() {
        let mut cost = entry("cost", LedgerEntryKind::MarketCost, 10_000);
        let mut revenue = entry("revenue", LedgerEntryKind::MarketRevenue, 5_000);
        let mut hidden = entry("hidden", LedgerEntryKind::HiddenCost, 3_000);
        let mut natural = entry("natural", LedgerEntryKind::NaturalCapital, 1_000);
        for value in [&mut cost, &mut revenue, &mut hidden, &mut natural] {
            value.verify("reviewer", "verified", NOW + 1).unwrap();
        }
        let statement =
            TrueCostStatement::from_entries([&cost, &revenue, &hidden, &natural]).unwrap();
        assert_eq!(statement.market_profit, UsdCents(-5_000));
        assert_eq!(statement.true_profit, UsdCents(-7_000));
    }
    #[test]
    fn lifecycle_review_separation_and_invalid_transitions_do_not_mutate() {
        let mut entry = entry("entry", LedgerEntryKind::HiddenCost, 100);
        let before = entry.clone();
        assert!(matches!(
            entry.verify("creator", "no", NOW + 1),
            Err(TrueCostError::SelfReview)
        ));
        assert_eq!(entry, before);
        entry.verify("reviewer", "ok", NOW + 1).unwrap();
        assert_eq!(entry.status, LedgerEntryStatus::Verified);
        let published = entry.clone();
        assert!(matches!(
            entry.publish("creator", NOW + 2),
            Err(TrueCostError::SelfReview)
        ));
        let mut rejected = entry.clone();
        rejected.reject("other", "no", NOW + 2).unwrap();
        let before = rejected.clone();
        assert!(rejected.verify("other", "no", NOW + 3).is_err());
        assert_eq!(rejected, before);
        rejected.rework("other", "fix", NOW + 3).unwrap();
        assert_eq!(rejected.status, LedgerEntryStatus::Draft);
        assert_eq!(rejected.submitted_by, None);
        entry.publish("publisher", NOW + 2).unwrap();
        assert_eq!(entry.status, LedgerEntryStatus::Published);
        let _ = published;
    }
    #[test]
    fn allocations_require_verified_source_and_bound_sum() {
        let mut source = entry("source", LedgerEntryKind::MarketCost, 1_000);
        source.verify("reviewer", "ok", NOW + 1).unwrap();
        let allocation = CostAllocation {
            allocation_key: "a1".into(),
            source_entry_key: "source".into(),
            target_entry_key: "target".into(),
            amount: UsdCents(400),
            reason: "allocate shared".into(),
            evidence_refs: vec!["e".into()],
            allocated_by: "owner".into(),
        }
        .checked()
        .unwrap();
        assert!(allocation.validate_against(&source, vec![]).is_ok());
        let existing = [CostAllocation {
            allocation_key: "a2".into(),
            source_entry_key: "source".into(),
            target_entry_key: "t2".into(),
            amount: UsdCents(700),
            reason: "other".into(),
            evidence_refs: vec![],
            allocated_by: "owner".into(),
        }
        .checked()
        .unwrap()];
        let total = existing.iter().collect::<Vec<_>>();
        assert!(matches!(
            allocation.validate_against(&source, total),
            Err(TrueCostError::OverAllocated)
        ));
        let draft = entry("draft", LedgerEntryKind::MarketCost, 1);
        assert!(matches!(
            allocation.validate_against(&draft, vec![]),
            Err(TrueCostError::InvalidInput(_))
        ));
    }
    #[test]
    fn budget_capital_flow_reserve_reconciliation_checked_arithmetic_and_human_gates() {
        let budget = Budget {
            budget_key: "b1".into(),
            period_start_ns: 1,
            period_end_ns: 2,
            planned: UsdCents(1_000),
            actual: UsdCents(1_250),
            reason: "season".into(),
            approved_by: "owner".into(),
        }
        .checked()
        .unwrap();
        assert_eq!(budget.variance().unwrap(), UsdCents(250));
        assert!(budget.exhausted());
        let mut reserve = Reserve::new(
            "r1".into(),
            UsdCents(500),
            "reserve".into(),
            "creator".into(),
        )
        .unwrap();
        assert!(matches!(
            reserve.approve("creator"),
            Err(TrueCostError::SelfReview)
        ));
        reserve.approve("reviewer").unwrap();
        assert_eq!(reserve.status, ReserveStatus::Approved);
        let flow = CapitalFlow {
            flow_key: "f1".into(),
            from: "financial".into(),
            to: "natural".into(),
            amount: UsdCents(100),
            reason: "reinvest".into(),
            evidence_refs: vec!["e".into()],
            location_id: Some("loc-1".into()),
            flow_type: CapitalFlowType::Investment,
            status: LedgerEntryStatus::Draft,
            source_record: Some("source-1".into()),
            created_by: "creator".into(),
            created_at_ns: NOW,
            approved_by: "owner".into(),
        }
        .checked()
        .unwrap();
        assert_eq!(flow.amount, UsdCents(100));
        assert_eq!(flow.flow_type, CapitalFlowType::Investment);
        assert_eq!(flow.status, LedgerEntryStatus::Draft);
        assert_eq!(flow.location_id.as_deref(), Some("loc-1"));
        assert_eq!(flow.source_record.as_deref(), Some("source-1"));
        let reconciliation = Reconciliation {
            reconciliation_key: "r1".into(),
            expected: UsdCents(1_000),
            actual: UsdCents(1_000),
            reason: "reconciled".into(),
            reviewed_by: "reviewer".into(),
        }
        .checked()
        .unwrap();
        assert!(reconciliation.balanced());
        assert_eq!(reconciliation.variance().unwrap(), UsdCents(0));
    }
    #[test]
    fn overflow_and_source_validation_rejected() {
        let mut huge = entry("huge", LedgerEntryKind::HiddenCost, i64::MAX);
        huge.verify("reviewer", "verified", NOW + 1).unwrap();
        assert!(matches!(
            TrueCostStatement::from_entries([&huge, &huge]),
            Err(TrueCostError::Overflow)
        ));
        assert!(LedgerEntry::new(
            "x".into(),
            LedgerEntryKind::MarketCost,
            UsdCents(1),
            "loc".into(),
            2,
            1,
            None,
            None,
            vec![],
            None,
            ValuationMethod::MarketPrice,
            None,
            "creator".into(),
            NOW
        )
        .is_err());
        assert!(LedgerEntry::new(
            "x".into(),
            LedgerEntryKind::MarketCost,
            UsdCents(1),
            "loc".into(),
            1,
            2,
            None,
            None,
            vec![],
            Some(CostCategory::Other),
            ValuationMethod::MarketPrice,
            None,
            "creator".into(),
            NOW
        )
        .is_err());
    }
}
