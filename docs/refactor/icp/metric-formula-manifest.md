# Kokonut metric formula manifest

**Status:** source inventory; no formulas invented; no implementation claim. Phase 6 PR6 `soil_carbon_delta` is the one expanded ICP formula.

Scope: seeded + Kernel candidate + legacy PostgreSQL + `services.metrics` + relevant `services.analytics`. This committed snapshot records source evidence, not runtime registration; no formula is implied active merely because its source row exists. Re-scan `schemas/seeds`, `services/metrics`, `services/analytics`, `rust/crates/kokonut-metric`, and `rust/canisters/kokonut-core` before migration.

## How to read

- **Seeded** means source `INSERT INTO metric_definition`, not proof currently active, verified, correct, or ported.
- `null` / `UNKNOWN` means source does not state it; no values inferred.
- **Legacy** formula + unit + source + period + inclusion/exclusion do **not** prove consent, verification, replay, rejection, rework, retention, provenance completeness, scale, rounding, privacy, or production readiness.
- **ICP implemented** currently `loss_rate_pct`, `first_time_through_yield_pct`, `soil_carbon_delta`, `governed_lead_time_days`, `rework_rate_pct`, `bio_batch_yield_pct`, `bio_input_provenance_rate_pct`, `bio_lac_input_share_pct`, `bio_quality_test_pass_rate_pct`, `bio_recipe_reuse_count`, `bio_distribution_recipient_count`, `grant_dependency_pct`, `reinvestment_rate_pct`, `public_goods_allocation_pct`, `sustainability_runway_months`, `risk_mitigation_coverage_pct`, `forecast_mae`, `forecast_accuracy_pct`, `farm_launch_cost_usd`, `cost_per_planned_farm_usd`, `projected_roi_pct`, `cost_per_beneficiary_usd`, `cost_per_hectare_restored_usd`, `downside_runway_months`, `adoption_barrier_resolution_pct`, `open_source_artifact_reuse_count`, `training_improvement_pct`, `revenue_per_acre_usd`, `capital_efficiency_usd_per_output`, `regenerative_cost_savings_pct`, `practice_payback_months`, `governance_decision_latency_days`, `capital_leverage_ratio`, `objective_completion_pct`, `needs_resolution_rate`, `grant_funding_rate`, `network_species_diversity`, `emergency_response_time_days`, `demand_coverage_pct`, `market_penetration_pct`, `demand_supply_gap_tonnes`, `buyer_retention_rate`, `local_language_reporting_coverage`, `training_access_hours`, `cultural_capital_activity_count`, `anti_capture_policy_count`, `federation_protocol_count`, `mutual_aid_support_count`, `redistribution_mechanism_count`, `participatory_signal_experiment_count`, `commons_redistribution_pct`, `operator_or_community_allocation_pct`, `operator_time_reclaimed_hours`, `field_reporting_burden_reduction_pct`, `aligned_capital_share_pct`, `extractive_capital_risk_count`, `governance_representation_coverage_pct`, `land_stewardship_commitment_count`, `ebf_air_quality_score`, `ebf_water_management_score`, `ebf_soil_health_score`, `ebf_biodiversity_score`, `ebf_carbon_sequestration_score`, `ebf_equity_community_score`, `ebf_implementation_quality_score`, `ebf_overall_score`, `benefit_distribution_transparency`, `community_trust_signal`, `operator_capability_score`, `worker_safety_signal`, `scaling_readiness_score`, `capital_provider_utility_score`, `gnh_alignment_score`, `cultural_preservation_activity_count`, `local_language_access_coverage_pct`, `renewable_energy_share_pct`, `vulnerable_group_access_coverage_pct`, `foundational_wellbeing_score`, `peace_and_safety_signal`, `tree_survival_rate_pct`, `community_governance_participation_pct`, `adaptive_stewardship_action_completion_pct`, `replication_readiness_score`, `hectares_restored`, `ecological_interaction_count`, `trophic_balance_index`, `energy_flow_efficiency_pct`, `population_stability_index`, `pest_outbreak_probability`, `biocontrol_effectiveness_pct`, `labor_efficiency_kg_per_hour`, `resource_intensity_index`, `yield_delta_kg`, `species_richness_per_ha`, `rainfall_irrigation_delta_mm`, `leaf_litter_rate_kg_per_day`, `feed_conversion_ratio`, `decomposition_rate_pct_per_day`, `predation_rate_per_day`, `token_rewards_per_epoch`, `reward_calibration_score`, `organic_input_compliance_pct`, `tree_density_per_ha`, `discount_rate_pct`, `water_use_efficiency_kg_m3`, `energy_use_efficiency_kg_kwh`, `fertilizer_use_efficiency_kg_kg`, `pesticide_intensity_kg_ha`, `nutrient_use_efficiency_pct`, `biological_control_pct`, `chemical_use_reduction_pct`, `buyer_pipeline_value`, `demand_seasonality_index`, `buyer_diversification_score`, `allocated_shared_cost`, `baseline_asset_value`, `baseline_cash_flow`, `baseline_cost`, `baseline_revenue`, `crop_noi`, `crop_revenue`, `direct_crop_cost`, `net_crop_revenue`, `value_flowed`, `digital_lego_usage`, `biodiversity_delta`, `attestation_coverage`, `operating_margin_pct`, `npv_usd`, `irr_pct`, `modified_irr_pct`, `soil_carbon_delta_t_ha`, `species_diversity_delta`, `land_productivity_usd_ha`, `ipm_compliance_score`, `community_veto_enabled`, `pseudonymous_participation_enabled`, `landlord_dependency_risk_level`, `fossil_energy_displacement_estimate`, `organic_readiness_score`, `wallet_retention`.
- **No invented numeric policy.** Scale/rounding stays `UNKNOWN` unless explicitly in repo.

## Counts

- **141** unique seeded metric keys.
- **158** `metric_definition` rows in seeds across **28** insertion statements.
- **17** extra duplicate occurrences; duplicated keys: `crop_revenue`, `net_crop_revenue`, `direct_crop_cost`, `allocated_shared_cost`, `crop_noi`, `loss_rate_pct`, `operating_margin_pct`, `baseline_revenue`, `baseline_asset_value`, `baseline_cash_flow`, `baseline_cost`, `value_flowed`, `wallet_retention`, `digital_lego_usage`, `soil_carbon_delta`, `biodiversity_delta`, `attestation_coverage`.
- **20** `services/metrics/calculators` modules.
- **221** additional `compute_*`/`calculate_*` helpers across `services`.
- **141** implemented ICP `FORMULA_SPECS`.

### Canonical baseline seed + duplicated reinsertion

`schemas/seeds/000_metric_definitions.sql`: 17 formulas. `schemas/seeds/006_pilot_farm_dao.sql`: same 17 metric keys reinserted (`ON CONFLICT` variants); total unique keys include extended seeds.

## Schema + verification sources

- `schemas/postgres/007_modeled_outputs.sql` `metric_definition`, `metric_version`, `metric_value`.
- `schemas/postgres/024_metric_governance_enforcement.sql` `record_metric_definition_version`, formula/source/inclusion/exclusion/unit/data-type versioning.
- `schemas/postgres/703_location_scoped_metric_value_kernel.sql`, `schemas/postgres/681_runtime_metric_definition_read_only.sql`, `schemas/postgres/689_prm_portfolio_metric_scope.sql`.
- `services/metrics/engine.py`, `services/metrics/calculators`, `services/gateway/metric_value_writes.py`, `services/workflow_specs/metric_value.py`.
- `docs/refactor/agents-domain-rules-reference.md`, `docs/refactor/icp-native-architecture-and-implementation-prd.md`.

### Legacy output requirements actually present

`metric_value` has `location`, `period_start`, `period_end`, `value NUMERIC(15,4)`, `unit`, `computation_method`, `source_record_ids`, `computed_at`, `verified`, `metadata`. **Output `NUMERIC(15,4)` storage scale is not per-formula output scale.** Publication + consent + reviewer + rejection + replay + rework require ICP/PRD + governance checks; not inferred.

### ICP requirements actually present

`MetricComputationRequest` `organization`, `location`, `metric_key`, `formula_version`, `period_start`, `period_end`, `input.source_records`, `input_digest`, `public_consent`, `public_summary`. `MetricValue` `Draft`,`Verified`,`Rejected`, `computed_by`, `reviewed_by`, `reviewed_at`, `review_reason`, `public_*`. `compute_metric`, `verify_metric_value`, `reject_metric_value`, `get_public_metric_value`. `FarmActivity`, `Harvest`, `Inventory`, `Traceability`, `Batch` sources. No invented per-formula fields.

## Complete seeded formula inventory

All fields from `metric_definition`; `UNKNOWN` means absent + not inferred. `source_file` + `line` + `occurrences`.

