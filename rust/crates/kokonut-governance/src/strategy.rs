//! Advisory strategy + Delphi records.
//!
//! Threatcasting/backcasting outputs and Delphi facilitator recommendations
//! are advisory. Preserve governed lifecycle, evidence links, and human
//! approval boundaries. No automatic strategy execution, no proposal execution,
//! no treasury action, no Baal/Gnosis writes, no external model/provider.

use candid::CandidType;
use serde::{Deserialize, Serialize};

use crate::{ActorContext, GovernanceError};

fn id(value: &str, field: &str) -> Result<String, GovernanceError> {
    let v = value.trim();
    if v.is_empty() || v.len() > 120 {
        return Err(GovernanceError::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn text(value: &str, field: &str) -> Result<String, GovernanceError> {
    let v = value.trim();
    if v.is_empty() || v.len() > 4096 {
        return Err(GovernanceError::InvalidInput(format!(
            "{field} must contain 1–4096 UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn optional_text(value: Option<String>, field: &str) -> Result<Option<String>, GovernanceError> {
    match value {
        Some(v) => Ok(Some(text(&v, field)?)),
        None => Ok(None),
    }
}
fn evidence(values: Vec<String>) -> Result<Vec<String>, GovernanceError> {
    if values.len() > 32 {
        return Err(GovernanceError::InvalidInput(
            "too many evidence refs".to_owned(),
        ));
    }
    values.into_iter().map(|v| id(&v, "evidence_ref")).collect()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum DelphiVariation {
    Classic,
    Policy,
    Argument,
    Disaggregative,
    RealTime,
    FastTrack,
}
impl DelphiVariation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Policy => "policy",
            Self::Argument => "argument",
            Self::Disaggregative => "disaggregative",
            Self::RealTime => "real_time",
            Self::FastTrack => "fast_track",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum DelphiFacilitatorType {
    Agent,
    Human,
    Hybrid,
}
impl DelphiFacilitatorType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Agent => "agent",
            Self::Human => "human",
            Self::Hybrid => "hybrid",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum DelphiStudyStatus {
    Draft,
    Open,
    Closed,
}
impl DelphiStudyStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Open => "open",
            Self::Closed => "closed",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct DelphiStudy {
    pub study_key: String,
    pub location_id: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub variation: DelphiVariation,
    pub facilitator_type: DelphiFacilitatorType,
    pub status: DelphiStudyStatus,
    pub created_by: String,
    pub opened_at_ns: Option<u64>,
    pub closed_at_ns: Option<u64>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}
impl DelphiStudy {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        study_key: String,
        location_id: Option<String>,
        title: String,
        description: Option<String>,
        variation: DelphiVariation,
        facilitator_type: DelphiFacilitatorType,
        created_by: String,
        now_ns: u64,
    ) -> Result<Self, GovernanceError> {
        let study_key = id(&study_key, "study_key")?;
        let location_id = match location_id {
            Some(v) => Some(id(&v, "location_id")?),
            None => None,
        };
        let title = text(&title, "title")?;
        let description = optional_text(description, "description")?;
        let created_by = id(&created_by, "created_by")?;
        Ok(Self {
            study_key,
            location_id,
            title,
            description,
            variation,
            facilitator_type,
            status: DelphiStudyStatus::Draft,
            created_by,
            opened_at_ns: None,
            closed_at_ns: None,
            created_at_ns: now_ns,
            updated_at_ns: now_ns,
        })
    }
    pub fn open(&mut self, actor: &ActorContext, now_ns: u64) -> Result<(), GovernanceError> {
        actor.require_human()?;
        if self.status != DelphiStudyStatus::Draft {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: "open",
            });
        }
        self.status = DelphiStudyStatus::Open;
        self.opened_at_ns = Some(now_ns);
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn close(&mut self, actor: &ActorContext, now_ns: u64) -> Result<(), GovernanceError> {
        actor.require_human()?;
        if self.status != DelphiStudyStatus::Open {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: "closed",
            });
        }
        self.status = DelphiStudyStatus::Closed;
        self.closed_at_ns = Some(now_ns);
        self.updated_at_ns = now_ns;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum AdvisoryStatus {
    Draft,
    Submitted,
    Verified,
    Published,
    Rejected,
}
impl AdvisoryStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Submitted => "submitted",
            Self::Verified => "verified",
            Self::Published => "published",
            Self::Rejected => "rejected",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct DelphiRecommendation {
    pub study_key: String,
    pub recommendation_key: String,
    pub title: String,
    pub summary: String,
    pub evidence_refs: Vec<String>,
    pub status: AdvisoryStatus,
    pub created_by: String,
    pub submitted_by: Option<String>,
    pub reviewed_by: Option<String>,
    pub review_reason: Option<String>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}
impl DelphiRecommendation {
    pub fn new(
        study_key: String,
        recommendation_key: String,
        title: String,
        summary: String,
        evidence_refs: Vec<String>,
        created_by: String,
        now_ns: u64,
    ) -> Result<Self, GovernanceError> {
        Ok(Self {
            study_key: id(&study_key, "study_key")?,
            recommendation_key: id(&recommendation_key, "recommendation_key")?,
            title: text(&title, "title")?,
            summary: text(&summary, "summary")?,
            evidence_refs: evidence(evidence_refs)?,
            status: AdvisoryStatus::Draft,
            created_by: id(&created_by, "created_by")?,
            submitted_by: None,
            reviewed_by: None,
            review_reason: None,
            created_at_ns: now_ns,
            updated_at_ns: now_ns,
        })
    }
    pub fn submit(&mut self, actor: &ActorContext, now_ns: u64) -> Result<(), GovernanceError> {
        actor.require_human()?;
        if self.status != AdvisoryStatus::Draft {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: "submitted",
            });
        }
        self.status = AdvisoryStatus::Submitted;
        self.submitted_by = Some(actor.principal.to_text());
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn verify(
        &mut self,
        actor: &ActorContext,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), GovernanceError> {
        actor.require_human()?;
        let reason = text(reason, "reason")?;
        if self.status != AdvisoryStatus::Submitted {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: "verified",
            });
        }
        if actor.principal.to_text() == self.created_by
            || self.submitted_by.as_deref() == Some(actor.principal.to_text().as_str())
        {
            return Err(GovernanceError::InvalidInput(
                "creator or submitter cannot verify own recommendation".to_owned(),
            ));
        }
        self.status = AdvisoryStatus::Verified;
        self.reviewed_by = Some(actor.principal.to_text());
        self.review_reason = Some(reason);
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn reject(
        &mut self,
        actor: &ActorContext,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), GovernanceError> {
        actor.require_human()?;
        let reason = text(reason, "reason")?;
        if self.status != AdvisoryStatus::Submitted && self.status != AdvisoryStatus::Verified {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: "rejected",
            });
        }
        if actor.principal.to_text() == self.created_by
            || self.submitted_by.as_deref() == Some(actor.principal.to_text().as_str())
        {
            return Err(GovernanceError::InvalidInput(
                "creator or submitter cannot reject own recommendation".to_owned(),
            ));
        }
        self.status = AdvisoryStatus::Rejected;
        self.reviewed_by = Some(actor.principal.to_text());
        self.review_reason = Some(reason);
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn rework(
        &mut self,
        actor: &ActorContext,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), GovernanceError> {
        actor.require_human()?;
        let reason = text(reason, "reason")?;
        if self.status != AdvisoryStatus::Rejected {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: "draft",
            });
        }
        self.status = AdvisoryStatus::Draft;
        self.reviewed_by = Some(actor.principal.to_text());
        self.review_reason = Some(reason);
        self.submitted_by = None;
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn publish(&mut self, actor: &ActorContext, now_ns: u64) -> Result<(), GovernanceError> {
        actor.require_human()?;
        if self.status != AdvisoryStatus::Verified {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: "published",
            });
        }
        if actor.principal.to_text() == self.created_by {
            return Err(GovernanceError::InvalidInput(
                "creator cannot publish own recommendation".to_owned(),
            ));
        }
        self.status = AdvisoryStatus::Published;
        self.updated_at_ns = now_ns;
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct DelphiMinorityReport {
    pub study_key: String,
    pub report_key: String,
    pub title: String,
    pub position_summary: String,
    pub rationale: String,
    pub evidence_refs: Vec<String>,
    pub implications: Option<String>,
    pub status: AdvisoryStatus,
    pub created_by: String,
    pub submitted_at_ns: Option<u64>,
    pub verified_by: Option<String>,
    pub verified_at_ns: Option<u64>,
    pub verification_notes: Option<String>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}
impl DelphiMinorityReport {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        study_key: String,
        report_key: String,
        title: String,
        position_summary: String,
        rationale: String,
        evidence_refs: Vec<String>,
        implications: Option<String>,
        created_by: String,
        now_ns: u64,
    ) -> Result<Self, GovernanceError> {
        Ok(Self {
            study_key: id(&study_key, "study_key")?,
            report_key: id(&report_key, "report_key")?,
            title: text(&title, "title")?,
            position_summary: text(&position_summary, "position_summary")?,
            rationale: text(&rationale, "rationale")?,
            evidence_refs: evidence(evidence_refs)?,
            implications: optional_text(implications, "implications")?,
            status: AdvisoryStatus::Draft,
            created_by: id(&created_by, "created_by")?,
            submitted_at_ns: None,
            verified_by: None,
            verified_at_ns: None,
            verification_notes: None,
            created_at_ns: now_ns,
            updated_at_ns: now_ns,
        })
    }
    pub fn submit(&mut self, actor: &ActorContext, now_ns: u64) -> Result<(), GovernanceError> {
        actor.require_human()?;
        if self.status != AdvisoryStatus::Draft {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: "submitted",
            });
        }
        self.status = AdvisoryStatus::Submitted;
        self.submitted_at_ns = Some(now_ns);
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn verify(
        &mut self,
        actor: &ActorContext,
        notes: &str,
        now_ns: u64,
    ) -> Result<(), GovernanceError> {
        actor.require_human()?;
        let notes = text(notes, "verification_notes")?;
        if self.status != AdvisoryStatus::Submitted {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: "verified",
            });
        }
        if actor.principal.to_text() == self.created_by {
            return Err(GovernanceError::InvalidInput(
                "creator cannot verify own minority report".to_owned(),
            ));
        }
        self.status = AdvisoryStatus::Verified;
        self.verified_by = Some(actor.principal.to_text());
        self.verified_at_ns = Some(now_ns);
        self.verification_notes = Some(notes);
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn publish(&mut self, actor: &ActorContext, now_ns: u64) -> Result<(), GovernanceError> {
        actor.require_human()?;
        if self.status != AdvisoryStatus::Verified {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: "published",
            });
        }
        if actor.principal.to_text() == self.created_by {
            return Err(GovernanceError::InvalidInput(
                "creator cannot publish own minority report".to_owned(),
            ));
        }
        self.status = AdvisoryStatus::Published;
        self.updated_at_ns = now_ns;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum StrategyObjectiveStatus {
    Draft,
    Submitted,
    Approved,
    Active,
    Completed,
    Rejected,
}
impl StrategyObjectiveStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Submitted => "submitted",
            Self::Approved => "approved",
            Self::Active => "active",
            Self::Completed => "completed",
            Self::Rejected => "rejected",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct StrategyObjective {
    pub objective_key: String,
    pub title: String,
    pub description: Option<String>,
    pub owner_role_key: Option<String>,
    pub evidence_refs: Vec<String>,
    pub status: StrategyObjectiveStatus,
    pub created_by: String,
    pub submitted_by: Option<String>,
    pub approved_by: Option<String>,
    pub reviewed_by: Option<String>,
    pub review_reason: Option<String>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}
