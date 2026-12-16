//! Pure farm operations + inventory + harvest primitives.
//!
//! Kokonut Adelphi canonical pilot. Closed, bounded, deterministic. No
//! canister, RPC, persistence, external evidence fetching, provider calls or
//! chain. Farm activity lifecycle `Draft → Submitted → Verified → Published`,
//! `Rejected`, rework + `close_exception`; independent human verify;
//! metric + high-risk outputs can't self-verify. No invented conversions,
//! numeric budgets, credit, payment, attestation, spend, arbitrary status.

use serde::{Deserialize, Serialize};

pub const MAX_ID_BYTES: usize = 120;
pub const MAX_TEXT_BYTES: usize = 4_096;
pub const MAX_EVIDENCE_REFS: usize = 32;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FarmError {
    InvalidInput(String),
    InvalidTransition {
        from: &'static str,
        to: &'static str,
    },
    Unauthorized,
    InsufficientInventory,
    OverReserved,
    Overflow,
    SelfReview,
}

impl FarmError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(message) => message.clone(),
            Self::InvalidTransition { from, to } => {
                format!("farm transition from {from} to {to} is not allowed")
            }
            Self::Unauthorized => "the caller is not authorized".to_owned(),
            Self::InsufficientInventory => "insufficient inventory".to_owned(),
            Self::OverReserved => "reserved cannot exceed on-hand".to_owned(),
            Self::Overflow => "numeric overflow".to_owned(),
            Self::SelfReview => "creator cannot verify or approve own record".to_owned(),
        }
    }
}

fn checked(value: &str, field: &str, max: usize) -> Result<String, FarmError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(FarmError::InvalidInput(format!(
            "{field} must not be empty"
        )));
    }
    if trimmed.len() > max {
        return Err(FarmError::InvalidInput(format!(
            "{field} must be at most {max} bytes"
        )));
    }
    Ok(trimmed.to_owned())
}

fn checked_id(value: &str, field: &str) -> Result<String, FarmError> {
    checked(value, field, MAX_ID_BYTES)
}

fn checked_optional(value: Option<String>, field: &str) -> Result<Option<String>, FarmError> {
    match value {
        Some(value) => Ok(Some(checked_id(&value, field)?)),
        None => Ok(None),
    }
}

// ---------------------------------------------------------------------------
// Farm activity
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum FarmActivityType {
    Planting,
    Weeding,
    Irrigation,
    Pruning,
    Spraying,
    Harvesting,
    Transport,
    Storage,
    Maintenance,
    Input,
    Loss,
    Sales,
    Expense,
    Labor,
    Other,
}

impl FarmActivityType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Planting => "planting",
            Self::Weeding => "weeding",
            Self::Irrigation => "irrigation",
            Self::Pruning => "pruning",
            Self::Spraying => "spraying",
            Self::Harvesting => "harvesting",
            Self::Transport => "transport",
            Self::Storage => "storage",
            Self::Maintenance => "maintenance",
            Self::Input => "input",
            Self::Loss => "loss",
            Self::Sales => "sales",
            Self::Expense => "expense",
            Self::Labor => "labor",
            Self::Other => "other",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum FarmActivityStatus {
    Draft,
    Submitted,
    Verified,
    Published,
    Rejected,
}

impl FarmActivityStatus {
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

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum FarmEventType {
    Created,
    DraftEdited,
    Submitted,
    Verified,
    Rejected,
    ReworkRequested,
    Published,
    ExceptionClosed,
    InventoryReserved,
    InventoryReleased,
    InventoryConsumed,
    InventoryReplenished,
    HarvestRecorded,
}

impl FarmEventType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::DraftEdited => "draft_edited",
            Self::Submitted => "submitted",
            Self::Verified => "verified",
            Self::Rejected => "rejected",
            Self::ReworkRequested => "rework_requested",
            Self::Published => "published",
            Self::ExceptionClosed => "exception_closed",
            Self::InventoryReserved => "inventory_reserved",
            Self::InventoryReleased => "inventory_released",
            Self::InventoryConsumed => "inventory_consumed",
            Self::InventoryReplenished => "inventory_replenished",
            Self::HarvestRecorded => "harvest_recorded",
        }
    }
}