| metric_key | display_name | formula | source_tables | inclusion_rules | exclusion_rules | unit | data_type | update_frequency | version | active | validation_tests | source_file | icp_status | legacy_calculator |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| adaptive_stewardship_action_completion_pct | Adaptive Stewardship Action Completion % | completed_corrective_actions / corrective_actions * 100 | adaptive_stewardship_review | Use published reviews with triggers and responsible role. | Exclude actions without review cadence. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100", "review cadence present"]'::jsonb | schemas/seeds/040_regenerative_outcomes_and_stewardship.sql:8 | implemented | UNKNOWN |
| adoption_barrier_resolution_pct | Adoption Barrier Resolution % | (resolved + mitigating barriers) / total barriers * 100 | adoption_barrier_assessment | Use published barrier assessments grouped by scope/category. | Exclude raw private stakeholder concerns. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100", "barrier category present"]'::jsonb | schemas/seeds/041_open_source_capitalist_scaling.sql:8 | implemented | UNKNOWN |
| aligned_capital_share_pct | Aligned Capital Share % | aligned_or_conditional_assessments / total_assessments * 100 | capital_alignment_assessment, capital_source | Use published capital alignment assessments only. | Exclude private terms unless summarized safely. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100", "assessment status published"]'::jsonb | schemas/seeds/038_commons_liberation_and_stewardship.sql:8 | implemented | UNKNOWN |
| allocated_shared_cost | Allocated Shared Cost | SUM(crop_cost_allocation.allocated_amount) | crop_cost_allocation, expense_event | Only verified allocations | None | currency | currency | daily | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/allocated_shared_cost.py |
| anti_capture_policy_count | Anti-Capture Policy Count | COUNT anti_capture_governance_policy | anti_capture_governance_policy | Use published policies with public summaries. | Exclude promised DAO mechanisms without policy records. | count | integer | quarterly | 1 | TRUE | '["policy scope present"]'::jsonb | schemas/seeds/042_kokonut_commons_governance.sql:8 | implemented | UNKNOWN |
| attestation_coverage | Attestation Coverage | COUNT(published) / COUNT(eligible) * 100 | attestation_record, mrv_claim | All eligible claims | None | percentage | percentage | monthly | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/attestation_coverage.py |
| baseline_asset_value | Baseline Asset Value | location.baseline_asset_value | location | Set at onboarding | None | currency | currency | once | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/baseline_asset_value.py |
| baseline_cash_flow | Baseline Cash Flow | location.baseline_cash_flow | location | Set at onboarding | None | currency | currency | once | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/baseline_cash_flow.py |
| baseline_cost | Baseline Cost | location.baseline_cost | location | Set at onboarding | None | currency | currency | once | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/baseline_cost.py |
| baseline_revenue | Baseline Revenue | location.baseline_revenue | location | Set at onboarding | None | currency | currency | once | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/baseline_revenue.py |
| benefit_distribution_transparency | Benefit Distribution Transparency | Published benefit allocation evidence normalized to 0-10 | value_flow_event, governance_event, participatory_action_record, wellbeing_metric_observation | Use published public-goods, value-flow, and governance records. | Exclude private household-level distribution notes. | score_0_10 | numeric | quarterly | 1 | TRUE | '["0 <= value <= 10", "public summary present"]'::jsonb | schemas/seeds/035_holistic_wellbeing.sql:8 | implemented | UNKNOWN |
| bio_batch_yield_pct | Bio Batch Yield % | (output_kg_total / input_kg_total) * 100 | bio_factory_batch | Use reviewed batches with documented input and output weights. | Exclude draft batches and unverified yield claims. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 200", "input_kg_total > 0"]'::jsonb | schemas/seeds/044_bio_factory_operations.sql:8 | implemented | UNKNOWN |
| bio_distribution_recipient_count | Bio Distribution Recipient Count | count(DISTINCT recipient_name) | bio_factory_distribution | Use published distribution records. | Exclude private recipient identities where consent is not given. | count | integer | quarterly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/044_bio_factory_operations.sql:8 | implemented | UNKNOWN |
| bio_input_provenance_rate_pct | Input Provenance Verification Rate % | verified_count / total_count * 100 | bio_input_provenance | Use published input records with supplier_verified flagged. | Exclude private supplier terms and unverified supplier names. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100", "total_count > 0"]'::jsonb | schemas/seeds/044_bio_factory_operations.sql:8 | implemented | UNKNOWN |
| bio_lac_input_share_pct | LAC Regional Input Share % | lac_count / total_count * 100 | bio_input_provenance | Use published inputs with origin_country and origin_region populated. | Exclude records without geographic provenance. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100", "total_count > 0"]'::jsonb | schemas/seeds/044_bio_factory_operations.sql:8 | implemented | UNKNOWN |
| bio_quality_test_pass_rate_pct | Bio Quality Test Pass Rate % | pass_count / total_count * 100 | bio_factory_quality_test | Use reviewed tests with documented measured values. | Exclude pending or unverified test results. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100", "total_count > 0"]'::jsonb | schemas/seeds/044_bio_factory_operations.sql:8 | implemented | UNKNOWN |
| bio_recipe_reuse_count | Recipe Reuse Count | count(bio_factory_batch where recipe_id = X) | bio_factory_batch, bio_recipe_library | Use published batches with a documented recipe reference. | Exclude draft or one-off recipes that have not been reproduced. | count | integer | quarterly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/044_bio_factory_operations.sql:8 | implemented | UNKNOWN |
| biocontrol_effectiveness_pct | Biocontrol Effectiveness % | avg(pest_reduction_pct) from biocontrol_release where status in verified/published | biocontrol_release | Use published biocontrol releases with follow_up data. | Exclude releases without follow_up measurements. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100"]'::jsonb | schemas/seeds/047_ecological_modeling_v2.sql:9 | implemented | UNKNOWN |
| biodiversity_delta | Biodiversity Delta | after_observation.species_count - baseline.species_count | species_observation | Verified observations | None | count | count | quarterly | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/biodiversity_delta.py |
| biological_control_pct | Biological Control Share % | (biological_interventions / total_interventions) * 100 | pest_intervention | UNKNOWN | UNKNOWN | % | numeric | quarterly | UNKNOWN | UNKNOWN | ["0 <= value <= 100"] | schemas/seeds/092_if_efficiency_metrics.sql:25 | implemented | UNKNOWN |
| buyer_diversification_score | Buyer Diversification Score | (1 - SUM(share_i^2)) * 100 | sales_event, partner | Only verified/published sales | None | score | numeric | monthly | 1 | TRUE | '["0 <= value <= 100"]'::jsonb | schemas/seeds/069_demand_analysis.sql:12 | implemented | UNKNOWN |
| buyer_pipeline_value | Buyer Pipeline Value | SUM(price_offered * quantity_requested) WHERE commitment_level IN ('firm', 'probable') AND status != 'rejected' | buyer_demand_signal | Only firm and probable signals | Exclude exploratory and possible signals | currency | numeric | weekly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/069_demand_analysis.sql:12 | implemented | UNKNOWN |
| buyer_retention_rate | Buyer Retention Rate | COUNT(buyers_active_both_periods) / COUNT(buyers_active_prior_period) * 100 | sales_event, partner | Only verified/published sales | Exclude one-time buyers | percentage | numeric | monthly | 1 | TRUE | '["0 <= value <= 100"]'::jsonb | schemas/seeds/069_demand_analysis.sql:12 | implemented | UNKNOWN |
| capital_efficiency_usd_per_output | Capital Efficiency USD Per Output | gross_output_value_usd / capital_deployed_usd | capital_efficiency_scenario | Use published scenarios with documented assumptions. | Exclude draft scenarios and guaranteed-return claims. | ratio | numeric | quarterly | 1 | TRUE | '["capital_deployed_usd > 0", "value >= 0"]'::jsonb | schemas/seeds/037_capital_efficiency_and_utility.sql:8 | implemented | UNKNOWN |
| capital_leverage_ratio | Capital Leverage Ratio | (gross_output_value_usd + public_goods_value_usd) / capital_deployed_usd | capital_efficiency_scenario | Use public-safe scenario values and documented assumptions. | Exclude private capital terms and unsupported multiplier claims. | ratio | numeric | quarterly | 1 | TRUE | '["capital_deployed_usd > 0", "value >= 0"]'::jsonb | schemas/seeds/037_capital_efficiency_and_utility.sql:8 | implemented | UNKNOWN |
| capital_provider_utility_score | Capital Provider Utility Score | Reviewer-normalized 0-10 scenario score | capital_provider_utility_scenario | Use published public-safe utility scenarios with limitations. | Exclude securities-style guaranteed-return claims. | score_0_10 | numeric | quarterly | 1 | TRUE | '["0 <= value <= 10", "limitations present"]'::jsonb | schemas/seeds/037_capital_efficiency_and_utility.sql:8 | implemented | UNKNOWN |
| chemical_use_reduction_pct | Chemical Use Reduction % | ((previous_period_kg - current_period_kg) / previous_period_kg) * 100 | pesticide_application_log | UNKNOWN | UNKNOWN | % | numeric | quarterly | UNKNOWN | UNKNOWN | ["-100 <= value <= 100"] | schemas/seeds/092_if_efficiency_metrics.sql:25 | implemented | UNKNOWN |
| commons_redistribution_pct | Commons Redistribution % | commons_allocation_pct | commons_redistribution_policy, financial_sustainability_plan | Use policy-specific allocation percentage. | Do not imply majority allocation unless policy is active and published. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100"]'::jsonb | schemas/seeds/042_kokonut_commons_governance.sql:8 | implemented | UNKNOWN |
| community_governance_participation_pct | Community Governance Participation % | represented_groups / target_groups * 100 | community_governance_mechanism, governance_inclusion_observation | Use public-safe group summaries. | Exclude raw private identity records. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100", "privacy-safe groups"]'::jsonb | schemas/seeds/040_regenerative_outcomes_and_stewardship.sql:8 | implemented | UNKNOWN |
| community_trust_signal | Community Trust Signal | Privacy-safe stakeholder feedback balance and review coverage normalized to 0-10 | stakeholder_feedback, stakeholder_feedback_review, wellbeing_metric_observation | Use aggregate, consent-safe feedback and review counts. | Exclude raw private feedback and household-level observations. | score_0_10 | numeric | quarterly | 1 | TRUE | '["0 <= value <= 10", "privacy-safe aggregation"]'::jsonb | schemas/seeds/035_holistic_wellbeing.sql:8 | implemented | UNKNOWN |
| community_veto_enabled | Community Veto Enabled | community_veto_enabled | anti_capture_governance_policy, community_governance_mechanism | Use public-safe governance records. | Exclude informal or private veto claims. | boolean | boolean | quarterly | 1 | TRUE | '["public summary present"]'::jsonb | schemas/seeds/042_kokonut_commons_governance.sql:8 | implemented | UNKNOWN |
| cost_per_beneficiary_usd | Cost Per Beneficiary USD | total_launch_cost_usd / expected_beneficiary_count | farm_launch_unit_economics, regenerative_outcome_summary | Use aggregate beneficiary counts only. | Exclude household-level or identity-sensitive beneficiary data. | USD/beneficiary | numeric | quarterly | 1 | TRUE | '["value >= 0", "aggregate beneficiary count"]'::jsonb | schemas/seeds/041_open_source_capitalist_scaling.sql:8 | implemented | UNKNOWN |
| cost_per_hectare_restored_usd | Cost Per Hectare Restored USD | total_launch_cost_usd / planned_hectares | farm_launch_unit_economics, regenerative_outcome_summary | Use documented hectares or published planned hectares. | Exclude unverified expansion acreage. | USD/hectare | numeric | quarterly | 1 | TRUE | '["value >= 0", "hectares > 0"]'::jsonb | schemas/seeds/041_open_source_capitalist_scaling.sql:8 | implemented | UNKNOWN |
| cost_per_planned_farm_usd | Cost Per Planned Farm USD | total_launch_cost_usd / planned_farm_count | farm_launch_unit_economics, network_scaling_target | Use records with planned farm count greater than zero. | Exclude already-operating farm claims without governed registry evidence. | USD/farm | numeric | quarterly | 1 | TRUE | '["value >= 0", "planned_farm_count > 0"]'::jsonb | schemas/seeds/041_open_source_capitalist_scaling.sql:8 | implemented | UNKNOWN |
| crop_noi | Crop NOI | net_crop_revenue - direct_crop_cost - allocated_shared_cost | noi_snapshot, crop_cycle | Only verified data | None | currency | currency | daily | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/crop_noi.py |
| crop_revenue | Crop Revenue | SUM(sales_event.total_amount) WHERE status = verified | sales_event, crop_cycle | Only verified sales | Exclude returns and cancelled sales | currency | currency | daily | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/crop_revenue.py |
| cultural_capital_activity_count | Cultural Capital Activity Count | COUNT(cultural_context_record) WHERE status = published | cultural_context_record | Use published, consented public summaries only for public reporting. | Exclude private cultural knowledge and non-consented stories. | count | count | quarterly | 1 | TRUE | '["value >= 0", "public records consented"]'::jsonb | schemas/seeds/035_holistic_wellbeing.sql:8 | implemented | UNKNOWN |
| cultural_preservation_activity_count | Cultural Preservation Activity Count | COUNT(cultural_preservation_plan WHERE status = published) | cultural_preservation_plan, cultural_context_record | Use consented and published public summaries only. | Exclude private cultural knowledge and non-consented stories. | count | count | quarterly | 1 | TRUE | '["value >= 0", "consent protocol present"]'::jsonb | schemas/seeds/039_gnh_alignment_and_inclusion.sql:8 | implemented | UNKNOWN |
| decomposition_rate_pct_per_day | Decomposition Rate (%/day) | avg(mass_loss_pct / deployment_days) from decomposition_measurement where status in verified/published | decomposition_measurement | Use published decomposition measurements with retrieval data. | Exclude records without retrieval_date or final_dry_weight_g. | percentage_per_day | numeric | monthly | 1 | TRUE | '["value >= 0", "value <= 100"]'::jsonb | schemas/seeds/050_remaining_gaps.sql:9 | implemented | UNKNOWN |
| demand_coverage_pct | Demand Coverage % | confirmed_demand_tonnes / projected_production_tonnes * 100 | production_market_match, demand_forecast, forecast_output | Only verified/published match records | Exclude exploratory buyer signals | percentage | numeric | weekly | 1 | TRUE | '["0 <= value <= 100"]'::jsonb | schemas/seeds/069_demand_analysis.sql:12 | implemented | UNKNOWN |
| demand_seasonality_index | Demand Seasonality Index | max_monthly_avg / min_monthly_avg | demand_trend | Only verified trend analysis with 12+ months data | None | ratio | numeric | quarterly | 1 | TRUE | '["value >= 1"]'::jsonb | schemas/seeds/069_demand_analysis.sql:12 | implemented | UNKNOWN |
| demand_supply_gap_tonnes | Demand-Supply Gap (tonnes) | total_demand_tonnes - projected_production_tonnes | production_market_match | Only verified match records | None | tonnes | numeric | weekly | 1 | TRUE | '[]'::jsonb | schemas/seeds/069_demand_analysis.sql:12 | implemented | UNKNOWN |
| digital_lego_usage | Digital Lego Usage | COUNT(DISTINCT protocol_id) WHERE verified = true | digital_lego_usage | Verified interactions only | None | count | count | weekly | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/digital_lego.py |
| direct_crop_cost | Direct Crop Cost | SUM(expense_event.amount) WHERE crop_cycle_id IS NOT NULL AND allocation_method = direct | expense_event, crop_cycle | Only verified/published expenses with direct allocation | Exclude shared costs | currency | currency | daily | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/direct_crop_cost.py |
| discount_rate_pct | Discount Rate | user_configured | farm_launch_unit_economics, capital_efficiency_scenario | Active configurations only | None | percentage | numeric | quarterly | 1 | TRUE | '["0 < value <= 50"]'::jsonb | schemas/seeds/070_financial_enhancements.sql:9 | implemented | UNKNOWN |
| downside_runway_months | Downside Runway Months | downside_runway_months from perpetual_value_stress_test | perpetual_value_stress_test, financial_sustainability_plan | Use stress tests with explicit assumptions and mitigation actions. | Exclude unstated or private financing assumptions. | months | numeric | quarterly | 1 | TRUE | '["value >= 0", "stress_type present"]'::jsonb | schemas/seeds/041_open_source_capitalist_scaling.sql:8 | implemented | UNKNOWN |
| ebf_air_quality_score | EBF Air Quality Score | Generated from EBF rubric and approved source metrics. | ebf_score, ebf_score_evidence, metric_value | Include reviewed EBF air quality score rows with evidence links. | Exclude draft-only scores from public reporting. | score_0_10 | numeric | annually | 1 | TRUE | '["0 <= value <= 10", "public score requires evidence maturity >= 4"]'::jsonb | schemas/seeds/032_ebf_rubric.sql:105 | implemented | UNKNOWN |
| ebf_biodiversity_score | EBF Biodiversity Score | Generated from EBF rubric and approved source metrics. | ebf_score, ebf_score_evidence, metric_value | Include reviewed EBF biodiversity score rows with evidence links. | Exclude draft-only scores from public reporting. | score_0_10 | numeric | annually | 1 | TRUE | '["0 <= value <= 10", "public score requires evidence maturity >= 4"]'::jsonb | schemas/seeds/032_ebf_rubric.sql:105 | implemented | UNKNOWN |
| ebf_carbon_sequestration_score | EBF Carbon Sequestration Score | Generated from EBF rubric and approved source metrics; public carbon scoring requires Level 6 evidence. | ebf_score, ebf_score_evidence, metric_value | Include reviewed EBF carbon score rows with Level 6 evidence for public reporting. | Exclude non-Level-6 public carbon scores. | score_0_10 | numeric | annually | 1 | TRUE | '["0 <= value <= 10", "public carbon score requires evidence maturity = 6"]'::jsonb | schemas/seeds/032_ebf_rubric.sql:112 | implemented | UNKNOWN |
| ebf_equity_community_score | EBF Equity & Community Score | Generated from EBF rubric and approved public-safe aggregate source metrics. | ebf_score, ebf_score_evidence, stakeholder_feedback, stakeholder_outcome | Include aggregate, consent-safe equity evidence only. | Exclude raw private stakeholder feedback from public reporting. | score_0_10 | numeric | annually | 1 | TRUE | '["0 <= value <= 10", "public equity evidence uses consent-safe summaries"]'::jsonb | schemas/seeds/032_ebf_rubric.sql:113 | implemented | UNKNOWN |
| ebf_implementation_quality_score | EBF Implementation Quality Score | Generated from EBF rubric and approved source metrics. | ebf_score, ebf_score_evidence, regenerative_practice_checklist, farm_activity | Include reviewed implementation quality evidence with score linkage. | Exclude draft-only operational notes from public reporting. | score_0_10 | numeric | annually | 1 | TRUE | '["0 <= value <= 10", "public score requires evidence maturity >= 4"]'::jsonb | schemas/seeds/032_ebf_rubric.sql:114 | implemented | UNKNOWN |
| ebf_overall_score | EBF Overall Score | Average of available pillar scores after evidence gates and calibration review. | ebf_scorecard, ebf_score | Include scorecards with seven pillar scores and documented calibration. | Do not use as farm ranking; preserve caveats and confidence context. | score_0_10 | numeric | annually | 1 | TRUE | '["0 <= value <= 10", "published scorecard requires evidence maturity >= 4"]'::jsonb | schemas/seeds/032_ebf_rubric.sql:115 | implemented | UNKNOWN |
| ebf_soil_health_score | EBF Soil Health Score | Generated from EBF rubric and approved source metrics. | ebf_score, ebf_score_evidence, metric_value | Include reviewed EBF soil health score rows with evidence links. | Exclude draft-only scores from public reporting. | score_0_10 | numeric | annually | 1 | TRUE | '["0 <= value <= 10", "public score requires evidence maturity >= 4"]'::jsonb | schemas/seeds/032_ebf_rubric.sql:105 | implemented | UNKNOWN |
| ebf_water_management_score | EBF Water Management Score | Generated from EBF rubric and approved source metrics. | ebf_score, ebf_score_evidence, metric_value | Include reviewed EBF water management score rows with evidence links. | Exclude draft-only scores from public reporting. | score_0_10 | numeric | annually | 1 | TRUE | '["0 <= value <= 10", "public score requires evidence maturity >= 4"]'::jsonb | schemas/seeds/032_ebf_rubric.sql:105 | implemented | UNKNOWN |
| ecological_interaction_count | Ecological Interaction Count | count(ecological_interaction where status in verified/published) | ecological_interaction | Use published interaction records with evidence_maturity >= 3. | Exclude draft or rejected interactions. | count | integer | quarterly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/046_ecological_modeling.sql:8 | implemented | UNKNOWN |
| emergency_response_time_days | Emergency Response Time | avg(recovery_date - detection_date) from emergency_incident where status = resolved | emergency_incident | Use resolved emergency incidents. | Exclude unresolved or escalated incidents. | days | numeric | quarterly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/056_emergency_response.sql:9 | implemented | UNKNOWN |
| energy_flow_efficiency_pct | Energy Flow Efficiency % | avg(conversion_efficiency_pct) from energy_flow_measurement | energy_flow_measurement | Use published energy flow records with valid efficiency percentages. | Exclude records without measured efficiency. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100"]'::jsonb | schemas/seeds/046_ecological_modeling.sql:8 | implemented | UNKNOWN |
| energy_use_efficiency_kg_kwh | Energy Use Efficiency (kg/kWh) | harvest_yield_kg / total_energy_kwh | harvest_yield_observation, energy_reading | UNKNOWN | UNKNOWN | kg/kWh | numeric | seasonal | UNKNOWN | UNKNOWN | ["value >= 0", "total_energy_kwh > 0"] | schemas/seeds/092_if_efficiency_metrics.sql:10 | implemented | UNKNOWN |
| extractive_capital_risk_count | Extractive Capital Risk Count | COUNT(capital_alignment_assessment WHERE extractive_risk_level IN high, critical) | capital_alignment_assessment | Use published assessments with public summaries. | Exclude unreviewed allegations and private negotiations. | count | count | quarterly | 1 | TRUE | '["value >= 0", "risk level present"]'::jsonb | schemas/seeds/038_commons_liberation_and_stewardship.sql:8 | implemented | UNKNOWN |
| farm_launch_cost_usd | Farm Launch Cost USD | total_launch_cost_usd from farm_launch_unit_economics | farm_launch_unit_economics, scaling_roadmap_milestone, financial_sustainability_plan | Use published launch economics with public assumptions. | Exclude private capital terms and unsupported farm-count claims. | USD | numeric | quarterly | 1 | TRUE | '["value >= 0", "assumptions documented"]'::jsonb | schemas/seeds/041_open_source_capitalist_scaling.sql:8 | implemented | UNKNOWN |
| federation_protocol_count | Federation Protocol Count | COUNT federation_protocol | federation_protocol | Use published protocols with anti-extractive safeguards. | Exclude unsupported live network claims. | count | integer | quarterly | 1 | TRUE | '["safeguards documented"]'::jsonb | schemas/seeds/042_kokonut_commons_governance.sql:8 | implemented | UNKNOWN |
| feed_conversion_ratio | Feed Conversion Ratio | sum(feed_kg) / sum(weight_gain_kg) from feed_intake_record | feed_intake_record, livestock_group | Use published feed intake records linked to active livestock groups. | Exclude records without weight gain data. | ratio | numeric | monthly | 1 | TRUE | '["value > 0"]'::jsonb | schemas/seeds/050_remaining_gaps.sql:9 | implemented | UNKNOWN |
| fertilizer_use_efficiency_kg_kg | Fertilizer Use Efficiency (kg yield/kg input) | harvest_yield_kg / total_fertilizer_kg | harvest_yield_observation, nutrient_input | UNKNOWN | UNKNOWN | kg/kg | numeric | seasonal | UNKNOWN | UNKNOWN | ["value >= 0", "total_fertilizer_kg > 0"] | schemas/seeds/092_if_efficiency_metrics.sql:10 | implemented | UNKNOWN |
| field_reporting_burden_reduction_pct | Field Reporting Burden Reduction % | (baseline_hours - observed_hours) / baseline_hours * 100 | time_liberation_observation | Use governed observations with operator-facing public summary. | Exclude claims without operator-visible benefit. | percentage | numeric | monthly | 1 | TRUE | '["-100 <= value <= 100", "baseline_hours > 0"]'::jsonb | schemas/seeds/038_commons_liberation_and_stewardship.sql:8 | implemented | UNKNOWN |
| first_time_through_yield_pct | First-Time-Through Yield (%) | published_without_rejection / published * 100 | lifecycle_transition | Entity reached published within the reporting period. | Entities never published are excluded. | percent | percentage | daily | 1 | TRUE | [{"test": "value >= 0 AND value <= 100", "description": "FTTY must be between 0 and 100 percent"}] | schemas/seeds/103_flow_metrics.sql:12 | implemented | services/metrics/calculators/first_time_through_yield.py |
| forecast_accuracy_pct | Forecast Accuracy % | 100 - avg(percentage_error) from prediction_accuracy_record where metric_name = yield and status in verified/published | prediction_accuracy_record | Use published yield prediction accuracy records. | Exclude records without percentage_error. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100"]'::jsonb | schemas/seeds/049_model_validation.sql:9 | implemented | UNKNOWN |
| forecast_mae | Forecast Mean Absolute Error | avg(absolute_error) from prediction_accuracy_record where status in verified/published | prediction_accuracy_record | Use published prediction accuracy records with actual values. | Exclude records without actual_value. | unit_of_metric | numeric | quarterly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/049_model_validation.sql:9 | implemented | UNKNOWN |
| fossil_energy_displacement_estimate | Fossil Energy Displacement Estimate | renewable_kwh * fossil_grid_or_generator_factor | renewable_energy_plan, ghg_emission_factor | Use conservative estimates and publish implementation status. | Exclude carbon-credit claims without third-party verification. | tCO2e | numeric | quarterly | 1 | TRUE | '["value >= 0", "methodology documented"]'::jsonb | schemas/seeds/039_gnh_alignment_and_inclusion.sql:8 | implemented | UNKNOWN |
| foundational_wellbeing_score | Foundational Well-being Score | Reviewer-normalized score by wellbeing domain | foundational_wellbeing_observation, wellbeing_metric_observation, stakeholder_feedback | Use published or aggregate consent-safe observations. | Exclude raw private feedback and household-level details. | score_0_10 | numeric | quarterly | 1 | TRUE | '["0 <= value <= 10", "domain present"]'::jsonb | schemas/seeds/039_gnh_alignment_and_inclusion.sql:8 | implemented | UNKNOWN |
| gnh_alignment_score | GNH Alignment Score | Reviewer-normalized 0-10 by domain | gnh_alignment_assessment | Use published domain assessments with safeguards and gaps. | Exclude Bhutan-readiness claims without local review. | score_0_10 | numeric | quarterly | 1 | TRUE | '["0 <= value <= 10", "domain present"]'::jsonb | schemas/seeds/039_gnh_alignment_and_inclusion.sql:8 | implemented | UNKNOWN |
| governance_decision_latency_days | Governance Decision Latency Days | decision_at - proposal_created_at | governance_throughput_observation, governance_event, dao_proposal | Use proposal creation and execution timestamps from governed records. | Exclude private off-platform discussions without timestamps. | days | numeric | monthly | 1 | TRUE | '["value >= 0", "proposal_code present"]'::jsonb | schemas/seeds/037_capital_efficiency_and_utility.sql:8 | implemented | UNKNOWN |
| governance_representation_coverage_pct | Governance Representation Coverage % | represented_groups / target_groups * 100 | governance_inclusion_observation | Use public-safe representation summaries. | Exclude raw identity details and private protected-class records. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100", "privacy-safe representation"]'::jsonb | schemas/seeds/038_commons_liberation_and_stewardship.sql:8 | implemented | UNKNOWN |
| governed_lead_time_days | Governed Lead Time (days) | avg(epoch(published_at - first_draft_at) / 86400) | lifecycle_transition, data_stream_post, ai_summary, impact_claim, report_snapshot, stakeholder_feedback, farm_activity, harvest_event, agent_task | Entity reached published within the reporting period. | Entities never published are excluded. | days | numeric | daily | 1 | TRUE | [{"test": "value >= 0", "description": "Lead time cannot be negative"}] | schemas/seeds/103_flow_metrics.sql:12 | implemented | services/metrics/calculators/governed_lead_time.py |
| grant_dependency_pct | Grant Dependency % | grants_received / total_inflows * 100 | cash_flow_snapshot, capital_source | Use verified cash-flow snapshots and active capital sources. | Exclude unverified pledged funding. | percentage | percentage | quarterly | 1 | TRUE | '["0 <= value <= 100", "total_inflows > 0"]'::jsonb | schemas/seeds/036_financial_resilience_and_scaling.sql:8 | implemented | UNKNOWN |
| grant_funding_rate | Grant Funding Rate | count(funded applications) / count(total applications) * 100 | grant_application_history | Use published grant application records. | Exclude draft or rejected records. | percentage | numeric | annually | 1 | TRUE | '["0 <= value <= 100"]'::jsonb | schemas/seeds/054_grant_network.sql:9 | implemented | UNKNOWN |
| hectares_restored | Hectares Restored | hectares_restored from regenerative_outcome_summary | regenerative_outcome_summary, farm_zone, underplanting_event | Use published outcome summaries with source methodology. | Exclude planned areas without intervention evidence. | hectares | numeric | quarterly | 1 | TRUE | '["value >= 0", "methodology documented"]'::jsonb | schemas/seeds/040_regenerative_outcomes_and_stewardship.sql:8 | implemented | UNKNOWN |
| ipm_compliance_score | IPM Compliance Score | scoring(scouting_frequency, threshold_adherence, intervention_ladder, record_keeping) | pest_scouting_record, pest_action_threshold, pest_intervention | UNKNOWN | UNKNOWN | score | numeric | quarterly | UNKNOWN | UNKNOWN | ["0 <= value <= 100"] | schemas/seeds/092_if_efficiency_metrics.sql:25 | implemented | UNKNOWN |
| irr_pct | Internal Rate of Return | irr(cash_flow_series) | farm_launch_unit_economics, capital_efficiency_scenario | Only verified/published records with valid cash flow series | Exclude records with fewer than 2 non-zero cash flows | percentage | numeric | quarterly | 1 | TRUE | '[]'::jsonb | schemas/seeds/070_financial_enhancements.sql:9 | implemented | UNKNOWN |
| labor_efficiency_kg_per_hour | Labor Efficiency (kg/hour) | sum(harvest_event.quantity) / sum(labor_event.hours_worked) | harvest_event, labor_event | Use verified harvest events linked to labor events via crop_cycle_id. | Exclude labor events without corresponding harvest data. | kg_per_hour | numeric | quarterly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/047_ecological_modeling_v2.sql:9 | implemented | UNKNOWN |
| land_productivity_usd_ha | Land Productivity (USD/ha) | total_revenue_usd / area_ha | revenue_event, location | UNKNOWN | UNKNOWN | USD/ha | numeric | seasonal | UNKNOWN | UNKNOWN | ["value >= 0"] | schemas/seeds/092_if_efficiency_metrics.sql:10 | implemented | UNKNOWN |
| land_stewardship_commitment_count | Land Stewardship Commitment Count | COUNT(land_stewardship_commitment WHERE status = published) | land_stewardship_commitment, tenure_rights_assessment | Use published stewardship commitments and tenure assessments. | Exclude unsupported claims of ownership transfer or landlord abolition. | count | count | quarterly | 1 | TRUE | '["value >= 0", "public summary present"]'::jsonb | schemas/seeds/038_commons_liberation_and_stewardship.sql:8 | implemented | UNKNOWN |
| landlord_dependency_risk_level | Landlord Dependency Risk Level | Reviewer-assessed risk level | land_stewardship_commitment, tenure_rights_assessment | Use reviewed tenure and stewardship evidence. | Exclude legal conclusions without source evidence. | risk_level | text | quarterly | 1 | TRUE | '["risk in low,medium,high,critical,unknown"]'::jsonb | schemas/seeds/038_commons_liberation_and_stewardship.sql:8 | implemented | UNKNOWN |
| leaf_litter_rate_kg_per_day | Leaf Litter Rate (kg/day) | avg(litter_rate_kg_per_day) from leaf_litter_measurement where status in verified/published | leaf_litter_measurement | Use published leaf litter measurements with valid litter_rate_kg_per_day. | Exclude records without litter_rate_kg_per_day. | kg_per_day | numeric | monthly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/050_remaining_gaps.sql:9 | implemented | UNKNOWN |
| local_language_access_coverage_pct | Local-Language Access Coverage % | local_language_accessible_workflows / target_workflows * 100 | cultural_preservation_plan, wellbeing_metric_observation, report_snapshot | Use reviewed local-language plans and delivery records. | Exclude unsupported translation promises. | percentage | numeric | monthly | 1 | TRUE | '["0 <= value <= 100", "language present"]'::jsonb | schemas/seeds/039_gnh_alignment_and_inclusion.sql:8 | implemented | UNKNOWN |
| local_language_reporting_coverage | Local-Language Reporting Coverage | local_language_summaries_delivered / expected_operator_summaries * 100 | wellbeing_metric_observation, report_snapshot, stakeholder_feedback | Use report delivery records and consent-safe feedback only. | Exclude private raw feedback text. | percentage | percentage | monthly | 1 | TRUE | '["0 <= value <= 100", "language recorded"]'::jsonb | schemas/seeds/035_holistic_wellbeing.sql:8 | implemented | UNKNOWN |
| loss_rate_pct | Loss Rate % | 1 - (net_harvest / gross_harvest) | harvest_event, crop_cycle | All harvest events | Exclude unrecoverable losses marked as force majeure | percentage | percentage | daily | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/loss_rate_pct.py |
| market_penetration_pct | Market Penetration % | achieved_revenue / som_value * 100 | market_size_estimate, sales_event | Only verified market size estimates | None | percentage | numeric | monthly | 1 | TRUE | '["0 <= value <= 100"]'::jsonb | schemas/seeds/069_demand_analysis.sql:12 | implemented | UNKNOWN |
| modified_irr_pct | Modified Internal Rate of Return | mirr(cash_flow_series, finance_rate, reinvestment_rate) | farm_launch_unit_economics, capital_efficiency_scenario | Only verified/published records with valid cash flow series | Exclude records without discount rate | percentage | numeric | quarterly | 1 | TRUE | '[]'::jsonb | schemas/seeds/070_financial_enhancements.sql:9 | implemented | UNKNOWN |
| mutual_aid_support_count | Mutual Aid Support Count | array_length(mutual_aid_commitments) | federation_protocol | Use public protocol commitments. | Exclude informal private commitments. | count | integer | quarterly | 1 | TRUE | '["commitment text present"]'::jsonb | schemas/seeds/042_kokonut_commons_governance.sql:8 | implemented | UNKNOWN |
| needs_resolution_rate | Needs Resolution Rate | count(resolved needs) / count(total needs) * 100 | needs_assessment | Use published needs assessments. | Exclude draft or rejected records. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100"]'::jsonb | schemas/seeds/053_configurable_containers.sql:9 | implemented | UNKNOWN |
| net_crop_revenue | Net Crop Revenue | crop_revenue - SUM(return_amount + discount_amount) | sales_event, crop_cycle | Only verified sales | None | currency | currency | daily | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/net_crop_revenue.py |
| network_species_diversity | Network Species Diversity | count(distinct species_name) from species_observation across network farms | species_observation, network_membership | Use published species observations from network member farms. | Exclude observations without valid species_name. | count | integer | quarterly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/054_grant_network.sql:9 | implemented | UNKNOWN |
| npv_usd | Net Present Value | npv(discount_rate, cash_flow_series) | farm_launch_unit_economics, capital_efficiency_scenario | Only verified/published records with valid cash flow series | Exclude records without discount rate | currency | numeric | quarterly | 1 | TRUE | '[]'::jsonb | schemas/seeds/070_financial_enhancements.sql:9 | implemented | UNKNOWN |
| nutrient_use_efficiency_pct | Nutrient Use Efficiency % | (nutrient_removal_kg / nutrient_input_kg) * 100 | nutrient_budget | UNKNOWN | UNKNOWN | % | numeric | seasonal | UNKNOWN | UNKNOWN | ["0 <= value <= 100"] | schemas/seeds/092_if_efficiency_metrics.sql:10 | implemented | UNKNOWN |
| objective_completion_pct | Objective Completion % | avg(progress_pct) from objective where status in approved/in_progress | objective | Use approved or in_progress objectives with progress data. | Exclude objectives without target_value. | percentage | numeric | monthly | 1 | TRUE | '["0 <= value <= 100"]'::jsonb | schemas/seeds/053_configurable_containers.sql:9 | implemented | UNKNOWN |
| open_source_artifact_reuse_count | Open Source Artifact Reuse Count | reuse_count from open_source_impact_artifact | open_source_impact_artifact | Use artifacts with repository path or public URL. | Exclude private work products or unsupported external integrations. | count | integer | quarterly | 1 | TRUE | '["value >= 0", "artifact published"]'::jsonb | schemas/seeds/041_open_source_capitalist_scaling.sql:8 | implemented | UNKNOWN |
| operating_margin_pct | Operating Margin % | crop_noi / net_crop_revenue * 100 | noi_snapshot, crop_cycle | Only crops with positive revenue | None | percentage | percentage | daily | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/operating_margin.py |
| operator_capability_score | Operator Capability Score | Reviewed training, feedback, and practice records normalized to 0-10 | wellbeing_metric_observation, stakeholder_feedback, stakeholder_outcome, farm_practice_event | Use reviewed or published aggregate records only. | Exclude raw private feedback from public reporting. | score_0_10 | numeric | quarterly | 1 | TRUE | '["0 <= value <= 10", "source records reviewed"]'::jsonb | schemas/seeds/035_holistic_wellbeing.sql:8 | implemented | UNKNOWN |
| operator_or_community_allocation_pct | Operator Or Community Allocation % | operator_allocation_pct + local_cooperative_allocation_pct | commons_redistribution_policy | Use aggregate allocation percentages only. | Exclude identity-sensitive recipient records. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100"]'::jsonb | schemas/seeds/042_kokonut_commons_governance.sql:8 | implemented | UNKNOWN |
| operator_time_reclaimed_hours | Operator Time Reclaimed Hours | baseline_hours - observed_hours | time_liberation_observation, labor_event, ai_summary, report_snapshot | Use published observations with documented baseline and observed hours. | Exclude unreviewed productivity claims or surveillance-derived private labor data. | hours | numeric | monthly | 1 | TRUE | '["value >= 0", "baseline documented"]'::jsonb | schemas/seeds/038_commons_liberation_and_stewardship.sql:8 | implemented | UNKNOWN |
| organic_input_compliance_pct | Organic Input Compliance Percentage | count(organic_certified = TRUE inputs) / count(total inputs) * 100 | organic_input_audit | Use organic_input_audit records from the last 12 months. | Exclude records without valid input_category. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100"]'::jsonb | schemas/seeds/055_organic_certification.sql:9 | implemented | UNKNOWN |
| organic_readiness_score | Organic Readiness Score | weighted_avg(transition_progress_pct, soil_health_score, input_compliance_pct, pest_management_score, biodiversity_score, buffer_zone_score, record_completeness_pct, training_completion_pct, harvest_segregation_score) | organic_readiness_assessment, organic_input_audit, buffer_zone, harvest_handling_record, soil_sample, species_observation, pest_observation, biocontrol_release | Use latest organic_readiness_assessment per location. | Exclude assessments older than 12 months. | score | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100"]'::jsonb | schemas/seeds/055_organic_certification.sql:9 | implemented | UNKNOWN |
| participatory_signal_experiment_count | Participatory Signal Experiment Count | COUNT participatory_signal_experiment | participatory_signal_experiment | Use experiments with safety boundaries and decision-binding status. | Exclude harmful, identity-exposing, or legally binding claims without review. | count | integer | quarterly | 1 | TRUE | '["safety boundaries present"]'::jsonb | schemas/seeds/042_kokonut_commons_governance.sql:8 | implemented | UNKNOWN |
| peace_and_safety_signal | Peace And Safety Signal | Reviewed safety and peace observations normalized to 0-10 | foundational_wellbeing_observation, wellbeing_metric_observation, stakeholder_feedback | Use reviewed aggregate or published summaries. | Exclude unreviewed allegations or private raw safety reports. | score_0_10 | numeric | quarterly | 1 | TRUE | '["0 <= value <= 10", "harms reviewed before public use"]'::jsonb | schemas/seeds/039_gnh_alignment_and_inclusion.sql:8 | implemented | UNKNOWN |
| pest_outbreak_probability | Pest Outbreak Probability | avg(outbreak_probability_pct) from pest_observation where status in verified/published | pest_observation | Use published pest observations with severity and incidence data. | Exclude draft or rejected observations. | percentage | numeric | monthly | 1 | TRUE | '["0 <= value <= 100"]'::jsonb | schemas/seeds/047_ecological_modeling_v2.sql:9 | implemented | UNKNOWN |
| pesticide_intensity_kg_ha | Pesticide Intensity (kg active ingredient/ha) | total_pesticide_kg / area_ha | pesticide_application_log, location | UNKNOWN | UNKNOWN | kg/ha | numeric | monthly | UNKNOWN | UNKNOWN | ["value >= 0"] | schemas/seeds/092_if_efficiency_metrics.sql:25 | implemented | UNKNOWN |
| population_stability_index | Population Stability Index | stddev(population_count) / avg(population_count) | population_dynamics_record | Use published population records with 3+ data points per species. | Exclude species with fewer than 3 observations. | index | numeric | quarterly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/046_ecological_modeling.sql:8 | implemented | UNKNOWN |
| practice_payback_months | Practice Payback Months | implementation_cost_usd / monthly_savings_or_incremental_value | regenerative_efficiency_observation | Use documented implementation cost and conservative benefit assumptions. | Exclude payback claims without limitations. | months | numeric | quarterly | 1 | TRUE | '["value >= 0", "assumptions documented"]'::jsonb | schemas/seeds/037_capital_efficiency_and_utility.sql:8 | implemented | UNKNOWN |
| predation_rate_per_day | Predation Rate (per day) | sum(predation_count) / count(distinct observation_date) from pest_observation where status in verified/published | pest_observation | Use published pest observations with predation_count data. | Exclude records without predation_count. | events_per_day | numeric | monthly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/050_remaining_gaps.sql:9 | implemented | UNKNOWN |
| projected_roi_pct | Projected ROI % | projected_annual_noi_usd / total_launch_cost_usd * 100 | farm_launch_unit_economics, capital_efficiency_scenario | Use planning scenarios with explicit limitations. | Exclude guaranteed-return, securities, or private capital claims. | percentage | numeric | quarterly | 1 | TRUE | '["scenario limitation present"]'::jsonb | schemas/seeds/041_open_source_capitalist_scaling.sql:8 | implemented | UNKNOWN |
| pseudonymous_participation_enabled | Pseudonymous Participation Enabled | pseudonymous_participation_enabled | governance_inclusion_observation | Use published governance inclusion observations. | Exclude anonymous participation that bypasses safety or accountability gates. | boolean | boolean | quarterly | 1 | TRUE | '["value in true,false"]'::jsonb | schemas/seeds/038_commons_liberation_and_stewardship.sql:8 | implemented | UNKNOWN |
| public_goods_allocation_pct | Public Goods Allocation % | public_goods_allocation / eligible_revenue * 100 | cash_flow_snapshot, value_flow_event, farm_registry_record | Use verified allocations and published allocation policy. | Exclude informal commitments without source records. | percentage | percentage | quarterly | 1 | TRUE | '["0 <= value <= 100", "source allocation present"]'::jsonb | schemas/seeds/036_financial_resilience_and_scaling.sql:8 | implemented | UNKNOWN |
| rainfall_irrigation_delta_mm | Rainfall minus Irrigation (mm) | sum(rainfall_mm_during_period) - sum(irrigation_mm_used) from resource_consumption | resource_consumption | Use published resource consumption records with irrigation and rainfall data. | Exclude records without both values. | mm | numeric | quarterly | 1 | TRUE | '[]'::jsonb | schemas/seeds/051_gap_closures.sql:20 | implemented | UNKNOWN |
| redistribution_mechanism_count | Redistribution Mechanism Count | COUNT algorithmic_redistribution_mechanism | algorithmic_redistribution_mechanism | Use public mechanisms with privacy safeguards. | Exclude private beneficiary identities and unsupported airdrops. | count | integer | quarterly | 1 | TRUE | '["privacy safeguards present"]'::jsonb | schemas/seeds/042_kokonut_commons_governance.sql:8 | implemented | UNKNOWN |
| regenerative_cost_savings_pct | Regenerative Cost Savings % | (baseline_cost_usd - observed_cost_usd) / baseline_cost_usd * 100 | regenerative_efficiency_observation, farm_practice_event | Use reviewed baseline and observed cost records. | Exclude observations without baseline context. | percentage | numeric | quarterly | 1 | TRUE | '["-100 <= value <= 100", "baseline_cost_usd > 0"]'::jsonb | schemas/seeds/037_capital_efficiency_and_utility.sql:8 | implemented | UNKNOWN |
| reinvestment_rate_pct | Reinvestment Rate % | reinvestment_value / eligible_value_flowed * 100 | value_flow_event, cash_flow_snapshot | Use verified value-flow and cash-flow records. | Exclude grants unless explicitly reinvested after receipt. | percentage | percentage | quarterly | 1 | TRUE | '["0 <= value <= 100", "verified flows only"]'::jsonb | schemas/seeds/036_financial_resilience_and_scaling.sql:8 | implemented | UNKNOWN |
| renewable_energy_share_pct | Renewable Energy Share % | renewable_kwh / total_energy_kwh * 100 | renewable_energy_plan | Use published renewable energy plans and mark planned versus implemented status. | Exclude implemented claims without operational evidence. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100", "implementation_status present"]'::jsonb | schemas/seeds/039_gnh_alignment_and_inclusion.sql:8 | implemented | UNKNOWN |
| replication_readiness_score | Replication Readiness Score | Reviewer-normalized 0-10 | replication_readiness_assessment, scaling_roadmap_milestone | Use published readiness assessments with barriers and enablers. | Exclude unlimited-scaling claims. | score_0_10 | numeric | quarterly | 1 | TRUE | '["0 <= value <= 10", "barriers documented"]'::jsonb | schemas/seeds/040_regenerative_outcomes_and_stewardship.sql:8 | implemented | UNKNOWN |
| resource_intensity_index | Resource Intensity Index | (sum(energy_kwh) + sum(water_liters) / 1000) / sum(harvest_kg) | resource_consumption, harvest_event | Use verified resource consumption and harvest records with matching periods. | Exclude estimated records where is_estimated = TRUE. | index | numeric | quarterly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/047_ecological_modeling_v2.sql:9 | implemented | UNKNOWN |
| revenue_per_acre_usd | Revenue per Acre (USD) | sum(revenue_event.amount_usd) / sum(cycle.area_planted) where area_unit = hectares | revenue_event, crop_cycle | Use verified revenue events with area_planted data. | Exclude revenue events without area linkage. | usd_per_acre | numeric | quarterly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/048_economic_social_enhancement.sql:9 | implemented | UNKNOWN |
| reward_calibration_score | Reward Calibration Score | calibration_score from reward_calibration_model where status in verified/published | reward_calibration_model | Use published reward calibration model runs. | Exclude records without calibration_score. | score_0_1 | numeric | quarterly | 1 | TRUE | '["0 <= value <= 1"]'::jsonb | schemas/seeds/050_remaining_gaps.sql:9 | implemented | UNKNOWN |
| rework_rate_pct | Rework Rate (%) | published_with_rejection / published * 100 | lifecycle_transition | Entity reached published within the reporting period. | Entities never published are excluded. | percent | percentage | daily | 1 | TRUE | [{"test": "value >= 0 AND value <= 100", "description": "Rework rate must be between 0 and 100 percent"}] | schemas/seeds/103_flow_metrics.sql:12 | implemented | services/metrics/calculators/rework_rate.py |
| risk_mitigation_coverage_pct | Risk Mitigation Coverage % | mitigated_material_risks / material_risks * 100 | risk_mitigation_register | Use published register entries with owner and review cadence. | Exclude draft or rejected risks. | percentage | percentage | quarterly | 1 | TRUE | '["0 <= value <= 100", "owner_role is present"]'::jsonb | schemas/seeds/036_financial_resilience_and_scaling.sql:8 | implemented | UNKNOWN |
| scaling_readiness_score | Scaling Readiness Score | Roadmap evidence normalized to 0-10 | scaling_roadmap_milestone, financial_sustainability_plan, risk_mitigation_register | Use published roadmap milestones and risk gates. | Exclude unsupported unlimited-scaling claims. | score_0_10 | numeric | quarterly | 1 | TRUE | '["0 <= value <= 10", "risk gates documented"]'::jsonb | schemas/seeds/036_financial_resilience_and_scaling.sql:8 | implemented | UNKNOWN |
| soil_carbon_delta | Soil Carbon Delta | after_measurement.carbon_tonnes_per_ha - baseline.carbon_tonnes_per_ha | soil_carbon_measurement | Verified measurements only | Exclude model estimates where lab data available | tonnes_per_ha | numeric | quarterly | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/soil_carbon_delta.py |
| soil_carbon_delta_t_ha | Soil Carbon Delta t/ha | latest_soil_carbon_t_ha - baseline_soil_carbon_t_ha | regenerative_outcome_summary, soil_carbon_measurement, soil_sample | Use reviewed baseline and latest measurements. | Exclude public carbon-credit claims without Level 6 evidence. | t/ha | numeric | quarterly | 1 | TRUE | '["baseline present", "latest present"]'::jsonb | schemas/seeds/040_regenerative_outcomes_and_stewardship.sql:8 | implemented | UNKNOWN |
| species_diversity_delta | Species Diversity Delta | latest_species_count - baseline_species_count or latest_shannon - baseline_shannon | regenerative_outcome_summary, species_observation | Use baseline and latest observations from governed records. | Exclude unverified species lists or raw private observations. | delta | numeric | quarterly | 1 | TRUE | '["baseline present", "latest present"]'::jsonb | schemas/seeds/040_regenerative_outcomes_and_stewardship.sql:8 | implemented | UNKNOWN |
| species_richness_per_ha | Species Richness per Hectare | count(distinct species_name) / sum(plot.area) from species_observation | species_observation, plot | Use published species observations with plot area data. | Exclude observations without area linkage. | species_per_ha | numeric | quarterly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/051_gap_closures.sql:20 | implemented | UNKNOWN |
| sustainability_runway_months | Sustainability Runway Months | running_balance / monthly_net_burn | cash_flow_snapshot, financial_sustainability_plan | Use verified cash-flow snapshots and published sustainability plans. | Exclude restricted funds unavailable for operations. | months | numeric | quarterly | 1 | TRUE | '["value >= 0", "assumptions documented"]'::jsonb | schemas/seeds/036_financial_resilience_and_scaling.sql:8 | implemented | UNKNOWN |
| token_rewards_per_epoch | Token Rewards per Epoch | sum(token_amount) from token_reward_distribution where status in verified/published | token_reward_distribution | Use published token reward distribution records. | Exclude draft or rejected records. | token_amount | numeric | monthly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/050_remaining_gaps.sql:9 | implemented | UNKNOWN |
| training_access_hours | Training Access Hours | SUM(training_hours) | labor_event, guild_contribution, wellbeing_metric_observation | Use governed training or contribution records. | Exclude informal estimates without source notes. | hours | numeric | monthly | 1 | TRUE | '["value >= 0", "source lineage present"]'::jsonb | schemas/seeds/035_holistic_wellbeing.sql:8 | implemented | UNKNOWN |
| training_improvement_pct | Training Improvement % | avg(post_score - pre_score) / avg(pre_score) * 100 from training_session where pre_score > 0 | training_session | Use published training sessions with both pre and post scores. | Exclude sessions without pre/post score pairs. | percentage | numeric | quarterly | 1 | TRUE | '["value >= -100", "value <= 500"]'::jsonb | schemas/seeds/048_economic_social_enhancement.sql:9 | implemented | UNKNOWN |
| tree_density_per_ha | Tree Density per Hectare | count(tree_record where status = alive) / plot.area_ha | tree_record, plot | Use tree_record with status = alive, linked to active plots. | Exclude dead, removal, or surviving trees. Exclude plots without area_ha. | trees_per_hectare | numeric | quarterly | 1 | TRUE | '["value >= 0"]'::jsonb | schemas/seeds/057_tree_tracking.sql:9 | implemented | UNKNOWN |
| tree_survival_rate_pct | Tree Survival Rate % | trees_surviving_count / trees_planted_count * 100 | regenerative_outcome_summary, tree_inventory, underplanting_event | Use published or verified survival counts. | Exclude estimates without survey date. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100", "survey present"]'::jsonb | schemas/seeds/040_regenerative_outcomes_and_stewardship.sql:8 | implemented | UNKNOWN |
| trophic_balance_index | Trophic Balance Index | mutualism_count / (mutualism_count + competition_count) | ecological_interaction | Use published interaction records with verified interaction_type. | Exclude records without interaction_type classification. | ratio | numeric | quarterly | 1 | TRUE | '["0 <= value <= 1", "total_count > 0"]'::jsonb | schemas/seeds/046_ecological_modeling.sql:8 | implemented | UNKNOWN |
| value_flowed | Value Flowed | SUM(value_flow_event.amount) WHERE verified = true AND is_excluded = false | value_flow_event | Only verified flows | Exclude failed rounds, returned funds, excluded fees, double-counted flows | currency | currency | weekly | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/value_flowed.py |
| vulnerable_group_access_coverage_pct | Vulnerable Group Access Coverage % | addressed_access_barriers / identified_access_barriers * 100 | vulnerable_group_access_plan, governance_inclusion_observation | Use public-safe group summaries, not raw identity data. | Exclude private disability, household, or protected-class details. | percentage | numeric | quarterly | 1 | TRUE | '["0 <= value <= 100", "privacy-safe grouping"]'::jsonb | schemas/seeds/039_gnh_alignment_and_inclusion.sql:8 | implemented | UNKNOWN |
| wallet_retention | Wallet Retention | COUNT(DISTINCT wallet_id) WHERE active_in_current AND active_in_prior | wallet_activity_event, wallet_profile | Active wallets | None | count | count | monthly | UNKNOWN | UNKNOWN | UNKNOWN | schemas/seeds/000_metric_definitions.sql:5 | implemented | services/metrics/calculators/wallet_retention.py |
| water_use_efficiency_kg_m3 | Water Use Efficiency (kg/m³) | harvest_yield_kg / total_water_m3 | harvest_yield_observation, irrigation_event | UNKNOWN | UNKNOWN | kg/m³ | numeric | seasonal | UNKNOWN | UNKNOWN | ["value >= 0", "total_water_m3 > 0"] | schemas/seeds/092_if_efficiency_metrics.sql:10 | implemented | UNKNOWN |
| worker_safety_signal | Worker Safety Signal | Safety observations and unresolved harm counts normalized to 0-10 | stakeholder_feedback, participatory_action_record, wellbeing_metric_observation | Use reviewed safety and harm signals only. | Exclude unreviewed allegations from public claims. | score_0_10 | numeric | quarterly | 1 | TRUE | '["0 <= value <= 10", "harms reviewed before public use"]'::jsonb | schemas/seeds/035_holistic_wellbeing.sql:8 | implemented | UNKNOWN |
| yield_delta_kg | Yield Delta (kg) | actual_yield - expected_yield from crop_cycle where status in completed/harvested | crop_cycle | Use completed or harvested crop cycles with both expected and actual yield. | Exclude cycles without actual yield. | kg | numeric | per_cycle | 1 | TRUE | '[]'::jsonb | schemas/seeds/051_gap_closures.sql:20 | implemented | UNKNOWN |

