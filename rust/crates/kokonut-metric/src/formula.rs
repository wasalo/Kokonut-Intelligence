use crate::error::MetricError;
use crate::model::{
    AdoptionBarrierResolutionPctInput, AlignedCapitalSharePctInput, AntiCapturePolicyCountInput,
    BioBatchYieldInput, BuyerRetentionRateInput, CapitalEfficiencyUsdPerOutputInput,
    CapitalLeverageRatioInput, CommonsRedistributionPctInput, ComputationRun,
    CostPerBeneficiaryUsdInput, CostPerHectareRestoredUsdInput, CostPerPlannedFarmUsdInput,
    CulturalCapitalActivityCountInput, DemandCoveragePctInput, DemandSupplyGapTonnesInput,
    DownsideRunwayMonthsInput, EmergencyResponseTimeDaysInput, ExtractiveCapitalRiskCountInput,
    FarmLaunchCostUsdInput, FederationProtocolCountInput, FieldReportingBurdenReductionPctInput,
    FirstTimeThroughYieldInput, ForecastAccuracyPctInput, ForecastMaeInput, FormulaId, FormulaSpec,
    FormulaVersion, GovernanceDecisionLatencyDaysInput, GovernanceRepresentationCoveragePctInput,
    GovernedLeadTimeInput, GrantFundingRateInput, LandStewardshipCommitmentCountInput,
    LocalLanguageReportingCoverageInput, LossRateInput, MarketPenetrationPctInput, MetricInput,
    MetricInputPayload, MetricUnit, MetricValue, MutualAidSupportCountInput,
    NeedsResolutionRateInput, NetworkSpeciesDiversityInput, ObjectiveCompletionPctInput,
    OpenSourceArtifactReuseCountInput, OperatorOrCommunityAllocationPctInput,
    OperatorTimeReclaimedHoursInput, ParticipatorySignalExperimentCountInput,
    PracticePaybackMonthsInput, ProjectedRoiPctInput, RedistributionMechanismCountInput,
    RegenerativeCostSavingsPctInput, RevenuePerAcreUsdInput, ReworkRateInput,
    SustainabilityRunwayMonthsInput, TrainingAccessHoursInput, TrainingImprovementPctInput,
    COUNT_SCALE, FIELD_REPORTING_BURDEN_MAX_SCALED, FIELD_REPORTING_BURDEN_MIN_SCALED,
    HECTARES_TO_ACRES_NUMERATOR, HOURS_SCALE, LEAD_TIME_SCALE, LEAD_TIME_SCALE_FACTOR, MAE_SCALE,
    MONTHS_SCALE, MONTHS_SCALE_FACTOR, PERCENT_SCALE, PERCENT_SCALE_FACTOR,
    PLANNED_HECTARES_SCALE_FACTOR, RATIO_SCALE, RATIO_SCALE_FACTOR,
    REGENERATIVE_COST_SAVINGS_MAX_SCALED, REGENERATIVE_COST_SAVINGS_MIN_SCALED,
    REVENUE_PER_ACRE_NUMERATOR_FACTOR, ROI_PERCENT_SCALE, ROI_PERCENT_SCALE_FACTOR,
    SCORE_0_TO_10_MAX_TENTHS, SCORE_0_TO_10_SCALE, SECONDS_PER_DAY, TONNES_SCALE,
    TRAINING_IMPROVEMENT_MAX_SCALED, TRAINING_IMPROVEMENT_MIN_SCALED, USD_SCALE,
};
use num_bigint::{BigInt, Sign};
use num_traits::{Signed, ToPrimitive};
use std::cmp::Ordering;

const FINANCIAL_RATE_SCALE: i64 = 1_000_000;
const FINANCIAL_RATE_MIN_SCALED: i64 = -999_999;
const FINANCIAL_RATE_MAX_SCALED: i64 = 10_000_000;

pub const FORMULA_SPECS: &[FormulaSpec] = &[
    FormulaSpec {
        metric_key: "soil_carbon_delta",
        version: 1,
        formula: FormulaId::SoilCarbonDelta,
        display_name: "Soil Carbon Delta",
        unit: MetricUnit::TonnesPerHectare,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "loss_rate_pct",
        version: 1,
        formula: FormulaId::LossRatePct,
        display_name: "Loss rate",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "first_time_through_yield_pct",
        version: 1,
        formula: FormulaId::FirstTimeThroughYieldPct,
        display_name: "First-time-through yield",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "governed_lead_time_days",
        version: 1,
        formula: FormulaId::GovernedLeadTimeDays,
        display_name: "Governed Lead Time (days)",
        unit: MetricUnit::Days,
        scale: LEAD_TIME_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "rework_rate_pct",
        version: 1,
        formula: FormulaId::ReworkRatePct,
        display_name: "Rework Rate (%)",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "bio_batch_yield_pct",
        version: 1,
        formula: FormulaId::BioBatchYieldPct,
        display_name: "Bio Batch Yield %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "bio_input_provenance_rate_pct",
        version: 1,
        formula: FormulaId::BioInputProvenanceRatePct,
        display_name: "Input Provenance Verification Rate %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "bio_lac_input_share_pct",
        version: 1,
        formula: FormulaId::BioLacInputSharePct,
        display_name: "LAC Regional Input Share %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "bio_quality_test_pass_rate_pct",
        version: 1,
        formula: FormulaId::BioQualityTestPassRatePct,
        display_name: "Bio Quality Test Pass Rate %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "bio_recipe_reuse_count",
        version: 1,
        formula: FormulaId::BioRecipeReuseCount,
        display_name: "Recipe Reuse Count",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "bio_distribution_recipient_count",
        version: 1,
        formula: FormulaId::BioDistributionRecipientCount,
        display_name: "Bio Distribution Recipient Count",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "grant_dependency_pct",
        version: 1,
        formula: FormulaId::GrantDependencyPct,
        display_name: "Grant Dependency %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "reinvestment_rate_pct",
        version: 1,
        formula: FormulaId::ReinvestmentRatePct,
        display_name: "Reinvestment Rate %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "public_goods_allocation_pct",
        version: 1,
        formula: FormulaId::PublicGoodsAllocationPct,
        display_name: "Public Goods Allocation %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "sustainability_runway_months",
        version: 1,
        formula: FormulaId::SustainabilityRunwayMonths,
        display_name: "Sustainability Runway Months",
        unit: MetricUnit::Months,
        scale: MONTHS_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "risk_mitigation_coverage_pct",
        version: 1,
        formula: FormulaId::RiskMitigationCoveragePct,
        display_name: "Risk Mitigation Coverage %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "forecast_mae",
        version: 1,
        formula: FormulaId::ForecastMae,
        display_name: "Forecast Mean Absolute Error",
        unit: MetricUnit::UnitOfMetric,
        scale: MAE_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "forecast_accuracy_pct",
        version: 1,
        formula: FormulaId::ForecastAccuracyPct,
        display_name: "Forecast Accuracy %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "farm_launch_cost_usd",
        version: 1,
        formula: FormulaId::FarmLaunchCostUsd,
        display_name: "Farm Launch Cost USD",
        unit: MetricUnit::Usd,
        scale: USD_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "cost_per_planned_farm_usd",
        version: 1,
        formula: FormulaId::CostPerPlannedFarmUsd,
        display_name: "Cost Per Planned Farm USD",
        unit: MetricUnit::UsdPerFarm,
        scale: USD_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "projected_roi_pct",
        version: 1,
        formula: FormulaId::ProjectedRoiPct,
        display_name: "Projected ROI %",
        unit: MetricUnit::Percent,
        scale: ROI_PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "cost_per_beneficiary_usd",
        version: 1,
        formula: FormulaId::CostPerBeneficiaryUsd,
        display_name: "Cost Per Beneficiary USD",
        unit: MetricUnit::UsdPerBeneficiary,
        scale: USD_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "cost_per_hectare_restored_usd",
        version: 1,
        formula: FormulaId::CostPerHectareRestoredUsd,
        display_name: "Cost Per Hectare Restored USD",
        unit: MetricUnit::UsdPerHectare,
        scale: USD_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "downside_runway_months",
        version: 1,
        formula: FormulaId::DownsideRunwayMonths,
        display_name: "Downside Runway Months",
        unit: MetricUnit::Months,
        scale: MONTHS_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "adoption_barrier_resolution_pct",
        version: 1,
        formula: FormulaId::AdoptionBarrierResolutionPct,
        display_name: "Adoption Barrier Resolution %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "open_source_artifact_reuse_count",
        version: 1,
        formula: FormulaId::OpenSourceArtifactReuseCount,
        display_name: "Open Source Artifact Reuse Count",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "training_improvement_pct",
        version: 1,
        formula: FormulaId::TrainingImprovementPct,
        display_name: "Training Improvement %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "revenue_per_acre_usd",
        version: 1,
        formula: FormulaId::RevenuePerAcreUsd,
        display_name: "Revenue per Acre (USD)",
        unit: MetricUnit::UsdPerAcre,
        scale: USD_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "capital_efficiency_usd_per_output",
        version: 1,
        formula: FormulaId::CapitalEfficiencyUsdPerOutput,
        display_name: "Capital Efficiency USD Per Output",
        unit: MetricUnit::Ratio,
        scale: RATIO_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "regenerative_cost_savings_pct",
        version: 1,
        formula: FormulaId::RegenerativeCostSavingsPct,
        display_name: "Regenerative Cost Savings %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "practice_payback_months",
        version: 1,
        formula: FormulaId::PracticePaybackMonths,
        display_name: "Practice Payback Months",
        unit: MetricUnit::Months,
        scale: MONTHS_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "governance_decision_latency_days",
        version: 1,
        formula: FormulaId::GovernanceDecisionLatencyDays,
        display_name: "Governance Decision Latency Days",
        unit: MetricUnit::Days,
        scale: LEAD_TIME_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "capital_leverage_ratio",
        version: 1,
        formula: FormulaId::CapitalLeverageRatio,
        display_name: "Capital Leverage Ratio",
        unit: MetricUnit::Ratio,
        scale: RATIO_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "objective_completion_pct",
        version: 1,
        formula: FormulaId::ObjectiveCompletionPct,
        display_name: "Objective Completion %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "needs_resolution_rate",
        version: 1,
        formula: FormulaId::NeedsResolutionRate,
        display_name: "Needs Resolution Rate",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "grant_funding_rate",
        version: 1,
        formula: FormulaId::GrantFundingRate,
        display_name: "Grant Funding Rate",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "network_species_diversity",
        version: 1,
        formula: FormulaId::NetworkSpeciesDiversity,
        display_name: "Network Species Diversity",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "emergency_response_time_days",
        version: 1,
        formula: FormulaId::EmergencyResponseTimeDays,
        display_name: "Emergency Response Time",
        unit: MetricUnit::Days,
        scale: LEAD_TIME_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "demand_coverage_pct",
        version: 1,
        formula: FormulaId::DemandCoveragePct,
        display_name: "Demand Coverage %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "market_penetration_pct",
        version: 1,
        formula: FormulaId::MarketPenetrationPct,
        display_name: "Market Penetration %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "demand_supply_gap_tonnes",
        version: 1,
        formula: FormulaId::DemandSupplyGapTonnes,
        display_name: "Demand-Supply Gap (tonnes)",
        unit: MetricUnit::Tonnes,
        scale: TONNES_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "buyer_retention_rate",
        version: 1,
        formula: FormulaId::BuyerRetentionRate,
        display_name: "Buyer Retention Rate",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "local_language_reporting_coverage",
        version: 1,
        formula: FormulaId::LocalLanguageReportingCoverage,
        display_name: "Local-Language Reporting Coverage",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "training_access_hours",
        version: 1,
        formula: FormulaId::TrainingAccessHours,
        display_name: "Training Access Hours",
        unit: MetricUnit::Hours,
        scale: HOURS_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "cultural_capital_activity_count",
        version: 1,
        formula: FormulaId::CulturalCapitalActivityCount,
        display_name: "Cultural Capital Activity Count",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "anti_capture_policy_count",
        version: 1,
        formula: FormulaId::AntiCapturePolicyCount,
        display_name: "Anti-Capture Policy Count",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "federation_protocol_count",
        version: 1,
        formula: FormulaId::FederationProtocolCount,
        display_name: "Federation Protocol Count",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "mutual_aid_support_count",
        version: 1,
        formula: FormulaId::MutualAidSupportCount,
        display_name: "Mutual Aid Support Count",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "redistribution_mechanism_count",
        version: 1,
        formula: FormulaId::RedistributionMechanismCount,
        display_name: "Redistribution Mechanism Count",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "participatory_signal_experiment_count",
        version: 1,
        formula: FormulaId::ParticipatorySignalExperimentCount,
        display_name: "Participatory Signal Experiment Count",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "commons_redistribution_pct",
        version: 1,
        formula: FormulaId::CommonsRedistributionPct,
        display_name: "Commons Redistribution %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "operator_or_community_allocation_pct",
        version: 1,
        formula: FormulaId::OperatorOrCommunityAllocationPct,
        display_name: "Operator Or Community Allocation %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "operator_time_reclaimed_hours",
        version: 1,
        formula: FormulaId::OperatorTimeReclaimedHours,
        display_name: "Operator Time Reclaimed Hours",
        unit: MetricUnit::Hours,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "field_reporting_burden_reduction_pct",
        version: 1,
        formula: FormulaId::FieldReportingBurdenReductionPct,
        display_name: "Field Reporting Burden Reduction %",
        unit: MetricUnit::Percent,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "aligned_capital_share_pct",
        version: 1,
        formula: FormulaId::AlignedCapitalSharePct,
        display_name: "Aligned Capital Share %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "extractive_capital_risk_count",
        version: 1,
        formula: FormulaId::ExtractiveCapitalRiskCount,
        display_name: "Extractive Capital Risk Count",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "governance_representation_coverage_pct",
        version: 1,
        formula: FormulaId::GovernanceRepresentationCoveragePct,
        display_name: "Governance Representation Coverage %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "land_stewardship_commitment_count",
        version: 1,
        formula: FormulaId::LandStewardshipCommitmentCount,
        display_name: "Land Stewardship Commitment Count",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "ebf_air_quality_score",
        version: 1,
        formula: FormulaId::EbfAirQualityScore,
        display_name: "EBF Air Quality Score",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "ebf_water_management_score",
        version: 1,
        formula: FormulaId::EbfWaterManagementScore,
        display_name: "EBF Water Management Score",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "ebf_soil_health_score",
        version: 1,
        formula: FormulaId::EbfSoilHealthScore,
        display_name: "EBF Soil Health Score",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "ebf_biodiversity_score",
        version: 1,
        formula: FormulaId::EbfBiodiversityScore,
        display_name: "EBF Biodiversity Score",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "ebf_carbon_sequestration_score",
        version: 1,
        formula: FormulaId::EbfCarbonSequestrationScore,
        display_name: "EBF Carbon Sequestration Score",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "ebf_equity_community_score",
        version: 1,
        formula: FormulaId::EbfEquityCommunityScore,
        display_name: "EBF Equity & Community Score",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "ebf_implementation_quality_score",
        version: 1,
        formula: FormulaId::EbfImplementationQualityScore,
        display_name: "EBF Implementation Quality Score",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "ebf_overall_score",
        version: 1,
        formula: FormulaId::EbfOverallScore,
        display_name: "EBF Overall Score",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "benefit_distribution_transparency",
        version: 1,
        formula: FormulaId::BenefitDistributionTransparency,
        display_name: "Benefit Distribution Transparency",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "community_trust_signal",
        version: 1,
        formula: FormulaId::CommunityTrustSignal,
        display_name: "Community Trust Signal",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "operator_capability_score",
        version: 1,
        formula: FormulaId::OperatorCapabilityScore,
        display_name: "Operator Capability Score",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "worker_safety_signal",
        version: 1,
        formula: FormulaId::WorkerSafetySignal,
        display_name: "Worker Safety Signal",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "scaling_readiness_score",
        version: 1,
        formula: FormulaId::ScalingReadinessScore,
        display_name: "Scaling Readiness Score",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "capital_provider_utility_score",
        version: 1,
        formula: FormulaId::CapitalProviderUtilityScore,
        display_name: "Capital Provider Utility Score",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "gnh_alignment_score",
        version: 1,
        formula: FormulaId::GnhAlignmentScore,
        display_name: "GNH Alignment Score",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "cultural_preservation_activity_count",
        version: 1,
        formula: FormulaId::CulturalPreservationActivityCount,
        display_name: "Cultural Preservation Activity Count",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "local_language_access_coverage_pct",
        version: 1,
        formula: FormulaId::LocalLanguageAccessCoveragePct,
        display_name: "Local-Language Access Coverage %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "renewable_energy_share_pct",
        version: 1,
        formula: FormulaId::RenewableEnergySharePct,
        display_name: "Renewable Energy Share %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "vulnerable_group_access_coverage_pct",
        version: 1,
        formula: FormulaId::VulnerableGroupAccessCoveragePct,
        display_name: "Vulnerable Group Access Coverage %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "foundational_wellbeing_score",
        version: 1,
        formula: FormulaId::FoundationalWellbeingScore,
        display_name: "Foundational Well-being Score",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "peace_and_safety_signal",
        version: 1,
        formula: FormulaId::PeaceAndSafetySignal,
        display_name: "Peace And Safety Signal",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "tree_survival_rate_pct",
        version: 1,
        formula: FormulaId::TreeSurvivalRatePct,
        display_name: "Tree Survival Rate %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "community_governance_participation_pct",
        version: 1,
        formula: FormulaId::CommunityGovernanceParticipationPct,
        display_name: "Community Governance Participation %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "adaptive_stewardship_action_completion_pct",
        version: 1,
        formula: FormulaId::AdaptiveStewardshipActionCompletionPct,
        display_name: "Adaptive Stewardship Action Completion %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "replication_readiness_score",
        version: 1,
        formula: FormulaId::ReplicationReadinessScore,
        display_name: "Replication Readiness Score",
        unit: MetricUnit::Score0To10,
        scale: SCORE_0_TO_10_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "hectares_restored",
        version: 1,
        formula: FormulaId::HectaresRestored,
        display_name: "Hectares Restored",
        unit: MetricUnit::Hectares,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "ecological_interaction_count",
        version: 1,
        formula: FormulaId::EcologicalInteractionCount,
        display_name: "Ecological Interaction Count",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "trophic_balance_index",
        version: 1,
        formula: FormulaId::TrophicBalanceIndex,
        display_name: "Trophic Balance Index",
        unit: MetricUnit::Ratio,
        scale: RATIO_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "energy_flow_efficiency_pct",
        version: 1,
        formula: FormulaId::EnergyFlowEfficiencyPct,
        display_name: "Energy Flow Efficiency %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "population_stability_index",
        version: 1,
        formula: FormulaId::PopulationStabilityIndex,
        display_name: "Population Stability Index",
        unit: MetricUnit::Index,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "pest_outbreak_probability",
        version: 1,
        formula: FormulaId::PestOutbreakProbability,
        display_name: "Pest Outbreak Probability",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "biocontrol_effectiveness_pct",
        version: 1,
        formula: FormulaId::BiocontrolEffectivenessPct,
        display_name: "Biocontrol Effectiveness %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "labor_efficiency_kg_per_hour",
        version: 1,
        formula: FormulaId::LaborEfficiencyKgPerHour,
        display_name: "Labor Efficiency (kg/hour)",
        unit: MetricUnit::KilogramsPerHour,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "resource_intensity_index",
        version: 1,
        formula: FormulaId::ResourceIntensityIndex,
        display_name: "Resource Intensity Index",
        unit: MetricUnit::Index,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "yield_delta_kg",
        version: 1,
        formula: FormulaId::YieldDeltaKg,
        display_name: "Yield Delta (kg)",
        unit: MetricUnit::Kilograms,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "species_richness_per_ha",
        version: 1,
        formula: FormulaId::SpeciesRichnessPerHectare,
        display_name: "Species Richness per Hectare",
        unit: MetricUnit::SpeciesPerHectare,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "rainfall_irrigation_delta_mm",
        version: 1,
        formula: FormulaId::RainfallIrrigationDeltaMm,
        display_name: "Rainfall minus Irrigation (mm)",
        unit: MetricUnit::Millimetres,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "leaf_litter_rate_kg_per_day",
        version: 1,
        formula: FormulaId::LeafLitterRateKgPerDay,
        display_name: "Leaf Litter Rate (kg/day)",
        unit: MetricUnit::KilogramsPerDay,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "feed_conversion_ratio",
        version: 1,
        formula: FormulaId::FeedConversionRatio,
        display_name: "Feed Conversion Ratio",
        unit: MetricUnit::Ratio,
        scale: RATIO_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "decomposition_rate_pct_per_day",
        version: 1,
        formula: FormulaId::DecompositionRatePctPerDay,
        display_name: "Decomposition Rate (%/day)",
        unit: MetricUnit::PercentPerDay,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "predation_rate_per_day",
        version: 1,
        formula: FormulaId::PredationRatePerDay,
        display_name: "Predation Rate (per day)",
        unit: MetricUnit::EventsPerDay,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "token_rewards_per_epoch",
        version: 1,
        formula: FormulaId::TokenRewardsPerEpoch,
        display_name: "Token Rewards per Epoch",
        unit: MetricUnit::TokenAmount,
        scale: 8,
        active: true,
    },
    FormulaSpec {
        metric_key: "reward_calibration_score",
        version: 1,
        formula: FormulaId::RewardCalibrationScore,
        display_name: "Reward Calibration Score",
        unit: MetricUnit::Score0To1,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "organic_input_compliance_pct",
        version: 1,
        formula: FormulaId::OrganicInputCompliancePct,
        display_name: "Organic Input Compliance Percentage",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "tree_density_per_ha",
        version: 1,
        formula: FormulaId::TreeDensityPerHectare,
        display_name: "Tree Density per Hectare",
        unit: MetricUnit::TreesPerHectare,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "discount_rate_pct",
        version: 1,
        formula: FormulaId::DiscountRatePct,
        display_name: "Discount Rate",
        unit: MetricUnit::Percent,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "water_use_efficiency_kg_m3",
        version: 1,
        formula: FormulaId::WaterUseEfficiencyKgM3,
        display_name: "Water Use Efficiency (kg/m³)",
        unit: MetricUnit::KilogramsPerCubicMetre,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "energy_use_efficiency_kg_kwh",
        version: 1,
        formula: FormulaId::EnergyUseEfficiencyKgKwh,
        display_name: "Energy Use Efficiency (kg/kWh)",
        unit: MetricUnit::KilogramsPerKilowattHour,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "fertilizer_use_efficiency_kg_kg",
        version: 1,
        formula: FormulaId::FertilizerUseEfficiencyKgKg,
        display_name: "Fertilizer Use Efficiency (kg yield/kg input)",
        unit: MetricUnit::KilogramsPerKilogram,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "pesticide_intensity_kg_ha",
        version: 1,
        formula: FormulaId::PesticideIntensityKgHa,
        display_name: "Pesticide Intensity (kg active ingredient/ha)",
        unit: MetricUnit::KilogramsPerHectare,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "nutrient_use_efficiency_pct",
        version: 1,
        formula: FormulaId::NutrientUseEfficiencyPct,
        display_name: "Nutrient Use Efficiency %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "biological_control_pct",
        version: 1,
        formula: FormulaId::BiologicalControlPct,
        display_name: "Biological Control Share %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "chemical_use_reduction_pct",
        version: 1,
        formula: FormulaId::ChemicalUseReductionPct,
        display_name: "Chemical Use Reduction %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "buyer_pipeline_value",
        version: 1,
        formula: FormulaId::BuyerPipelineValue,
        display_name: "Buyer Pipeline Value",
        unit: MetricUnit::Usd,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "demand_seasonality_index",
        version: 1,
        formula: FormulaId::DemandSeasonalityIndex,
        display_name: "Demand Seasonality Index",
        unit: MetricUnit::Ratio,
        scale: RATIO_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "buyer_diversification_score",
        version: 1,
        formula: FormulaId::BuyerDiversificationScore,
        display_name: "Buyer Diversification Score",
        unit: MetricUnit::Score0To100,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "allocated_shared_cost",
        version: 1,
        formula: FormulaId::AllocatedSharedCost,
        display_name: "Allocated Shared Cost",
        unit: MetricUnit::Usd,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "baseline_asset_value",
        version: 1,
        formula: FormulaId::BaselineAssetValue,
        display_name: "Baseline Asset Value",
        unit: MetricUnit::Usd,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "baseline_cash_flow",
        version: 1,
        formula: FormulaId::BaselineCashFlow,
        display_name: "Baseline Cash Flow",
        unit: MetricUnit::Usd,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "baseline_cost",
        version: 1,
        formula: FormulaId::BaselineCost,
        display_name: "Baseline Cost",
        unit: MetricUnit::Usd,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "baseline_revenue",
        version: 1,
        formula: FormulaId::BaselineRevenue,
        display_name: "Baseline Revenue",
        unit: MetricUnit::Usd,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "crop_noi",
        version: 1,
        formula: FormulaId::CropNoi,
        display_name: "Crop NOI",
        unit: MetricUnit::Usd,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "crop_revenue",
        version: 1,
        formula: FormulaId::CropRevenue,
        display_name: "Crop Revenue",
        unit: MetricUnit::Usd,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "direct_crop_cost",
        version: 1,
        formula: FormulaId::DirectCropCost,
        display_name: "Direct Crop Cost",
        unit: MetricUnit::Usd,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "net_crop_revenue",
        version: 1,
        formula: FormulaId::NetCropRevenue,
        display_name: "Net Crop Revenue",
        unit: MetricUnit::Usd,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "value_flowed",
        version: 1,
        formula: FormulaId::ValueFlowed,
        display_name: "Value Flowed",
        unit: MetricUnit::Usd,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "digital_lego_usage",
        version: 1,
        formula: FormulaId::DigitalLegoUsage,
        display_name: "Digital Lego Usage",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "biodiversity_delta",
        version: 1,
        formula: FormulaId::BiodiversityDelta,
        display_name: "Biodiversity Delta",
        unit: MetricUnit::Count,
        scale: COUNT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "attestation_coverage",
        version: 1,
        formula: FormulaId::AttestationCoverage,
        display_name: "Attestation Coverage",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "operating_margin_pct",
        version: 1,
        formula: FormulaId::OperatingMarginPct,
        display_name: "Operating Margin %",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "npv_usd",
        version: 1,
        formula: FormulaId::NpvUsd,
        display_name: "Net Present Value",
        unit: MetricUnit::Usd,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "irr_pct",
        version: 1,
        formula: FormulaId::IrrPct,
        display_name: "Internal Rate of Return",
        unit: MetricUnit::Percent,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "modified_irr_pct",
        version: 1,
        formula: FormulaId::ModifiedIrrPct,
        display_name: "Modified Internal Rate of Return",
        unit: MetricUnit::Percent,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "soil_carbon_delta_t_ha",
        version: 1,
        formula: FormulaId::SoilCarbonDeltaTHa,
        display_name: "Soil Carbon Delta t/ha",
        unit: MetricUnit::TonnesPerHectare,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "species_diversity_delta",
        version: 1,
        formula: FormulaId::SpeciesDiversityDelta,
        display_name: "Species Diversity Delta",
        unit: MetricUnit::Delta,
        scale: 4,
        active: true,
    },
    FormulaSpec {
        metric_key: "land_productivity_usd_ha",
        version: 1,
        formula: FormulaId::LandProductivityUsdHa,
        display_name: "Land Productivity (USD/ha)",
        unit: MetricUnit::UsdPerHectare,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "ipm_compliance_score",
        version: 1,
        formula: FormulaId::IpmComplianceScore,
        display_name: "IPM Compliance Score",
        unit: MetricUnit::Score0To100,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "community_veto_enabled",
        version: 1,
        formula: FormulaId::CommunityVetoEnabled,
        display_name: "Community Veto Enabled",
        unit: MetricUnit::Boolean,
        scale: 0,
        active: true,
    },
    FormulaSpec {
        metric_key: "pseudonymous_participation_enabled",
        version: 1,
        formula: FormulaId::PseudonymousParticipationEnabled,
        display_name: "Pseudonymous Participation Enabled",
        unit: MetricUnit::Boolean,
        scale: 0,
        active: true,
    },
    FormulaSpec {
        metric_key: "landlord_dependency_risk_level",
        version: 1,
        formula: FormulaId::LandlordDependencyRiskLevel,
        display_name: "Landlord Dependency Risk Level",
        unit: MetricUnit::RiskLevel,
        scale: 0,
        active: true,
    },
    FormulaSpec {
        metric_key: "fossil_energy_displacement_estimate",
        version: 1,
        formula: FormulaId::FossilEnergyDisplacementEstimate,
        display_name: "Fossil Energy Displacement Estimate",
        unit: MetricUnit::TonnesCo2Equivalent,
        scale: 6,
        active: true,
    },
    FormulaSpec {
        metric_key: "organic_readiness_score",
        version: 1,
        formula: FormulaId::OrganicReadinessScore,
        display_name: "Organic Readiness Score",
        unit: MetricUnit::Score0To100,
        scale: 2,
        active: true,
    },
    FormulaSpec {
        metric_key: "wallet_retention",
        version: 1,
        formula: FormulaId::WalletRetention,
        display_name: "Wallet Retention",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
];

pub fn formula_spec(metric_key: &str, version: u32) -> Option<&'static FormulaSpec> {
    FORMULA_SPECS
        .iter()
        .find(|spec| spec.metric_key == metric_key && spec.version == version)
}

pub fn formula_version(spec: &FormulaSpec) -> FormulaVersion {
    FormulaVersion {
        metric_key: spec.metric_key.to_owned(),
        version: spec.version,
    }
}