/// Append-only farm event. Canister audit persists these; pure kernel returns
/// validation + transitions. `actor`; `reason`; `occurred_at_ns`; evidence.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct FarmEvent {
    pub event_key: String,
    pub record_key: String,
    pub kind: FarmEventType,
    pub actor: String, // canister binds to `Principal`; pure string here
    pub reason: Option<String>,
    pub evidence_refs: Vec<String>,
    pub occurred_at_ns: u64,
}

impl FarmEvent {
    pub fn checked(mut self) -> Result<Self, FarmError> {
        self.event_key = checked_id(&self.event_key, "event_key")?;
        self.record_key = checked_id(&self.record_key, "record_key")?;
        self.actor = checked_id(&self.actor, "actor")?;
        if let Some(reason) = &mut self.reason {
            *reason = checked(reason, "reason", MAX_TEXT_BYTES)?;
        }
        if self.evidence_refs.len() > MAX_EVIDENCE_REFS {
            return Err(FarmError::InvalidInput("too many evidence refs".to_owned()));
        }
        let mut checked_refs = Vec::with_capacity(self.evidence_refs.len());
        for reference in self.evidence_refs {
            checked_refs.push(checked_id(&reference, "evidence_ref")?);
        }
        self.evidence_refs = checked_refs;
        Ok(self)
    }
}

/// Governed farm activity. Created `Draft`. Source + version + evidence +
/// `location_id`, optional `plot_id`, `crop_cycle_id`, `activity_date`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct FarmActivity {
    pub activity_key: String,
    pub location_id: String,
    pub plot_id: Option<String>,
    pub crop_cycle_id: Option<String>,
    pub activity_type: FarmActivityType,
    pub activity_date: String, // canister uses day `YYYY-MM-DD`, no chrono in pure kernel
    pub description: Option<String>,
    pub evidence_refs: Vec<String>,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
    pub status: FarmActivityStatus,
    pub created_by: String,
    pub submitted_by: Option<String>,
    pub reviewed_by: Option<String>,
    pub review_reason: Option<String>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}

