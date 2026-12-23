# Metric readiness classification (Phase 8)

**Status:** source-inventory classification only; **no metadata is invented, and the Metrics domain remains evidence-collection / owner decision pending.** Formula ports wait on owner confirmation of the OD-03 metadata in the [owner decision packet](owner-decision-packet.md), including per-key scale, rounding, period, evidence, consent, verification, publication and retention semantics. **Owner update (16 Dec 2026):** flow metrics (`schemas/seeds/103_flow_metrics.sql`: `first_time_through_yield_pct`, `governed_lead_time_days`, `rework_rate_pct`) metadata confirmed in [flow family metadata](metric-flow-family-metadata.md) and implemented in the `kokonut-metric` registry/differential tests. **Owner update (18 Dec 2026):** bio-factory family (`schemas/seeds/044_bio_factory_operations.sql`, 6 keys) metadata and five minimal source-record scope confirmed in [bio-factory records and metrics scope](bio-factory-records-and-metrics-scope.md); all five source records and all six `kokonut-metric` formulas are implemented, and the manifest snapshot counts are **92 A / 25 B / 15 C1 / 9 C2**. **Owner update (18 Dec 2026):** financial-resilience family (`schemas/seeds/036_financial_resilience_and_scaling.sql`, five arithmetic formula keys) selected with metadata confirmed in [financial resilience family proposal](metric-financial-resilience-family-proposal.md); all five formulas are implemented in `kokonut-metric` and `scaling_readiness_score` was implemented 20 Dec 2026. **Owner update (19 Dec 2026):** model-validation family (`schemas/seeds/049_model_validation.sql`, two keys `forecast_mae` and `forecast_accuracy_pct`) selected with metadata confirmed in [model validation family proposal](metric-model-validation-family-proposal.md); all two formulas are implemented in `kokonut-metric`. **Owner update (19 Dec 2026):** open-source capitalist scaling family (`schemas/seeds/041_open_source_capitalist_scaling.sql`, eight keys) selected with metadata confirmed in [open-source capitalist scaling family proposal](metric-open-source-scaling-family-proposal.md); all eight formulas are implemented in `kokonut-metric`, and the manifest snapshot counts are **92 A / 25 B / 15 C1 / 9 C2**. **Owner update (19 Dec 2026):** economic and social enhancement family (`schemas/seeds/048_economic_social_enhancement.sql`, two keys) selected with metadata confirmed in [economic and social family proposal](metric-economic-social-family-proposal.md); all two formulas are implemented in `kokonut-metric`, and the manifest snapshot counts are **92 A / 25 B / 15 C1 / 9 C2**. **Owner update (19 Dec 2026):** source-baseline reconciliation included four previously omitted `032_ebf_rubric.sql` keys (`ebf_carbon_sequestration_score`, `ebf_equity_community_score`, `ebf_implementation_quality_score`, `ebf_overall_score`), bringing the manifest to 141 unique keys / 158 rows and the snapshot counts to **92 A / 25 B / 15 C1 / 9 C2**. **Owner update (19 Dec 2026):** batch-one families (`037_capital_efficiency_and_utility.sql` five arithmetic keys with `capital_provider_utility_score` implemented 20 Dec 2026, `053_configurable_containers.sql` two keys, `054_grant_network.sql` two keys, `056_emergency_response.sql` one key) selected with metadata confirmed in [capital efficiency family proposal](metric-capital-efficiency-family-proposal.md), [configurable containers family proposal](metric-configurable-containers-family-proposal.md), [grant network family proposal](metric-grant-network-family-proposal.md) and [emergency response family proposal](metric-emergency-response-family-proposal.md); all ten formulas are implemented in `kokonut-metric`, and the manifest snapshot counts are **92 A / 25 B / 15 C1 / 9 C2**. **Owner update (19 Dec 2026):** batch-two demand-simple 4 (`demand_coverage_pct`, `market_penetration_pct`, `demand_supply_gap_tonnes`, `buyer_retention_rate`; complex demand 3 deferred) and well-being arithmetic/count 3 (`local_language_reporting_coverage`, `training_access_hours`, `cultural_capital_activity_count`; four qualitative scores implemented 20 Dec 2026) selected with metadata confirmed in [demand analysis family proposal](metric-demand-analysis-family-proposal.md) and [well-being family proposal](metric-wellbeing-family-proposal.md); all seven formulas are implemented in `kokonut-metric`, and the manifest snapshot counts are **92 A / 25 B / 15 C1 / 9 C2**. **Owner update (19 Dec 2026):** batch-three Kokonut commons governance numeric 7 (`anti_capture_policy_count`, `federation_protocol_count`, `mutual_aid_support_count`, `redistribution_mechanism_count`, `participatory_signal_experiment_count`, `commons_redistribution_pct`, `operator_or_community_allocation_pct`; `community_veto_enabled` deferred) selected with metadata confirmed in [Kokonut commons governance family proposal](metric-kokonut-commons-governance-family-proposal.md); all seven formulas are implemented in `kokonut-metric`, and the manifest snapshot counts are **92 A / 25 B / 15 C1 / 9 C2**. **Owner update (19 Dec 2026):** batch-four commons liberation numeric 6 (`operator_time_reclaimed_hours`, `field_reporting_burden_reduction_pct`, `aligned_capital_share_pct`, `extractive_capital_risk_count`, `governance_representation_coverage_pct`, `land_stewardship_commitment_count`; `pseudonymous_participation_enabled` and `landlord_dependency_risk_level` deferred) selected with metadata confirmed in [commons liberation family proposal](metric-commons-liberation-family-proposal.md); all six formulas are implemented in `kokonut-metric`, and the manifest snapshot counts are **92 A / 25 B / 15 C1 / 9 C2**. **Owner update (19 Dec 2026):** batch-five EBF rubric scorecard 8 (`ebf_air_quality_score`, `ebf_water_management_score`, `ebf_soil_health_score`, `ebf_biodiversity_score`, `ebf_carbon_sequestration_score`, `ebf_equity_community_score`, `ebf_implementation_quality_score`, `ebf_overall_score`; new `score_0_10` unit scale 1; stored-score pass-through) selected with metadata confirmed in [EBF rubric family proposal](metric-ebf-rubric-family-proposal.md); all eight formulas are implemented in `kokonut-metric`, and the manifest snapshot counts are **92 A / 25 B / 15 C1 / 9 C2**. **Owner update (20 Dec 2026):** batch-six score family (`benefit_distribution_transparency`, `community_trust_signal`, `operator_capability_score`, `worker_safety_signal`, `scaling_readiness_score`, `capital_provider_utility_score`; reuse existing `score_0_10` unit scale 1; stored-score pass-through; no recomputation, averaging, weights or normalization) selected with metadata confirmed in [batch-six score proposal](metric-score-batch-six-family-proposal.md); all six formulas are implemented in `kokonut-metric`. **Owner update (20 Dec 2026):** batch-seven GNH family (`gnh_alignment_score`, `cultural_preservation_activity_count`, `local_language_access_coverage_pct`, `renewable_energy_share_pct`, `vulnerable_group_access_coverage_pct`, `foundational_wellbeing_score`, `peace_and_safety_signal`; three `score_0_10` stored-score pass-throughs, one count pass-through, three percent scale 2 half-even ratios) selected with metadata confirmed in [GNH family proposal](metric-gnh-family-proposal.md); all seven formulas are implemented in `kokonut-metric`, and `fossil_energy_displacement_estimate` remains deferred pending `tCO2e` unit/factor metadata. **Owner update (21 Dec 2026):** batch-eight regenerative outcomes family (`tree_survival_rate_pct`, `community_governance_participation_pct`, `adaptive_stewardship_action_completion_pct`, `replication_readiness_score`, `hectares_restored`; three percent scale 2 half-even ratios, one `score_0_10` stored-score pass-through, new `hectares` scale 4 stored-area pass-through) selected with metadata confirmed in [regenerative outcomes family proposal](metric-regenerative-outcomes-family-proposal.md); all five formulas are implemented in `kokonut-metric`, and `species_diversity_delta` and `soil_carbon_delta_t_ha` remain deferred pending metadata. **Owner update (21 Dec 2026):** batch-nine ecological modeling family (`ecological_interaction_count`, `trophic_balance_index`, `energy_flow_efficiency_pct`, `population_stability_index`; count scale 0 pass-through, ratio scale 4 half-even, percent scale 2 half-even average, new `index` scale 4 half-even) selected with metadata confirmed in [ecological modeling family proposal](metric-ecological-modeling-family-proposal.md); all four formulas are implemented in `kokonut-metric`. **Owner update (21 Dec 2026):** batch-ten ecological modeling v2 family (`pest_outbreak_probability`, `biocontrol_effectiveness_pct`, `labor_efficiency_kg_per_hour`, `resource_intensity_index`; two percent scale 2 half-even averages, new `kg_per_hour` scale 4 half-even, existing `index` scale 4 half-even) selected with metadata confirmed in [ecological modeling v2 family proposal](metric-ecological-modeling-v2-family-proposal.md); all four formulas are implemented in `kokonut-metric`. **Owner update (21 Dec 2026):** batch-eleven gap closures family (`yield_delta_kg`, `species_richness_per_ha`, `rainfall_irrigation_delta_mm`; new `kg` scale 4 signed difference, new `species_per_ha` scale 2 half-even ratio, new `mm` scale 2 signed difference) selected with metadata confirmed in [gap closures family proposal](metric-gap-closures-family-proposal.md); all three formulas are implemented in `kokonut-metric`. **Owner update (21 Dec 2026):** batch-twelve remaining gaps family (`leaf_litter_rate_kg_per_day`, `feed_conversion_ratio`, `decomposition_rate_pct_per_day`, `predation_rate_per_day`, `token_rewards_per_epoch`, `reward_calibration_score`; new `kg_per_day` scale 4 half-even average, existing `ratio` scale 4 half-even, new `percentage_per_day` scale 2 half-even average, new `events_per_day` scale 4 half-even, new `token_amount` scale 8 pass-through, new `score_0_1` scale 4 pass-through) selected with metadata confirmed in [remaining gaps family proposal](metric-remaining-gaps-family-proposal.md); all six formulas are implemented in `kokonut-metric`. **Owner update (21 Dec 2026):** batch-thirteen organic/tree/financial clean three keys (`organic_input_compliance_pct`, `tree_density_per_ha`, `discount_rate_pct`; Percent scale 2 half-even ratio, new `trees_per_hectare` scale 2 half-even ratio, Percent scale 4 pass-through bounded 0 < value <= 50) selected with metadata confirmed in [organic/tree/financial family proposal](metric-organic-tree-financial-family-proposal.md); all three formulas are implemented in `kokonut-metric`. **Owner update (21 Dec 2026):** batch-fourteen IF efficiency family (`water_use_efficiency_kg_m3`, `energy_use_efficiency_kg_kwh`, `fertilizer_use_efficiency_kg_kg`, `pesticide_intensity_kg_ha`, `nutrient_use_efficiency_pct`, `biological_control_pct`, `chemical_use_reduction_pct`; new `kg/m³`/`kg/kWh`/`kg/kg`/`kg/ha` scale 4 half-even and Percent scale 2 half-even ratios) selected with metadata confirmed in [IF efficiency family proposal](metric-if-efficiency-family-proposal.md); all seven formulas are implemented in `kokonut-metric`. **Owner update (21 Dec 2026):** batch-fifteen demand-analysis leftovers (`buyer_pipeline_value`, `demand_seasonality_index`, `buyer_diversification_score`; existing `ratio` scale 4 half-even, existing `USD` scale 2 pass-through, new `score` scale 2 difference) selected with metadata confirmed in [demand analysis family proposal](metric-demand-analysis-family-proposal.md); all three formulas are implemented in `kokonut-metric`, and the remaining 27 keys still need OD-03 metadata confirmation or disposition. **Owner update (22 Dec 2026):** batch-sixteen legacy 000 currency family (`crop_revenue`, `net_crop_revenue`, `direct_crop_cost`, `allocated_shared_cost`, `crop_noi`, `baseline_revenue`, `baseline_asset_value`, `baseline_cash_flow`, `baseline_cost`, `value_flowed`; existing `USD` scale 2 pass-through of fixed-point cents and checked signed differences) selected with metadata confirmed in [legacy 000 currency family proposal](metric-legacy-000-currency-family-proposal.md), all ten formulas are implemented in `kokonut-metric`; `wallet_retention` remains deferred pending count-versus-rate semantics; 17 remaining keys still need OD-03 metadata confirmation or disposition. **Owner update (23 Dec 2026):** batch-seventeen legacy 000 non-currency family (`digital_lego_usage`, `biodiversity_delta`, `attestation_coverage`, `operating_margin_pct`; existing `count` scale 0 and `percent` scale 2 half-even contracts) selected with metadata confirmed in [legacy 000 non-currency family proposal](metric-legacy-000-non-currency-family-proposal.md), all four formulas are implemented in `kokonut-metric`; `wallet_retention` remains deferred pending count-versus-rate semantics among the 13 remaining keys that still need OD-03 metadata confirmation or disposition. **Owner update (23 Dec 2026):** batch-eighteen financial enhancements family (`irr_pct`, `npv_usd`, `modified_irr_pct`; bounded 2..=6 period signed USD-cent cash-flow vectors with exact rational rounding; existing `USD` scale 2 and `percent` scale 4) selected with metadata confirmed in [financial enhancements family proposal](metric-financial-enhancements-family-proposal.md), all three formulas are implemented in `kokonut-metric`; the remaining 10 keys (including deferred `organic_readiness_score`) still need OD-03 metadata confirmation or disposition. **Owner update (23 Dec 2026):** batch-nineteen regenerative and IF-efficiency deferred family (`soil_carbon_delta_t_ha`, `species_diversity_delta`, `land_productivity_usd_ha`, `ipm_compliance_score`; existing `tonnes_per_ha`/`USD/hectare`/`score` units plus new `delta` scale 4) selected with metadata confirmed in [regenerative and IF-efficiency deferred family proposal](metric-regenerative-if-deferrals-family-proposal.md), all four formulas are implemented in `kokonut-metric`; the remaining 6 keys still need OD-03 metadata confirmation or disposition. **Owner update (23 Dec 2026):** batch-twenty governance/risk-level/tCO2e family (`community_veto_enabled`, `pseudonymous_participation_enabled`, `landlord_dependency_risk_level`, `fossil_energy_displacement_estimate`; new `boolean`/`risk_level` scale 0 and `tCO2e` scale 6 units) selected with metadata confirmed in [governance, risk-level and tCO2e family proposal](metric-governance-risk-tco2e-family-proposal.md), all four formulas are implemented in `kokonut-metric`; the remaining 2 keys (`organic_readiness_score` and `wallet_retention`) still
need OD-03 metadata confirmation or disposition. **Owner update (23 Dec 2026):**
the final two keys (`organic_readiness_score` and `wallet_retention`) were
selected with metadata confirmed in
[organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md)
(existing `score` scale 2 stored-score pass-through and `percent` scale 2
half-even ratio; no new units), implementation pending a separate focused PR;
the pre-implementation snapshot remains **139 implemented / 2 `not_ported`**
and **139 A / 1 B / 1 C1 / 0 C2**. This does not retire the Metrics domain.