pub fn compute(
    metric_key: &str,
    version: u32,
    input: MetricInput,
    computed_at_ns: u64,
) -> Result<ComputationRun, MetricError> {
    let spec = formula_spec(metric_key, version).ok_or_else(|| MetricError::UnknownFormula {
        metric_key: metric_key.to_owned(),
        version,
    })?;
    if !spec.active {
        return Err(MetricError::InactiveFormula {
            metric_key: metric_key.to_owned(),
            version,
        });
    }
    input.validate()?;
    if input.formula_id() != spec.formula {
        return Err(MetricError::FormulaMismatch {
            expected: spec.formula,
            actual: input.formula_id(),
        });
    }

    let input_digest = input.input_digest(spec)?;
    let value = match &input.payload {
        MetricInputPayload::LossRate(loss) => Some(compute_loss_rate(loss)?),
        MetricInputPayload::FirstTimeThroughYield(fty) => compute_first_time_through(fty)?,
        MetricInputPayload::SoilCarbonDelta(soil) => Some(compute_soil_carbon_delta(soil)?),
        MetricInputPayload::GovernedLeadTime(lead) => compute_governed_lead_time(lead)?,
        MetricInputPayload::ReworkRate(rework) => compute_rework_rate(rework)?,
        MetricInputPayload::BioBatchYield(batch) => Some(compute_bio_batch_yield(batch)?),
        MetricInputPayload::BioInputProvenanceRate(rate) => Some(compute_ratio_percent(
            rate.verified_count,
            rate.total_count,
        )?),
        MetricInputPayload::BioLacInputShare(rate) => {
            Some(compute_ratio_percent(rate.lac_count, rate.total_count)?)
        }
        MetricInputPayload::BioQualityTestPassRate(rate) => {
            Some(compute_ratio_percent(rate.pass_count, rate.total_count)?)
        }
        MetricInputPayload::BioRecipeReuseCount(count) => {
            Some(compute_nonnegative_count(count.recipe_batch_count)?)
        }
        MetricInputPayload::BioDistributionRecipientCount(count) => {
            Some(compute_nonnegative_count(count.distinct_recipient_count)?)
        }
        MetricInputPayload::GrantDependency(rate) => Some(compute_ratio_percent(
            rate.grants_received,
            rate.total_inflows,
        )?),
        MetricInputPayload::ReinvestmentRate(rate) => Some(compute_ratio_percent(
            rate.reinvestment_value,
            rate.eligible_value_flowed,
        )?),
        MetricInputPayload::PublicGoodsAllocation(rate) => Some(compute_ratio_percent(
            rate.public_goods_allocation,
            rate.eligible_revenue,
        )?),
        MetricInputPayload::SustainabilityRunway(runway) => {
            Some(compute_sustainability_runway_months(runway)?)
        }
        MetricInputPayload::RiskMitigationCoverage(rate) => Some(compute_ratio_percent(
            rate.mitigated_material_risks,
            rate.material_risks,
        )?),
        MetricInputPayload::ForecastMae(input) => Some(compute_forecast_mae(input)?),
        MetricInputPayload::ForecastAccuracy(input) => Some(compute_forecast_accuracy(input)?),
        MetricInputPayload::FarmLaunchCost(input) => Some(compute_farm_launch_cost_usd(input)?),
        MetricInputPayload::CostPerPlannedFarm(input) => {
            Some(compute_cost_per_planned_farm_usd(input)?)
        }
        MetricInputPayload::ProjectedRoi(input) => Some(compute_projected_roi_pct(input)?),
        MetricInputPayload::CostPerBeneficiary(input) => {
            Some(compute_cost_per_beneficiary_usd(input)?)
        }
        MetricInputPayload::CostPerHectareRestored(input) => {
            Some(compute_cost_per_hectare_restored_usd(input)?)
        }
        MetricInputPayload::DownsideRunway(input) => Some(compute_downside_runway_months(input)?),
        MetricInputPayload::AdoptionBarrierResolution(input) => {
            Some(compute_adoption_barrier_resolution_pct(input)?)
        }
        MetricInputPayload::OpenSourceArtifactReuse(input) => {
            Some(compute_open_source_artifact_reuse_count(input)?)
        }
        MetricInputPayload::TrainingImprovement(input) => {
            Some(compute_training_improvement_pct(input)?)
        }
        MetricInputPayload::RevenuePerAcre(input) => Some(compute_revenue_per_acre_usd(input)?),
        MetricInputPayload::CapitalEfficiency(input) => {
            Some(compute_capital_efficiency_usd_per_output(input)?)
        }
        MetricInputPayload::RegenerativeCostSavings(input) => {
            Some(compute_regenerative_cost_savings_pct(input)?)
        }
        MetricInputPayload::PracticePayback(input) => Some(compute_practice_payback_months(input)?),
        MetricInputPayload::GovernanceDecisionLatency(input) => {
            Some(compute_governance_decision_latency_days(input)?)
        }
        MetricInputPayload::CapitalLeverage(input) => Some(compute_capital_leverage_ratio(input)?),
        MetricInputPayload::ObjectiveCompletion(input) => {
            Some(compute_objective_completion_pct(input)?)
        }
        MetricInputPayload::NeedsResolution(input) => Some(compute_needs_resolution_rate(input)?),
        MetricInputPayload::GrantFunding(input) => Some(compute_grant_funding_rate(input)?),
        MetricInputPayload::NetworkSpeciesDiversity(input) => {
            Some(compute_network_species_diversity(input)?)
        }
        MetricInputPayload::EmergencyResponseTime(input) => {
            Some(compute_emergency_response_time_days(input)?)
        }
        MetricInputPayload::DemandCoverage(input) => Some(compute_demand_coverage_pct(input)?),
        MetricInputPayload::MarketPenetration(input) => {
            Some(compute_market_penetration_pct(input)?)
        }
        MetricInputPayload::DemandSupplyGap(input) => {
            Some(compute_demand_supply_gap_tonnes(input)?)
        }
        MetricInputPayload::BuyerRetention(input) => Some(compute_buyer_retention_rate(input)?),
        MetricInputPayload::LocalLanguageReporting(input) => {
            Some(compute_local_language_reporting_coverage(input)?)
        }
        MetricInputPayload::TrainingAccessHours(input) => {
            Some(compute_training_access_hours(input)?)
        }
        MetricInputPayload::CulturalCapitalActivity(input) => {
            Some(compute_cultural_capital_activity_count(input)?)
        }
        MetricInputPayload::AntiCapturePolicyCount(input) => {
            Some(compute_anti_capture_policy_count(input)?)
        }
        MetricInputPayload::FederationProtocolCount(input) => {
            Some(compute_federation_protocol_count(input)?)
        }
        MetricInputPayload::MutualAidSupportCount(input) => {
            Some(compute_mutual_aid_support_count(input)?)
        }
        MetricInputPayload::RedistributionMechanismCount(input) => {
            Some(compute_redistribution_mechanism_count(input)?)
        }
        MetricInputPayload::ParticipatorySignalExperimentCount(input) => {
            Some(compute_participatory_signal_experiment_count(input)?)
        }
        MetricInputPayload::CommonsRedistribution(input) => {
            Some(compute_commons_redistribution_pct(input)?)
        }
        MetricInputPayload::OperatorOrCommunityAllocation(input) => {
            Some(compute_operator_or_community_allocation_pct(input)?)
        }
        MetricInputPayload::OperatorTimeReclaimed(input) => {
            Some(compute_operator_time_reclaimed_hours(input)?)
        }
        MetricInputPayload::FieldReportingBurdenReduction(input) => {
            Some(compute_field_reporting_burden_reduction_pct(input)?)
        }
        MetricInputPayload::AlignedCapitalShare(input) => {
            Some(compute_aligned_capital_share_pct(input)?)
        }
        MetricInputPayload::ExtractiveCapitalRiskCount(input) => {
            Some(compute_extractive_capital_risk_count(input)?)
        }
        MetricInputPayload::GovernanceRepresentationCoverage(input) => {
            Some(compute_governance_representation_coverage_pct(input)?)
        }
        MetricInputPayload::LandStewardshipCommitmentCount(input) => {
            Some(compute_land_stewardship_commitment_count(input)?)
        }
        MetricInputPayload::EbfAirQuality(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "ebf air quality score",
        )?),
        MetricInputPayload::EbfWaterManagement(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "ebf water management score",
        )?),
        MetricInputPayload::EbfSoilHealth(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "ebf soil health score",
        )?),
        MetricInputPayload::EbfBiodiversity(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "ebf biodiversity score",
        )?),
        MetricInputPayload::EbfCarbonSequestration(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "ebf carbon sequestration score",
        )?),
        MetricInputPayload::EbfEquityCommunity(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "ebf equity community score",
        )?),
        MetricInputPayload::EbfImplementationQuality(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "ebf implementation quality score",
        )?),
        MetricInputPayload::EbfOverall(input) => Some(compute_score_0_to_10(
            input.overall_score_tenths,
            "ebf overall score",
        )?),
        MetricInputPayload::BenefitDistributionTransparency(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "benefit distribution transparency",
        )?),
        MetricInputPayload::CommunityTrustSignal(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "community trust signal",
        )?),
        MetricInputPayload::OperatorCapabilityScore(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "operator capability score",
        )?),
        MetricInputPayload::WorkerSafetySignal(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "worker safety signal",
        )?),
        MetricInputPayload::ScalingReadinessScore(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "scaling readiness score",
        )?),
        MetricInputPayload::CapitalProviderUtilityScore(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "capital provider utility score",
        )?),
        MetricInputPayload::GnhAlignmentScore(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "gnh alignment score",
        )?),
        MetricInputPayload::CulturalPreservationActivityCount(input) => Some(
            compute_nonnegative_count(input.published_cultural_preservation_plan_count)?,
        ),
        MetricInputPayload::LocalLanguageAccessCoverage(input) => Some(compute_ratio_percent(
            input.local_language_accessible_workflows,
            input.target_workflows,
        )?),
        MetricInputPayload::RenewableEnergyShare(input) => Some(compute_ratio_percent(
            input.renewable_kwh,
            input.total_energy_kwh,
        )?),
        MetricInputPayload::VulnerableGroupAccessCoverage(input) => Some(compute_ratio_percent(
            input.addressed_access_barriers,
            input.identified_access_barriers,
        )?),
        MetricInputPayload::FoundationalWellbeingScore(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "foundational wellbeing score",
        )?),
        MetricInputPayload::PeaceAndSafetySignal(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "peace and safety signal",
        )?),
        MetricInputPayload::TreeSurvivalRate(input) => Some(compute_ratio_percent(
            input.trees_surviving_count,
            input.trees_planted_count,
        )?),
        MetricInputPayload::CommunityGovernanceParticipation(input) => Some(compute_ratio_percent(
            input.represented_groups,
            input.target_groups,
        )?),
        MetricInputPayload::AdaptiveStewardshipActionCompletion(input) => Some(
            compute_ratio_percent(input.completed_corrective_actions, input.corrective_actions)?,
        ),
        MetricInputPayload::ReplicationReadinessScore(input) => Some(compute_score_0_to_10(
            input.normalized_score_tenths,
            "replication readiness score",
        )?),
        MetricInputPayload::HectaresRestored(input) => {
            Some(i64::try_from(input.hectares_restored_scaled).map_err(|_| MetricError::Overflow)?)
        }
        MetricInputPayload::EcologicalInteractionCount(input) => Some(compute_nonnegative_count(
            input.published_ecological_interaction_count,
        )?),
        MetricInputPayload::TrophicBalance(input) => Some(compute_trophic_balance_index(
            input.mutualism_count,
            input.competition_count,
        )?),
        MetricInputPayload::EnergyFlowEfficiency(input) => {
            Some(compute_energy_flow_efficiency_pct(
                input.total_conversion_efficiency_pct_hundredths,
                input.measurement_count,
            )?)
        }
        MetricInputPayload::PopulationStability(input) => Some(compute_population_stability_index(
            input.population_stddev_scaled,
            input.population_mean_scaled,
        )?),
        MetricInputPayload::PestOutbreakProbability(input) => {
            Some(compute_average_percent_hundredths(
                input.total_outbreak_probability_pct_hundredths,
                input.observation_count,
                "pest outbreak probability observation count must be positive",
                "pest outbreak probability percentage must be between 0 and 100",
            )?)
        }
        MetricInputPayload::BiocontrolEffectiveness(input) => {
            Some(compute_average_percent_hundredths(
                input.total_pest_reduction_pct_hundredths,
                input.release_count,
                "biocontrol effectiveness release count must be positive",
                "biocontrol effectiveness percentage must be between 0 and 100",
            )?)
        }
        MetricInputPayload::LaborEfficiency(input) => Some(compute_labor_efficiency_kg_per_hour(
            input.total_harvest_kg_hundredths,
            input.total_labor_hours_hundredths,
        )?),
        MetricInputPayload::ResourceIntensity(input) => Some(compute_resource_intensity_index(
            input.total_energy_kwh_scaled,
            input.total_water_liters_scaled,
            input.total_harvest_kg_scaled,
        )?),
        MetricInputPayload::YieldDelta(input) => Some(compute_yield_delta_kg(
            input.actual_yield_kg_scaled,
            input.expected_yield_kg_scaled,
        )?),
        MetricInputPayload::SpeciesRichness(input) => Some(compute_species_richness_per_hectare(
            input.distinct_species_count,
            input.total_plot_area_hectares_scaled,
        )?),
        MetricInputPayload::RainfallIrrigationDelta(input) => {
            Some(compute_rainfall_irrigation_delta_mm(
                input.rainfall_mm_hundredths,
                input.irrigation_mm_hundredths,
            )?)
        }
        MetricInputPayload::LeafLitterRate(input) => Some(compute_leaf_litter_rate_kg_per_day(
            input.total_litter_rate_kg_per_day_scaled,
            input.measurement_count,
        )?),
        MetricInputPayload::FeedConversionRatio(input) => Some(compute_feed_conversion_ratio(
            input.total_feed_kg_scaled,
            input.total_weight_gain_kg_scaled,
        )?),
        MetricInputPayload::DecompositionRate(input) => {
            Some(compute_decomposition_rate_pct_per_day(
                input.total_daily_rate_pct_hundredths,
                input.measurement_count,
            )?)
        }
        MetricInputPayload::PredationRate(input) => Some(compute_predation_rate_per_day(
            input.total_predation_count,
            input.distinct_observation_date_count,
        )?),
        MetricInputPayload::TokenRewardsPerEpoch(input) => Some(compute_token_rewards_per_epoch(
            input.total_token_amount_scaled,
        )?),
        MetricInputPayload::RewardCalibrationScore(input) => Some(
            compute_reward_calibration_score(input.published_calibration_score_scaled)?,
        ),
        MetricInputPayload::OrganicInputCompliance(input) => {
            Some(compute_organic_input_compliance_pct(
                input.organic_certified_input_count,
                input.total_input_count,
            )?)
        }
        MetricInputPayload::TreeDensity(input) => Some(compute_tree_density_per_hectare(
            input.alive_tree_count,
            input.total_plot_area_hectares_scaled,
        )?),
        MetricInputPayload::DiscountRate(input) => Some(compute_discount_rate_pct(
            input.configured_discount_rate_pct_scaled,
        )?),
        MetricInputPayload::WaterUseEfficiency(input) => Some(compute_water_use_efficiency_kg_m3(
            input.total_harvest_kg_scaled,
            input.total_water_m3_scaled,
        )?),
        MetricInputPayload::EnergyUseEfficiency(input) => {
            Some(compute_energy_use_efficiency_kg_kwh(
                input.total_harvest_kg_scaled,
                input.total_energy_kwh_scaled,
            )?)
        }
        MetricInputPayload::FertilizerUseEfficiency(input) => {
            Some(compute_fertilizer_use_efficiency_kg_kg(
                input.total_harvest_kg_scaled,
                input.total_fertilizer_kg_scaled,
            )?)
        }
        MetricInputPayload::PesticideIntensity(input) => Some(compute_pesticide_intensity_kg_ha(
            input.total_pesticide_kg_scaled,
            input.total_area_hectares_scaled,
        )?),
        MetricInputPayload::NutrientUseEfficiency(input) => {
            Some(compute_nutrient_use_efficiency_pct(
                input.nutrient_removal_kg_scaled,
                input.nutrient_input_kg_scaled,
            )?)
        }
        MetricInputPayload::BiologicalControl(input) => Some(compute_biological_control_pct(
            input.biological_intervention_count,
            input.total_intervention_count,
        )?),
        MetricInputPayload::ChemicalUseReduction(input) => {
            Some(compute_chemical_use_reduction_pct(
                input.previous_period_pesticide_kg_scaled,
                input.current_period_pesticide_kg_scaled,
            )?)
        }
        MetricInputPayload::BuyerPipeline(input) => Some(compute_buyer_pipeline_value(
            input.total_pipeline_value_cents,
        )?),
        MetricInputPayload::DemandSeasonality(input) => Some(compute_demand_seasonality_index(
            input.max_monthly_average_scaled,
            input.min_monthly_average_scaled,
        )?),
        MetricInputPayload::BuyerDiversification(input) => Some(
            compute_buyer_diversification_score(input.sum_squared_revenue_shares_scaled)?,
        ),
        MetricInputPayload::AllocatedSharedCost(input) => Some(compute_allocated_shared_cost(
            input.total_allocated_shared_cost_cents,
        )?),
        MetricInputPayload::BaselineAssetValue(input) => Some(input.baseline_asset_value_cents),
        MetricInputPayload::BaselineCashFlow(input) => Some(input.baseline_cash_flow_cents),
        MetricInputPayload::BaselineCost(input) => Some(input.baseline_cost_cents),
        MetricInputPayload::BaselineRevenue(input) => Some(input.baseline_revenue_cents),
        MetricInputPayload::CropNoi(input) => Some(compute_crop_noi(
            input.net_crop_revenue_cents,
            input.direct_crop_cost_cents,
            input.allocated_shared_cost_cents,
        )?),
        MetricInputPayload::CropRevenue(input) => {
            Some(compute_crop_revenue(input.total_crop_revenue_cents)?)
        }
        MetricInputPayload::DirectCropCost(input) => Some(compute_direct_crop_cost(
            input.total_direct_crop_cost_cents,
        )?),
        MetricInputPayload::NetCropRevenue(input) => Some(compute_net_crop_revenue(
            input.gross_revenue_cents,
            input.returns_discount_cents,
        )?),
        MetricInputPayload::ValueFlowed(input) => {
            Some(compute_value_flowed(input.total_value_flowed_cents)?)
        }
        MetricInputPayload::DigitalLego(input) => Some(compute_digital_lego_usage(
            input.distinct_verified_protocol_count,
        )?),
        MetricInputPayload::BiodiversityDelta(input) => Some(compute_biodiversity_delta(
            input.after_species_count,
            input.baseline_species_count,
        )?),
        MetricInputPayload::AttestationCoverage(input) => Some(compute_attestation_coverage(
            input.published_claim_count,
            input.eligible_claim_count,
        )?),
        MetricInputPayload::OperatingMargin(input) => Some(compute_operating_margin_pct(
            input.crop_noi_cents,
            input.net_crop_revenue_cents,
        )?),
        MetricInputPayload::Npv(input) => Some(compute_npv_usd(
            &input.cash_flow_series_cents,
            input.discount_rate_pct_scaled,
        )?),
        MetricInputPayload::Irr(input) => Some(compute_irr_pct(&input.cash_flow_series_cents)?),
        MetricInputPayload::ModifiedIrr(input) => Some(compute_modified_irr_pct(
            &input.cash_flow_series_cents,
            input.finance_rate_pct_scaled,
            input.reinvestment_rate_pct_scaled,
        )?),
        MetricInputPayload::SoilCarbonDeltaTHa(input) => Some(compute_soil_carbon_delta_t_ha(
            input.latest_soil_carbon_t_ha_scaled,
            input.baseline_soil_carbon_t_ha_scaled,
        )?),
        MetricInputPayload::SpeciesDiversityDelta(input) => Some(compute_species_diversity_delta(
            input.latest_species_count,
            input.baseline_species_count,
        )?),
        MetricInputPayload::LandProductivity(input) => Some(compute_land_productivity_usd_ha(
            input.total_revenue_cents,
            input.total_area_hectares_scaled,
        )?),
        MetricInputPayload::IpmCompliance(input) => Some(compute_ipm_compliance_score(
            input.scouting_frequency_score_scaled,
            input.threshold_adherence_score_scaled,
            input.intervention_ladder_score_scaled,
            input.record_keeping_score_scaled,
        )?),
        MetricInputPayload::CommunityVeto(input) => {
            Some(compute_boolean_flag(input.community_veto_enabled)?)
        }
        MetricInputPayload::PseudonymousParticipation(input) => Some(compute_boolean_flag(
            input.pseudonymous_participation_enabled,
        )?),
        MetricInputPayload::LandlordDependencyRisk(input) => Some(
            compute_landlord_dependency_risk_level(input.risk_level_code)?,
        ),
        MetricInputPayload::FossilEnergyDisplacement(input) => {
            Some(compute_fossil_energy_displacement_estimate(
                input.renewable_kwh_scaled,
                input.fossil_emission_factor_kg_per_kwh_scaled,
            )?)
        }
        MetricInputPayload::OrganicReadiness(input) => {
            Some(compute_organic_readiness_score(input.overall_score_scaled)?)
        }
        MetricInputPayload::WalletRetention(input) => Some(compute_wallet_retention(
            input.retained_wallets,
            input.prior_wallets,
        )?),
    };

    let metric_value = MetricValue {
        metric_key: spec.metric_key.to_owned(),
        formula_version: spec.version,
        value,
        unit: spec.unit,
        scale: spec.scale,
        input_digest,
        source_records: input.source_records.clone(),
        computed_at_ns,
    };
    Ok(ComputationRun {
        input,
        value: metric_value,
    })
}

fn compute_soil_carbon_delta(
    input: &crate::model::SoilCarbonDeltaInput,
) -> Result<i64, MetricError> {
    input
        .after_scaled
        .checked_sub(input.baseline_scaled)
        .ok_or(MetricError::Overflow)
}

