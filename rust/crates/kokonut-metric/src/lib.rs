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
    AdaptiveStewardshipActionCompletionPctInput, AdoptionBarrierResolutionPctInput,
    AlignedCapitalSharePctInput, AllocatedSharedCostInput, AntiCapturePolicyCountInput,
    AttestationCoverageInput, BaselineAssetValueInput, BaselineCashFlowInput, BaselineCostInput,
    BaselineRevenueInput, BenefitDistributionTransparencyInput, BioBatchYieldInput,
    BioDistributionRecipientCountInput, BioInputProvenanceRateInput, BioLacInputShareInput,
    BioQualityTestPassRateInput, BioRecipeReuseCountInput, BiocontrolEffectivenessPctInput,
    BiodiversityDeltaInput, BiologicalControlPctInput, BuyerDiversificationScoreInput,
    BuyerPipelineValueInput, BuyerRetentionRateInput, CapitalEfficiencyUsdPerOutputInput,
    CapitalLeverageRatioInput, CapitalProviderUtilityScoreInput, ChemicalUseReductionPctInput,
    CommonsRedistributionPctInput, CommunityGovernanceParticipationPctInput,
    CommunityTrustSignalInput, CommunityVetoEnabledInput, ComputationRun,
    CostPerBeneficiaryUsdInput, CostPerHectareRestoredUsdInput, CostPerPlannedFarmUsdInput,
    CropNoiInput, CropRevenueInput, CulturalCapitalActivityCountInput,
    CulturalPreservationActivityCountInput, DecompositionRatePctPerDayInput,
    DemandCoveragePctInput, DemandSeasonalityIndexInput, DemandSupplyGapTonnesInput,
    DigitalLegoUsageInput, DirectCropCostInput, DiscountRatePctInput, DownsideRunwayMonthsInput,
    EbfAirQualityScoreInput, EbfBiodiversityScoreInput, EbfCarbonSequestrationScoreInput,
    EbfEquityCommunityScoreInput, EbfImplementationQualityScoreInput, EbfOverallScoreInput,
    EbfSoilHealthScoreInput, EbfWaterManagementScoreInput, EcologicalInteractionCountInput,
    EmergencyResponseTimeDaysInput, EnergyFlowEfficiencyPctInput, EnergyUseEfficiencyKgKwhInput,
    ExtractiveCapitalRiskCountInput, FarmLaunchCostUsdInput, FederationProtocolCountInput,
    FeedConversionRatioInput, FertilizerUseEfficiencyKgKgInput,
    FieldReportingBurdenReductionPctInput, FirstTimeThroughYieldInput, ForecastAccuracyPctInput,
    ForecastMaeInput, FormulaId, FormulaSpec, FormulaVersion,
    FossilEnergyDisplacementEstimateInput, FoundationalWellbeingScoreInput, GnhAlignmentScoreInput,
    GovernanceDecisionLatencyDaysInput, GovernanceRepresentationCoveragePctInput,
    GovernedLeadTimeInput, GrantDependencyPctInput, GrantFundingRateInput, HectaresRestoredInput,
    IpmComplianceScoreInput, IrrPctInput, LaborEfficiencyKgPerHourInput,
    LandProductivityUsdHaInput, LandStewardshipCommitmentCountInput,
    LandlordDependencyRiskLevelInput, LeafLitterRateKgPerDayInput,
    LocalLanguageAccessCoveragePctInput, LocalLanguageReportingCoverageInput, LossRateInput,
    MarketPenetrationPctInput, MetricDefinition, MetricInput, MetricInputPayload, MetricUnit,
    MetricValue, ModifiedIrrPctInput, MutualAidSupportCountInput, NeedsResolutionRateInput,
    NetCropRevenueInput, NetworkSpeciesDiversityInput, NpvUsdInput, NutrientUseEfficiencyPctInput,
    ObjectiveCompletionPctInput, OpenSourceArtifactReuseCountInput, OperatingMarginPctInput,
    OperatorCapabilityScoreInput, OperatorOrCommunityAllocationPctInput,
    OperatorTimeReclaimedHoursInput, OrganicInputCompliancePctInput, OrganicReadinessScoreInput,
    ParticipatorySignalExperimentCountInput, PeaceAndSafetySignalInput,
    PestOutbreakProbabilityInput, PesticideIntensityKgHaInput, PopulationStabilityIndexInput,
    PracticePaybackMonthsInput, PredationRatePerDayInput, ProjectedRoiPctInput,
    PseudonymousParticipationEnabledInput, PublicGoodsAllocationPctInput,
    RainfallIrrigationDeltaMmInput, RedistributionMechanismCountInput,
    RegenerativeCostSavingsPctInput, ReinvestmentRatePctInput, RenewableEnergySharePctInput,
    ReplicationReadinessScoreInput, ResourceIntensityIndexInput, RevenuePerAcreUsdInput,
    RewardCalibrationScoreInput, ReworkRateInput, RiskMitigationCoveragePctInput,
    ScalingReadinessScoreInput, SoilCarbonDeltaTHaInput, SourceRecordRef,
    SpeciesDiversityDeltaInput, SpeciesRichnessPerHectareInput, SustainabilityRunwayMonthsInput,
    TokenRewardsPerEpochInput, TrainingAccessHoursInput, TrainingImprovementPctInput,
    TreeDensityPerHectareInput, TreeSurvivalRatePctInput, TrophicBalanceIndexInput,
    ValueFlowedInput, VulnerableGroupAccessCoveragePctInput, WalletRetentionInput,
    WaterUseEfficiencyKgM3Input, WorkerSafetySignalInput, YieldDeltaKgInput, COUNT_SCALE,
    FIELD_REPORTING_BURDEN_MAX_SCALED, FIELD_REPORTING_BURDEN_MIN_SCALED,
    HECTARES_TO_ACRES_DENOMINATOR, HECTARES_TO_ACRES_NUMERATOR, HOURS_SCALE, LEAD_TIME_SCALE,
    LEAD_TIME_SCALE_FACTOR, MAE_SCALE, MONTHS_SCALE, MONTHS_SCALE_FACTOR, PERCENT_SCALE,
    PERCENT_SCALE_FACTOR, PLANNED_HECTARES_SCALE_FACTOR, RATIO_SCALE, RATIO_SCALE_FACTOR,
    REGENERATIVE_COST_SAVINGS_MAX_SCALED, REGENERATIVE_COST_SAVINGS_MIN_SCALED,
    REVENUE_PER_ACRE_NUMERATOR_FACTOR, ROI_PERCENT_SCALE, ROI_PERCENT_SCALE_FACTOR,
    SCORE_0_TO_10_MAX_TENTHS, SCORE_0_TO_10_SCALE, SECONDS_PER_DAY, TONNES_SCALE,
    TRAINING_IMPROVEMENT_MAX_SCALED, TRAINING_IMPROVEMENT_MIN_SCALED, USD_SCALE,
};