**Source snapshot:** `docs/refactor/icp/metric-formula-manifest.json` (schema version `1`, SHA-256 `b15299af66d9f0ae486381b18223e2241140134cb089d98af3281ff9a921825a`), derived from the [metric formula manifest](metric-formula-manifest.md). Re-scan the manifest and source files before any formula-family PR; this classification does not replace the manifest or [metric retirement scope](metric-retirement-scope.md).

## 1. Classification rules

Each of the 141 unique seeded metric keys is assigned exactly one class from the committed manifest:

| Class | Definition | Count | Legacy calculator keys |
|---|---|---:|---:|
| **A — implemented** | Manifest `icp_status` is `implemented`; existing ICP formula registry/tests cover the key. | 139 | 19 |
| **B — source record present; owner metadata pending** | `not_ported` and all inspected source-record fields are present: description, formula, source tables, inclusion/exclusion rules, unit, data type, update frequency, version, active, validation tests, owner, report usage, deprecation policy. Still blocked by cross-cutting OD-03 owner metadata (scale/rounding, period/evidence, consent/verification/publication/retention/aggregation, source-version policy, etc.). | 1 | 0 |
| **C1 — source-record gaps (governance/validation fields missing)** | `not_ported`; description, formula, source tables, inclusion/exclusion rules, unit, data type and update frequency are present, but `version`, `active`, `validation_tests`, `owner`, `report_usage` and `deprecation_policy` are missing. | 1 | 1 |
| **C2 — source-record gaps (description/rules/governance missing)** | `not_ported`; formula, source tables, unit, data type, update frequency and `validation_tests` are present, but `description`, `inclusion_rules`, `exclusion_rules`, `version`, `active`, `owner`, `report_usage` and `deprecation_policy` are missing. | 0 | 0 |
| **Total** | | **141** | **20** |