### Occurrences + extra legacy detail

Complete `occurrences`, `owner`, `report_usage`, `deprecation_policy`, `source_version`, `unit`, `formula`, `source`, `period`, `evidence`, `consent`, `verification`, `rejected`, `rework`, `replay`, `retention`, `publication`, `aggregation`, `scale`, `rounding`, `tests`, `formula_lines` fields are in JSON appendix. Unknown fields are explicitly `null`.

## Legacy metric calculators

| module | compute functions | doc formula/definition lines |
|---|---|---|
| `services/metrics/calculators/allocated_shared_cost.py` | compute_allocated_shared_cost | Formula: SUM(crop_cost_allocation.allocated_amount), Definition: Shared costs allocated using governed allocation rules |
| `services/metrics/calculators/attestation_coverage.py` | compute_attestation_coverage | Formula: COUNT(published) / COUNT(eligible) * 100, Definition: Percentage of publishable claims attested |
| `services/metrics/calculators/baseline_asset_value.py` | compute_baseline_asset_value | Formula: location.baseline_asset_value, Definition: Estimated starting asset or productive value |
| `services/metrics/calculators/baseline_cash_flow.py` | compute_baseline_cash_flow | Formula: location.baseline_cash_flow, Definition: Pre-intervention net cash flow |
| `services/metrics/calculators/baseline_cost.py` | compute_baseline_cost | Formula: location.baseline_cost, Definition: Pre-intervention operating costs |
| `services/metrics/calculators/baseline_revenue.py` | compute_baseline_revenue | Formula: location.baseline_revenue, Definition: Revenue before Kokonut intervention or onboarding |
| `services/metrics/calculators/biodiversity_delta.py` | compute_biodiversity_delta | Formula: after_observation.species_count - baseline.species_count, Definition: Species count after intervention minus baseline |
| `services/metrics/calculators/crop_noi.py` | compute_crop_noi | Formula: net_crop_revenue - direct_crop_cost - allocated_shared_cost, Definition: Net crop revenue minus direct crop costs minus allocated shared operating costs, per-crop-cycle N… |
| `services/metrics/calculators/crop_revenue.py` | compute_crop_revenue | Formula: SUM(sales_event.total_amount) WHERE status = verified, Definition: Gross crop sales recognized for a crop and period |
| `services/metrics/calculators/digital_lego.py` | compute_digital_lego_usage | Formula: COUNT(DISTINCT protocol_id) WHERE verified = true, Definition: Protocol/tool usage linked to user, location, or operation |
| `services/metrics/calculators/direct_crop_cost.py` | compute_direct_crop_cost | Formula: SUM(expense_event.amount) WHERE crop_cycle_id IS NOT NULL AND allocation_method = direct, Definition: Costs directly attributable to a crop/cycle |
| `services/metrics/calculators/first_time_through_yield.py` | compute_first_time_through_yield | UNKNOWN |
| `services/metrics/calculators/governed_lead_time.py` | compute_governed_lead_time | UNKNOWN |
| `services/metrics/calculators/loss_rate_pct.py` | compute_loss_rate_pct | Formula: 1 - (net_harvest / gross_harvest), Definition: 1 - (saleable output / harvested output) |
| `services/metrics/calculators/net_crop_revenue.py` | compute_net_crop_revenue | Formula: crop_revenue - SUM(return_amount + discount_amount), Definition: Crop revenue minus returns, discounts, and rejected sales |
| `services/metrics/calculators/operating_margin.py` | compute_operating_margin | Formula: crop_noi / net_crop_revenue * 100, Definition: Operating income / net sales |
| `services/metrics/calculators/rework_rate.py` | compute_rework_rate | UNKNOWN |
| `services/metrics/calculators/soil_carbon_delta.py` | compute_soil_carbon_delta | Formula: latest.carbon_tonnes_per_ha - baseline.carbon_tonnes_per_ha, Definition: Soil carbon after intervention minus baseline |
| `services/metrics/calculators/value_flowed.py` | compute_value_flowed | Formula: SUM(value_flow_event.amount) WHERE verified = true AND is_excluded = false |
| `services/metrics/calculators/wallet_retention.py` | compute_wallet_retention | Formula: COUNT(DISTINCT wallet_id) WHERE active_in_current AND active_in_prior, Definition: Wallet active across defined periods |

