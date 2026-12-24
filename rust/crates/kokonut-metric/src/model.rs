use std::collections::BTreeMap;

use candid::CandidType;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::error::MetricError;

pub const PERCENT_SCALE: u8 = 2;
pub const PERCENT_SCALE_FACTOR: u128 = 10_000;
pub const COUNT_SCALE: u8 = 0;
pub const LEAD_TIME_SCALE: u8 = 4;
pub const LEAD_TIME_SCALE_FACTOR: u128 = 10_000;
pub const MONTHS_SCALE: u8 = 4;
pub const MONTHS_SCALE_FACTOR: u128 = 10_000;
pub const MAE_SCALE: u8 = 4;
pub const USD_SCALE: u8 = 2;
pub const ROI_PERCENT_SCALE: u8 = 4;
pub const ROI_PERCENT_SCALE_FACTOR: u128 = 1_000_000;
pub const PLANNED_HECTARES_SCALE_FACTOR: u128 = 10_000;
pub const TRAINING_IMPROVEMENT_MIN_SCALED: i64 = -10_000;
pub const TRAINING_IMPROVEMENT_MAX_SCALED: i64 = 50_000;
/// Exact legacy 2.47105 acres-per-hectare factor: 247105 / 100000.
pub const HECTARES_TO_ACRES_NUMERATOR: u128 = 247_105;
pub const HECTARES_TO_ACRES_DENOMINATOR: u128 = 100_000;
/// 10^4 (hectare scale) * 10^5 (conversion denominator) for USD-per-acre cents.
pub const REVENUE_PER_ACRE_NUMERATOR_FACTOR: u128 = 1_000_000_000;
pub const RATIO_SCALE: u8 = 4;
pub const RATIO_SCALE_FACTOR: u128 = 10_000;
pub const TONNES_SCALE: u8 = 4;
pub const HOURS_SCALE: u8 = 2;
pub const SCORE_0_TO_10_SCALE: u8 = 1;
pub const SCORE_0_TO_10_MAX_TENTHS: u64 = 100;
pub const FIELD_REPORTING_BURDEN_MIN_SCALED: i64 = -1_000_000;
pub const FIELD_REPORTING_BURDEN_MAX_SCALED: i64 = 1_000_000;
pub const REGENERATIVE_COST_SAVINGS_MIN_SCALED: i64 = -10_000;
pub const REGENERATIVE_COST_SAVINGS_MAX_SCALED: i64 = 10_000;
pub const SECONDS_PER_DAY: u64 = 86_400;
pub const MAX_SOURCE_RECORDS: usize = 100;
pub const MAX_SOURCE_KIND_BYTES: usize = 64;
pub const MAX_SOURCE_ID_BYTES: usize = 128;

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MetricUnit {
    Percent,
    /// Stock or stock-change per hectare; repository legacy unit `tonnes_per_ha`.
    TonnesPerHectare,
    /// Elapsed days; repository legacy unit `days`.
    Days,
    /// Integer count; repository legacy unit `count`.
    Count,
    /// Elapsed months; repository legacy unit `months`.
    Months,
    /// Generic metric-of-measure unit; repository legacy unit `unit_of_metric`.
    UnitOfMetric,
    /// US dollars; repository legacy unit `USD`.
    Usd,
    /// US dollars per farm; repository legacy unit `USD/farm`.
    UsdPerFarm,
    /// US dollars per beneficiary; repository legacy unit `USD/beneficiary`.
    UsdPerBeneficiary,
    /// US dollars per hectare; repository legacy unit `USD/hectare`.
    UsdPerHectare,
    /// US dollars per acre; repository legacy unit `usd_per_acre`.
    UsdPerAcre,
    /// Dimensionless ratio; repository legacy unit `ratio`.
    Ratio,
    /// Tonnes; repository legacy unit `tonnes`.
    Tonnes,
    /// Hours; repository legacy unit `hours`.
    Hours,
    /// Normalized 0-10 score; repository legacy unit `score_0_10`.
    Score0To10,
    /// Hectares; repository legacy unit `hectares`.
    Hectares,
    /// Dimensionless index; repository legacy unit `index`.
    Index,
    /// Kilograms per hour; repository legacy unit `kg_per_hour`.
    KilogramsPerHour,
    /// Kilograms; repository legacy unit `kg`.
    Kilograms,
    /// Species per hectare; repository legacy unit `species_per_ha`.
    SpeciesPerHectare,
    /// Millimetres; repository legacy unit `mm`.
    Millimetres,
    /// Kilograms per day; repository legacy unit `kg_per_day`.
    KilogramsPerDay,
    /// Percentage points per day; repository legacy unit `percentage_per_day`.
    PercentPerDay,
    /// Events per day; repository legacy unit `events_per_day`.
    EventsPerDay,
    /// Token amount; repository legacy unit `token_amount`.
    TokenAmount,
    /// Normalized 0-1 score; repository legacy unit `score_0_1`.
    Score0To1,
    /// Trees per hectare; repository legacy unit `trees_per_hectare`.
    TreesPerHectare,
    /// Kilograms per cubic metre; repository legacy unit `kg/m³`.
    KilogramsPerCubicMetre,
    /// Kilograms per kilowatt hour; repository legacy unit `kg/kWh`.
    KilogramsPerKilowattHour,
    /// Kilograms per kilogram; repository legacy unit `kg/kg`.
    KilogramsPerKilogram,
    /// Kilograms per hectare; repository legacy unit `kg/ha`.
    KilogramsPerHectare,
    /// Score on a 0-100 scale; repository legacy unit `score`.
    Score0To100,
    /// Change/delta value; repository legacy unit `delta`.
    Delta,
    /// Boolean flag; repository legacy unit `boolean`.
    Boolean,
    /// Qualitative risk level; repository legacy unit `risk_level`.
    RiskLevel,
    /// Tonnes CO2 equivalent; repository legacy unit `tCO2e`.
    TonnesCo2Equivalent,
}

impl MetricUnit {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Percent => "percent",
            Self::TonnesPerHectare => "tonnes_per_ha",
            Self::Days => "days",
            Self::Count => "count",
            Self::Months => "months",
            Self::UnitOfMetric => "unit_of_metric",
            Self::Usd => "USD",
            Self::UsdPerFarm => "USD/farm",
            Self::UsdPerBeneficiary => "USD/beneficiary",
            Self::UsdPerHectare => "USD/hectare",
            Self::UsdPerAcre => "usd_per_acre",
            Self::Ratio => "ratio",
            Self::Tonnes => "tonnes",
            Self::Hours => "hours",
            Self::Score0To10 => "score_0_10",
            Self::Hectares => "hectares",
            Self::Index => "index",
            Self::KilogramsPerHour => "kg_per_hour",
            Self::Kilograms => "kg",
            Self::SpeciesPerHectare => "species_per_ha",
            Self::Millimetres => "mm",
            Self::KilogramsPerDay => "kg_per_day",
            Self::PercentPerDay => "percentage_per_day",
            Self::EventsPerDay => "events_per_day",
            Self::TokenAmount => "token_amount",
            Self::Score0To1 => "score_0_1",
            Self::TreesPerHectare => "trees_per_hectare",
            Self::KilogramsPerCubicMetre => "kg/m³",
            Self::KilogramsPerKilowattHour => "kg/kWh",
            Self::KilogramsPerKilogram => "kg/kg",
            Self::KilogramsPerHectare => "kg/ha",
            Self::Score0To100 => "score",
            Self::Delta => "delta",
            Self::Boolean => "boolean",
            Self::RiskLevel => "risk_level",
            Self::TonnesCo2Equivalent => "tCO2e",
        }
    }
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum FormulaId {
    LossRatePct,
    FirstTimeThroughYieldPct,
    /// Repository `soil_carbon_delta`, v1:
    /// `after_measurement.carbon_tonnes_per_ha - baseline.carbon_tonnes_per_ha`.
    SoilCarbonDelta,
    /// Repository `governed_lead_time_days`, v1:
    /// `avg(draft->published elapsed seconds) / 86400`.
    GovernedLeadTimeDays,
    /// Repository `rework_rate_pct`, v1:
    /// `published_with_rejection / published * 100`.
    ReworkRatePct,
    /// Repository `bio_batch_yield_pct`, v1: `(output_kg_total / input_kg_total) * 100`.
    BioBatchYieldPct,
    /// Repository `bio_input_provenance_rate_pct`, v1:
    /// `verified_count / total_count * 100`.
    BioInputProvenanceRatePct,
    /// Repository `bio_lac_input_share_pct`, v1:
    /// `lac_count / total_count * 100`.
    BioLacInputSharePct,
    /// Repository `bio_quality_test_pass_rate_pct`, v1:
    /// `pass_count / total_count * 100`.
    BioQualityTestPassRatePct,
    /// Repository `bio_recipe_reuse_count`, v1:
    /// `count(bio_factory_batch where recipe_id = X)`.
    BioRecipeReuseCount,
    /// Repository `bio_distribution_recipient_count`, v1:
    /// `count(DISTINCT recipient_name)`.
    BioDistributionRecipientCount,
    /// Repository `grant_dependency_pct`, v1:
    /// `grants_received / total_inflows * 100`.
    GrantDependencyPct,
    /// Repository `reinvestment_rate_pct`, v1:
    /// `reinvestment_value / eligible_value_flowed * 100`.
    ReinvestmentRatePct,
    /// Repository `public_goods_allocation_pct`, v1:
    /// `public_goods_allocation / eligible_revenue * 100`.
    PublicGoodsAllocationPct,
    /// Repository `sustainability_runway_months`, v1:
    /// `running_balance / monthly_net_burn`.
    SustainabilityRunwayMonths,
    /// Repository `risk_mitigation_coverage_pct`, v1:
    /// `mitigated_material_risks / material_risks * 100`.
    RiskMitigationCoveragePct,
    /// Repository `forecast_mae`, v1:
    /// `avg(absolute_error)` from verified/published prediction accuracy records.
    ForecastMae,
    /// Repository `forecast_accuracy_pct`, v1:
    /// `100 - avg(percentage_error)` for verified/published yield records.
    ForecastAccuracyPct,
    /// Repository `farm_launch_cost_usd`, v1:
    /// `total_launch_cost_usd` from published launch economics.
    FarmLaunchCostUsd,
    /// Repository `cost_per_planned_farm_usd`, v1:
    /// `total_launch_cost_usd / planned_farm_count`.
    CostPerPlannedFarmUsd,
    /// Repository `projected_roi_pct`, v1:
    /// `projected_annual_noi_usd / total_launch_cost_usd * 100`.
    ProjectedRoiPct,
    /// Repository `cost_per_beneficiary_usd`, v1:
    /// `total_launch_cost_usd / expected_beneficiary_count`.
    CostPerBeneficiaryUsd,
    /// Repository `cost_per_hectare_restored_usd`, v1:
    /// `total_launch_cost_usd / planned_hectares`.
    CostPerHectareRestoredUsd,
    /// Repository `downside_runway_months`, v1:
    /// `downside_runway_months` from a published stress test.
    DownsideRunwayMonths,
    /// Repository `adoption_barrier_resolution_pct`, v1:
    /// `(resolved + mitigating barriers) / total barriers * 100`.
    AdoptionBarrierResolutionPct,
    /// Repository `open_source_artifact_reuse_count`, v1:
    /// `reuse_count` from a published open-source artifact.
    OpenSourceArtifactReuseCount,
    /// Repository `training_improvement_pct`, v1:
    /// `(post_score - pre_score) / pre_score * 100`.
    TrainingImprovementPct,
    /// Repository `revenue_per_acre_usd`, v1:
    /// revenue divided by hectare area converted to acres at 2.47105.
    RevenuePerAcreUsd,
    /// Repository `capital_efficiency_usd_per_output`, v1.
    CapitalEfficiencyUsdPerOutput,
    /// Repository `regenerative_cost_savings_pct`, v1.
    RegenerativeCostSavingsPct,
    /// Repository `practice_payback_months`, v1.
    PracticePaybackMonths,
    /// Repository `governance_decision_latency_days`, v1.
    GovernanceDecisionLatencyDays,
    /// Repository `capital_leverage_ratio`, v1.
    CapitalLeverageRatio,
    /// Repository `objective_completion_pct`, v1.
    ObjectiveCompletionPct,
    /// Repository `needs_resolution_rate`, v1.
    NeedsResolutionRate,
    /// Repository `grant_funding_rate`, v1.
    GrantFundingRate,
    /// Repository `network_species_diversity`, v1.
    NetworkSpeciesDiversity,
    /// Repository `emergency_response_time_days`, v1.
    EmergencyResponseTimeDays,
    /// Repository `demand_coverage_pct`, v1.
    DemandCoveragePct,
    /// Repository `market_penetration_pct`, v1.
    MarketPenetrationPct,
    /// Repository `demand_supply_gap_tonnes`, v1.
    DemandSupplyGapTonnes,
    /// Repository `buyer_retention_rate`, v1.
    BuyerRetentionRate,
    /// Repository `local_language_reporting_coverage`, v1.
    LocalLanguageReportingCoverage,
    /// Repository `training_access_hours`, v1.
    TrainingAccessHours,
    /// Repository `cultural_capital_activity_count`, v1.
    CulturalCapitalActivityCount,
    /// Repository `anti_capture_policy_count`, v1.
    AntiCapturePolicyCount,
    /// Repository `federation_protocol_count`, v1.
    FederationProtocolCount,
    /// Repository `mutual_aid_support_count`, v1.
    MutualAidSupportCount,
    /// Repository `redistribution_mechanism_count`, v1.
    RedistributionMechanismCount,
    /// Repository `participatory_signal_experiment_count`, v1.
    ParticipatorySignalExperimentCount,
    /// Repository `commons_redistribution_pct`, v1.
    CommonsRedistributionPct,
    /// Repository `operator_or_community_allocation_pct`, v1.
    OperatorOrCommunityAllocationPct,
    /// Repository `operator_time_reclaimed_hours`, v1.
    OperatorTimeReclaimedHours,
    /// Repository `field_reporting_burden_reduction_pct`, v1.
    FieldReportingBurdenReductionPct,
    /// Repository `aligned_capital_share_pct`, v1.
    AlignedCapitalSharePct,
    /// Repository `extractive_capital_risk_count`, v1.
    ExtractiveCapitalRiskCount,
    /// Repository `governance_representation_coverage_pct`, v1.
    GovernanceRepresentationCoveragePct,
    /// Repository `land_stewardship_commitment_count`, v1.
    LandStewardshipCommitmentCount,
    /// Repository `ebf_air_quality_score`, v1.
    EbfAirQualityScore,
    /// Repository `ebf_water_management_score`, v1.
    EbfWaterManagementScore,
    /// Repository `ebf_soil_health_score`, v1.
    EbfSoilHealthScore,
    /// Repository `ebf_biodiversity_score`, v1.
    EbfBiodiversityScore,
    /// Repository `ebf_carbon_sequestration_score`, v1.
    EbfCarbonSequestrationScore,
    /// Repository `ebf_equity_community_score`, v1.
    EbfEquityCommunityScore,
    /// Repository `ebf_implementation_quality_score`, v1.
    EbfImplementationQualityScore,
    /// Repository `ebf_overall_score`, v1.
    EbfOverallScore,
    /// Repository `benefit_distribution_transparency`, v1.
    BenefitDistributionTransparency,
    /// Repository `community_trust_signal`, v1.
    CommunityTrustSignal,
    /// Repository `operator_capability_score`, v1.
    OperatorCapabilityScore,
    /// Repository `worker_safety_signal`, v1.
    WorkerSafetySignal,
    /// Repository `scaling_readiness_score`, v1.
    ScalingReadinessScore,
    /// Repository `capital_provider_utility_score`, v1.
    CapitalProviderUtilityScore,
    /// Repository `gnh_alignment_score`, v1.
    GnhAlignmentScore,
    /// Repository `cultural_preservation_activity_count`, v1.
    CulturalPreservationActivityCount,
    /// Repository `local_language_access_coverage_pct`, v1.
    LocalLanguageAccessCoveragePct,
    /// Repository `renewable_energy_share_pct`, v1.
    RenewableEnergySharePct,
    /// Repository `vulnerable_group_access_coverage_pct`, v1.
    VulnerableGroupAccessCoveragePct,
    /// Repository `foundational_wellbeing_score`, v1.
    FoundationalWellbeingScore,
    /// Repository `peace_and_safety_signal`, v1.
    PeaceAndSafetySignal,
    /// Repository `tree_survival_rate_pct`, v1.
    TreeSurvivalRatePct,
    /// Repository `community_governance_participation_pct`, v1.
    CommunityGovernanceParticipationPct,
    /// Repository `adaptive_stewardship_action_completion_pct`, v1.
    AdaptiveStewardshipActionCompletionPct,
    /// Repository `replication_readiness_score`, v1.
    ReplicationReadinessScore,
    /// Repository `hectares_restored`, v1.
    HectaresRestored,
    /// Repository `ecological_interaction_count`, v1.
    EcologicalInteractionCount,
    /// Repository `trophic_balance_index`, v1.
    TrophicBalanceIndex,
    /// Repository `energy_flow_efficiency_pct`, v1.
    EnergyFlowEfficiencyPct,
    /// Repository `population_stability_index`, v1.
    PopulationStabilityIndex,
    /// Repository `pest_outbreak_probability`, v1.
    PestOutbreakProbability,
    /// Repository `biocontrol_effectiveness_pct`, v1.
    BiocontrolEffectivenessPct,
    /// Repository `labor_efficiency_kg_per_hour`, v1.
    LaborEfficiencyKgPerHour,
    /// Repository `resource_intensity_index`, v1.
    ResourceIntensityIndex,
    /// Repository `yield_delta_kg`, v1.
    YieldDeltaKg,
    /// Repository `species_richness_per_ha`, v1.
    SpeciesRichnessPerHectare,
    /// Repository `rainfall_irrigation_delta_mm`, v1.
    RainfallIrrigationDeltaMm,
    /// Repository `leaf_litter_rate_kg_per_day`, v1.
    LeafLitterRateKgPerDay,
    /// Repository `feed_conversion_ratio`, v1.
    FeedConversionRatio,
    /// Repository `decomposition_rate_pct_per_day`, v1.
    DecompositionRatePctPerDay,
    /// Repository `predation_rate_per_day`, v1.
    PredationRatePerDay,
    /// Repository `token_rewards_per_epoch`, v1.
    TokenRewardsPerEpoch,
    /// Repository `reward_calibration_score`, v1.
    RewardCalibrationScore,
    /// Repository `organic_input_compliance_pct`, v1.
    OrganicInputCompliancePct,
    /// Repository `tree_density_per_ha`, v1.
    TreeDensityPerHectare,
    /// Repository `discount_rate_pct`, v1.
    DiscountRatePct,
    /// Repository `water_use_efficiency_kg_m3`, v1.
    WaterUseEfficiencyKgM3,
    /// Repository `energy_use_efficiency_kg_kwh`, v1.
    EnergyUseEfficiencyKgKwh,
    /// Repository `fertilizer_use_efficiency_kg_kg`, v1.
    FertilizerUseEfficiencyKgKg,
    /// Repository `pesticide_intensity_kg_ha`, v1.
    PesticideIntensityKgHa,
    /// Repository `nutrient_use_efficiency_pct`, v1.
    NutrientUseEfficiencyPct,
    /// Repository `biological_control_pct`, v1.
    BiologicalControlPct,
    /// Repository `chemical_use_reduction_pct`, v1.
    ChemicalUseReductionPct,
    /// Repository `buyer_pipeline_value`, v1.
    BuyerPipelineValue,
    /// Repository `demand_seasonality_index`, v1.
    DemandSeasonalityIndex,
    /// Repository `buyer_diversification_score`, v1.
    BuyerDiversificationScore,
    /// Repository `allocated_shared_cost`, v1.
    AllocatedSharedCost,
    /// Repository `baseline_asset_value`, v1.
    BaselineAssetValue,
    /// Repository `baseline_cash_flow`, v1.
    BaselineCashFlow,
    /// Repository `baseline_cost`, v1.
    BaselineCost,
    /// Repository `baseline_revenue`, v1.
    BaselineRevenue,
    /// Repository `crop_noi`, v1.
    CropNoi,
    /// Repository `crop_revenue`, v1.
    CropRevenue,
    /// Repository `direct_crop_cost`, v1.
    DirectCropCost,
    /// Repository `net_crop_revenue`, v1.
    NetCropRevenue,
    /// Repository `value_flowed`, v1.
    ValueFlowed,
    /// Repository `digital_lego_usage`, v1.
    DigitalLegoUsage,
    /// Repository `biodiversity_delta`, v1.
    BiodiversityDelta,
    /// Repository `attestation_coverage`, v1.
    AttestationCoverage,
    /// Repository `operating_margin_pct`, v1.
    OperatingMarginPct,
    /// Repository `npv_usd`, v1.
    NpvUsd,
    /// Repository `irr_pct`, v1.
    IrrPct,
    /// Repository `modified_irr_pct`, v1.
    ModifiedIrrPct,
    /// Repository `soil_carbon_delta_t_ha`, v1.
    SoilCarbonDeltaTHa,
    /// Repository `species_diversity_delta`, v1.
    SpeciesDiversityDelta,
    /// Repository `land_productivity_usd_ha`, v1.
    LandProductivityUsdHa,
    /// Repository `ipm_compliance_score`, v1.
    IpmComplianceScore,
    /// Repository `community_veto_enabled`, v1.
    CommunityVetoEnabled,
    /// Repository `pseudonymous_participation_enabled`, v1.
    PseudonymousParticipationEnabled,
    /// Repository `landlord_dependency_risk_level`, v1.
    LandlordDependencyRiskLevel,
    /// Repository `fossil_energy_displacement_estimate`, v1.
    FossilEnergyDisplacementEstimate,
    /// Repository `organic_readiness_score`, v1.
    OrganicReadinessScore,
    /// Repository `wallet_retention`, v1.
    WalletRetention,
}