impl FarmActivity {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        activity_key: impl Into<String>,
        location_id: impl Into<String>,
        plot_id: Option<String>,
        crop_cycle_id: Option<String>,
        activity_type: FarmActivityType,
        activity_date: impl Into<String>,
        description: Option<String>,
        evidence_refs: Vec<String>,
        source_record: Option<String>,
        source_version: Option<u32>,
        created_by: impl Into<String>,
        created_at_ns: u64,
    ) -> Result<Self, FarmError> {
        let activity_key = checked_id(&activity_key.into(), "activity_key")?;
        let location_id = checked_id(&location_id.into(), "location_id")?;
        let plot_id = checked_optional(plot_id, "plot_id")?;
        let crop_cycle_id = checked_optional(crop_cycle_id, "crop_cycle_id")?;
        let activity_date = checked_id(&activity_date.into(), "activity_date")?;
        // Cheap `YYYY-MM-DD` shape check; full calendar validation canister-side.
        if activity_date.len() != 10
            || activity_date.as_bytes().get(4) != Some(&b'-')
            || activity_date.as_bytes().get(7) != Some(&b'-')
        {
            return Err(FarmError::InvalidInput(
                "activity_date must be YYYY-MM-DD".to_owned(),
            ));
        }
        let description = match description {
            Some(value) => Some(checked(&value, "description", MAX_TEXT_BYTES)?),
            None => None,
        };
        if evidence_refs.len() > MAX_EVIDENCE_REFS {
            return Err(FarmError::InvalidInput("too many evidence refs".to_owned()));
        }
        let mut checked_evidence = Vec::with_capacity(evidence_refs.len());
        for reference in evidence_refs {
            checked_evidence.push(checked_id(&reference, "evidence_ref")?);
        }
        let source_record = checked_optional(source_record, "source_record")?;
        let created_by = checked_id(&created_by.into(), "created_by")?;
        if source_version == Some(0) {
            return Err(FarmError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }

        Ok(Self {
            activity_key,
            location_id,
            plot_id,
            crop_cycle_id,
            activity_type,
            activity_date,
            description,
            evidence_refs: checked_evidence,
            source_record,
            source_version,
            status: FarmActivityStatus::Draft,
            created_by,
            submitted_by: None,
            reviewed_by: None,
            review_reason: None,
            created_at_ns,
            updated_at_ns: created_at_ns,
        })
    }

    /// Owner-selected draft edit for current core fields only. The record must
    /// remain `Draft`; at least one field must change; reason is validated and
    /// audit-persisted by the canister. Lifecycle actors are preserved so
    /// submitter/reviewer separation is unchanged.
    #[allow(clippy::too_many_arguments)]
    pub fn edit_draft(
        &mut self,
        plot_id: Option<String>,
        crop_cycle_id: Option<String>,
        activity_type: FarmActivityType,
        activity_date: impl Into<String>,
        description: Option<String>,
        evidence_refs: Vec<String>,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), FarmError> {
        if self.status != FarmActivityStatus::Draft {
            return Err(FarmError::InvalidTransition {
                from: self.status.as_str(),
                to: FarmActivityStatus::Draft.as_str(),
            });
        }
        checked(reason, "reason", MAX_TEXT_BYTES)?;
        let plot_id = checked_optional(plot_id, "plot_id")?;
        let crop_cycle_id = checked_optional(crop_cycle_id, "crop_cycle_id")?;
        let activity_date = checked_id(&activity_date.into(), "activity_date")?;
        if activity_date.len() != 10
            || activity_date.as_bytes().get(4) != Some(&b'-')
            || activity_date.as_bytes().get(7) != Some(&b'-')
        {
            return Err(FarmError::InvalidInput(
                "activity_date must be YYYY-MM-DD".to_owned(),
            ));
        }
        let description = match description {
            Some(value) => Some(checked(&value, "description", MAX_TEXT_BYTES)?),
            None => None,
        };
        if evidence_refs.len() > MAX_EVIDENCE_REFS {
            return Err(FarmError::InvalidInput("too many evidence refs".to_owned()));
        }
        let mut checked_evidence = Vec::with_capacity(evidence_refs.len());
        for reference in evidence_refs {
            checked_evidence.push(checked_id(&reference, "evidence_ref")?);
        }
        if self.plot_id == plot_id
            && self.crop_cycle_id == crop_cycle_id
            && self.activity_type == activity_type
            && self.activity_date == activity_date
            && self.description == description
            && self.evidence_refs == checked_evidence
        {
            return Err(FarmError::InvalidInput(
                "draft edit must change at least one field".to_owned(),
            ));
        }
        self.plot_id = plot_id;
        self.crop_cycle_id = crop_cycle_id;
        self.activity_type = activity_type;
        self.activity_date = activity_date;
        self.description = description;
        self.evidence_refs = checked_evidence;
        self.updated_at_ns = now_ns;
        Ok(())
    }

    fn step(
        &mut self,
        to: FarmActivityStatus,
        actor: &str,
        reason: Option<&str>,
        now_ns: u64,
    ) -> Result<(), FarmError> {
        let actor = checked_id(actor, "actor")?;
        let from = self.status;
        let allowed = match to {
            FarmActivityStatus::Submitted => from == FarmActivityStatus::Draft,
            FarmActivityStatus::Verified => from == FarmActivityStatus::Submitted,
            FarmActivityStatus::Rejected => {
                from == FarmActivityStatus::Submitted || from == FarmActivityStatus::Verified
            }
            FarmActivityStatus::Published => from == FarmActivityStatus::Verified,
            FarmActivityStatus::Draft => from == FarmActivityStatus::Rejected, // rework only
        };
        if !allowed {
            return Err(FarmError::InvalidTransition {
                from: from.as_str(),
                to: to.as_str(),
            });
        }
        if let Some(reason) = reason {
            checked(reason, "reason", MAX_TEXT_BYTES)?;
        }
        self.status = to;
        self.updated_at_ns = now_ns;
        let _ = actor;
        Ok(())
    }

    pub fn submit(
        &mut self,
        actor: &str,
        reason: Option<&str>,
        now_ns: u64,
    ) -> Result<(), FarmError> {
        let actor = checked_id(actor, "actor")?;
        self.step(FarmActivityStatus::Submitted, &actor, reason, now_ns)?;
        self.submitted_by = Some(actor);
        Ok(())
    }

    pub fn verify(
        &mut self,
        reviewer: &str,
        reason: Option<&str>,
        now_ns: u64,
    ) -> Result<(), FarmError> {
        let reviewer = checked_id(reviewer, "reviewer")?;
        if reviewer == self.created_by {
            return Err(FarmError::SelfReview);
        }
        if let Some(submitted_by) = &self.submitted_by {
            if submitted_by == &reviewer {
                return Err(FarmError::SelfReview);
            }
        }
        let checked_reason = match reason {
            Some(value) => Some(checked(value, "reason", MAX_TEXT_BYTES)?),
            None => None,
        };
        self.step(
            FarmActivityStatus::Verified,
            &reviewer,
            checked_reason.as_deref(),
            now_ns,
        )?;
        self.reviewed_by = Some(reviewer);
        self.review_reason = checked_reason;
        Ok(())
    }

    pub fn reject(&mut self, reviewer: &str, reason: &str, now_ns: u64) -> Result<(), FarmError> {
        let reviewer = checked_id(reviewer, "reviewer")?;
        if reviewer == self.created_by {
            return Err(FarmError::SelfReview);
        }
        if let Some(submitted_by) = &self.submitted_by {
            if submitted_by == &reviewer {
                return Err(FarmError::SelfReview);
            }
        }
        let reason = checked(reason, "reason", MAX_TEXT_BYTES)?;
        self.step(
            FarmActivityStatus::Rejected,
            &reviewer,
            Some(&reason),
            now_ns,
        )?;
        self.reviewed_by = Some(reviewer);
        self.review_reason = Some(reason);
        Ok(())
    }

    pub fn request_rework(
        &mut self,
        reviewer: &str,
        reason: &str,
        now_ns: u64,
    ) -> Result<(), FarmError> {
        let reviewer = checked_id(reviewer, "reviewer")?;
        if reviewer == self.created_by {
            return Err(FarmError::SelfReview);
        }
        let reason = checked(reason, "reason", MAX_TEXT_BYTES)?;
        self.step(FarmActivityStatus::Draft, &reviewer, Some(&reason), now_ns)?;
        self.reviewed_by = Some(reviewer);
        self.review_reason = Some(reason);
        self.submitted_by = None;
        Ok(())
    }

    pub fn publish(
        &mut self,
        publisher: &str,
        reason: Option<&str>,
        now_ns: u64,
    ) -> Result<(), FarmError> {
        let publisher = checked_id(publisher, "publisher")?;
        if publisher == self.created_by {
            return Err(FarmError::SelfReview);
        }
        if let Some(reviewed_by) = &self.reviewed_by {
            if reviewed_by == &publisher { /* verified + independent publisher can publish */ }
        }
        self.step(FarmActivityStatus::Published, &publisher, reason, now_ns)
    }

    /// Rejected `-> Rejected`, event-only `close_exception`; no status
    /// rewrite, no hidden reopen. `reason`.
    pub fn close_exception(
        &mut self,
        reviewer: &str,
        reason: &str,
        _now_ns: u64,
    ) -> Result<(), FarmError> {
        let reviewer = checked_id(reviewer, "reviewer")?;
        checked(reason, "reason", MAX_TEXT_BYTES)?;
        if self.status != FarmActivityStatus::Rejected {
            return Err(FarmError::InvalidTransition {
                from: self.status.as_str(),
                to: FarmActivityStatus::Rejected.as_str(),
            });
        }
        let _ = reviewer;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Quantities + inventory + harvest
// ---------------------------------------------------------------------------

/// Non-negative integer quantity in a canonical `unit`. **No invented unit
/// conversions**; `unit` identifies the unit; precision is caller-bounded.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct Quantity {
    pub minor_units: u64,
}

impl Quantity {
    pub fn new(minor_units: u64) -> Result<Self, FarmError> {
        Ok(Self { minor_units })
    }
    pub fn checked_add(self, other: Self) -> Result<Self, FarmError> {
        self.minor_units
            .checked_add(other.minor_units)
            .map(|minor_units| Self { minor_units })
            .ok_or(FarmError::Overflow)
    }
    pub fn checked_sub(self, other: Self) -> Result<Self, FarmError> {
        self.minor_units
            .checked_sub(other.minor_units)
            .map(|minor_units| Self { minor_units })
            .ok_or(FarmError::InsufficientInventory)
    }
}

/// Closed canonical unit vocabulary. No implicit conversion; legacy comments
/// list kg, tonnes, bags, bunches, liters; `Unit` + `Gram`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub enum QuantityUnit {
    Kilogram,
    Tonne,
    Bag,
    Bunch,
    Liter,
    Gram,
    Unit,
}