## Ad hoc compute helpers (not automatically canonical formulas)

| source | function | formula/definition lines |
|---|---|---|
| `services/abundance/ai_evaluation.py` | `compute_evaluation_confidence` | UNKNOWN |
| `services/abundance/content.py` | `compute_sensemaking_score` | UNKNOWN |
| `services/abundance/currency_stability.py` | `compute_value_stability` | UNKNOWN |
| `services/abundance/currency_stability.py` | `compute_economic_capacity` | UNKNOWN |
| `services/abundance/economics.py` | `compute_compensation` | UNKNOWN |
| `services/abundance/economics.py` | `compute_fund_distribution` | UNKNOWN |
| `services/abundance/estimates.py` | `compute_validation_fee` | UNKNOWN |
| `services/abundance/externalities.py` | `compute_externality_index` | UNKNOWN |
| `services/abundance/periodic.py` | `compute_impact_deviation` | UNKNOWN |
| `services/abundance/superalignment.py` | `compute_alignment_score` | UNKNOWN |
| `services/abundance/validation.py` | `compute_round_results` | UNKNOWN |
| `services/analytics/business_model_canvas.py` | `compute_health` | UNKNOWN |
| `services/analytics/capacity_utilization.py` | `compute_utilization_rate` | UNKNOWN |
| `services/analytics/capacity_utilization.py` | `compute_oee` | UNKNOWN |
| `services/analytics/capacity_utilization.py` | `compute_capacity_trend` | UNKNOWN |
| `services/analytics/capacity_utilization.py` | `compute_underutilized_assets` | UNKNOWN |
| `services/analytics/capacity_utilization.py` | `compute_overcapacity_risk` | UNKNOWN |
| `services/analytics/carbon_balance.py` | `compute_ghg_emissions` | UNKNOWN |
| `services/analytics/carbon_balance.py` | `compute_tree_carbon` | UNKNOWN |
| `services/analytics/carbon_balance.py` | `compute_carbon_balance` | UNKNOWN |
| `services/analytics/carbon_balance.py` | `compute_regenerative_score` | UNKNOWN |
| `services/analytics/channel_orchestration.py` | `compute_health_score` | UNKNOWN |
| `services/analytics/configurable_containers.py` | `compute_farm_template_summary` | UNKNOWN |
| `services/analytics/configurable_containers.py` | `compute_farm_specification_status` | UNKNOWN |
| `services/analytics/configurable_containers.py` | `compute_needs_assessment_summary` | UNKNOWN |
| `services/analytics/configurable_containers.py` | `compute_aspirations_summary` | UNKNOWN |
| `services/analytics/configurable_containers.py` | `compute_objectives_progress` | UNKNOWN |
| `services/analytics/crop_phenology.py` | `compute_gdd` | UNKNOWN |
| `services/analytics/crop_phenology.py` | `compute_gdd_from_weather` | UNKNOWN |
| `services/analytics/curriculum.py` | `compute_curriculum_completion` | UNKNOWN |
| `services/analytics/curriculum.py` | `compute_competency_coverage` | UNKNOWN |
| `services/analytics/curriculum.py` | `compute_training_roi` | UNKNOWN |
| `services/analytics/demand.py` | `compute_demand_forecast` | UNKNOWN |
| `services/analytics/demand.py` | `compute_market_sizing` | UNKNOWN |
| `services/analytics/demand.py` | `compute_demand_trends` | UNKNOWN |
| `services/analytics/demand.py` | `compute_buyer_segmentation` | UNKNOWN |
| `services/analytics/demand.py` | `compute_production_market_match` | UNKNOWN |
| `services/analytics/digital_finance.py` | `calculate_insurance_premium` | UNKNOWN |
| `services/analytics/ecological_modeling.py` | `compute_trophic_balance` | UNKNOWN |
| `services/analytics/ecological_modeling.py` | `compute_energy_flow_efficiency` | UNKNOWN |
| `services/analytics/ecological_modeling.py` | `compute_population_stability` | UNKNOWN |
| `services/analytics/ecological_modeling_v2.py` | `compute_soil_input_retention` | UNKNOWN |
| `services/analytics/ecological_modeling_v2.py` | `compute_pest_trends` | UNKNOWN |
| `services/analytics/ecological_modeling_v2.py` | `compute_biocontrol_effectiveness` | UNKNOWN |
| `services/analytics/ecological_modeling_v2.py` | `compute_resource_efficiency` | UNKNOWN |
| `services/analytics/ecological_modeling_v2.py` | `compute_conservation_status_summary` | UNKNOWN |
| `services/analytics/ecology.py` | `compute_biodiversity` | UNKNOWN |
| `services/analytics/economic_performance.py` | `compute_revenue_per_acre` | UNKNOWN |
| `services/analytics/economic_performance.py` | `compute_revenue_stream_contribution` | UNKNOWN |
| `services/analytics/economic_performance.py` | `compute_training_impact` | UNKNOWN |
| `services/analytics/emergency_response.py` | `compute_emergency_response_time` | UNKNOWN |
| `services/analytics/emergency_response.py` | `compute_emergency_impact_summary` | UNKNOWN |
| `services/analytics/energy_monitoring.py` | `compute_carbon_intensity` | UNKNOWN |
| `services/analytics/equipment.py` | `compute_oee` | UNKNOWN |
| `services/analytics/evapotranspiration.py` | `compute_atmospheric_pressure` | UNKNOWN |
| `services/analytics/evapotranspiration.py` | `compute_psychnometric_constant` | UNKNOWN |
| `services/analytics/evapotranspiration.py` | `compute_saturation_vapor_pressure` | UNKNOWN |
| `services/analytics/evapotranspiration.py` | `compute_vapor_pressure_deficit` | UNKNOWN |
| `services/analytics/evapotranspiration.py` | `compute_net_radiation` | UNKNOWN |
| `services/analytics/evapotranspiration.py` | `compute_et0_penman_monteith` | UNKNOWN |
| `services/analytics/evapotranspiration.py` | `compute_etc` | UNKNOWN |
| `services/analytics/evapotranspiration.py` | `compute_water_balance` | UNKNOWN |
| `services/analytics/financial_sustainability.py` | `compute_break_even_month` | UNKNOWN |
| `services/analytics/financial_sustainability.py` | `compute_revenue_sustainability_index` | UNKNOWN |
| `services/analytics/financial_sustainability.py` | `compute_cost_efficiency_ratio` | UNKNOWN |
| `services/analytics/financial_sustainability.py` | `compute_cash_flow_projection` | UNKNOWN |
| `services/analytics/financial_sustainability.py` | `compute_financial_sustainability` | UNKNOWN |
| `services/analytics/gap_closures.py` | `compute_yield_delta` | Formula: actual_yield - predicted_yield_kg |
| `services/analytics/gap_closures.py` | `compute_soil_nutrient_input_correlation` | UNKNOWN |
| `services/analytics/gap_closures.py` | `compute_species_richness_per_ha` | Formula: count_unique_species / area_hectares |
| `services/analytics/gap_closures.py` | `compute_rainfall_vs_irrigation` | Formula: rainfall_mm - irrigation_mm_used |
| `services/analytics/gap_closures.py` | `compute_weather_growth_correlation` | Formula: biomass_yield_kg_daily / (temperature_c × humidity_percent) |
| `services/analytics/gap_closures.py` | `compute_endangered_species_survival` | Formula: survivors_count / total_reintroduced_count × 100 |
| `services/analytics/grant_network.py` | `compute_grant_history_summary` | UNKNOWN |
| `services/analytics/grant_network.py` | `compute_network_diversity_summary` | UNKNOWN |
| `services/analytics/grant_network.py` | `compute_regional_chapter_detail` | UNKNOWN |
| `services/analytics/gri_reporting.py` | `compute_gri_compliance_score` | UNKNOWN |
| `services/analytics/gri_reporting.py` | `compute_materiality_matrix` | UNKNOWN |
| `services/analytics/hybrid_voting.py` | `compute_proposal_result` | UNKNOWN |
| `services/analytics/impact_value_chain.py` | `compute_task_completion_rate` | UNKNOWN |
| `services/analytics/impact_value_chain.py` | `compute_weekly_plan_adherence` | UNKNOWN |
| `services/analytics/impact_value_chain.py` | `compute_development_phase_progress` | UNKNOWN |
| `services/analytics/impact_value_chain.py` | `compute_framework_step_progress` | UNKNOWN |
| `services/analytics/life_cycle.py` | `compute_product_carbon_footprint` | UNKNOWN |
| `services/analytics/life_cycle.py` | `compute_water_footprint` | UNKNOWN |
| `services/analytics/life_cycle.py` | `compute_lca_summary` | UNKNOWN |
| `services/analytics/livestock_feed.py` | `compute_feed_intake_summary` | UNKNOWN |
| `services/analytics/livestock_feed.py` | `compute_feed_conversion_ratio` | UNKNOWN |
| `services/analytics/logistics.py` | `compute_spoilage_rate` | UNKNOWN |
| `services/analytics/logistics.py` | `compute_cold_chain_compliance` | UNKNOWN |
| `services/analytics/logistics.py` | `compute_delivery_timeliness` | UNKNOWN |
| `services/analytics/logistics.py` | `compute_transport_cost` | UNKNOWN |
| `services/analytics/measurement_schedule.py` | `compute_next_due_date` | UNKNOWN |
| `services/analytics/mitigation.py` | `compute_effectiveness` | UNKNOWN |
| `services/analytics/model_validation.py` | `compute_rmse` | UNKNOWN |
| `services/analytics/model_validation.py` | `compute_mae` | UNKNOWN |
| `services/analytics/model_validation.py` | `compute_me` | UNKNOWN |
| `services/analytics/model_validation.py` | `compute_r_squared` | UNKNOWN |
| `services/analytics/model_validation.py` | `compute_mec` | UNKNOWN |
| `services/analytics/model_validation.py` | `compute_regression_metrics` | UNKNOWN |
| `services/analytics/multi_farm.py` | `compute_cross_farm_portfolio` | UNKNOWN |
| `services/analytics/nutrient_budget.py` | `compute_removal` | UNKNOWN |
| `services/analytics/organic_certification.py` | `compute_organic_readiness_score` | UNKNOWN |
| `services/analytics/organic_certification.py` | `compute_transition_progress` | UNKNOWN |
| `services/analytics/organic_certification.py` | `compute_input_compliance_pct` | UNKNOWN |
| `services/analytics/organic_certification.py` | `compute_buffer_adequacy` | UNKNOWN |
| `services/analytics/organic_certification.py` | `compute_harvest_segregation_score` | UNKNOWN |
| `services/analytics/organic_certification.py` | `compute_record_completeness` | UNKNOWN |
| `services/analytics/organic_certification.py` | `compute_prohibited_substance_clearance` | UNKNOWN |
| `services/analytics/pest_management.py` | `compute_ipm_compliance_score` | UNKNOWN |
| `services/analytics/pest_management.py` | `compute_organic_pest_score` | UNKNOWN |
| `services/analytics/pestel.py` | `compute_scores` | UNKNOWN |
| `services/analytics/precision_irrigation.py` | `compute_water_balance` | UNKNOWN |
| `services/analytics/predictive_bpm.py` | `compute_state_durations` | UNKNOWN |
| `services/analytics/prescription.py` | `compute_application_rate` | UNKNOWN |
| `services/analytics/procurement.py` | `compute_bulk_savings` | UNKNOWN |
| `services/analytics/procurement.py` | `compute_supplier_comparison` | UNKNOWN |
| `services/analytics/procurement.py` | `compute_procurement_efficiency` | UNKNOWN |
| `services/analytics/promotion_ladder.py` | `compute_promotion_ladder` | UNKNOWN |
| `services/analytics/regional_readiness.py` | `compute_composite` | UNKNOWN |
| `services/analytics/resource_efficiency.py` | `compute_labor_efficiency` | UNKNOWN |
| `services/analytics/resource_efficiency.py` | `compute_resource_consumption_by_crop` | UNKNOWN |
| `services/analytics/revenue_model.py` | `compute_sensitivity` | UNKNOWN |
| `services/analytics/reward_calibration.py` | `compute_reward_calibration` | UNKNOWN |
| `services/analytics/reward_calibration.py` | `compute_reward_metric_correlation` | UNKNOWN |
| `services/analytics/reward_calibration.py` | `compute_reward_calibration_model` | UNKNOWN |
| `services/analytics/sample_plot_generator.py` | `compute_optimal_plot_count` | Compute optimal number of sample plots using Cochran's formula. |
| `services/analytics/spatial_analytics.py` | `compute_spatial_clusters` | UNKNOWN |
| `services/analytics/spatial_analytics.py` | `compute_pest_hotspots` | UNKNOWN |
| `services/analytics/spatial_analytics.py` | `compute_canopy_analysis` | UNKNOWN |
| `services/analytics/spatial_analytics.py` | `compute_gap_detection` | UNKNOWN |
| `services/analytics/spatial_analytics.py` | `compute_habitat_connectivity` | UNKNOWN |
| `services/analytics/spectral_indices.py` | `compute_satvi` | UNKNOWN |
| `services/analytics/spectral_indices.py` | `compute_bsi` | UNKNOWN |
| `services/analytics/spectral_indices.py` | `compute_nbr2` | UNKNOWN |
| `services/analytics/spectral_indices.py` | `compute_ndti` | UNKNOWN |
| `services/analytics/spectral_indices.py` | `compute_lswi` | UNKNOWN |
| `services/analytics/spectral_indices.py` | `compute_brightness_index` | UNKNOWN |
| `services/analytics/spectral_indices.py` | `compute_tasseled_cap` | UNKNOWN |
| `services/analytics/spectral_indices.py` | `compute_all_indices` | UNKNOWN |
| `services/analytics/strategy_execution.py` | `calculate_variance` | UNKNOWN |
| `services/analytics/swot_enhanced.py` | `compute_strategic_fit` | UNKNOWN |
| `services/analytics/systems_thinking.py` | `compute_capital_flow_summary` | UNKNOWN |
| `services/analytics/systems_thinking.py` | `compute_cross_capital_dependencies` | UNKNOWN |
| `services/analytics/systems_thinking.py` | `compute_system_resilience` | UNKNOWN |
| `services/analytics/time_series_features.py` | `compute_window` | UNKNOWN |
| `services/analytics/token_integration.py` | `compute_yield` | UNKNOWN |
| `services/analytics/tree_tracking.py` | `compute_tree_density` | UNKNOWN |
| `services/analytics/tree_tracking.py` | `compute_growth_rate` | UNKNOWN |
| `services/analytics/tree_tracking.py` | `compute_species_richness` | UNKNOWN |
| `services/analytics/true_cost_accounting.py` | `compute_true_cost_statement` | UNKNOWN |
| `services/analytics/true_cost_accounting.py` | `compute_hidden_cost_summary` | UNKNOWN |
| `services/analytics/true_cost_accounting.py` | `compute_natural_capital_valuation` | UNKNOWN |
| `services/analytics/true_cost_accounting.py` | `compute_social_impact_valuation` | UNKNOWN |
| `services/analytics/true_cost_accounting.py` | `compute_human_capital_score` | UNKNOWN |
| `services/analytics/yield_monitoring.py` | `compute_yield_trend` | UNKNOWN |
| `services/capital/diversion.py` | `compute_diversion_index` | UNKNOWN |
| `services/crisp/carbon_yield.py` | `compute_carbon_yield_risk` | UNKNOWN |
| `services/crisp/climate_risk.py` | `compute_climate_risk` | UNKNOWN |
| `services/crisp/financial_risk.py` | `compute_financial_risk` | UNKNOWN |
| `services/crisp/implementation_risk.py` | `compute_implementation_risk` | UNKNOWN |
| `services/crisp/policy_risk.py` | `compute_policy_risk` | UNKNOWN |
| `services/crisp/scoring_engine.py` | `compute_all_dimensions` | UNKNOWN |
| `services/crisp/scoring_engine.py` | `compute_composite_rating` | UNKNOWN |
| `services/data_module/content_hash.py` | `compute_hash` | UNKNOWN |
| `services/data_module/content_hash.py` | `compute_content_hash` | UNKNOWN |
| `services/export/reports/context.py` | `compute_hash` | UNKNOWN |
| `services/feedback/controller.py` | `compute_optimal_threshold` | UNKNOWN |
| `services/finance/return_calculator.py` | `compute_irr` | UNKNOWN |
| `services/finance/return_calculator.py` | `compute_npv` | UNKNOWN |
| `services/finance/return_calculator.py` | `compute_mirr` | UNKNOWN |
| `services/finance/return_calculator.py` | `compute_payback_period` | UNKNOWN |
| `services/finance/return_calculator.py` | `compute_roi` | UNKNOWN |
| `services/finance/return_calculator.py` | `compute_investment_analysis` | UNKNOWN |
| `services/forecast/risk.py` | `calculate_risk_factor` | UNKNOWN |
| `services/forecast/risk.py` | `calculate_confidence_interval` | UNKNOWN |
| `services/forecast/scenario_params.py` | `compute_param_summary` | UNKNOWN |
| `services/forecast/yield_forecast.py` | `calculate_total_yield` | UNKNOWN |
| `services/fortune500/calculator.py` | `calculate_score` | UNKNOWN |
| `services/fortune500/calculator.py` | `calculate_all_farms` | UNKNOWN |
| `services/gateway/metric_value_routes.py` | `compute_location_metric_route` | UNKNOWN |
| `services/geostatistics/autocorrelation.py` | `compute_morans_i` | UNKNOWN |
| `services/geostatistics/autocorrelation.py` | `compute_gearys_c` | UNKNOWN |
| `services/geostatistics/sensor_optimization.py` | `compute_optimal_spacing` | UNKNOWN |
| `services/geostatistics/sensor_optimization.py` | `compute_coverage_map` | UNKNOWN |
| `services/geostatistics/simulation.py` | `compute_e_type` | UNKNOWN |
| `services/geostatistics/simulation.py` | `compute_percentiles` | UNKNOWN |
| `services/geostatistics/variogram.py` | `compute_empirical_variogram` | UNKNOWN |
| `services/guilds/kgp.py` | `compute_award_id` | UNKNOWN |
| `services/ingestion/anomaly_detector.py` | `compute_rate_of_change` | UNKNOWN |
| `services/ingestion/anomaly_detector.py` | `compute_gap_hours` | UNKNOWN |
| `services/ingestion/anomaly_detector.py` | `compute_window_stats` | UNKNOWN |
| `services/ingestion/gis_import.py` | `compute_center` | UNKNOWN |
| `services/scoring/calculators.py` | `compute_air_quality_score` | UNKNOWN |
| `services/scoring/calculators.py` | `compute_water_management_score` | UNKNOWN |
| `services/scoring/calculators.py` | `compute_soil_health_score` | UNKNOWN |
| `services/scoring/calculators.py` | `compute_biodiversity_score` | UNKNOWN |
| `services/scoring/calculators.py` | `compute_carbon_sequestration_score` | UNKNOWN |
| `services/scoring/calculators.py` | `compute_equity_community_score` | UNKNOWN |
| `services/scoring/calculators.py` | `compute_implementation_quality_score` | UNKNOWN |
| `services/scoring/equity.py` | `compute_equity_score_from_feedback` | UNKNOWN |
| `services/scoring/evaluator.py` | `compute_trust_score` | Formula: |
| `services/scoring/network.py` | `compute_network_value` | UNKNOWN |
| `services/scoring/network.py` | `compute_transitive_trust` | UNKNOWN |
| `services/scoring/rankings.py` | `compute_ranking` | UNKNOWN |
| `services/strategic_reserve/health.py` | `compute_adequacy` | UNKNOWN |
| `services/systems/process_control.py` | `compute_cp_cpk` | UNKNOWN |
| `services/systems/velocity_tracker.py` | `compute_velocity` | UNKNOWN |
| `services/systems/velocity_tracker.py` | `compute_trend` | UNKNOWN |
| `services/treasury/propose.py` | `compute_safe_tx_hash` | UNKNOWN |
| `services/trends/accuracy.py` | `compute_mae` | UNKNOWN |
| `services/trends/accuracy.py` | `compute_rmse` | UNKNOWN |
| `services/trends/accuracy.py` | `compute_mape` | UNKNOWN |
| `services/trends/accuracy.py` | `compute_bias` | UNKNOWN |
| `services/trends/dashboard.py` | `compute_trend_metrics` | UNKNOWN |
| `services/trends/dashboard.py` | `compute_trend_summary` | UNKNOWN |
| `services/trends/estimator.py` | `compute_trend` | UNKNOWN |
| `services/trends/estimator.py` | `compute_trend_per_metric` | UNKNOWN |
| `services/trends/estimator.py` | `compute_correlation` | UNKNOWN |
| `services/trends/significance.py` | `compute_confidence_interval` | UNKNOWN |
| `services/trends/significance.py` | `compute_prediction_interval` | UNKNOWN |

