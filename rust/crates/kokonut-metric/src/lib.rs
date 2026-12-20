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
    AdoptionBarrierResolutionPctInput, AntiCapturePolicyCountInput, BioBatchYieldInput,
    BioDistributionRecipientCountInput, BioInputProvenanceRateInput, BioLacInputShareInput,
    BioQualityTestPassRateInput, BioRecipeReuseCountInput, BuyerRetentionRateInput,
    CapitalEfficiencyUsdPerOutputInput, CapitalLeverageRatioInput, CommonsRedistributionPctInput,
    ComputationRun, CostPerBeneficiaryUsdInput, CostPerHectareRestoredUsdInput,
    CostPerPlannedFarmUsdInput, CulturalCapitalActivityCountInput, DemandCoveragePctInput,
    DemandSupplyGapTonnesInput, DownsideRunwayMonthsInput, EmergencyResponseTimeDaysInput,
    FarmLaunchCostUsdInput, FederationProtocolCountInput, FirstTimeThroughYieldInput,
    ForecastAccuracyPctInput, ForecastMaeInput, FormulaId, FormulaSpec, FormulaVersion,
    GovernanceDecisionLatencyDaysInput, GovernedLeadTimeInput, GrantDependencyPctInput,
    GrantFundingRateInput, LocalLanguageReportingCoverageInput, LossRateInput,
    MarketPenetrationPctInput, MetricDefinition, MetricInput, MetricInputPayload, MetricUnit,
    MetricValue, MutualAidSupportCountInput, NeedsResolutionRateInput,
    NetworkSpeciesDiversityInput, ObjectiveCompletionPctInput, OpenSourceArtifactReuseCountInput,
    OperatorOrCommunityAllocationPctInput, ParticipatorySignalExperimentCountInput,
    PracticePaybackMonthsInput, ProjectedRoiPctInput, PublicGoodsAllocationPctInput,
    RedistributionMechanismCountInput, RegenerativeCostSavingsPctInput, ReinvestmentRatePctInput,
    RevenuePerAcreUsdInput, ReworkRateInput, RiskMitigationCoveragePctInput, SourceRecordRef,
    SustainabilityRunwayMonthsInput, TrainingAccessHoursInput, TrainingImprovementPctInput,
    COUNT_SCALE, HECTARES_TO_ACRES_DENOMINATOR, HECTARES_TO_ACRES_NUMERATOR, HOURS_SCALE,
    LEAD_TIME_SCALE, LEAD_TIME_SCALE_FACTOR, MAE_SCALE, MONTHS_SCALE, MONTHS_SCALE_FACTOR,
    PERCENT_SCALE, PERCENT_SCALE_FACTOR, PLANNED_HECTARES_SCALE_FACTOR, RATIO_SCALE,
    RATIO_SCALE_FACTOR, REGENERATIVE_COST_SAVINGS_MAX_SCALED, REGENERATIVE_COST_SAVINGS_MIN_SCALED,
    REVENUE_PER_ACRE_NUMERATOR_FACTOR, ROI_PERCENT_SCALE, ROI_PERCENT_SCALE_FACTOR,
    SECONDS_PER_DAY, TONNES_SCALE, TRAINING_IMPROVEMENT_MAX_SCALED,
    TRAINING_IMPROVEMENT_MIN_SCALED, USD_SCALE,
};