**No key is currently classified “ready to port.”** All 2 `not_ported` keys lack explicit ICP formula metadata in the committed manifest (`icp_formula`, `icp_formula_version`, `icp_unit` and `icp_scale` are `null`) and need owner-confirmed OD-03 metadata before a formula-family PR. Class B keys have the richest source record; classes C1/C2 need both source-record gap disposition and OD-03 metadata confirmation.

## 2. Manifest-wide field unknowns

Across all 141 rows, the manifest retains these missing source fields (including missing fields on some implemented rows; nothing is inferred):

| Field | Rows with null/missing value |
|---|---:|
| `description` | 9 |
| `inclusion_rules` | 9 |
| `exclusion_rules` | 9 |
| `version` | 26 |
| `active` | 26 |
| `validation_tests` | 17 |
| `owner` | 26 |
| `report_usage` | 26 |
| `deprecation_policy` | 26 |

The manifest also records these cross-cutting unknowns:
- Per-formula rounding/scale not recorded in metric_definition; UNKNOWN unless explicit in formula + source.
- Per-formula consent + independent verification + rejected + replay + rework requirements not inferred from presence.
- Per-formula evidence requirements + period semantic + source version + publication + retention + aggregation details require review.
- Some formula expressions + source tables + units + inclusion/exclusion + owner + active + version + validation + report + deprecation fields may be NULL in source; preserved as null.
- Legacy ad hoc helper formulas require source-by-source review; not automatically canonical.
- Web search unavailable HTTP 402; external methodology not inferred.