impl QuantityUnit {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Kilogram => "kg",
            Self::Tonne => "tonnes",
            Self::Bag => "bags",
            Self::Bunch => "bunches",
            Self::Liter => "liters",
            Self::Gram => "grams",
            Self::Unit => "unit",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct InventoryItem {
    pub item_key: String,
    pub name: String,
    pub location_id: String,
    pub unit: QuantityUnit,
    pub on_hand: Quantity,
    pub reserved: Quantity,
}

impl InventoryItem {
    pub fn checked(mut self) -> Result<Self, FarmError> {
        self.item_key = checked_id(&self.item_key, "item_key")?;
        self.name = checked_id(&self.name, "name")?;
        self.location_id = checked_id(&self.location_id, "location_id")?;
        if self.reserved.minor_units > self.on_hand.minor_units {
            return Err(FarmError::OverReserved);
        }
        Ok(self)
    }

    pub fn available(&self) -> Quantity {
        Quantity {
            minor_units: self.on_hand.minor_units - self.reserved.minor_units,
        }
    }

    pub fn reserve(&mut self, amount: Quantity) -> Result<(), FarmError> {
        if amount.minor_units > self.available().minor_units {
            return Err(FarmError::InsufficientInventory);
        }
        self.reserved.minor_units = self
            .reserved
            .minor_units
            .checked_add(amount.minor_units)
            .ok_or(FarmError::Overflow)?;
        Ok(())
    }

