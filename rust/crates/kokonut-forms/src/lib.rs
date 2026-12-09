//! The eight Forms of Capital: canonical order + records + valuation.
//!
//! Source `docs/green-paper.md` §14 Framework Alignment:
//! `natural`, `social`, `human`, `financial`, `manufactured`, `intellectual`,
//! `cultural`, `spiritual`. `docs/phase1-baserow-legacy-data-reconciliation.md`
//! has no loadable names + no key/order; do not use it to manufacture labels.
//! Capital accounting vocabulary comes from `schemas/postgres/330_capital_accounting.sql`.
//! No reward, token, credit, spend, attestation, payment, external provider,
//! automatic valuation, production claim, new canonical ordering, or invented
//! `8 Forms`. No agents verify/publish; independent human review.

use candid::CandidType;
use kokonut_true_cost::{UsdCents, ValuationMethod};
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize, CandidType,
)]
pub enum CapitalForm {
    Natural,
    Social,
    Human,
    Financial,
    Manufactured,
    Intellectual,
    Cultural,
    Spiritual,
}
impl CapitalForm {
    pub const ALL: [Self; 8] = [
        Self::Natural,
        Self::Social,
        Self::Human,
        Self::Financial,
        Self::Manufactured,
        Self::Intellectual,
        Self::Cultural,
        Self::Spiritual,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Self::Natural => "natural",
            Self::Social => "social",
            Self::Human => "human",
            Self::Financial => "financial",
            Self::Manufactured => "manufactured",
            Self::Intellectual => "intellectual",
            Self::Cultural => "cultural",
            Self::Spiritual => "spiritual",
        }
    }
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Natural => "Natural",
            Self::Social => "Social",
            Self::Human => "Human",
            Self::Financial => "Financial",
            Self::Manufactured => "Manufactured",
            Self::Intellectual => "Intellectual",
            Self::Cultural => "Cultural",
            Self::Spiritual => "Spiritual",
        }
    }
    pub fn sort_order(self) -> u8 {
        match self {
            Self::Natural => 1,
            Self::Social => 2,
            Self::Human => 3,
            Self::Financial => 4,
            Self::Manufactured => 5,
            Self::Intellectual => 6,
            Self::Cultural => 7,
            Self::Spiritual => 8,
        }
    }
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|form| form.key() == key)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct CapitalFormDefinition {
    pub key: String,
    pub name: String,
    pub sort_order: u8,
}