## 3. Legacy calculators and helpers

- **20 legacy calculator modules / 20 compute functions** map one-to-one to 20 seeded keys: 5 class A, 0 class B, 15 class C1, 0 class C2.
- **221 ad hoc `compute_*` / `calculate_*` helpers** are listed in the manifest for source-by-source disposition; none is canonical or automatically ported.
- No calculator or helper is deleted, rewritten or assumed equivalent by this classification.

## 4. Owner review slices (OD-03)

The owner can confirm metadata per key or per coherent source family; no family order or priority is assumed here. Once metadata is supplied, update this classification to mark keys ready/blocked and open focused formula-family PRs with exact source fixture, unit/scale/rounding tests, replay/conflict, review and public gates, and budget measurement.

| Seed source file | Keys | A | B | C1 | C2 |
|---|---:|---:|---:|---:|---:|
| `schemas/seeds/000_metric_definitions.sql` | 17 | 16 | 0 | 1 | 0 |
| `schemas/seeds/032_ebf_rubric.sql` | 8 | 8 | 0 | 0 | 0 |
| `schemas/seeds/035_holistic_wellbeing.sql` | 7 | 7 | 0 | 0 | 0 |
| `schemas/seeds/036_financial_resilience_and_scaling.sql` | 6 | 6 | 0 | 0 | 0 |
| `schemas/seeds/037_capital_efficiency_and_utility.sql` | 6 | 6 | 0 | 0 | 0 |
| `schemas/seeds/038_commons_liberation_and_stewardship.sql` | 8 | 8 | 0 | 0 | 0 |
| `schemas/seeds/039_gnh_alignment_and_inclusion.sql` | 8 | 8 | 0 | 0 | 0 |
| `schemas/seeds/040_regenerative_outcomes_and_stewardship.sql` | 7 | 7 | 0 | 0 | 0 |
| `schemas/seeds/041_open_source_capitalist_scaling.sql` | 8 | 8 | 0 | 0 | 0 |
| `schemas/seeds/042_kokonut_commons_governance.sql` | 8 | 8 | 0 | 0 | 0 |
| `schemas/seeds/044_bio_factory_operations.sql` | 6 | 6 | 0 | 0 | 0 |
| `schemas/seeds/046_ecological_modeling.sql` | 4 | 4 | 0 | 0 | 0 |
| `schemas/seeds/047_ecological_modeling_v2.sql` | 4 | 4 | 0 | 0 | 0 |
| `schemas/seeds/048_economic_social_enhancement.sql` | 2 | 2 | 0 | 0 | 0 |
| `schemas/seeds/049_model_validation.sql` | 2 | 2 | 0 | 0 | 0 |
| `schemas/seeds/050_remaining_gaps.sql` | 6 | 6 | 0 | 0 | 0 |
| `schemas/seeds/051_gap_closures.sql` | 3 | 3 | 0 | 0 | 0 |
| `schemas/seeds/053_configurable_containers.sql` | 2 | 2 | 0 | 0 | 0 |
| `schemas/seeds/054_grant_network.sql` | 2 | 2 | 0 | 0 | 0 |
| `schemas/seeds/055_organic_certification.sql` | 2 | 1 | 1 | 0 | 0 |
| `schemas/seeds/056_emergency_response.sql` | 1 | 1 | 0 | 0 | 0 |
| `schemas/seeds/057_tree_tracking.sql` | 1 | 1 | 0 | 0 | 0 |
| `schemas/seeds/069_demand_analysis.sql` | 7 | 7 | 0 | 0 | 0 |
| `schemas/seeds/070_financial_enhancements.sql` | 4 | 1 | 3 | 0 | 0 |
| `schemas/seeds/092_if_efficiency_metrics.sql` | 9 | 9 | 0 | 0 | 0 |
| `schemas/seeds/103_flow_metrics.sql` | 3 | 3 | 0 | 0 | 0 |