impl StrategyObjective {
    pub fn new(
        objective_key: String,
        title: String,
        description: Option<String>,
        owner_role_key: Option<String>,
        evidence_refs: Vec<String>,
        created_by: String,
        now_ns: u64,
    ) -> Result<Self, GovernanceError> {
        Ok(Self {
            objective_key: id(&objective_key, "objective_key")?,
            title: text(&title, "title")?,
            description: optional_text(description, "description")?,
            owner_role_key: match owner_role_key {
                Some(v) => Some(id(&v, "owner_role_key")?),
                None => None,
            },
            evidence_refs: evidence(evidence_refs)?,
            status: StrategyObjectiveStatus::Draft,
            created_by: id(&created_by, "created_by")?,
            submitted_by: None,
            approved_by: None,
            reviewed_by: None,
            review_reason: None,
            created_at_ns: now_ns,
            updated_at_ns: now_ns,
        })
    }
    pub fn submit(&mut self, actor: &ActorContext, now_ns: u64) -> Result<(), GovernanceError> {
        actor.require_human()?;
        if self.status != StrategyObjectiveStatus::Draft {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: "submitted",
            });
        }
        self.status = StrategyObjectiveStatus::Submitted;
        self.submitted_by = Some(actor.principal.to_text());
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn approve(
        &mut self,
        actor: &ActorContext,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), GovernanceError> {
        actor.require_human()?;
        let reason = text(reason, "reason")?;
        if self.status != StrategyObjectiveStatus::Submitted {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: "approved",
            });
        }
        if actor.principal.to_text() == self.created_by
            || self.submitted_by.as_deref() == Some(actor.principal.to_text().as_str())
        {
            return Err(GovernanceError::InvalidInput(
                "creator or submitter cannot approve own strategy objective".to_owned(),
            ));
        }
        self.status = StrategyObjectiveStatus::Approved;
        self.approved_by = Some(actor.principal.to_text());
        self.reviewed_by = Some(actor.principal.to_text());
        self.review_reason = Some(reason);
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn reject(
        &mut self,
        actor: &ActorContext,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), GovernanceError> {
        actor.require_human()?;
        let reason = text(reason, "reason")?;
        if self.status != StrategyObjectiveStatus::Submitted
            && self.status != StrategyObjectiveStatus::Approved
        {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: "rejected",
            });
        }
        if actor.principal.to_text() == self.created_by
            || self.submitted_by.as_deref() == Some(actor.principal.to_text().as_str())
        {
            return Err(GovernanceError::InvalidInput(
                "creator or submitter cannot reject own strategy objective".to_owned(),
            ));
        }
        self.status = StrategyObjectiveStatus::Rejected;
        self.reviewed_by = Some(actor.principal.to_text());
        self.review_reason = Some(reason);
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn activate(&mut self, actor: &ActorContext, now_ns: u64) -> Result<(), GovernanceError> {
        actor.require_human()?;
        if self.status != StrategyObjectiveStatus::Approved {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: "active",
            });
        }
        self.status = StrategyObjectiveStatus::Active;
        self.updated_at_ns = now_ns;
        Ok(())
    }
    pub fn complete(&mut self, actor: &ActorContext, now_ns: u64) -> Result<(), GovernanceError> {
        actor.require_human()?;
        if self.status != StrategyObjectiveStatus::Active {
            return Err(GovernanceError::InvalidTransition {
                from: self.status.as_str(),
                to: "completed",
            });
        }
        self.status = StrategyObjectiveStatus::Completed;
        self.updated_at_ns = now_ns;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use candid::Principal;
    const NOW: u64 = 1_700_000_000_000_000_000;
    fn actor(tag: u8) -> ActorContext {
        ActorContext::human(Principal::self_authenticating([tag])).unwrap()
    }
    fn agent(tag: u8) -> ActorContext {
        ActorContext::agent(Principal::self_authenticating([tag])).unwrap()
    }
    #[test]
    fn delphi_study_lifecycle_and_agent_denied() {
        let creator = actor(1);
        let mut study = DelphiStudy::new(
            "study-1".into(),
            Some("location-1".into()),
            "Soil health priorities".into(),
            Some("Advisory only.".into()),
            DelphiVariation::RealTime,
            DelphiFacilitatorType::Hybrid,
            "creator".into(),
            NOW,
        )
        .unwrap();
        assert_eq!(study.status, DelphiStudyStatus::Draft);
        assert!(study.open(&agent(2), NOW + 1).is_err());
        assert_eq!(study.status, DelphiStudyStatus::Draft);
        study.open(&creator, NOW + 1).unwrap();
        assert_eq!(study.status, DelphiStudyStatus::Open);
        assert_eq!(study.opened_at_ns, Some(NOW + 1));
        study.close(&creator, NOW + 2).unwrap();
        assert_eq!(study.status, DelphiStudyStatus::Closed);
        assert_eq!(study.closed_at_ns, Some(NOW + 2));
    }
    #[test]
    fn delphi_recommendation_independent_review_and_advisory_lifecycle() {
        let creator = actor(1);
        let submitter = actor(2);
        let reviewer = actor(3);
        let mut rec = DelphiRecommendation::new(
            "study-1".into(),
            "rec-1".into(),
            "Increase cover crops".into(),
            "Advisory recommendation summary.".into(),
            vec!["evidence-1".into()],
            creator.principal.to_text(),
            NOW,
        )
        .unwrap();
        rec.submit(&submitter, NOW + 1).unwrap();
        assert_eq!(rec.status, AdvisoryStatus::Submitted);
        assert!(rec.verify(&submitter, "self", NOW + 2).is_err());
        assert!(rec.verify(&agent(4), "agent", NOW + 2).is_err());
        rec.verify(&reviewer, "reviewed", NOW + 2).unwrap();
        assert_eq!(rec.status, AdvisoryStatus::Verified);
        rec.publish(&reviewer, NOW + 3).unwrap();
        assert_eq!(rec.status, AdvisoryStatus::Published);
        let mut rejected = DelphiRecommendation::new(
            "study-1".into(),
            "rec-2".into(),
            "Reject".into(),
            "summary".into(),
            vec![],
            "creator".into(),
            NOW,
        )
        .unwrap();
        rejected.submit(&submitter, NOW + 1).unwrap();
        rejected.reject(&reviewer, "no", NOW + 2).unwrap();
        assert_eq!(rejected.status, AdvisoryStatus::Rejected);
        rejected.rework(&reviewer, "fix", NOW + 3).unwrap();
        assert_eq!(rejected.status, AdvisoryStatus::Draft);
    }
    #[test]
    fn minority_report_preserve_minority_position_and_review_boundaries() {
        let creator = actor(1);
        let reviewer = actor(2);
        let mut report = DelphiMinorityReport::new(
            "study-1".into(),
            "minority-1".into(),
            "Minority position".into(),
            "Position summary.".into(),
            "Rationale.".into(),
            vec!["evidence-1".into()],
            Some("Implications.".into()),
            creator.principal.to_text(),
            NOW,
        )
        .unwrap();
        report.submit(&creator, NOW + 1).unwrap();
        assert!(report.verify(&creator, "self", NOW + 2).is_err());
        assert!(report.verify(&agent(3), "agent", NOW + 2).is_err());
        report.verify(&reviewer, "verified", NOW + 2).unwrap();
        assert_eq!(report.status, AdvisoryStatus::Verified);
        assert_eq!(report.verified_by, Some(reviewer.principal.to_text()));
        report.publish(&reviewer, NOW + 3).unwrap();
        assert_eq!(report.status, AdvisoryStatus::Published);
    }
    #[test]
    fn strategy_objective_lifecycle_and_independent_approval() {
        let creator = actor(1);
        let reviewer = actor(2);
        let mut objective = StrategyObjective::new(
            "objective-1".into(),
            "Improve soil health".into(),
            Some("Soil organic matter.".into()),
            Some("role-1".into()),
            vec!["evidence-1".into()],
            creator.principal.to_text(),
            NOW,
        )
        .unwrap();
        objective.submit(&creator, NOW + 1).unwrap();
        assert!(objective.approve(&creator, "self", NOW + 2).is_err());
        assert!(objective.approve(&agent(3), "agent", NOW + 2).is_err());
        objective.approve(&reviewer, "approved", NOW + 2).unwrap();
        assert_eq!(objective.status, StrategyObjectiveStatus::Approved);
        objective.activate(&reviewer, NOW + 3).unwrap();
        assert_eq!(objective.status, StrategyObjectiveStatus::Active);
        objective.complete(&reviewer, NOW + 4).unwrap();
        assert_eq!(objective.status, StrategyObjectiveStatus::Completed);
    }
}