impl FormulaId {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LossRatePct => "loss_rate_pct",
            Self::FirstTimeThroughYieldPct => "first_time_through_yield_pct",
            Self::SoilCarbonDelta => "soil_carbon_delta",
            Self::GovernedLeadTimeDays => "governed_lead_time_days",
            Self::ReworkRatePct => "rework_rate_pct",
            Self::BioBatchYieldPct => "bio_batch_yield_pct",
            Self::BioInputProvenanceRatePct => "bio_input_provenance_rate_pct",
            Self::BioLacInputSharePct => "bio_lac_input_share_pct",
            Self::BioQualityTestPassRatePct => "bio_quality_test_pass_rate_pct",
            Self::BioRecipeReuseCount => "bio_recipe_reuse_count",
            Self::BioDistributionRecipientCount => "bio_distribution_recipient_count",
            Self::GrantDependencyPct => "grant_dependency_pct",
            Self::ReinvestmentRatePct => "reinvestment_rate_pct",
            Self::PublicGoodsAllocationPct => "public_goods_allocation_pct",
            Self::SustainabilityRunwayMonths => "sustainability_runway_months",
            Self::RiskMitigationCoveragePct => "risk_mitigation_coverage_pct",
            Self::ForecastMae => "forecast_mae",
            Self::ForecastAccuracyPct => "forecast_accuracy_pct",
            Self::FarmLaunchCostUsd => "farm_launch_cost_usd",
            Self::CostPerPlannedFarmUsd => "cost_per_planned_farm_usd",
            Self::ProjectedRoiPct => "projected_roi_pct",
            Self::CostPerBeneficiaryUsd => "cost_per_beneficiary_usd",
            Self::CostPerHectareRestoredUsd => "cost_per_hectare_restored_usd",
            Self::DownsideRunwayMonths => "downside_runway_months",
            Self::AdoptionBarrierResolutionPct => "adoption_barrier_resolution_pct",
            Self::OpenSourceArtifactReuseCount => "open_source_artifact_reuse_count",
            Self::TrainingImprovementPct => "training_improvement_pct",
            Self::RevenuePerAcreUsd => "revenue_per_acre_usd",
            Self::CapitalEfficiencyUsdPerOutput => "capital_efficiency_usd_per_output",
            Self::RegenerativeCostSavingsPct => "regenerative_cost_savings_pct",
            Self::PracticePaybackMonths => "practice_payback_months",
            Self::GovernanceDecisionLatencyDays => "governance_decision_latency_days",
            Self::CapitalLeverageRatio => "capital_leverage_ratio",
            Self::ObjectiveCompletionPct => "objective_completion_pct",
            Self::NeedsResolutionRate => "needs_resolution_rate",
            Self::GrantFundingRate => "grant_funding_rate",
            Self::NetworkSpeciesDiversity => "network_species_diversity",
            Self::EmergencyResponseTimeDays => "emergency_response_time_days",
            Self::DemandCoveragePct => "demand_coverage_pct",
            Self::MarketPenetrationPct => "market_penetration_pct",
            Self::DemandSupplyGapTonnes => "demand_supply_gap_tonnes",
            Self::BuyerRetentionRate => "buyer_retention_rate",
            Self::LocalLanguageReportingCoverage => "local_language_reporting_coverage",
            Self::TrainingAccessHours => "training_access_hours",
            Self::CulturalCapitalActivityCount => "cultural_capital_activity_count",
            Self::AntiCapturePolicyCount => "anti_capture_policy_count",
            Self::FederationProtocolCount => "federation_protocol_count",
            Self::MutualAidSupportCount => "mutual_aid_support_count",
            Self::RedistributionMechanismCount => "redistribution_mechanism_count",
            Self::ParticipatorySignalExperimentCount => "participatory_signal_experiment_count",
            Self::CommonsRedistributionPct => "commons_redistribution_pct",
            Self::OperatorOrCommunityAllocationPct => "operator_or_community_allocation_pct",
            Self::OperatorTimeReclaimedHours => "operator_time_reclaimed_hours",
            Self::FieldReportingBurdenReductionPct => "field_reporting_burden_reduction_pct",
            Self::AlignedCapitalSharePct => "aligned_capital_share_pct",
            Self::ExtractiveCapitalRiskCount => "extractive_capital_risk_count",
            Self::GovernanceRepresentationCoveragePct => "governance_representation_coverage_pct",
            Self::LandStewardshipCommitmentCount => "land_stewardship_commitment_count",
            Self::EbfAirQualityScore => "ebf_air_quality_score",
            Self::EbfWaterManagementScore => "ebf_water_management_score",
            Self::EbfSoilHealthScore => "ebf_soil_health_score",
            Self::EbfBiodiversityScore => "ebf_biodiversity_score",
            Self::EbfCarbonSequestrationScore => "ebf_carbon_sequestration_score",
            Self::EbfEquityCommunityScore => "ebf_equity_community_score",
            Self::EbfImplementationQualityScore => "ebf_implementation_quality_score",
            Self::EbfOverallScore => "ebf_overall_score",
            Self::BenefitDistributionTransparency => "benefit_distribution_transparency",
            Self::CommunityTrustSignal => "community_trust_signal",
            Self::OperatorCapabilityScore => "operator_capability_score",
            Self::WorkerSafetySignal => "worker_safety_signal",
            Self::ScalingReadinessScore => "scaling_readiness_score",
            Self::CapitalProviderUtilityScore => "capital_provider_utility_score",
            Self::GnhAlignmentScore => "gnh_alignment_score",
            Self::CulturalPreservationActivityCount => "cultural_preservation_activity_count",
            Self::LocalLanguageAccessCoveragePct => "local_language_access_coverage_pct",
            Self::RenewableEnergySharePct => "renewable_energy_share_pct",
            Self::VulnerableGroupAccessCoveragePct => "vulnerable_group_access_coverage_pct",
            Self::FoundationalWellbeingScore => "foundational_wellbeing_score",
            Self::PeaceAndSafetySignal => "peace_and_safety_signal",
            Self::TreeSurvivalRatePct => "tree_survival_rate_pct",
            Self::CommunityGovernanceParticipationPct => "community_governance_participation_pct",
            Self::AdaptiveStewardshipActionCompletionPct => {
                "adaptive_stewardship_action_completion_pct"
            }
            Self::ReplicationReadinessScore => "replication_readiness_score",
            Self::HectaresRestored => "hectares_restored",
            Self::EcologicalInteractionCount => "ecological_interaction_count",
            Self::TrophicBalanceIndex => "trophic_balance_index",
            Self::EnergyFlowEfficiencyPct => "energy_flow_efficiency_pct",
            Self::PopulationStabilityIndex => "population_stability_index",
            Self::PestOutbreakProbability => "pest_outbreak_probability",
            Self::BiocontrolEffectivenessPct => "biocontrol_effectiveness_pct",
            Self::LaborEfficiencyKgPerHour => "labor_efficiency_kg_per_hour",
            Self::ResourceIntensityIndex => "resource_intensity_index",
            Self::YieldDeltaKg => "yield_delta_kg",
            Self::SpeciesRichnessPerHectare => "species_richness_per_ha",
            Self::RainfallIrrigationDeltaMm => "rainfall_irrigation_delta_mm",
            Self::LeafLitterRateKgPerDay => "leaf_litter_rate_kg_per_day",
            Self::FeedConversionRatio => "feed_conversion_ratio",
            Self::DecompositionRatePctPerDay => "decomposition_rate_pct_per_day",
            Self::PredationRatePerDay => "predation_rate_per_day",
            Self::TokenRewardsPerEpoch => "token_rewards_per_epoch",
            Self::RewardCalibrationScore => "reward_calibration_score",
            Self::OrganicInputCompliancePct => "organic_input_compliance_pct",
            Self::TreeDensityPerHectare => "tree_density_per_ha",
            Self::DiscountRatePct => "discount_rate_pct",
            Self::WaterUseEfficiencyKgM3 => "water_use_efficiency_kg_m3",
            Self::EnergyUseEfficiencyKgKwh => "energy_use_efficiency_kg_kwh",
            Self::FertilizerUseEfficiencyKgKg => "fertilizer_use_efficiency_kg_kg",
            Self::PesticideIntensityKgHa => "pesticide_intensity_kg_ha",
            Self::NutrientUseEfficiencyPct => "nutrient_use_efficiency_pct",
            Self::BiologicalControlPct => "biological_control_pct",
            Self::ChemicalUseReductionPct => "chemical_use_reduction_pct",
            Self::BuyerPipelineValue => "buyer_pipeline_value",
            Self::DemandSeasonalityIndex => "demand_seasonality_index",
            Self::BuyerDiversificationScore => "buyer_diversification_score",
            Self::AllocatedSharedCost => "allocated_shared_cost",
            Self::BaselineAssetValue => "baseline_asset_value",
            Self::BaselineCashFlow => "baseline_cash_flow",
            Self::BaselineCost => "baseline_cost",
            Self::BaselineRevenue => "baseline_revenue",
            Self::CropNoi => "crop_noi",
            Self::CropRevenue => "crop_revenue",
            Self::DirectCropCost => "direct_crop_cost",
            Self::NetCropRevenue => "net_crop_revenue",
            Self::ValueFlowed => "value_flowed",
            Self::DigitalLegoUsage => "digital_lego_usage",
            Self::BiodiversityDelta => "biodiversity_delta",
            Self::AttestationCoverage => "attestation_coverage",
            Self::OperatingMarginPct => "operating_margin_pct",
            Self::NpvUsd => "npv_usd",
            Self::IrrPct => "irr_pct",
            Self::ModifiedIrrPct => "modified_irr_pct",
            Self::SoilCarbonDeltaTHa => "soil_carbon_delta_t_ha",
            Self::SpeciesDiversityDelta => "species_diversity_delta",
            Self::LandProductivityUsdHa => "land_productivity_usd_ha",
            Self::IpmComplianceScore => "ipm_compliance_score",
            Self::CommunityVetoEnabled => "community_veto_enabled",
            Self::PseudonymousParticipationEnabled => "pseudonymous_participation_enabled",
            Self::LandlordDependencyRiskLevel => "landlord_dependency_risk_level",
            Self::FossilEnergyDisplacementEstimate => "fossil_energy_displacement_estimate",
            Self::OrganicReadinessScore => "organic_readiness_score",
            Self::WalletRetention => "wallet_retention",
        }
    }
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FormulaVersion {
    pub metric_key: String,
    pub version: u32,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MetricDefinition {
    pub metric_key: String,
    pub version: u32,
    pub formula: FormulaId,
    pub display_name: String,
    pub unit: MetricUnit,
    pub scale: u8,
    pub active: bool,
}

impl MetricDefinition {
    pub fn formula_version(&self) -> FormulaVersion {
        FormulaVersion {
            metric_key: self.metric_key.clone(),
            version: self.version,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FormulaSpec {
    pub metric_key: &'static str,
    pub version: u32,
    pub formula: FormulaId,
    pub display_name: &'static str,
    pub unit: MetricUnit,
    pub scale: u8,
    pub active: bool,
}

impl FormulaSpec {
    pub fn definition(&self) -> MetricDefinition {
        MetricDefinition {
            metric_key: self.metric_key.to_owned(),
            version: self.version,
            formula: self.formula,
            display_name: self.display_name.to_owned(),
            unit: self.unit,
            scale: self.scale,
            active: self.active,
        }
    }
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SourceRecordRef {
    pub kind: String,
    pub id: String,
}

impl SourceRecordRef {
    fn validate(&self) -> Result<(), MetricError> {
        if self.kind.is_empty()
            || self.kind.len() > MAX_SOURCE_KIND_BYTES
            || self.kind.trim() != self.kind
        {
            return Err(MetricError::InvalidInput(
                "source record kind must be non-empty, trimmed and bounded".to_owned(),
            ));
        }
        if self.id.is_empty() || self.id.len() > MAX_SOURCE_ID_BYTES || self.id.trim() != self.id {
            return Err(MetricError::InvalidInput(
                "source record id must be non-empty, trimmed and bounded".to_owned(),
            ));
        }
        Ok(())
    }
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LossRateInput {
    pub gross_harvest: u64,
    pub net_harvest: u64,
}

/// Inputs are integer `i64` in `10^scale` minor units (scale=4 for
/// `soil_carbon_delta` in legacy `carbon_tonnes_per_ha NUMERIC(10,4)`).
/// `after_scaled - baseline_scaled`, checked; no floating point; no implicit
/// conversion; no invented numeric policy.
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SoilCarbonDeltaInput {
    pub baseline_scaled: i64,
    pub after_scaled: i64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FirstTimeThroughYieldInput {
    pub published: u64,
    pub published_without_rejection: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GovernedLeadTimeInput {
    /// Number of eligible lifecycle entities reaching `published` in period.
    pub published_count: u64,
    /// Sum of elapsed whole seconds from each entity's first draft entry to
    /// its published transition.
    pub total_elapsed_seconds: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReworkRateInput {
    pub published: u64,
    pub published_with_rejection: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioBatchYieldInput {
    /// Input and output weights in exact hundredths of kg (legacy NUMERIC(12,2)).
    pub input_kg_hundredths: u64,
    pub output_kg_hundredths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioInputProvenanceRateInput {
    pub verified_count: u64,
    pub total_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioLacInputShareInput {
    pub lac_count: u64,
    pub total_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioQualityTestPassRateInput {
    pub pass_count: u64,
    pub total_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioRecipeReuseCountInput {
    pub recipe_batch_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioDistributionRecipientCountInput {
    pub distinct_recipient_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GrantDependencyPctInput {
    pub grants_received: u64,
    pub total_inflows: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReinvestmentRatePctInput {
    pub reinvestment_value: u64,
    pub eligible_value_flowed: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PublicGoodsAllocationPctInput {
    pub public_goods_allocation: u64,
    pub eligible_revenue: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SustainabilityRunwayMonthsInput {
    /// Running balance and monthly net burn in exact USD cents.
    pub running_balance_cents: u64,
    pub monthly_net_burn_cents: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RiskMitigationCoveragePctInput {
    pub mitigated_material_risks: u64,
    pub material_risks: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ForecastMaeInput {
    /// Sum of stored absolute errors in exact 10^-4 metric units.
    pub absolute_error_total_scaled: u64,
    pub sample_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ForecastAccuracyPctInput {
    /// Sum of stored percentage errors in exact 10^-4 percent units.
    pub percentage_error_total_scaled: u64,
    pub sample_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FarmLaunchCostUsdInput {
    /// Total launch cost in exact USD cents.
    pub total_launch_cost_cents: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CostPerPlannedFarmUsdInput {
    /// Total launch cost in exact USD cents.
    pub total_launch_cost_cents: u64,
    pub planned_farm_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProjectedRoiPctInput {
    /// Projected annual net operating income in exact USD cents.
    pub projected_annual_noi_cents: i64,
    /// Total launch cost in exact USD cents.
    pub total_launch_cost_cents: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CostPerBeneficiaryUsdInput {
    /// Total launch cost in exact USD cents.
    pub total_launch_cost_cents: u64,
    pub expected_beneficiary_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CostPerHectareRestoredUsdInput {
    /// Total launch cost in exact USD cents.
    pub total_launch_cost_cents: u64,
    /// Planned hectares in exact 10^-4 hectare units.
    pub planned_hectares_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DownsideRunwayMonthsInput {
    /// Downside runway in exact 10^-4 months.
    pub downside_runway_months_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AdoptionBarrierResolutionPctInput {
    pub resolved_barrier_count: u64,
    pub mitigating_barrier_count: u64,
    pub total_barrier_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OpenSourceArtifactReuseCountInput {
    pub reuse_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TrainingImprovementPctInput {
    /// Sum of pre-training scores in exact hundredths.
    pub pre_score_total_hundredths: u64,
    /// Sum of post-training scores in exact hundredths.
    pub post_score_total_hundredths: i64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RevenuePerAcreUsdInput {
    /// Gross revenue in exact USD cents.
    pub total_revenue_cents: u64,
    /// Cultivated area in exact 10^-4 hectares.
    pub total_area_hectares_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapitalEfficiencyUsdPerOutputInput {
    pub gross_output_value_cents: u64,
    pub capital_deployed_cents: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RegenerativeCostSavingsPctInput {
    pub baseline_cost_cents: u64,
    pub observed_cost_cents: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PracticePaybackMonthsInput {
    pub implementation_cost_cents: u64,
    pub monthly_savings_or_incremental_value_cents: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GovernanceDecisionLatencyDaysInput {
    pub decision_count: u64,
    pub total_elapsed_seconds: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapitalLeverageRatioInput {
    pub gross_output_value_cents: u64,
    pub public_goods_value_cents: u64,
    pub capital_deployed_cents: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ObjectiveCompletionPctInput {
    pub progress_pct_total_hundredths: u64,
    pub objective_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NeedsResolutionRateInput {
    pub resolved_need_count: u64,
    pub total_need_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GrantFundingRateInput {
    pub funded_application_count: u64,
    pub total_application_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NetworkSpeciesDiversityInput {
    pub distinct_species_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EmergencyResponseTimeDaysInput {
    pub total_response_days: u64,
    pub resolved_incident_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DemandCoveragePctInput {
    /// Confirmed demand in exact 10^-4 tonnes.
    pub confirmed_demand_tonnes_scaled: u64,
    /// Projected production in exact 10^-4 tonnes.
    pub projected_production_tonnes_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MarketPenetrationPctInput {
    pub achieved_revenue_cents: u64,
    pub som_value_cents: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DemandSupplyGapTonnesInput {
    pub total_demand_tonnes_scaled: u64,
    pub projected_production_tonnes_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BuyerRetentionRateInput {
    pub buyers_active_both_periods: u64,
    pub buyers_active_prior_period: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LocalLanguageReportingCoverageInput {
    pub local_language_summaries_delivered: u64,
    pub expected_operator_summaries: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TrainingAccessHoursInput {
    /// Summed training hours in exact 10^-2 hours.
    pub total_training_hours_hundredths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CulturalCapitalActivityCountInput {
    pub published_cultural_context_record_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AntiCapturePolicyCountInput {
    pub published_anti_capture_policy_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FederationProtocolCountInput {
    pub published_federation_protocol_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MutualAidSupportCountInput {
    pub public_mutual_aid_commitment_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RedistributionMechanismCountInput {
    pub published_redistribution_mechanism_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ParticipatorySignalExperimentCountInput {
    pub published_participatory_signal_experiment_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CommonsRedistributionPctInput {
    /// Commons allocation percentage in exact 10^-2 percent.
    pub commons_allocation_pct_hundredths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OperatorOrCommunityAllocationPctInput {
    /// Operator allocation percentage in exact 10^-2 percent.
    pub operator_allocation_pct_hundredths: u64,
    /// Local cooperative allocation percentage in exact 10^-2 percent.
    pub local_cooperative_allocation_pct_hundredths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OperatorTimeReclaimedHoursInput {
    /// Baseline hours in exact 10^-4 hours.
    pub baseline_hours_scaled: u64,
    /// Observed hours in exact 10^-4 hours.
    pub observed_hours_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FieldReportingBurdenReductionPctInput {
    /// Baseline hours in exact 10^-4 hours.
    pub baseline_hours_scaled: u64,
    /// Observed hours in exact 10^-4 hours.
    pub observed_hours_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AlignedCapitalSharePctInput {
    pub aligned_or_conditional_assessment_count: u64,
    pub total_assessment_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ExtractiveCapitalRiskCountInput {
    pub published_extractive_capital_risk_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GovernanceRepresentationCoveragePctInput {
    pub represented_group_count: u64,
    pub target_group_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LandStewardshipCommitmentCountInput {
    pub published_land_stewardship_commitment_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EbfAirQualityScoreInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EbfWaterManagementScoreInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EbfSoilHealthScoreInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EbfBiodiversityScoreInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EbfCarbonSequestrationScoreInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EbfEquityCommunityScoreInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EbfImplementationQualityScoreInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EbfOverallScoreInput {
    pub overall_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BenefitDistributionTransparencyInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CommunityTrustSignalInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OperatorCapabilityScoreInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WorkerSafetySignalInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ScalingReadinessScoreInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapitalProviderUtilityScoreInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GnhAlignmentScoreInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CulturalPreservationActivityCountInput {
    pub published_cultural_preservation_plan_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LocalLanguageAccessCoveragePctInput {
    pub local_language_accessible_workflows: u64,
    pub target_workflows: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RenewableEnergySharePctInput {
    pub renewable_kwh: u64,
    pub total_energy_kwh: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct VulnerableGroupAccessCoveragePctInput {
    pub addressed_access_barriers: u64,
    pub identified_access_barriers: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FoundationalWellbeingScoreInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PeaceAndSafetySignalInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TreeSurvivalRatePctInput {
    pub trees_surviving_count: u64,
    pub trees_planted_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CommunityGovernanceParticipationPctInput {
    pub represented_groups: u64,
    pub target_groups: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveStewardshipActionCompletionPctInput {
    pub completed_corrective_actions: u64,
    pub corrective_actions: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReplicationReadinessScoreInput {
    pub normalized_score_tenths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct HectaresRestoredInput {
    pub hectares_restored_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EcologicalInteractionCountInput {
    pub published_ecological_interaction_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TrophicBalanceIndexInput {
    pub mutualism_count: u64,
    pub competition_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EnergyFlowEfficiencyPctInput {
    pub total_conversion_efficiency_pct_hundredths: u64,
    pub measurement_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PopulationStabilityIndexInput {
    pub population_stddev_scaled: u64,
    pub population_mean_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PestOutbreakProbabilityInput {
    pub total_outbreak_probability_pct_hundredths: u64,
    pub observation_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BiocontrolEffectivenessPctInput {
    pub total_pest_reduction_pct_hundredths: u64,
    pub release_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LaborEfficiencyKgPerHourInput {
    pub total_harvest_kg_hundredths: u64,
    pub total_labor_hours_hundredths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ResourceIntensityIndexInput {
    pub total_energy_kwh_scaled: u64,
    pub total_water_liters_scaled: u64,
    pub total_harvest_kg_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct YieldDeltaKgInput {
    pub actual_yield_kg_scaled: u64,
    pub expected_yield_kg_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SpeciesRichnessPerHectareInput {
    pub distinct_species_count: u64,
    pub total_plot_area_hectares_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RainfallIrrigationDeltaMmInput {
    pub rainfall_mm_hundredths: u64,
    pub irrigation_mm_hundredths: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LeafLitterRateKgPerDayInput {
    pub total_litter_rate_kg_per_day_scaled: u64,
    pub measurement_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FeedConversionRatioInput {
    pub total_feed_kg_scaled: u64,
    pub total_weight_gain_kg_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DecompositionRatePctPerDayInput {
    pub total_daily_rate_pct_hundredths: u64,
    pub measurement_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PredationRatePerDayInput {
    pub total_predation_count: u64,
    pub distinct_observation_date_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TokenRewardsPerEpochInput {
    pub total_token_amount_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RewardCalibrationScoreInput {
    pub published_calibration_score_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicInputCompliancePctInput {
    pub organic_certified_input_count: u64,
    pub total_input_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TreeDensityPerHectareInput {
    pub alive_tree_count: u64,
    pub total_plot_area_hectares_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DiscountRatePctInput {
    pub configured_discount_rate_pct_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WaterUseEfficiencyKgM3Input {
    pub total_harvest_kg_scaled: u64,
    pub total_water_m3_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EnergyUseEfficiencyKgKwhInput {
    pub total_harvest_kg_scaled: u64,
    pub total_energy_kwh_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FertilizerUseEfficiencyKgKgInput {
    pub total_harvest_kg_scaled: u64,
    pub total_fertilizer_kg_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PesticideIntensityKgHaInput {
    pub total_pesticide_kg_scaled: u64,
    pub total_area_hectares_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NutrientUseEfficiencyPctInput {
    pub nutrient_removal_kg_scaled: u64,
    pub nutrient_input_kg_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BiologicalControlPctInput {
    pub biological_intervention_count: u64,
    pub total_intervention_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ChemicalUseReductionPctInput {
    pub previous_period_pesticide_kg_scaled: u64,
    pub current_period_pesticide_kg_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BuyerPipelineValueInput {
    pub total_pipeline_value_cents: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DemandSeasonalityIndexInput {
    pub max_monthly_average_scaled: u64,
    pub min_monthly_average_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BuyerDiversificationScoreInput {
    pub sum_squared_revenue_shares_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AllocatedSharedCostInput {
    pub total_allocated_shared_cost_cents: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BaselineAssetValueInput {
    pub baseline_asset_value_cents: i64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BaselineCashFlowInput {
    pub baseline_cash_flow_cents: i64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BaselineCostInput {
    pub baseline_cost_cents: i64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BaselineRevenueInput {
    pub baseline_revenue_cents: i64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CropNoiInput {
    pub net_crop_revenue_cents: i64,
    pub direct_crop_cost_cents: u64,
    pub allocated_shared_cost_cents: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CropRevenueInput {
    pub total_crop_revenue_cents: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DirectCropCostInput {
    pub total_direct_crop_cost_cents: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NetCropRevenueInput {
    pub gross_revenue_cents: u64,
    pub returns_discount_cents: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ValueFlowedInput {
    pub total_value_flowed_cents: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DigitalLegoUsageInput {
    pub distinct_verified_protocol_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BiodiversityDeltaInput {
    pub after_species_count: u64,
    pub baseline_species_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AttestationCoverageInput {
    pub published_claim_count: u64,
    pub eligible_claim_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OperatingMarginPctInput {
    pub crop_noi_cents: i64,
    pub net_crop_revenue_cents: i64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NpvUsdInput {
    pub cash_flow_series_cents: Vec<i64>,
    pub discount_rate_pct_scaled: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct IrrPctInput {
    pub cash_flow_series_cents: Vec<i64>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ModifiedIrrPctInput {
    pub cash_flow_series_cents: Vec<i64>,
    pub finance_rate_pct_scaled: u64,
    pub reinvestment_rate_pct_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SoilCarbonDeltaTHaInput {
    pub latest_soil_carbon_t_ha_scaled: i64,
    pub baseline_soil_carbon_t_ha_scaled: i64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SpeciesDiversityDeltaInput {
    pub latest_species_count: u64,
    pub baseline_species_count: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LandProductivityUsdHaInput {
    pub total_revenue_cents: u64,
    pub total_area_hectares_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct IpmComplianceScoreInput {
    pub scouting_frequency_score_scaled: u64,
    pub threshold_adherence_score_scaled: u64,
    pub intervention_ladder_score_scaled: u64,
    pub record_keeping_score_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CommunityVetoEnabledInput {
    pub community_veto_enabled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PseudonymousParticipationEnabledInput {
    pub pseudonymous_participation_enabled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LandlordDependencyRiskLevelInput {
    pub risk_level_code: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FossilEnergyDisplacementEstimateInput {
    pub renewable_kwh_scaled: u64,
    pub fossil_emission_factor_kg_per_kwh_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicReadinessScoreInput {
    pub overall_score_scaled: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WalletRetentionInput {
    pub retained_wallets: u64,
    pub prior_wallets: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MetricInputPayload {
    LossRate(LossRateInput),
    FirstTimeThroughYield(FirstTimeThroughYieldInput),
    SoilCarbonDelta(SoilCarbonDeltaInput),
    GovernedLeadTime(GovernedLeadTimeInput),
    ReworkRate(ReworkRateInput),
    BioBatchYield(BioBatchYieldInput),
    BioInputProvenanceRate(BioInputProvenanceRateInput),
    BioLacInputShare(BioLacInputShareInput),
    BioQualityTestPassRate(BioQualityTestPassRateInput),
    BioRecipeReuseCount(BioRecipeReuseCountInput),
    BioDistributionRecipientCount(BioDistributionRecipientCountInput),
    GrantDependency(GrantDependencyPctInput),
    ReinvestmentRate(ReinvestmentRatePctInput),
    PublicGoodsAllocation(PublicGoodsAllocationPctInput),
    SustainabilityRunway(SustainabilityRunwayMonthsInput),
    RiskMitigationCoverage(RiskMitigationCoveragePctInput),
    ForecastMae(ForecastMaeInput),
    ForecastAccuracy(ForecastAccuracyPctInput),
    FarmLaunchCost(FarmLaunchCostUsdInput),
    CostPerPlannedFarm(CostPerPlannedFarmUsdInput),
    ProjectedRoi(ProjectedRoiPctInput),
    CostPerBeneficiary(CostPerBeneficiaryUsdInput),
    CostPerHectareRestored(CostPerHectareRestoredUsdInput),
    DownsideRunway(DownsideRunwayMonthsInput),
    AdoptionBarrierResolution(AdoptionBarrierResolutionPctInput),
    OpenSourceArtifactReuse(OpenSourceArtifactReuseCountInput),
    TrainingImprovement(TrainingImprovementPctInput),
    RevenuePerAcre(RevenuePerAcreUsdInput),
    CapitalEfficiency(CapitalEfficiencyUsdPerOutputInput),
    RegenerativeCostSavings(RegenerativeCostSavingsPctInput),
    PracticePayback(PracticePaybackMonthsInput),
    GovernanceDecisionLatency(GovernanceDecisionLatencyDaysInput),
    CapitalLeverage(CapitalLeverageRatioInput),
    ObjectiveCompletion(ObjectiveCompletionPctInput),
    NeedsResolution(NeedsResolutionRateInput),
    GrantFunding(GrantFundingRateInput),
    NetworkSpeciesDiversity(NetworkSpeciesDiversityInput),
    EmergencyResponseTime(EmergencyResponseTimeDaysInput),
    DemandCoverage(DemandCoveragePctInput),
    MarketPenetration(MarketPenetrationPctInput),
    DemandSupplyGap(DemandSupplyGapTonnesInput),
    BuyerRetention(BuyerRetentionRateInput),
    LocalLanguageReporting(LocalLanguageReportingCoverageInput),
    TrainingAccessHours(TrainingAccessHoursInput),
    CulturalCapitalActivity(CulturalCapitalActivityCountInput),
    AntiCapturePolicyCount(AntiCapturePolicyCountInput),
    FederationProtocolCount(FederationProtocolCountInput),
    MutualAidSupportCount(MutualAidSupportCountInput),
    RedistributionMechanismCount(RedistributionMechanismCountInput),
    ParticipatorySignalExperimentCount(ParticipatorySignalExperimentCountInput),
    CommonsRedistribution(CommonsRedistributionPctInput),
    OperatorOrCommunityAllocation(OperatorOrCommunityAllocationPctInput),
    OperatorTimeReclaimed(OperatorTimeReclaimedHoursInput),
    FieldReportingBurdenReduction(FieldReportingBurdenReductionPctInput),
    AlignedCapitalShare(AlignedCapitalSharePctInput),
    ExtractiveCapitalRiskCount(ExtractiveCapitalRiskCountInput),
    GovernanceRepresentationCoverage(GovernanceRepresentationCoveragePctInput),
    LandStewardshipCommitmentCount(LandStewardshipCommitmentCountInput),
    EbfAirQuality(EbfAirQualityScoreInput),
    EbfWaterManagement(EbfWaterManagementScoreInput),
    EbfSoilHealth(EbfSoilHealthScoreInput),
    EbfBiodiversity(EbfBiodiversityScoreInput),
    EbfCarbonSequestration(EbfCarbonSequestrationScoreInput),
    EbfEquityCommunity(EbfEquityCommunityScoreInput),
    EbfImplementationQuality(EbfImplementationQualityScoreInput),
    EbfOverall(EbfOverallScoreInput),
    BenefitDistributionTransparency(BenefitDistributionTransparencyInput),
    CommunityTrustSignal(CommunityTrustSignalInput),
    OperatorCapabilityScore(OperatorCapabilityScoreInput),
    WorkerSafetySignal(WorkerSafetySignalInput),
    ScalingReadinessScore(ScalingReadinessScoreInput),
    CapitalProviderUtilityScore(CapitalProviderUtilityScoreInput),
    GnhAlignmentScore(GnhAlignmentScoreInput),
    CulturalPreservationActivityCount(CulturalPreservationActivityCountInput),
    LocalLanguageAccessCoverage(LocalLanguageAccessCoveragePctInput),
    RenewableEnergyShare(RenewableEnergySharePctInput),
    VulnerableGroupAccessCoverage(VulnerableGroupAccessCoveragePctInput),
    FoundationalWellbeingScore(FoundationalWellbeingScoreInput),
    PeaceAndSafetySignal(PeaceAndSafetySignalInput),
    TreeSurvivalRate(TreeSurvivalRatePctInput),
    CommunityGovernanceParticipation(CommunityGovernanceParticipationPctInput),
    AdaptiveStewardshipActionCompletion(AdaptiveStewardshipActionCompletionPctInput),
    ReplicationReadinessScore(ReplicationReadinessScoreInput),
    HectaresRestored(HectaresRestoredInput),
    EcologicalInteractionCount(EcologicalInteractionCountInput),
    TrophicBalance(TrophicBalanceIndexInput),
    EnergyFlowEfficiency(EnergyFlowEfficiencyPctInput),
    PopulationStability(PopulationStabilityIndexInput),
    PestOutbreakProbability(PestOutbreakProbabilityInput),
    BiocontrolEffectiveness(BiocontrolEffectivenessPctInput),
    LaborEfficiency(LaborEfficiencyKgPerHourInput),
    ResourceIntensity(ResourceIntensityIndexInput),
    YieldDelta(YieldDeltaKgInput),
    SpeciesRichness(SpeciesRichnessPerHectareInput),
    RainfallIrrigationDelta(RainfallIrrigationDeltaMmInput),
    LeafLitterRate(LeafLitterRateKgPerDayInput),
    FeedConversionRatio(FeedConversionRatioInput),
    DecompositionRate(DecompositionRatePctPerDayInput),
    PredationRate(PredationRatePerDayInput),
    TokenRewardsPerEpoch(TokenRewardsPerEpochInput),
    RewardCalibrationScore(RewardCalibrationScoreInput),
    OrganicInputCompliance(OrganicInputCompliancePctInput),
    TreeDensity(TreeDensityPerHectareInput),
    DiscountRate(DiscountRatePctInput),
    WaterUseEfficiency(WaterUseEfficiencyKgM3Input),
    EnergyUseEfficiency(EnergyUseEfficiencyKgKwhInput),
    FertilizerUseEfficiency(FertilizerUseEfficiencyKgKgInput),
    PesticideIntensity(PesticideIntensityKgHaInput),
    NutrientUseEfficiency(NutrientUseEfficiencyPctInput),
    BiologicalControl(BiologicalControlPctInput),
    ChemicalUseReduction(ChemicalUseReductionPctInput),
    BuyerPipeline(BuyerPipelineValueInput),
    DemandSeasonality(DemandSeasonalityIndexInput),
    BuyerDiversification(BuyerDiversificationScoreInput),
    AllocatedSharedCost(AllocatedSharedCostInput),
    BaselineAssetValue(BaselineAssetValueInput),
    BaselineCashFlow(BaselineCashFlowInput),
    BaselineCost(BaselineCostInput),
    BaselineRevenue(BaselineRevenueInput),
    CropNoi(CropNoiInput),
    CropRevenue(CropRevenueInput),
    DirectCropCost(DirectCropCostInput),
    NetCropRevenue(NetCropRevenueInput),
    ValueFlowed(ValueFlowedInput),
    DigitalLego(DigitalLegoUsageInput),
    BiodiversityDelta(BiodiversityDeltaInput),
    AttestationCoverage(AttestationCoverageInput),
    OperatingMargin(OperatingMarginPctInput),
    Npv(NpvUsdInput),
    Irr(IrrPctInput),
    ModifiedIrr(ModifiedIrrPctInput),
    SoilCarbonDeltaTHa(SoilCarbonDeltaTHaInput),
    SpeciesDiversityDelta(SpeciesDiversityDeltaInput),
    LandProductivity(LandProductivityUsdHaInput),
    IpmCompliance(IpmComplianceScoreInput),
    CommunityVeto(CommunityVetoEnabledInput),
    PseudonymousParticipation(PseudonymousParticipationEnabledInput),
    LandlordDependencyRisk(LandlordDependencyRiskLevelInput),
    FossilEnergyDisplacement(FossilEnergyDisplacementEstimateInput),
    OrganicReadiness(OrganicReadinessScoreInput),
    WalletRetention(WalletRetentionInput),
}

impl MetricInputPayload {
    pub fn formula_id(&self) -> FormulaId {
        match self {
            Self::LossRate(_) => FormulaId::LossRatePct,
            Self::FirstTimeThroughYield(_) => FormulaId::FirstTimeThroughYieldPct,
            Self::SoilCarbonDelta(_) => FormulaId::SoilCarbonDelta,
            Self::GovernedLeadTime(_) => FormulaId::GovernedLeadTimeDays,
            Self::ReworkRate(_) => FormulaId::ReworkRatePct,
            Self::BioBatchYield(_) => FormulaId::BioBatchYieldPct,
            Self::BioInputProvenanceRate(_) => FormulaId::BioInputProvenanceRatePct,
            Self::BioLacInputShare(_) => FormulaId::BioLacInputSharePct,
            Self::BioQualityTestPassRate(_) => FormulaId::BioQualityTestPassRatePct,
            Self::BioRecipeReuseCount(_) => FormulaId::BioRecipeReuseCount,
            Self::BioDistributionRecipientCount(_) => FormulaId::BioDistributionRecipientCount,
            Self::GrantDependency(_) => FormulaId::GrantDependencyPct,
            Self::ReinvestmentRate(_) => FormulaId::ReinvestmentRatePct,
            Self::PublicGoodsAllocation(_) => FormulaId::PublicGoodsAllocationPct,
            Self::SustainabilityRunway(_) => FormulaId::SustainabilityRunwayMonths,
            Self::RiskMitigationCoverage(_) => FormulaId::RiskMitigationCoveragePct,
            Self::ForecastMae(_) => FormulaId::ForecastMae,
            Self::ForecastAccuracy(_) => FormulaId::ForecastAccuracyPct,
            Self::FarmLaunchCost(_) => FormulaId::FarmLaunchCostUsd,
            Self::CostPerPlannedFarm(_) => FormulaId::CostPerPlannedFarmUsd,
            Self::ProjectedRoi(_) => FormulaId::ProjectedRoiPct,
            Self::CostPerBeneficiary(_) => FormulaId::CostPerBeneficiaryUsd,
            Self::CostPerHectareRestored(_) => FormulaId::CostPerHectareRestoredUsd,
            Self::DownsideRunway(_) => FormulaId::DownsideRunwayMonths,
            Self::AdoptionBarrierResolution(_) => FormulaId::AdoptionBarrierResolutionPct,
            Self::OpenSourceArtifactReuse(_) => FormulaId::OpenSourceArtifactReuseCount,
            Self::TrainingImprovement(_) => FormulaId::TrainingImprovementPct,
            Self::RevenuePerAcre(_) => FormulaId::RevenuePerAcreUsd,
            Self::CapitalEfficiency(_) => FormulaId::CapitalEfficiencyUsdPerOutput,
            Self::RegenerativeCostSavings(_) => FormulaId::RegenerativeCostSavingsPct,
            Self::PracticePayback(_) => FormulaId::PracticePaybackMonths,
            Self::GovernanceDecisionLatency(_) => FormulaId::GovernanceDecisionLatencyDays,
            Self::CapitalLeverage(_) => FormulaId::CapitalLeverageRatio,
            Self::ObjectiveCompletion(_) => FormulaId::ObjectiveCompletionPct,
            Self::NeedsResolution(_) => FormulaId::NeedsResolutionRate,
            Self::GrantFunding(_) => FormulaId::GrantFundingRate,
            Self::NetworkSpeciesDiversity(_) => FormulaId::NetworkSpeciesDiversity,
            Self::EmergencyResponseTime(_) => FormulaId::EmergencyResponseTimeDays,
            Self::DemandCoverage(_) => FormulaId::DemandCoveragePct,
            Self::MarketPenetration(_) => FormulaId::MarketPenetrationPct,
            Self::DemandSupplyGap(_) => FormulaId::DemandSupplyGapTonnes,
            Self::BuyerRetention(_) => FormulaId::BuyerRetentionRate,
            Self::LocalLanguageReporting(_) => FormulaId::LocalLanguageReportingCoverage,
            Self::TrainingAccessHours(_) => FormulaId::TrainingAccessHours,
            Self::CulturalCapitalActivity(_) => FormulaId::CulturalCapitalActivityCount,
            Self::AntiCapturePolicyCount(_) => FormulaId::AntiCapturePolicyCount,
            Self::FederationProtocolCount(_) => FormulaId::FederationProtocolCount,
            Self::MutualAidSupportCount(_) => FormulaId::MutualAidSupportCount,
            Self::RedistributionMechanismCount(_) => FormulaId::RedistributionMechanismCount,
            Self::ParticipatorySignalExperimentCount(_) => {
                FormulaId::ParticipatorySignalExperimentCount
            }
            Self::CommonsRedistribution(_) => FormulaId::CommonsRedistributionPct,
            Self::OperatorOrCommunityAllocation(_) => FormulaId::OperatorOrCommunityAllocationPct,
            Self::OperatorTimeReclaimed(_) => FormulaId::OperatorTimeReclaimedHours,
            Self::FieldReportingBurdenReduction(_) => FormulaId::FieldReportingBurdenReductionPct,
            Self::AlignedCapitalShare(_) => FormulaId::AlignedCapitalSharePct,
            Self::ExtractiveCapitalRiskCount(_) => FormulaId::ExtractiveCapitalRiskCount,
            Self::GovernanceRepresentationCoverage(_) => {
                FormulaId::GovernanceRepresentationCoveragePct
            }
            Self::LandStewardshipCommitmentCount(_) => FormulaId::LandStewardshipCommitmentCount,
            Self::EbfAirQuality(_) => FormulaId::EbfAirQualityScore,
            Self::EbfWaterManagement(_) => FormulaId::EbfWaterManagementScore,
            Self::EbfSoilHealth(_) => FormulaId::EbfSoilHealthScore,
            Self::EbfBiodiversity(_) => FormulaId::EbfBiodiversityScore,
            Self::EbfCarbonSequestration(_) => FormulaId::EbfCarbonSequestrationScore,
            Self::EbfEquityCommunity(_) => FormulaId::EbfEquityCommunityScore,
            Self::EbfImplementationQuality(_) => FormulaId::EbfImplementationQualityScore,
            Self::EbfOverall(_) => FormulaId::EbfOverallScore,
            Self::BenefitDistributionTransparency(_) => FormulaId::BenefitDistributionTransparency,
            Self::CommunityTrustSignal(_) => FormulaId::CommunityTrustSignal,
            Self::OperatorCapabilityScore(_) => FormulaId::OperatorCapabilityScore,
            Self::WorkerSafetySignal(_) => FormulaId::WorkerSafetySignal,
            Self::ScalingReadinessScore(_) => FormulaId::ScalingReadinessScore,
            Self::CapitalProviderUtilityScore(_) => FormulaId::CapitalProviderUtilityScore,
            Self::GnhAlignmentScore(_) => FormulaId::GnhAlignmentScore,
            Self::CulturalPreservationActivityCount(_) => {
                FormulaId::CulturalPreservationActivityCount
            }
            Self::LocalLanguageAccessCoverage(_) => FormulaId::LocalLanguageAccessCoveragePct,
            Self::RenewableEnergyShare(_) => FormulaId::RenewableEnergySharePct,
            Self::VulnerableGroupAccessCoverage(_) => FormulaId::VulnerableGroupAccessCoveragePct,
            Self::FoundationalWellbeingScore(_) => FormulaId::FoundationalWellbeingScore,
            Self::PeaceAndSafetySignal(_) => FormulaId::PeaceAndSafetySignal,
            Self::TreeSurvivalRate(_) => FormulaId::TreeSurvivalRatePct,
            Self::CommunityGovernanceParticipation(_) => {
                FormulaId::CommunityGovernanceParticipationPct
            }
            Self::AdaptiveStewardshipActionCompletion(_) => {
                FormulaId::AdaptiveStewardshipActionCompletionPct
            }
            Self::ReplicationReadinessScore(_) => FormulaId::ReplicationReadinessScore,
            Self::HectaresRestored(_) => FormulaId::HectaresRestored,
            Self::EcologicalInteractionCount(_) => FormulaId::EcologicalInteractionCount,
            Self::TrophicBalance(_) => FormulaId::TrophicBalanceIndex,
            Self::EnergyFlowEfficiency(_) => FormulaId::EnergyFlowEfficiencyPct,
            Self::PopulationStability(_) => FormulaId::PopulationStabilityIndex,
            Self::PestOutbreakProbability(_) => FormulaId::PestOutbreakProbability,
            Self::BiocontrolEffectiveness(_) => FormulaId::BiocontrolEffectivenessPct,
            Self::LaborEfficiency(_) => FormulaId::LaborEfficiencyKgPerHour,
            Self::ResourceIntensity(_) => FormulaId::ResourceIntensityIndex,
            Self::YieldDelta(_) => FormulaId::YieldDeltaKg,
            Self::SpeciesRichness(_) => FormulaId::SpeciesRichnessPerHectare,
            Self::RainfallIrrigationDelta(_) => FormulaId::RainfallIrrigationDeltaMm,
            Self::LeafLitterRate(_) => FormulaId::LeafLitterRateKgPerDay,
            Self::FeedConversionRatio(_) => FormulaId::FeedConversionRatio,
            Self::DecompositionRate(_) => FormulaId::DecompositionRatePctPerDay,
            Self::PredationRate(_) => FormulaId::PredationRatePerDay,
            Self::TokenRewardsPerEpoch(_) => FormulaId::TokenRewardsPerEpoch,
            Self::RewardCalibrationScore(_) => FormulaId::RewardCalibrationScore,
            Self::OrganicInputCompliance(_) => FormulaId::OrganicInputCompliancePct,
            Self::TreeDensity(_) => FormulaId::TreeDensityPerHectare,
            Self::DiscountRate(_) => FormulaId::DiscountRatePct,
            Self::WaterUseEfficiency(_) => FormulaId::WaterUseEfficiencyKgM3,
            Self::EnergyUseEfficiency(_) => FormulaId::EnergyUseEfficiencyKgKwh,
            Self::FertilizerUseEfficiency(_) => FormulaId::FertilizerUseEfficiencyKgKg,
            Self::PesticideIntensity(_) => FormulaId::PesticideIntensityKgHa,
            Self::NutrientUseEfficiency(_) => FormulaId::NutrientUseEfficiencyPct,
            Self::BiologicalControl(_) => FormulaId::BiologicalControlPct,
            Self::ChemicalUseReduction(_) => FormulaId::ChemicalUseReductionPct,
            Self::BuyerPipeline(_) => FormulaId::BuyerPipelineValue,
            Self::DemandSeasonality(_) => FormulaId::DemandSeasonalityIndex,
            Self::BuyerDiversification(_) => FormulaId::BuyerDiversificationScore,
            Self::AllocatedSharedCost(_) => FormulaId::AllocatedSharedCost,
            Self::BaselineAssetValue(_) => FormulaId::BaselineAssetValue,
            Self::BaselineCashFlow(_) => FormulaId::BaselineCashFlow,
            Self::BaselineCost(_) => FormulaId::BaselineCost,
            Self::BaselineRevenue(_) => FormulaId::BaselineRevenue,
            Self::CropNoi(_) => FormulaId::CropNoi,
            Self::CropRevenue(_) => FormulaId::CropRevenue,
            Self::DirectCropCost(_) => FormulaId::DirectCropCost,
            Self::NetCropRevenue(_) => FormulaId::NetCropRevenue,
            Self::ValueFlowed(_) => FormulaId::ValueFlowed,
            Self::DigitalLego(_) => FormulaId::DigitalLegoUsage,
            Self::BiodiversityDelta(_) => FormulaId::BiodiversityDelta,
            Self::AttestationCoverage(_) => FormulaId::AttestationCoverage,
            Self::OperatingMargin(_) => FormulaId::OperatingMarginPct,
            Self::Npv(_) => FormulaId::NpvUsd,
            Self::Irr(_) => FormulaId::IrrPct,
            Self::ModifiedIrr(_) => FormulaId::ModifiedIrrPct,
            Self::SoilCarbonDeltaTHa(_) => FormulaId::SoilCarbonDeltaTHa,
            Self::SpeciesDiversityDelta(_) => FormulaId::SpeciesDiversityDelta,
            Self::LandProductivity(_) => FormulaId::LandProductivityUsdHa,
            Self::IpmCompliance(_) => FormulaId::IpmComplianceScore,
            Self::CommunityVeto(_) => FormulaId::CommunityVetoEnabled,
            Self::PseudonymousParticipation(_) => FormulaId::PseudonymousParticipationEnabled,
            Self::LandlordDependencyRisk(_) => FormulaId::LandlordDependencyRiskLevel,
            Self::FossilEnergyDisplacement(_) => FormulaId::FossilEnergyDisplacementEstimate,
            Self::OrganicReadiness(_) => FormulaId::OrganicReadinessScore,
            Self::WalletRetention(_) => FormulaId::WalletRetention,
        }
    }
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MetricInput {
    pub payload: MetricInputPayload,
    pub source_records: Vec<SourceRecordRef>,
}

impl MetricInput {
    pub fn formula_id(&self) -> FormulaId {
        self.payload.formula_id()
    }

    pub fn validate(&self) -> Result<(), MetricError> {
        if self.source_records.len() > MAX_SOURCE_RECORDS {
            return Err(MetricError::InvalidInput(format!(
                "at most {MAX_SOURCE_RECORDS} source records may be attached"
            )));
        }
        for record in &self.source_records {
            record.validate()?;
        }
        match &self.payload {
            MetricInputPayload::LossRate(input) => {
                if input.net_harvest > input.gross_harvest {
                    return Err(MetricError::InvalidInput(
                        "net harvest cannot exceed gross harvest".to_owned(),
                    ));
                }
            }
            MetricInputPayload::FirstTimeThroughYield(input) => {
                if input.published_without_rejection > input.published {
                    return Err(MetricError::InvalidInput(
                        "first-time-through count cannot exceed published count".to_owned(),
                    ));
                }
            }
            MetricInputPayload::SoilCarbonDelta(_) => {}
            MetricInputPayload::GovernedLeadTime(input) => {
                if input.published_count == 0 && input.total_elapsed_seconds != 0 {
                    return Err(MetricError::InvalidInput(
                        "lead time total must be zero without published count".to_owned(),
                    ));
                }
            }
            MetricInputPayload::ReworkRate(input) => {
                if input.published_with_rejection > input.published {
                    return Err(MetricError::InvalidInput(
                        "rework count cannot exceed published count".to_owned(),
                    ));
                }
            }
            MetricInputPayload::BioBatchYield(input) => {
                if input.input_kg_hundredths == 0 {
                    return Err(MetricError::InvalidInput(
                        "bio batch yield input weight must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::BioInputProvenanceRate(input) => {
                if input.total_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "input provenance total count must be positive".to_owned(),
                    ));
                }
                if input.verified_count > input.total_count {
                    return Err(MetricError::InvalidInput(
                        "verified count cannot exceed total count".to_owned(),
                    ));
                }
            }
            MetricInputPayload::BioLacInputShare(input) => {
                if input.total_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "LAC input share total count must be positive".to_owned(),
                    ));
                }
                if input.lac_count > input.total_count {
                    return Err(MetricError::InvalidInput(
                        "LAC count cannot exceed total count".to_owned(),
                    ));
                }
            }
            MetricInputPayload::BioQualityTestPassRate(input) => {
                if input.total_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "quality test total count must be positive".to_owned(),
                    ));
                }
                if input.pass_count > input.total_count {
                    return Err(MetricError::InvalidInput(
                        "pass count cannot exceed total count".to_owned(),
                    ));
                }
            }
            MetricInputPayload::BioRecipeReuseCount(_)
            | MetricInputPayload::BioDistributionRecipientCount(_) => {}
            MetricInputPayload::GrantDependency(input) => {
                if input.total_inflows == 0 {
                    return Err(MetricError::InvalidInput(
                        "grant dependency total inflows must be positive".to_owned(),
                    ));
                }
                if input.grants_received > input.total_inflows {
                    return Err(MetricError::InvalidInput(
                        "grants received cannot exceed total inflows".to_owned(),
                    ));
                }
            }
            MetricInputPayload::ReinvestmentRate(input) => {
                if input.eligible_value_flowed == 0 {
                    return Err(MetricError::InvalidInput(
                        "reinvestment eligible value flowed must be positive".to_owned(),
                    ));
                }
                if input.reinvestment_value > input.eligible_value_flowed {
                    return Err(MetricError::InvalidInput(
                        "reinvestment value cannot exceed eligible value flowed".to_owned(),
                    ));
                }
            }
            MetricInputPayload::PublicGoodsAllocation(input) => {
                if input.eligible_revenue == 0 {
                    return Err(MetricError::InvalidInput(
                        "public goods allocation eligible revenue must be positive".to_owned(),
                    ));
                }
                if input.public_goods_allocation > input.eligible_revenue {
                    return Err(MetricError::InvalidInput(
                        "public goods allocation cannot exceed eligible revenue".to_owned(),
                    ));
                }
            }
            MetricInputPayload::SustainabilityRunway(input) => {
                if input.monthly_net_burn_cents == 0 {
                    return Err(MetricError::InvalidInput(
                        "sustainability runway monthly net burn must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::RiskMitigationCoverage(input) => {
                if input.material_risks == 0 {
                    return Err(MetricError::InvalidInput(
                        "risk mitigation material risks must be positive".to_owned(),
                    ));
                }
                if input.mitigated_material_risks > input.material_risks {
                    return Err(MetricError::InvalidInput(
                        "mitigated material risks cannot exceed material risks".to_owned(),
                    ));
                }
            }
            MetricInputPayload::ForecastMae(input) => {
                if input.sample_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "forecast MAE sample count must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::ForecastAccuracy(input) => {
                if input.sample_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "forecast accuracy sample count must be positive".to_owned(),
                    ));
                }
                let max_total = u128::from(input.sample_count)
                    .checked_mul(1_000_000)
                    .ok_or(MetricError::Overflow)?;
                if u128::from(input.percentage_error_total_scaled) > max_total {
                    return Err(MetricError::InvalidInput(
                        "forecast accuracy average percentage error cannot exceed 100 percent"
                            .to_owned(),
                    ));
                }
            }
            MetricInputPayload::FarmLaunchCost(_) | MetricInputPayload::DownsideRunway(_) => {}
            MetricInputPayload::CostPerPlannedFarm(input) => {
                if input.planned_farm_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "planned farm count must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::ProjectedRoi(input) => {
                if input.total_launch_cost_cents == 0 {
                    return Err(MetricError::InvalidInput(
                        "projected ROI total launch cost must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::CostPerBeneficiary(input) => {
                if input.expected_beneficiary_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "expected beneficiary count must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::CostPerHectareRestored(input) => {
                if input.planned_hectares_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "planned hectares must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::AdoptionBarrierResolution(input) => {
                if input.total_barrier_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "total barrier count must be positive".to_owned(),
                    ));
                }
                let numerator = u128::from(input.resolved_barrier_count)
                    + u128::from(input.mitigating_barrier_count);
                if numerator > u128::from(input.total_barrier_count) {
                    return Err(MetricError::InvalidInput(
                        "resolved plus mitigating barriers cannot exceed total barriers".to_owned(),
                    ));
                }
            }
            MetricInputPayload::OpenSourceArtifactReuse(_) => {}
            MetricInputPayload::TrainingImprovement(input) => {
                if input.pre_score_total_hundredths == 0 {
                    return Err(MetricError::InvalidInput(
                        "training improvement pre-score total must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::RevenuePerAcre(input) => {
                if input.total_area_hectares_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "revenue per acre total area hectares must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::CapitalEfficiency(input) => {
                if input.capital_deployed_cents == 0 {
                    return Err(MetricError::InvalidInput(
                        "capital efficiency capital deployed must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::RegenerativeCostSavings(input) => {
                if input.baseline_cost_cents == 0 {
                    return Err(MetricError::InvalidInput(
                        "regenerative cost savings baseline cost must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::PracticePayback(input) => {
                if input.monthly_savings_or_incremental_value_cents == 0 {
                    return Err(MetricError::InvalidInput(
                        "practice payback monthly savings or incremental value must be positive"
                            .to_owned(),
                    ));
                }
            }
            MetricInputPayload::GovernanceDecisionLatency(input) => {
                if input.decision_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "governance decision latency decision count must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::CapitalLeverage(input) => {
                if input.capital_deployed_cents == 0 {
                    return Err(MetricError::InvalidInput(
                        "capital leverage capital deployed must be positive".to_owned(),
                    ));
                }
                input
                    .gross_output_value_cents
                    .checked_add(input.public_goods_value_cents)
                    .ok_or(MetricError::Overflow)?;
            }
            MetricInputPayload::ObjectiveCompletion(input) => {
                if input.objective_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "objective completion objective count must be positive".to_owned(),
                    ));
                }
                let max_total = u128::from(input.objective_count)
                    .checked_mul(10_000)
                    .ok_or(MetricError::Overflow)?;
                if u128::from(input.progress_pct_total_hundredths) > max_total {
                    return Err(MetricError::InvalidInput(
                        "objective completion progress total cannot exceed 100 percent per objective".to_owned(),
                    ));
                }
            }
            MetricInputPayload::NeedsResolution(input) => {
                if input.total_need_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "needs resolution total need count must be positive".to_owned(),
                    ));
                }
                if input.resolved_need_count > input.total_need_count {
                    return Err(MetricError::InvalidInput(
                        "resolved needs cannot exceed total needs".to_owned(),
                    ));
                }
            }
            MetricInputPayload::GrantFunding(input) => {
                if input.total_application_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "grant funding total application count must be positive".to_owned(),
                    ));
                }
                if input.funded_application_count > input.total_application_count {
                    return Err(MetricError::InvalidInput(
                        "funded applications cannot exceed total applications".to_owned(),
                    ));
                }
            }
            MetricInputPayload::NetworkSpeciesDiversity(_) => {}
            MetricInputPayload::EmergencyResponseTime(input) => {
                if input.resolved_incident_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "emergency response incident count must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::DemandCoverage(input) => {
                if input.projected_production_tonnes_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "demand coverage projected production must be positive".to_owned(),
                    ));
                }
                if input.confirmed_demand_tonnes_scaled > input.projected_production_tonnes_scaled {
                    return Err(MetricError::InvalidInput(
                        "confirmed demand cannot exceed projected production".to_owned(),
                    ));
                }
            }
            MetricInputPayload::MarketPenetration(input) => {
                if input.som_value_cents == 0 {
                    return Err(MetricError::InvalidInput(
                        "market penetration SOM value must be positive".to_owned(),
                    ));
                }
                if input.achieved_revenue_cents > input.som_value_cents {
                    return Err(MetricError::InvalidInput(
                        "achieved revenue cannot exceed SOM value".to_owned(),
                    ));
                }
            }
            MetricInputPayload::DemandSupplyGap(_) => {}
            MetricInputPayload::BuyerRetention(input) => {
                if input.buyers_active_prior_period == 0 {
                    return Err(MetricError::InvalidInput(
                        "buyer retention prior period count must be positive".to_owned(),
                    ));
                }
                if input.buyers_active_both_periods > input.buyers_active_prior_period {
                    return Err(MetricError::InvalidInput(
                        "retained buyers cannot exceed prior period buyers".to_owned(),
                    ));
                }
            }
            MetricInputPayload::LocalLanguageReporting(input) => {
                if input.expected_operator_summaries == 0 {
                    return Err(MetricError::InvalidInput(
                        "local language coverage expected summaries must be positive".to_owned(),
                    ));
                }
                if input.local_language_summaries_delivered > input.expected_operator_summaries {
                    return Err(MetricError::InvalidInput(
                        "delivered summaries cannot exceed expected summaries".to_owned(),
                    ));
                }
            }
            MetricInputPayload::TrainingAccessHours(_)
            | MetricInputPayload::CulturalCapitalActivity(_) => {}
            MetricInputPayload::AntiCapturePolicyCount(_)
            | MetricInputPayload::FederationProtocolCount(_)
            | MetricInputPayload::MutualAidSupportCount(_)
            | MetricInputPayload::RedistributionMechanismCount(_)
            | MetricInputPayload::ParticipatorySignalExperimentCount(_) => {}
            MetricInputPayload::CommonsRedistribution(input) => {
                if input.commons_allocation_pct_hundredths > 10_000 {
                    return Err(MetricError::InvalidInput(
                        "commons redistribution percentage must be between 0 and 100".to_owned(),
                    ));
                }
            }
            MetricInputPayload::OperatorOrCommunityAllocation(input) => {
                let total = input
                    .operator_allocation_pct_hundredths
                    .checked_add(input.local_cooperative_allocation_pct_hundredths)
                    .ok_or(MetricError::Overflow)?;
                if total > 10_000 {
                    return Err(MetricError::InvalidInput(
                        "operator or community allocation percentage must be between 0 and 100"
                            .to_owned(),
                    ));
                }
            }
            MetricInputPayload::OperatorTimeReclaimed(input) => {
                if input.observed_hours_scaled > input.baseline_hours_scaled {
                    return Err(MetricError::InvalidInput(
                        "observed hours cannot exceed baseline hours".to_owned(),
                    ));
                }
            }
            MetricInputPayload::FieldReportingBurdenReduction(input) => {
                if input.baseline_hours_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "field reporting burden baseline hours must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::AlignedCapitalShare(input) => {
                if input.total_assessment_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "aligned capital share total assessments must be positive".to_owned(),
                    ));
                }
                if input.aligned_or_conditional_assessment_count > input.total_assessment_count {
                    return Err(MetricError::InvalidInput(
                        "aligned or conditional assessments cannot exceed total assessments"
                            .to_owned(),
                    ));
                }
            }
            MetricInputPayload::ExtractiveCapitalRiskCount(_) => {}
            MetricInputPayload::GovernanceRepresentationCoverage(input) => {
                if input.target_group_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "governance representation target groups must be positive".to_owned(),
                    ));
                }
                if input.represented_group_count > input.target_group_count {
                    return Err(MetricError::InvalidInput(
                        "represented groups cannot exceed target groups".to_owned(),
                    ));
                }
            }
            MetricInputPayload::LandStewardshipCommitmentCount(_) => {}
            MetricInputPayload::EbfAirQuality(input) => {
                validate_score_0_to_10(input.normalized_score_tenths, "ebf air quality score")?;
            }
            MetricInputPayload::EbfWaterManagement(input) => {
                validate_score_0_to_10(
                    input.normalized_score_tenths,
                    "ebf water management score",
                )?;
            }
            MetricInputPayload::EbfSoilHealth(input) => {
                validate_score_0_to_10(input.normalized_score_tenths, "ebf soil health score")?;
            }
            MetricInputPayload::EbfBiodiversity(input) => {
                validate_score_0_to_10(input.normalized_score_tenths, "ebf biodiversity score")?;
            }
            MetricInputPayload::EbfCarbonSequestration(input) => {
                validate_score_0_to_10(
                    input.normalized_score_tenths,
                    "ebf carbon sequestration score",
                )?;
            }
            MetricInputPayload::EbfEquityCommunity(input) => {
                validate_score_0_to_10(
                    input.normalized_score_tenths,
                    "ebf equity community score",
                )?;
            }
            MetricInputPayload::EbfImplementationQuality(input) => {
                validate_score_0_to_10(
                    input.normalized_score_tenths,
                    "ebf implementation quality score",
                )?;
            }
            MetricInputPayload::EbfOverall(input) => {
                validate_score_0_to_10(input.overall_score_tenths, "ebf overall score")?;
            }
            MetricInputPayload::BenefitDistributionTransparency(input) => {
                validate_score_0_to_10(
                    input.normalized_score_tenths,
                    "benefit distribution transparency",
                )?;
            }
            MetricInputPayload::CommunityTrustSignal(input) => {
                validate_score_0_to_10(input.normalized_score_tenths, "community trust signal")?;
            }
            MetricInputPayload::OperatorCapabilityScore(input) => {
                validate_score_0_to_10(input.normalized_score_tenths, "operator capability score")?;
            }
            MetricInputPayload::WorkerSafetySignal(input) => {
                validate_score_0_to_10(input.normalized_score_tenths, "worker safety signal")?;
            }
            MetricInputPayload::ScalingReadinessScore(input) => {
                validate_score_0_to_10(input.normalized_score_tenths, "scaling readiness score")?;
            }
            MetricInputPayload::CapitalProviderUtilityScore(input) => {
                validate_score_0_to_10(
                    input.normalized_score_tenths,
                    "capital provider utility score",
                )?;
            }
            MetricInputPayload::GnhAlignmentScore(input) => {
                validate_score_0_to_10(input.normalized_score_tenths, "gnh alignment score")?;
            }
            MetricInputPayload::CulturalPreservationActivityCount(_) => {}
            MetricInputPayload::LocalLanguageAccessCoverage(input) => {
                if input.target_workflows == 0 {
                    return Err(MetricError::InvalidInput(
                        "local language access target workflows must be positive".to_owned(),
                    ));
                }
                if input.local_language_accessible_workflows > input.target_workflows {
                    return Err(MetricError::InvalidInput(
                        "accessible workflows cannot exceed target workflows".to_owned(),
                    ));
                }
            }
            MetricInputPayload::RenewableEnergyShare(input) => {
                if input.total_energy_kwh == 0 {
                    return Err(MetricError::InvalidInput(
                        "renewable energy total energy must be positive".to_owned(),
                    ));
                }
                if input.renewable_kwh > input.total_energy_kwh {
                    return Err(MetricError::InvalidInput(
                        "renewable energy cannot exceed total energy".to_owned(),
                    ));
                }
            }
            MetricInputPayload::VulnerableGroupAccessCoverage(input) => {
                if input.identified_access_barriers == 0 {
                    return Err(MetricError::InvalidInput(
                        "vulnerable access identified barriers must be positive".to_owned(),
                    ));
                }
                if input.addressed_access_barriers > input.identified_access_barriers {
                    return Err(MetricError::InvalidInput(
                        "addressed access barriers cannot exceed identified access barriers"
                            .to_owned(),
                    ));
                }
            }
            MetricInputPayload::FoundationalWellbeingScore(input) => {
                validate_score_0_to_10(
                    input.normalized_score_tenths,
                    "foundational wellbeing score",
                )?;
            }
            MetricInputPayload::PeaceAndSafetySignal(input) => {
                validate_score_0_to_10(input.normalized_score_tenths, "peace and safety signal")?;
            }
            MetricInputPayload::TreeSurvivalRate(input) => {
                if input.trees_planted_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "tree survival planted count must be positive".to_owned(),
                    ));
                }
                if input.trees_surviving_count > input.trees_planted_count {
                    return Err(MetricError::InvalidInput(
                        "surviving trees cannot exceed planted trees".to_owned(),
                    ));
                }
            }
            MetricInputPayload::CommunityGovernanceParticipation(input) => {
                if input.target_groups == 0 {
                    return Err(MetricError::InvalidInput(
                        "community governance target groups must be positive".to_owned(),
                    ));
                }
                if input.represented_groups > input.target_groups {
                    return Err(MetricError::InvalidInput(
                        "represented groups cannot exceed target groups".to_owned(),
                    ));
                }
            }
            MetricInputPayload::AdaptiveStewardshipActionCompletion(input) => {
                if input.corrective_actions == 0 {
                    return Err(MetricError::InvalidInput(
                        "adaptive stewardship corrective actions must be positive".to_owned(),
                    ));
                }
                if input.completed_corrective_actions > input.corrective_actions {
                    return Err(MetricError::InvalidInput(
                        "completed corrective actions cannot exceed corrective actions".to_owned(),
                    ));
                }
            }
            MetricInputPayload::ReplicationReadinessScore(input) => {
                validate_score_0_to_10(
                    input.normalized_score_tenths,
                    "replication readiness score",
                )?;
            }
            MetricInputPayload::HectaresRestored(_) => {}
            MetricInputPayload::EcologicalInteractionCount(_) => {}
            MetricInputPayload::TrophicBalance(input) => {
                if input
                    .mutualism_count
                    .checked_add(input.competition_count)
                    .is_none()
                {
                    return Err(MetricError::Overflow);
                }
                if input.mutualism_count == 0 && input.competition_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "trophic balance total interaction count must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::EnergyFlowEfficiency(input) => {
                if input.measurement_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "energy flow efficiency measurement count must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::PopulationStability(input) => {
                if input.population_mean_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "population stability mean population must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::PestOutbreakProbability(input) => {
                if input.observation_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "pest outbreak probability observation count must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::BiocontrolEffectiveness(input) => {
                if input.release_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "biocontrol effectiveness release count must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::LaborEfficiency(input) => {
                if input.total_labor_hours_hundredths == 0 {
                    return Err(MetricError::InvalidInput(
                        "labor efficiency labor hours must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::ResourceIntensity(input) => {
                if input.total_harvest_kg_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "resource intensity harvest quantity must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::YieldDelta(_) => {}
            MetricInputPayload::SpeciesRichness(input) => {
                if input.total_plot_area_hectares_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "species richness plot area must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::RainfallIrrigationDelta(_) => {}
            MetricInputPayload::LeafLitterRate(input) => {
                if input.measurement_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "leaf litter measurement count must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::FeedConversionRatio(input) => {
                if input.total_weight_gain_kg_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "feed conversion weight gain must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::DecompositionRate(input) => {
                if input.measurement_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "decomposition rate measurement count must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::PredationRate(input) => {
                if input.distinct_observation_date_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "predation rate observation date count must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::TokenRewardsPerEpoch(_) => {}
            MetricInputPayload::RewardCalibrationScore(input) => {
                if input.published_calibration_score_scaled > 10_000 {
                    return Err(MetricError::InvalidInput(
                        "reward calibration score must be between 0 and 1".to_owned(),
                    ));
                }
            }
            MetricInputPayload::OrganicInputCompliance(input) => {
                if input.total_input_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "organic input compliance total input count must be positive".to_owned(),
                    ));
                }
                if input.organic_certified_input_count > input.total_input_count {
                    return Err(MetricError::InvalidInput(
                        "organic input compliance organic input count cannot exceed total input count"
                            .to_owned(),
                    ));
                }
            }
            MetricInputPayload::TreeDensity(input) => {
                if input.total_plot_area_hectares_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "tree density plot area must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::DiscountRate(input) => {
                if input.configured_discount_rate_pct_scaled == 0
                    || input.configured_discount_rate_pct_scaled > 500_000
                {
                    return Err(MetricError::InvalidInput(
                        "discount rate percentage must be greater than 0 and at most 50".to_owned(),
                    ));
                }
            }
            MetricInputPayload::WaterUseEfficiency(input) => {
                if input.total_water_m3_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "water use efficiency water volume must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::EnergyUseEfficiency(input) => {
                if input.total_energy_kwh_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "energy use efficiency energy consumption must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::FertilizerUseEfficiency(input) => {
                if input.total_fertilizer_kg_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "fertilizer use efficiency fertilizer quantity must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::PesticideIntensity(input) => {
                if input.total_area_hectares_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "pesticide intensity area must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::NutrientUseEfficiency(input) => {
                if input.nutrient_input_kg_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "nutrient use efficiency nutrient input must be positive".to_owned(),
                    ));
                }
                if input.nutrient_removal_kg_scaled > input.nutrient_input_kg_scaled {
                    return Err(MetricError::InvalidInput(
                        "nutrient use efficiency nutrient removal cannot exceed nutrient input"
                            .to_owned(),
                    ));
                }
            }
            MetricInputPayload::BiologicalControl(input) => {
                if input.total_intervention_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "biological control total intervention count must be positive".to_owned(),
                    ));
                }
                if input.biological_intervention_count > input.total_intervention_count {
                    return Err(MetricError::InvalidInput(
                        "biological control intervention count cannot exceed total intervention count"
                            .to_owned(),
                    ));
                }
            }
            MetricInputPayload::ChemicalUseReduction(input) => {
                if input.previous_period_pesticide_kg_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "chemical use reduction previous period quantity must be positive"
                            .to_owned(),
                    ));
                }
            }
            MetricInputPayload::BuyerPipeline(_) => {}
            MetricInputPayload::DemandSeasonality(input) => {
                if input.min_monthly_average_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "demand seasonality minimum monthly average must be positive".to_owned(),
                    ));
                }
                if input.max_monthly_average_scaled < input.min_monthly_average_scaled {
                    return Err(MetricError::InvalidInput(
                        "demand seasonality maximum monthly average cannot be less than minimum monthly average"
                            .to_owned(),
                    ));
                }
            }
            MetricInputPayload::BuyerDiversification(input) => {
                if input.sum_squared_revenue_shares_scaled > 10_000 {
                    return Err(MetricError::InvalidInput(
                        "buyer diversification sum of squared shares must be at most 1".to_owned(),
                    ));
                }
            }
            MetricInputPayload::AllocatedSharedCost(_)
            | MetricInputPayload::BaselineAssetValue(_)
            | MetricInputPayload::BaselineCashFlow(_)
            | MetricInputPayload::BaselineCost(_)
            | MetricInputPayload::BaselineRevenue(_)
            | MetricInputPayload::CropNoi(_)
            | MetricInputPayload::CropRevenue(_)
            | MetricInputPayload::DirectCropCost(_)
            | MetricInputPayload::NetCropRevenue(_)
            | MetricInputPayload::ValueFlowed(_)
            | MetricInputPayload::DigitalLego(_)
            | MetricInputPayload::BiodiversityDelta(_) => {}
            MetricInputPayload::AttestationCoverage(input) => {
                if input.eligible_claim_count == 0 {
                    return Err(MetricError::InvalidInput(
                        "attestation coverage eligible claim count must be positive".to_owned(),
                    ));
                }
                if input.published_claim_count > input.eligible_claim_count {
                    return Err(MetricError::InvalidInput(
                        "attestation coverage published claim count cannot exceed eligible claim count"
                            .to_owned(),
                    ));
                }
            }
            MetricInputPayload::OperatingMargin(input) => {
                if input.net_crop_revenue_cents <= 0 {
                    return Err(MetricError::InvalidInput(
                        "operating margin net crop revenue must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::Npv(input) => {
                validate_financial_cash_flow_series(&input.cash_flow_series_cents)?;
                if input.discount_rate_pct_scaled == 0 || input.discount_rate_pct_scaled > 500_000 {
                    return Err(MetricError::InvalidInput(
                        "npv discount rate percentage must be greater than 0 and at most 50"
                            .to_owned(),
                    ));
                }
            }
            MetricInputPayload::Irr(input) => {
                validate_financial_cash_flow_series(&input.cash_flow_series_cents)?;
                let flows = &input.cash_flow_series_cents;
                if flows[0] >= 0 {
                    return Err(MetricError::InvalidInput(
                        "internal rate of return requires a negative initial cash flow".to_owned(),
                    ));
                }
                if flows[1..].iter().any(|&value| value < 0) {
                    return Err(MetricError::InvalidInput(
                        "internal rate of return requires non-negative later cash flows".to_owned(),
                    ));
                }
                if !flows[1..].iter().any(|&value| value > 0) {
                    return Err(MetricError::InvalidInput(
                        "internal rate of return requires at least one positive later cash flow"
                            .to_owned(),
                    ));
                }
            }
            MetricInputPayload::ModifiedIrr(input) => {
                validate_financial_cash_flow_series(&input.cash_flow_series_cents)?;
                let flows = &input.cash_flow_series_cents;
                if !flows.iter().any(|&value| value < 0) || !flows.iter().any(|&value| value > 0) {
                    return Err(MetricError::InvalidInput(
                        "modified internal rate of return requires at least one negative and one positive cash flow"
                            .to_owned(),
                    ));
                }
                if input.finance_rate_pct_scaled == 0 || input.finance_rate_pct_scaled > 500_000 {
                    return Err(MetricError::InvalidInput(
                        "modified internal rate of return finance rate percentage must be greater than 0 and at most 50"
                            .to_owned(),
                    ));
                }
                if input.reinvestment_rate_pct_scaled == 0
                    || input.reinvestment_rate_pct_scaled > 500_000
                {
                    return Err(MetricError::InvalidInput(
                        "modified internal rate of return reinvestment rate percentage must be greater than 0 and at most 50"
                            .to_owned(),
                    ));
                }
            }
            MetricInputPayload::SoilCarbonDeltaTHa(_)
            | MetricInputPayload::SpeciesDiversityDelta(_) => {}
            MetricInputPayload::LandProductivity(input) => {
                if input.total_area_hectares_scaled == 0 {
                    return Err(MetricError::InvalidInput(
                        "land productivity area must be positive".to_owned(),
                    ));
                }
            }
            MetricInputPayload::IpmCompliance(input) => {
                if input.scouting_frequency_score_scaled > 10_000
                    || input.threshold_adherence_score_scaled > 10_000
                    || input.intervention_ladder_score_scaled > 10_000
                    || input.record_keeping_score_scaled > 10_000
                {
                    return Err(MetricError::InvalidInput(
                        "ipm compliance component scores must be between 0 and 100".to_owned(),
                    ));
                }
            }
            MetricInputPayload::CommunityVeto(input) => {
                if input.community_veto_enabled > 1 {
                    return Err(MetricError::InvalidInput(
                        "community veto enabled flag must be 0 or 1".to_owned(),
                    ));
                }
            }
            MetricInputPayload::PseudonymousParticipation(input) => {
                if input.pseudonymous_participation_enabled > 1 {
                    return Err(MetricError::InvalidInput(
                        "pseudonymous participation enabled flag must be 0 or 1".to_owned(),
                    ));
                }
            }
            MetricInputPayload::LandlordDependencyRisk(input) => {
                if input.risk_level_code > 4 {
                    return Err(MetricError::InvalidInput(
                        "landlord dependency risk code must be between 0 and 4".to_owned(),
                    ));
                }
            }
            MetricInputPayload::FossilEnergyDisplacement(_) => {}
            MetricInputPayload::OrganicReadiness(input) => {
                if input.overall_score_scaled > 10_000 {
                    return Err(MetricError::InvalidInput(
                        "organic readiness score must be between 0 and 100".to_owned(),
                    ));
                }
            }
            MetricInputPayload::WalletRetention(input) => {
                if input.prior_wallets == 0 {
                    return Err(MetricError::InvalidInput(
                        "wallet retention prior wallets must be positive".to_owned(),
                    ));
                }
                if input.retained_wallets > input.prior_wallets {
                    return Err(MetricError::InvalidInput(
                        "retained wallets cannot exceed prior wallets".to_owned(),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Canonical JSON is the digest input. Object keys are sorted by the
    /// BTreeMap, integer quantities are encoded as strings so no JSON consumer
    /// loses precision, and source-record order is preserved.
    pub fn canonical_json(&self, spec: &FormulaSpec) -> Result<String, MetricError> {
        self.validate()?;
        if self.formula_id() != spec.formula {
            return Err(MetricError::FormulaMismatch {
                expected: spec.formula,
                actual: self.formula_id(),
            });
        }

        let mut root = BTreeMap::new();
        root.insert("formula", Value::String(spec.formula.as_str().to_owned()));
        root.insert("formula_version", Value::from(spec.version));
        root.insert("metric_key", Value::String(spec.metric_key.to_owned()));
        root.insert("scale", Value::from(spec.scale));
        root.insert("unit", Value::String(spec.unit.as_str().to_owned()));

        let mut input = BTreeMap::new();
        match &self.payload {
            MetricInputPayload::LossRate(value) => {
                input.insert(
                    "gross_harvest",
                    Value::String(value.gross_harvest.to_string()),
                );
                input.insert("net_harvest", Value::String(value.net_harvest.to_string()));
            }
            MetricInputPayload::FirstTimeThroughYield(value) => {
                input.insert("published", Value::String(value.published.to_string()));
                input.insert(
                    "published_without_rejection",
                    Value::String(value.published_without_rejection.to_string()),
                );
            }
            MetricInputPayload::SoilCarbonDelta(value) => {
                input.insert(
                    "baseline_scaled",
                    Value::String(value.baseline_scaled.to_string()),
                );
                input.insert(
                    "after_scaled",
                    Value::String(value.after_scaled.to_string()),
                );
            }
            MetricInputPayload::GovernedLeadTime(value) => {
                input.insert(
                    "published_count",
                    Value::String(value.published_count.to_string()),
                );
                input.insert(
                    "total_elapsed_seconds",
                    Value::String(value.total_elapsed_seconds.to_string()),
                );
            }
            MetricInputPayload::ReworkRate(value) => {
                input.insert("published", Value::String(value.published.to_string()));
                input.insert(
                    "published_with_rejection",
                    Value::String(value.published_with_rejection.to_string()),
                );
            }
            MetricInputPayload::BioBatchYield(value) => {
                input.insert(
                    "input_kg_hundredths",
                    Value::String(value.input_kg_hundredths.to_string()),
                );
                input.insert(
                    "output_kg_hundredths",
                    Value::String(value.output_kg_hundredths.to_string()),
                );
            }
            MetricInputPayload::BioInputProvenanceRate(value) => {
                input.insert(
                    "verified_count",
                    Value::String(value.verified_count.to_string()),
                );
                input.insert("total_count", Value::String(value.total_count.to_string()));
            }
            MetricInputPayload::BioLacInputShare(value) => {
                input.insert("lac_count", Value::String(value.lac_count.to_string()));
                input.insert("total_count", Value::String(value.total_count.to_string()));
            }
            MetricInputPayload::BioQualityTestPassRate(value) => {
                input.insert("pass_count", Value::String(value.pass_count.to_string()));
                input.insert("total_count", Value::String(value.total_count.to_string()));
            }
            MetricInputPayload::BioRecipeReuseCount(value) => {
                input.insert(
                    "recipe_batch_count",
                    Value::String(value.recipe_batch_count.to_string()),
                );
            }
            MetricInputPayload::BioDistributionRecipientCount(value) => {
                input.insert(
                    "distinct_recipient_count",
                    Value::String(value.distinct_recipient_count.to_string()),
                );
            }
            MetricInputPayload::GrantDependency(value) => {
                input.insert(
                    "grants_received",
                    Value::String(value.grants_received.to_string()),
                );
                input.insert(
                    "total_inflows",
                    Value::String(value.total_inflows.to_string()),
                );
            }
            MetricInputPayload::ReinvestmentRate(value) => {
                input.insert(
                    "reinvestment_value",
                    Value::String(value.reinvestment_value.to_string()),
                );
                input.insert(
                    "eligible_value_flowed",
                    Value::String(value.eligible_value_flowed.to_string()),
                );
            }
            MetricInputPayload::PublicGoodsAllocation(value) => {
                input.insert(
                    "public_goods_allocation",
                    Value::String(value.public_goods_allocation.to_string()),
                );
                input.insert(
                    "eligible_revenue",
                    Value::String(value.eligible_revenue.to_string()),
                );
            }
            MetricInputPayload::SustainabilityRunway(value) => {
                input.insert(
                    "running_balance_cents",
                    Value::String(value.running_balance_cents.to_string()),
                );
                input.insert(
                    "monthly_net_burn_cents",
                    Value::String(value.monthly_net_burn_cents.to_string()),
                );
            }
            MetricInputPayload::RiskMitigationCoverage(value) => {
                input.insert(
                    "mitigated_material_risks",
                    Value::String(value.mitigated_material_risks.to_string()),
                );
                input.insert(
                    "material_risks",
                    Value::String(value.material_risks.to_string()),
                );
            }
            MetricInputPayload::ForecastMae(value) => {
                input.insert(
                    "absolute_error_total_scaled",
                    Value::String(value.absolute_error_total_scaled.to_string()),
                );
                input.insert(
                    "sample_count",
                    Value::String(value.sample_count.to_string()),
                );
            }
            MetricInputPayload::ForecastAccuracy(value) => {
                input.insert(
                    "percentage_error_total_scaled",
                    Value::String(value.percentage_error_total_scaled.to_string()),
                );
                input.insert(
                    "sample_count",
                    Value::String(value.sample_count.to_string()),
                );
            }
            MetricInputPayload::FarmLaunchCost(value) => {
                input.insert(
                    "total_launch_cost_cents",
                    Value::String(value.total_launch_cost_cents.to_string()),
                );
            }
            MetricInputPayload::CostPerPlannedFarm(value) => {
                input.insert(
                    "total_launch_cost_cents",
                    Value::String(value.total_launch_cost_cents.to_string()),
                );
                input.insert(
                    "planned_farm_count",
                    Value::String(value.planned_farm_count.to_string()),
                );
            }
            MetricInputPayload::ProjectedRoi(value) => {
                input.insert(
                    "projected_annual_noi_cents",
                    Value::String(value.projected_annual_noi_cents.to_string()),
                );
                input.insert(
                    "total_launch_cost_cents",
                    Value::String(value.total_launch_cost_cents.to_string()),
                );
            }
            MetricInputPayload::CostPerBeneficiary(value) => {
                input.insert(
                    "total_launch_cost_cents",
                    Value::String(value.total_launch_cost_cents.to_string()),
                );
                input.insert(
                    "expected_beneficiary_count",
                    Value::String(value.expected_beneficiary_count.to_string()),
                );
            }
            MetricInputPayload::CostPerHectareRestored(value) => {
                input.insert(
                    "total_launch_cost_cents",
                    Value::String(value.total_launch_cost_cents.to_string()),
                );
                input.insert(
                    "planned_hectares_scaled",
                    Value::String(value.planned_hectares_scaled.to_string()),
                );
            }
            MetricInputPayload::DownsideRunway(value) => {
                input.insert(
                    "downside_runway_months_scaled",
                    Value::String(value.downside_runway_months_scaled.to_string()),
                );
            }
            MetricInputPayload::AdoptionBarrierResolution(value) => {
                input.insert(
                    "resolved_barrier_count",
                    Value::String(value.resolved_barrier_count.to_string()),
                );
                input.insert(
                    "mitigating_barrier_count",
                    Value::String(value.mitigating_barrier_count.to_string()),
                );
                input.insert(
                    "total_barrier_count",
                    Value::String(value.total_barrier_count.to_string()),
                );
            }
            MetricInputPayload::OpenSourceArtifactReuse(value) => {
                input.insert("reuse_count", Value::String(value.reuse_count.to_string()));
            }
            MetricInputPayload::TrainingImprovement(value) => {
                input.insert(
                    "pre_score_total_hundredths",
                    Value::String(value.pre_score_total_hundredths.to_string()),
                );
                input.insert(
                    "post_score_total_hundredths",
                    Value::String(value.post_score_total_hundredths.to_string()),
                );
            }
            MetricInputPayload::RevenuePerAcre(value) => {
                input.insert(
                    "total_revenue_cents",
                    Value::String(value.total_revenue_cents.to_string()),
                );
                input.insert(
                    "total_area_hectares_scaled",
                    Value::String(value.total_area_hectares_scaled.to_string()),
                );
            }
            MetricInputPayload::CapitalEfficiency(value) => {
                input.insert(
                    "gross_output_value_cents",
                    Value::String(value.gross_output_value_cents.to_string()),
                );
                input.insert(
                    "capital_deployed_cents",
                    Value::String(value.capital_deployed_cents.to_string()),
                );
            }
            MetricInputPayload::RegenerativeCostSavings(value) => {
                input.insert(
                    "baseline_cost_cents",
                    Value::String(value.baseline_cost_cents.to_string()),
                );
                input.insert(
                    "observed_cost_cents",
                    Value::String(value.observed_cost_cents.to_string()),
                );
            }
            MetricInputPayload::PracticePayback(value) => {
                input.insert(
                    "implementation_cost_cents",
                    Value::String(value.implementation_cost_cents.to_string()),
                );
                input.insert(
                    "monthly_savings_or_incremental_value_cents",
                    Value::String(value.monthly_savings_or_incremental_value_cents.to_string()),
                );
            }
            MetricInputPayload::GovernanceDecisionLatency(value) => {
                input.insert(
                    "decision_count",
                    Value::String(value.decision_count.to_string()),
                );
                input.insert(
                    "total_elapsed_seconds",
                    Value::String(value.total_elapsed_seconds.to_string()),
                );
            }
            MetricInputPayload::CapitalLeverage(value) => {
                input.insert(
                    "gross_output_value_cents",
                    Value::String(value.gross_output_value_cents.to_string()),
                );
                input.insert(
                    "public_goods_value_cents",
                    Value::String(value.public_goods_value_cents.to_string()),
                );
                input.insert(
                    "capital_deployed_cents",
                    Value::String(value.capital_deployed_cents.to_string()),
                );
            }
            MetricInputPayload::ObjectiveCompletion(value) => {
                input.insert(
                    "progress_pct_total_hundredths",
                    Value::String(value.progress_pct_total_hundredths.to_string()),
                );
                input.insert(
                    "objective_count",
                    Value::String(value.objective_count.to_string()),
                );
            }
            MetricInputPayload::NeedsResolution(value) => {
                input.insert(
                    "resolved_need_count",
                    Value::String(value.resolved_need_count.to_string()),
                );
                input.insert(
                    "total_need_count",
                    Value::String(value.total_need_count.to_string()),
                );
            }
            MetricInputPayload::GrantFunding(value) => {
                input.insert(
                    "funded_application_count",
                    Value::String(value.funded_application_count.to_string()),
                );
                input.insert(
                    "total_application_count",
                    Value::String(value.total_application_count.to_string()),
                );
            }
            MetricInputPayload::NetworkSpeciesDiversity(value) => {
                input.insert(
                    "distinct_species_count",
                    Value::String(value.distinct_species_count.to_string()),
                );
            }
            MetricInputPayload::EmergencyResponseTime(value) => {
                input.insert(
                    "total_response_days",
                    Value::String(value.total_response_days.to_string()),
                );
                input.insert(
                    "resolved_incident_count",
                    Value::String(value.resolved_incident_count.to_string()),
                );
            }
            MetricInputPayload::DemandCoverage(value) => {
                input.insert(
                    "confirmed_demand_tonnes_scaled",
                    Value::String(value.confirmed_demand_tonnes_scaled.to_string()),
                );
                input.insert(
                    "projected_production_tonnes_scaled",
                    Value::String(value.projected_production_tonnes_scaled.to_string()),
                );
            }
            MetricInputPayload::MarketPenetration(value) => {
                input.insert(
                    "achieved_revenue_cents",
                    Value::String(value.achieved_revenue_cents.to_string()),
                );
                input.insert(
                    "som_value_cents",
                    Value::String(value.som_value_cents.to_string()),
                );
            }
            MetricInputPayload::DemandSupplyGap(value) => {
                input.insert(
                    "total_demand_tonnes_scaled",
                    Value::String(value.total_demand_tonnes_scaled.to_string()),
                );
                input.insert(
                    "projected_production_tonnes_scaled",
                    Value::String(value.projected_production_tonnes_scaled.to_string()),
                );
            }
            MetricInputPayload::BuyerRetention(value) => {
                input.insert(
                    "buyers_active_both_periods",
                    Value::String(value.buyers_active_both_periods.to_string()),
                );
                input.insert(
                    "buyers_active_prior_period",
                    Value::String(value.buyers_active_prior_period.to_string()),
                );
            }
            MetricInputPayload::LocalLanguageReporting(value) => {
                input.insert(
                    "local_language_summaries_delivered",
                    Value::String(value.local_language_summaries_delivered.to_string()),
                );
                input.insert(
                    "expected_operator_summaries",
                    Value::String(value.expected_operator_summaries.to_string()),
                );
            }
            MetricInputPayload::TrainingAccessHours(value) => {
                input.insert(
                    "total_training_hours_hundredths",
                    Value::String(value.total_training_hours_hundredths.to_string()),
                );
            }
            MetricInputPayload::CulturalCapitalActivity(value) => {
                input.insert(
                    "published_cultural_context_record_count",
                    Value::String(value.published_cultural_context_record_count.to_string()),
                );
            }
            MetricInputPayload::AntiCapturePolicyCount(value) => {
                input.insert(
                    "published_anti_capture_policy_count",
                    Value::String(value.published_anti_capture_policy_count.to_string()),
                );
            }
            MetricInputPayload::FederationProtocolCount(value) => {
                input.insert(
                    "published_federation_protocol_count",
                    Value::String(value.published_federation_protocol_count.to_string()),
                );
            }
            MetricInputPayload::MutualAidSupportCount(value) => {
                input.insert(
                    "public_mutual_aid_commitment_count",
                    Value::String(value.public_mutual_aid_commitment_count.to_string()),
                );
            }
            MetricInputPayload::RedistributionMechanismCount(value) => {
                input.insert(
                    "published_redistribution_mechanism_count",
                    Value::String(value.published_redistribution_mechanism_count.to_string()),
                );
            }
            MetricInputPayload::ParticipatorySignalExperimentCount(value) => {
                input.insert(
                    "published_participatory_signal_experiment_count",
                    Value::String(
                        value
                            .published_participatory_signal_experiment_count
                            .to_string(),
                    ),
                );
            }
            MetricInputPayload::CommonsRedistribution(value) => {
                input.insert(
                    "commons_allocation_pct_hundredths",
                    Value::String(value.commons_allocation_pct_hundredths.to_string()),
                );
            }
            MetricInputPayload::OperatorOrCommunityAllocation(value) => {
                input.insert(
                    "operator_allocation_pct_hundredths",
                    Value::String(value.operator_allocation_pct_hundredths.to_string()),
                );
                input.insert(
                    "local_cooperative_allocation_pct_hundredths",
                    Value::String(
                        value
                            .local_cooperative_allocation_pct_hundredths
                            .to_string(),
                    ),
                );
            }
            MetricInputPayload::OperatorTimeReclaimed(value) => {
                input.insert(
                    "baseline_hours_scaled",
                    Value::String(value.baseline_hours_scaled.to_string()),
                );
                input.insert(
                    "observed_hours_scaled",
                    Value::String(value.observed_hours_scaled.to_string()),
                );
            }
            MetricInputPayload::FieldReportingBurdenReduction(value) => {
                input.insert(
                    "baseline_hours_scaled",
                    Value::String(value.baseline_hours_scaled.to_string()),
                );
                input.insert(
                    "observed_hours_scaled",
                    Value::String(value.observed_hours_scaled.to_string()),
                );
            }
            MetricInputPayload::AlignedCapitalShare(value) => {
                input.insert(
                    "aligned_or_conditional_assessment_count",
                    Value::String(value.aligned_or_conditional_assessment_count.to_string()),
                );
                input.insert(
                    "total_assessment_count",
                    Value::String(value.total_assessment_count.to_string()),
                );
            }
            MetricInputPayload::ExtractiveCapitalRiskCount(value) => {
                input.insert(
                    "published_extractive_capital_risk_count",
                    Value::String(value.published_extractive_capital_risk_count.to_string()),
                );
            }
            MetricInputPayload::GovernanceRepresentationCoverage(value) => {
                input.insert(
                    "represented_group_count",
                    Value::String(value.represented_group_count.to_string()),
                );
                input.insert(
                    "target_group_count",
                    Value::String(value.target_group_count.to_string()),
                );
            }
            MetricInputPayload::LandStewardshipCommitmentCount(value) => {
                input.insert(
                    "published_land_stewardship_commitment_count",
                    Value::String(
                        value
                            .published_land_stewardship_commitment_count
                            .to_string(),
                    ),
                );
            }
            MetricInputPayload::EbfAirQuality(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::EbfWaterManagement(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::EbfSoilHealth(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::EbfBiodiversity(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::EbfCarbonSequestration(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::EbfEquityCommunity(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::EbfImplementationQuality(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::EbfOverall(value) => {
                input.insert(
                    "overall_score_tenths",
                    Value::String(value.overall_score_tenths.to_string()),
                );
            }
            MetricInputPayload::BenefitDistributionTransparency(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::CommunityTrustSignal(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::OperatorCapabilityScore(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::WorkerSafetySignal(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::ScalingReadinessScore(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::CapitalProviderUtilityScore(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::GnhAlignmentScore(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::CulturalPreservationActivityCount(value) => {
                input.insert(
                    "published_cultural_preservation_plan_count",
                    Value::String(value.published_cultural_preservation_plan_count.to_string()),
                );
            }
            MetricInputPayload::LocalLanguageAccessCoverage(value) => {
                input.insert(
                    "local_language_accessible_workflows",
                    Value::String(value.local_language_accessible_workflows.to_string()),
                );
                input.insert(
                    "target_workflows",
                    Value::String(value.target_workflows.to_string()),
                );
            }
            MetricInputPayload::RenewableEnergyShare(value) => {
                input.insert(
                    "renewable_kwh",
                    Value::String(value.renewable_kwh.to_string()),
                );
                input.insert(
                    "total_energy_kwh",
                    Value::String(value.total_energy_kwh.to_string()),
                );
            }
            MetricInputPayload::VulnerableGroupAccessCoverage(value) => {
                input.insert(
                    "addressed_access_barriers",
                    Value::String(value.addressed_access_barriers.to_string()),
                );
                input.insert(
                    "identified_access_barriers",
                    Value::String(value.identified_access_barriers.to_string()),
                );
            }
            MetricInputPayload::FoundationalWellbeingScore(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::PeaceAndSafetySignal(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::TreeSurvivalRate(value) => {
                input.insert(
                    "trees_surviving_count",
                    Value::String(value.trees_surviving_count.to_string()),
                );
                input.insert(
                    "trees_planted_count",
                    Value::String(value.trees_planted_count.to_string()),
                );
            }
            MetricInputPayload::CommunityGovernanceParticipation(value) => {
                input.insert(
                    "represented_groups",
                    Value::String(value.represented_groups.to_string()),
                );
                input.insert(
                    "target_groups",
                    Value::String(value.target_groups.to_string()),
                );
            }
            MetricInputPayload::AdaptiveStewardshipActionCompletion(value) => {
                input.insert(
                    "completed_corrective_actions",
                    Value::String(value.completed_corrective_actions.to_string()),
                );
                input.insert(
                    "corrective_actions",
                    Value::String(value.corrective_actions.to_string()),
                );
            }
            MetricInputPayload::ReplicationReadinessScore(value) => {
                input.insert(
                    "normalized_score_tenths",
                    Value::String(value.normalized_score_tenths.to_string()),
                );
            }
            MetricInputPayload::HectaresRestored(value) => {
                input.insert(
                    "hectares_restored_scaled",
                    Value::String(value.hectares_restored_scaled.to_string()),
                );
            }
            MetricInputPayload::EcologicalInteractionCount(value) => {
                input.insert(
                    "published_ecological_interaction_count",
                    Value::String(value.published_ecological_interaction_count.to_string()),
                );
            }
            MetricInputPayload::TrophicBalance(value) => {
                input.insert(
                    "mutualism_count",
                    Value::String(value.mutualism_count.to_string()),
                );
                input.insert(
                    "competition_count",
                    Value::String(value.competition_count.to_string()),
                );
            }
            MetricInputPayload::EnergyFlowEfficiency(value) => {
                input.insert(
                    "total_conversion_efficiency_pct_hundredths",
                    Value::String(value.total_conversion_efficiency_pct_hundredths.to_string()),
                );
                input.insert(
                    "measurement_count",
                    Value::String(value.measurement_count.to_string()),
                );
            }
            MetricInputPayload::PopulationStability(value) => {
                input.insert(
                    "population_stddev_scaled",
                    Value::String(value.population_stddev_scaled.to_string()),
                );
                input.insert(
                    "population_mean_scaled",
                    Value::String(value.population_mean_scaled.to_string()),
                );
            }
            MetricInputPayload::PestOutbreakProbability(value) => {
                input.insert(
                    "total_outbreak_probability_pct_hundredths",
                    Value::String(value.total_outbreak_probability_pct_hundredths.to_string()),
                );
                input.insert(
                    "observation_count",
                    Value::String(value.observation_count.to_string()),
                );
            }
            MetricInputPayload::BiocontrolEffectiveness(value) => {
                input.insert(
                    "total_pest_reduction_pct_hundredths",
                    Value::String(value.total_pest_reduction_pct_hundredths.to_string()),
                );
                input.insert(
                    "release_count",
                    Value::String(value.release_count.to_string()),
                );
            }
            MetricInputPayload::LaborEfficiency(value) => {
                input.insert(
                    "total_harvest_kg_hundredths",
                    Value::String(value.total_harvest_kg_hundredths.to_string()),
                );
                input.insert(
                    "total_labor_hours_hundredths",
                    Value::String(value.total_labor_hours_hundredths.to_string()),
                );
            }
            MetricInputPayload::ResourceIntensity(value) => {
                input.insert(
                    "total_energy_kwh_scaled",
                    Value::String(value.total_energy_kwh_scaled.to_string()),
                );
                input.insert(
                    "total_water_liters_scaled",
                    Value::String(value.total_water_liters_scaled.to_string()),
                );
                input.insert(
                    "total_harvest_kg_scaled",
                    Value::String(value.total_harvest_kg_scaled.to_string()),
                );
            }
            MetricInputPayload::YieldDelta(value) => {
                input.insert(
                    "actual_yield_kg_scaled",
                    Value::String(value.actual_yield_kg_scaled.to_string()),
                );
                input.insert(
                    "expected_yield_kg_scaled",
                    Value::String(value.expected_yield_kg_scaled.to_string()),
                );
            }
            MetricInputPayload::SpeciesRichness(value) => {
                input.insert(
                    "distinct_species_count",
                    Value::String(value.distinct_species_count.to_string()),
                );
                input.insert(
                    "total_plot_area_hectares_scaled",
                    Value::String(value.total_plot_area_hectares_scaled.to_string()),
                );
            }
            MetricInputPayload::RainfallIrrigationDelta(value) => {
                input.insert(
                    "rainfall_mm_hundredths",
                    Value::String(value.rainfall_mm_hundredths.to_string()),
                );
                input.insert(
                    "irrigation_mm_hundredths",
                    Value::String(value.irrigation_mm_hundredths.to_string()),
                );
            }
            MetricInputPayload::LeafLitterRate(value) => {
                input.insert(
                    "total_litter_rate_kg_per_day_scaled",
                    Value::String(value.total_litter_rate_kg_per_day_scaled.to_string()),
                );
                input.insert(
                    "measurement_count",
                    Value::String(value.measurement_count.to_string()),
                );
            }
            MetricInputPayload::FeedConversionRatio(value) => {
                input.insert(
                    "total_feed_kg_scaled",
                    Value::String(value.total_feed_kg_scaled.to_string()),
                );
                input.insert(
                    "total_weight_gain_kg_scaled",
                    Value::String(value.total_weight_gain_kg_scaled.to_string()),
                );
            }
            MetricInputPayload::DecompositionRate(value) => {
                input.insert(
                    "total_daily_rate_pct_hundredths",
                    Value::String(value.total_daily_rate_pct_hundredths.to_string()),
                );
                input.insert(
                    "measurement_count",
                    Value::String(value.measurement_count.to_string()),
                );
            }
            MetricInputPayload::PredationRate(value) => {
                input.insert(
                    "total_predation_count",
                    Value::String(value.total_predation_count.to_string()),
                );
                input.insert(
                    "distinct_observation_date_count",
                    Value::String(value.distinct_observation_date_count.to_string()),
                );
            }
            MetricInputPayload::TokenRewardsPerEpoch(value) => {
                input.insert(
                    "total_token_amount_scaled",
                    Value::String(value.total_token_amount_scaled.to_string()),
                );
            }
            MetricInputPayload::RewardCalibrationScore(value) => {
                input.insert(
                    "published_calibration_score_scaled",
                    Value::String(value.published_calibration_score_scaled.to_string()),
                );
            }
            MetricInputPayload::OrganicInputCompliance(value) => {
                input.insert(
                    "organic_certified_input_count",
                    Value::String(value.organic_certified_input_count.to_string()),
                );
                input.insert(
                    "total_input_count",
                    Value::String(value.total_input_count.to_string()),
                );
            }
            MetricInputPayload::TreeDensity(value) => {
                input.insert(
                    "alive_tree_count",
                    Value::String(value.alive_tree_count.to_string()),
                );
                input.insert(
                    "total_plot_area_hectares_scaled",
                    Value::String(value.total_plot_area_hectares_scaled.to_string()),
                );
            }
            MetricInputPayload::DiscountRate(value) => {
                input.insert(
                    "configured_discount_rate_pct_scaled",
                    Value::String(value.configured_discount_rate_pct_scaled.to_string()),
                );
            }
            MetricInputPayload::WaterUseEfficiency(value) => {
                input.insert(
                    "total_harvest_kg_scaled",
                    Value::String(value.total_harvest_kg_scaled.to_string()),
                );
                input.insert(
                    "total_water_m3_scaled",
                    Value::String(value.total_water_m3_scaled.to_string()),
                );
            }
            MetricInputPayload::EnergyUseEfficiency(value) => {
                input.insert(
                    "total_harvest_kg_scaled",
                    Value::String(value.total_harvest_kg_scaled.to_string()),
                );
                input.insert(
                    "total_energy_kwh_scaled",
                    Value::String(value.total_energy_kwh_scaled.to_string()),
                );
            }
            MetricInputPayload::FertilizerUseEfficiency(value) => {
                input.insert(
                    "total_harvest_kg_scaled",
                    Value::String(value.total_harvest_kg_scaled.to_string()),
                );
                input.insert(
                    "total_fertilizer_kg_scaled",
                    Value::String(value.total_fertilizer_kg_scaled.to_string()),
                );
            }
            MetricInputPayload::PesticideIntensity(value) => {
                input.insert(
                    "total_pesticide_kg_scaled",
                    Value::String(value.total_pesticide_kg_scaled.to_string()),
                );
                input.insert(
                    "total_area_hectares_scaled",
                    Value::String(value.total_area_hectares_scaled.to_string()),
                );
            }
            MetricInputPayload::NutrientUseEfficiency(value) => {
                input.insert(
                    "nutrient_removal_kg_scaled",
                    Value::String(value.nutrient_removal_kg_scaled.to_string()),
                );
                input.insert(
                    "nutrient_input_kg_scaled",
                    Value::String(value.nutrient_input_kg_scaled.to_string()),
                );
            }
            MetricInputPayload::BiologicalControl(value) => {
                input.insert(
                    "biological_intervention_count",
                    Value::String(value.biological_intervention_count.to_string()),
                );
                input.insert(
                    "total_intervention_count",
                    Value::String(value.total_intervention_count.to_string()),
                );
            }
            MetricInputPayload::ChemicalUseReduction(value) => {
                input.insert(
                    "previous_period_pesticide_kg_scaled",
                    Value::String(value.previous_period_pesticide_kg_scaled.to_string()),
                );
                input.insert(
                    "current_period_pesticide_kg_scaled",
                    Value::String(value.current_period_pesticide_kg_scaled.to_string()),
                );
            }
            MetricInputPayload::BuyerPipeline(value) => {
                input.insert(
                    "total_pipeline_value_cents",
                    Value::String(value.total_pipeline_value_cents.to_string()),
                );
            }
            MetricInputPayload::DemandSeasonality(value) => {
                input.insert(
                    "max_monthly_average_scaled",
                    Value::String(value.max_monthly_average_scaled.to_string()),
                );
                input.insert(
                    "min_monthly_average_scaled",
                    Value::String(value.min_monthly_average_scaled.to_string()),
                );
            }
            MetricInputPayload::BuyerDiversification(value) => {
                input.insert(
                    "sum_squared_revenue_shares_scaled",
                    Value::String(value.sum_squared_revenue_shares_scaled.to_string()),
                );
            }
            MetricInputPayload::AllocatedSharedCost(value) => {
                input.insert(
                    "total_allocated_shared_cost_cents",
                    Value::String(value.total_allocated_shared_cost_cents.to_string()),
                );
            }
            MetricInputPayload::BaselineAssetValue(value) => {
                input.insert(
                    "baseline_asset_value_cents",
                    Value::String(value.baseline_asset_value_cents.to_string()),
                );
            }
            MetricInputPayload::BaselineCashFlow(value) => {
                input.insert(
                    "baseline_cash_flow_cents",
                    Value::String(value.baseline_cash_flow_cents.to_string()),
                );
            }
            MetricInputPayload::BaselineCost(value) => {
                input.insert(
                    "baseline_cost_cents",
                    Value::String(value.baseline_cost_cents.to_string()),
                );
            }
            MetricInputPayload::BaselineRevenue(value) => {
                input.insert(
                    "baseline_revenue_cents",
                    Value::String(value.baseline_revenue_cents.to_string()),
                );
            }
            MetricInputPayload::CropNoi(value) => {
                input.insert(
                    "net_crop_revenue_cents",
                    Value::String(value.net_crop_revenue_cents.to_string()),
                );
                input.insert(
                    "direct_crop_cost_cents",
                    Value::String(value.direct_crop_cost_cents.to_string()),
                );
                input.insert(
                    "allocated_shared_cost_cents",
                    Value::String(value.allocated_shared_cost_cents.to_string()),
                );
            }
            MetricInputPayload::CropRevenue(value) => {
                input.insert(
                    "total_crop_revenue_cents",
                    Value::String(value.total_crop_revenue_cents.to_string()),
                );
            }
            MetricInputPayload::DirectCropCost(value) => {
                input.insert(
                    "total_direct_crop_cost_cents",
                    Value::String(value.total_direct_crop_cost_cents.to_string()),
                );
            }
            MetricInputPayload::NetCropRevenue(value) => {
                input.insert(
                    "gross_revenue_cents",
                    Value::String(value.gross_revenue_cents.to_string()),
                );
                input.insert(
                    "returns_discount_cents",
                    Value::String(value.returns_discount_cents.to_string()),
                );
            }
            MetricInputPayload::ValueFlowed(value) => {
                input.insert(
                    "total_value_flowed_cents",
                    Value::String(value.total_value_flowed_cents.to_string()),
                );
            }
            MetricInputPayload::DigitalLego(value) => {
                input.insert(
                    "distinct_verified_protocol_count",
                    Value::String(value.distinct_verified_protocol_count.to_string()),
                );
            }
            MetricInputPayload::BiodiversityDelta(value) => {
                input.insert(
                    "after_species_count",
                    Value::String(value.after_species_count.to_string()),
                );
                input.insert(
                    "baseline_species_count",
                    Value::String(value.baseline_species_count.to_string()),
                );
            }
            MetricInputPayload::AttestationCoverage(value) => {
                input.insert(
                    "published_claim_count",
                    Value::String(value.published_claim_count.to_string()),
                );
                input.insert(
                    "eligible_claim_count",
                    Value::String(value.eligible_claim_count.to_string()),
                );
            }
            MetricInputPayload::OperatingMargin(value) => {
                input.insert(
                    "crop_noi_cents",
                    Value::String(value.crop_noi_cents.to_string()),
                );
                input.insert(
                    "net_crop_revenue_cents",
                    Value::String(value.net_crop_revenue_cents.to_string()),
                );
            }
            MetricInputPayload::Npv(value) => {
                input.insert(
                    "cash_flow_series_cents",
                    Value::Array(
                        value
                            .cash_flow_series_cents
                            .iter()
                            .map(|item| Value::String(item.to_string()))
                            .collect(),
                    ),
                );
                input.insert(
                    "discount_rate_pct_scaled",
                    Value::String(value.discount_rate_pct_scaled.to_string()),
                );
            }
            MetricInputPayload::Irr(value) => {
                input.insert(
                    "cash_flow_series_cents",
                    Value::Array(
                        value
                            .cash_flow_series_cents
                            .iter()
                            .map(|item| Value::String(item.to_string()))
                            .collect(),
                    ),
                );
            }
            MetricInputPayload::ModifiedIrr(value) => {
                input.insert(
                    "cash_flow_series_cents",
                    Value::Array(
                        value
                            .cash_flow_series_cents
                            .iter()
                            .map(|item| Value::String(item.to_string()))
                            .collect(),
                    ),
                );
                input.insert(
                    "finance_rate_pct_scaled",
                    Value::String(value.finance_rate_pct_scaled.to_string()),
                );
                input.insert(
                    "reinvestment_rate_pct_scaled",
                    Value::String(value.reinvestment_rate_pct_scaled.to_string()),
                );
            }
            MetricInputPayload::SoilCarbonDeltaTHa(value) => {
                input.insert(
                    "latest_soil_carbon_t_ha_scaled",
                    Value::String(value.latest_soil_carbon_t_ha_scaled.to_string()),
                );
                input.insert(
                    "baseline_soil_carbon_t_ha_scaled",
                    Value::String(value.baseline_soil_carbon_t_ha_scaled.to_string()),
                );
            }
            MetricInputPayload::SpeciesDiversityDelta(value) => {
                input.insert(
                    "latest_species_count",
                    Value::String(value.latest_species_count.to_string()),
                );
                input.insert(
                    "baseline_species_count",
                    Value::String(value.baseline_species_count.to_string()),
                );
            }
            MetricInputPayload::LandProductivity(value) => {
                input.insert(
                    "total_revenue_cents",
                    Value::String(value.total_revenue_cents.to_string()),
                );
                input.insert(
                    "total_area_hectares_scaled",
                    Value::String(value.total_area_hectares_scaled.to_string()),
                );
            }
            MetricInputPayload::IpmCompliance(value) => {
                input.insert(
                    "scouting_frequency_score_scaled",
                    Value::String(value.scouting_frequency_score_scaled.to_string()),
                );
                input.insert(
                    "threshold_adherence_score_scaled",
                    Value::String(value.threshold_adherence_score_scaled.to_string()),
                );
                input.insert(
                    "intervention_ladder_score_scaled",
                    Value::String(value.intervention_ladder_score_scaled.to_string()),
                );
                input.insert(
                    "record_keeping_score_scaled",
                    Value::String(value.record_keeping_score_scaled.to_string()),
                );
            }
            MetricInputPayload::CommunityVeto(value) => {
                input.insert(
                    "community_veto_enabled",
                    Value::String(value.community_veto_enabled.to_string()),
                );
            }
            MetricInputPayload::PseudonymousParticipation(value) => {
                input.insert(
                    "pseudonymous_participation_enabled",
                    Value::String(value.pseudonymous_participation_enabled.to_string()),
                );
            }
            MetricInputPayload::LandlordDependencyRisk(value) => {
                input.insert(
                    "risk_level_code",
                    Value::String(value.risk_level_code.to_string()),
                );
            }
            MetricInputPayload::FossilEnergyDisplacement(value) => {
                input.insert(
                    "renewable_kwh_scaled",
                    Value::String(value.renewable_kwh_scaled.to_string()),
                );
                input.insert(
                    "fossil_emission_factor_kg_per_kwh_scaled",
                    Value::String(value.fossil_emission_factor_kg_per_kwh_scaled.to_string()),
                );
            }
            MetricInputPayload::OrganicReadiness(value) => {
                input.insert(
                    "overall_score_scaled",
                    Value::String(value.overall_score_scaled.to_string()),
                );
            }
            MetricInputPayload::WalletRetention(value) => {
                input.insert(
                    "retained_wallets",
                    Value::String(value.retained_wallets.to_string()),
                );
                input.insert(
                    "prior_wallets",
                    Value::String(value.prior_wallets.to_string()),
                );
            }
        }
        root.insert(
            "input",
            serde_json::to_value(input).map_err(|_| MetricError::Serialization)?,
        );

        let source_records = self
            .source_records
            .iter()
            .map(|record| {
                let mut value = BTreeMap::new();
                value.insert("id", Value::String(record.id.clone()));
                value.insert("kind", Value::String(record.kind.clone()));
                serde_json::to_value(value).map_err(|_| MetricError::Serialization)
            })
            .collect::<Result<Vec<_>, _>>()?;
        root.insert("source_records", Value::Array(source_records));

        serde_json::to_string(&root).map_err(|_| MetricError::Serialization)
    }

    pub fn input_digest(&self, spec: &FormulaSpec) -> Result<String, MetricError> {
        let canonical = self.canonical_json(spec)?;
        Ok(hex(&Sha256::digest(canonical.as_bytes())))
    }
}

fn validate_financial_cash_flow_series(cash_flows: &[i64]) -> Result<(), MetricError> {
    if !(2..=6).contains(&cash_flows.len()) {
        return Err(MetricError::InvalidInput(
            "cash flow series must contain between 2 and 6 periods".to_owned(),
        ));
    }
    if cash_flows.iter().filter(|&&value| value != 0).count() < 2 {
        return Err(MetricError::InvalidInput(
            "cash flow series must contain at least 2 non-zero values".to_owned(),
        ));
    }
    Ok(())
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MetricValue {
    pub metric_key: String,
    pub formula_version: u32,
    pub value: Option<i64>,
    pub unit: MetricUnit,
    pub scale: u8,
    pub input_digest: String,
    pub source_records: Vec<SourceRecordRef>,
    pub computed_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ComputationRun {
    pub input: MetricInput,
    pub value: MetricValue,
}

fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

fn validate_score_0_to_10(value: u64, label: &str) -> Result<(), MetricError> {
    if value > SCORE_0_TO_10_MAX_TENTHS {
        return Err(MetricError::InvalidInput(format!(
            "{label} must be between 0 and 10"
        )));
    }
    Ok(())
}