## 5. Appendix — all 141 keys

### Class A — implemented (139)

| Metric key | Source file | Legacy calculator |
|---|---|---|
| `first_time_through_yield_pct` | `schemas/seeds/103_flow_metrics.sql` | `services/metrics/calculators/first_time_through_yield.py` |
| `governed_lead_time_days` | `schemas/seeds/103_flow_metrics.sql` | `services/metrics/calculators/governed_lead_time.py` |
| `rework_rate_pct` | `schemas/seeds/103_flow_metrics.sql` | `services/metrics/calculators/rework_rate.py` |
| `loss_rate_pct` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/loss_rate_pct.py` |
| `soil_carbon_delta` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/soil_carbon_delta.py` |
| `bio_batch_yield_pct` | `schemas/seeds/044_bio_factory_operations.sql` | — |
| `bio_distribution_recipient_count` | `schemas/seeds/044_bio_factory_operations.sql` | — |
| `grant_dependency_pct` | `schemas/seeds/036_financial_resilience_and_scaling.sql` | — |
| `reinvestment_rate_pct` | `schemas/seeds/036_financial_resilience_and_scaling.sql` | — |
| `public_goods_allocation_pct` | `schemas/seeds/036_financial_resilience_and_scaling.sql` | — |
| `sustainability_runway_months` | `schemas/seeds/036_financial_resilience_and_scaling.sql` | — |
| `risk_mitigation_coverage_pct` | `schemas/seeds/036_financial_resilience_and_scaling.sql` | — |
| `forecast_accuracy_pct` | `schemas/seeds/049_model_validation.sql` | — |
| `forecast_mae` | `schemas/seeds/049_model_validation.sql` | — |
| `bio_input_provenance_rate_pct` | `schemas/seeds/044_bio_factory_operations.sql` | — |
| `bio_lac_input_share_pct` | `schemas/seeds/044_bio_factory_operations.sql` | — |
| `bio_quality_test_pass_rate_pct` | `schemas/seeds/044_bio_factory_operations.sql` | — |
| `bio_recipe_reuse_count` | `schemas/seeds/044_bio_factory_operations.sql` | — |
| `adoption_barrier_resolution_pct` | `schemas/seeds/041_open_source_capitalist_scaling.sql` | — |
| `cost_per_beneficiary_usd` | `schemas/seeds/041_open_source_capitalist_scaling.sql` | — |
| `cost_per_hectare_restored_usd` | `schemas/seeds/041_open_source_capitalist_scaling.sql` | — |
| `cost_per_planned_farm_usd` | `schemas/seeds/041_open_source_capitalist_scaling.sql` | — |
| `downside_runway_months` | `schemas/seeds/041_open_source_capitalist_scaling.sql` | — |
| `farm_launch_cost_usd` | `schemas/seeds/041_open_source_capitalist_scaling.sql` | — |
| `open_source_artifact_reuse_count` | `schemas/seeds/041_open_source_capitalist_scaling.sql` | — |
| `revenue_per_acre_usd` | `schemas/seeds/048_economic_social_enhancement.sql` | — |
| `training_improvement_pct` | `schemas/seeds/048_economic_social_enhancement.sql` | — |
| `projected_roi_pct` | `schemas/seeds/041_open_source_capitalist_scaling.sql` | — |
| `capital_efficiency_usd_per_output` | `schemas/seeds/037_capital_efficiency_and_utility.sql` | — |
| `capital_leverage_ratio` | `schemas/seeds/037_capital_efficiency_and_utility.sql` | — |
| `emergency_response_time_days` | `schemas/seeds/056_emergency_response.sql` | — |
| `grant_funding_rate` | `schemas/seeds/054_grant_network.sql` | — |
| `governance_decision_latency_days` | `schemas/seeds/037_capital_efficiency_and_utility.sql` | — |
| `needs_resolution_rate` | `schemas/seeds/053_configurable_containers.sql` | — |
| `network_species_diversity` | `schemas/seeds/054_grant_network.sql` | — |
| `objective_completion_pct` | `schemas/seeds/053_configurable_containers.sql` | — |
| `practice_payback_months` | `schemas/seeds/037_capital_efficiency_and_utility.sql` | — |
| `regenerative_cost_savings_pct` | `schemas/seeds/037_capital_efficiency_and_utility.sql` | — |
| `buyer_retention_rate` | `schemas/seeds/069_demand_analysis.sql` | — |
| `cultural_capital_activity_count` | `schemas/seeds/035_holistic_wellbeing.sql` | — |
| `demand_coverage_pct` | `schemas/seeds/069_demand_analysis.sql` | — |
| `demand_supply_gap_tonnes` | `schemas/seeds/069_demand_analysis.sql` | — |
| `local_language_reporting_coverage` | `schemas/seeds/035_holistic_wellbeing.sql` | — |
| `market_penetration_pct` | `schemas/seeds/069_demand_analysis.sql` | — |
| `training_access_hours` | `schemas/seeds/035_holistic_wellbeing.sql` | — |
| `anti_capture_policy_count` | `schemas/seeds/042_kokonut_commons_governance.sql` | — |
| `commons_redistribution_pct` | `schemas/seeds/042_kokonut_commons_governance.sql` | — |
| `federation_protocol_count` | `schemas/seeds/042_kokonut_commons_governance.sql` | — |
| `mutual_aid_support_count` | `schemas/seeds/042_kokonut_commons_governance.sql` | — |
| `operator_or_community_allocation_pct` | `schemas/seeds/042_kokonut_commons_governance.sql` | — |
| `participatory_signal_experiment_count` | `schemas/seeds/042_kokonut_commons_governance.sql` | — |
| `redistribution_mechanism_count` | `schemas/seeds/042_kokonut_commons_governance.sql` | — |
| `aligned_capital_share_pct` | `schemas/seeds/038_commons_liberation_and_stewardship.sql` | — |
| `extractive_capital_risk_count` | `schemas/seeds/038_commons_liberation_and_stewardship.sql` | — |
| `field_reporting_burden_reduction_pct` | `schemas/seeds/038_commons_liberation_and_stewardship.sql` | — |
| `governance_representation_coverage_pct` | `schemas/seeds/038_commons_liberation_and_stewardship.sql` | — |
| `land_stewardship_commitment_count` | `schemas/seeds/038_commons_liberation_and_stewardship.sql` | — |
| `operator_time_reclaimed_hours` | `schemas/seeds/038_commons_liberation_and_stewardship.sql` | — |
| `ebf_air_quality_score` | `schemas/seeds/032_ebf_rubric.sql` | — |
| `ebf_biodiversity_score` | `schemas/seeds/032_ebf_rubric.sql` | — |
| `ebf_carbon_sequestration_score` | `schemas/seeds/032_ebf_rubric.sql` | — |
| `ebf_equity_community_score` | `schemas/seeds/032_ebf_rubric.sql` | — |
| `ebf_implementation_quality_score` | `schemas/seeds/032_ebf_rubric.sql` | — |
| `ebf_overall_score` | `schemas/seeds/032_ebf_rubric.sql` | — |
| `ebf_soil_health_score` | `schemas/seeds/032_ebf_rubric.sql` | — |
| `ebf_water_management_score` | `schemas/seeds/032_ebf_rubric.sql` | — |
| `benefit_distribution_transparency` | `schemas/seeds/035_holistic_wellbeing.sql` | — |
| `community_trust_signal` | `schemas/seeds/035_holistic_wellbeing.sql` | — |
| `operator_capability_score` | `schemas/seeds/035_holistic_wellbeing.sql` | — |
| `worker_safety_signal` | `schemas/seeds/035_holistic_wellbeing.sql` | — |
| `scaling_readiness_score` | `schemas/seeds/036_financial_resilience_and_scaling.sql` | — |
| `capital_provider_utility_score` | `schemas/seeds/037_capital_efficiency_and_utility.sql` | — |
| `gnh_alignment_score` | `schemas/seeds/039_gnh_alignment_and_inclusion.sql` | — |
| `cultural_preservation_activity_count` | `schemas/seeds/039_gnh_alignment_and_inclusion.sql` | — |
| `local_language_access_coverage_pct` | `schemas/seeds/039_gnh_alignment_and_inclusion.sql` | — |
| `renewable_energy_share_pct` | `schemas/seeds/039_gnh_alignment_and_inclusion.sql` | — |
| `vulnerable_group_access_coverage_pct` | `schemas/seeds/039_gnh_alignment_and_inclusion.sql` | — |
| `foundational_wellbeing_score` | `schemas/seeds/039_gnh_alignment_and_inclusion.sql` | — |
| `peace_and_safety_signal` | `schemas/seeds/039_gnh_alignment_and_inclusion.sql` | — |
| `tree_survival_rate_pct` | `schemas/seeds/040_regenerative_outcomes_and_stewardship.sql` | — |
| `community_governance_participation_pct` | `schemas/seeds/040_regenerative_outcomes_and_stewardship.sql` | — |
| `adaptive_stewardship_action_completion_pct` | `schemas/seeds/040_regenerative_outcomes_and_stewardship.sql` | — |
| `replication_readiness_score` | `schemas/seeds/040_regenerative_outcomes_and_stewardship.sql` | — |
| `hectares_restored` | `schemas/seeds/040_regenerative_outcomes_and_stewardship.sql` | — |
| `ecological_interaction_count` | `schemas/seeds/046_ecological_modeling.sql` | — |
| `trophic_balance_index` | `schemas/seeds/046_ecological_modeling.sql` | — |
| `energy_flow_efficiency_pct` | `schemas/seeds/046_ecological_modeling.sql` | — |
| `population_stability_index` | `schemas/seeds/046_ecological_modeling.sql` | — |
| `pest_outbreak_probability` | `schemas/seeds/047_ecological_modeling_v2.sql` | — |
| `biocontrol_effectiveness_pct` | `schemas/seeds/047_ecological_modeling_v2.sql` | — |
| `labor_efficiency_kg_per_hour` | `schemas/seeds/047_ecological_modeling_v2.sql` | — |
| `resource_intensity_index` | `schemas/seeds/047_ecological_modeling_v2.sql` | — |