impl From<CapitalForm> for CapitalFormDefinition {
    fn from(form: CapitalForm) -> Self {
        Self {
            key: form.key().to_owned(),
            name: form.display_name().to_owned(),
            sort_order: form.sort_order(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum CapitalRecordStatus {
    Draft,
    Verified,
    Published,
    Rejected,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct CapitalValuation {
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
    pub status: CapitalRecordStatus,
    pub created_by: String,
    pub reviewed_by: Option<String>,
    pub review_reason: Option<String>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}
impl CapitalValuation {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        valuation_key: String,
        form: CapitalForm,
        location_id: String,
        period_start_ns: u64,
        period_end_ns: u64,
        quantity_scaled: i64,
        unit: String,
        total_value: UsdCents,
        valuation_method: ValuationMethod,
        source_record: Option<String>,
        source_version: Option<u32>,
        evidence_refs: Vec<String>,
        created_by: String,
        created_at_ns: u64,
    ) -> Result<Self, CapitalError> {
        let valuation_key = id(&valuation_key, "valuation_key")?;
        let location_id = id(&location_id, "location_id")?;
        let unit = id(&unit, "unit")?;
        if period_start_ns > period_end_ns {
            return Err(CapitalError::InvalidInput(
                "period_start must not exceed period_end".to_owned(),
            ));
        }
        let source_record = optional_id(source_record, "source_record")?;
        if source_version == Some(0) {
            return Err(CapitalError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        let evidence_refs = evidence(evidence_refs)?;
        let created_by = id(&created_by, "created_by")?;
        Ok(Self {
            valuation_key,
            form,
            location_id,
            period_start_ns,
            period_end_ns,
            quantity_scaled,
            unit,
            total_value,
            valuation_method,
            source_record,
            source_version,
            evidence_refs,
            status: CapitalRecordStatus::Draft,
            created_by,
            reviewed_by: None,
            review_reason: None,
            created_at_ns,
            updated_at_ns: created_at_ns,
        })
    }
    pub fn verify(
        &mut self,
        reviewer: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), CapitalError> {
        let reviewer = id(reviewer, "reviewer")?;
        if reviewer == self.created_by {
            return Err(CapitalError::SelfReview);
        }
        let reason = text(reason, "reason", 4096)?;
        if self.status != CapitalRecordStatus::Draft {
            return Err(CapitalError::InvalidTransition {
                from: status_name(self.status),
                to: "verified",
            });
        }
        self.status = CapitalRecordStatus::Verified;
        self.reviewed_by = Some(reviewer);
        self.review_reason = Some(reason);
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn reject(
        &mut self,
        reviewer: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), CapitalError> {
        let reviewer = id(reviewer, "reviewer")?;
        if reviewer == self.created_by {
            return Err(CapitalError::SelfReview);
        }
        let reason = text(reason, "reason", 4096)?;
        if self.status != CapitalRecordStatus::Draft && self.status != CapitalRecordStatus::Verified
        {
            return Err(CapitalError::InvalidTransition {
                from: status_name(self.status),
                to: "rejected",
            });
        }
        self.status = CapitalRecordStatus::Rejected;
        self.reviewed_by = Some(reviewer);
        self.review_reason = Some(reason);
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn rework(
        &mut self,
        reviewer: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), CapitalError> {
        let reviewer = id(reviewer, "reviewer")?;
        if reviewer == self.created_by {
            return Err(CapitalError::SelfReview);
        }
        let reason = text(reason, "reason", 4096)?;
        if self.status != CapitalRecordStatus::Rejected {
            return Err(CapitalError::InvalidTransition {
                from: status_name(self.status),
                to: "draft",
            });
        }
        self.status = CapitalRecordStatus::Draft;
        self.reviewed_by = Some(reviewer);
        self.review_reason = Some(reason);
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn publish(&mut self, publisher: &str, now_ns: u64) -> Result<(), CapitalError> {
        let publisher = id(publisher, "publisher")?;
        if publisher == self.created_by {
            return Err(CapitalError::SelfReview);
        }
        if self.status != CapitalRecordStatus::Verified {
            return Err(CapitalError::InvalidTransition {
                from: status_name(self.status),
                to: "published",
            });
        }
        self.status = CapitalRecordStatus::Published;
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn is_verified(&self) -> bool {
        matches!(
            self.status,
            CapitalRecordStatus::Verified | CapitalRecordStatus::Published
        )
    }
}
fn status_name(status: CapitalRecordStatus) -> &'static str {
    match status {
        CapitalRecordStatus::Draft => "draft",
        CapitalRecordStatus::Verified => "verified",
        CapitalRecordStatus::Published => "published",
        CapitalRecordStatus::Rejected => "rejected",
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct CapitalCapacityAssessment {
    pub assessment_key: String,
    pub form: CapitalForm,
    pub location_id: String,
    pub period_start_ns: u64,
    pub period_end_ns: u64,
    pub stock_scaled: i64,
    pub output_capacity_scaled: i64,
    pub mobilization_pct_scaled: Option<i64>,
    pub evidence_refs: Vec<String>,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
}
impl CapitalCapacityAssessment {
    pub fn checked(mut self) -> Result<Self, CapitalError> {
        self.assessment_key = id(&self.assessment_key, "assessment_key")?;
        self.location_id = id(&self.location_id, "location_id")?;
        if self.period_start_ns > self.period_end_ns {
            return Err(CapitalError::InvalidInput("period invalid".to_owned()));
        }
        self.evidence_refs = evidence(self.evidence_refs)?;
        self.source_record = optional_id(self.source_record, "source_record")?;
        if self.source_version == Some(0) {
            return Err(CapitalError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        Ok(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct CapitalDiversionObservation {
    pub observation_key: String,
    pub form: CapitalForm,
    pub location_id: String,
    pub period_start_ns: u64,
    pub period_end_ns: u64,
    pub consumption: UsdCents,
    pub reinvestment: UsdCents,
    pub diversion_index_scaled: Option<i64>,
    pub evidence_refs: Vec<String>,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
}
impl CapitalDiversionObservation {
    pub fn checked(mut self) -> Result<Self, CapitalError> {
        self.observation_key = id(&self.observation_key, "observation_key")?;
        self.location_id = id(&self.location_id, "location_id")?;
        if self.period_start_ns > self.period_end_ns {
            return Err(CapitalError::InvalidInput("period invalid".to_owned()));
        }
        self.evidence_refs = evidence(self.evidence_refs)?;
        self.source_record = optional_id(self.source_record, "source_record")?;
        if self.source_version == Some(0) {
            return Err(CapitalError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        Ok(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct CapitalCaptureRisk {
    pub risk_key: String,
    pub form: CapitalForm,
    pub location_id: String,
    pub level: String,
    pub description: String,
    pub evidence_refs: Vec<String>,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
}
impl CapitalCaptureRisk {
    pub fn checked(mut self) -> Result<Self, CapitalError> {
        self.risk_key = id(&self.risk_key, "risk_key")?;
        self.location_id = id(&self.location_id, "location_id")?;
        self.level = id(&self.level, "level")?;
        self.description = text(&self.description, "description", 4096)?;
        self.evidence_refs = evidence(self.evidence_refs)?;
        self.source_record = optional_id(self.source_record, "source_record")?;
        if self.source_version == Some(0) {
            return Err(CapitalError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        Ok(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CapitalError {
    InvalidInput(String),
    InvalidTransition {
        from: &'static str,
        to: &'static str,
    },
    SelfReview,
}
impl CapitalError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(m) => m.clone(),
            Self::InvalidTransition { from, to } => {
                format!("capital transition {from}->{to} is not allowed")
            }
            Self::SelfReview => "creator cannot verify or approve own record".to_owned(),
        }
    }
}
fn text(value: &str, field: &str, max: usize) -> Result<String, CapitalError> {
    let v = value.trim();
    if v.is_empty() || v.len() > max {
        return Err(CapitalError::InvalidInput(format!(
            "{field} must contain 1–{max} UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn id(value: &str, field: &str) -> Result<String, CapitalError> {
    text(value, field, 120)
}
fn optional_id(value: Option<String>, field: &str) -> Result<Option<String>, CapitalError> {
    match value {
        Some(v) => Ok(Some(id(&v, field)?)),
        None => Ok(None),
    }
}
fn evidence(values: Vec<String>) -> Result<Vec<String>, CapitalError> {
    if values.len() > 32 {
        return Err(CapitalError::InvalidInput(
            "too many evidence refs".to_owned(),
        ));
    }
    values.into_iter().map(|v| id(&v, "evidence_ref")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: u64 = 1_700_000_000_000_000_000;
    #[test]
    fn canonical_eight_forms_order_and_keys_from_green_paper() {
        let keys = CapitalForm::ALL.map(|form| form.key());
        assert_eq!(
            keys,
            [
                "natural",
                "social",
                "human",
                "financial",
                "manufactured",
                "intellectual",
                "cultural",
                "spiritual"
            ]
        );
        let defs = CapitalForm::ALL.map(CapitalFormDefinition::from);
        assert_eq!(defs[0].name, "Natural");
        assert_eq!(defs[7].name, "Spiritual");
        for (index, form) in CapitalForm::ALL.iter().enumerate() {
            assert_eq!(form.sort_order() as usize, index + 1);
            assert_eq!(CapitalForm::from_key(form.key()), Some(*form));
        }
        assert_eq!(
            CapitalForm::from_key("manufactured"),
            Some(CapitalForm::Manufactured)
        );
        assert!(CapitalForm::from_key("financial-capital").is_none());
    }
    fn valuation(form: CapitalForm) -> CapitalValuation {
        CapitalValuation::new(
            "valuation-1".into(),
            form,
            "location-1".into(),
            1,
            2,
            1_000_000,
            "unit".into(),
            UsdCents(123_400),
            ValuationMethod::MarketPrice,
            Some("legacy-natural-capital".into()),
            Some(1),
            vec!["evidence-1".into()],
            "creator".into(),
            NOW,
        )
        .unwrap()
    }
    #[test]
    fn valuation_lifecycle_evidence_source_and_independent_review() {
        let mut value = valuation(CapitalForm::Natural);
        assert_eq!(value.status, CapitalRecordStatus::Draft);
        assert_eq!(value.quantity_scaled, 1_000_000);
        assert_eq!(value.total_value, UsdCents(123_400));
        assert_eq!(value.evidence_refs, vec!["evidence-1"]);
        assert_eq!(
            value.source_record.as_deref(),
            Some("legacy-natural-capital")
        );
        assert_eq!(value.source_version, Some(1));
        assert!(matches!(
            value.verify("creator", "no", NOW + 1),
            Err(CapitalError::SelfReview)
        ));
        assert!(matches!(
            value.reject("creator", "no", NOW + 1),
            Err(CapitalError::SelfReview)
        ));
        value.verify("reviewer", "verified", NOW + 1).unwrap();
        assert_eq!(value.status, CapitalRecordStatus::Verified);
        value.publish("publisher", NOW + 2).unwrap();
        assert_eq!(value.status, CapitalRecordStatus::Published);
        let mut rejected = valuation(CapitalForm::Social);
        rejected.reject("reviewer", "no", NOW + 1).unwrap();
        rejected.rework("reviewer", "fix", NOW + 2).unwrap();
        assert_eq!(rejected.status, CapitalRecordStatus::Draft);
    }
    #[test]
    fn capacity_diversion_capture_records_validate_source_and_period_without_inventing_math() {
        let capacity = CapitalCapacityAssessment {
            assessment_key: "capacity-1".into(),
            form: CapitalForm::Natural,
            location_id: "location-1".into(),
            period_start_ns: 1,
            period_end_ns: 2,
            stock_scaled: 1_000_000,
            output_capacity_scaled: 2_000_000,
            mobilization_pct_scaled: Some(5_000),
            evidence_refs: vec!["e".into()],
            source_record: Some("capacity".into()),
            source_version: Some(1),
        }
        .checked()
        .unwrap();
        assert_eq!(capacity.stock_scaled, 1_000_000);
        assert_eq!(capacity.mobilization_pct_scaled, Some(5_000));
        let diversion = CapitalDiversionObservation {
            observation_key: "diversion-1".into(),
            form: CapitalForm::Financial,
            location_id: "location-1".into(),
            period_start_ns: 1,
            period_end_ns: 2,
            consumption: UsdCents(100),
            reinvestment: UsdCents(400),
            diversion_index_scaled: Some(2_000),
            evidence_refs: vec!["e".into()],
            source_record: Some("diversion".into()),
            source_version: Some(1),
        }
        .checked()
        .unwrap();
        assert_eq!(diversion.reinvestment, UsdCents(400));
        let risk = CapitalCaptureRisk {
            risk_key: "risk-1".into(),
            form: CapitalForm::Cultural,
            location_id: "location-1".into(),
            level: "watch".into(),
            description: "value concentration".into(),
            evidence_refs: vec!["e".into()],
            source_record: Some("capture".into()),
            source_version: Some(1),
        }
        .checked()
        .unwrap();
        assert_eq!(risk.form, CapitalForm::Cultural);
    }
    #[test]
    fn invalid_fields_and_independent_verification() {
        let bad = CapitalValuation::new(
            "v".into(),
            CapitalForm::Human,
            "loc".into(),
            2,
            1,
            0,
            "unit".into(),
            UsdCents(0),
            ValuationMethod::MarketPrice,
            None,
            None,
            vec![],
            "creator".into(),
            NOW,
        );
        assert!(bad.is_err());
        let bad = CapitalValuation::new(
            "v".into(),
            CapitalForm::Human,
            "loc".into(),
            1,
            2,
            0,
            "unit".into(),
            UsdCents(0),
            ValuationMethod::MarketPrice,
            None,
            Some(0),
            vec![],
            "creator".into(),
            NOW,
        );
        assert!(bad.is_err());
    }
}
