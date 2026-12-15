# Metric retirement scope decision

**Status:** owner decision required before Metrics retirement evidence or
formula porting can complete. This document records the inventory and scope
options; it does not implement a formula, invent unknown fields, or mark the
Metrics domain retired.

**Source manifest:** [metric-formula-manifest.md](metric-formula-manifest.md) /
[metric-formula-manifest.json](metric-formula-manifest.json). Re-scan
`schemas/seeds`, `services/metrics`, `services/analytics`,
`rust/crates/kokonut-metric`, and `rust/canisters/kokonut-core` before porting;
the committed manifest is a source inventory, not proof of runtime registration
or acceptance.

## Baseline inventory

- **137** unique seeded metric keys; **154** `metric_definition` rows across
  **28** insertion statements; **17** duplicate occurrences.
- **20** legacy `services/metrics/calculators` modules whose compute functions
  are mapped in the manifest.
- **221** additional `compute_*` / `calculate_*` helpers across **990** scanned
  services Python files; these require source-by-source review and are not
  automatically canonical.
- **3** ICP-implemented formulas only:
  - `loss_rate_pct` — v1, percent, scale 2
  - `first_time_through_yield_pct` — v1, percent, scale 2
  - `soil_carbon_delta` — v1, tonnes_per_ha, scale 4 (expanded in Phase 6 PR6)
- **134** seeded keys remain `not_ported` in the manifest.

### Source-field gaps carried from the manifest

- Per-formula scale/rounding is not recorded in `metric_definition`; it remains
  `UNKNOWN` unless explicit in the formula and source.
- Per-formula consent, independent verification, reject/rework, replay, and
  publication requirements are not inferred from presence.
- Per-formula evidence requirements, period semantics, source version,
  retention, aggregation, and public-summary rules require review.
- Unknown/empty source fields in the inventory: `inclusion_rules` **9**,
  `exclusion_rules` **9**, `version` **26**, `active` **26**, `owner` **26**,
  `validation_tests` **17**.
- External methodology is not inferred; no formula, unit, scale, rounding,
  consent, verification threshold, or policy may be invented.

## Decision required from the owner

Choose one scope for the Metrics retirement gate:

- **Option A — Full seeded coverage:** all **137** seeded keys require a
  complete formula disposition and parity evidence. Any key not ported remains
  a blocking Metrics gap or an explicit owner deferral.
- **Option B — Owner-selected Adelphi subset:** the owner names the metric keys
  in scope for the Adelphi retirement gate. Every other seeded key is recorded
  as `deferred` or `out-of-scope` with owner decision; no silent omission.
- **Option C — Defer Metrics:** record Metrics as deferred while other domains
  proceed; the Metrics gate remains open.

For every in-scope key, the owner/domain input must confirm:

1. canonical `metric_key`, formula version, exact expression, and formula
   source;
2. source tables/records, source version, period start/end semantics,
   aggregation, and inclusion/exclusion rules;
3. unit, scale, rounding, data type, and validation bounds;
4. evidence/provenance, privacy/consent, public-summary eligibility,
   verification, reject/rework, replay/conflict, paging, cross-tenant isolation,
   publication, and retention requirements.

If a selected key cannot supply an item from the authoritative source, it stays
a blocking gap or explicit deferral; the agent must not guess.

## Proposed execution after decision

1. Record the owner's selected scope in this document (selected metric keys or
   full-cover decision) and mark every unselected key deferred/out-of-scope.
2. For each in-scope key, classify: already implemented, source semantics
   complete and ready to port, missing authoritative metadata, or explicitly
   deferred.
3. Port ready formulas in focused `feat/icp-metric-<family>` PRs with exact
   source fixtures, unit/scale/rounding tests, reject/rework/replay/public gates,
   contract/budget evidence, and no invented policy.
4. After blocking gaps close, land `chore/icp-retirement-metrics` with the
   standard domain evidence document and exact-commit ledger update.

## Owner decision record

- Decision: `pending` (Option A / Option B with attached key list / Option C)
- Selected metric keys: `pending`
- Deferred/out-of-scope keys and reasons: `pending`
- Decision date/owner: `pending`

## Appendix — complete seeded key inventory

The table below is generated from `metric-formula-manifest.json` (137 keys).
Keep owner decision values `pending` until the owner records a scope decision.

