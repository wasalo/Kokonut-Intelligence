//! Deterministic metric formulas and provenance for the ICP-native engine.
//!
//! This crate is deliberately independent of the canister runtime. It owns the
//! closed formula registry, fixed-point arithmetic, canonical input encoding
//! and differential-test surface. The canister adds authorization, stable
//! storage and review state; it must not reimplement a formula here.

pub mod error;
pub mod formula;
pub mod model;

pub use error::MetricError;
pub use formula::{compute, formula_spec, FORMULA_SPECS};
pub use model::{
    ComputationRun, FirstTimeThroughYieldInput, FormulaId, FormulaSpec, FormulaVersion,
    LossRateInput, MetricDefinition, MetricInput, MetricInputPayload, MetricUnit, MetricValue,
    SourceRecordRef, PERCENT_SCALE, PERCENT_SCALE_FACTOR,
};