| `yield_delta_kg` | `schemas/seeds/051_gap_closures.sql` | — |
| `species_richness_per_ha` | `schemas/seeds/051_gap_closures.sql` | — |
| `rainfall_irrigation_delta_mm` | `schemas/seeds/051_gap_closures.sql` | — |

| `leaf_litter_rate_kg_per_day` | `schemas/seeds/050_remaining_gaps.sql` | — |
| `feed_conversion_ratio` | `schemas/seeds/050_remaining_gaps.sql` | — |
| `decomposition_rate_pct_per_day` | `schemas/seeds/050_remaining_gaps.sql` | — |
| `predation_rate_per_day` | `schemas/seeds/050_remaining_gaps.sql` | — |
| `token_rewards_per_epoch` | `schemas/seeds/050_remaining_gaps.sql` | — |
| `reward_calibration_score` | `schemas/seeds/050_remaining_gaps.sql` | — |

| `organic_input_compliance_pct` | `schemas/seeds/055_organic_certification.sql` | — |
| `tree_density_per_ha` | `schemas/seeds/057_tree_tracking.sql` | — |
| `discount_rate_pct` | `schemas/seeds/070_financial_enhancements.sql` | — |

| `water_use_efficiency_kg_m3` | `schemas/seeds/092_if_efficiency_metrics.sql` | — |
| `energy_use_efficiency_kg_kwh` | `schemas/seeds/092_if_efficiency_metrics.sql` | — |
| `fertilizer_use_efficiency_kg_kg` | `schemas/seeds/092_if_efficiency_metrics.sql` | — |
| `pesticide_intensity_kg_ha` | `schemas/seeds/092_if_efficiency_metrics.sql` | — |
| `nutrient_use_efficiency_pct` | `schemas/seeds/092_if_efficiency_metrics.sql` | — |
| `biological_control_pct` | `schemas/seeds/092_if_efficiency_metrics.sql` | — |
| `chemical_use_reduction_pct` | `schemas/seeds/092_if_efficiency_metrics.sql` | — |

