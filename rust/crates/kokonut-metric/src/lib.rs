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
    AdoptionBarrierResolutionPctInput, BioBatchYieldInput, BioDistributionRecipientCountInput,
    BioInputProvenanceRateInput, BioLacInputShareInput, BioQualityTestPassRateInput,
    BioRecipeReuseCountInput, ComputationRun, CostPerBeneficiaryUsdInput,
    CostPerHectareRestoredUsdInput, CostPerPlannedFarmUsdInput, DownsideRunwayMonthsInput,
    FarmLaunchCostUsdInput, FirstTimeThroughYieldInput, ForecastAccuracyPctInput, ForecastMaeInput,
    FormulaId, FormulaSpec, FormulaVersion, GovernedLeadTimeInput, GrantDependencyPctInput,
    LossRateInput, MetricDefinition, MetricInput, MetricInputPayload, MetricUnit, MetricValue,
    OpenSourceArtifactReuseCountInput, ProjectedRoiPctInput, PublicGoodsAllocationPctInput,
    ReinvestmentRatePctInput, ReworkRateInput, RiskMitigationCoveragePctInput, SourceRecordRef,
    SustainabilityRunwayMonthsInput, COUNT_SCALE, LEAD_TIME_SCALE, LEAD_TIME_SCALE_FACTOR,
    MAE_SCALE, MONTHS_SCALE, MONTHS_SCALE_FACTOR, PERCENT_SCALE, PERCENT_SCALE_FACTOR,
    PLANNED_HECTARES_SCALE_FACTOR, ROI_PERCENT_SCALE, ROI_PERCENT_SCALE_FACTOR, SECONDS_PER_DAY,
    USD_SCALE,
};