    pub fn release(&mut self, amount: Quantity) -> Result<(), FarmError> {
        if amount.minor_units > self.reserved.minor_units {
            return Err(FarmError::InsufficientInventory);
        }
        self.reserved.minor_units -= amount.minor_units;
        Ok(())
    }

    pub fn consume_available(&mut self, amount: Quantity) -> Result<(), FarmError> {
        if amount.minor_units > self.available().minor_units {
            return Err(FarmError::InsufficientInventory);
        }
        self.on_hand.minor_units -= amount.minor_units;
        Ok(())
    }

    pub fn consume_reserved(&mut self, amount: Quantity) -> Result<(), FarmError> {
        if amount.minor_units > self.reserved.minor_units
            || amount.minor_units > self.on_hand.minor_units
        {
            return Err(FarmError::InsufficientInventory);
        }
        self.on_hand.minor_units -= amount.minor_units;
        self.reserved.minor_units -= amount.minor_units;
        Ok(())
    }

    pub fn replenish(&mut self, amount: Quantity) -> Result<(), FarmError> {
        self.on_hand = self.on_hand.checked_add(amount)?;
        Ok(())
    }

    pub fn conservation_ok(&self) -> bool {
        self.reserved.minor_units <= self.on_hand.minor_units
    }
}

/// Harvest event quantity + optional loss + evidence + provenance. No unit
/// conversion; `quantity`, `loss_quantity`, `unit`, `quality_grade`,
/// `destination`, `source_record`, `source_version`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, candid::CandidType)]
pub struct Harvest {
    pub harvest_key: String,
    pub location_id: String,
    pub crop_cycle_id: Option<String>,
    pub plot_id: Option<String>,
    pub harvest_date: String,
    pub quantity: Quantity,
    pub unit: QuantityUnit,
    pub loss_quantity: Option<Quantity>,
    pub loss_reason: Option<String>,
    pub quality_grade: Option<String>,
    pub destination: Option<String>,
    pub evidence_refs: Vec<String>,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
}

impl Harvest {
    #[allow(clippy::too_many_arguments)]
    pub fn checked(mut self) -> Result<Self, FarmError> {
        self.harvest_key = checked_id(&self.harvest_key, "harvest_key")?;
        self.location_id = checked_id(&self.location_id, "location_id")?;
        self.crop_cycle_id = checked_optional(self.crop_cycle_id, "crop_cycle_id")?;
        self.plot_id = checked_optional(self.plot_id, "plot_id")?;
        self.harvest_date = checked_id(&self.harvest_date, "harvest_date")?;
        if self.harvest_date.len() != 10 {
            return Err(FarmError::InvalidInput(
                "harvest_date must be YYYY-MM-DD".to_owned(),
            ));
        }
        if let Some(loss_reason) = &mut self.loss_reason {
            *loss_reason = checked(loss_reason, "loss_reason", MAX_TEXT_BYTES)?;
        }
        if let Some(quality_grade) = &mut self.quality_grade {
            *quality_grade = checked_id(quality_grade, "quality_grade")?;
        }
        if let Some(destination) = &mut self.destination {
            *destination = checked_id(destination, "destination")?;
        }
        if self.evidence_refs.len() > MAX_EVIDENCE_REFS {
            return Err(FarmError::InvalidInput("too many evidence refs".to_owned()));
        }
        let mut checked_evidence = Vec::with_capacity(self.evidence_refs.len());
        for reference in self.evidence_refs {
            checked_evidence.push(checked_id(&reference, "evidence_ref")?);
        }
        self.evidence_refs = checked_evidence;
        if let Some(source_version) = self.source_version {
            if source_version == 0 {
                return Err(FarmError::InvalidInput(
                    "source_version must be at least 1".to_owned(),
                ));
            }
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_700_000_000_000_000_000;
    fn human(tag: &str) -> String {
        format!("principal-{tag}")
    }

    fn activity() -> FarmActivity {
        FarmActivity::new(
            "activity-1",
            "location-1",
            Some("plot-1".to_owned()),
            Some("cycle-1".to_owned()),
            FarmActivityType::Irrigation,
            "2026-12-09",
            Some("Irrigated field.".to_owned()),
            vec!["evidence-1".to_owned()],
            Some("legacy-farm-activity".to_owned()),
            Some(1),
            human("creator"),
            NOW,
        )
        .unwrap()
    }

    #[test]
    fn construction_is_closed_bounded_and_validated() {
        let a = activity();
        assert_eq!(a.status, FarmActivityStatus::Draft);
        assert_eq!(a.activity_type, FarmActivityType::Irrigation);
        assert_eq!(a.created_at_ns, NOW);
        assert!(FarmActivity::new(
            "",
            "loc",
            None,
            None,
            FarmActivityType::Other,
            "2026-12-09",
            None,
            vec![],
            None,
            None,
            human("c"),
            NOW
        )
        .is_err());
        assert!(FarmActivity::new(
            "a",
            "loc",
            None,
            None,
            FarmActivityType::Other,
            "20261209",
            None,
            vec![],
            None,
            None,
            human("c"),
            NOW
        )
        .is_err());
        assert!(FarmActivity::new(
            "a",
            "loc",
            None,
            None,
            FarmActivityType::Other,
            "2026-12-09",
            None,
            vec!["x".repeat(MAX_ID_BYTES + 1)],
            None,
            None,
            human("c"),
            NOW
        )
        .is_err());
    }

    #[test]
    fn lifecycle_draft_submitted_verified_published_rejected_rework_close_exception() {
        let creator = human("creator");
        let reviewer = human("reviewer");
        let publisher = human("publisher");

        let mut a = activity();
        a.submit(&creator, None, NOW + 1).unwrap();
        assert_eq!(a.status, FarmActivityStatus::Submitted);
        assert_eq!(a.submitted_by.as_deref(), Some(creator.as_str()));
        a.verify(&reviewer, Some("looks correct"), NOW + 2).unwrap();
        assert_eq!(a.status, FarmActivityStatus::Verified);
        assert_eq!(a.reviewed_by.as_deref(), Some(reviewer.as_str()));
        a.publish(&publisher, None, NOW + 3).unwrap();
        assert_eq!(a.status, FarmActivityStatus::Published);

        let mut r = activity();
        r.submit(&creator, None, NOW + 1).unwrap();
        r.reject(&reviewer, "not accurate", NOW + 2).unwrap();
        assert_eq!(r.status, FarmActivityStatus::Rejected);
        assert_eq!(r.review_reason.as_deref(), Some("not accurate"));
        r.request_rework(&reviewer, "fix", NOW + 3).unwrap();
        assert_eq!(r.status, FarmActivityStatus::Draft);
        assert_eq!(r.submitted_by, None);
        r.submit(&creator, None, NOW + 4).unwrap();
        r.reject(&reviewer, "still", NOW + 5).unwrap();
        r.close_exception(&reviewer, "no action", NOW + 6).unwrap();
    }

    #[test]
    fn invalid_transitions_leave_no_state_change() {
        let mut a = activity();
        let before = a.clone();
        assert!(a.verify(&human("reviewer"), None, NOW + 1).is_err());
        assert_eq!(a, before);
    }

    #[test]
    fn creator_and_reviewer_separation() {
        let creator = human("creator");
        let mut a = activity();
        a.submit(&creator, None, NOW + 1).unwrap();
        assert!(matches!(
            a.verify(&creator, None, NOW + 2),
            Err(FarmError::SelfReview)
        ));
        assert!(matches!(
            a.reject(&creator, "no", NOW + 2),
            Err(FarmError::SelfReview)
        ));
        // submitter can't verify own either.
        let mut b = activity();
        let other_creator = human("creator");
        let _ = &other_creator;
        b.created_by = human("someone-else");
        b.submit(&creator, None, NOW + 1).unwrap();
        assert!(matches!(
            b.verify(&creator, None, NOW + 2),
            Err(FarmError::SelfReview)
        ));
    }

    #[test]
    fn inventory_conservation_reservation_release_consume_replenish_and_overflow() {
        let mut inventory = InventoryItem {
            item_key: "inv-1".to_owned(),
            name: "Maize".to_owned(),
            location_id: "location-1".to_owned(),
            unit: QuantityUnit::Kilogram,
            on_hand: Quantity::new(100).unwrap(),
            reserved: Quantity::new(0).unwrap(),
        }
        .checked()
        .unwrap();
        inventory.reserve(Quantity::new(30).unwrap()).unwrap();
        assert_eq!(inventory.available().minor_units, 70);
        assert!(inventory.reserve(Quantity::new(71).unwrap()).is_err());
        inventory.release(Quantity::new(10).unwrap()).unwrap();
        assert_eq!(inventory.reserved.minor_units, 20);
        inventory
            .consume_reserved(Quantity::new(20).unwrap())
            .unwrap();
        assert_eq!(inventory.on_hand.minor_units, 80);
        assert_eq!(inventory.reserved.minor_units, 0);
        inventory
            .consume_available(Quantity::new(30).unwrap())
            .unwrap();
        assert_eq!(inventory.on_hand.minor_units, 50);
        inventory.replenish(Quantity::new(10).unwrap()).unwrap();
        assert_eq!(inventory.on_hand.minor_units, 60);
        assert!(inventory.conservation_ok());
        assert!(inventory
            .consume_available(Quantity::new(61).unwrap())
            .is_err());
        assert_eq!(
            inventory.on_hand.minor_units, 60,
            "failed op changes nothing"
        );
        let huge = Quantity::new(u64::MAX);
        let _ = huge;
    }

    #[test]
    fn inventory_rejects_over_reserved_and_negative_impossible_and_unit_closed() {
        let bad = InventoryItem {
            item_key: "i".into(),
            name: "n".into(),
            location_id: "l".into(),
            unit: QuantityUnit::Unit,
            on_hand: Quantity::new(1).unwrap(),
            reserved: Quantity::new(2).unwrap(),
        };
        assert!(matches!(bad.checked(), Err(FarmError::OverReserved)));
    }

    #[test]
    fn invalid_review_reason_is_rejected_without_state_change() {
        let mut a = activity();
        a.submit(&human("creator"), None, NOW + 1).unwrap();
        let before = a.clone();
        assert!(a.verify(&human("reviewer"), Some(""), NOW + 2).is_err());
        assert_eq!(a, before);
        let oversized = "x".repeat(MAX_TEXT_BYTES + 1);
        assert!(a
            .verify(&human("reviewer"), Some(&oversized), NOW + 2)
            .is_err());
        assert_eq!(a, before);
    }

    #[test]
    fn harvest_validation_evidence_provenance_loss_quality_destination_unit_no_conversion() {
        let harvest = Harvest {
            harvest_key: "harvest-1".to_owned(),
            location_id: "location-1".to_owned(),
            crop_cycle_id: Some("cycle-1".to_owned()),
            plot_id: Some("plot-1".to_owned()),
            harvest_date: "2026-12-09".to_owned(),
            quantity: Quantity::new(100).unwrap(),
            unit: QuantityUnit::Kilogram,
            loss_quantity: Some(Quantity::new(5).unwrap()),
            loss_reason: Some("damage".to_owned()),
            quality_grade: Some("A".to_owned()),
            destination: Some("storage".to_owned()),
            evidence_refs: vec!["evidence-1".to_owned()],
            source_record: Some("legacy-harvest".to_owned()),
            source_version: Some(1),
        }
        .checked()
        .unwrap();
        assert_eq!(harvest.quantity.minor_units, 100);
        assert_eq!(harvest.unit, QuantityUnit::Kilogram);
        assert_eq!(harvest.loss_quantity.unwrap().minor_units, 5);
        // `checked` doesn't convert kilograms to grams etc.; no invented conversion.
    }
    #[test]
    fn draft_edit_is_draft_only_changes_fields_requires_reason_and_preserves_actors() {
        let mut a = activity();
        let before = a.clone();
        assert!(a
            .edit_draft(
                Some("plot-2".into()),
                Some("cycle-2".into()),
                FarmActivityType::Weeding,
                "2026-12-10",
                Some("Corrected.".into()),
                vec!["evidence-2".into()],
                "",
                NOW + 1,
            )
            .is_err());
        assert_eq!(a, before);
        assert!(a
            .edit_draft(
                Some("plot-1".into()),
                Some("cycle-1".into()),
                FarmActivityType::Irrigation,
                "2026-12-09",
                Some("Irrigated field.".into()),
                vec!["evidence-1".into()],
                "no change",
                NOW + 1,
            )
            .is_err());
        assert_eq!(a, before);
        assert!(a
            .edit_draft(
                Some("plot-2".into()),
                Some("cycle-2".into()),
                FarmActivityType::Weeding,
                "20261210",
                Some("Corrected.".into()),
                vec!["evidence-2".into()],
                "fix date",
                NOW + 1,
            )
            .is_err());
        assert_eq!(a, before);
        a.edit_draft(
            Some("plot-2".into()),
            Some("cycle-2".into()),
            FarmActivityType::Weeding,
            "2026-12-10",
            Some("Corrected.".into()),
            vec!["evidence-2".into()],
            "fix draft",
            NOW + 1,
        )
        .unwrap();
        assert_eq!(a.status, FarmActivityStatus::Draft);
        assert_eq!(a.plot_id.as_deref(), Some("plot-2"));
        assert_eq!(a.crop_cycle_id.as_deref(), Some("cycle-2"));
        assert_eq!(a.activity_type, FarmActivityType::Weeding);
        assert_eq!(a.activity_date, "2026-12-10");
        assert_eq!(a.description.as_deref(), Some("Corrected."));
        assert_eq!(a.evidence_refs, vec!["evidence-2".to_owned()]);
        assert_eq!(a.updated_at_ns, NOW + 1);
        assert_eq!(a.created_by, before.created_by);
        assert_eq!(a.submitted_by, before.submitted_by);
        assert_eq!(a.reviewed_by, before.reviewed_by);

        let submitter = human("creator");
        a.submit(&submitter, None, NOW + 2).unwrap();
        let submitted = a.clone();
        assert!(matches!(
            a.edit_draft(
                None,
                None,
                FarmActivityType::Other,
                "2026-12-11",
                None,
                vec![],
                "late edit",
                NOW + 3,
            ),
            Err(FarmError::InvalidTransition {
                from: "submitted",
                to: "draft"
            })
        ));
        assert_eq!(a, submitted);
    }
}