fn compute_loss_rate(input: &LossRateInput) -> Result<i64, MetricError> {
    if input.gross_harvest == 0 {
        return Ok(0);
    }
    let loss = input
        .gross_harvest
        .checked_sub(input.net_harvest)
        .ok_or_else(|| {
            MetricError::InvalidInput("net harvest cannot exceed gross harvest".to_owned())
        })?;
    let scaled = div_round_half_even(
        u128::from(loss)
            .checked_mul(PERCENT_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(input.gross_harvest),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_first_time_through(
    input: &FirstTimeThroughYieldInput,
) -> Result<Option<i64>, MetricError> {
    if input.published == 0 {
        return Ok(None);
    }
    let scaled = div_round_half_even(
        u128::from(input.published_without_rejection)
            .checked_mul(PERCENT_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(input.published),
    )?;
    Ok(Some(
        i64::try_from(scaled).map_err(|_| MetricError::Overflow)?,
    ))
}

fn compute_governed_lead_time(input: &GovernedLeadTimeInput) -> Result<Option<i64>, MetricError> {
    if input.published_count == 0 {
        return Ok(None);
    }
    let numerator = u128::from(input.total_elapsed_seconds)
        .checked_mul(LEAD_TIME_SCALE_FACTOR)
        .ok_or(MetricError::Overflow)?;
    let denominator = u128::from(input.published_count)
        .checked_mul(u128::from(SECONDS_PER_DAY))
        .ok_or(MetricError::Overflow)?;
    let scaled = div_round_half_even(numerator, denominator)?;
    Ok(Some(
        i64::try_from(scaled).map_err(|_| MetricError::Overflow)?,
    ))
}

fn compute_rework_rate(input: &ReworkRateInput) -> Result<Option<i64>, MetricError> {
    if input.published == 0 {
        return Ok(None);
    }
    let scaled = div_round_half_even(
        u128::from(input.published_with_rejection)
            .checked_mul(PERCENT_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(input.published),
    )?;
    Ok(Some(
        i64::try_from(scaled).map_err(|_| MetricError::Overflow)?,
    ))
}

fn compute_ratio_percent(numerator: u64, denominator: u64) -> Result<i64, MetricError> {
    let scaled = div_round_half_even(
        u128::from(numerator)
            .checked_mul(PERCENT_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(denominator),
    )?;
    let value = i64::try_from(scaled).map_err(|_| MetricError::Overflow)?;
    if value > 10_000 {
        return Err(MetricError::InvalidInput(
            "percentage metric must be between 0 and 100".to_owned(),
        ));
    }
    Ok(value)
}

fn compute_bio_batch_yield(input: &BioBatchYieldInput) -> Result<i64, MetricError> {
    let scaled = div_round_half_even(
        u128::from(input.output_kg_hundredths)
            .checked_mul(PERCENT_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(input.input_kg_hundredths),
    )?;
    let value = i64::try_from(scaled).map_err(|_| MetricError::Overflow)?;
    if value > 20_000 {
        return Err(MetricError::InvalidInput(
            "bio batch yield must be between 0 and 200 percent".to_owned(),
        ));
    }
    Ok(value)
}

fn compute_nonnegative_count(count: u64) -> Result<i64, MetricError> {
    i64::try_from(count).map_err(|_| MetricError::Overflow)
}

fn compute_sustainability_runway_months(
    input: &SustainabilityRunwayMonthsInput,
) -> Result<i64, MetricError> {
    let scaled = div_round_half_even(
        u128::from(input.running_balance_cents)
            .checked_mul(MONTHS_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(input.monthly_net_burn_cents),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_forecast_mae(input: &ForecastMaeInput) -> Result<i64, MetricError> {
    let scaled = div_round_half_even(
        u128::from(input.absolute_error_total_scaled),
        u128::from(input.sample_count),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_forecast_accuracy(input: &ForecastAccuracyPctInput) -> Result<i64, MetricError> {
    let max_total = u128::from(input.sample_count)
        .checked_mul(1_000_000)
        .ok_or(MetricError::Overflow)?;
    let numerator = max_total
        .checked_sub(u128::from(input.percentage_error_total_scaled))
        .ok_or_else(|| {
            MetricError::InvalidInput(
                "forecast accuracy average percentage error cannot exceed 100 percent".to_owned(),
            )
        })?;
    let denominator = u128::from(input.sample_count)
        .checked_mul(100)
        .ok_or(MetricError::Overflow)?;
    let scaled = div_round_half_even(numerator, denominator)?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_farm_launch_cost_usd(input: &FarmLaunchCostUsdInput) -> Result<i64, MetricError> {
    i64::try_from(input.total_launch_cost_cents).map_err(|_| MetricError::Overflow)
}

fn compute_cost_per_planned_farm_usd(
    input: &CostPerPlannedFarmUsdInput,
) -> Result<i64, MetricError> {
    let scaled = div_round_half_even(
        u128::from(input.total_launch_cost_cents),
        u128::from(input.planned_farm_count),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_projected_roi_pct(input: &ProjectedRoiPctInput) -> Result<i64, MetricError> {
    let numerator = u128::from(input.projected_annual_noi_cents.unsigned_abs());
    let scaled = div_round_half_even(
        numerator
            .checked_mul(ROI_PERCENT_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(input.total_launch_cost_cents),
    )?;
    let signed_magnitude = i128::try_from(scaled).map_err(|_| MetricError::Overflow)?;
    let signed = if input.projected_annual_noi_cents < 0 {
        signed_magnitude
            .checked_neg()
            .ok_or(MetricError::Overflow)?
    } else {
        signed_magnitude
    };
    i64::try_from(signed).map_err(|_| MetricError::Overflow)
}

fn compute_cost_per_beneficiary_usd(
    input: &CostPerBeneficiaryUsdInput,
) -> Result<i64, MetricError> {
    let scaled = div_round_half_even(
        u128::from(input.total_launch_cost_cents),
        u128::from(input.expected_beneficiary_count),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_cost_per_hectare_restored_usd(
    input: &CostPerHectareRestoredUsdInput,
) -> Result<i64, MetricError> {
    let scaled = div_round_half_even(
        u128::from(input.total_launch_cost_cents)
            .checked_mul(PLANNED_HECTARES_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(input.planned_hectares_scaled),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_downside_runway_months(input: &DownsideRunwayMonthsInput) -> Result<i64, MetricError> {
    i64::try_from(input.downside_runway_months_scaled).map_err(|_| MetricError::Overflow)
}

fn compute_adoption_barrier_resolution_pct(
    input: &AdoptionBarrierResolutionPctInput,
) -> Result<i64, MetricError> {
    let numerator = input
        .resolved_barrier_count
        .checked_add(input.mitigating_barrier_count)
        .ok_or(MetricError::Overflow)?;
    compute_ratio_percent(numerator, input.total_barrier_count)
}

fn compute_open_source_artifact_reuse_count(
    input: &OpenSourceArtifactReuseCountInput,
) -> Result<i64, MetricError> {
    compute_nonnegative_count(input.reuse_count)
}

fn compute_training_improvement_pct(
    input: &TrainingImprovementPctInput,
) -> Result<i64, MetricError> {
    let pre = i128::from(input.pre_score_total_hundredths);
    let post = i128::from(input.post_score_total_hundredths);
    let difference = post.checked_sub(pre).ok_or(MetricError::Overflow)?;
    let scaled = div_round_half_even(
        difference
            .unsigned_abs()
            .checked_mul(PERCENT_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(input.pre_score_total_hundredths),
    )?;
    let magnitude = i128::try_from(scaled).map_err(|_| MetricError::Overflow)?;
    let value = if difference < 0 {
        magnitude.checked_neg().ok_or(MetricError::Overflow)?
    } else {
        magnitude
    };
    if value < i128::from(TRAINING_IMPROVEMENT_MIN_SCALED)
        || value > i128::from(TRAINING_IMPROVEMENT_MAX_SCALED)
    {
        return Err(MetricError::InvalidInput(
            "training improvement percentage must be between -100 and 500 percent".to_owned(),
        ));
    }
    i64::try_from(value).map_err(|_| MetricError::Overflow)
}

fn compute_revenue_per_acre_usd(input: &RevenuePerAcreUsdInput) -> Result<i64, MetricError> {
    let numerator = u128::from(input.total_revenue_cents)
        .checked_mul(REVENUE_PER_ACRE_NUMERATOR_FACTOR)
        .ok_or(MetricError::Overflow)?;
    let denominator = u128::from(input.total_area_hectares_scaled)
        .checked_mul(HECTARES_TO_ACRES_NUMERATOR)
        .ok_or(MetricError::Overflow)?;
    let scaled = div_round_half_even(numerator, denominator)?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn signed_scaled_ratio(
    numerator: i128,
    denominator: u128,
    factor: u128,
) -> Result<i128, MetricError> {
    let scaled = div_round_half_even(
        numerator
            .unsigned_abs()
            .checked_mul(factor)
            .ok_or(MetricError::Overflow)?,
        denominator,
    )?;
    let magnitude = i128::try_from(scaled).map_err(|_| MetricError::Overflow)?;
    if numerator < 0 {
        magnitude.checked_neg().ok_or(MetricError::Overflow)
    } else {
        Ok(magnitude)
    }
}

fn compute_capital_efficiency_usd_per_output(
    input: &CapitalEfficiencyUsdPerOutputInput,
) -> Result<i64, MetricError> {
    let scaled = div_round_half_even(
        u128::from(input.gross_output_value_cents)
            .checked_mul(RATIO_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(input.capital_deployed_cents),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_capital_leverage_ratio(input: &CapitalLeverageRatioInput) -> Result<i64, MetricError> {
    let total_value = input
        .gross_output_value_cents
        .checked_add(input.public_goods_value_cents)
        .ok_or(MetricError::Overflow)?;
    let scaled = div_round_half_even(
        u128::from(total_value)
            .checked_mul(RATIO_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(input.capital_deployed_cents),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_regenerative_cost_savings_pct(
    input: &RegenerativeCostSavingsPctInput,
) -> Result<i64, MetricError> {
    let baseline = i128::from(input.baseline_cost_cents);
    let observed = i128::from(input.observed_cost_cents);
    let difference = baseline
        .checked_sub(observed)
        .ok_or(MetricError::Overflow)?;
    let value = signed_scaled_ratio(
        difference,
        u128::from(input.baseline_cost_cents),
        PERCENT_SCALE_FACTOR,
    )?;
    if value < i128::from(REGENERATIVE_COST_SAVINGS_MIN_SCALED)
        || value > i128::from(REGENERATIVE_COST_SAVINGS_MAX_SCALED)
    {
        return Err(MetricError::InvalidInput(
            "regenerative cost savings percentage must be between -100 and 100 percent".to_owned(),
        ));
    }
    i64::try_from(value).map_err(|_| MetricError::Overflow)
}

fn compute_practice_payback_months(input: &PracticePaybackMonthsInput) -> Result<i64, MetricError> {
    let scaled = div_round_half_even(
        u128::from(input.implementation_cost_cents)
            .checked_mul(MONTHS_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(input.monthly_savings_or_incremental_value_cents),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_governance_decision_latency_days(
    input: &GovernanceDecisionLatencyDaysInput,
) -> Result<i64, MetricError> {
    let numerator = u128::from(input.total_elapsed_seconds)
        .checked_mul(LEAD_TIME_SCALE_FACTOR)
        .ok_or(MetricError::Overflow)?;
    let denominator = u128::from(input.decision_count)
        .checked_mul(u128::from(SECONDS_PER_DAY))
        .ok_or(MetricError::Overflow)?;
    let scaled = div_round_half_even(numerator, denominator)?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_objective_completion_pct(
    input: &ObjectiveCompletionPctInput,
) -> Result<i64, MetricError> {
    let scaled = div_round_half_even(
        u128::from(input.progress_pct_total_hundredths),
        u128::from(input.objective_count),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_needs_resolution_rate(input: &NeedsResolutionRateInput) -> Result<i64, MetricError> {
    compute_ratio_percent(input.resolved_need_count, input.total_need_count)
}

fn compute_grant_funding_rate(input: &GrantFundingRateInput) -> Result<i64, MetricError> {
    compute_ratio_percent(
        input.funded_application_count,
        input.total_application_count,
    )
}

fn compute_network_species_diversity(
    input: &NetworkSpeciesDiversityInput,
) -> Result<i64, MetricError> {
    compute_nonnegative_count(input.distinct_species_count)
}

fn compute_emergency_response_time_days(
    input: &EmergencyResponseTimeDaysInput,
) -> Result<i64, MetricError> {
    let scaled = div_round_half_even(
        u128::from(input.total_response_days)
            .checked_mul(LEAD_TIME_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(input.resolved_incident_count),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_demand_coverage_pct(input: &DemandCoveragePctInput) -> Result<i64, MetricError> {
    compute_ratio_percent(
        input.confirmed_demand_tonnes_scaled,
        input.projected_production_tonnes_scaled,
    )
}

fn compute_market_penetration_pct(input: &MarketPenetrationPctInput) -> Result<i64, MetricError> {
    compute_ratio_percent(input.achieved_revenue_cents, input.som_value_cents)
}

fn compute_demand_supply_gap_tonnes(
    input: &DemandSupplyGapTonnesInput,
) -> Result<i64, MetricError> {
    let total = i128::from(input.total_demand_tonnes_scaled);
    let projected = i128::from(input.projected_production_tonnes_scaled);
    let difference = total.checked_sub(projected).ok_or(MetricError::Overflow)?;
    i64::try_from(difference).map_err(|_| MetricError::Overflow)
}

fn compute_buyer_retention_rate(input: &BuyerRetentionRateInput) -> Result<i64, MetricError> {
    compute_ratio_percent(
        input.buyers_active_both_periods,
        input.buyers_active_prior_period,
    )
}

fn compute_local_language_reporting_coverage(
    input: &LocalLanguageReportingCoverageInput,
) -> Result<i64, MetricError> {
    compute_ratio_percent(
        input.local_language_summaries_delivered,
        input.expected_operator_summaries,
    )
}

fn compute_training_access_hours(input: &TrainingAccessHoursInput) -> Result<i64, MetricError> {
    i64::try_from(input.total_training_hours_hundredths).map_err(|_| MetricError::Overflow)
}

fn compute_cultural_capital_activity_count(
    input: &CulturalCapitalActivityCountInput,
) -> Result<i64, MetricError> {
    compute_nonnegative_count(input.published_cultural_context_record_count)
}

fn compute_anti_capture_policy_count(
    input: &AntiCapturePolicyCountInput,
) -> Result<i64, MetricError> {
    compute_nonnegative_count(input.published_anti_capture_policy_count)
}

fn compute_federation_protocol_count(
    input: &FederationProtocolCountInput,
) -> Result<i64, MetricError> {
    compute_nonnegative_count(input.published_federation_protocol_count)
}

fn compute_mutual_aid_support_count(
    input: &MutualAidSupportCountInput,
) -> Result<i64, MetricError> {
    compute_nonnegative_count(input.public_mutual_aid_commitment_count)
}

fn compute_redistribution_mechanism_count(
    input: &RedistributionMechanismCountInput,
) -> Result<i64, MetricError> {
    compute_nonnegative_count(input.published_redistribution_mechanism_count)
}

fn compute_participatory_signal_experiment_count(
    input: &ParticipatorySignalExperimentCountInput,
) -> Result<i64, MetricError> {
    compute_nonnegative_count(input.published_participatory_signal_experiment_count)
}

fn compute_commons_redistribution_pct(
    input: &CommonsRedistributionPctInput,
) -> Result<i64, MetricError> {
    if input.commons_allocation_pct_hundredths > 10_000 {
        return Err(MetricError::InvalidInput(
            "commons redistribution percentage must be between 0 and 100".to_owned(),
        ));
    }
    i64::try_from(input.commons_allocation_pct_hundredths).map_err(|_| MetricError::Overflow)
}

fn compute_operator_or_community_allocation_pct(
    input: &OperatorOrCommunityAllocationPctInput,
) -> Result<i64, MetricError> {
    let total = input
        .operator_allocation_pct_hundredths
        .checked_add(input.local_cooperative_allocation_pct_hundredths)
        .ok_or(MetricError::Overflow)?;
    if total > 10_000 {
        return Err(MetricError::InvalidInput(
            "operator or community allocation percentage must be between 0 and 100".to_owned(),
        ));
    }
    i64::try_from(total).map_err(|_| MetricError::Overflow)
}

fn compute_operator_time_reclaimed_hours(
    input: &OperatorTimeReclaimedHoursInput,
) -> Result<i64, MetricError> {
    let difference = input
        .baseline_hours_scaled
        .checked_sub(input.observed_hours_scaled)
        .ok_or_else(|| {
            MetricError::InvalidInput("observed hours cannot exceed baseline hours".to_owned())
        })?;
    i64::try_from(difference).map_err(|_| MetricError::Overflow)
}

fn compute_field_reporting_burden_reduction_pct(
    input: &FieldReportingBurdenReductionPctInput,
) -> Result<i64, MetricError> {
    let baseline = i128::from(input.baseline_hours_scaled);
    let observed = i128::from(input.observed_hours_scaled);
    let difference = baseline
        .checked_sub(observed)
        .ok_or(MetricError::Overflow)?;
    let value = signed_scaled_ratio(
        difference,
        u128::from(input.baseline_hours_scaled),
        ROI_PERCENT_SCALE_FACTOR,
    )?;
    if value < i128::from(FIELD_REPORTING_BURDEN_MIN_SCALED)
        || value > i128::from(FIELD_REPORTING_BURDEN_MAX_SCALED)
    {
        return Err(MetricError::InvalidInput(
            "field reporting burden reduction percentage must be between -100 and 100".to_owned(),
        ));
    }
    i64::try_from(value).map_err(|_| MetricError::Overflow)
}

fn compute_aligned_capital_share_pct(
    input: &AlignedCapitalSharePctInput,
) -> Result<i64, MetricError> {
    compute_ratio_percent(
        input.aligned_or_conditional_assessment_count,
        input.total_assessment_count,
    )
}

fn compute_extractive_capital_risk_count(
    input: &ExtractiveCapitalRiskCountInput,
) -> Result<i64, MetricError> {
    compute_nonnegative_count(input.published_extractive_capital_risk_count)
}

fn compute_governance_representation_coverage_pct(
    input: &GovernanceRepresentationCoveragePctInput,
) -> Result<i64, MetricError> {
    compute_ratio_percent(input.represented_group_count, input.target_group_count)
}

fn compute_land_stewardship_commitment_count(
    input: &LandStewardshipCommitmentCountInput,
) -> Result<i64, MetricError> {
    compute_nonnegative_count(input.published_land_stewardship_commitment_count)
}

fn compute_score_0_to_10(value: u64, label: &str) -> Result<i64, MetricError> {
    if value > SCORE_0_TO_10_MAX_TENTHS {
        return Err(MetricError::InvalidInput(format!(
            "{label} must be between 0 and 10"
        )));
    }
    i64::try_from(value).map_err(|_| MetricError::Overflow)
}

fn compute_average_percent_hundredths(
    total_hundredths: u64,
    count: u64,
    zero_message: &'static str,
    range_message: &'static str,
) -> Result<i64, MetricError> {
    if count == 0 {
        return Err(MetricError::InvalidInput(zero_message.to_owned()));
    }
    let scaled = div_round_half_even(u128::from(total_hundredths), u128::from(count))?;
    let value = i64::try_from(scaled).map_err(|_| MetricError::Overflow)?;
    if value > 10_000 {
        return Err(MetricError::InvalidInput(range_message.to_owned()));
    }
    Ok(value)
}

fn compute_labor_efficiency_kg_per_hour(
    total_harvest_kg_hundredths: u64,
    total_labor_hours_hundredths: u64,
) -> Result<i64, MetricError> {
    if total_labor_hours_hundredths == 0 {
        return Err(MetricError::InvalidInput(
            "labor efficiency labor hours must be positive".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(total_harvest_kg_hundredths)
            .checked_mul(RATIO_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(total_labor_hours_hundredths),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_resource_intensity_index(
    total_energy_kwh_scaled: u64,
    total_water_liters_scaled: u64,
    total_harvest_kg_scaled: u64,
) -> Result<i64, MetricError> {
    if total_harvest_kg_scaled == 0 {
        return Err(MetricError::InvalidInput(
            "resource intensity harvest quantity must be positive".to_owned(),
        ));
    }
    let energy_term = u128::from(total_energy_kwh_scaled)
        .checked_mul(1_000)
        .ok_or(MetricError::Overflow)?;
    let combined = energy_term
        .checked_add(u128::from(total_water_liters_scaled))
        .ok_or(MetricError::Overflow)?;
    let numerator = combined.checked_mul(10).ok_or(MetricError::Overflow)?;
    let scaled = div_round_half_even(numerator, u128::from(total_harvest_kg_scaled))?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_trophic_balance_index(
    mutualism_count: u64,
    competition_count: u64,
) -> Result<i64, MetricError> {
    let total = mutualism_count
        .checked_add(competition_count)
        .ok_or(MetricError::Overflow)?;
    if total == 0 {
        return Err(MetricError::InvalidInput(
            "trophic balance total interaction count must be positive".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(mutualism_count)
            .checked_mul(RATIO_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(total),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_energy_flow_efficiency_pct(
    total_conversion_efficiency_pct_hundredths: u64,
    measurement_count: u64,
) -> Result<i64, MetricError> {
    if measurement_count == 0 {
        return Err(MetricError::InvalidInput(
            "energy flow efficiency measurement count must be positive".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(total_conversion_efficiency_pct_hundredths),
        u128::from(measurement_count),
    )?;
    let value = i64::try_from(scaled).map_err(|_| MetricError::Overflow)?;
    if value > 10_000 {
        return Err(MetricError::InvalidInput(
            "energy flow efficiency percentage must be between 0 and 100".to_owned(),
        ));
    }
    Ok(value)
}

fn compute_population_stability_index(
    population_stddev_scaled: u64,
    population_mean_scaled: u64,
) -> Result<i64, MetricError> {
    if population_mean_scaled == 0 {
        return Err(MetricError::InvalidInput(
            "population stability mean population must be positive".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(population_stddev_scaled)
            .checked_mul(RATIO_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(population_mean_scaled),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_yield_delta_kg(
    actual_yield_kg_scaled: u64,
    expected_yield_kg_scaled: u64,
) -> Result<i64, MetricError> {
    let actual = i64::try_from(actual_yield_kg_scaled).map_err(|_| MetricError::Overflow)?;
    let expected = i64::try_from(expected_yield_kg_scaled).map_err(|_| MetricError::Overflow)?;
    actual.checked_sub(expected).ok_or(MetricError::Overflow)
}

fn compute_species_richness_per_hectare(
    distinct_species_count: u64,
    total_plot_area_hectares_scaled: u64,
) -> Result<i64, MetricError> {
    if total_plot_area_hectares_scaled == 0 {
        return Err(MetricError::InvalidInput(
            "species richness plot area must be positive".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(distinct_species_count)
            .checked_mul(1_000_000)
            .ok_or(MetricError::Overflow)?,
        u128::from(total_plot_area_hectares_scaled),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_rainfall_irrigation_delta_mm(
    rainfall_mm_hundredths: u64,
    irrigation_mm_hundredths: u64,
) -> Result<i64, MetricError> {
    let rainfall = i64::try_from(rainfall_mm_hundredths).map_err(|_| MetricError::Overflow)?;
    let irrigation = i64::try_from(irrigation_mm_hundredths).map_err(|_| MetricError::Overflow)?;
    rainfall
        .checked_sub(irrigation)
        .ok_or(MetricError::Overflow)
}

fn compute_leaf_litter_rate_kg_per_day(
    total_litter_rate_kg_per_day_scaled: u64,
    measurement_count: u64,
) -> Result<i64, MetricError> {
    if measurement_count == 0 {
        return Err(MetricError::InvalidInput(
            "leaf litter measurement count must be positive".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(total_litter_rate_kg_per_day_scaled),
        u128::from(measurement_count),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_feed_conversion_ratio(
    total_feed_kg_scaled: u64,
    total_weight_gain_kg_scaled: u64,
) -> Result<i64, MetricError> {
    if total_weight_gain_kg_scaled == 0 {
        return Err(MetricError::InvalidInput(
            "feed conversion weight gain must be positive".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(total_feed_kg_scaled)
            .checked_mul(RATIO_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(total_weight_gain_kg_scaled),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_decomposition_rate_pct_per_day(
    total_daily_rate_pct_hundredths: u64,
    measurement_count: u64,
) -> Result<i64, MetricError> {
    if measurement_count == 0 {
        return Err(MetricError::InvalidInput(
            "decomposition rate measurement count must be positive".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(total_daily_rate_pct_hundredths),
        u128::from(measurement_count),
    )?;
    let value = i64::try_from(scaled).map_err(|_| MetricError::Overflow)?;
    if value > 10_000 {
        return Err(MetricError::InvalidInput(
            "decomposition rate percentage must be between 0 and 100".to_owned(),
        ));
    }
    Ok(value)
}

fn compute_predation_rate_per_day(
    total_predation_count: u64,
    distinct_observation_date_count: u64,
) -> Result<i64, MetricError> {
    if distinct_observation_date_count == 0 {
        return Err(MetricError::InvalidInput(
            "predation rate observation date count must be positive".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(total_predation_count)
            .checked_mul(RATIO_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(distinct_observation_date_count),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_token_rewards_per_epoch(total_token_amount_scaled: u64) -> Result<i64, MetricError> {
    i64::try_from(total_token_amount_scaled).map_err(|_| MetricError::Overflow)
}

fn compute_reward_calibration_score(
    published_calibration_score_scaled: u64,
) -> Result<i64, MetricError> {
    if published_calibration_score_scaled > 10_000 {
        return Err(MetricError::InvalidInput(
            "reward calibration score must be between 0 and 1".to_owned(),
        ));
    }
    i64::try_from(published_calibration_score_scaled).map_err(|_| MetricError::Overflow)
}

fn compute_organic_input_compliance_pct(
    organic_certified_input_count: u64,
    total_input_count: u64,
) -> Result<i64, MetricError> {
    if total_input_count == 0 {
        return Err(MetricError::InvalidInput(
            "organic input compliance total input count must be positive".to_owned(),
        ));
    }
    if organic_certified_input_count > total_input_count {
        return Err(MetricError::InvalidInput(
            "organic input compliance organic input count cannot exceed total input count"
                .to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(organic_certified_input_count)
            .checked_mul(10_000)
            .ok_or(MetricError::Overflow)?,
        u128::from(total_input_count),
    )?;
    let value = i64::try_from(scaled).map_err(|_| MetricError::Overflow)?;
    if value > 10_000 {
        return Err(MetricError::InvalidInput(
            "organic input compliance percentage must be between 0 and 100".to_owned(),
        ));
    }
    Ok(value)
}

fn compute_tree_density_per_hectare(
    alive_tree_count: u64,
    total_plot_area_hectares_scaled: u64,
) -> Result<i64, MetricError> {
    if total_plot_area_hectares_scaled == 0 {
        return Err(MetricError::InvalidInput(
            "tree density plot area must be positive".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(alive_tree_count)
            .checked_mul(1_000_000)
            .ok_or(MetricError::Overflow)?,
        u128::from(total_plot_area_hectares_scaled),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_discount_rate_pct(configured_discount_rate_pct_scaled: u64) -> Result<i64, MetricError> {
    if configured_discount_rate_pct_scaled == 0 || configured_discount_rate_pct_scaled > 500_000 {
        return Err(MetricError::InvalidInput(
            "discount rate percentage must be greater than 0 and at most 50".to_owned(),
        ));
    }
    i64::try_from(configured_discount_rate_pct_scaled).map_err(|_| MetricError::Overflow)
}

fn compute_water_use_efficiency_kg_m3(
    total_harvest_kg_scaled: u64,
    total_water_m3_scaled: u64,
) -> Result<i64, MetricError> {
    if total_water_m3_scaled == 0 {
        return Err(MetricError::InvalidInput(
            "water use efficiency water volume must be positive".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(total_harvest_kg_scaled)
            .checked_mul(RATIO_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(total_water_m3_scaled),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_energy_use_efficiency_kg_kwh(
    total_harvest_kg_scaled: u64,
    total_energy_kwh_scaled: u64,
) -> Result<i64, MetricError> {
    if total_energy_kwh_scaled == 0 {
        return Err(MetricError::InvalidInput(
            "energy use efficiency energy consumption must be positive".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(total_harvest_kg_scaled)
            .checked_mul(RATIO_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(total_energy_kwh_scaled),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_fertilizer_use_efficiency_kg_kg(
    total_harvest_kg_scaled: u64,
    total_fertilizer_kg_scaled: u64,
) -> Result<i64, MetricError> {
    if total_fertilizer_kg_scaled == 0 {
        return Err(MetricError::InvalidInput(
            "fertilizer use efficiency fertilizer quantity must be positive".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(total_harvest_kg_scaled)
            .checked_mul(RATIO_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(total_fertilizer_kg_scaled),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_pesticide_intensity_kg_ha(
    total_pesticide_kg_scaled: u64,
    total_area_hectares_scaled: u64,
) -> Result<i64, MetricError> {
    if total_area_hectares_scaled == 0 {
        return Err(MetricError::InvalidInput(
            "pesticide intensity area must be positive".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(total_pesticide_kg_scaled)
            .checked_mul(RATIO_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(total_area_hectares_scaled),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_nutrient_use_efficiency_pct(
    nutrient_removal_kg_scaled: u64,
    nutrient_input_kg_scaled: u64,
) -> Result<i64, MetricError> {
    if nutrient_input_kg_scaled == 0 {
        return Err(MetricError::InvalidInput(
            "nutrient use efficiency nutrient input must be positive".to_owned(),
        ));
    }
    if nutrient_removal_kg_scaled > nutrient_input_kg_scaled {
        return Err(MetricError::InvalidInput(
            "nutrient use efficiency nutrient removal cannot exceed nutrient input".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(nutrient_removal_kg_scaled)
            .checked_mul(10_000)
            .ok_or(MetricError::Overflow)?,
        u128::from(nutrient_input_kg_scaled),
    )?;
    let value = i64::try_from(scaled).map_err(|_| MetricError::Overflow)?;
    if value > 10_000 {
        return Err(MetricError::InvalidInput(
            "nutrient use efficiency percentage must be between 0 and 100".to_owned(),
        ));
    }
    Ok(value)
}

fn compute_biological_control_pct(
    biological_intervention_count: u64,
    total_intervention_count: u64,
) -> Result<i64, MetricError> {
    if total_intervention_count == 0 {
        return Err(MetricError::InvalidInput(
            "biological control total intervention count must be positive".to_owned(),
        ));
    }
    if biological_intervention_count > total_intervention_count {
        return Err(MetricError::InvalidInput(
            "biological control intervention count cannot exceed total intervention count"
                .to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(biological_intervention_count)
            .checked_mul(10_000)
            .ok_or(MetricError::Overflow)?,
        u128::from(total_intervention_count),
    )?;
    let value = i64::try_from(scaled).map_err(|_| MetricError::Overflow)?;
    if value > 10_000 {
        return Err(MetricError::InvalidInput(
            "biological control percentage must be between 0 and 100".to_owned(),
        ));
    }
    Ok(value)
}

fn compute_chemical_use_reduction_pct(
    previous_period_pesticide_kg_scaled: u64,
    current_period_pesticide_kg_scaled: u64,
) -> Result<i64, MetricError> {
    if previous_period_pesticide_kg_scaled == 0 {
        return Err(MetricError::InvalidInput(
            "chemical use reduction previous period quantity must be positive".to_owned(),
        ));
    }
    let previous = i128::from(previous_period_pesticide_kg_scaled);
    let current = i128::from(current_period_pesticide_kg_scaled);
    let difference = previous.checked_sub(current).ok_or(MetricError::Overflow)?;
    let numerator = difference
        .checked_mul(10_000)
        .ok_or(MetricError::Overflow)?;
    let scaled = div_round_half_even_signed(numerator, previous)?;
    if !(-10_000..=10_000).contains(&scaled) {
        return Err(MetricError::InvalidInput(
            "chemical use reduction percentage must be between -100 and 100".to_owned(),
        ));
    }
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_buyer_pipeline_value(total_pipeline_value_cents: u64) -> Result<i64, MetricError> {
    i64::try_from(total_pipeline_value_cents).map_err(|_| MetricError::Overflow)
}

fn compute_demand_seasonality_index(
    max_monthly_average_scaled: u64,
    min_monthly_average_scaled: u64,
) -> Result<i64, MetricError> {
    if min_monthly_average_scaled == 0 {
        return Err(MetricError::InvalidInput(
            "demand seasonality minimum monthly average must be positive".to_owned(),
        ));
    }
    if max_monthly_average_scaled < min_monthly_average_scaled {
        return Err(MetricError::InvalidInput(
            "demand seasonality maximum monthly average cannot be less than minimum monthly average"
                .to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(max_monthly_average_scaled)
            .checked_mul(RATIO_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(min_monthly_average_scaled),
    )?;
    let value = i64::try_from(scaled).map_err(|_| MetricError::Overflow)?;
    if value < 10_000 {
        return Err(MetricError::InvalidInput(
            "demand seasonality index must be at least 1".to_owned(),
        ));
    }
    Ok(value)
}

fn compute_buyer_diversification_score(
    sum_squared_revenue_shares_scaled: u64,
) -> Result<i64, MetricError> {
    if sum_squared_revenue_shares_scaled > 10_000 {
        return Err(MetricError::InvalidInput(
            "buyer diversification sum of squared shares must be at most 1".to_owned(),
        ));
    }
    i64::try_from(10_000 - sum_squared_revenue_shares_scaled).map_err(|_| MetricError::Overflow)
}

fn compute_allocated_shared_cost(
    total_allocated_shared_cost_cents: u64,
) -> Result<i64, MetricError> {
    i64::try_from(total_allocated_shared_cost_cents).map_err(|_| MetricError::Overflow)
}

fn compute_crop_revenue(total_crop_revenue_cents: u64) -> Result<i64, MetricError> {
    i64::try_from(total_crop_revenue_cents).map_err(|_| MetricError::Overflow)
}

fn compute_direct_crop_cost(total_direct_crop_cost_cents: u64) -> Result<i64, MetricError> {
    i64::try_from(total_direct_crop_cost_cents).map_err(|_| MetricError::Overflow)
}

fn compute_value_flowed(total_value_flowed_cents: u64) -> Result<i64, MetricError> {
    i64::try_from(total_value_flowed_cents).map_err(|_| MetricError::Overflow)
}

fn compute_net_crop_revenue(
    gross_revenue_cents: u64,
    returns_discount_cents: u64,
) -> Result<i64, MetricError> {
    let gross = i128::from(gross_revenue_cents);
    let returns = i128::from(returns_discount_cents);
    let difference = gross.checked_sub(returns).ok_or(MetricError::Overflow)?;
    i64::try_from(difference).map_err(|_| MetricError::Overflow)
}

fn compute_crop_noi(
    net_crop_revenue_cents: i64,
    direct_crop_cost_cents: u64,
    allocated_shared_cost_cents: u64,
) -> Result<i64, MetricError> {
    let net = i128::from(net_crop_revenue_cents);
    let after_direct = net
        .checked_sub(i128::from(direct_crop_cost_cents))
        .ok_or(MetricError::Overflow)?;
    let after_allocated = after_direct
        .checked_sub(i128::from(allocated_shared_cost_cents))
        .ok_or(MetricError::Overflow)?;
    i64::try_from(after_allocated).map_err(|_| MetricError::Overflow)
}

fn compute_digital_lego_usage(distinct_verified_protocol_count: u64) -> Result<i64, MetricError> {
    compute_nonnegative_count(distinct_verified_protocol_count)
}

fn compute_biodiversity_delta(
    after_species_count: u64,
    baseline_species_count: u64,
) -> Result<i64, MetricError> {
    let after = i128::from(after_species_count);
    let baseline = i128::from(baseline_species_count);
    let difference = after.checked_sub(baseline).ok_or(MetricError::Overflow)?;
    i64::try_from(difference).map_err(|_| MetricError::Overflow)
}

fn compute_attestation_coverage(
    published_claim_count: u64,
    eligible_claim_count: u64,
) -> Result<i64, MetricError> {
    if eligible_claim_count == 0 {
        return Err(MetricError::InvalidInput(
            "attestation coverage eligible claim count must be positive".to_owned(),
        ));
    }
    if published_claim_count > eligible_claim_count {
        return Err(MetricError::InvalidInput(
            "attestation coverage published claim count cannot exceed eligible claim count"
                .to_owned(),
        ));
    }
    compute_ratio_percent(published_claim_count, eligible_claim_count)
}

fn compute_operating_margin_pct(
    crop_noi_cents: i64,
    net_crop_revenue_cents: i64,
) -> Result<i64, MetricError> {
    if net_crop_revenue_cents <= 0 {
        return Err(MetricError::InvalidInput(
            "operating margin net crop revenue must be positive".to_owned(),
        ));
    }
    let denominator = u128::try_from(net_crop_revenue_cents).map_err(|_| MetricError::Overflow)?;
    let scaled = signed_scaled_ratio(
        i128::from(crop_noi_cents),
        denominator,
        PERCENT_SCALE_FACTOR,
    )?;
    if !(-10_000..=10_000).contains(&scaled) {
        return Err(MetricError::InvalidInput(
            "operating margin percentage must be between -100 and 100".to_owned(),
        ));
    }
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn bigint_round_half_even_ratio(
    numerator: &BigInt,
    denominator: &BigInt,
) -> Result<i64, MetricError> {
    if denominator <= &BigInt::from(0) {
        return Err(MetricError::InvalidInput(
            "metric denominator must be positive".to_owned(),
        ));
    }
    let negative = numerator.sign() == Sign::Minus;
    let abs_numerator = numerator.abs();
    let mut quotient = &abs_numerator / denominator;
    let remainder = &abs_numerator % denominator;
    let twice_remainder = &remainder * BigInt::from(2);
    match twice_remainder.cmp(denominator) {
        Ordering::Greater => quotient += BigInt::from(1),
        Ordering::Equal => {
            if (&quotient % BigInt::from(2)) != BigInt::from(0) {
                quotient += BigInt::from(1);
            }
        }
        Ordering::Less => {}
    }
    if negative && quotient != BigInt::from(0) {
        quotient = -quotient;
    }
    quotient.to_i64().ok_or(MetricError::Overflow)
}

fn financial_npv_numerator(
    cash_flow_series_cents: &[i64],
    rate_numerator: i64,
    rate_denominator: i64,
) -> Result<(BigInt, BigInt), MetricError> {
    let base = BigInt::from(rate_denominator);
    let denominator_base = BigInt::from(
        rate_denominator
            .checked_add(rate_numerator)
            .ok_or(MetricError::Overflow)?,
    );
    if denominator_base <= BigInt::from(0) {
        return Err(MetricError::InvalidInput(
            "financial rate must be greater than -100 percent".to_owned(),
        ));
    }
    let period_count = cash_flow_series_cents.len();
    let mut numerator = BigInt::from(0);
    for (period, &cash_flow) in cash_flow_series_cents.iter().enumerate() {
        let mut term = BigInt::from(cash_flow) * base.pow(period as u32);
        term *= denominator_base.pow((period_count - 1 - period) as u32);
        numerator += term;
    }
    let denominator = denominator_base.pow((period_count - 1) as u32);
    Ok((numerator, denominator))
}

fn financial_npv_sign(
    cash_flow_series_cents: &[i64],
    rate_numerator: i64,
    rate_denominator: i64,
) -> Result<Sign, MetricError> {
    let (numerator, _) =
        financial_npv_numerator(cash_flow_series_cents, rate_numerator, rate_denominator)?;
    Ok(numerator.sign())
}

fn compute_npv_usd(
    cash_flow_series_cents: &[i64],
    discount_rate_pct_scaled: u64,
) -> Result<i64, MetricError> {
    let rate_scaled = i64::try_from(discount_rate_pct_scaled).map_err(|_| MetricError::Overflow)?;
    let (numerator, denominator) =
        financial_npv_numerator(cash_flow_series_cents, rate_scaled, FINANCIAL_RATE_SCALE)?;
    bigint_round_half_even_ratio(&numerator, &denominator)
}

fn compute_irr_pct(cash_flow_series_cents: &[i64]) -> Result<i64, MetricError> {
    let sign_at = |rate_scaled: i64| {
        financial_npv_sign(cash_flow_series_cents, rate_scaled, FINANCIAL_RATE_SCALE)
    };
    let low_sign = sign_at(FINANCIAL_RATE_MIN_SCALED)?;
    if low_sign == Sign::Minus {
        return Err(MetricError::InvalidInput(
            "internal rate of return root is below supported range".to_owned(),
        ));
    }
    if low_sign == Sign::NoSign {
        return Ok(FINANCIAL_RATE_MIN_SCALED);
    }
    let high_sign = sign_at(FINANCIAL_RATE_MAX_SCALED)?;
    if high_sign == Sign::Plus {
        return Err(MetricError::InvalidInput(
            "internal rate of return root is above supported range".to_owned(),
        ));
    }
    if high_sign == Sign::NoSign {
        return Ok(FINANCIAL_RATE_MAX_SCALED);
    }
    let mut low = FINANCIAL_RATE_MIN_SCALED;
    let mut high = FINANCIAL_RATE_MAX_SCALED;
    while high - low > 1 {
        let midpoint = low + (high - low) / 2;
        match sign_at(midpoint)? {
            Sign::Plus => low = midpoint,
            Sign::Minus => high = midpoint,
            Sign::NoSign => return Ok(midpoint),
        }
    }
    let midpoint_numerator = low
        .checked_mul(2)
        .and_then(|value| value.checked_add(1))
        .ok_or(MetricError::Overflow)?;
    let midpoint_denominator = FINANCIAL_RATE_SCALE
        .checked_mul(2)
        .ok_or(MetricError::Overflow)?;
    match financial_npv_sign(
        cash_flow_series_cents,
        midpoint_numerator,
        midpoint_denominator,
    )? {
        Sign::NoSign => Ok(if low % 2 == 0 { low } else { high }),
        Sign::Plus => Ok(high),
        Sign::Minus => Ok(low),
    }
}

fn mirr_comparison_sign(
    ratio_numerator: &BigInt,
    ratio_denominator: &BigInt,
    period_count: usize,
    rate_numerator: i64,
    rate_denominator: i64,
) -> Result<Sign, MetricError> {
    let base = BigInt::from(rate_denominator);
    let denominator_base = BigInt::from(
        rate_denominator
            .checked_add(rate_numerator)
            .ok_or(MetricError::Overflow)?,
    );
    if denominator_base <= BigInt::from(0) {
        return Err(MetricError::InvalidInput(
            "financial rate must be greater than -100 percent".to_owned(),
        ));
    }
    let lhs = denominator_base.pow(period_count as u32) * ratio_denominator;
    let rhs = ratio_numerator * base.pow(period_count as u32);
    Ok((lhs - rhs).sign())
}

fn compute_modified_irr_pct(
    cash_flow_series_cents: &[i64],
    finance_rate_pct_scaled: u64,
    reinvestment_rate_pct_scaled: u64,
) -> Result<i64, MetricError> {
    let period_count = cash_flow_series_cents.len() - 1;
    let base = BigInt::from(FINANCIAL_RATE_SCALE);
    let finance_rate_scaled =
        i64::try_from(finance_rate_pct_scaled).map_err(|_| MetricError::Overflow)?;
    let reinvestment_rate_scaled =
        i64::try_from(reinvestment_rate_pct_scaled).map_err(|_| MetricError::Overflow)?;
    let finance_denominator = BigInt::from(
        FINANCIAL_RATE_SCALE
            .checked_add(finance_rate_scaled)
            .ok_or(MetricError::Overflow)?,
    );
    let reinvestment_denominator = BigInt::from(
        FINANCIAL_RATE_SCALE
            .checked_add(reinvestment_rate_scaled)
            .ok_or(MetricError::Overflow)?,
    );
    let mut present_value_negatives = BigInt::from(0);
    let mut future_value_positives = BigInt::from(0);
    for (period, &cash_flow) in cash_flow_series_cents.iter().enumerate() {
        if cash_flow < 0 {
            let mut term = BigInt::from(cash_flow) * base.pow(period as u32);
            term *= finance_denominator.pow((period_count - period) as u32);
            present_value_negatives += term;
        } else if cash_flow > 0 {
            let mut term = BigInt::from(cash_flow)
                * reinvestment_denominator.pow((period_count - period) as u32);
            term *= base.pow(period as u32);
            future_value_positives += term;
        }
    }
    if present_value_negatives >= BigInt::from(0) || future_value_positives <= BigInt::from(0) {
        return Err(MetricError::InvalidInput(
            "modified internal rate of return requires at least one negative and one positive cash flow"
                .to_owned(),
        ));
    }
    let ratio_numerator = future_value_positives * finance_denominator.pow(period_count as u32);
    let ratio_denominator = base.pow(period_count as u32) * (-present_value_negatives);
    let sign_at = |rate_scaled: i64| {
        mirr_comparison_sign(
            &ratio_numerator,
            &ratio_denominator,
            period_count,
            rate_scaled,
            FINANCIAL_RATE_SCALE,
        )
    };
    let low_sign = sign_at(FINANCIAL_RATE_MIN_SCALED)?;
    if low_sign == Sign::Plus {
        return Err(MetricError::InvalidInput(
            "modified internal rate of return root is below supported range".to_owned(),
        ));
    }
    if low_sign == Sign::NoSign {
        return Ok(FINANCIAL_RATE_MIN_SCALED);
    }
    let high_sign = sign_at(FINANCIAL_RATE_MAX_SCALED)?;
    if high_sign == Sign::Minus {
        return Err(MetricError::InvalidInput(
            "modified internal rate of return root is above supported range".to_owned(),
        ));
    }
    if high_sign == Sign::NoSign {
        return Ok(FINANCIAL_RATE_MAX_SCALED);
    }
    let mut low = FINANCIAL_RATE_MIN_SCALED;
    let mut high = FINANCIAL_RATE_MAX_SCALED;
    while high - low > 1 {
        let midpoint = low + (high - low) / 2;
        match sign_at(midpoint)? {
            Sign::Minus => low = midpoint,
            Sign::Plus => high = midpoint,
            Sign::NoSign => return Ok(midpoint),
        }
    }
    let midpoint_numerator = low
        .checked_mul(2)
        .and_then(|value| value.checked_add(1))
        .ok_or(MetricError::Overflow)?;
    let midpoint_denominator = FINANCIAL_RATE_SCALE
        .checked_mul(2)
        .ok_or(MetricError::Overflow)?;
    match mirr_comparison_sign(
        &ratio_numerator,
        &ratio_denominator,
        period_count,
        midpoint_numerator,
        midpoint_denominator,
    )? {
        Sign::NoSign => Ok(if low % 2 == 0 { low } else { high }),
        Sign::Plus => Ok(low),
        Sign::Minus => Ok(high),
    }
}

fn compute_soil_carbon_delta_t_ha(
    latest_soil_carbon_t_ha_scaled: i64,
    baseline_soil_carbon_t_ha_scaled: i64,
) -> Result<i64, MetricError> {
    latest_soil_carbon_t_ha_scaled
        .checked_sub(baseline_soil_carbon_t_ha_scaled)
        .ok_or(MetricError::Overflow)
}

fn compute_species_diversity_delta(
    latest_species_count: u64,
    baseline_species_count: u64,
) -> Result<i64, MetricError> {
    let difference = i128::from(latest_species_count)
        .checked_sub(i128::from(baseline_species_count))
        .ok_or(MetricError::Overflow)?;
    let scaled = difference
        .checked_mul(10_000)
        .ok_or(MetricError::Overflow)?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_land_productivity_usd_ha(
    total_revenue_cents: u64,
    total_area_hectares_scaled: u64,
) -> Result<i64, MetricError> {
    if total_area_hectares_scaled == 0 {
        return Err(MetricError::InvalidInput(
            "land productivity area must be positive".to_owned(),
        ));
    }
    let scaled = div_round_half_even(
        u128::from(total_revenue_cents)
            .checked_mul(PLANNED_HECTARES_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(total_area_hectares_scaled),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_ipm_compliance_score(
    scouting_frequency_score_scaled: u64,
    threshold_adherence_score_scaled: u64,
    intervention_ladder_score_scaled: u64,
    record_keeping_score_scaled: u64,
) -> Result<i64, MetricError> {
    for score in [
        scouting_frequency_score_scaled,
        threshold_adherence_score_scaled,
        intervention_ladder_score_scaled,
        record_keeping_score_scaled,
    ] {
        if score > 10_000 {
            return Err(MetricError::InvalidInput(
                "ipm compliance component scores must be between 0 and 100".to_owned(),
            ));
        }
    }
    let total = u128::from(scouting_frequency_score_scaled)
        .checked_add(u128::from(threshold_adherence_score_scaled))
        .and_then(|value| value.checked_add(u128::from(intervention_ladder_score_scaled)))
        .and_then(|value| value.checked_add(u128::from(record_keeping_score_scaled)))
        .ok_or(MetricError::Overflow)?;
    let scaled = div_round_half_even(total, 4)?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_boolean_flag(value: u64) -> Result<i64, MetricError> {
    if value > 1 {
        return Err(MetricError::InvalidInput(
            "boolean metric flag must be 0 or 1".to_owned(),
        ));
    }
    i64::try_from(value).map_err(|_| MetricError::Overflow)
}

fn compute_landlord_dependency_risk_level(risk_level_code: u64) -> Result<i64, MetricError> {
    if risk_level_code > 4 {
        return Err(MetricError::InvalidInput(
            "landlord dependency risk code must be between 0 and 4".to_owned(),
        ));
    }
    i64::try_from(risk_level_code).map_err(|_| MetricError::Overflow)
}

fn compute_fossil_energy_displacement_estimate(
    renewable_kwh_scaled: u64,
    fossil_emission_factor_kg_per_kwh_scaled: u64,
) -> Result<i64, MetricError> {
    let product = u128::from(renewable_kwh_scaled)
        .checked_mul(u128::from(fossil_emission_factor_kg_per_kwh_scaled))
        .ok_or(MetricError::Overflow)?;
    let scaled = div_round_half_even(product, 10_000_000)?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_organic_readiness_score(overall_score_scaled: u64) -> Result<i64, MetricError> {
    if overall_score_scaled > 10_000 {
        return Err(MetricError::InvalidInput(
            "organic readiness score must be between 0 and 100".to_owned(),
        ));
    }
    i64::try_from(overall_score_scaled).map_err(|_| MetricError::Overflow)
}

fn compute_wallet_retention(retained_wallets: u64, prior_wallets: u64) -> Result<i64, MetricError> {
    compute_ratio_percent(retained_wallets, prior_wallets)
}

/// Divide two non-negative integers and round the exact rational to the
/// nearest integer, with ties going to the even integer.
fn div_round_half_even_signed(numerator: i128, denominator: i128) -> Result<i128, MetricError> {
    if denominator <= 0 {
        return Err(MetricError::InvalidInput(
            "metric denominator must be positive".to_owned(),
        ));
    }
    let negative = numerator < 0;
    let magnitude = numerator.unsigned_abs();
    let rounded = div_round_half_even(
        magnitude,
        u128::try_from(denominator).map_err(|_| MetricError::Overflow)?,
    )?;
    let rounded_i128 = i128::try_from(rounded).map_err(|_| MetricError::Overflow)?;
    Ok(if negative {
        -rounded_i128
    } else {
        rounded_i128
    })
}

fn div_round_half_even(numerator: u128, denominator: u128) -> Result<u128, MetricError> {
    if denominator == 0 {
        return Err(MetricError::InvalidInput(
            "metric denominator must be positive".to_owned(),
        ));
    }
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    let twice_remainder = remainder.checked_mul(2).ok_or(MetricError::Overflow)?;
    let round_up =
        twice_remainder > denominator || (twice_remainder == denominator && quotient % 2 == 1);
    quotient
        .checked_add(u128::from(round_up))
        .ok_or(MetricError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        FirstTimeThroughYieldInput, LossRateInput, SourceRecordRef, MAX_SOURCE_RECORDS,
    };

    fn loss_input(gross_harvest: u64, net_harvest: u64) -> MetricInput {
        MetricInput {
            payload: MetricInputPayload::LossRate(LossRateInput {
                gross_harvest,
                net_harvest,
            }),
            source_records: Vec::new(),
        }
    }

    fn fty_input(published: u64, published_without_rejection: u64) -> MetricInput {
        MetricInput {
            payload: MetricInputPayload::FirstTimeThroughYield(FirstTimeThroughYieldInput {
                published,
                published_without_rejection,
            }),
            source_records: Vec::new(),
        }
    }

    #[test]
    fn the_registry_is_closed_and_versioned() {
        assert_eq!(FORMULA_SPECS.len(), 141);
        assert!(formula_spec("loss_rate_pct", 1).is_some());
        assert!(formula_spec("first_time_through_yield_pct", 1).is_some());
        assert!(formula_spec("soil_carbon_delta", 1).is_some());
        assert!(formula_spec("governed_lead_time_days", 1).is_some());
        assert!(formula_spec("rework_rate_pct", 1).is_some());
        assert!(formula_spec("bio_batch_yield_pct", 1).is_some());
        assert!(formula_spec("bio_input_provenance_rate_pct", 1).is_some());
        assert!(formula_spec("bio_lac_input_share_pct", 1).is_some());
        assert!(formula_spec("bio_quality_test_pass_rate_pct", 1).is_some());
        assert!(formula_spec("bio_recipe_reuse_count", 1).is_some());
        assert!(formula_spec("bio_distribution_recipient_count", 1).is_some());
        assert!(formula_spec("grant_dependency_pct", 1).is_some());
        assert!(formula_spec("reinvestment_rate_pct", 1).is_some());
        assert!(formula_spec("public_goods_allocation_pct", 1).is_some());
        assert!(formula_spec("sustainability_runway_months", 1).is_some());
        assert!(formula_spec("risk_mitigation_coverage_pct", 1).is_some());
        assert!(formula_spec("forecast_mae", 1).is_some());
        assert!(formula_spec("forecast_accuracy_pct", 1).is_some());
        assert!(formula_spec("farm_launch_cost_usd", 1).is_some());
        assert!(formula_spec("cost_per_planned_farm_usd", 1).is_some());
        assert!(formula_spec("projected_roi_pct", 1).is_some());
        assert!(formula_spec("cost_per_beneficiary_usd", 1).is_some());
        assert!(formula_spec("cost_per_hectare_restored_usd", 1).is_some());
        assert!(formula_spec("downside_runway_months", 1).is_some());
        assert!(formula_spec("adoption_barrier_resolution_pct", 1).is_some());
        assert!(formula_spec("open_source_artifact_reuse_count", 1).is_some());
        assert!(formula_spec("training_improvement_pct", 1).is_some());
        assert!(formula_spec("revenue_per_acre_usd", 1).is_some());
        assert!(formula_spec("capital_efficiency_usd_per_output", 1).is_some());
        assert!(formula_spec("regenerative_cost_savings_pct", 1).is_some());
        assert!(formula_spec("practice_payback_months", 1).is_some());
        assert!(formula_spec("governance_decision_latency_days", 1).is_some());
        assert!(formula_spec("capital_leverage_ratio", 1).is_some());
        assert!(formula_spec("objective_completion_pct", 1).is_some());
        assert!(formula_spec("needs_resolution_rate", 1).is_some());
        assert!(formula_spec("grant_funding_rate", 1).is_some());
        assert!(formula_spec("network_species_diversity", 1).is_some());
        assert!(formula_spec("emergency_response_time_days", 1).is_some());
        assert!(formula_spec("demand_coverage_pct", 1).is_some());
        assert!(formula_spec("market_penetration_pct", 1).is_some());
        assert!(formula_spec("demand_supply_gap_tonnes", 1).is_some());
        assert!(formula_spec("buyer_retention_rate", 1).is_some());
        assert!(formula_spec("local_language_reporting_coverage", 1).is_some());
        assert!(formula_spec("training_access_hours", 1).is_some());
        assert!(formula_spec("cultural_capital_activity_count", 1).is_some());
        assert!(formula_spec("anti_capture_policy_count", 1).is_some());
        assert!(formula_spec("federation_protocol_count", 1).is_some());
        assert!(formula_spec("mutual_aid_support_count", 1).is_some());
        assert!(formula_spec("redistribution_mechanism_count", 1).is_some());
        assert!(formula_spec("participatory_signal_experiment_count", 1).is_some());
        assert!(formula_spec("commons_redistribution_pct", 1).is_some());
        assert!(formula_spec("operator_or_community_allocation_pct", 1).is_some());
        assert!(formula_spec("operator_time_reclaimed_hours", 1).is_some());
        assert!(formula_spec("field_reporting_burden_reduction_pct", 1).is_some());
        assert!(formula_spec("aligned_capital_share_pct", 1).is_some());
        assert!(formula_spec("extractive_capital_risk_count", 1).is_some());
        assert!(formula_spec("governance_representation_coverage_pct", 1).is_some());
        assert!(formula_spec("land_stewardship_commitment_count", 1).is_some());
        assert!(formula_spec("ebf_air_quality_score", 1).is_some());
        assert!(formula_spec("ebf_water_management_score", 1).is_some());
        assert!(formula_spec("ebf_soil_health_score", 1).is_some());
        assert!(formula_spec("ebf_biodiversity_score", 1).is_some());
        assert!(formula_spec("ebf_carbon_sequestration_score", 1).is_some());
        assert!(formula_spec("ebf_equity_community_score", 1).is_some());
        assert!(formula_spec("ebf_implementation_quality_score", 1).is_some());
        assert!(formula_spec("ebf_overall_score", 1).is_some());
        assert!(formula_spec("benefit_distribution_transparency", 1).is_some());
        assert!(formula_spec("community_trust_signal", 1).is_some());
        assert!(formula_spec("operator_capability_score", 1).is_some());
        assert!(formula_spec("worker_safety_signal", 1).is_some());
        assert!(formula_spec("scaling_readiness_score", 1).is_some());
        assert!(formula_spec("capital_provider_utility_score", 1).is_some());
        assert!(formula_spec("gnh_alignment_score", 1).is_some());
        assert!(formula_spec("cultural_preservation_activity_count", 1).is_some());
        assert!(formula_spec("local_language_access_coverage_pct", 1).is_some());
        assert!(formula_spec("renewable_energy_share_pct", 1).is_some());
        assert!(formula_spec("vulnerable_group_access_coverage_pct", 1).is_some());
        assert!(formula_spec("foundational_wellbeing_score", 1).is_some());
        assert!(formula_spec("peace_and_safety_signal", 1).is_some());
        assert!(formula_spec("tree_survival_rate_pct", 1).is_some());
        assert!(formula_spec("community_governance_participation_pct", 1).is_some());
        assert!(formula_spec("adaptive_stewardship_action_completion_pct", 1).is_some());
        assert!(formula_spec("replication_readiness_score", 1).is_some());
        assert!(formula_spec("hectares_restored", 1).is_some());
        assert!(formula_spec("ecological_interaction_count", 1).is_some());
        assert!(formula_spec("trophic_balance_index", 1).is_some());
        assert!(formula_spec("energy_flow_efficiency_pct", 1).is_some());
        assert!(formula_spec("population_stability_index", 1).is_some());
        assert!(formula_spec("pest_outbreak_probability", 1).is_some());
        assert!(formula_spec("biocontrol_effectiveness_pct", 1).is_some());
        assert!(formula_spec("labor_efficiency_kg_per_hour", 1).is_some());
        assert!(formula_spec("resource_intensity_index", 1).is_some());
        assert!(formula_spec("yield_delta_kg", 1).is_some());
        assert!(formula_spec("species_richness_per_ha", 1).is_some());
        assert!(formula_spec("rainfall_irrigation_delta_mm", 1).is_some());
        assert!(formula_spec("leaf_litter_rate_kg_per_day", 1).is_some());
        assert!(formula_spec("feed_conversion_ratio", 1).is_some());
        assert!(formula_spec("decomposition_rate_pct_per_day", 1).is_some());
        assert!(formula_spec("predation_rate_per_day", 1).is_some());
        assert!(formula_spec("token_rewards_per_epoch", 1).is_some());
        assert!(formula_spec("reward_calibration_score", 1).is_some());
        assert!(formula_spec("organic_input_compliance_pct", 1).is_some());
        assert!(formula_spec("tree_density_per_ha", 1).is_some());
        assert!(formula_spec("discount_rate_pct", 1).is_some());
        assert!(formula_spec("water_use_efficiency_kg_m3", 1).is_some());
        assert!(formula_spec("energy_use_efficiency_kg_kwh", 1).is_some());
        assert!(formula_spec("fertilizer_use_efficiency_kg_kg", 1).is_some());
        assert!(formula_spec("pesticide_intensity_kg_ha", 1).is_some());
        assert!(formula_spec("nutrient_use_efficiency_pct", 1).is_some());
        assert!(formula_spec("biological_control_pct", 1).is_some());
        assert!(formula_spec("chemical_use_reduction_pct", 1).is_some());
        assert!(formula_spec("buyer_pipeline_value", 1).is_some());
        assert!(formula_spec("demand_seasonality_index", 1).is_some());
        assert!(formula_spec("buyer_diversification_score", 1).is_some());
        assert!(formula_spec("allocated_shared_cost", 1).is_some());
        assert!(formula_spec("baseline_asset_value", 1).is_some());
        assert!(formula_spec("baseline_cash_flow", 1).is_some());
        assert!(formula_spec("baseline_cost", 1).is_some());
        assert!(formula_spec("baseline_revenue", 1).is_some());
        assert!(formula_spec("crop_noi", 1).is_some());
        assert!(formula_spec("crop_revenue", 1).is_some());
        assert!(formula_spec("direct_crop_cost", 1).is_some());
        assert!(formula_spec("net_crop_revenue", 1).is_some());
        assert!(formula_spec("value_flowed", 1).is_some());
        assert!(formula_spec("digital_lego_usage", 1).is_some());
        assert!(formula_spec("biodiversity_delta", 1).is_some());
        assert!(formula_spec("attestation_coverage", 1).is_some());
        assert!(formula_spec("operating_margin_pct", 1).is_some());
        assert!(formula_spec("npv_usd", 1).is_some());
        assert!(formula_spec("irr_pct", 1).is_some());
        assert!(formula_spec("modified_irr_pct", 1).is_some());
        assert!(formula_spec("soil_carbon_delta_t_ha", 1).is_some());
        assert!(formula_spec("species_diversity_delta", 1).is_some());
        assert!(formula_spec("land_productivity_usd_ha", 1).is_some());
        assert!(formula_spec("ipm_compliance_score", 1).is_some());
        assert!(formula_spec("community_veto_enabled", 1).is_some());
        assert!(formula_spec("pseudonymous_participation_enabled", 1).is_some());
        assert!(formula_spec("landlord_dependency_risk_level", 1).is_some());
        assert!(formula_spec("fossil_energy_displacement_estimate", 1).is_some());
        assert!(formula_spec("organic_readiness_score", 1).is_some());
        assert!(formula_spec("wallet_retention", 1).is_some());
        assert!(formula_spec("farm_launch_cost_usd", 2).is_none());
        assert!(formula_spec("economic_social_score", 1).is_none());
        assert!(formula_spec("loss_rate_pct", 2).is_none());
    }

    #[test]
    fn loss_rate_matches_the_python_aggregate_formula() {
        let run = compute("loss_rate_pct", 1, loss_input(1_500, 1_400), 41).unwrap();
        assert_eq!(run.value.value, Some(667));
        assert_eq!(run.value.unit, MetricUnit::Percent);
        assert_eq!(run.value.scale, 2);
        assert_eq!(run.value.computed_at_ns, 41);
        assert_eq!(run.value.metric_key, "loss_rate_pct");
    }

    #[test]
    fn loss_rate_is_zero_for_an_empty_harvest() {
        let run = compute("loss_rate_pct", 1, loss_input(0, 0), 0).unwrap();
        assert_eq!(run.value.value, Some(0));
    }

    #[test]
    fn first_time_through_yield_is_null_without_a_published_population() {
        let run = compute("first_time_through_yield_pct", 1, fty_input(0, 0), 0).unwrap();
        assert_eq!(run.value.value, None);
    }

    #[test]
    fn first_time_through_yield_computes_the_published_ratio() {
        let run = compute("first_time_through_yield_pct", 1, fty_input(10, 7), 0).unwrap();
        assert_eq!(run.value.value, Some(7_000));
    }

    #[test]
    fn exact_halfway_values_round_to_even() {
        // 1/32 * 100 = 3.125 -> 3.12, and 3/32 * 100 = 9.375 -> 9.38.
        assert_eq!(
            compute("loss_rate_pct", 1, loss_input(32, 31), 0)
                .unwrap()
                .value
                .value,
            Some(312)
        );
        assert_eq!(
            compute("loss_rate_pct", 1, loss_input(32, 29), 0)
                .unwrap()
                .value
                .value,
            Some(938)
        );
        assert_eq!(
            compute("first_time_through_yield_pct", 1, fty_input(32, 1), 0,)
                .unwrap()
                .value
                .value,
            Some(312)
        );
        assert_eq!(
            compute("first_time_through_yield_pct", 1, fty_input(32, 3), 0,)
                .unwrap()
                .value
                .value,
            Some(938)
        );
    }

    #[test]
    fn invalid_inputs_and_formula_mismatches_are_refused() {
        assert_eq!(
            compute("loss_rate_pct", 1, loss_input(10, 11), 0),
            Err(MetricError::InvalidInput(
                "net harvest cannot exceed gross harvest".to_owned()
            ))
        );
        assert_eq!(
            compute("first_time_through_yield_pct", 1, fty_input(10, 11), 0,),
            Err(MetricError::InvalidInput(
                "first-time-through count cannot exceed published count".to_owned()
            ))
        );
        assert_eq!(
            compute("loss_rate_pct", 1, fty_input(10, 7), 0),
            Err(MetricError::FormulaMismatch {
                expected: FormulaId::LossRatePct,
                actual: FormulaId::FirstTimeThroughYieldPct,
            })
        );
        assert_eq!(
            compute("loss_rate_pct", 2, loss_input(10, 5), 0),
            Err(MetricError::UnknownFormula {
                metric_key: "loss_rate_pct".to_owned(),
                version: 2,
            })
        );
    }

    #[test]
    fn rounding_matches_an_independent_reference_for_small_rationals() {
        for denominator in 1u128..=64 {
            for numerator in 0..=denominator {
                let scaled_numerator = numerator * PERCENT_SCALE_FACTOR;
                let actual = div_round_half_even(scaled_numerator, denominator).unwrap();
                let expected =
                    ((scaled_numerator as f64) / (denominator as f64)).round_ties_even() as u128;
                assert_eq!(
                    actual, expected,
                    "rounding mismatch for {scaled_numerator}/{denominator}"
                );
            }
        }
    }

    #[test]
    fn arithmetic_overflow_is_an_error_not_a_wrap() {
        assert_eq!(
            div_round_half_even(u128::MAX - 1, u128::MAX),
            Err(MetricError::Overflow)
        );
        // Valid u64 inputs are bounded before they reach the ratio, so the
        // public computation returns 100% rather than wrapping.
        assert_eq!(
            compute("loss_rate_pct", 1, loss_input(u64::MAX, 0), 0)
                .unwrap()
                .value
                .value,
            Some(10_000)
        );
    }

    #[test]
    fn source_records_are_bounded() {
        let mut input = loss_input(10, 5);
        input.source_records = (0..=MAX_SOURCE_RECORDS)
            .map(|index| SourceRecordRef {
                kind: "harvest_event".to_owned(),
                id: format!("id-{index}"),
            })
            .collect();
        assert!(matches!(
            compute("loss_rate_pct", 1, input, 0),
            Err(MetricError::InvalidInput(_))
        ));
    }

    #[test]
    fn digest_is_stable_for_the_same_input_and_changes_with_it() {
        let spec = formula_spec("loss_rate_pct", 1).unwrap();
        let mut first = loss_input(1_000, 750);
        first.source_records.push(SourceRecordRef {
            kind: "harvest_event".to_owned(),
            id: "harvest-1".to_owned(),
        });
        let second = first.clone();
        assert_eq!(
            first.input_digest(spec).unwrap(),
            second.input_digest(spec).unwrap()
        );
        let mut changed = first;
        changed.payload = MetricInputPayload::LossRate(LossRateInput {
            gross_harvest: 1_000,
            net_harvest: 751,
        });
        assert_ne!(
            changed.input_digest(spec).unwrap(),
            second.input_digest(spec).unwrap()
        );
    }

    #[test]
    fn soil_carbon_delta_matches_legacy_formula_and_checked_scaled_parity() {
        use crate::model::{MetricInputPayload, SoilCarbonDeltaInput, SourceRecordRef};

        let make_input = |baseline_scaled, after_scaled| MetricInput {
            payload: MetricInputPayload::SoilCarbonDelta(SoilCarbonDeltaInput {
                baseline_scaled,
                after_scaled,
            }),
            source_records: vec![
                SourceRecordRef {
                    kind: "soil_carbon_measurement".to_owned(),
                    id: "baseline-1".to_owned(),
                },
                SourceRecordRef {
                    kind: "soil_carbon_measurement".to_owned(),
                    id: "after-1".to_owned(),
                },
            ],
        };
        let spec = formula_spec("soil_carbon_delta", 1).unwrap();
        assert_eq!(spec.formula, FormulaId::SoilCarbonDelta);
        assert_eq!(spec.unit, MetricUnit::TonnesPerHectare);
        assert_eq!(spec.scale, 4);
        // Legacy `after.carbon_tonnes_per_ha - baseline.carbon_tonnes_per_ha`;
        // repository NUMERIC(10,4); integer minor units scaled by 10^4.
        let run = compute("soil_carbon_delta", 1, make_input(10_000, 11_250), 99).unwrap();
        let value = run.value;
        assert_eq!(value.value, Some(1_250));
        assert_eq!(value.unit, MetricUnit::TonnesPerHectare);
        assert_eq!(value.scale, 4);
        assert_eq!(value.source_records.len(), 2);
        assert!(value.value.is_some()); // not published/verified here; canister `Draft`, no `verified`.
        let negative = compute("soil_carbon_delta", 1, make_input(12_500, 10_000), 100).unwrap();
        assert_eq!(negative.value.value, Some(-2_500));
        let unchanged = compute("soil_carbon_delta", 1, make_input(5_000, 5_000), 101).unwrap();
        assert_eq!(unchanged.value.value, Some(0));
        // Same conditions + source order stable digest; changed source changes digest; period/consent handled canister.
        let first = make_input(1, 2);
        let digest = first.input_digest(spec).unwrap();
        assert_eq!(digest, first.clone().input_digest(spec).unwrap());
        let mut changed = first.clone();
        changed.source_records[0].id = "baseline-2".into();
        assert_ne!(digest, changed.input_digest(spec).unwrap());
    }

    #[test]
    fn soil_carbon_delta_rejects_overflow_invalid_and_mismatch() {
        use crate::model::{MetricInputPayload, SoilCarbonDeltaInput};
        let soil = |baseline_scaled, after_scaled| MetricInput {
            payload: MetricInputPayload::SoilCarbonDelta(SoilCarbonDeltaInput {
                baseline_scaled,
                after_scaled,
            }),
            source_records: vec![],
        };
        assert_eq!(
            compute("soil_carbon_delta", 1, soil(i64::MIN, 1), 1),
            Err(MetricError::Overflow)
        );
        assert_eq!(
            compute("soil_carbon_delta", 1, soil(0, i64::MAX), 1)
                .unwrap()
                .value
                .value,
            Some(i64::MAX)
        );
        let mismatch = compute("loss_rate_pct", 1, soil(0, 1), 1);
        assert!(matches!(mismatch, Err(MetricError::FormulaMismatch { .. })));
        let unknown = compute("soil_carbon_delta", 99, soil(0, 1), 1);
        assert!(matches!(unknown, Err(MetricError::UnknownFormula { .. })));
    }
    fn lead_time_input(published_count: u64, total_elapsed_seconds: u64) -> MetricInput {
        MetricInput {
            payload: MetricInputPayload::GovernedLeadTime(GovernedLeadTimeInput {
                published_count,
                total_elapsed_seconds,
            }),
            source_records: Vec::new(),
        }
    }

    fn rework_input(published: u64, published_with_rejection: u64) -> MetricInput {
        MetricInput {
            payload: MetricInputPayload::ReworkRate(ReworkRateInput {
                published,
                published_with_rejection,
            }),
            source_records: Vec::new(),
        }
    }

    #[test]
    fn governed_lead_time_uses_confirmed_days_scale_and_null_population() {
        let run = compute("governed_lead_time_days", 1, lead_time_input(2, 172_800), 7)
            .expect("two one-day entities compute");
        assert_eq!(run.value.value, Some(10_000));
        assert_eq!(run.value.unit, MetricUnit::Days);
        assert_eq!(run.value.scale, 4);
        assert_eq!(run.value.metric_key, "governed_lead_time_days");
        assert_eq!(
            compute("governed_lead_time_days", 1, lead_time_input(0, 0), 0)
                .unwrap()
                .value
                .value,
            None
        );
        // 1/32 day = 0.03125 rounds to 0.0312; 3/32 = 0.09375 rounds to 0.0938.
        assert_eq!(
            compute("governed_lead_time_days", 1, lead_time_input(1, 2_700), 0)
                .unwrap()
                .value
                .value,
            Some(312)
        );
        assert_eq!(
            compute("governed_lead_time_days", 1, lead_time_input(1, 8_100), 0)
                .unwrap()
                .value
                .value,
            Some(938)
        );
        assert_eq!(
            compute("governed_lead_time_days", 1, lead_time_input(3, 100_000), 0)
                .unwrap()
                .value
                .value,
            Some(3_858)
        );
        assert_eq!(
            compute("governed_lead_time_days", 1, lead_time_input(0, 1), 0),
            Err(MetricError::InvalidInput(
                "lead time total must be zero without published count".to_owned()
            ))
        );
    }

    #[test]
    fn rework_rate_uses_confirmed_percent_scale_and_null_population() {
        let run = compute("rework_rate_pct", 1, rework_input(10, 3), 11).unwrap();
        assert_eq!(run.value.value, Some(3_000));
        assert_eq!(run.value.unit, MetricUnit::Percent);
        assert_eq!(run.value.scale, 2);
        assert_eq!(
            compute("rework_rate_pct", 1, rework_input(0, 0), 0)
                .unwrap()
                .value
                .value,
            None
        );
        assert_eq!(
            compute("rework_rate_pct", 1, rework_input(32, 1), 0)
                .unwrap()
                .value
                .value,
            Some(312)
        );
        assert_eq!(
            compute("rework_rate_pct", 1, rework_input(32, 3), 0)
                .unwrap()
                .value
                .value,
            Some(938)
        );
        assert_eq!(
            compute("rework_rate_pct", 1, rework_input(5, 5), 0)
                .unwrap()
                .value
                .value,
            Some(10_000)
        );
        assert_eq!(
            compute("rework_rate_pct", 1, rework_input(10, 11), 0),
            Err(MetricError::InvalidInput(
                "rework count cannot exceed published count".to_owned()
            ))
        );
        assert!(matches!(
            compute("governed_lead_time_days", 1, rework_input(10, 3), 0),
            Err(MetricError::FormulaMismatch { .. })
        ));
    }

    #[test]
    fn bio_factory_metrics_validate_bounds_denominators_counts_and_rounding() {
        use crate::model::{
            BioBatchYieldInput, BioDistributionRecipientCountInput, BioInputProvenanceRateInput,
            BioLacInputShareInput, BioQualityTestPassRateInput, BioRecipeReuseCountInput,
        };
        let make = |payload| MetricInput {
            payload,
            source_records: Vec::new(),
        };
        assert_eq!(
            compute(
                "bio_batch_yield_pct",
                1,
                make(MetricInputPayload::BioBatchYield(BioBatchYieldInput {
                    input_kg_hundredths: 1_000,
                    output_kg_hundredths: 1_250,
                })),
                0,
            )
            .unwrap()
            .value
            .value,
            Some(12_500)
        );
        assert_eq!(
            compute(
                "bio_batch_yield_pct",
                1,
                make(MetricInputPayload::BioBatchYield(BioBatchYieldInput {
                    input_kg_hundredths: 32,
                    output_kg_hundredths: 1,
                })),
                0,
            )
            .unwrap()
            .value
            .value,
            Some(312)
        );
        assert_eq!(
            compute(
                "bio_batch_yield_pct",
                1,
                make(MetricInputPayload::BioBatchYield(BioBatchYieldInput {
                    input_kg_hundredths: 32,
                    output_kg_hundredths: 3,
                })),
                0,
            )
            .unwrap()
            .value
            .value,
            Some(938)
        );
        assert!(matches!(
            compute(
                "bio_batch_yield_pct",
                1,
                make(MetricInputPayload::BioBatchYield(BioBatchYieldInput {
                    input_kg_hundredths: 0,
                    output_kg_hundredths: 1,
                })),
                0,
            ),
            Err(MetricError::InvalidInput(_))
        ));
        assert!(matches!(
            compute(
                "bio_batch_yield_pct",
                1,
                make(MetricInputPayload::BioBatchYield(BioBatchYieldInput {
                    input_kg_hundredths: 1,
                    output_kg_hundredths: 3,
                })),
                0,
            ),
            Err(MetricError::InvalidInput(_))
        ));
        let ratio_input = |metric: &str, numerator: u64, total: u64| match metric {
            "bio_input_provenance_rate_pct" => make(MetricInputPayload::BioInputProvenanceRate(
                BioInputProvenanceRateInput {
                    verified_count: numerator,
                    total_count: total,
                },
            )),
            "bio_lac_input_share_pct" => make(MetricInputPayload::BioLacInputShare(
                BioLacInputShareInput {
                    lac_count: numerator,
                    total_count: total,
                },
            )),
            _ => make(MetricInputPayload::BioQualityTestPassRate(
                BioQualityTestPassRateInput {
                    pass_count: numerator,
                    total_count: total,
                },
            )),
        };
        for metric in [
            "bio_input_provenance_rate_pct",
            "bio_lac_input_share_pct",
            "bio_quality_test_pass_rate_pct",
        ] {
            assert_eq!(
                compute(metric, 1, ratio_input(metric, 7, 10), 0)
                    .unwrap()
                    .value
                    .value,
                Some(7_000)
            );
            assert_eq!(
                compute(metric, 1, ratio_input(metric, 3, 32), 0)
                    .unwrap()
                    .value
                    .value,
                Some(938)
            );
            assert!(matches!(
                compute(metric, 1, ratio_input(metric, 0, 0), 0),
                Err(MetricError::InvalidInput(_))
            ));
            assert!(matches!(
                compute(metric, 1, ratio_input(metric, 2, 1), 0),
                Err(MetricError::InvalidInput(_))
            ));
        }
        let count_run = compute(
            "bio_recipe_reuse_count",
            1,
            make(MetricInputPayload::BioRecipeReuseCount(
                BioRecipeReuseCountInput {
                    recipe_batch_count: 4,
                },
            )),
            0,
        )
        .unwrap();
        assert_eq!(count_run.value.value, Some(4));
        assert_eq!(count_run.value.unit, MetricUnit::Count);
        assert_eq!(count_run.value.scale, 0);
        let recipient_run = compute(
            "bio_distribution_recipient_count",
            1,
            make(MetricInputPayload::BioDistributionRecipientCount(
                BioDistributionRecipientCountInput {
                    distinct_recipient_count: 7,
                },
            )),
            0,
        )
        .unwrap();
        assert_eq!(recipient_run.value.value, Some(7));
        assert_eq!(recipient_run.value.unit, MetricUnit::Count);
        assert!(matches!(
            compute(
                "bio_distribution_recipient_count",
                1,
                make(MetricInputPayload::BioDistributionRecipientCount(
                    BioDistributionRecipientCountInput {
                        distinct_recipient_count: u64::MAX,
                    },
                )),
                0,
            ),
            Err(MetricError::Overflow)
        ));
    }

    #[test]
    fn financial_resilience_metrics_validate_boundaries_denominators_and_rounding() {
        use crate::model::{
            GrantDependencyPctInput, PublicGoodsAllocationPctInput, ReinvestmentRatePctInput,
            RiskMitigationCoveragePctInput, SustainabilityRunwayMonthsInput,
        };
        let make = |payload| MetricInput {
            payload,
            source_records: Vec::new(),
        };
        let ratio_input = |metric_key: &str, numerator: u64, denominator: u64| match metric_key {
            "grant_dependency_pct" => make(MetricInputPayload::GrantDependency(
                GrantDependencyPctInput {
                    grants_received: numerator,
                    total_inflows: denominator,
                },
            )),
            "reinvestment_rate_pct" => make(MetricInputPayload::ReinvestmentRate(
                ReinvestmentRatePctInput {
                    reinvestment_value: numerator,
                    eligible_value_flowed: denominator,
                },
            )),
            "public_goods_allocation_pct" => make(MetricInputPayload::PublicGoodsAllocation(
                PublicGoodsAllocationPctInput {
                    public_goods_allocation: numerator,
                    eligible_revenue: denominator,
                },
            )),
            _ => make(MetricInputPayload::RiskMitigationCoverage(
                RiskMitigationCoveragePctInput {
                    mitigated_material_risks: numerator,
                    material_risks: denominator,
                },
            )),
        };
        for metric in [
            "grant_dependency_pct",
            "reinvestment_rate_pct",
            "public_goods_allocation_pct",
            "risk_mitigation_coverage_pct",
        ] {
            let run = compute(metric, 1, ratio_input(metric, 7, 10), 0).unwrap();
            assert_eq!(run.value.value, Some(7_000), "{metric}");
            assert_eq!(run.value.unit, MetricUnit::Percent, "{metric}");
            assert_eq!(run.value.scale, 2, "{metric}");
            assert_eq!(
                compute(metric, 1, ratio_input(metric, 1, 32), 0)
                    .unwrap()
                    .value
                    .value,
                Some(312),
                "{metric}"
            );
            assert_eq!(
                compute(metric, 1, ratio_input(metric, 3, 32), 0)
                    .unwrap()
                    .value
                    .value,
                Some(938),
                "{metric}"
            );
            assert_eq!(
                compute(metric, 1, ratio_input(metric, 3, 3), 0)
                    .unwrap()
                    .value
                    .value,
                Some(10_000),
                "{metric}"
            );
            assert!(matches!(
                compute(metric, 1, ratio_input(metric, 0, 0), 0),
                Err(MetricError::InvalidInput(_))
            ));
            assert!(matches!(
                compute(metric, 1, ratio_input(metric, 2, 1), 0),
                Err(MetricError::InvalidInput(_))
            ));
        }
        let runway = |running_balance_cents, monthly_net_burn_cents| {
            make(MetricInputPayload::SustainabilityRunway(
                SustainabilityRunwayMonthsInput {
                    running_balance_cents,
                    monthly_net_burn_cents,
                },
            ))
        };
        let runway_run = compute(
            "sustainability_runway_months",
            1,
            runway(1_250_000, 100_000),
            0,
        )
        .unwrap();
        assert_eq!(runway_run.value.value, Some(125_000));
        assert_eq!(runway_run.value.unit, MetricUnit::Months);
        assert_eq!(runway_run.value.scale, 4);
        assert_eq!(
            compute("sustainability_runway_months", 1, runway(1, 32), 0)
                .unwrap()
                .value
                .value,
            Some(312)
        );
        assert_eq!(
            compute("sustainability_runway_months", 1, runway(3, 32), 0)
                .unwrap()
                .value
                .value,
            Some(938)
        );
        assert_eq!(
            compute("sustainability_runway_months", 1, runway(1, 3), 0)
                .unwrap()
                .value
                .value,
            Some(3_333)
        );
        assert!(matches!(
            compute("sustainability_runway_months", 1, runway(0, 0), 0),
            Err(MetricError::InvalidInput(_))
        ));
        assert!(matches!(
            compute("sustainability_runway_months", 1, runway(u64::MAX, 1), 0),
            Err(MetricError::Overflow)
        ));
        assert!(matches!(
            compute(
                "sustainability_runway_months",
                1,
                ratio_input("grant_dependency_pct", 1, 1),
                0
            ),
            Err(MetricError::FormulaMismatch { .. })
        ));
    }

    #[test]
    fn model_validation_metrics_validate_bounds_denominators_and_rounding() {
        use crate::model::{ForecastAccuracyPctInput, ForecastMaeInput};
        let make = |payload| MetricInput {
            payload,
            source_records: Vec::new(),
        };
        let mae = |absolute_error_total_scaled, sample_count| {
            make(MetricInputPayload::ForecastMae(ForecastMaeInput {
                absolute_error_total_scaled,
                sample_count,
            }))
        };
        let accuracy = |percentage_error_total_scaled, sample_count| {
            make(MetricInputPayload::ForecastAccuracy(
                ForecastAccuracyPctInput {
                    percentage_error_total_scaled,
                    sample_count,
                },
            ))
        };
        let mae_run = compute("forecast_mae", 1, mae(1_200_000, 10), 0).unwrap();
        assert_eq!(mae_run.value.value, Some(120_000));
        assert_eq!(mae_run.value.unit, MetricUnit::UnitOfMetric);
        assert_eq!(mae_run.value.scale, 4);
        assert_eq!(
            compute("forecast_mae", 1, mae(10_000, 32), 0)
                .unwrap()
                .value
                .value,
            Some(312)
        );
        assert_eq!(
            compute("forecast_mae", 1, mae(30_000, 32), 0)
                .unwrap()
                .value
                .value,
            Some(938)
        );
        assert_eq!(
            compute("forecast_mae", 1, mae(10_000, 3), 0)
                .unwrap()
                .value
                .value,
            Some(3_333)
        );
        assert!(matches!(
            compute("forecast_mae", 1, mae(0, 0), 0),
            Err(MetricError::InvalidInput(_))
        ));
        assert!(matches!(
            compute("forecast_mae", 1, mae(u64::MAX, 1), 0),
            Err(MetricError::Overflow)
        ));
        let accuracy_run = compute("forecast_accuracy_pct", 1, accuracy(111_100, 1), 0).unwrap();
        assert_eq!(accuracy_run.value.value, Some(8_889));
        assert_eq!(accuracy_run.value.unit, MetricUnit::Percent);
        assert_eq!(accuracy_run.value.scale, 2);
        assert_eq!(
            compute("forecast_accuracy_pct", 1, accuracy(0, 1), 0)
                .unwrap()
                .value
                .value,
            Some(10_000)
        );
        // 90.625% -> 90.62 (half-even down) and 96.875% -> 96.88 (half-even up).
        assert_eq!(
            compute("forecast_accuracy_pct", 1, accuracy(93_750, 1), 0)
                .unwrap()
                .value
                .value,
            Some(9_062)
        );
        assert_eq!(
            compute("forecast_accuracy_pct", 1, accuracy(31_250, 1), 0)
                .unwrap()
                .value
                .value,
            Some(9_688)
        );
        assert_eq!(
            compute("forecast_accuracy_pct", 1, accuracy(33_333, 1), 0)
                .unwrap()
                .value
                .value,
            Some(9_667)
        );
        assert_eq!(
            compute("forecast_accuracy_pct", 1, accuracy(1_000_000, 1), 0)
                .unwrap()
                .value
                .value,
            Some(0)
        );
        assert!(matches!(
            compute("forecast_accuracy_pct", 1, accuracy(0, 0), 0),
            Err(MetricError::InvalidInput(_))
        ));
        assert!(matches!(
            compute("forecast_accuracy_pct", 1, accuracy(1_000_001, 1), 0),
            Err(MetricError::InvalidInput(_))
        ));
        assert!(matches!(
            compute("forecast_accuracy_pct", 1, mae(1, 1), 0),
            Err(MetricError::FormulaMismatch { .. })
        ));
    }

    #[test]
    fn open_source_capitalist_scaling_metrics_match_confirmed_metadata() {
        assert_eq!(MetricUnit::Usd.as_str(), "USD");
        assert_eq!(MetricUnit::UsdPerFarm.as_str(), "USD/farm");
        assert_eq!(MetricUnit::UsdPerBeneficiary.as_str(), "USD/beneficiary");
        assert_eq!(MetricUnit::UsdPerHectare.as_str(), "USD/hectare");
        let make = |payload| MetricInput {
            payload,
            source_records: Vec::new(),
        };

        let launch = |total_launch_cost_cents| {
            make(MetricInputPayload::FarmLaunchCost(FarmLaunchCostUsdInput {
                total_launch_cost_cents,
            }))
        };
        let launch_run = compute("farm_launch_cost_usd", 1, launch(6_000_000), 0).unwrap();
        assert_eq!(launch_run.value.value, Some(6_000_000));
        assert_eq!(launch_run.value.unit, MetricUnit::Usd);
        assert_eq!(launch_run.value.scale, 2);
        assert_eq!(
            compute("farm_launch_cost_usd", 1, launch(0), 0)
                .unwrap()
                .value
                .value,
            Some(0)
        );
        assert!(matches!(
            compute("farm_launch_cost_usd", 1, launch(u64::MAX), 0),
            Err(MetricError::Overflow)
        ));

        let per_farm = |total_launch_cost_cents, planned_farm_count| {
            make(MetricInputPayload::CostPerPlannedFarm(
                CostPerPlannedFarmUsdInput {
                    total_launch_cost_cents,
                    planned_farm_count,
                },
            ))
        };
        let per_farm_run =
            compute("cost_per_planned_farm_usd", 1, per_farm(6_000_000, 2), 0).unwrap();
        assert_eq!(per_farm_run.value.value, Some(3_000_000));
        assert_eq!(per_farm_run.value.unit, MetricUnit::UsdPerFarm);
        assert_eq!(per_farm_run.value.scale, 2);
        assert_eq!(
            compute("cost_per_planned_farm_usd", 1, per_farm(1, 2), 0)
                .unwrap()
                .value
                .value,
            Some(0)
        );
        assert_eq!(
            compute("cost_per_planned_farm_usd", 1, per_farm(3, 2), 0)
                .unwrap()
                .value
                .value,
            Some(2)
        );
        assert_eq!(
            compute("cost_per_planned_farm_usd", 1, per_farm(10, 3), 0)
                .unwrap()
                .value
                .value,
            Some(3)
        );
        assert!(matches!(
            compute("cost_per_planned_farm_usd", 1, per_farm(1, 0), 0),
            Err(MetricError::InvalidInput(_))
        ));
        assert!(matches!(
            compute("cost_per_planned_farm_usd", 1, per_farm(u64::MAX, 1), 0),
            Err(MetricError::Overflow)
        ));

        let roi = |projected_annual_noi_cents, total_launch_cost_cents| {
            make(MetricInputPayload::ProjectedRoi(ProjectedRoiPctInput {
                projected_annual_noi_cents,
                total_launch_cost_cents,
            }))
        };
        let roi_run = compute("projected_roi_pct", 1, roi(1_840_000, 6_000_000), 0).unwrap();
        assert_eq!(roi_run.value.value, Some(306_667));
        assert_eq!(roi_run.value.unit, MetricUnit::Percent);
        assert_eq!(roi_run.value.scale, 4);
        assert_eq!(
            compute("projected_roi_pct", 1, roi(-500_000, 1_000_000), 0)
                .unwrap()
                .value
                .value,
            Some(-500_000)
        );
        // 0.00005% -> 0 and 0.00015% -> 2 at scale 4; negative ties are symmetric.
        assert_eq!(
            compute("projected_roi_pct", 1, roi(1, 2_000_000), 0)
                .unwrap()
                .value
                .value,
            Some(0)
        );
        assert_eq!(
            compute("projected_roi_pct", 1, roi(3, 2_000_000), 0)
                .unwrap()
                .value
                .value,
            Some(2)
        );
        assert_eq!(
            compute("projected_roi_pct", 1, roi(-3, 2_000_000), 0)
                .unwrap()
                .value
                .value,
            Some(-2)
        );
        assert_eq!(
            compute("projected_roi_pct", 1, roi(-1, 2_000_000), 0)
                .unwrap()
                .value
                .value,
            Some(0)
        );
        assert!(matches!(
            compute("projected_roi_pct", 1, roi(1, 0), 0),
            Err(MetricError::InvalidInput(_))
        ));
        assert!(matches!(
            compute("projected_roi_pct", 1, roi(i64::MAX, 1), 0),
            Err(MetricError::Overflow)
        ));

        let beneficiary = |total_launch_cost_cents, expected_beneficiary_count| {
            make(MetricInputPayload::CostPerBeneficiary(
                CostPerBeneficiaryUsdInput {
                    total_launch_cost_cents,
                    expected_beneficiary_count,
                },
            ))
        };
        let beneficiary_run =
            compute("cost_per_beneficiary_usd", 1, beneficiary(6_000_000, 24), 0).unwrap();
        assert_eq!(beneficiary_run.value.value, Some(250_000));
        assert_eq!(beneficiary_run.value.unit, MetricUnit::UsdPerBeneficiary);
        assert_eq!(beneficiary_run.value.scale, 2);
        assert_eq!(
            compute("cost_per_beneficiary_usd", 1, beneficiary(1, 2), 0)
                .unwrap()
                .value
                .value,
            Some(0)
        );
        assert_eq!(
            compute("cost_per_beneficiary_usd", 1, beneficiary(3, 2), 0)
                .unwrap()
                .value
                .value,
            Some(2)
        );
        assert!(matches!(
            compute("cost_per_beneficiary_usd", 1, beneficiary(1, 0), 0),
            Err(MetricError::InvalidInput(_))
        ));
        assert!(matches!(
            compute("cost_per_beneficiary_usd", 1, beneficiary(u64::MAX, 1), 0),
            Err(MetricError::Overflow)
        ));

        let hectare = |total_launch_cost_cents, planned_hectares_scaled| {
            make(MetricInputPayload::CostPerHectareRestored(
                CostPerHectareRestoredUsdInput {
                    total_launch_cost_cents,
                    planned_hectares_scaled,
                },
            ))
        };
        let hectare_run = compute(
            "cost_per_hectare_restored_usd",
            1,
            hectare(6_000_000, 27_676),
            0,
        )
        .unwrap();
        assert_eq!(hectare_run.value.value, Some(2_167_943));
        assert_eq!(hectare_run.value.unit, MetricUnit::UsdPerHectare);
        assert_eq!(hectare_run.value.scale, 2);
        assert_eq!(
            compute("cost_per_hectare_restored_usd", 1, hectare(1, 20_000), 0)
                .unwrap()
                .value
                .value,
            Some(0)
        );
        assert_eq!(
            compute("cost_per_hectare_restored_usd", 1, hectare(3, 20_000), 0)
                .unwrap()
                .value
                .value,
            Some(2)
        );
        assert!(matches!(
            compute("cost_per_hectare_restored_usd", 1, hectare(1, 0), 0),
            Err(MetricError::InvalidInput(_))
        ));
        assert!(matches!(
            compute("cost_per_hectare_restored_usd", 1, hectare(u64::MAX, 1), 0),
            Err(MetricError::Overflow)
        ));

        let runway = |downside_runway_months_scaled| {
            make(MetricInputPayload::DownsideRunway(
                DownsideRunwayMonthsInput {
                    downside_runway_months_scaled,
                },
            ))
        };
        let runway_run = compute("downside_runway_months", 1, runway(52_000), 0).unwrap();
        assert_eq!(runway_run.value.value, Some(52_000));
        assert_eq!(runway_run.value.unit, MetricUnit::Months);
        assert_eq!(runway_run.value.scale, 4);
        assert_eq!(
            compute("downside_runway_months", 1, runway(0), 0)
                .unwrap()
                .value
                .value,
            Some(0)
        );
        assert!(matches!(
            compute("downside_runway_months", 1, runway(u64::MAX), 0),
            Err(MetricError::Overflow)
        ));

        let barrier = |resolved_barrier_count, mitigating_barrier_count, total_barrier_count| {
            make(MetricInputPayload::AdoptionBarrierResolution(
                AdoptionBarrierResolutionPctInput {
                    resolved_barrier_count,
                    mitigating_barrier_count,
                    total_barrier_count,
                },
            ))
        };
        let barrier_run =
            compute("adoption_barrier_resolution_pct", 1, barrier(0, 2, 3), 0).unwrap();
        assert_eq!(barrier_run.value.value, Some(6_667));
        assert_eq!(barrier_run.value.unit, MetricUnit::Percent);
        assert_eq!(barrier_run.value.scale, 2);
        assert_eq!(
            compute("adoption_barrier_resolution_pct", 1, barrier(1, 0, 32), 0)
                .unwrap()
                .value
                .value,
            Some(312)
        );
        assert_eq!(
            compute("adoption_barrier_resolution_pct", 1, barrier(3, 0, 32), 0)
                .unwrap()
                .value
                .value,
            Some(938)
        );
        assert_eq!(
            compute("adoption_barrier_resolution_pct", 1, barrier(0, 32, 32), 0)
                .unwrap()
                .value
                .value,
            Some(10_000)
        );
        assert!(matches!(
            compute("adoption_barrier_resolution_pct", 1, barrier(0, 0, 0), 0),
            Err(MetricError::InvalidInput(_))
        ));
        assert!(matches!(
            compute("adoption_barrier_resolution_pct", 1, barrier(2, 2, 3), 0),
            Err(MetricError::InvalidInput(_))
        ));

        let reuse = |reuse_count| {
            make(MetricInputPayload::OpenSourceArtifactReuse(
                OpenSourceArtifactReuseCountInput { reuse_count },
            ))
        };
        let reuse_run = compute("open_source_artifact_reuse_count", 1, reuse(3), 0).unwrap();
        assert_eq!(reuse_run.value.value, Some(3));
        assert_eq!(reuse_run.value.unit, MetricUnit::Count);
        assert_eq!(reuse_run.value.scale, 0);
        assert_eq!(
            compute("open_source_artifact_reuse_count", 1, reuse(0), 0)
                .unwrap()
                .value
                .value,
            Some(0)
        );
        assert!(matches!(
            compute("open_source_artifact_reuse_count", 1, reuse(u64::MAX), 0),
            Err(MetricError::Overflow)
        ));
        assert!(matches!(
            compute("cost_per_planned_farm_usd", 1, launch(1), 0),
            Err(MetricError::FormulaMismatch { .. })
        ));
    }

    #[test]
    fn economic_social_enhancement_metrics_match_confirmed_metadata() {
        assert_eq!(MetricUnit::UsdPerAcre.as_str(), "usd_per_acre");
        let make = |payload| MetricInput {
            payload,
            source_records: Vec::new(),
        };

        let training = |pre_score_total_hundredths, post_score_total_hundredths| {
            make(MetricInputPayload::TrainingImprovement(
                TrainingImprovementPctInput {
                    pre_score_total_hundredths,
                    post_score_total_hundredths,
                },
            ))
        };
        let basic = compute("training_improvement_pct", 1, training(10_000, 12_500), 0).unwrap();
        assert_eq!(basic.value.value, Some(2_500));
        assert_eq!(basic.value.unit, MetricUnit::Percent);
        assert_eq!(basic.value.scale, 2);
        assert_eq!(
            compute("training_improvement_pct", 1, training(10_000, 5_000), 0)
                .unwrap()
                .value
                .value,
            Some(-5_000)
        );
        assert_eq!(
            compute("training_improvement_pct", 1, training(10_000, 0), 0)
                .unwrap()
                .value
                .value,
            Some(-10_000)
        );
        assert_eq!(
            compute("training_improvement_pct", 1, training(10_000, 60_000), 0)
                .unwrap()
                .value
                .value,
            Some(50_000)
        );
        assert_eq!(
            compute("training_improvement_pct", 1, training(20_000, 20_001), 0)
                .unwrap()
                .value
                .value,
            Some(0)
        );
        assert_eq!(
            compute("training_improvement_pct", 1, training(20_000, 20_003), 0)
                .unwrap()
                .value
                .value,
            Some(2)
        );
        assert_eq!(
            compute("training_improvement_pct", 1, training(20_000, 19_997), 0)
                .unwrap()
                .value
                .value,
            Some(-2)
        );
        assert_eq!(
            compute("training_improvement_pct", 1, training(20_000, 19_999), 0)
                .unwrap()
                .value
                .value,
            Some(0)
        );
        assert!(matches!(
            compute("training_improvement_pct", 1, training(0, 100), 0),
            Err(MetricError::InvalidInput(_))
        ));
        assert!(matches!(
            compute("training_improvement_pct", 1, training(10_000, -1), 0),
            Err(MetricError::InvalidInput(_))
        ));
        assert!(matches!(
            compute("training_improvement_pct", 1, training(10_000, 60_001), 0),
            Err(MetricError::InvalidInput(_))
        ));

        let revenue = |total_revenue_cents, total_area_hectares_scaled| {
            make(MetricInputPayload::RevenuePerAcre(RevenuePerAcreUsdInput {
                total_revenue_cents,
                total_area_hectares_scaled,
            }))
        };
        let revenue_run =
            compute("revenue_per_acre_usd", 1, revenue(1_000_000, 10_000), 0).unwrap();
        assert_eq!(revenue_run.value.value, Some(404_686));
        assert_eq!(revenue_run.value.unit, MetricUnit::UsdPerAcre);
        assert_eq!(revenue_run.value.scale, 2);
        assert_eq!(
            compute("revenue_per_acre_usd", 1, revenue(0, 10_000), 0)
                .unwrap()
                .value
                .value,
            Some(0)
        );
        assert_eq!(
            compute("revenue_per_acre_usd", 1, revenue(49_421, 80_000_000), 0)
                .unwrap()
                .value
                .value,
            Some(2)
        );
        assert_eq!(
            compute("revenue_per_acre_usd", 1, revenue(148_263, 80_000_000), 0)
                .unwrap()
                .value
                .value,
            Some(8)
        );
        assert!(matches!(
            compute("revenue_per_acre_usd", 1, revenue(1, 0), 0),
            Err(MetricError::InvalidInput(_))
        ));
        assert!(matches!(
            compute("revenue_per_acre_usd", 1, revenue(u64::MAX, 1), 0),
            Err(MetricError::Overflow)
        ));
        assert!(matches!(
            compute("revenue_per_acre_usd", 1, training(1, 1), 0),
            Err(MetricError::FormulaMismatch { .. })
        ));
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn capital_efficiency_and_clean_trio_metrics_match_confirmed_metadata() {
    assert_eq!(MetricUnit::Ratio.as_str(), "ratio");
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };

    let efficiency = |gross_output_value_cents, capital_deployed_cents| {
        make(MetricInputPayload::CapitalEfficiency(
            CapitalEfficiencyUsdPerOutputInput {
                gross_output_value_cents,
                capital_deployed_cents,
            },
        ))
    };
    let efficiency_run = compute(
        "capital_efficiency_usd_per_output",
        1,
        efficiency(2_000_000, 1_000_000),
        0,
    )
    .unwrap();
    assert_eq!(efficiency_run.value.value, Some(20_000));
    assert_eq!(efficiency_run.value.unit, MetricUnit::Ratio);
    assert_eq!(efficiency_run.value.scale, 4);
    assert_eq!(
        compute(
            "capital_efficiency_usd_per_output",
            1,
            efficiency(1, 20_000),
            0
        )
        .unwrap()
        .value
        .value,
        Some(0)
    );
    assert_eq!(
        compute(
            "capital_efficiency_usd_per_output",
            1,
            efficiency(3, 20_000),
            0
        )
        .unwrap()
        .value
        .value,
        Some(2)
    );
    assert!(matches!(
        compute("capital_efficiency_usd_per_output", 1, efficiency(1, 0), 0),
        Err(MetricError::InvalidInput(_))
    ));
    assert!(matches!(
        compute(
            "capital_efficiency_usd_per_output",
            1,
            efficiency(u64::MAX, 1),
            0
        ),
        Err(MetricError::Overflow)
    ));

    let leverage = |gross_output_value_cents, public_goods_value_cents, capital_deployed_cents| {
        make(MetricInputPayload::CapitalLeverage(
            CapitalLeverageRatioInput {
                gross_output_value_cents,
                public_goods_value_cents,
                capital_deployed_cents,
            },
        ))
    };
    let leverage_run = compute(
        "capital_leverage_ratio",
        1,
        leverage(1_500_000, 500_000, 1_000_000),
        0,
    )
    .unwrap();
    assert_eq!(leverage_run.value.value, Some(20_000));
    assert_eq!(leverage_run.value.unit, MetricUnit::Ratio);
    assert_eq!(leverage_run.value.scale, 4);
    assert!(matches!(
        compute("capital_leverage_ratio", 1, leverage(u64::MAX, 1, 1), 0),
        Err(MetricError::Overflow)
    ));
    assert!(matches!(
        compute("capital_leverage_ratio", 1, leverage(1, 1, 0), 0),
        Err(MetricError::InvalidInput(_))
    ));

    let savings = |baseline_cost_cents, observed_cost_cents| {
        make(MetricInputPayload::RegenerativeCostSavings(
            RegenerativeCostSavingsPctInput {
                baseline_cost_cents,
                observed_cost_cents,
            },
        ))
    };
    let savings_run = compute(
        "regenerative_cost_savings_pct",
        1,
        savings(1_000_000, 750_000),
        0,
    )
    .unwrap();
    assert_eq!(savings_run.value.value, Some(2_500));
    assert_eq!(savings_run.value.unit, MetricUnit::Percent);
    assert_eq!(savings_run.value.scale, 2);
    assert_eq!(
        compute(
            "regenerative_cost_savings_pct",
            1,
            savings(1_000_000, 1_250_000),
            0
        )
        .unwrap()
        .value
        .value,
        Some(-2_500)
    );
    assert_eq!(
        compute("regenerative_cost_savings_pct", 1, savings(1_000_000, 0), 0)
            .unwrap()
            .value
            .value,
        Some(10_000)
    );
    assert_eq!(
        compute(
            "regenerative_cost_savings_pct",
            1,
            savings(1_000_000, 2_000_000),
            0
        )
        .unwrap()
        .value
        .value,
        Some(-10_000)
    );
    assert_eq!(
        compute(
            "regenerative_cost_savings_pct",
            1,
            savings(20_000, 19_999),
            0
        )
        .unwrap()
        .value
        .value,
        Some(0)
    );
    assert_eq!(
        compute(
            "regenerative_cost_savings_pct",
            1,
            savings(20_000, 19_997),
            0
        )
        .unwrap()
        .value
        .value,
        Some(2)
    );
    assert_eq!(
        compute(
            "regenerative_cost_savings_pct",
            1,
            savings(20_000, 20_003),
            0
        )
        .unwrap()
        .value
        .value,
        Some(-2)
    );
    assert!(matches!(
        compute("regenerative_cost_savings_pct", 1, savings(0, 1), 0),
        Err(MetricError::InvalidInput(_))
    ));
    assert!(matches!(
        compute(
            "regenerative_cost_savings_pct",
            1,
            savings(1_000_000, 2_000_100),
            0
        ),
        Err(MetricError::InvalidInput(_))
    ));

    let payback = |implementation_cost_cents, monthly_savings_or_incremental_value_cents| {
        make(MetricInputPayload::PracticePayback(
            PracticePaybackMonthsInput {
                implementation_cost_cents,
                monthly_savings_or_incremental_value_cents,
            },
        ))
    };
    let payback_run =
        compute("practice_payback_months", 1, payback(1_000_000, 250_000), 0).unwrap();
    assert_eq!(payback_run.value.value, Some(40_000));
    assert_eq!(payback_run.value.unit, MetricUnit::Months);
    assert_eq!(payback_run.value.scale, 4);
    assert_eq!(
        compute("practice_payback_months", 1, payback(1, 20_000), 0)
            .unwrap()
            .value
            .value,
        Some(0)
    );
    assert_eq!(
        compute("practice_payback_months", 1, payback(3, 20_000), 0)
            .unwrap()
            .value
            .value,
        Some(2)
    );
    assert!(matches!(
        compute("practice_payback_months", 1, payback(1, 0), 0),
        Err(MetricError::InvalidInput(_))
    ));
    assert!(matches!(
        compute("practice_payback_months", 1, payback(u64::MAX, 1), 0),
        Err(MetricError::Overflow)
    ));

    let latency = |decision_count, total_elapsed_seconds| {
        make(MetricInputPayload::GovernanceDecisionLatency(
            GovernanceDecisionLatencyDaysInput {
                decision_count,
                total_elapsed_seconds,
            },
        ))
    };
    let latency_run = compute(
        "governance_decision_latency_days",
        1,
        latency(2, 172_800),
        0,
    )
    .unwrap();
    assert_eq!(latency_run.value.value, Some(10_000));
    assert_eq!(latency_run.value.unit, MetricUnit::Days);
    assert_eq!(latency_run.value.scale, 4);
    assert_eq!(
        compute("governance_decision_latency_days", 1, latency(3, 86_400), 0)
            .unwrap()
            .value
            .value,
        Some(3_333)
    );
    assert!(matches!(
        compute("governance_decision_latency_days", 1, latency(0, 0), 0),
        Err(MetricError::InvalidInput(_))
    ));

    let objective = |progress_pct_total_hundredths, objective_count| {
        make(MetricInputPayload::ObjectiveCompletion(
            ObjectiveCompletionPctInput {
                progress_pct_total_hundredths,
                objective_count,
            },
        ))
    };
    let objective_run = compute("objective_completion_pct", 1, objective(15_000, 2), 0).unwrap();
    assert_eq!(objective_run.value.value, Some(7_500));
    assert_eq!(objective_run.value.unit, MetricUnit::Percent);
    assert_eq!(objective_run.value.scale, 2);
    assert_eq!(
        compute("objective_completion_pct", 1, objective(1, 2), 0)
            .unwrap()
            .value
            .value,
        Some(0)
    );
    assert_eq!(
        compute("objective_completion_pct", 1, objective(3, 2), 0)
            .unwrap()
            .value
            .value,
        Some(2)
    );
    assert!(matches!(
        compute("objective_completion_pct", 1, objective(1, 0), 0),
        Err(MetricError::InvalidInput(_))
    ));
    assert!(matches!(
        compute("objective_completion_pct", 1, objective(10_001, 1), 0),
        Err(MetricError::InvalidInput(_))
    ));

    let needs = |resolved_need_count, total_need_count| {
        make(MetricInputPayload::NeedsResolution(
            NeedsResolutionRateInput {
                resolved_need_count,
                total_need_count,
            },
        ))
    };
    let needs_run = compute("needs_resolution_rate", 1, needs(2, 3), 0).unwrap();
    assert_eq!(needs_run.value.value, Some(6_667));
    assert_eq!(needs_run.value.unit, MetricUnit::Percent);
    assert_eq!(needs_run.value.scale, 2);
    assert_eq!(
        compute("needs_resolution_rate", 1, needs(1, 32), 0)
            .unwrap()
            .value
            .value,
        Some(312)
    );
    assert_eq!(
        compute("needs_resolution_rate", 1, needs(3, 32), 0)
            .unwrap()
            .value
            .value,
        Some(938)
    );
    assert!(matches!(
        compute("needs_resolution_rate", 1, needs(0, 0), 0),
        Err(MetricError::InvalidInput(_))
    ));
    assert!(matches!(
        compute("needs_resolution_rate", 1, needs(3, 2), 0),
        Err(MetricError::InvalidInput(_))
    ));

    let grant = |funded_application_count, total_application_count| {
        make(MetricInputPayload::GrantFunding(GrantFundingRateInput {
            funded_application_count,
            total_application_count,
        }))
    };
    let grant_run = compute("grant_funding_rate", 1, grant(1, 4), 0).unwrap();
    assert_eq!(grant_run.value.value, Some(2_500));
    assert_eq!(grant_run.value.unit, MetricUnit::Percent);
    assert_eq!(grant_run.value.scale, 2);
    assert!(matches!(
        compute("grant_funding_rate", 1, grant(0, 0), 0),
        Err(MetricError::InvalidInput(_))
    ));
    assert!(matches!(
        compute("grant_funding_rate", 1, grant(2, 1), 0),
        Err(MetricError::InvalidInput(_))
    ));

    let species = |distinct_species_count| {
        make(MetricInputPayload::NetworkSpeciesDiversity(
            NetworkSpeciesDiversityInput {
                distinct_species_count,
            },
        ))
    };
    let species_run = compute("network_species_diversity", 1, species(29), 0).unwrap();
    assert_eq!(species_run.value.value, Some(29));
    assert_eq!(species_run.value.unit, MetricUnit::Count);
    assert_eq!(species_run.value.scale, 0);
    assert_eq!(
        compute("network_species_diversity", 1, species(0), 0)
            .unwrap()
            .value
            .value,
        Some(0)
    );
    assert!(matches!(
        compute("network_species_diversity", 1, species(u64::MAX), 0),
        Err(MetricError::Overflow)
    ));

    let emergency = |total_response_days, resolved_incident_count| {
        make(MetricInputPayload::EmergencyResponseTime(
            EmergencyResponseTimeDaysInput {
                total_response_days,
                resolved_incident_count,
            },
        ))
    };
    let emergency_run = compute("emergency_response_time_days", 1, emergency(42, 2), 0).unwrap();
    assert_eq!(emergency_run.value.value, Some(210_000));
    assert_eq!(emergency_run.value.unit, MetricUnit::Days);
    assert_eq!(emergency_run.value.scale, 4);
    assert_eq!(
        compute("emergency_response_time_days", 1, emergency(1, 2), 0)
            .unwrap()
            .value
            .value,
        Some(5_000)
    );
    assert_eq!(
        compute("emergency_response_time_days", 1, emergency(3, 2), 0)
            .unwrap()
            .value
            .value,
        Some(15_000)
    );
    assert!(matches!(
        compute("emergency_response_time_days", 1, emergency(1, 0), 0),
        Err(MetricError::InvalidInput(_))
    ));
    assert!(matches!(
        compute("emergency_response_time_days", 1, emergency(u64::MAX, 1), 0),
        Err(MetricError::Overflow)
    ));
    assert!(matches!(
        compute("grant_funding_rate", 1, needs(1, 1), 0),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn demand_and_wellbeing_metrics_match_confirmed_metadata() {
    assert_eq!(MetricUnit::Tonnes.as_str(), "tonnes");
    assert_eq!(MetricUnit::Hours.as_str(), "hours");
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };

    let coverage = |confirmed_demand_tonnes_scaled, projected_production_tonnes_scaled| {
        make(MetricInputPayload::DemandCoverage(DemandCoveragePctInput {
            confirmed_demand_tonnes_scaled,
            projected_production_tonnes_scaled,
        }))
    };
    let coverage_run = compute("demand_coverage_pct", 1, coverage(3_000, 4_000), 0).unwrap();
    assert_eq!(coverage_run.value.value, Some(7_500));
    assert_eq!(coverage_run.value.unit, MetricUnit::Percent);
    assert_eq!(coverage_run.value.scale, 2);
    assert_eq!(
        compute("demand_coverage_pct", 1, coverage(1, 32), 0)
            .unwrap()
            .value
            .value,
        Some(312)
    );
    assert_eq!(
        compute("demand_coverage_pct", 1, coverage(3, 32), 0)
            .unwrap()
            .value
            .value,
        Some(938)
    );
    assert_eq!(
        compute("demand_coverage_pct", 1, coverage(4_000, 4_000), 0)
            .unwrap()
            .value
            .value,
        Some(10_000)
    );
    assert!(matches!(
        compute("demand_coverage_pct", 1, coverage(0, 0), 0),
        Err(MetricError::InvalidInput(_))
    ));
    assert!(matches!(
        compute("demand_coverage_pct", 1, coverage(2, 1), 0),
        Err(MetricError::InvalidInput(_))
    ));

    let penetration = |achieved_revenue_cents, som_value_cents| {
        make(MetricInputPayload::MarketPenetration(
            MarketPenetrationPctInput {
                achieved_revenue_cents,
                som_value_cents,
            },
        ))
    };
    let penetration_run =
        compute("market_penetration_pct", 1, penetration(1_250, 5_000), 0).unwrap();
    assert_eq!(penetration_run.value.value, Some(2_500));
    assert_eq!(penetration_run.value.unit, MetricUnit::Percent);
    assert_eq!(penetration_run.value.scale, 2);
    assert_eq!(
        compute("market_penetration_pct", 1, penetration(1, 32), 0)
            .unwrap()
            .value
            .value,
        Some(312)
    );
    assert_eq!(
        compute("market_penetration_pct", 1, penetration(3, 32), 0)
            .unwrap()
            .value
            .value,
        Some(938)
    );
    assert!(matches!(
        compute("market_penetration_pct", 1, penetration(0, 0), 0),
        Err(MetricError::InvalidInput(_))
    ));
    assert!(matches!(
        compute("market_penetration_pct", 1, penetration(2, 1), 0),
        Err(MetricError::InvalidInput(_))
    ));

    let gap = |total_demand_tonnes_scaled, projected_production_tonnes_scaled| {
        make(MetricInputPayload::DemandSupplyGap(
            DemandSupplyGapTonnesInput {
                total_demand_tonnes_scaled,
                projected_production_tonnes_scaled,
            },
        ))
    };
    let gap_run = compute("demand_supply_gap_tonnes", 1, gap(12_500, 10_000), 0).unwrap();
    assert_eq!(gap_run.value.value, Some(2_500));
    assert_eq!(gap_run.value.unit, MetricUnit::Tonnes);
    assert_eq!(gap_run.value.scale, 4);
    assert_eq!(
        compute("demand_supply_gap_tonnes", 1, gap(7_500, 10_000), 0)
            .unwrap()
            .value
            .value,
        Some(-2_500)
    );
    assert_eq!(
        compute("demand_supply_gap_tonnes", 1, gap(10_000, 10_000), 0)
            .unwrap()
            .value
            .value,
        Some(0)
    );
    assert_eq!(
        compute("demand_supply_gap_tonnes", 1, gap(i64::MAX as u64, 0), 0)
            .unwrap()
            .value
            .value,
        Some(i64::MAX)
    );
    assert_eq!(
        compute("demand_supply_gap_tonnes", 1, gap(0, i64::MAX as u64), 0)
            .unwrap()
            .value
            .value,
        Some(-i64::MAX)
    );
    assert!(matches!(
        compute("demand_supply_gap_tonnes", 1, gap(0, 1), 0)
            .unwrap()
            .value
            .value,
        Some(-1)
    ));
    assert!(matches!(
        compute("demand_supply_gap_tonnes", 1, gap(u64::MAX, u64::MAX), 0)
            .unwrap()
            .value
            .value,
        Some(0)
    ));
    assert!(matches!(
        compute("demand_supply_gap_tonnes", 1, gap(u64::MAX, 0), 0),
        Err(MetricError::Overflow)
    ));
    assert!(matches!(
        compute(
            "demand_supply_gap_tonnes",
            1,
            gap(0, (i64::MAX as u64) + 1),
            0
        )
        .unwrap()
        .value
        .value,
        Some(i64::MIN)
    ));
    assert!(matches!(
        compute(
            "demand_supply_gap_tonnes",
            1,
            gap(0, (i64::MAX as u64) + 2),
            0
        ),
        Err(MetricError::Overflow)
    ));
    assert!(matches!(
        compute("demand_supply_gap_tonnes", 1, gap(0, u64::MAX), 0),
        Err(MetricError::Overflow)
    ));

    let retention = |buyers_active_both_periods, buyers_active_prior_period| {
        make(MetricInputPayload::BuyerRetention(
            BuyerRetentionRateInput {
                buyers_active_both_periods,
                buyers_active_prior_period,
            },
        ))
    };
    let retention_run = compute("buyer_retention_rate", 1, retention(3, 4), 0).unwrap();
    assert_eq!(retention_run.value.value, Some(7_500));
    assert_eq!(retention_run.value.unit, MetricUnit::Percent);
    assert_eq!(retention_run.value.scale, 2);
    assert_eq!(
        compute("buyer_retention_rate", 1, retention(1, 32), 0)
            .unwrap()
            .value
            .value,
        Some(312)
    );
    assert_eq!(
        compute("buyer_retention_rate", 1, retention(3, 32), 0)
            .unwrap()
            .value
            .value,
        Some(938)
    );
    assert!(matches!(
        compute("buyer_retention_rate", 1, retention(0, 0), 0),
        Err(MetricError::InvalidInput(_))
    ));
    assert!(matches!(
        compute("buyer_retention_rate", 1, retention(2, 1), 0),
        Err(MetricError::InvalidInput(_))
    ));

    let language = |local_language_summaries_delivered, expected_operator_summaries| {
        make(MetricInputPayload::LocalLanguageReporting(
            LocalLanguageReportingCoverageInput {
                local_language_summaries_delivered,
                expected_operator_summaries,
            },
        ))
    };
    let language_run = compute("local_language_reporting_coverage", 1, language(2, 5), 0).unwrap();
    assert_eq!(language_run.value.value, Some(4_000));
    assert_eq!(language_run.value.unit, MetricUnit::Percent);
    assert_eq!(language_run.value.scale, 2);
    assert_eq!(
        compute("local_language_reporting_coverage", 1, language(1, 32), 0)
            .unwrap()
            .value
            .value,
        Some(312)
    );
    assert_eq!(
        compute("local_language_reporting_coverage", 1, language(3, 32), 0)
            .unwrap()
            .value
            .value,
        Some(938)
    );
    assert!(matches!(
        compute("local_language_reporting_coverage", 1, language(0, 0), 0),
        Err(MetricError::InvalidInput(_))
    ));
    assert!(matches!(
        compute("local_language_reporting_coverage", 1, language(2, 1), 0),
        Err(MetricError::InvalidInput(_))
    ));

    let training = |total_training_hours_hundredths| {
        make(MetricInputPayload::TrainingAccessHours(
            TrainingAccessHoursInput {
                total_training_hours_hundredths,
            },
        ))
    };
    let training_run = compute("training_access_hours", 1, training(12_345), 0).unwrap();
    assert_eq!(training_run.value.value, Some(12_345));
    assert_eq!(training_run.value.unit, MetricUnit::Hours);
    assert_eq!(training_run.value.scale, 2);
    assert_eq!(
        compute("training_access_hours", 1, training(0), 0)
            .unwrap()
            .value
            .value,
        Some(0)
    );
    assert!(matches!(
        compute("training_access_hours", 1, training(u64::MAX), 0),
        Err(MetricError::Overflow)
    ));

    let cultural = |published_cultural_context_record_count| {
        make(MetricInputPayload::CulturalCapitalActivity(
            CulturalCapitalActivityCountInput {
                published_cultural_context_record_count,
            },
        ))
    };
    let cultural_run = compute("cultural_capital_activity_count", 1, cultural(17), 0).unwrap();
    assert_eq!(cultural_run.value.value, Some(17));
    assert_eq!(cultural_run.value.unit, MetricUnit::Count);
    assert_eq!(cultural_run.value.scale, 0);
    assert_eq!(
        compute("cultural_capital_activity_count", 1, cultural(0), 0)
            .unwrap()
            .value
            .value,
        Some(0)
    );
    assert!(matches!(
        compute("cultural_capital_activity_count", 1, cultural(u64::MAX), 0),
        Err(MetricError::Overflow)
    ));
    assert!(matches!(
        compute("demand_coverage_pct", 1, penetration(1, 1), 0),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn commons_governance_metrics_match_confirmed_metadata() {
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };

    let count_metrics = [
        (
            "anti_capture_policy_count",
            FormulaId::AntiCapturePolicyCount,
        ),
        (
            "federation_protocol_count",
            FormulaId::FederationProtocolCount,
        ),
        ("mutual_aid_support_count", FormulaId::MutualAidSupportCount),
        (
            "redistribution_mechanism_count",
            FormulaId::RedistributionMechanismCount,
        ),
        (
            "participatory_signal_experiment_count",
            FormulaId::ParticipatorySignalExperimentCount,
        ),
    ];
    for (metric_key, formula) in count_metrics {
        assert_eq!(formula_spec(metric_key, 1).unwrap().formula, formula);
        assert_eq!(formula_spec(metric_key, 1).unwrap().unit, MetricUnit::Count);
        assert_eq!(formula_spec(metric_key, 1).unwrap().scale, 0);
    }
    let count_input = |metric_key: &str, value: u64| match metric_key {
        "anti_capture_policy_count" => make(MetricInputPayload::AntiCapturePolicyCount(
            AntiCapturePolicyCountInput {
                published_anti_capture_policy_count: value,
            },
        )),
        "federation_protocol_count" => make(MetricInputPayload::FederationProtocolCount(
            FederationProtocolCountInput {
                published_federation_protocol_count: value,
            },
        )),
        "mutual_aid_support_count" => make(MetricInputPayload::MutualAidSupportCount(
            MutualAidSupportCountInput {
                public_mutual_aid_commitment_count: value,
            },
        )),
        "redistribution_mechanism_count" => make(MetricInputPayload::RedistributionMechanismCount(
            RedistributionMechanismCountInput {
                published_redistribution_mechanism_count: value,
            },
        )),
        _ => make(MetricInputPayload::ParticipatorySignalExperimentCount(
            ParticipatorySignalExperimentCountInput {
                published_participatory_signal_experiment_count: value,
            },
        )),
    };
    for (metric_key, _) in count_metrics {
        let run = compute(metric_key, 1, count_input(metric_key, 7), 0).unwrap();
        assert_eq!(run.value.value, Some(7));
        assert_eq!(run.value.unit, MetricUnit::Count);
        assert_eq!(run.value.scale, 0);
        assert_eq!(
            compute(metric_key, 1, count_input(metric_key, 0), 0)
                .unwrap()
                .value
                .value,
            Some(0)
        );
        assert!(matches!(
            compute(metric_key, 1, count_input(metric_key, u64::MAX), 0),
            Err(MetricError::Overflow)
        ));
    }

    let commons = |commons_allocation_pct_hundredths| {
        make(MetricInputPayload::CommonsRedistribution(
            CommonsRedistributionPctInput {
                commons_allocation_pct_hundredths,
            },
        ))
    };
    let commons_run = compute("commons_redistribution_pct", 1, commons(2_500), 0).unwrap();
    assert_eq!(commons_run.value.value, Some(2_500));
    assert_eq!(commons_run.value.unit, MetricUnit::Percent);
    assert_eq!(commons_run.value.scale, 2);
    assert_eq!(
        compute("commons_redistribution_pct", 1, commons(0), 0)
            .unwrap()
            .value
            .value,
        Some(0)
    );
    assert_eq!(
        compute("commons_redistribution_pct", 1, commons(10_000), 0)
            .unwrap()
            .value
            .value,
        Some(10_000)
    );
    assert_eq!(
        compute("commons_redistribution_pct", 1, commons(10_001), 0),
        Err(MetricError::InvalidInput(
            "commons redistribution percentage must be between 0 and 100".to_owned()
        ))
    );

    let allocation = |operator_allocation_pct_hundredths,
                      local_cooperative_allocation_pct_hundredths| {
        make(MetricInputPayload::OperatorOrCommunityAllocation(
            OperatorOrCommunityAllocationPctInput {
                operator_allocation_pct_hundredths,
                local_cooperative_allocation_pct_hundredths,
            },
        ))
    };
    let allocation_run = compute(
        "operator_or_community_allocation_pct",
        1,
        allocation(2_500, 1_500),
        0,
    )
    .unwrap();
    assert_eq!(allocation_run.value.value, Some(4_000));
    assert_eq!(allocation_run.value.unit, MetricUnit::Percent);
    assert_eq!(allocation_run.value.scale, 2);
    assert_eq!(
        compute(
            "operator_or_community_allocation_pct",
            1,
            allocation(4_000, 6_000),
            0
        )
        .unwrap()
        .value
        .value,
        Some(10_000)
    );
    assert_eq!(
        compute(
            "operator_or_community_allocation_pct",
            1,
            allocation(0, 0),
            0
        )
        .unwrap()
        .value
        .value,
        Some(0)
    );
    assert_eq!(
        compute(
            "operator_or_community_allocation_pct",
            1,
            allocation(4_000, 6_001),
            0
        ),
        Err(MetricError::InvalidInput(
            "operator or community allocation percentage must be between 0 and 100".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "operator_or_community_allocation_pct",
            1,
            allocation(u64::MAX, 1),
            0
        ),
        Err(MetricError::Overflow)
    );
    assert!(matches!(
        compute("commons_redistribution_pct", 1, allocation(1_000, 1_000), 0),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn commons_liberation_metrics_match_confirmed_metadata() {
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };

    let reclaimed = |baseline_hours_scaled, observed_hours_scaled| {
        make(MetricInputPayload::OperatorTimeReclaimed(
            OperatorTimeReclaimedHoursInput {
                baseline_hours_scaled,
                observed_hours_scaled,
            },
        ))
    };
    let reclaimed_run = compute(
        "operator_time_reclaimed_hours",
        1,
        reclaimed(100_000, 25_000),
        0,
    )
    .unwrap();
    assert_eq!(reclaimed_run.value.value, Some(75_000));
    assert_eq!(reclaimed_run.value.unit, MetricUnit::Hours);
    assert_eq!(reclaimed_run.value.scale, 4);
    assert_eq!(
        compute(
            "operator_time_reclaimed_hours",
            1,
            reclaimed(10_000, 10_000),
            0
        )
        .unwrap()
        .value
        .value,
        Some(0)
    );
    assert!(matches!(
        compute("operator_time_reclaimed_hours", 1, reclaimed(1, 2), 0),
        Err(MetricError::InvalidInput(_))
    ));
    assert_eq!(
        compute(
            "operator_time_reclaimed_hours",
            1,
            reclaimed(u64::MAX, 0),
            0
        ),
        Err(MetricError::Overflow)
    );

    let burden = |baseline_hours_scaled, observed_hours_scaled| {
        make(MetricInputPayload::FieldReportingBurdenReduction(
            FieldReportingBurdenReductionPctInput {
                baseline_hours_scaled,
                observed_hours_scaled,
            },
        ))
    };
    let burden_run = compute(
        "field_reporting_burden_reduction_pct",
        1,
        burden(100_000, 25_000),
        0,
    )
    .unwrap();
    assert_eq!(burden_run.value.value, Some(750_000));
    assert_eq!(burden_run.value.unit, MetricUnit::Percent);
    assert_eq!(burden_run.value.scale, 4);
    assert_eq!(
        compute(
            "field_reporting_burden_reduction_pct",
            1,
            burden(100_000, 200_000),
            0
        )
        .unwrap()
        .value
        .value,
        Some(-1_000_000)
    );
    assert_eq!(
        compute(
            "field_reporting_burden_reduction_pct",
            1,
            burden(30_000, 10_000),
            0
        )
        .unwrap()
        .value
        .value,
        Some(666_667)
    );
    assert!(matches!(
        compute("field_reporting_burden_reduction_pct", 1, burden(0, 0), 0),
        Err(MetricError::InvalidInput(_))
    ));
    assert!(matches!(
        compute(
            "field_reporting_burden_reduction_pct",
            1,
            burden(100_000, 200_001),
            0
        ),
        Err(MetricError::InvalidInput(_))
    ));

    let aligned = |aligned_or_conditional_assessment_count, total_assessment_count| {
        make(MetricInputPayload::AlignedCapitalShare(
            AlignedCapitalSharePctInput {
                aligned_or_conditional_assessment_count,
                total_assessment_count,
            },
        ))
    };
    let aligned_run = compute("aligned_capital_share_pct", 1, aligned(3, 4), 0).unwrap();
    assert_eq!(aligned_run.value.value, Some(7_500));
    assert_eq!(aligned_run.value.unit, MetricUnit::Percent);
    assert_eq!(aligned_run.value.scale, 2);
    assert_eq!(
        compute("aligned_capital_share_pct", 1, aligned(1, 32), 0)
            .unwrap()
            .value
            .value,
        Some(312)
    );
    assert_eq!(
        compute("aligned_capital_share_pct", 1, aligned(3, 32), 0)
            .unwrap()
            .value
            .value,
        Some(938)
    );
    assert!(matches!(
        compute("aligned_capital_share_pct", 1, aligned(0, 0), 0),
        Err(MetricError::InvalidInput(_))
    ));
    assert!(matches!(
        compute("aligned_capital_share_pct", 1, aligned(2, 1), 0),
        Err(MetricError::InvalidInput(_))
    ));

    let extractive = |published_extractive_capital_risk_count| {
        make(MetricInputPayload::ExtractiveCapitalRiskCount(
            ExtractiveCapitalRiskCountInput {
                published_extractive_capital_risk_count,
            },
        ))
    };
    let extractive_run = compute("extractive_capital_risk_count", 1, extractive(2), 0).unwrap();
    assert_eq!(extractive_run.value.value, Some(2));
    assert_eq!(extractive_run.value.unit, MetricUnit::Count);
    assert_eq!(extractive_run.value.scale, 0);
    assert_eq!(
        compute("extractive_capital_risk_count", 1, extractive(0), 0)
            .unwrap()
            .value
            .value,
        Some(0)
    );
    assert!(matches!(
        compute("extractive_capital_risk_count", 1, extractive(u64::MAX), 0),
        Err(MetricError::Overflow)
    ));

    let representation = |represented_group_count, target_group_count| {
        make(MetricInputPayload::GovernanceRepresentationCoverage(
            GovernanceRepresentationCoveragePctInput {
                represented_group_count,
                target_group_count,
            },
        ))
    };
    let representation_run = compute(
        "governance_representation_coverage_pct",
        1,
        representation(3, 4),
        0,
    )
    .unwrap();
    assert_eq!(representation_run.value.value, Some(7_500));
    assert_eq!(representation_run.value.unit, MetricUnit::Percent);
    assert_eq!(representation_run.value.scale, 2);
    assert_eq!(
        compute(
            "governance_representation_coverage_pct",
            1,
            representation(1, 32),
            0
        )
        .unwrap()
        .value
        .value,
        Some(312)
    );
    assert_eq!(
        compute(
            "governance_representation_coverage_pct",
            1,
            representation(3, 32),
            0
        )
        .unwrap()
        .value
        .value,
        Some(938)
    );
    assert!(matches!(
        compute(
            "governance_representation_coverage_pct",
            1,
            representation(0, 0),
            0
        ),
        Err(MetricError::InvalidInput(_))
    ));
    assert!(matches!(
        compute(
            "governance_representation_coverage_pct",
            1,
            representation(2, 1),
            0
        ),
        Err(MetricError::InvalidInput(_))
    ));

    let stewardship = |published_land_stewardship_commitment_count| {
        make(MetricInputPayload::LandStewardshipCommitmentCount(
            LandStewardshipCommitmentCountInput {
                published_land_stewardship_commitment_count,
            },
        ))
    };
    let stewardship_run =
        compute("land_stewardship_commitment_count", 1, stewardship(5), 0).unwrap();
    assert_eq!(stewardship_run.value.value, Some(5));
    assert_eq!(stewardship_run.value.unit, MetricUnit::Count);
    assert_eq!(stewardship_run.value.scale, 0);
    assert_eq!(
        compute("land_stewardship_commitment_count", 1, stewardship(0), 0)
            .unwrap()
            .value
            .value,
        Some(0)
    );
    assert!(matches!(
        compute(
            "land_stewardship_commitment_count",
            1,
            stewardship(u64::MAX),
            0
        ),
        Err(MetricError::Overflow)
    ));
    assert!(matches!(
        compute("operator_time_reclaimed_hours", 1, aligned(1, 1), 0),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn ebf_rubric_metrics_match_confirmed_metadata() {
    use crate::model::{
        EbfAirQualityScoreInput, EbfBiodiversityScoreInput, EbfCarbonSequestrationScoreInput,
        EbfEquityCommunityScoreInput, EbfImplementationQualityScoreInput, EbfOverallScoreInput,
        EbfSoilHealthScoreInput, EbfWaterManagementScoreInput,
    };
    assert_eq!(MetricUnit::Score0To10.as_str(), "score_0_10");
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    let pillar_specs = [
        (
            "ebf_air_quality_score",
            FormulaId::EbfAirQualityScore,
            "ebf air quality score",
            85,
        ),
        (
            "ebf_water_management_score",
            FormulaId::EbfWaterManagementScore,
            "ebf water management score",
            72,
        ),
        (
            "ebf_soil_health_score",
            FormulaId::EbfSoilHealthScore,
            "ebf soil health score",
            68,
        ),
        (
            "ebf_biodiversity_score",
            FormulaId::EbfBiodiversityScore,
            "ebf biodiversity score",
            91,
        ),
        (
            "ebf_carbon_sequestration_score",
            FormulaId::EbfCarbonSequestrationScore,
            "ebf carbon sequestration score",
            44,
        ),
        (
            "ebf_equity_community_score",
            FormulaId::EbfEquityCommunityScore,
            "ebf equity community score",
            80,
        ),
        (
            "ebf_implementation_quality_score",
            FormulaId::EbfImplementationQualityScore,
            "ebf implementation quality score",
            77,
        ),
    ];
    for (metric_key, formula, _label, value) in pillar_specs {
        let spec = formula_spec(metric_key, 1).unwrap();
        assert_eq!(spec.formula, formula);
        assert_eq!(spec.unit, MetricUnit::Score0To10);
        assert_eq!(spec.scale, 1);
        let payload = match metric_key {
            "ebf_air_quality_score" => {
                make(MetricInputPayload::EbfAirQuality(EbfAirQualityScoreInput {
                    normalized_score_tenths: value,
                }))
            }
            "ebf_water_management_score" => make(MetricInputPayload::EbfWaterManagement(
                EbfWaterManagementScoreInput {
                    normalized_score_tenths: value,
                },
            )),
            "ebf_soil_health_score" => {
                make(MetricInputPayload::EbfSoilHealth(EbfSoilHealthScoreInput {
                    normalized_score_tenths: value,
                }))
            }
            "ebf_biodiversity_score" => make(MetricInputPayload::EbfBiodiversity(
                EbfBiodiversityScoreInput {
                    normalized_score_tenths: value,
                },
            )),
            "ebf_carbon_sequestration_score" => make(MetricInputPayload::EbfCarbonSequestration(
                EbfCarbonSequestrationScoreInput {
                    normalized_score_tenths: value,
                },
            )),
            "ebf_equity_community_score" => make(MetricInputPayload::EbfEquityCommunity(
                EbfEquityCommunityScoreInput {
                    normalized_score_tenths: value,
                },
            )),
            _ => make(MetricInputPayload::EbfImplementationQuality(
                EbfImplementationQualityScoreInput {
                    normalized_score_tenths: value,
                },
            )),
        };
        let run = compute(metric_key, 1, payload, 0).unwrap();
        assert_eq!(run.value.value, Some(value as i64));
        assert_eq!(run.value.unit, MetricUnit::Score0To10);
        assert_eq!(run.value.scale, 1);
    }
    let air_zero = compute(
        "ebf_air_quality_score",
        1,
        make(MetricInputPayload::EbfAirQuality(EbfAirQualityScoreInput {
            normalized_score_tenths: 0,
        })),
        0,
    )
    .unwrap();
    assert_eq!(air_zero.value.value, Some(0));
    let air_max = compute(
        "ebf_air_quality_score",
        1,
        make(MetricInputPayload::EbfAirQuality(EbfAirQualityScoreInput {
            normalized_score_tenths: 100,
        })),
        0,
    )
    .unwrap();
    assert_eq!(air_max.value.value, Some(100));
    assert_eq!(
        compute(
            "ebf_air_quality_score",
            1,
            make(MetricInputPayload::EbfAirQuality(EbfAirQualityScoreInput {
                normalized_score_tenths: 101,
            })),
            0,
        ),
        Err(MetricError::InvalidInput(
            "ebf air quality score must be between 0 and 10".to_owned()
        ))
    );
    let overall_run = compute(
        "ebf_overall_score",
        1,
        make(MetricInputPayload::EbfOverall(EbfOverallScoreInput {
            overall_score_tenths: 74,
        })),
        0,
    )
    .unwrap();
    assert_eq!(overall_run.value.value, Some(74));
    assert_eq!(overall_run.value.unit, MetricUnit::Score0To10);
    assert_eq!(overall_run.value.scale, 1);
    assert_eq!(
        compute(
            "ebf_overall_score",
            1,
            make(MetricInputPayload::EbfOverall(EbfOverallScoreInput {
                overall_score_tenths: 101,
            })),
            0,
        ),
        Err(MetricError::InvalidInput(
            "ebf overall score must be between 0 and 10".to_owned()
        ))
    );
    assert!(matches!(
        compute(
            "ebf_overall_score",
            1,
            make(MetricInputPayload::EbfAirQuality(EbfAirQualityScoreInput {
                normalized_score_tenths: 50,
            })),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn remaining_score_0_to_10_metrics_match_confirmed_metadata() {
    use crate::model::{
        BenefitDistributionTransparencyInput, CapitalProviderUtilityScoreInput,
        CommunityTrustSignalInput, OperatorCapabilityScoreInput, ScalingReadinessScoreInput,
        WorkerSafetySignalInput,
    };
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    let cases: Vec<(&str, FormulaId, MetricInput, i64)> = vec![
        (
            "benefit_distribution_transparency",
            FormulaId::BenefitDistributionTransparency,
            make(MetricInputPayload::BenefitDistributionTransparency(
                BenefitDistributionTransparencyInput {
                    normalized_score_tenths: 55,
                },
            )),
            55,
        ),
        (
            "community_trust_signal",
            FormulaId::CommunityTrustSignal,
            make(MetricInputPayload::CommunityTrustSignal(
                CommunityTrustSignalInput {
                    normalized_score_tenths: 63,
                },
            )),
            63,
        ),
        (
            "operator_capability_score",
            FormulaId::OperatorCapabilityScore,
            make(MetricInputPayload::OperatorCapabilityScore(
                OperatorCapabilityScoreInput {
                    normalized_score_tenths: 72,
                },
            )),
            72,
        ),
        (
            "worker_safety_signal",
            FormulaId::WorkerSafetySignal,
            make(MetricInputPayload::WorkerSafetySignal(
                WorkerSafetySignalInput {
                    normalized_score_tenths: 81,
                },
            )),
            81,
        ),
        (
            "scaling_readiness_score",
            FormulaId::ScalingReadinessScore,
            make(MetricInputPayload::ScalingReadinessScore(
                ScalingReadinessScoreInput {
                    normalized_score_tenths: 47,
                },
            )),
            47,
        ),
        (
            "capital_provider_utility_score",
            FormulaId::CapitalProviderUtilityScore,
            make(MetricInputPayload::CapitalProviderUtilityScore(
                CapitalProviderUtilityScoreInput {
                    normalized_score_tenths: 90,
                },
            )),
            90,
        ),
    ];
    for (metric_key, formula, payload, expected) in cases {
        let spec = formula_spec(metric_key, 1).unwrap();
        assert_eq!(spec.formula, formula);
        assert_eq!(spec.unit, MetricUnit::Score0To10);
        assert_eq!(spec.scale, 1);
        let run = compute(metric_key, 1, payload, 0).unwrap();
        assert_eq!(run.value.value, Some(expected));
        assert_eq!(run.value.unit, MetricUnit::Score0To10);
        assert_eq!(run.value.scale, 1);
    }
    let zero = compute(
        "benefit_distribution_transparency",
        1,
        make(MetricInputPayload::BenefitDistributionTransparency(
            BenefitDistributionTransparencyInput {
                normalized_score_tenths: 0,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(zero.value.value, Some(0));
    let max = compute(
        "capital_provider_utility_score",
        1,
        make(MetricInputPayload::CapitalProviderUtilityScore(
            CapitalProviderUtilityScoreInput {
                normalized_score_tenths: 100,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(max.value.value, Some(100));
    let invalid = vec![
        (
            "benefit_distribution_transparency",
            MetricInputPayload::BenefitDistributionTransparency(
                BenefitDistributionTransparencyInput {
                    normalized_score_tenths: 101,
                },
            ),
            "benefit distribution transparency must be between 0 and 10",
        ),
        (
            "community_trust_signal",
            MetricInputPayload::CommunityTrustSignal(CommunityTrustSignalInput {
                normalized_score_tenths: 101,
            }),
            "community trust signal must be between 0 and 10",
        ),
        (
            "operator_capability_score",
            MetricInputPayload::OperatorCapabilityScore(OperatorCapabilityScoreInput {
                normalized_score_tenths: 101,
            }),
            "operator capability score must be between 0 and 10",
        ),
        (
            "worker_safety_signal",
            MetricInputPayload::WorkerSafetySignal(WorkerSafetySignalInput {
                normalized_score_tenths: 101,
            }),
            "worker safety signal must be between 0 and 10",
        ),
        (
            "scaling_readiness_score",
            MetricInputPayload::ScalingReadinessScore(ScalingReadinessScoreInput {
                normalized_score_tenths: 101,
            }),
            "scaling readiness score must be between 0 and 10",
        ),
        (
            "capital_provider_utility_score",
            MetricInputPayload::CapitalProviderUtilityScore(CapitalProviderUtilityScoreInput {
                normalized_score_tenths: 101,
            }),
            "capital provider utility score must be between 0 and 10",
        ),
    ];
    for (metric_key, payload, message) in invalid {
        assert_eq!(
            compute(metric_key, 1, make(payload), 0),
            Err(MetricError::InvalidInput(message.to_owned()))
        );
    }
    assert!(compute(
        "scaling_readiness_score",
        1,
        make(MetricInputPayload::ScalingReadinessScore(
            ScalingReadinessScoreInput {
                normalized_score_tenths: 50,
            },
        )),
        0,
    )
    .is_ok());
    assert!(matches!(
        compute(
            "scaling_readiness_score",
            1,
            make(MetricInputPayload::CommunityTrustSignal(
                CommunityTrustSignalInput {
                    normalized_score_tenths: 50,
                },
            )),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn gnh_batch_seven_metrics_match_confirmed_metadata() {
    use crate::model::{
        CulturalPreservationActivityCountInput, FoundationalWellbeingScoreInput,
        GnhAlignmentScoreInput, LocalLanguageAccessCoveragePctInput, PeaceAndSafetySignalInput,
        RenewableEnergySharePctInput, VulnerableGroupAccessCoveragePctInput,
    };
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    let score_cases: Vec<(&str, FormulaId, MetricInput, i64)> = vec![
        (
            "gnh_alignment_score",
            FormulaId::GnhAlignmentScore,
            make(MetricInputPayload::GnhAlignmentScore(
                GnhAlignmentScoreInput {
                    normalized_score_tenths: 82,
                },
            )),
            82,
        ),
        (
            "foundational_wellbeing_score",
            FormulaId::FoundationalWellbeingScore,
            make(MetricInputPayload::FoundationalWellbeingScore(
                FoundationalWellbeingScoreInput {
                    normalized_score_tenths: 74,
                },
            )),
            74,
        ),
        (
            "peace_and_safety_signal",
            FormulaId::PeaceAndSafetySignal,
            make(MetricInputPayload::PeaceAndSafetySignal(
                PeaceAndSafetySignalInput {
                    normalized_score_tenths: 68,
                },
            )),
            68,
        ),
    ];
    for (metric_key, formula, payload, expected) in score_cases {
        let spec = formula_spec(metric_key, 1).unwrap();
        assert_eq!(spec.formula, formula);
        assert_eq!(spec.unit, MetricUnit::Score0To10);
        assert_eq!(spec.scale, 1);
        let run = compute(metric_key, 1, payload, 0).unwrap();
        assert_eq!(run.value.value, Some(expected));
        assert_eq!(run.value.unit, MetricUnit::Score0To10);
        assert_eq!(run.value.scale, 1);
    }
    let count_spec = formula_spec("cultural_preservation_activity_count", 1).unwrap();
    assert_eq!(
        count_spec.formula,
        FormulaId::CulturalPreservationActivityCount
    );
    assert_eq!(count_spec.unit, MetricUnit::Count);
    assert_eq!(count_spec.scale, 0);
    let count_run = compute(
        "cultural_preservation_activity_count",
        1,
        make(MetricInputPayload::CulturalPreservationActivityCount(
            CulturalPreservationActivityCountInput {
                published_cultural_preservation_plan_count: 5,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(count_run.value.value, Some(5));
    assert_eq!(
        compute(
            "cultural_preservation_activity_count",
            1,
            make(MetricInputPayload::CulturalPreservationActivityCount(
                CulturalPreservationActivityCountInput {
                    published_cultural_preservation_plan_count: u64::MAX,
                },
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    let percent_cases: Vec<(&str, FormulaId, MetricInput, i64)> = vec![
        (
            "local_language_access_coverage_pct",
            FormulaId::LocalLanguageAccessCoveragePct,
            make(MetricInputPayload::LocalLanguageAccessCoverage(
                LocalLanguageAccessCoveragePctInput {
                    local_language_accessible_workflows: 3,
                    target_workflows: 8,
                },
            )),
            3750,
        ),
        (
            "renewable_energy_share_pct",
            FormulaId::RenewableEnergySharePct,
            make(MetricInputPayload::RenewableEnergyShare(
                RenewableEnergySharePctInput {
                    renewable_kwh: 1,
                    total_energy_kwh: 3,
                },
            )),
            3333,
        ),
        (
            "vulnerable_group_access_coverage_pct",
            FormulaId::VulnerableGroupAccessCoveragePct,
            make(MetricInputPayload::VulnerableGroupAccessCoverage(
                VulnerableGroupAccessCoveragePctInput {
                    addressed_access_barriers: 7,
                    identified_access_barriers: 9,
                },
            )),
            7778,
        ),
    ];
    for (metric_key, formula, payload, expected) in percent_cases {
        let spec = formula_spec(metric_key, 1).unwrap();
        assert_eq!(spec.formula, formula);
        assert_eq!(spec.unit, MetricUnit::Percent);
        assert_eq!(spec.scale, 2);
        let run = compute(metric_key, 1, payload, 0).unwrap();
        assert_eq!(run.value.value, Some(expected));
        assert_eq!(run.value.unit, MetricUnit::Percent);
        assert_eq!(run.value.scale, 2);
    }
    let invalid_scores = vec![
        (
            "gnh_alignment_score",
            MetricInputPayload::GnhAlignmentScore(GnhAlignmentScoreInput {
                normalized_score_tenths: 101,
            }),
            "gnh alignment score must be between 0 and 10",
        ),
        (
            "foundational_wellbeing_score",
            MetricInputPayload::FoundationalWellbeingScore(FoundationalWellbeingScoreInput {
                normalized_score_tenths: 101,
            }),
            "foundational wellbeing score must be between 0 and 10",
        ),
        (
            "peace_and_safety_signal",
            MetricInputPayload::PeaceAndSafetySignal(PeaceAndSafetySignalInput {
                normalized_score_tenths: 101,
            }),
            "peace and safety signal must be between 0 and 10",
        ),
    ];
    for (metric_key, payload, message) in invalid_scores {
        assert_eq!(
            compute(metric_key, 1, make(payload), 0),
            Err(MetricError::InvalidInput(message.to_owned()))
        );
    }
    assert_eq!(
        compute(
            "local_language_access_coverage_pct",
            1,
            make(MetricInputPayload::LocalLanguageAccessCoverage(
                LocalLanguageAccessCoveragePctInput {
                    local_language_accessible_workflows: 1,
                    target_workflows: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "local language access target workflows must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "local_language_access_coverage_pct",
            1,
            make(MetricInputPayload::LocalLanguageAccessCoverage(
                LocalLanguageAccessCoveragePctInput {
                    local_language_accessible_workflows: 2,
                    target_workflows: 1,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "accessible workflows cannot exceed target workflows".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "renewable_energy_share_pct",
            1,
            make(MetricInputPayload::RenewableEnergyShare(
                RenewableEnergySharePctInput {
                    renewable_kwh: 1,
                    total_energy_kwh: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "renewable energy total energy must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "renewable_energy_share_pct",
            1,
            make(MetricInputPayload::RenewableEnergyShare(
                RenewableEnergySharePctInput {
                    renewable_kwh: 2,
                    total_energy_kwh: 1,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "renewable energy cannot exceed total energy".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "vulnerable_group_access_coverage_pct",
            1,
            make(MetricInputPayload::VulnerableGroupAccessCoverage(
                VulnerableGroupAccessCoveragePctInput {
                    addressed_access_barriers: 1,
                    identified_access_barriers: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "vulnerable access identified barriers must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "vulnerable_group_access_coverage_pct",
            1,
            make(MetricInputPayload::VulnerableGroupAccessCoverage(
                VulnerableGroupAccessCoveragePctInput {
                    addressed_access_barriers: 2,
                    identified_access_barriers: 1,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "addressed access barriers cannot exceed identified access barriers".to_owned()
        ))
    );
    assert!(matches!(
        compute(
            "gnh_alignment_score",
            1,
            make(MetricInputPayload::CulturalPreservationActivityCount(
                CulturalPreservationActivityCountInput {
                    published_cultural_preservation_plan_count: 1,
                },
            )),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn regenerative_batch_eight_metrics_match_confirmed_metadata() {
    use crate::model::{
        AdaptiveStewardshipActionCompletionPctInput, CommunityGovernanceParticipationPctInput,
        HectaresRestoredInput, ReplicationReadinessScoreInput, TreeSurvivalRatePctInput,
    };
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    let percent_cases: Vec<(&str, FormulaId, MetricInput, i64)> = vec![
        (
            "tree_survival_rate_pct",
            FormulaId::TreeSurvivalRatePct,
            make(MetricInputPayload::TreeSurvivalRate(
                TreeSurvivalRatePctInput {
                    trees_surviving_count: 7,
                    trees_planted_count: 9,
                },
            )),
            7778,
        ),
        (
            "community_governance_participation_pct",
            FormulaId::CommunityGovernanceParticipationPct,
            make(MetricInputPayload::CommunityGovernanceParticipation(
                CommunityGovernanceParticipationPctInput {
                    represented_groups: 3,
                    target_groups: 8,
                },
            )),
            3750,
        ),
        (
            "adaptive_stewardship_action_completion_pct",
            FormulaId::AdaptiveStewardshipActionCompletionPct,
            make(MetricInputPayload::AdaptiveStewardshipActionCompletion(
                AdaptiveStewardshipActionCompletionPctInput {
                    completed_corrective_actions: 5,
                    corrective_actions: 8,
                },
            )),
            6250,
        ),
    ];
    for (metric_key, formula, payload, expected) in percent_cases {
        let spec = formula_spec(metric_key, 1).unwrap();
        assert_eq!(spec.formula, formula);
        assert_eq!(spec.unit, MetricUnit::Percent);
        assert_eq!(spec.scale, 2);
        let run = compute(metric_key, 1, payload, 0).unwrap();
        assert_eq!(run.value.value, Some(expected));
        assert_eq!(run.value.unit, MetricUnit::Percent);
        assert_eq!(run.value.scale, 2);
    }
    let readiness_spec = formula_spec("replication_readiness_score", 1).unwrap();
    assert_eq!(readiness_spec.formula, FormulaId::ReplicationReadinessScore);
    assert_eq!(readiness_spec.unit, MetricUnit::Score0To10);
    assert_eq!(readiness_spec.scale, 1);
    let readiness_run = compute(
        "replication_readiness_score",
        1,
        make(MetricInputPayload::ReplicationReadinessScore(
            ReplicationReadinessScoreInput {
                normalized_score_tenths: 77,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(readiness_run.value.value, Some(77));
    assert_eq!(
        compute(
            "replication_readiness_score",
            1,
            make(MetricInputPayload::ReplicationReadinessScore(
                ReplicationReadinessScoreInput {
                    normalized_score_tenths: 101,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "replication readiness score must be between 0 and 10".to_owned()
        ))
    );
    let hectares_spec = formula_spec("hectares_restored", 1).unwrap();
    assert_eq!(hectares_spec.formula, FormulaId::HectaresRestored);
    assert_eq!(hectares_spec.unit, MetricUnit::Hectares);
    assert_eq!(hectares_spec.unit.as_str(), "hectares");
    assert_eq!(hectares_spec.scale, 4);
    let hectares_run = compute(
        "hectares_restored",
        1,
        make(MetricInputPayload::HectaresRestored(
            HectaresRestoredInput {
                hectares_restored_scaled: 13_838,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(hectares_run.value.value, Some(13_838));
    assert_eq!(hectares_run.value.unit, MetricUnit::Hectares);
    assert_eq!(hectares_run.value.scale, 4);
    assert_eq!(
        compute(
            "hectares_restored",
            1,
            make(MetricInputPayload::HectaresRestored(
                HectaresRestoredInput {
                    hectares_restored_scaled: u64::MAX,
                }
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    let invalid = vec![
        (
            "tree_survival_rate_pct",
            MetricInputPayload::TreeSurvivalRate(TreeSurvivalRatePctInput {
                trees_surviving_count: 1,
                trees_planted_count: 0,
            }),
            "tree survival planted count must be positive",
        ),
        (
            "tree_survival_rate_pct",
            MetricInputPayload::TreeSurvivalRate(TreeSurvivalRatePctInput {
                trees_surviving_count: 2,
                trees_planted_count: 1,
            }),
            "surviving trees cannot exceed planted trees",
        ),
        (
            "community_governance_participation_pct",
            MetricInputPayload::CommunityGovernanceParticipation(
                CommunityGovernanceParticipationPctInput {
                    represented_groups: 1,
                    target_groups: 0,
                },
            ),
            "community governance target groups must be positive",
        ),
        (
            "community_governance_participation_pct",
            MetricInputPayload::CommunityGovernanceParticipation(
                CommunityGovernanceParticipationPctInput {
                    represented_groups: 2,
                    target_groups: 1,
                },
            ),
            "represented groups cannot exceed target groups",
        ),
        (
            "adaptive_stewardship_action_completion_pct",
            MetricInputPayload::AdaptiveStewardshipActionCompletion(
                AdaptiveStewardshipActionCompletionPctInput {
                    completed_corrective_actions: 1,
                    corrective_actions: 0,
                },
            ),
            "adaptive stewardship corrective actions must be positive",
        ),
        (
            "adaptive_stewardship_action_completion_pct",
            MetricInputPayload::AdaptiveStewardshipActionCompletion(
                AdaptiveStewardshipActionCompletionPctInput {
                    completed_corrective_actions: 2,
                    corrective_actions: 1,
                },
            ),
            "completed corrective actions cannot exceed corrective actions",
        ),
    ];
    for (metric_key, payload, message) in invalid {
        assert_eq!(
            compute(metric_key, 1, make(payload), 0),
            Err(MetricError::InvalidInput(message.to_owned()))
        );
    }
    assert!(compute(
        "hectares_restored",
        1,
        make(MetricInputPayload::HectaresRestored(
            HectaresRestoredInput {
                hectares_restored_scaled: 1,
            }
        )),
        0,
    )
    .is_ok());
    assert!(matches!(
        compute(
            "hectares_restored",
            1,
            make(MetricInputPayload::ReplicationReadinessScore(
                ReplicationReadinessScoreInput {
                    normalized_score_tenths: 1,
                },
            )),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn ecological_modeling_batch_nine_metrics_match_confirmed_metadata() {
    use crate::model::{
        EcologicalInteractionCountInput, EnergyFlowEfficiencyPctInput,
        PopulationStabilityIndexInput, TrophicBalanceIndexInput,
    };
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    let count_spec = formula_spec("ecological_interaction_count", 1).unwrap();
    assert_eq!(count_spec.formula, FormulaId::EcologicalInteractionCount);
    assert_eq!(count_spec.unit, MetricUnit::Count);
    assert_eq!(count_spec.scale, 0);
    let count_run = compute(
        "ecological_interaction_count",
        1,
        make(MetricInputPayload::EcologicalInteractionCount(
            EcologicalInteractionCountInput {
                published_ecological_interaction_count: 5,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(count_run.value.value, Some(5));
    assert_eq!(
        compute(
            "ecological_interaction_count",
            1,
            make(MetricInputPayload::EcologicalInteractionCount(
                EcologicalInteractionCountInput {
                    published_ecological_interaction_count: u64::MAX,
                },
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    let trophic_spec = formula_spec("trophic_balance_index", 1).unwrap();
    assert_eq!(trophic_spec.formula, FormulaId::TrophicBalanceIndex);
    assert_eq!(trophic_spec.unit, MetricUnit::Ratio);
    assert_eq!(trophic_spec.scale, 4);
    let trophic_run = compute(
        "trophic_balance_index",
        1,
        make(MetricInputPayload::TrophicBalance(
            TrophicBalanceIndexInput {
                mutualism_count: 3,
                competition_count: 5,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(trophic_run.value.value, Some(3750));
    assert_eq!(trophic_run.value.unit, MetricUnit::Ratio);
    assert_eq!(trophic_run.value.scale, 4);
    assert_eq!(
        compute(
            "trophic_balance_index",
            1,
            make(MetricInputPayload::TrophicBalance(
                TrophicBalanceIndexInput {
                    mutualism_count: 0,
                    competition_count: 0,
                }
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "trophic balance total interaction count must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "trophic_balance_index",
            1,
            make(MetricInputPayload::TrophicBalance(
                TrophicBalanceIndexInput {
                    mutualism_count: u64::MAX,
                    competition_count: 1,
                }
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    let energy_spec = formula_spec("energy_flow_efficiency_pct", 1).unwrap();
    assert_eq!(energy_spec.formula, FormulaId::EnergyFlowEfficiencyPct);
    assert_eq!(energy_spec.unit, MetricUnit::Percent);
    assert_eq!(energy_spec.scale, 2);
    let energy_run = compute(
        "energy_flow_efficiency_pct",
        1,
        make(MetricInputPayload::EnergyFlowEfficiency(
            EnergyFlowEfficiencyPctInput {
                total_conversion_efficiency_pct_hundredths: 1_687,
                measurement_count: 3,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(energy_run.value.value, Some(562));
    assert_eq!(energy_run.value.unit, MetricUnit::Percent);
    assert_eq!(energy_run.value.scale, 2);
    assert_eq!(
        compute(
            "energy_flow_efficiency_pct",
            1,
            make(MetricInputPayload::EnergyFlowEfficiency(
                EnergyFlowEfficiencyPctInput {
                    total_conversion_efficiency_pct_hundredths: 10,
                    measurement_count: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "energy flow efficiency measurement count must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "energy_flow_efficiency_pct",
            1,
            make(MetricInputPayload::EnergyFlowEfficiency(
                EnergyFlowEfficiencyPctInput {
                    total_conversion_efficiency_pct_hundredths: 20_002,
                    measurement_count: 2,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "energy flow efficiency percentage must be between 0 and 100".to_owned()
        ))
    );
    let stability_spec = formula_spec("population_stability_index", 1).unwrap();
    assert_eq!(stability_spec.formula, FormulaId::PopulationStabilityIndex);
    assert_eq!(stability_spec.unit, MetricUnit::Index);
    assert_eq!(stability_spec.unit.as_str(), "index");
    assert_eq!(stability_spec.scale, 4);
    let stability_run = compute(
        "population_stability_index",
        1,
        make(MetricInputPayload::PopulationStability(
            PopulationStabilityIndexInput {
                population_stddev_scaled: 1_500_000,
                population_mean_scaled: 12_000_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(stability_run.value.value, Some(1250));
    assert_eq!(stability_run.value.unit, MetricUnit::Index);
    assert_eq!(stability_run.value.scale, 4);
    assert_eq!(
        compute(
            "population_stability_index",
            1,
            make(MetricInputPayload::PopulationStability(
                PopulationStabilityIndexInput {
                    population_stddev_scaled: 1,
                    population_mean_scaled: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "population stability mean population must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "population_stability_index",
            1,
            make(MetricInputPayload::PopulationStability(
                PopulationStabilityIndexInput {
                    population_stddev_scaled: u64::MAX,
                    population_mean_scaled: 1,
                },
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    assert!(matches!(
        compute(
            "trophic_balance_index",
            1,
            make(MetricInputPayload::EcologicalInteractionCount(
                EcologicalInteractionCountInput {
                    published_ecological_interaction_count: 1,
                },
            )),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn ecological_modeling_v2_batch_ten_metrics_match_confirmed_metadata() {
    use crate::model::{
        BiocontrolEffectivenessPctInput, LaborEfficiencyKgPerHourInput,
        PestOutbreakProbabilityInput, ResourceIntensityIndexInput,
    };
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    let pest_spec = formula_spec("pest_outbreak_probability", 1).unwrap();
    assert_eq!(pest_spec.formula, FormulaId::PestOutbreakProbability);
    assert_eq!(pest_spec.unit, MetricUnit::Percent);
    assert_eq!(pest_spec.scale, 2);
    let pest_run = compute(
        "pest_outbreak_probability",
        1,
        make(MetricInputPayload::PestOutbreakProbability(
            PestOutbreakProbabilityInput {
                total_outbreak_probability_pct_hundredths: 11_500,
                observation_count: 3,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(pest_run.value.value, Some(3833));
    assert_eq!(pest_run.value.unit, MetricUnit::Percent);
    assert_eq!(
        compute(
            "pest_outbreak_probability",
            1,
            make(MetricInputPayload::PestOutbreakProbability(
                PestOutbreakProbabilityInput {
                    total_outbreak_probability_pct_hundredths: 10,
                    observation_count: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "pest outbreak probability observation count must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "pest_outbreak_probability",
            1,
            make(MetricInputPayload::PestOutbreakProbability(
                PestOutbreakProbabilityInput {
                    total_outbreak_probability_pct_hundredths: 30_002,
                    observation_count: 3,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "pest outbreak probability percentage must be between 0 and 100".to_owned()
        ))
    );
    let bio_spec = formula_spec("biocontrol_effectiveness_pct", 1).unwrap();
    assert_eq!(bio_spec.formula, FormulaId::BiocontrolEffectivenessPct);
    assert_eq!(bio_spec.unit, MetricUnit::Percent);
    assert_eq!(bio_spec.scale, 2);
    let bio_run = compute(
        "biocontrol_effectiveness_pct",
        1,
        make(MetricInputPayload::BiocontrolEffectiveness(
            BiocontrolEffectivenessPctInput {
                total_pest_reduction_pct_hundredths: 11_000,
                release_count: 2,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(bio_run.value.value, Some(5500));
    assert_eq!(
        compute(
            "biocontrol_effectiveness_pct",
            1,
            make(MetricInputPayload::BiocontrolEffectiveness(
                BiocontrolEffectivenessPctInput {
                    total_pest_reduction_pct_hundredths: 10,
                    release_count: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "biocontrol effectiveness release count must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "biocontrol_effectiveness_pct",
            1,
            make(MetricInputPayload::BiocontrolEffectiveness(
                BiocontrolEffectivenessPctInput {
                    total_pest_reduction_pct_hundredths: 20_002,
                    release_count: 2,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "biocontrol effectiveness percentage must be between 0 and 100".to_owned()
        ))
    );
    let labor_spec = formula_spec("labor_efficiency_kg_per_hour", 1).unwrap();
    assert_eq!(labor_spec.formula, FormulaId::LaborEfficiencyKgPerHour);
    assert_eq!(labor_spec.unit, MetricUnit::KilogramsPerHour);
    assert_eq!(labor_spec.unit.as_str(), "kg_per_hour");
    assert_eq!(labor_spec.scale, 4);
    let labor_run = compute(
        "labor_efficiency_kg_per_hour",
        1,
        make(MetricInputPayload::LaborEfficiency(
            LaborEfficiencyKgPerHourInput {
                total_harvest_kg_hundredths: 123_400,
                total_labor_hours_hundredths: 10_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(labor_run.value.value, Some(123_400));
    assert_eq!(labor_run.value.unit, MetricUnit::KilogramsPerHour);
    assert_eq!(labor_run.value.scale, 4);
    assert_eq!(
        compute(
            "labor_efficiency_kg_per_hour",
            1,
            make(MetricInputPayload::LaborEfficiency(
                LaborEfficiencyKgPerHourInput {
                    total_harvest_kg_hundredths: 100,
                    total_labor_hours_hundredths: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "labor efficiency labor hours must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "labor_efficiency_kg_per_hour",
            1,
            make(MetricInputPayload::LaborEfficiency(
                LaborEfficiencyKgPerHourInput {
                    total_harvest_kg_hundredths: u64::MAX,
                    total_labor_hours_hundredths: 1,
                },
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    let resource_spec = formula_spec("resource_intensity_index", 1).unwrap();
    assert_eq!(resource_spec.formula, FormulaId::ResourceIntensityIndex);
    assert_eq!(resource_spec.unit, MetricUnit::Index);
    assert_eq!(resource_spec.scale, 4);
    let resource_run = compute(
        "resource_intensity_index",
        1,
        make(MetricInputPayload::ResourceIntensity(
            ResourceIntensityIndexInput {
                total_energy_kwh_scaled: 450_000,
                total_water_liters_scaled: 150_000_000,
                total_harvest_kg_scaled: 10_000_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(resource_run.value.value, Some(600));
    assert_eq!(resource_run.value.unit, MetricUnit::Index);
    assert_eq!(
        compute(
            "resource_intensity_index",
            1,
            make(MetricInputPayload::ResourceIntensity(
                ResourceIntensityIndexInput {
                    total_energy_kwh_scaled: 1,
                    total_water_liters_scaled: 1,
                    total_harvest_kg_scaled: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "resource intensity harvest quantity must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "resource_intensity_index",
            1,
            make(MetricInputPayload::ResourceIntensity(
                ResourceIntensityIndexInput {
                    total_energy_kwh_scaled: u64::MAX,
                    total_water_liters_scaled: 1,
                    total_harvest_kg_scaled: 1,
                },
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    assert!(matches!(
        compute(
            "resource_intensity_index",
            1,
            make(MetricInputPayload::PestOutbreakProbability(
                PestOutbreakProbabilityInput {
                    total_outbreak_probability_pct_hundredths: 1,
                    observation_count: 1,
                },
            )),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn gap_closures_batch_eleven_metrics_match_confirmed_metadata() {
    use crate::model::{
        RainfallIrrigationDeltaMmInput, SpeciesRichnessPerHectareInput, YieldDeltaKgInput,
    };
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    let yield_spec = formula_spec("yield_delta_kg", 1).unwrap();
    assert_eq!(yield_spec.formula, FormulaId::YieldDeltaKg);
    assert_eq!(yield_spec.unit, MetricUnit::Kilograms);
    assert_eq!(yield_spec.unit.as_str(), "kg");
    assert_eq!(yield_spec.scale, 4);
    let yield_run = compute(
        "yield_delta_kg",
        1,
        make(MetricInputPayload::YieldDelta(YieldDeltaKgInput {
            actual_yield_kg_scaled: 1_250_000,
            expected_yield_kg_scaled: 1_000_000,
        })),
        0,
    )
    .unwrap();
    assert_eq!(yield_run.value.value, Some(250_000));
    assert_eq!(yield_run.value.unit, MetricUnit::Kilograms);
    assert_eq!(yield_run.value.scale, 4);
    let negative_yield_run = compute(
        "yield_delta_kg",
        1,
        make(MetricInputPayload::YieldDelta(YieldDeltaKgInput {
            actual_yield_kg_scaled: 500_000,
            expected_yield_kg_scaled: 750_000,
        })),
        0,
    )
    .unwrap();
    assert_eq!(negative_yield_run.value.value, Some(-250_000));
    assert_eq!(
        compute(
            "yield_delta_kg",
            1,
            make(MetricInputPayload::YieldDelta(YieldDeltaKgInput {
                actual_yield_kg_scaled: u64::MAX,
                expected_yield_kg_scaled: 1,
            })),
            0,
        ),
        Err(MetricError::Overflow)
    );
    let species_spec = formula_spec("species_richness_per_ha", 1).unwrap();
    assert_eq!(species_spec.formula, FormulaId::SpeciesRichnessPerHectare);
    assert_eq!(species_spec.unit, MetricUnit::SpeciesPerHectare);
    assert_eq!(species_spec.unit.as_str(), "species_per_ha");
    assert_eq!(species_spec.scale, 2);
    let species_run = compute(
        "species_richness_per_ha",
        1,
        make(MetricInputPayload::SpeciesRichness(
            SpeciesRichnessPerHectareInput {
                distinct_species_count: 10,
                total_plot_area_hectares_scaled: 25_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(species_run.value.value, Some(400));
    assert_eq!(species_run.value.unit, MetricUnit::SpeciesPerHectare);
    let species_half_even_down = compute(
        "species_richness_per_ha",
        1,
        make(MetricInputPayload::SpeciesRichness(
            SpeciesRichnessPerHectareInput {
                distinct_species_count: 1,
                total_plot_area_hectares_scaled: 16_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(species_half_even_down.value.value, Some(62));
    let species_half_even_up = compute(
        "species_richness_per_ha",
        1,
        make(MetricInputPayload::SpeciesRichness(
            SpeciesRichnessPerHectareInput {
                distinct_species_count: 3,
                total_plot_area_hectares_scaled: 16_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(species_half_even_up.value.value, Some(188));
    assert_eq!(
        compute(
            "species_richness_per_ha",
            1,
            make(MetricInputPayload::SpeciesRichness(
                SpeciesRichnessPerHectareInput {
                    distinct_species_count: 10,
                    total_plot_area_hectares_scaled: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "species richness plot area must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "species_richness_per_ha",
            1,
            make(MetricInputPayload::SpeciesRichness(
                SpeciesRichnessPerHectareInput {
                    distinct_species_count: u64::MAX,
                    total_plot_area_hectares_scaled: 1,
                },
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    let rainfall_spec = formula_spec("rainfall_irrigation_delta_mm", 1).unwrap();
    assert_eq!(rainfall_spec.formula, FormulaId::RainfallIrrigationDeltaMm);
    assert_eq!(rainfall_spec.unit, MetricUnit::Millimetres);
    assert_eq!(rainfall_spec.unit.as_str(), "mm");
    assert_eq!(rainfall_spec.scale, 2);
    let rainfall_run = compute(
        "rainfall_irrigation_delta_mm",
        1,
        make(MetricInputPayload::RainfallIrrigationDelta(
            RainfallIrrigationDeltaMmInput {
                rainfall_mm_hundredths: 12_000,
                irrigation_mm_hundredths: 5_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(rainfall_run.value.value, Some(7_000));
    assert_eq!(rainfall_run.value.unit, MetricUnit::Millimetres);
    let negative_rainfall_run = compute(
        "rainfall_irrigation_delta_mm",
        1,
        make(MetricInputPayload::RainfallIrrigationDelta(
            RainfallIrrigationDeltaMmInput {
                rainfall_mm_hundredths: 4_000,
                irrigation_mm_hundredths: 8_500,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(negative_rainfall_run.value.value, Some(-4_500));
    assert_eq!(
        compute(
            "rainfall_irrigation_delta_mm",
            1,
            make(MetricInputPayload::RainfallIrrigationDelta(
                RainfallIrrigationDeltaMmInput {
                    rainfall_mm_hundredths: u64::MAX,
                    irrigation_mm_hundredths: 0,
                },
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    assert!(matches!(
        compute(
            "rainfall_irrigation_delta_mm",
            1,
            make(MetricInputPayload::SpeciesRichness(
                SpeciesRichnessPerHectareInput {
                    distinct_species_count: 1,
                    total_plot_area_hectares_scaled: 10_000,
                },
            )),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn remaining_gaps_batch_twelve_metrics_match_confirmed_metadata() {
    use crate::model::{
        DecompositionRatePctPerDayInput, FeedConversionRatioInput, LeafLitterRateKgPerDayInput,
        PredationRatePerDayInput, RewardCalibrationScoreInput, TokenRewardsPerEpochInput,
    };
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    let leaf_spec = formula_spec("leaf_litter_rate_kg_per_day", 1).unwrap();
    assert_eq!(leaf_spec.formula, FormulaId::LeafLitterRateKgPerDay);
    assert_eq!(leaf_spec.unit, MetricUnit::KilogramsPerDay);
    assert_eq!(leaf_spec.unit.as_str(), "kg_per_day");
    assert_eq!(leaf_spec.scale, 4);
    let leaf_run = compute(
        "leaf_litter_rate_kg_per_day",
        1,
        make(MetricInputPayload::LeafLitterRate(
            LeafLitterRateKgPerDayInput {
                total_litter_rate_kg_per_day_scaled: 25_000,
                measurement_count: 2,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(leaf_run.value.value, Some(12_500));
    let leaf_half_even_down = compute(
        "leaf_litter_rate_kg_per_day",
        1,
        make(MetricInputPayload::LeafLitterRate(
            LeafLitterRateKgPerDayInput {
                total_litter_rate_kg_per_day_scaled: 1,
                measurement_count: 2,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(leaf_half_even_down.value.value, Some(0));
    let leaf_half_even_up = compute(
        "leaf_litter_rate_kg_per_day",
        1,
        make(MetricInputPayload::LeafLitterRate(
            LeafLitterRateKgPerDayInput {
                total_litter_rate_kg_per_day_scaled: 3,
                measurement_count: 2,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(leaf_half_even_up.value.value, Some(2));
    assert_eq!(
        compute(
            "leaf_litter_rate_kg_per_day",
            1,
            make(MetricInputPayload::LeafLitterRate(
                LeafLitterRateKgPerDayInput {
                    total_litter_rate_kg_per_day_scaled: 1,
                    measurement_count: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "leaf litter measurement count must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "leaf_litter_rate_kg_per_day",
            1,
            make(MetricInputPayload::LeafLitterRate(
                LeafLitterRateKgPerDayInput {
                    total_litter_rate_kg_per_day_scaled: u64::MAX,
                    measurement_count: 1,
                },
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    let feed_spec = formula_spec("feed_conversion_ratio", 1).unwrap();
    assert_eq!(feed_spec.formula, FormulaId::FeedConversionRatio);
    assert_eq!(feed_spec.unit, MetricUnit::Ratio);
    assert_eq!(feed_spec.scale, 4);
    let feed_run = compute(
        "feed_conversion_ratio",
        1,
        make(MetricInputPayload::FeedConversionRatio(
            FeedConversionRatioInput {
                total_feed_kg_scaled: 8_000_000,
                total_weight_gain_kg_scaled: 2_500_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(feed_run.value.value, Some(32_000));
    let feed_half_even_down = compute(
        "feed_conversion_ratio",
        1,
        make(MetricInputPayload::FeedConversionRatio(
            FeedConversionRatioInput {
                total_feed_kg_scaled: 1,
                total_weight_gain_kg_scaled: 32,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(feed_half_even_down.value.value, Some(312));
    let feed_half_even_up = compute(
        "feed_conversion_ratio",
        1,
        make(MetricInputPayload::FeedConversionRatio(
            FeedConversionRatioInput {
                total_feed_kg_scaled: 3,
                total_weight_gain_kg_scaled: 32,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(feed_half_even_up.value.value, Some(938));
    assert_eq!(
        compute(
            "feed_conversion_ratio",
            1,
            make(MetricInputPayload::FeedConversionRatio(
                FeedConversionRatioInput {
                    total_feed_kg_scaled: 1,
                    total_weight_gain_kg_scaled: 0,
                }
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "feed conversion weight gain must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "feed_conversion_ratio",
            1,
            make(MetricInputPayload::FeedConversionRatio(
                FeedConversionRatioInput {
                    total_feed_kg_scaled: u64::MAX,
                    total_weight_gain_kg_scaled: 1,
                }
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    let decomposition_spec = formula_spec("decomposition_rate_pct_per_day", 1).unwrap();
    assert_eq!(
        decomposition_spec.formula,
        FormulaId::DecompositionRatePctPerDay
    );
    assert_eq!(decomposition_spec.unit, MetricUnit::PercentPerDay);
    assert_eq!(decomposition_spec.unit.as_str(), "percentage_per_day");
    assert_eq!(decomposition_spec.scale, 2);
    let decomposition_run = compute(
        "decomposition_rate_pct_per_day",
        1,
        make(MetricInputPayload::DecompositionRate(
            DecompositionRatePctPerDayInput {
                total_daily_rate_pct_hundredths: 500,
                measurement_count: 2,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(decomposition_run.value.value, Some(250));
    let decomposition_half_even_down = compute(
        "decomposition_rate_pct_per_day",
        1,
        make(MetricInputPayload::DecompositionRate(
            DecompositionRatePctPerDayInput {
                total_daily_rate_pct_hundredths: 1,
                measurement_count: 2,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(decomposition_half_even_down.value.value, Some(0));
    let decomposition_half_even_up = compute(
        "decomposition_rate_pct_per_day",
        1,
        make(MetricInputPayload::DecompositionRate(
            DecompositionRatePctPerDayInput {
                total_daily_rate_pct_hundredths: 3,
                measurement_count: 2,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(decomposition_half_even_up.value.value, Some(2));
    assert_eq!(
        compute(
            "decomposition_rate_pct_per_day",
            1,
            make(MetricInputPayload::DecompositionRate(
                DecompositionRatePctPerDayInput {
                    total_daily_rate_pct_hundredths: 500,
                    measurement_count: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "decomposition rate measurement count must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "decomposition_rate_pct_per_day",
            1,
            make(MetricInputPayload::DecompositionRate(
                DecompositionRatePctPerDayInput {
                    total_daily_rate_pct_hundredths: 10_002,
                    measurement_count: 1,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "decomposition rate percentage must be between 0 and 100".to_owned()
        ))
    );
    let predation_spec = formula_spec("predation_rate_per_day", 1).unwrap();
    assert_eq!(predation_spec.formula, FormulaId::PredationRatePerDay);
    assert_eq!(predation_spec.unit, MetricUnit::EventsPerDay);
    assert_eq!(predation_spec.unit.as_str(), "events_per_day");
    assert_eq!(predation_spec.scale, 4);
    let predation_run = compute(
        "predation_rate_per_day",
        1,
        make(MetricInputPayload::PredationRate(
            PredationRatePerDayInput {
                total_predation_count: 9,
                distinct_observation_date_count: 2,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(predation_run.value.value, Some(45_000));
    assert_eq!(
        compute(
            "predation_rate_per_day",
            1,
            make(MetricInputPayload::PredationRate(
                PredationRatePerDayInput {
                    total_predation_count: 9,
                    distinct_observation_date_count: 0,
                }
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "predation rate observation date count must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "predation_rate_per_day",
            1,
            make(MetricInputPayload::PredationRate(
                PredationRatePerDayInput {
                    total_predation_count: u64::MAX,
                    distinct_observation_date_count: 1,
                }
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    let token_spec = formula_spec("token_rewards_per_epoch", 1).unwrap();
    assert_eq!(token_spec.formula, FormulaId::TokenRewardsPerEpoch);
    assert_eq!(token_spec.unit, MetricUnit::TokenAmount);
    assert_eq!(token_spec.unit.as_str(), "token_amount");
    assert_eq!(token_spec.scale, 8);
    let token_run = compute(
        "token_rewards_per_epoch",
        1,
        make(MetricInputPayload::TokenRewardsPerEpoch(
            TokenRewardsPerEpochInput {
                total_token_amount_scaled: 1_250_000_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(token_run.value.value, Some(1_250_000_000));
    assert_eq!(
        compute(
            "token_rewards_per_epoch",
            1,
            make(MetricInputPayload::TokenRewardsPerEpoch(
                TokenRewardsPerEpochInput {
                    total_token_amount_scaled: u64::MAX,
                },
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    let reward_spec = formula_spec("reward_calibration_score", 1).unwrap();
    assert_eq!(reward_spec.formula, FormulaId::RewardCalibrationScore);
    assert_eq!(reward_spec.unit, MetricUnit::Score0To1);
    assert_eq!(reward_spec.unit.as_str(), "score_0_1");
    assert_eq!(reward_spec.scale, 4);
    let reward_run = compute(
        "reward_calibration_score",
        1,
        make(MetricInputPayload::RewardCalibrationScore(
            RewardCalibrationScoreInput {
                published_calibration_score_scaled: 8_500,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(reward_run.value.value, Some(8_500));
    assert_eq!(
        compute(
            "reward_calibration_score",
            1,
            make(MetricInputPayload::RewardCalibrationScore(
                RewardCalibrationScoreInput {
                    published_calibration_score_scaled: 10_001,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "reward calibration score must be between 0 and 1".to_owned()
        ))
    );
    assert!(matches!(
        compute(
            "reward_calibration_score",
            1,
            make(MetricInputPayload::TokenRewardsPerEpoch(
                TokenRewardsPerEpochInput {
                    total_token_amount_scaled: 1,
                },
            )),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn organic_tree_financial_batch_thirteen_metrics_match_confirmed_metadata() {
    use crate::model::{
        DiscountRatePctInput, OrganicInputCompliancePctInput, TreeDensityPerHectareInput,
    };
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    let organic_spec = formula_spec("organic_input_compliance_pct", 1).unwrap();
    assert_eq!(organic_spec.formula, FormulaId::OrganicInputCompliancePct);
    assert_eq!(organic_spec.unit, MetricUnit::Percent);
    assert_eq!(organic_spec.scale, 2);
    let organic_run = compute(
        "organic_input_compliance_pct",
        1,
        make(MetricInputPayload::OrganicInputCompliance(
            OrganicInputCompliancePctInput {
                organic_certified_input_count: 3,
                total_input_count: 4,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(organic_run.value.value, Some(7_500));
    assert_eq!(organic_run.value.unit, MetricUnit::Percent);
    assert_eq!(
        compute(
            "organic_input_compliance_pct",
            1,
            make(MetricInputPayload::OrganicInputCompliance(
                OrganicInputCompliancePctInput {
                    organic_certified_input_count: 1,
                    total_input_count: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "organic input compliance total input count must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "organic_input_compliance_pct",
            1,
            make(MetricInputPayload::OrganicInputCompliance(
                OrganicInputCompliancePctInput {
                    organic_certified_input_count: 5,
                    total_input_count: 4,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "organic input compliance organic input count cannot exceed total input count"
                .to_owned()
        ))
    );
    let tree_spec = formula_spec("tree_density_per_ha", 1).unwrap();
    assert_eq!(tree_spec.formula, FormulaId::TreeDensityPerHectare);
    assert_eq!(tree_spec.unit, MetricUnit::TreesPerHectare);
    assert_eq!(tree_spec.unit.as_str(), "trees_per_hectare");
    assert_eq!(tree_spec.scale, 2);
    let tree_run = compute(
        "tree_density_per_ha",
        1,
        make(MetricInputPayload::TreeDensity(
            TreeDensityPerHectareInput {
                alive_tree_count: 25,
                total_plot_area_hectares_scaled: 50_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(tree_run.value.value, Some(500));
    let tree_half_even_down = compute(
        "tree_density_per_ha",
        1,
        make(MetricInputPayload::TreeDensity(
            TreeDensityPerHectareInput {
                alive_tree_count: 1,
                total_plot_area_hectares_scaled: 16_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(tree_half_even_down.value.value, Some(62));
    let tree_half_even_up = compute(
        "tree_density_per_ha",
        1,
        make(MetricInputPayload::TreeDensity(
            TreeDensityPerHectareInput {
                alive_tree_count: 3,
                total_plot_area_hectares_scaled: 16_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(tree_half_even_up.value.value, Some(188));
    assert_eq!(
        compute(
            "tree_density_per_ha",
            1,
            make(MetricInputPayload::TreeDensity(
                TreeDensityPerHectareInput {
                    alive_tree_count: 25,
                    total_plot_area_hectares_scaled: 0,
                }
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "tree density plot area must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "tree_density_per_ha",
            1,
            make(MetricInputPayload::TreeDensity(
                TreeDensityPerHectareInput {
                    alive_tree_count: u64::MAX,
                    total_plot_area_hectares_scaled: 1,
                }
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    let rate_spec = formula_spec("discount_rate_pct", 1).unwrap();
    assert_eq!(rate_spec.formula, FormulaId::DiscountRatePct);
    assert_eq!(rate_spec.unit, MetricUnit::Percent);
    assert_eq!(rate_spec.scale, 4);
    let rate_run = compute(
        "discount_rate_pct",
        1,
        make(MetricInputPayload::DiscountRate(DiscountRatePctInput {
            configured_discount_rate_pct_scaled: 80_000,
        })),
        0,
    )
    .unwrap();
    assert_eq!(rate_run.value.value, Some(80_000));
    assert_eq!(
        compute(
            "discount_rate_pct",
            1,
            make(MetricInputPayload::DiscountRate(DiscountRatePctInput {
                configured_discount_rate_pct_scaled: 0,
            })),
            0,
        ),
        Err(MetricError::InvalidInput(
            "discount rate percentage must be greater than 0 and at most 50".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "discount_rate_pct",
            1,
            make(MetricInputPayload::DiscountRate(DiscountRatePctInput {
                configured_discount_rate_pct_scaled: 500_001,
            })),
            0,
        ),
        Err(MetricError::InvalidInput(
            "discount rate percentage must be greater than 0 and at most 50".to_owned()
        ))
    );
    assert!(matches!(
        compute(
            "discount_rate_pct",
            1,
            make(MetricInputPayload::TreeDensity(
                TreeDensityPerHectareInput {
                    alive_tree_count: 1,
                    total_plot_area_hectares_scaled: 10_000,
                }
            )),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn if_efficiency_batch_fourteen_metrics_match_confirmed_metadata() {
    use crate::model::{
        BiologicalControlPctInput, ChemicalUseReductionPctInput, EnergyUseEfficiencyKgKwhInput,
        FertilizerUseEfficiencyKgKgInput, NutrientUseEfficiencyPctInput,
        PesticideIntensityKgHaInput, WaterUseEfficiencyKgM3Input,
    };
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    let water_spec = formula_spec("water_use_efficiency_kg_m3", 1).unwrap();
    assert_eq!(water_spec.formula, FormulaId::WaterUseEfficiencyKgM3);
    assert_eq!(water_spec.unit, MetricUnit::KilogramsPerCubicMetre);
    assert_eq!(water_spec.unit.as_str(), "kg/m³");
    assert_eq!(water_spec.scale, 4);
    let water_run = compute(
        "water_use_efficiency_kg_m3",
        1,
        make(MetricInputPayload::WaterUseEfficiency(
            WaterUseEfficiencyKgM3Input {
                total_harvest_kg_scaled: 4_000_000,
                total_water_m3_scaled: 2_000_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(water_run.value.value, Some(20_000));
    assert_eq!(
        compute(
            "water_use_efficiency_kg_m3",
            1,
            make(MetricInputPayload::WaterUseEfficiency(
                WaterUseEfficiencyKgM3Input {
                    total_harvest_kg_scaled: 1,
                    total_water_m3_scaled: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "water use efficiency water volume must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "water_use_efficiency_kg_m3",
            1,
            make(MetricInputPayload::WaterUseEfficiency(
                WaterUseEfficiencyKgM3Input {
                    total_harvest_kg_scaled: u64::MAX,
                    total_water_m3_scaled: 1,
                },
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    let energy_spec = formula_spec("energy_use_efficiency_kg_kwh", 1).unwrap();
    assert_eq!(energy_spec.formula, FormulaId::EnergyUseEfficiencyKgKwh);
    assert_eq!(energy_spec.unit, MetricUnit::KilogramsPerKilowattHour);
    assert_eq!(energy_spec.unit.as_str(), "kg/kWh");
    assert_eq!(energy_spec.scale, 4);
    let energy_run = compute(
        "energy_use_efficiency_kg_kwh",
        1,
        make(MetricInputPayload::EnergyUseEfficiency(
            EnergyUseEfficiencyKgKwhInput {
                total_harvest_kg_scaled: 4_000_000,
                total_energy_kwh_scaled: 2_000_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(energy_run.value.value, Some(20_000));
    assert_eq!(
        compute(
            "energy_use_efficiency_kg_kwh",
            1,
            make(MetricInputPayload::EnergyUseEfficiency(
                EnergyUseEfficiencyKgKwhInput {
                    total_harvest_kg_scaled: 1,
                    total_energy_kwh_scaled: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "energy use efficiency energy consumption must be positive".to_owned()
        ))
    );
    let fertilizer_spec = formula_spec("fertilizer_use_efficiency_kg_kg", 1).unwrap();
    assert_eq!(
        fertilizer_spec.formula,
        FormulaId::FertilizerUseEfficiencyKgKg
    );
    assert_eq!(fertilizer_spec.unit, MetricUnit::KilogramsPerKilogram);
    assert_eq!(fertilizer_spec.unit.as_str(), "kg/kg");
    assert_eq!(fertilizer_spec.scale, 4);
    let fertilizer_run = compute(
        "fertilizer_use_efficiency_kg_kg",
        1,
        make(MetricInputPayload::FertilizerUseEfficiency(
            FertilizerUseEfficiencyKgKgInput {
                total_harvest_kg_scaled: 4_000_000,
                total_fertilizer_kg_scaled: 2_000_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(fertilizer_run.value.value, Some(20_000));
    assert_eq!(
        compute(
            "fertilizer_use_efficiency_kg_kg",
            1,
            make(MetricInputPayload::FertilizerUseEfficiency(
                FertilizerUseEfficiencyKgKgInput {
                    total_harvest_kg_scaled: 1,
                    total_fertilizer_kg_scaled: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "fertilizer use efficiency fertilizer quantity must be positive".to_owned()
        ))
    );
    let pesticide_spec = formula_spec("pesticide_intensity_kg_ha", 1).unwrap();
    assert_eq!(pesticide_spec.formula, FormulaId::PesticideIntensityKgHa);
    assert_eq!(pesticide_spec.unit, MetricUnit::KilogramsPerHectare);
    assert_eq!(pesticide_spec.unit.as_str(), "kg/ha");
    assert_eq!(pesticide_spec.scale, 4);
    let pesticide_run = compute(
        "pesticide_intensity_kg_ha",
        1,
        make(MetricInputPayload::PesticideIntensity(
            PesticideIntensityKgHaInput {
                total_pesticide_kg_scaled: 2_000_000,
                total_area_hectares_scaled: 4_000_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(pesticide_run.value.value, Some(5_000));
    assert_eq!(
        compute(
            "pesticide_intensity_kg_ha",
            1,
            make(MetricInputPayload::PesticideIntensity(
                PesticideIntensityKgHaInput {
                    total_pesticide_kg_scaled: 1,
                    total_area_hectares_scaled: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "pesticide intensity area must be positive".to_owned()
        ))
    );
    let nutrient_spec = formula_spec("nutrient_use_efficiency_pct", 1).unwrap();
    assert_eq!(nutrient_spec.formula, FormulaId::NutrientUseEfficiencyPct);
    assert_eq!(nutrient_spec.unit, MetricUnit::Percent);
    assert_eq!(nutrient_spec.scale, 2);
    let nutrient_run = compute(
        "nutrient_use_efficiency_pct",
        1,
        make(MetricInputPayload::NutrientUseEfficiency(
            NutrientUseEfficiencyPctInput {
                nutrient_removal_kg_scaled: 3_000,
                nutrient_input_kg_scaled: 4_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(nutrient_run.value.value, Some(7_500));
    assert_eq!(
        compute(
            "nutrient_use_efficiency_pct",
            1,
            make(MetricInputPayload::NutrientUseEfficiency(
                NutrientUseEfficiencyPctInput {
                    nutrient_removal_kg_scaled: 1,
                    nutrient_input_kg_scaled: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "nutrient use efficiency nutrient input must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "nutrient_use_efficiency_pct",
            1,
            make(MetricInputPayload::NutrientUseEfficiency(
                NutrientUseEfficiencyPctInput {
                    nutrient_removal_kg_scaled: 5_000,
                    nutrient_input_kg_scaled: 4_000,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "nutrient use efficiency nutrient removal cannot exceed nutrient input".to_owned()
        ))
    );
    let biological_spec = formula_spec("biological_control_pct", 1).unwrap();
    assert_eq!(biological_spec.formula, FormulaId::BiologicalControlPct);
    assert_eq!(biological_spec.unit, MetricUnit::Percent);
    assert_eq!(biological_spec.scale, 2);
    let biological_run = compute(
        "biological_control_pct",
        1,
        make(MetricInputPayload::BiologicalControl(
            BiologicalControlPctInput {
                biological_intervention_count: 3,
                total_intervention_count: 4,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(biological_run.value.value, Some(7_500));
    assert_eq!(
        compute(
            "biological_control_pct",
            1,
            make(MetricInputPayload::BiologicalControl(
                BiologicalControlPctInput {
                    biological_intervention_count: 1,
                    total_intervention_count: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "biological control total intervention count must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "biological_control_pct",
            1,
            make(MetricInputPayload::BiologicalControl(
                BiologicalControlPctInput {
                    biological_intervention_count: 5,
                    total_intervention_count: 4,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "biological control intervention count cannot exceed total intervention count"
                .to_owned()
        ))
    );
    let chemical_spec = formula_spec("chemical_use_reduction_pct", 1).unwrap();
    assert_eq!(chemical_spec.formula, FormulaId::ChemicalUseReductionPct);
    assert_eq!(chemical_spec.unit, MetricUnit::Percent);
    assert_eq!(chemical_spec.scale, 2);
    let chemical_run = compute(
        "chemical_use_reduction_pct",
        1,
        make(MetricInputPayload::ChemicalUseReduction(
            ChemicalUseReductionPctInput {
                previous_period_pesticide_kg_scaled: 1_000_000,
                current_period_pesticide_kg_scaled: 750_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(chemical_run.value.value, Some(2_500));
    let chemical_max_reduction = compute(
        "chemical_use_reduction_pct",
        1,
        make(MetricInputPayload::ChemicalUseReduction(
            ChemicalUseReductionPctInput {
                previous_period_pesticide_kg_scaled: 1_000_000,
                current_period_pesticide_kg_scaled: 2_000_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(chemical_max_reduction.value.value, Some(-10_000));
    let chemical_half_even_down = compute(
        "chemical_use_reduction_pct",
        1,
        make(MetricInputPayload::ChemicalUseReduction(
            ChemicalUseReductionPctInput {
                previous_period_pesticide_kg_scaled: 32,
                current_period_pesticide_kg_scaled: 33,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(chemical_half_even_down.value.value, Some(-312));
    let chemical_half_even_up = compute(
        "chemical_use_reduction_pct",
        1,
        make(MetricInputPayload::ChemicalUseReduction(
            ChemicalUseReductionPctInput {
                previous_period_pesticide_kg_scaled: 32,
                current_period_pesticide_kg_scaled: 35,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(chemical_half_even_up.value.value, Some(-938));
    assert_eq!(
        compute(
            "chemical_use_reduction_pct",
            1,
            make(MetricInputPayload::ChemicalUseReduction(
                ChemicalUseReductionPctInput {
                    previous_period_pesticide_kg_scaled: 0,
                    current_period_pesticide_kg_scaled: 1,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "chemical use reduction previous period quantity must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "chemical_use_reduction_pct",
            1,
            make(MetricInputPayload::ChemicalUseReduction(
                ChemicalUseReductionPctInput {
                    previous_period_pesticide_kg_scaled: 1_000_000,
                    current_period_pesticide_kg_scaled: 3_000_000,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "chemical use reduction percentage must be between -100 and 100".to_owned()
        ))
    );
    assert!(matches!(
        compute(
            "chemical_use_reduction_pct",
            1,
            make(MetricInputPayload::BiologicalControl(
                BiologicalControlPctInput {
                    biological_intervention_count: 1,
                    total_intervention_count: 2,
                },
            )),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn demand_leftovers_batch_fifteen_metrics_match_confirmed_metadata() {
    use crate::model::{
        BuyerDiversificationScoreInput, BuyerPipelineValueInput, DemandSeasonalityIndexInput,
    };
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    let pipeline_spec = formula_spec("buyer_pipeline_value", 1).unwrap();
    assert_eq!(pipeline_spec.formula, FormulaId::BuyerPipelineValue);
    assert_eq!(pipeline_spec.unit, MetricUnit::Usd);
    assert_eq!(pipeline_spec.unit.as_str(), "USD");
    assert_eq!(pipeline_spec.scale, 2);
    let pipeline_run = compute(
        "buyer_pipeline_value",
        1,
        make(MetricInputPayload::BuyerPipeline(BuyerPipelineValueInput {
            total_pipeline_value_cents: 12_345,
        })),
        0,
    )
    .unwrap();
    assert_eq!(pipeline_run.value.value, Some(12_345));
    assert_eq!(pipeline_run.value.unit, MetricUnit::Usd);
    let pipeline_zero = compute(
        "buyer_pipeline_value",
        1,
        make(MetricInputPayload::BuyerPipeline(BuyerPipelineValueInput {
            total_pipeline_value_cents: 0,
        })),
        0,
    )
    .unwrap();
    assert_eq!(pipeline_zero.value.value, Some(0));
    assert_eq!(
        compute(
            "buyer_pipeline_value",
            1,
            make(MetricInputPayload::BuyerPipeline(BuyerPipelineValueInput {
                total_pipeline_value_cents: u64::MAX,
            })),
            0,
        ),
        Err(MetricError::Overflow)
    );
    let seasonality_spec = formula_spec("demand_seasonality_index", 1).unwrap();
    assert_eq!(seasonality_spec.formula, FormulaId::DemandSeasonalityIndex);
    assert_eq!(seasonality_spec.unit, MetricUnit::Ratio);
    assert_eq!(seasonality_spec.unit.as_str(), "ratio");
    assert_eq!(seasonality_spec.scale, 4);
    let seasonality_run = compute(
        "demand_seasonality_index",
        1,
        make(MetricInputPayload::DemandSeasonality(
            DemandSeasonalityIndexInput {
                max_monthly_average_scaled: 1_200_000,
                min_monthly_average_scaled: 800_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(seasonality_run.value.value, Some(15_000));
    let seasonality_equal = compute(
        "demand_seasonality_index",
        1,
        make(MetricInputPayload::DemandSeasonality(
            DemandSeasonalityIndexInput {
                max_monthly_average_scaled: 1_000_000,
                min_monthly_average_scaled: 1_000_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(seasonality_equal.value.value, Some(10_000));
    let seasonality_half_even_down = compute(
        "demand_seasonality_index",
        1,
        make(MetricInputPayload::DemandSeasonality(
            DemandSeasonalityIndexInput {
                max_monthly_average_scaled: 49,
                min_monthly_average_scaled: 32,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(seasonality_half_even_down.value.value, Some(15_312));
    let seasonality_half_even_up = compute(
        "demand_seasonality_index",
        1,
        make(MetricInputPayload::DemandSeasonality(
            DemandSeasonalityIndexInput {
                max_monthly_average_scaled: 51,
                min_monthly_average_scaled: 32,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(seasonality_half_even_up.value.value, Some(15_938));
    assert_eq!(
        compute(
            "demand_seasonality_index",
            1,
            make(MetricInputPayload::DemandSeasonality(
                DemandSeasonalityIndexInput {
                    max_monthly_average_scaled: 1,
                    min_monthly_average_scaled: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "demand seasonality minimum monthly average must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "demand_seasonality_index",
            1,
            make(MetricInputPayload::DemandSeasonality(
                DemandSeasonalityIndexInput {
                    max_monthly_average_scaled: 1,
                    min_monthly_average_scaled: 2,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "demand seasonality maximum monthly average cannot be less than minimum monthly average"
                .to_owned()
        ))
    );
    assert_eq!(
        compute(
            "demand_seasonality_index",
            1,
            make(MetricInputPayload::DemandSeasonality(
                DemandSeasonalityIndexInput {
                    max_monthly_average_scaled: u64::MAX,
                    min_monthly_average_scaled: 1,
                },
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    let diversification_spec = formula_spec("buyer_diversification_score", 1).unwrap();
    assert_eq!(
        diversification_spec.formula,
        FormulaId::BuyerDiversificationScore
    );
    assert_eq!(diversification_spec.unit, MetricUnit::Score0To100);
    assert_eq!(diversification_spec.unit.as_str(), "score");
    assert_eq!(diversification_spec.scale, 2);
    let diversification_run = compute(
        "buyer_diversification_score",
        1,
        make(MetricInputPayload::BuyerDiversification(
            BuyerDiversificationScoreInput {
                sum_squared_revenue_shares_scaled: 2_500,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(diversification_run.value.value, Some(7_500));
    let diversification_monopoly = compute(
        "buyer_diversification_score",
        1,
        make(MetricInputPayload::BuyerDiversification(
            BuyerDiversificationScoreInput {
                sum_squared_revenue_shares_scaled: 10_000,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(diversification_monopoly.value.value, Some(0));
    let diversification_empty = compute(
        "buyer_diversification_score",
        1,
        make(MetricInputPayload::BuyerDiversification(
            BuyerDiversificationScoreInput {
                sum_squared_revenue_shares_scaled: 0,
            },
        )),
        0,
    )
    .unwrap();
    assert_eq!(diversification_empty.value.value, Some(10_000));
    assert_eq!(
        compute(
            "buyer_diversification_score",
            1,
            make(MetricInputPayload::BuyerDiversification(
                BuyerDiversificationScoreInput {
                    sum_squared_revenue_shares_scaled: 10_001,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "buyer diversification sum of squared shares must be at most 1".to_owned()
        ))
    );
    assert!(matches!(
        compute(
            "buyer_diversification_score",
            1,
            make(MetricInputPayload::BuyerPipeline(BuyerPipelineValueInput {
                total_pipeline_value_cents: 1,
            })),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn legacy_000_currency_batch_sixteen_metrics_match_confirmed_metadata() {
    use crate::model::{
        AllocatedSharedCostInput, BaselineAssetValueInput, BaselineCashFlowInput,
        BaselineCostInput, BaselineRevenueInput, CropNoiInput, CropRevenueInput,
        DirectCropCostInput, NetCropRevenueInput, ValueFlowedInput,
    };
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    for (metric_key, formula) in [
        ("allocated_shared_cost", FormulaId::AllocatedSharedCost),
        ("baseline_asset_value", FormulaId::BaselineAssetValue),
        ("baseline_cash_flow", FormulaId::BaselineCashFlow),
        ("baseline_cost", FormulaId::BaselineCost),
        ("baseline_revenue", FormulaId::BaselineRevenue),
        ("crop_noi", FormulaId::CropNoi),
        ("crop_revenue", FormulaId::CropRevenue),
        ("direct_crop_cost", FormulaId::DirectCropCost),
        ("net_crop_revenue", FormulaId::NetCropRevenue),
        ("value_flowed", FormulaId::ValueFlowed),
    ] {
        let spec = formula_spec(metric_key, 1).unwrap();
        assert_eq!(spec.formula, formula);
        assert_eq!(spec.unit, MetricUnit::Usd);
        assert_eq!(spec.unit.as_str(), "USD");
        assert_eq!(spec.scale, 2);
    }

    assert_eq!(
        compute(
            "allocated_shared_cost",
            1,
            make(MetricInputPayload::AllocatedSharedCost(
                AllocatedSharedCostInput {
                    total_allocated_shared_cost_cents: 250_000,
                },
            )),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(250_000)
    );
    assert_eq!(
        compute(
            "allocated_shared_cost",
            1,
            make(MetricInputPayload::AllocatedSharedCost(
                AllocatedSharedCostInput {
                    total_allocated_shared_cost_cents: 0,
                },
            )),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(0)
    );
    assert_eq!(
        compute(
            "allocated_shared_cost",
            1,
            make(MetricInputPayload::AllocatedSharedCost(
                AllocatedSharedCostInput {
                    total_allocated_shared_cost_cents: u64::MAX,
                },
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );
    assert_eq!(
        compute(
            "crop_revenue",
            1,
            make(MetricInputPayload::CropRevenue(CropRevenueInput {
                total_crop_revenue_cents: 123_456,
            })),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(123_456)
    );
    assert_eq!(
        compute(
            "crop_revenue",
            1,
            make(MetricInputPayload::CropRevenue(CropRevenueInput {
                total_crop_revenue_cents: u64::MAX,
            })),
            0,
        ),
        Err(MetricError::Overflow)
    );
    assert_eq!(
        compute(
            "direct_crop_cost",
            1,
            make(MetricInputPayload::DirectCropCost(DirectCropCostInput {
                total_direct_crop_cost_cents: 98_765,
            })),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(98_765)
    );
    assert_eq!(
        compute(
            "direct_crop_cost",
            1,
            make(MetricInputPayload::DirectCropCost(DirectCropCostInput {
                total_direct_crop_cost_cents: u64::MAX,
            })),
            0,
        ),
        Err(MetricError::Overflow)
    );
    assert_eq!(
        compute(
            "value_flowed",
            1,
            make(MetricInputPayload::ValueFlowed(ValueFlowedInput {
                total_value_flowed_cents: 500_000,
            })),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(500_000)
    );
    assert_eq!(
        compute(
            "value_flowed",
            1,
            make(MetricInputPayload::ValueFlowed(ValueFlowedInput {
                total_value_flowed_cents: u64::MAX,
            })),
            0,
        ),
        Err(MetricError::Overflow)
    );
    assert_eq!(
        compute(
            "baseline_asset_value",
            1,
            make(MetricInputPayload::BaselineAssetValue(
                BaselineAssetValueInput {
                    baseline_asset_value_cents: -250_000,
                },
            )),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(-250_000)
    );
    assert_eq!(
        compute(
            "baseline_cash_flow",
            1,
            make(MetricInputPayload::BaselineCashFlow(
                BaselineCashFlowInput {
                    baseline_cash_flow_cents: -125_000,
                }
            )),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(-125_000)
    );
    assert_eq!(
        compute(
            "baseline_cost",
            1,
            make(MetricInputPayload::BaselineCost(BaselineCostInput {
                baseline_cost_cents: 400_000,
            })),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(400_000)
    );
    assert_eq!(
        compute(
            "baseline_revenue",
            1,
            make(MetricInputPayload::BaselineRevenue(BaselineRevenueInput {
                baseline_revenue_cents: -50_000,
            })),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(-50_000)
    );
    assert_eq!(
        compute(
            "net_crop_revenue",
            1,
            make(MetricInputPayload::NetCropRevenue(NetCropRevenueInput {
                gross_revenue_cents: 100_000,
                returns_discount_cents: 25_000,
            })),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(75_000)
    );
    assert_eq!(
        compute(
            "net_crop_revenue",
            1,
            make(MetricInputPayload::NetCropRevenue(NetCropRevenueInput {
                gross_revenue_cents: 25_000,
                returns_discount_cents: 25_000,
            })),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(0)
    );
    assert_eq!(
        compute(
            "net_crop_revenue",
            1,
            make(MetricInputPayload::NetCropRevenue(NetCropRevenueInput {
                gross_revenue_cents: 10_000,
                returns_discount_cents: 40_000,
            })),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(-30_000)
    );
    assert_eq!(
        compute(
            "net_crop_revenue",
            1,
            make(MetricInputPayload::NetCropRevenue(NetCropRevenueInput {
                gross_revenue_cents: i64::MAX as u64,
                returns_discount_cents: 0,
            })),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(i64::MAX)
    );
    assert_eq!(
        compute(
            "net_crop_revenue",
            1,
            make(MetricInputPayload::NetCropRevenue(NetCropRevenueInput {
                gross_revenue_cents: u64::MAX,
                returns_discount_cents: 0,
            })),
            0,
        ),
        Err(MetricError::Overflow)
    );
    assert_eq!(
        compute(
            "crop_noi",
            1,
            make(MetricInputPayload::CropNoi(CropNoiInput {
                net_crop_revenue_cents: 75_000,
                direct_crop_cost_cents: 30_000,
                allocated_shared_cost_cents: 15_000,
            })),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(30_000)
    );
    assert_eq!(
        compute(
            "crop_noi",
            1,
            make(MetricInputPayload::CropNoi(CropNoiInput {
                net_crop_revenue_cents: 10_000,
                direct_crop_cost_cents: 20_000,
                allocated_shared_cost_cents: 5_000,
            })),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(-15_000)
    );
    assert_eq!(
        compute(
            "crop_noi",
            1,
            make(MetricInputPayload::CropNoi(CropNoiInput {
                net_crop_revenue_cents: i64::MIN,
                direct_crop_cost_cents: 1,
                allocated_shared_cost_cents: 0,
            })),
            0,
        ),
        Err(MetricError::Overflow)
    );
    assert!(matches!(
        compute(
            "crop_revenue",
            1,
            make(MetricInputPayload::ValueFlowed(ValueFlowedInput {
                total_value_flowed_cents: 1,
            })),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn legacy_000_non_currency_batch_seventeen_metrics_match_confirmed_metadata() {
    use crate::model::{
        AttestationCoverageInput, BiodiversityDeltaInput, DigitalLegoUsageInput,
        OperatingMarginPctInput,
    };
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    for (metric_key, formula, unit, scale) in [
        (
            "digital_lego_usage",
            FormulaId::DigitalLegoUsage,
            MetricUnit::Count,
            0,
        ),
        (
            "biodiversity_delta",
            FormulaId::BiodiversityDelta,
            MetricUnit::Count,
            0,
        ),
        (
            "attestation_coverage",
            FormulaId::AttestationCoverage,
            MetricUnit::Percent,
            2,
        ),
        (
            "operating_margin_pct",
            FormulaId::OperatingMarginPct,
            MetricUnit::Percent,
            2,
        ),
    ] {
        let spec = formula_spec(metric_key, 1).unwrap();
        assert_eq!(spec.formula, formula);
        assert_eq!(spec.unit, unit);
        assert_eq!(spec.scale, scale);
    }

    assert_eq!(
        compute(
            "digital_lego_usage",
            1,
            make(MetricInputPayload::DigitalLego(DigitalLegoUsageInput {
                distinct_verified_protocol_count: 5,
            })),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(5)
    );
    assert_eq!(
        compute(
            "digital_lego_usage",
            1,
            make(MetricInputPayload::DigitalLego(DigitalLegoUsageInput {
                distinct_verified_protocol_count: 0,
            })),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(0)
    );
    assert_eq!(
        compute(
            "digital_lego_usage",
            1,
            make(MetricInputPayload::DigitalLego(DigitalLegoUsageInput {
                distinct_verified_protocol_count: u64::MAX,
            })),
            0,
        ),
        Err(MetricError::Overflow)
    );

    assert_eq!(
        compute(
            "biodiversity_delta",
            1,
            make(MetricInputPayload::BiodiversityDelta(
                BiodiversityDeltaInput {
                    after_species_count: 12,
                    baseline_species_count: 8,
                },
            )),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(4)
    );
    assert_eq!(
        compute(
            "biodiversity_delta",
            1,
            make(MetricInputPayload::BiodiversityDelta(
                BiodiversityDeltaInput {
                    after_species_count: 8,
                    baseline_species_count: 8,
                },
            )),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(0)
    );
    assert_eq!(
        compute(
            "biodiversity_delta",
            1,
            make(MetricInputPayload::BiodiversityDelta(
                BiodiversityDeltaInput {
                    after_species_count: 6,
                    baseline_species_count: 10,
                },
            )),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(-4)
    );
    assert_eq!(
        compute(
            "biodiversity_delta",
            1,
            make(MetricInputPayload::BiodiversityDelta(
                BiodiversityDeltaInput {
                    after_species_count: u64::MAX,
                    baseline_species_count: 0,
                },
            )),
            0,
        ),
        Err(MetricError::Overflow)
    );

    assert_eq!(
        compute(
            "attestation_coverage",
            1,
            make(MetricInputPayload::AttestationCoverage(
                AttestationCoverageInput {
                    published_claim_count: 3,
                    eligible_claim_count: 4,
                },
            )),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(7_500)
    );
    assert_eq!(
        compute(
            "attestation_coverage",
            1,
            make(MetricInputPayload::AttestationCoverage(
                AttestationCoverageInput {
                    published_claim_count: 1,
                    eligible_claim_count: 32,
                },
            )),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(312)
    );
    assert_eq!(
        compute(
            "attestation_coverage",
            1,
            make(MetricInputPayload::AttestationCoverage(
                AttestationCoverageInput {
                    published_claim_count: 3,
                    eligible_claim_count: 32,
                },
            )),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(938)
    );
    assert_eq!(
        compute(
            "attestation_coverage",
            1,
            make(MetricInputPayload::AttestationCoverage(
                AttestationCoverageInput {
                    published_claim_count: 0,
                    eligible_claim_count: 0,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "attestation coverage eligible claim count must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "attestation_coverage",
            1,
            make(MetricInputPayload::AttestationCoverage(
                AttestationCoverageInput {
                    published_claim_count: 5,
                    eligible_claim_count: 4,
                },
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "attestation coverage published claim count cannot exceed eligible claim count"
                .to_owned()
        ))
    );

    assert_eq!(
        compute(
            "operating_margin_pct",
            1,
            make(MetricInputPayload::OperatingMargin(
                OperatingMarginPctInput {
                    crop_noi_cents: 25_000,
                    net_crop_revenue_cents: 100_000,
                }
            )),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(2_500)
    );
    assert_eq!(
        compute(
            "operating_margin_pct",
            1,
            make(MetricInputPayload::OperatingMargin(
                OperatingMarginPctInput {
                    crop_noi_cents: -30_000,
                    net_crop_revenue_cents: 100_000,
                }
            )),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(-3_000)
    );
    assert_eq!(
        compute(
            "operating_margin_pct",
            1,
            make(MetricInputPayload::OperatingMargin(
                OperatingMarginPctInput {
                    crop_noi_cents: 1,
                    net_crop_revenue_cents: 32,
                }
            )),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(312)
    );
    assert_eq!(
        compute(
            "operating_margin_pct",
            1,
            make(MetricInputPayload::OperatingMargin(
                OperatingMarginPctInput {
                    crop_noi_cents: 3,
                    net_crop_revenue_cents: 32,
                }
            )),
            0,
        )
        .unwrap()
        .value
        .value,
        Some(938)
    );
    assert_eq!(
        compute(
            "operating_margin_pct",
            1,
            make(MetricInputPayload::OperatingMargin(
                OperatingMarginPctInput {
                    crop_noi_cents: 0,
                    net_crop_revenue_cents: 0,
                }
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "operating margin net crop revenue must be positive".to_owned()
        ))
    );
    assert_eq!(
        compute(
            "operating_margin_pct",
            1,
            make(MetricInputPayload::OperatingMargin(
                OperatingMarginPctInput {
                    crop_noi_cents: 100_100,
                    net_crop_revenue_cents: 100_000,
                }
            )),
            0,
        ),
        Err(MetricError::InvalidInput(
            "operating margin percentage must be between -100 and 100".to_owned()
        ))
    );
    assert!(matches!(
        compute(
            "attestation_coverage",
            1,
            make(MetricInputPayload::OperatingMargin(
                OperatingMarginPctInput {
                    crop_noi_cents: 1,
                    net_crop_revenue_cents: 1,
                }
            )),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn financial_enhancements_batch_eighteen_metrics_match_confirmed_metadata() {
    use crate::model::{IrrPctInput, ModifiedIrrPctInput, NpvUsdInput};
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    for (metric_key, formula, unit, scale) in [
        ("npv_usd", FormulaId::NpvUsd, MetricUnit::Usd, 2),
        ("irr_pct", FormulaId::IrrPct, MetricUnit::Percent, 4),
        (
            "modified_irr_pct",
            FormulaId::ModifiedIrrPct,
            MetricUnit::Percent,
            4,
        ),
    ] {
        let spec = formula_spec(metric_key, 1).unwrap();
        assert_eq!(spec.formula, formula);
        assert_eq!(spec.unit, unit);
        assert_eq!(spec.scale, scale);
    }

    let npv = |cash_flow_series_cents: Vec<i64>, discount_rate_pct_scaled: u64| {
        compute(
            "npv_usd",
            1,
            make(MetricInputPayload::Npv(NpvUsdInput {
                cash_flow_series_cents,
                discount_rate_pct_scaled,
            })),
            0,
        )
    };
    assert_eq!(
        npv(vec![-100_000, 110_000], 100_000).unwrap().value.value,
        Some(0)
    );
    assert_eq!(
        npv(vec![-500_000, 120_000, 150_000, 180_000], 80_000)
            .unwrap()
            .value
            .value,
        Some(-117_398)
    );
    assert_eq!(
        npv(vec![-100_000, 120_003], 200_000).unwrap().value.value,
        Some(2)
    );
    assert_eq!(
        npv(vec![-99_999, 120_003], 200_000).unwrap().value.value,
        Some(4)
    );
    assert_eq!(
        npv(vec![-100_000, 110_000], 0),
        Err(MetricError::InvalidInput(
            "npv discount rate percentage must be greater than 0 and at most 50".to_owned()
        ))
    );
    assert_eq!(
        npv(vec![-100_000, 110_000], 500_001),
        Err(MetricError::InvalidInput(
            "npv discount rate percentage must be greater than 0 and at most 50".to_owned()
        ))
    );
    assert_eq!(
        npv(vec![-100_000], 100_000),
        Err(MetricError::InvalidInput(
            "cash flow series must contain between 2 and 6 periods".to_owned()
        ))
    );
    assert_eq!(
        npv(vec![0, 1, 0], 100_000),
        Err(MetricError::InvalidInput(
            "cash flow series must contain at least 2 non-zero values".to_owned()
        ))
    );
    assert_eq!(
        npv(vec![i64::MAX, i64::MAX], 500_000),
        Err(MetricError::Overflow)
    );

    let irr = |cash_flow_series_cents: Vec<i64>| {
        compute(
            "irr_pct",
            1,
            make(MetricInputPayload::Irr(IrrPctInput {
                cash_flow_series_cents,
            })),
            0,
        )
    };
    assert_eq!(
        irr(vec![-100_000, 110_000]).unwrap().value.value,
        Some(100_000)
    );
    assert_eq!(
        irr(vec![-100_000, 0, 121_000]).unwrap().value.value,
        Some(100_000)
    );
    assert_eq!(
        irr(vec![-100_000, 50_000]).unwrap().value.value,
        Some(-500_000)
    );
    assert_eq!(
        irr(vec![-2_000_000, 2_000_001]).unwrap().value.value,
        Some(0)
    );
    assert_eq!(
        irr(vec![-2_000_000, 2_000_003]).unwrap().value.value,
        Some(2)
    );
    assert_eq!(irr(vec![-3, 4]).unwrap().value.value, Some(333_333));
    assert_eq!(
        irr(vec![100_000, 200_000]),
        Err(MetricError::InvalidInput(
            "internal rate of return requires a negative initial cash flow".to_owned()
        ))
    );
    assert_eq!(
        irr(vec![-100_000, -50_000, 200_000]),
        Err(MetricError::InvalidInput(
            "internal rate of return requires non-negative later cash flows".to_owned()
        ))
    );
    assert_eq!(
        irr(vec![-1, 1_000_000_000]),
        Err(MetricError::InvalidInput(
            "internal rate of return root is above supported range".to_owned()
        ))
    );
    assert_eq!(
        irr(vec![-2_000_000, 1]),
        Err(MetricError::InvalidInput(
            "internal rate of return root is below supported range".to_owned()
        ))
    );

    let mirr = |cash_flow_series_cents: Vec<i64>,
                finance_rate_pct_scaled: u64,
                reinvestment_rate_pct_scaled: u64| {
        compute(
            "modified_irr_pct",
            1,
            make(MetricInputPayload::ModifiedIrr(ModifiedIrrPctInput {
                cash_flow_series_cents,
                finance_rate_pct_scaled,
                reinvestment_rate_pct_scaled,
            })),
            0,
        )
    };
    assert_eq!(
        mirr(vec![-100_000, 120_000], 100_000, 100_000)
            .unwrap()
            .value
            .value,
        Some(200_000)
    );
    assert_eq!(
        mirr(vec![-100_000, 0, 121_000], 100_000, 100_000)
            .unwrap()
            .value
            .value,
        Some(100_000)
    );
    assert_eq!(
        mirr(vec![-100_000, 50_000, 50_000], 100_000, 200_000)
            .unwrap()
            .value
            .value,
        Some(48_809)
    );
    assert_eq!(
        mirr(vec![-100_000, 90_000], 100_000, 100_000)
            .unwrap()
            .value
            .value,
        Some(-100_000)
    );
    assert_eq!(
        mirr(vec![-2_000_000, 2_000_001], 100_000, 100_000)
            .unwrap()
            .value
            .value,
        Some(0)
    );
    assert_eq!(
        mirr(vec![-2_000_000, 2_000_003], 100_000, 100_000)
            .unwrap()
            .value
            .value,
        Some(2)
    );
    assert_eq!(
        mirr(vec![100_000, 200_000], 100_000, 100_000),
        Err(MetricError::InvalidInput(
            "modified internal rate of return requires at least one negative and one positive cash flow"
                .to_owned()
        ))
    );
    assert_eq!(
        mirr(vec![-100_000, 120_000], 0, 100_000),
        Err(MetricError::InvalidInput(
            "modified internal rate of return finance rate percentage must be greater than 0 and at most 50"
                .to_owned()
        ))
    );
    assert_eq!(
        mirr(vec![-100_000, 120_000], 100_000, 500_001),
        Err(MetricError::InvalidInput(
            "modified internal rate of return reinvestment rate percentage must be greater than 0 and at most 50"
                .to_owned()
        ))
    );
    assert_eq!(
        mirr(vec![-1, 1_000_000_000], 100_000, 100_000),
        Err(MetricError::InvalidInput(
            "modified internal rate of return root is above supported range".to_owned()
        ))
    );
    assert_eq!(
        mirr(vec![-1_000_000_000, 1], 100_000, 100_000),
        Err(MetricError::InvalidInput(
            "modified internal rate of return root is below supported range".to_owned()
        ))
    );
    assert!(matches!(
        compute(
            "npv_usd",
            1,
            make(MetricInputPayload::Irr(IrrPctInput {
                cash_flow_series_cents: vec![-1, 2],
            })),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn regenerative_and_if_deferrals_batch_nineteen_metrics_match_confirmed_metadata() {
    use crate::model::{
        IpmComplianceScoreInput, LandProductivityUsdHaInput, SoilCarbonDeltaTHaInput,
        SpeciesDiversityDeltaInput,
    };
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    for (metric_key, formula, unit, scale) in [
        (
            "soil_carbon_delta_t_ha",
            FormulaId::SoilCarbonDeltaTHa,
            MetricUnit::TonnesPerHectare,
            4,
        ),
        (
            "species_diversity_delta",
            FormulaId::SpeciesDiversityDelta,
            MetricUnit::Delta,
            4,
        ),
        (
            "land_productivity_usd_ha",
            FormulaId::LandProductivityUsdHa,
            MetricUnit::UsdPerHectare,
            2,
        ),
        (
            "ipm_compliance_score",
            FormulaId::IpmComplianceScore,
            MetricUnit::Score0To100,
            2,
        ),
    ] {
        let spec = formula_spec(metric_key, 1).unwrap();
        assert_eq!(spec.formula, formula);
        assert_eq!(spec.unit, unit);
        assert_eq!(spec.scale, scale);
    }
    assert_eq!(MetricUnit::Delta.as_str(), "delta");

    let soil = |latest_soil_carbon_t_ha_scaled: i64, baseline_soil_carbon_t_ha_scaled: i64| {
        compute(
            "soil_carbon_delta_t_ha",
            1,
            make(MetricInputPayload::SoilCarbonDeltaTHa(
                SoilCarbonDeltaTHaInput {
                    latest_soil_carbon_t_ha_scaled,
                    baseline_soil_carbon_t_ha_scaled,
                },
            )),
            0,
        )
    };
    assert_eq!(soil(125_000, 100_000).unwrap().value.value, Some(25_000));
    assert_eq!(soil(100_000, 100_000).unwrap().value.value, Some(0));
    assert_eq!(soil(80_000, 100_000).unwrap().value.value, Some(-20_000));
    assert_eq!(soil(i64::MIN, 1), Err(MetricError::Overflow));

    let species = |latest_species_count: u64, baseline_species_count: u64| {
        compute(
            "species_diversity_delta",
            1,
            make(MetricInputPayload::SpeciesDiversityDelta(
                SpeciesDiversityDeltaInput {
                    latest_species_count,
                    baseline_species_count,
                },
            )),
            0,
        )
    };
    assert_eq!(species(12, 8).unwrap().value.value, Some(40_000));
    assert_eq!(species(8, 8).unwrap().value.value, Some(0));
    assert_eq!(species(6, 10).unwrap().value.value, Some(-40_000));
    assert_eq!(species(u64::MAX, 0), Err(MetricError::Overflow));

    let land = |total_revenue_cents: u64, total_area_hectares_scaled: u64| {
        compute(
            "land_productivity_usd_ha",
            1,
            make(MetricInputPayload::LandProductivity(
                LandProductivityUsdHaInput {
                    total_revenue_cents,
                    total_area_hectares_scaled,
                },
            )),
            0,
        )
    };
    assert_eq!(land(250_000, 20_000).unwrap().value.value, Some(125_000));
    assert_eq!(land(0, 20_000).unwrap().value.value, Some(0));
    assert_eq!(land(1, 20_000).unwrap().value.value, Some(0));
    assert_eq!(land(3, 20_000).unwrap().value.value, Some(2));
    assert_eq!(
        land(250_000, 0),
        Err(MetricError::InvalidInput(
            "land productivity area must be positive".to_owned()
        ))
    );
    assert_eq!(land(u64::MAX, 1), Err(MetricError::Overflow));

    let ipm = |scouting_frequency_score_scaled: u64,
               threshold_adherence_score_scaled: u64,
               intervention_ladder_score_scaled: u64,
               record_keeping_score_scaled: u64| {
        compute(
            "ipm_compliance_score",
            1,
            make(MetricInputPayload::IpmCompliance(IpmComplianceScoreInput {
                scouting_frequency_score_scaled,
                threshold_adherence_score_scaled,
                intervention_ladder_score_scaled,
                record_keeping_score_scaled,
            })),
            0,
        )
    };
    assert_eq!(
        ipm(8_000, 6_000, 10_000, 4_000).unwrap().value.value,
        Some(7_000)
    );
    assert_eq!(ipm(0, 0, 0, 0).unwrap().value.value, Some(0));
    assert_eq!(
        ipm(10_000, 10_000, 10_000, 10_000).unwrap().value.value,
        Some(10_000)
    );
    assert_eq!(ipm(1, 1, 0, 0).unwrap().value.value, Some(0));
    assert_eq!(ipm(3, 3, 0, 0).unwrap().value.value, Some(2));
    assert_eq!(
        ipm(10_001, 0, 0, 0),
        Err(MetricError::InvalidInput(
            "ipm compliance component scores must be between 0 and 100".to_owned()
        ))
    );
    assert!(matches!(
        compute(
            "ipm_compliance_score",
            1,
            make(MetricInputPayload::LandProductivity(
                LandProductivityUsdHaInput {
                    total_revenue_cents: 1,
                    total_area_hectares_scaled: 1,
                },
            )),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn governance_risk_tco2e_batch_twenty_metrics_match_confirmed_metadata() {
    use crate::model::{
        CommunityVetoEnabledInput, FossilEnergyDisplacementEstimateInput,
        LandlordDependencyRiskLevelInput, PseudonymousParticipationEnabledInput,
    };
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    for (metric_key, formula, unit, scale) in [
        (
            "community_veto_enabled",
            FormulaId::CommunityVetoEnabled,
            MetricUnit::Boolean,
            0,
        ),
        (
            "pseudonymous_participation_enabled",
            FormulaId::PseudonymousParticipationEnabled,
            MetricUnit::Boolean,
            0,
        ),
        (
            "landlord_dependency_risk_level",
            FormulaId::LandlordDependencyRiskLevel,
            MetricUnit::RiskLevel,
            0,
        ),
        (
            "fossil_energy_displacement_estimate",
            FormulaId::FossilEnergyDisplacementEstimate,
            MetricUnit::TonnesCo2Equivalent,
            6,
        ),
    ] {
        let spec = formula_spec(metric_key, 1).unwrap();
        assert_eq!(spec.formula, formula);
        assert_eq!(spec.unit, unit);
        assert_eq!(spec.scale, scale);
    }
    assert_eq!(MetricUnit::Boolean.as_str(), "boolean");
    assert_eq!(MetricUnit::RiskLevel.as_str(), "risk_level");
    assert_eq!(MetricUnit::TonnesCo2Equivalent.as_str(), "tCO2e");

    let veto = |community_veto_enabled: u64| {
        compute(
            "community_veto_enabled",
            1,
            make(MetricInputPayload::CommunityVeto(
                CommunityVetoEnabledInput {
                    community_veto_enabled,
                },
            )),
            0,
        )
    };
    assert_eq!(veto(0).unwrap().value.value, Some(0));
    assert_eq!(veto(1).unwrap().value.value, Some(1));
    assert_eq!(
        veto(2),
        Err(MetricError::InvalidInput(
            "community veto enabled flag must be 0 or 1".to_owned()
        ))
    );

    let pseudonymous = |pseudonymous_participation_enabled: u64| {
        compute(
            "pseudonymous_participation_enabled",
            1,
            make(MetricInputPayload::PseudonymousParticipation(
                PseudonymousParticipationEnabledInput {
                    pseudonymous_participation_enabled,
                },
            )),
            0,
        )
    };
    assert_eq!(pseudonymous(0).unwrap().value.value, Some(0));
    assert_eq!(pseudonymous(1).unwrap().value.value, Some(1));
    assert_eq!(
        pseudonymous(2),
        Err(MetricError::InvalidInput(
            "pseudonymous participation enabled flag must be 0 or 1".to_owned()
        ))
    );

    let risk = |risk_level_code: u64| {
        compute(
            "landlord_dependency_risk_level",
            1,
            make(MetricInputPayload::LandlordDependencyRisk(
                LandlordDependencyRiskLevelInput { risk_level_code },
            )),
            0,
        )
    };
    for code in 0..=4 {
        assert_eq!(risk(code).unwrap().value.value, Some(code as i64));
    }
    assert_eq!(
        risk(5),
        Err(MetricError::InvalidInput(
            "landlord dependency risk code must be between 0 and 4".to_owned()
        ))
    );

    let fossil = |renewable_kwh_scaled: u64, fossil_emission_factor_kg_per_kwh_scaled: u64| {
        compute(
            "fossil_energy_displacement_estimate",
            1,
            make(MetricInputPayload::FossilEnergyDisplacement(
                FossilEnergyDisplacementEstimateInput {
                    renewable_kwh_scaled,
                    fossil_emission_factor_kg_per_kwh_scaled,
                },
            )),
            0,
        )
    };
    assert_eq!(
        fossil(1_000_000, 1_500_000).unwrap().value.value,
        Some(150_000)
    );
    assert_eq!(fossil(0, 1_500_000).unwrap().value.value, Some(0));
    assert_eq!(fossil(1, 5_000_000).unwrap().value.value, Some(0));
    assert_eq!(fossil(3, 5_000_000).unwrap().value.value, Some(2));
    assert_eq!(fossil(u64::MAX, u64::MAX), Err(MetricError::Overflow));
    assert!(matches!(
        compute(
            "community_veto_enabled",
            1,
            make(MetricInputPayload::LandlordDependencyRisk(
                LandlordDependencyRiskLevelInput { risk_level_code: 1 },
            )),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}

#[test]
fn organic_wallet_batch_twenty_one_metrics_match_confirmed_metadata() {
    use crate::model::{OrganicReadinessScoreInput, WalletRetentionInput};
    let make = |payload| MetricInput {
        payload,
        source_records: Vec::new(),
    };
    for (metric_key, formula, unit, scale) in [
        (
            "organic_readiness_score",
            FormulaId::OrganicReadinessScore,
            MetricUnit::Score0To100,
            2,
        ),
        (
            "wallet_retention",
            FormulaId::WalletRetention,
            MetricUnit::Percent,
            2,
        ),
    ] {
        let spec = formula_spec(metric_key, 1).unwrap();
        assert_eq!(spec.formula, formula);
        assert_eq!(spec.unit, unit);
        assert_eq!(spec.scale, scale);
    }
    assert_eq!(MetricUnit::Score0To100.as_str(), "score");
    assert_eq!(MetricUnit::Percent.as_str(), "percent");

    let organic = |overall_score_scaled: u64| {
        compute(
            "organic_readiness_score",
            1,
            make(MetricInputPayload::OrganicReadiness(
                OrganicReadinessScoreInput {
                    overall_score_scaled,
                },
            )),
            0,
        )
    };
    assert_eq!(organic(0).unwrap().value.value, Some(0));
    assert_eq!(organic(7_250).unwrap().value.value, Some(7_250));
    assert_eq!(organic(10_000).unwrap().value.value, Some(10_000));
    assert_eq!(
        organic(10_001),
        Err(MetricError::InvalidInput(
            "organic readiness score must be between 0 and 100".to_owned()
        ))
    );

    let wallet = |retained_wallets: u64, prior_wallets: u64| {
        compute(
            "wallet_retention",
            1,
            make(MetricInputPayload::WalletRetention(WalletRetentionInput {
                retained_wallets,
                prior_wallets,
            })),
            0,
        )
    };
    assert_eq!(wallet(40, 100).unwrap().value.value, Some(4_000));
    assert_eq!(wallet(100, 100).unwrap().value.value, Some(10_000));
    assert_eq!(wallet(0, 100).unwrap().value.value, Some(0));
    assert_eq!(wallet(1, 160).unwrap().value.value, Some(62));
    assert_eq!(wallet(3, 160).unwrap().value.value, Some(188));
    assert_eq!(
        wallet(1, 0),
        Err(MetricError::InvalidInput(
            "wallet retention prior wallets must be positive".to_owned()
        ))
    );
    assert_eq!(
        wallet(2, 1),
        Err(MetricError::InvalidInput(
            "retained wallets cannot exceed prior wallets".to_owned()
        ))
    );
    assert!(matches!(
        compute(
            "organic_readiness_score",
            1,
            make(MetricInputPayload::WalletRetention(WalletRetentionInput {
                retained_wallets: 1,
                prior_wallets: 1,
            })),
            0,
        ),
        Err(MetricError::FormulaMismatch { .. })
    ));
}