| `buyer_pipeline_value` | `schemas/seeds/069_demand_analysis.sql` | — |
| `demand_seasonality_index` | `schemas/seeds/069_demand_analysis.sql` | — |
| `buyer_diversification_score` | `schemas/seeds/069_demand_analysis.sql` | — |
| `allocated_shared_cost` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/allocated_shared_cost.py` |
| `baseline_asset_value` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/baseline_asset_value.py` |
| `baseline_cash_flow` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/baseline_cash_flow.py` |
| `baseline_cost` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/baseline_cost.py` |
| `baseline_revenue` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/baseline_revenue.py` |
| `crop_noi` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/crop_noi.py` |
| `crop_revenue` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/crop_revenue.py` |
| `direct_crop_cost` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/direct_crop_cost.py` |
| `net_crop_revenue` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/net_crop_revenue.py` |
| `value_flowed` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/value_flowed.py` |
| `digital_lego_usage` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/digital_lego.py` |
| `biodiversity_delta` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/biodiversity_delta.py` |
| `attestation_coverage` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/attestation_coverage.py` |
| `operating_margin_pct` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/operating_margin.py` |
| `npv_usd` | `schemas/seeds/070_financial_enhancements.sql` | — |
| `irr_pct` | `schemas/seeds/070_financial_enhancements.sql` | — |
| `modified_irr_pct` | `schemas/seeds/070_financial_enhancements.sql` | — |
| `soil_carbon_delta_t_ha` | `schemas/seeds/040_regenerative_outcomes_and_stewardship.sql` | — |
| `species_diversity_delta` | `schemas/seeds/040_regenerative_outcomes_and_stewardship.sql` | — |
| `land_productivity_usd_ha` | `schemas/seeds/092_if_efficiency_metrics.sql` | — |
| `ipm_compliance_score` | `schemas/seeds/092_if_efficiency_metrics.sql` | — |
| `community_veto_enabled` | `schemas/seeds/042_kokonut_commons_governance.sql` | — |
| `pseudonymous_participation_enabled` | `schemas/seeds/038_commons_liberation_and_stewardship.sql` | — |
| `landlord_dependency_risk_level` | `schemas/seeds/038_commons_liberation_and_stewardship.sql` | — |
| `fossil_energy_displacement_estimate` | `schemas/seeds/039_gnh_alignment_and_inclusion.sql` | — |

### Class B — source record present; owner metadata pending (1)

| Metric key | Source file | Legacy calculator |
|---|---|---|
| `organic_readiness_score` | `schemas/seeds/055_organic_certification.sql` | — |

### Class C1 — governance/validation source-record gaps (1)

| Metric key | Source file | Legacy calculator |
|---|---|---|
| `wallet_retention` | `schemas/seeds/000_metric_definitions.sql` | `services/metrics/calculators/wallet_retention.py` |

### Class C2 — description/rules/governance source-record gaps (0)

| Metric key | Source file | Legacy calculator |
|---|---|---|

## 6. Non-claims

- This classification does not implement, verify, publish, retire or delete any metric, calculator, helper, schema, seed, report or consumer.
- It does not infer units, scale, rounding, periods, evidence, consent, verification, retention, aggregation or thresholds where the source is `UNKNOWN`/null.
- The owner decision remains `pending`; no agent records a Metrics `proceed` decision or production acceptance.