| metric_key | display_name | unit | update_frequency | icp_status | legacy_calculator | owner decision |
|---|---|---|---|---|---|---|
| `adaptive_stewardship_action_completion_pct` | Adaptive Stewardship Action Completion % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `adoption_barrier_resolution_pct` | Adoption Barrier Resolution % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `aligned_capital_share_pct` | Aligned Capital Share % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `allocated_shared_cost` | Allocated Shared Cost | currency | daily | not_ported | services/metrics/calculators/allocated_shared_cost.py | pending |
| `anti_capture_policy_count` | Anti-Capture Policy Count | count | quarterly | not_ported | UNKNOWN | pending |
| `attestation_coverage` | Attestation Coverage | percentage | monthly | not_ported | services/metrics/calculators/attestation_coverage.py | pending |
| `baseline_asset_value` | Baseline Asset Value | currency | once | not_ported | services/metrics/calculators/baseline_asset_value.py | pending |
| `baseline_cash_flow` | Baseline Cash Flow | currency | once | not_ported | services/metrics/calculators/baseline_cash_flow.py | pending |
| `baseline_cost` | Baseline Cost | currency | once | not_ported | services/metrics/calculators/baseline_cost.py | pending |
| `baseline_revenue` | Baseline Revenue | currency | once | not_ported | services/metrics/calculators/baseline_revenue.py | pending |
| `benefit_distribution_transparency` | Benefit Distribution Transparency | score_0_10 | quarterly | not_ported | UNKNOWN | pending |
| `bio_batch_yield_pct` | Bio Batch Yield % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `bio_distribution_recipient_count` | Bio Distribution Recipient Count | count | quarterly | not_ported | UNKNOWN | pending |
| `bio_input_provenance_rate_pct` | Input Provenance Verification Rate % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `bio_lac_input_share_pct` | LAC Regional Input Share % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `bio_quality_test_pass_rate_pct` | Bio Quality Test Pass Rate % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `bio_recipe_reuse_count` | Recipe Reuse Count | count | quarterly | not_ported | UNKNOWN | pending |
| `biocontrol_effectiveness_pct` | Biocontrol Effectiveness % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `biodiversity_delta` | Biodiversity Delta | count | quarterly | not_ported | services/metrics/calculators/biodiversity_delta.py | pending |
| `biological_control_pct` | Biological Control Share % | % | quarterly | not_ported | UNKNOWN | pending |
| `buyer_diversification_score` | Buyer Diversification Score | score | monthly | not_ported | UNKNOWN | pending |
| `buyer_pipeline_value` | Buyer Pipeline Value | currency | weekly | not_ported | UNKNOWN | pending |
| `buyer_retention_rate` | Buyer Retention Rate | percentage | monthly | not_ported | UNKNOWN | pending |
| `capital_efficiency_usd_per_output` | Capital Efficiency USD Per Output | ratio | quarterly | not_ported | UNKNOWN | pending |
| `capital_leverage_ratio` | Capital Leverage Ratio | ratio | quarterly | not_ported | UNKNOWN | pending |
| `capital_provider_utility_score` | Capital Provider Utility Score | score_0_10 | quarterly | not_ported | UNKNOWN | pending |
| `chemical_use_reduction_pct` | Chemical Use Reduction % | % | quarterly | not_ported | UNKNOWN | pending |
| `commons_redistribution_pct` | Commons Redistribution % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `community_governance_participation_pct` | Community Governance Participation % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `community_trust_signal` | Community Trust Signal | score_0_10 | quarterly | not_ported | UNKNOWN | pending |
| `community_veto_enabled` | Community Veto Enabled | boolean | quarterly | not_ported | UNKNOWN | pending |
| `cost_per_beneficiary_usd` | Cost Per Beneficiary USD | USD/beneficiary | quarterly | not_ported | UNKNOWN | pending |
| `cost_per_hectare_restored_usd` | Cost Per Hectare Restored USD | USD/hectare | quarterly | not_ported | UNKNOWN | pending |
| `cost_per_planned_farm_usd` | Cost Per Planned Farm USD | USD/farm | quarterly | not_ported | UNKNOWN | pending |
| `crop_noi` | Crop NOI | currency | daily | not_ported | services/metrics/calculators/crop_noi.py | pending |
| `crop_revenue` | Crop Revenue | currency | daily | not_ported | services/metrics/calculators/crop_revenue.py | pending |
| `cultural_capital_activity_count` | Cultural Capital Activity Count | count | quarterly | not_ported | UNKNOWN | pending |
| `cultural_preservation_activity_count` | Cultural Preservation Activity Count | count | quarterly | not_ported | UNKNOWN | pending |
| `decomposition_rate_pct_per_day` | Decomposition Rate (%/day) | percentage_per_day | monthly | not_ported | UNKNOWN | pending |
| `demand_coverage_pct` | Demand Coverage % | percentage | weekly | not_ported | UNKNOWN | pending |
| `demand_seasonality_index` | Demand Seasonality Index | ratio | quarterly | not_ported | UNKNOWN | pending |
| `demand_supply_gap_tonnes` | Demand-Supply Gap (tonnes) | tonnes | weekly | not_ported | UNKNOWN | pending |
| `digital_lego_usage` | Digital Lego Usage | count | weekly | not_ported | services/metrics/calculators/digital_lego.py | pending |
| `direct_crop_cost` | Direct Crop Cost | currency | daily | not_ported | services/metrics/calculators/direct_crop_cost.py | pending |
| `discount_rate_pct` | Discount Rate | percentage | quarterly | not_ported | UNKNOWN | pending |
| `downside_runway_months` | Downside Runway Months | months | quarterly | not_ported | UNKNOWN | pending |
| `ebf_air_quality_score` | EBF Air Quality Score | score_0_10 | annually | not_ported | UNKNOWN | pending |
| `ebf_biodiversity_score` | EBF Biodiversity Score | score_0_10 | annually | not_ported | UNKNOWN | pending |
| `ebf_soil_health_score` | EBF Soil Health Score | score_0_10 | annually | not_ported | UNKNOWN | pending |
| `ebf_water_management_score` | EBF Water Management Score | score_0_10 | annually | not_ported | UNKNOWN | pending |
| `ecological_interaction_count` | Ecological Interaction Count | count | quarterly | not_ported | UNKNOWN | pending |
| `emergency_response_time_days` | Emergency Response Time | days | quarterly | not_ported | UNKNOWN | pending |
| `energy_flow_efficiency_pct` | Energy Flow Efficiency % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `energy_use_efficiency_kg_kwh` | Energy Use Efficiency (kg/kWh) | kg/kWh | seasonal | not_ported | UNKNOWN | pending |
| `extractive_capital_risk_count` | Extractive Capital Risk Count | count | quarterly | not_ported | UNKNOWN | pending |
| `farm_launch_cost_usd` | Farm Launch Cost USD | USD | quarterly | not_ported | UNKNOWN | pending |
| `federation_protocol_count` | Federation Protocol Count | count | quarterly | not_ported | UNKNOWN | pending |
| `feed_conversion_ratio` | Feed Conversion Ratio | ratio | monthly | not_ported | UNKNOWN | pending |
| `fertilizer_use_efficiency_kg_kg` | Fertilizer Use Efficiency (kg yield/kg input) | kg/kg | seasonal | not_ported | UNKNOWN | pending |
| `field_reporting_burden_reduction_pct` | Field Reporting Burden Reduction % | percentage | monthly | not_ported | UNKNOWN | pending |
| `first_time_through_yield_pct` | First-Time-Through Yield (%) | percent | daily | implemented | services/metrics/calculators/first_time_through_yield.py | pending |
| `forecast_accuracy_pct` | Forecast Accuracy % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `forecast_mae` | Forecast Mean Absolute Error | unit_of_metric | quarterly | not_ported | UNKNOWN | pending |
| `fossil_energy_displacement_estimate` | Fossil Energy Displacement Estimate | tCO2e | quarterly | not_ported | UNKNOWN | pending |
| `foundational_wellbeing_score` | Foundational Well-being Score | score_0_10 | quarterly | not_ported | UNKNOWN | pending |
| `gnh_alignment_score` | GNH Alignment Score | score_0_10 | quarterly | not_ported | UNKNOWN | pending |
| `governance_decision_latency_days` | Governance Decision Latency Days | days | monthly | not_ported | UNKNOWN | pending |
| `governance_representation_coverage_pct` | Governance Representation Coverage % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `governed_lead_time_days` | Governed Lead Time (days) | days | daily | not_ported | services/metrics/calculators/governed_lead_time.py | pending |
| `grant_dependency_pct` | Grant Dependency % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `grant_funding_rate` | Grant Funding Rate | percentage | annually | not_ported | UNKNOWN | pending |
| `hectares_restored` | Hectares Restored | hectares | quarterly | not_ported | UNKNOWN | pending |
| `ipm_compliance_score` | IPM Compliance Score | score | quarterly | not_ported | UNKNOWN | pending |
| `irr_pct` | Internal Rate of Return | percentage | quarterly | not_ported | UNKNOWN | pending |
| `labor_efficiency_kg_per_hour` | Labor Efficiency (kg/hour) | kg_per_hour | quarterly | not_ported | UNKNOWN | pending |
| `land_productivity_usd_ha` | Land Productivity (USD/ha) | USD/ha | seasonal | not_ported | UNKNOWN | pending |
| `land_stewardship_commitment_count` | Land Stewardship Commitment Count | count | quarterly | not_ported | UNKNOWN | pending |
| `landlord_dependency_risk_level` | Landlord Dependency Risk Level | risk_level | quarterly | not_ported | UNKNOWN | pending |
| `leaf_litter_rate_kg_per_day` | Leaf Litter Rate (kg/day) | kg_per_day | monthly | not_ported | UNKNOWN | pending |
| `local_language_access_coverage_pct` | Local-Language Access Coverage % | percentage | monthly | not_ported | UNKNOWN | pending |
| `local_language_reporting_coverage` | Local-Language Reporting Coverage | percentage | monthly | not_ported | UNKNOWN | pending |
| `loss_rate_pct` | Loss Rate % | percentage | daily | implemented | services/metrics/calculators/loss_rate_pct.py | pending |
| `market_penetration_pct` | Market Penetration % | percentage | monthly | not_ported | UNKNOWN | pending |
| `modified_irr_pct` | Modified Internal Rate of Return | percentage | quarterly | not_ported | UNKNOWN | pending |
| `mutual_aid_support_count` | Mutual Aid Support Count | count | quarterly | not_ported | UNKNOWN | pending |
| `needs_resolution_rate` | Needs Resolution Rate | percentage | quarterly | not_ported | UNKNOWN | pending |
| `net_crop_revenue` | Net Crop Revenue | currency | daily | not_ported | services/metrics/calculators/net_crop_revenue.py | pending |
| `network_species_diversity` | Network Species Diversity | count | quarterly | not_ported | UNKNOWN | pending |
| `npv_usd` | Net Present Value | currency | quarterly | not_ported | UNKNOWN | pending |
| `nutrient_use_efficiency_pct` | Nutrient Use Efficiency % | % | seasonal | not_ported | UNKNOWN | pending |
| `objective_completion_pct` | Objective Completion % | percentage | monthly | not_ported | UNKNOWN | pending |
| `open_source_artifact_reuse_count` | Open Source Artifact Reuse Count | count | quarterly | not_ported | UNKNOWN | pending |
| `operating_margin_pct` | Operating Margin % | percentage | daily | not_ported | services/metrics/calculators/operating_margin.py | pending |
| `operator_capability_score` | Operator Capability Score | score_0_10 | quarterly | not_ported | UNKNOWN | pending |
| `operator_or_community_allocation_pct` | Operator Or Community Allocation % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `operator_time_reclaimed_hours` | Operator Time Reclaimed Hours | hours | monthly | not_ported | UNKNOWN | pending |
| `organic_input_compliance_pct` | Organic Input Compliance Percentage | percentage | quarterly | not_ported | UNKNOWN | pending |
| `organic_readiness_score` | Organic Readiness Score | score | quarterly | not_ported | UNKNOWN | pending |
| `participatory_signal_experiment_count` | Participatory Signal Experiment Count | count | quarterly | not_ported | UNKNOWN | pending |
| `peace_and_safety_signal` | Peace And Safety Signal | score_0_10 | quarterly | not_ported | UNKNOWN | pending |
| `pest_outbreak_probability` | Pest Outbreak Probability | percentage | monthly | not_ported | UNKNOWN | pending |
| `pesticide_intensity_kg_ha` | Pesticide Intensity (kg active ingredient/ha) | kg/ha | monthly | not_ported | UNKNOWN | pending |
| `population_stability_index` | Population Stability Index | index | quarterly | not_ported | UNKNOWN | pending |
| `practice_payback_months` | Practice Payback Months | months | quarterly | not_ported | UNKNOWN | pending |
| `predation_rate_per_day` | Predation Rate (per day) | events_per_day | monthly | not_ported | UNKNOWN | pending |
| `projected_roi_pct` | Projected ROI % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `pseudonymous_participation_enabled` | Pseudonymous Participation Enabled | boolean | quarterly | not_ported | UNKNOWN | pending |
| `public_goods_allocation_pct` | Public Goods Allocation % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `rainfall_irrigation_delta_mm` | Rainfall minus Irrigation (mm) | mm | quarterly | not_ported | UNKNOWN | pending |
| `redistribution_mechanism_count` | Redistribution Mechanism Count | count | quarterly | not_ported | UNKNOWN | pending |
| `regenerative_cost_savings_pct` | Regenerative Cost Savings % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `reinvestment_rate_pct` | Reinvestment Rate % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `renewable_energy_share_pct` | Renewable Energy Share % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `replication_readiness_score` | Replication Readiness Score | score_0_10 | quarterly | not_ported | UNKNOWN | pending |
| `resource_intensity_index` | Resource Intensity Index | index | quarterly | not_ported | UNKNOWN | pending |
| `revenue_per_acre_usd` | Revenue per Acre (USD) | usd_per_acre | quarterly | not_ported | UNKNOWN | pending |
| `reward_calibration_score` | Reward Calibration Score | score_0_1 | quarterly | not_ported | UNKNOWN | pending |
| `rework_rate_pct` | Rework Rate (%) | percent | daily | not_ported | services/metrics/calculators/rework_rate.py | pending |
| `risk_mitigation_coverage_pct` | Risk Mitigation Coverage % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `scaling_readiness_score` | Scaling Readiness Score | score_0_10 | quarterly | not_ported | UNKNOWN | pending |
| `soil_carbon_delta` | Soil Carbon Delta | tonnes_per_ha | quarterly | implemented | services/metrics/calculators/soil_carbon_delta.py | pending |
| `soil_carbon_delta_t_ha` | Soil Carbon Delta t/ha | t/ha | quarterly | not_ported | UNKNOWN | pending |
| `species_diversity_delta` | Species Diversity Delta | delta | quarterly | not_ported | UNKNOWN | pending |
| `species_richness_per_ha` | Species Richness per Hectare | species_per_ha | quarterly | not_ported | UNKNOWN | pending |
| `sustainability_runway_months` | Sustainability Runway Months | months | quarterly | not_ported | UNKNOWN | pending |
| `token_rewards_per_epoch` | Token Rewards per Epoch | token_amount | monthly | not_ported | UNKNOWN | pending |
| `training_access_hours` | Training Access Hours | hours | monthly | not_ported | UNKNOWN | pending |
| `training_improvement_pct` | Training Improvement % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `tree_density_per_ha` | Tree Density per Hectare | trees_per_hectare | quarterly | not_ported | UNKNOWN | pending |
| `tree_survival_rate_pct` | Tree Survival Rate % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `trophic_balance_index` | Trophic Balance Index | ratio | quarterly | not_ported | UNKNOWN | pending |
| `value_flowed` | Value Flowed | currency | weekly | not_ported | services/metrics/calculators/value_flowed.py | pending |
| `vulnerable_group_access_coverage_pct` | Vulnerable Group Access Coverage % | percentage | quarterly | not_ported | UNKNOWN | pending |
| `wallet_retention` | Wallet Retention | count | monthly | not_ported | services/metrics/calculators/wallet_retention.py | pending |
| `water_use_efficiency_kg_m3` | Water Use Efficiency (kg/m³) | kg/m³ | seasonal | not_ported | UNKNOWN | pending |
| `worker_safety_signal` | Worker Safety Signal | score_0_10 | quarterly | not_ported | UNKNOWN | pending |
| `yield_delta_kg` | Yield Delta (kg) | kg | per_cycle | not_ported | UNKNOWN | pending |