## Unknowns + migration gate per formula

- Per-formula rounding/scale not recorded in metric_definition; UNKNOWN unless explicit in formula + source.
- Per-formula consent + independent verification + rejected + replay + rework requirements not inferred from presence.
- Per-formula evidence requirements + period semantic + source version + publication + retention + aggregation details require review.
- Some formula expressions + source tables + units + inclusion/exclusion + owner + active + version + validation + report + deprecation fields may be NULL in source; preserved as null.
- Legacy ad hoc helper formulas require source-by-source review; not automatically canonical.
- Web search unavailable HTTP 402; external methodology not inferred.

### Required before porting any formula

1. Confirm canonical `metric_key` + formula version + exact expression + source records + `source_version` + period + aggregation + inclusion + exclusion + unit + scale + rounding + evidence + provenance + consent + privacy + independent verification + rejected + rework + replay + replay-conflict + paging + cross-tenant + no duplicate + verified + publication + public summary + retention.
2. Find + run existing legacy tests + fixtures + query views + calculator; generate expected outputs independently; test invalid + boundary + overflow + mismatch + replay + rejection + verification + rework + evidence + period + consent + privacy + aggregation + upgrade + recovery.
3. No invented numeric policy; no invented unit conversion; no invented `8 Forms`; no invented true-cost; no invented credit; no invented regenerative accounting; no production claim.
4. Confirm `kokonut-adelphi` scope; `Kisumu` not restored; no FastAPI; no live external; no agent verify/publish/attest/approve/spend.
5. `FormulaId`, `MetricUnit`, `MetricInput`, `MetricInputPayload`, `FormulaSpec`, `FORMULA_SPECS`, `compute`, `MetricComputationRequest`, `MetricValue`, `MetricValueStatus`, canister contract + generated + canister `register_metric_definition`, `compute_metric`, verify + reject + replay + paging + audit + append-only + stable.

## Full machine-readable appendix

[metric-formula-manifest.json](metric-formula-manifest.json).
