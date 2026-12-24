# Legacy metric calculator and helper disposition (G3)

**Status:** documentation-only inventory and disposition record; **G3 is
owner-disposed (23 Dec 2026): the 20 legacy `services/metrics/calculators`
modules and 221 ad hoc `compute_*`/`calculate_*` helpers are retained
reference-only with no deletion and no automatic canonical mapping; residual G2
source-field unknowns are non-blocking for formula implementation; the Metrics
domain remains evidence-collection / owner decision pending (G4/G5 open).**
This document records the manifest inventory, the owner disposition and the
descriptive helper categories.

Source references: `docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-formula-manifest.md`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`,
`docs/refactor/icp/retirement/metrics.md`,
`docs/refactor/icp/metric-c1-source-governance-gap-disposition.md`,
`services/metrics/calculators/*`, `services/*`,
`extensions/kokonut-hooks/src/metrics-calculator.ts`.

## 1. Inventory facts from the committed manifest

- The manifest scans `services/metrics`, `services/analytics` and other
  `services` Python files (990 Python files scanned) for
  `compute_*`/`calculate_*` names and records **221** ad hoc helpers across
  **99** unique source files. This is a name-based inventory, not an
  exhaustive inventory of metric logic: functions without those prefixes, SQL
  views, TypeScript hooks (for example
  `extensions/kokonut-hooks/src/metrics-calculator.ts`), report generators,
  and embedded SQL expressions are outside the 221 count unless owner scope
  adds them.
- **20 legacy calculator modules / 20 compute functions** under
  `services/metrics/calculators/` map one-to-one to 20 seeded metric keys
  through the manifest's `legacy_calculator` field: all 20 mapped keys are now
  **class A (implemented)** in the completed 141-key manifest snapshot
  (5 originally class A, 15 originally class C1); **0 class B** and
  **0 class C2** keys have a legacy calculator module. Per the owner
  disposition of 23 Dec 2026, the legacy modules remain reference-only with no
  deletion and no automatic canonical mapping.
- The 221 helpers are listed only under `ad_hoc_compute_helpers`; the manifest
  does not map any of them as a canonical calculator or `legacy_calculator`.
- Helper breakdown by top-level services directory (sum 221):
  `services/abundance` 11, `services/analytics` 145, `services/capital` 1,
  `services/crisp` 7, `services/data_module` 2, `services/export` 1,
  `services/feedback` 1, `services/finance` 6, `services/forecast` 4,
  `services/fortune500` 2, `services/gateway` 1, `services/geostatistics` 7,
  `services/guilds` 1, `services/ingestion` 4, `services/scoring` 12,
  `services/strategic_reserve` 1, `services/systems` 3, `services/treasury` 1,
  `services/trends` 11.
- Seven helper records carry `doc_formula_lines` in the manifest:
  `gap_closures.py::compute_yield_delta`,
  `gap_closures.py::compute_species_richness_per_ha`,
  `gap_closures.py::compute_rainfall_vs_irrigation`,
  `gap_closures.py::compute_weather_growth_correlation`,
  `gap_closures.py::compute_endangered_species_survival` (explicit
  `Formula:` lines); `sample_plot_generator.py::compute_optimal_plot_count`
  (a methodology sentence naming Cochran's formula); and
  `scoring/evaluator.py::compute_trust_score` (bare `Formula:` line). The
  other 214 helpers have no doc formula lines in the manifest.
- Six helper names occur in more than one file (12 file occurrences):
  `compute_hash` (`services/data_module/content_hash.py`,
  `services/export/reports/context.py`), `compute_mae` and `compute_rmse`
  (`services/analytics/model_validation.py`,
  `services/trends/accuracy.py`), `compute_oee`
  (`services/analytics/capacity_utilization.py`,
  `services/analytics/equipment.py`), `compute_trend`
  (`services/systems/velocity_tracker.py`,
  `services/trends/estimator.py`), and `compute_water_balance`
  (`services/analytics/evapotranspiration.py`,
  `services/analytics/precision_irrigation.py`).

## 2. Twenty legacy calculator modules mapped one-to-one to keys

The mapping below is copied from manifest `legacy_calculator` entries; no
equivalence to ICP formulas is implied beyond the manifest facts. Candidate
disposition categories are listed for owner review, not as decisions.

| Module | Compute function | Mapped metric key | Manifest class | Candidate disposition category |
|---|---|---|---|---|
| `services/metrics/calculators/allocated_shared_cost.py` | `compute_allocated_shared_cost` | `allocated_shared_cost` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/attestation_coverage.py` | `compute_attestation_coverage` | `attestation_coverage` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/baseline_asset_value.py` | `compute_baseline_asset_value` | `baseline_asset_value` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/baseline_cash_flow.py` | `compute_baseline_cash_flow` | `baseline_cash_flow` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/baseline_cost.py` | `compute_baseline_cost` | `baseline_cost` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/baseline_revenue.py` | `compute_baseline_revenue` | `baseline_revenue` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/biodiversity_delta.py` | `compute_biodiversity_delta` | `biodiversity_delta` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/crop_noi.py` | `compute_crop_noi` | `crop_noi` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/crop_revenue.py` | `compute_crop_revenue` | `crop_revenue` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/digital_lego.py` | `compute_digital_lego_usage` | `digital_lego_usage` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/direct_crop_cost.py` | `compute_direct_crop_cost` | `direct_crop_cost` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/first_time_through_yield.py` | `compute_first_time_through_yield` | `first_time_through_yield_pct` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/governed_lead_time.py` | `compute_governed_lead_time` | `governed_lead_time_days` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/loss_rate_pct.py` | `compute_loss_rate_pct` | `loss_rate_pct` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/net_crop_revenue.py` | `compute_net_crop_revenue` | `net_crop_revenue` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/operating_margin.py` | `compute_operating_margin` | `operating_margin_pct` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/rework_rate.py` | `compute_rework_rate` | `rework_rate_pct` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/soil_carbon_delta.py` | `compute_soil_carbon_delta` | `soil_carbon_delta` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/value_flowed.py` | `compute_value_flowed` | `value_flowed` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |
| `services/metrics/calculators/wallet_retention.py` | `compute_wallet_retention` | `wallet_retention` | A (implemented) | Reference-only legacy module; no deletion; no automatic canonical mapping |

Source facts affecting disposition (details in the
[C1 source-governance disposition](metric-c1-source-governance-gap-disposition.md)):

- The 15 originally C1-classified modules compute formulas from
  `000_metric_definitions.sql` while `006_pilot_farm_dao.sql` and
  `022_metric_governance.sql` later overwrite
  formulas, units or governance fields for the same keys. Several legacy
  modules also diverge from their own docstrings or seed records (for example
  `direct_crop_cost.py` omits an allocation-method filter,
  `crop_noi.py` computes location aggregates while noting the per-cycle view
  `v_crop_cycle_noi`, `wallet_retention.py` returns a 60/30-day percentage
  with an `owner_id` join, and `biodiversity_delta.py` adds Shannon metadata
  without a status filter).
- All 20 modules correspond to implemented ICP keys in the final manifest
  snapshot, but the manifest and retirement evidence do not assert
  legacy-to-ICP parity for each legacy module; no legacy module, test, fixture
  or report is deleted or rewritten here. The owner disposition of 23 Dec 2026
  keeps all 20 modules reference-only, with no deletion and no automatic
  canonical mapping.

## 3. Ad hoc helper disposition categories (owner-disposed reference-only)

**Owner disposition recorded 23 Dec 2026:** the 221 manifest-listed helpers
remain reference-only, outside the canonical metric registry, with no deletion
and no automatic canonical mapping. The H1–H5 categories below remain a
descriptive taxonomy for later review; no helper is assigned a final mapping
and no helper is mapped to a
canonical metric by this document. The following categories structure
source-by-source review; the appendix lists all 221 helpers with source files
and manifest line numbers.

- **H1 — candidate input/reference for a seeded metric key.** Helper name,
  docstring or doc formula appears relevant to one of the 141 seeded keys,
  but requires owner-confirmed OD-03 metadata, source-governance resolution,
  unit/scale/rounding and tests before any mapping. Examples (non-exhaustive;
  presence here is not a mapping claim): `compute_trophic_balance`,
  `compute_energy_flow_efficiency`, `compute_population_stability`,
  `compute_pest_trends`, `compute_biocontrol_effectiveness`,
  `compute_resource_efficiency`, `compute_labor_efficiency`,
  `compute_feed_conversion_ratio`, `compute_reward_calibration_model`,
  `compute_yield_delta`, `compute_species_richness_per_ha`,
  `compute_rainfall_vs_irrigation`, `compute_organic_readiness_score`,
  `compute_input_compliance_pct`, `compute_tree_density`, `compute_irr`,
  `compute_npv`, `compute_mirr`.
- **H2 — sub-score, diagnostic or report helper.** Helper computes a
  component, summary, projection or diagnostic that is not itself one of the
  seeded metric keys; disposition depends on the reporting/consumer inventory
  (G4) and domain owner review. Examples (non-exhaustive):
  `compute_transition_progress`, `compute_buffer_adequacy`,
  `compute_harvest_segregation_score`, `compute_record_completeness`,
  `compute_financial_sustainability`, `compute_revenue_sustainability_index`,
  `compute_cost_efficiency_ratio`, `compute_cash_flow_projection`,
  `get_pest_management_report` in
  `services/analytics/pest_management.py` is not in the 221 inventory because
  it does not use a `compute_*`/`calculate_*` prefix, illustrating the
  inventory's name-based boundary; `compute_mae`/`compute_rmse`/`compute_mape`/`compute_bias`
  in `services/trends/accuracy.py` and `compute_rmse`/`compute_mae`/`compute_me`/
  `compute_r_squared`/`compute_mec`/`compute_regression_metrics` in
  `services/analytics/model_validation.py` include a mix of seeded-key and
  adjacent diagnostics that require per-key review.
- **H3 — duplicated or overlapping helper logic.** The six duplicate helper
  names listed in section 1, plus same-purpose helpers across modules (for
  example `compute_organic_pest_score` and `compute_ipm_compliance_score` in
  `pest_management.py`, or multiple growth/density/richness helpers across
  analytics modules), need disposition for consolidation or independent
  ownership; no automatic deduplication or deletion is performed.
- **H4 — non-metric domain or utility helper.** Helper belongs to a domain
  model, statistical/geospatial/agronomic computation, scoring model,
  ingestion/export utility or operational tooling rather than a seeded metric
  (for example evapotranspiration and spectral-index helpers in
  `services/analytics`, geostatistics helpers in `services/geostatistics`,
  hashing helpers `compute_hash`/`compute_content_hash`, CRISP risk scoring in
  `services/crisp`, abundance economics in `services/abundance`, anomaly
  detection in `services/ingestion`). Owner/domain disposition decides whether
  these remain outside Metrics scope.
- **H5 — unreviewed/unknown.** Any helper not yet reviewed against seed
  definitions, schemas, consumers and tests remains unreviewed; no formula,
  canonical status or deletion is inferred from its name.

## 4. Owner disposition and remaining questions for G3

**Owner disposition recorded 23 Dec 2026:** G3 is owner-disposed as described
above — keep the 20 legacy calculator modules and 221 ad hoc helpers
reference-only, no deletion, no automatic canonical mapping; residual G2
source-field unknowns are non-blocking for formula implementation. The
questions below remain background only for any future parity/cutover or
helper-mapping proposal; they are not pending for this phase.

1. **Inventory boundary:** confirm whether the G3 inventory is the manifest's
   name-based 221 `compute_*`/`calculate_*` helpers in 990 scanned Python
   files, or whether it must also cover non-prefixed functions, SQL views,
   TypeScript/Directus hooks (for example
   `extensions/kokonut-hooks/src/metrics-calculator.ts`), report/dashboard
   generators, and exported helper aliases. How should manifest rescans handle
   new helpers added after the snapshot?
2. **Mapping authority and evidence:** what evidence and approval are required
   before an H1 helper is associated with a seeded key? Confirm that name or
   docstring similarity, legacy outputs or shared SQL tables are not
   sufficient by themselves, and how conflicting helper definitions for the
   same key are resolved.
3. **Twenty calculator modules:** confirm the disposition and sequence for
   the 15 C1 modules (blocked on
   [C1 source-governance gaps](metric-c1-source-governance-gap-disposition.md)
   and OD-03 metadata) and the 5 implemented-key modules (retain as legacy
   reference until consumer cutover/retirement evidence exists? parity tests?
   rollback checkpoint?). Confirm no module is deleted before its approved
   replacement/cutover and rollback evidence exists.
4. **Helper category disposition:** confirm or revise the H1–H5 categories and
   whether each helper is in Metrics scope, another domain's scope, or
   reporting/export scope (G4). What per-helper disposition record (owner,
   date, rationale, evidence, replacement or retention decision) is required?
5. **Duplicate/overlap policy:** decide whether duplicated helper names and
   overlapping calculations are retained, reconciled to one owner, or retired
   after cutover; confirm no deletion of callers, tests or fixtures without
   consumer inventory and rollback evidence.
6. **Formulas outside the 141-key scope:** helpers computing values not among
   the seeded keys cannot be added to the metric registry under the current
   full-coverage scope without an owner scope decision; confirm whether they
   remain source-only/report helpers or are separately scoped.
7. **Consumer and test evidence:** which consumers (Gateway routes,
   dashboards, reports, workers, exports) and tests depend on each calculator
   or helper, and what evidence is required to prove a helper is unused or
   safe to retire? This connects G3 to G4 (reporting/export consumer
   inventory) and to rollback planning.
8. **No inference rule:** confirm that helper code and docstrings are not
   authoritative metric metadata; units, scale, rounding, periods, evidence,
   consent, verification, publication and retention remain owner-confirmed
   OD-03 inputs and are not inferred from legacy implementations.

## 5. Non-claims

- This disposition does not map helpers to keys, select metadata, port or
  rewrite code, modify schemas/seeds, delete or deprecate any calculator,
  helper, test, fixture or consumer, or claim legacy-to-ICP parity.
- G3 is owner-disposed as reference-only retention with no deletion and no
  automatic canonical mapping; G4 reporting/export and G5 signed-in Orca
  browser gates remain open; the Metrics domain remains evidence-collection /
  owner decision pending.

## Appendix — all 221 ad hoc compute/calculate helpers (manifest snapshot)

Each row is grouped by source file and lists helper name with its manifest
`line` in parentheses, followed by any manifest `doc_formula_lines`. Presence
in this appendix records the snapshot only; no helper is canonical or mapped.

| Source file | Helpers (manifest line) | Manifest doc formula lines |
|---|---|---|
| `services/abundance/ai_evaluation.py` | `compute_evaluation_confidence` (148) | — |
| `services/abundance/content.py` | `compute_sensemaking_score` (140) | — |
| `services/abundance/currency_stability.py` | `compute_value_stability` (17); `compute_economic_capacity` (161) | — |
| `services/abundance/economics.py` | `compute_compensation` (21); `compute_fund_distribution` (225) | — |
| `services/abundance/estimates.py` | `compute_validation_fee` (20) | — |
| `services/abundance/externalities.py` | `compute_externality_index` (17) | — |
| `services/abundance/periodic.py` | `compute_impact_deviation` (70) | — |
| `services/abundance/superalignment.py` | `compute_alignment_score` (78) | — |
| `services/abundance/validation.py` | `compute_round_results` (262) | — |
| `services/analytics/business_model_canvas.py` | `compute_health` (529) | — |
| `services/analytics/capacity_utilization.py` | `compute_utilization_rate` (28); `compute_oee` (105); `compute_capacity_trend` (181); `compute_underutilized_assets` (219); `compute_overcapacity_risk` (260) | — |
| `services/analytics/carbon_balance.py` | `compute_ghg_emissions` (17); `compute_tree_carbon` (75); `compute_carbon_balance` (129); `compute_regenerative_score` (244) | — |
| `services/analytics/channel_orchestration.py` | `compute_health_score` (269) | — |
| `services/analytics/configurable_containers.py` | `compute_farm_template_summary` (12); `compute_farm_specification_status` (75); `compute_needs_assessment_summary` (114); `compute_aspirations_summary` (155); `compute_objectives_progress` (195) | — |
| `services/analytics/crop_phenology.py` | `compute_gdd` (32); `compute_gdd_from_weather` (53) | — |
| `services/analytics/curriculum.py` | `compute_curriculum_completion` (24); `compute_competency_coverage` (107); `compute_training_roi` (168) | — |
| `services/analytics/demand.py` | `compute_demand_forecast` (14); `compute_market_sizing` (118); `compute_demand_trends` (176); `compute_buyer_segmentation` (260); `compute_production_market_match` (344) | — |
| `services/analytics/digital_finance.py` | `calculate_insurance_premium` (959) | — |
| `services/analytics/ecological_modeling.py` | `compute_trophic_balance` (13); `compute_energy_flow_efficiency` (49); `compute_population_stability` (89) | — |
| `services/analytics/ecological_modeling_v2.py` | `compute_soil_input_retention` (12); `compute_pest_trends` (70); `compute_biocontrol_effectiveness` (126); `compute_resource_efficiency` (178); `compute_conservation_status_summary` (235) | — |
| `services/analytics/ecology.py` | `compute_biodiversity` (98) | — |
| `services/analytics/economic_performance.py` | `compute_revenue_per_acre` (12); `compute_revenue_stream_contribution` (92); `compute_training_impact` (137) | — |
| `services/analytics/emergency_response.py` | `compute_emergency_response_time` (12); `compute_emergency_impact_summary` (81) | — |
| `services/analytics/energy_monitoring.py` | `compute_carbon_intensity` (519) | — |
| `services/analytics/equipment.py` | `compute_oee` (162) | — |
| `services/analytics/evapotranspiration.py` | `compute_atmospheric_pressure` (39); `compute_psychnometric_constant` (44); `compute_saturation_vapor_pressure` (49); `compute_vapor_pressure_deficit` (54); `compute_net_radiation` (70); `compute_et0_penman_monteith` (122); `compute_etc` (266); `compute_water_balance` (291) | — |
| `services/analytics/financial_sustainability.py` | `compute_break_even_month` (116); `compute_revenue_sustainability_index` (145); `compute_cost_efficiency_ratio` (209); `compute_cash_flow_projection` (247); `compute_financial_sustainability` (326) | — |
| `services/analytics/gap_closures.py` | `compute_yield_delta` (12); `compute_soil_nutrient_input_correlation` (78); `compute_species_richness_per_ha` (196); `compute_rainfall_vs_irrigation` (275); `compute_weather_growth_correlation` (331); `compute_endangered_species_survival` (441) | Formula: actual_yield - predicted_yield_kg; Formula: count_unique_species / area_hectares; Formula: rainfall_mm - irrigation_mm_used; Formula: biomass_yield_kg_daily / (temperature_c × humidity_percent); Formula: survivors_count / total_reintroduced_count × 100 |
| `services/analytics/grant_network.py` | `compute_grant_history_summary` (12); `compute_network_diversity_summary` (55); `compute_regional_chapter_detail` (92) | — |
| `services/analytics/gri_reporting.py` | `compute_gri_compliance_score` (12); `compute_materiality_matrix` (78) | — |
| `services/analytics/hybrid_voting.py` | `compute_proposal_result` (73) | — |
| `services/analytics/impact_value_chain.py` | `compute_task_completion_rate` (12); `compute_weekly_plan_adherence` (145); `compute_development_phase_progress` (198); `compute_framework_step_progress` (279) | — |
| `services/analytics/life_cycle.py` | `compute_product_carbon_footprint` (12); `compute_water_footprint` (75); `compute_lca_summary` (134) | — |
| `services/analytics/livestock_feed.py` | `compute_feed_intake_summary` (12); `compute_feed_conversion_ratio` (63) | — |
| `services/analytics/logistics.py` | `compute_spoilage_rate` (25); `compute_cold_chain_compliance` (78); `compute_delivery_timeliness` (129); `compute_transport_cost` (162) | — |
| `services/analytics/measurement_schedule.py` | `compute_next_due_date` (21) | — |
| `services/analytics/mitigation.py` | `compute_effectiveness` (97) | — |
| `services/analytics/model_validation.py` | `compute_rmse` (14); `compute_mae` (23); `compute_me` (30); `compute_r_squared` (37); `compute_mec` (49); `compute_regression_metrics` (65) | — |
| `services/analytics/multi_farm.py` | `compute_cross_farm_portfolio` (84) | — |
| `services/analytics/nutrient_budget.py` | `compute_removal` (37) | — |
| `services/analytics/organic_certification.py` | `compute_organic_readiness_score` (12); `compute_transition_progress` (63); `compute_input_compliance_pct` (119); `compute_buffer_adequacy` (164); `compute_harvest_segregation_score` (224); `compute_record_completeness` (273); `compute_prohibited_substance_clearance` (319) | — |
| `services/analytics/pest_management.py` | `compute_ipm_compliance_score` (1403); `compute_organic_pest_score` (2194) | — |
| `services/analytics/pestel.py` | `compute_scores` (174) | — |
| `services/analytics/precision_irrigation.py` | `compute_water_balance` (719) | — |
| `services/analytics/predictive_bpm.py` | `compute_state_durations` (53) | — |
| `services/analytics/prescription.py` | `compute_application_rate` (156) | — |
| `services/analytics/procurement.py` | `compute_bulk_savings` (24); `compute_supplier_comparison` (79); `compute_procurement_efficiency` (129) | — |
| `services/analytics/promotion_ladder.py` | `compute_promotion_ladder` (21) | — |
| `services/analytics/regional_readiness.py` | `compute_composite` (437) | — |
| `services/analytics/resource_efficiency.py` | `compute_labor_efficiency` (12); `compute_resource_consumption_by_crop` (94) | — |
| `services/analytics/revenue_model.py` | `compute_sensitivity` (292) | — |
| `services/analytics/reward_calibration.py` | `compute_reward_calibration` (12); `compute_reward_metric_correlation` (66); `compute_reward_calibration_model` (104) | — |
| `services/analytics/sample_plot_generator.py` | `compute_optimal_plot_count` (14) | Compute optimal number of sample plots using Cochran's formula. |
| `services/analytics/spatial_analytics.py` | `compute_spatial_clusters` (13); `compute_pest_hotspots` (68); `compute_canopy_analysis` (119); `compute_gap_detection` (168); `compute_habitat_connectivity` (235) | — |
| `services/analytics/spectral_indices.py` | `compute_satvi` (13); `compute_bsi` (26); `compute_nbr2` (40); `compute_ndti` (53); `compute_lswi` (66); `compute_brightness_index` (79); `compute_tasseled_cap` (89); `compute_all_indices` (115) | — |
| `services/analytics/strategy_execution.py` | `calculate_variance` (63) | — |
| `services/analytics/swot_enhanced.py` | `compute_strategic_fit` (307) | — |
| `services/analytics/systems_thinking.py` | `compute_capital_flow_summary` (12); `compute_cross_capital_dependencies` (81); `compute_system_resilience` (141) | — |
| `services/analytics/time_series_features.py` | `compute_window` (26) | — |
| `services/analytics/token_integration.py` | `compute_yield` (149) | — |
| `services/analytics/tree_tracking.py` | `compute_tree_density` (40); `compute_growth_rate` (136); `compute_species_richness` (263) | — |
| `services/analytics/true_cost_accounting.py` | `compute_true_cost_statement` (12); `compute_hidden_cost_summary` (84); `compute_natural_capital_valuation` (141); `compute_social_impact_valuation` (186); `compute_human_capital_score` (237) | — |
| `services/analytics/yield_monitoring.py` | `compute_yield_trend` (155) | — |
| `services/capital/diversion.py` | `compute_diversion_index` (56) | — |
| `services/crisp/carbon_yield.py` | `compute_carbon_yield_risk` (182) | — |
| `services/crisp/climate_risk.py` | `compute_climate_risk` (284) | — |
| `services/crisp/financial_risk.py` | `compute_financial_risk` (227) | — |
| `services/crisp/implementation_risk.py` | `compute_implementation_risk` (254) | — |
| `services/crisp/policy_risk.py` | `compute_policy_risk` (375) | — |
| `services/crisp/scoring_engine.py` | `compute_all_dimensions` (73); `compute_composite_rating` (130) | — |
| `services/data_module/content_hash.py` | `compute_hash` (21); `compute_content_hash` (33) | — |
| `services/export/reports/context.py` | `compute_hash` (19) | — |
| `services/feedback/controller.py` | `compute_optimal_threshold` (584) | — |
| `services/finance/return_calculator.py` | `compute_irr` (12); `compute_npv` (46); `compute_mirr` (59); `compute_payback_period` (87); `compute_roi` (111); `compute_investment_analysis` (127) | — |
| `services/forecast/risk.py` | `calculate_risk_factor` (21); `calculate_confidence_interval` (38) | — |
| `services/forecast/scenario_params.py` | `compute_param_summary` (137) | — |
| `services/forecast/yield_forecast.py` | `calculate_total_yield` (86) | — |
| `services/fortune500/calculator.py` | `calculate_score` (443); `calculate_all_farms` (502) | — |
| `services/gateway/metric_value_routes.py` | `compute_location_metric_route` (254) | — |
| `services/geostatistics/autocorrelation.py` | `compute_morans_i` (78); `compute_gearys_c` (155) | — |
| `services/geostatistics/sensor_optimization.py` | `compute_optimal_spacing` (34); `compute_coverage_map` (72) | — |
| `services/geostatistics/simulation.py` | `compute_e_type` (286); `compute_percentiles` (290) | — |
| `services/geostatistics/variogram.py` | `compute_empirical_variogram` (41) | — |
| `services/guilds/kgp.py` | `compute_award_id` (39) | — |
| `services/ingestion/anomaly_detector.py` | `compute_rate_of_change` (225); `compute_gap_hours` (269); `compute_window_stats` (295) | — |
| `services/ingestion/gis_import.py` | `compute_center` (387) | — |
| `services/scoring/calculators.py` | `compute_air_quality_score` (12); `compute_water_management_score` (16); `compute_soil_health_score` (20); `compute_biodiversity_score` (24); `compute_carbon_sequestration_score` (28); `compute_equity_community_score` (34); `compute_implementation_quality_score` (40) | — |
| `services/scoring/equity.py` | `compute_equity_score_from_feedback` (12) | — |
| `services/scoring/evaluator.py` | `compute_trust_score` (118) | Formula: |
| `services/scoring/network.py` | `compute_network_value` (25); `compute_transitive_trust` (214) | — |
| `services/scoring/rankings.py` | `compute_ranking` (77) | — |
| `services/strategic_reserve/health.py` | `compute_adequacy` (30) | — |
| `services/systems/process_control.py` | `compute_cp_cpk` (194) | — |
| `services/systems/velocity_tracker.py` | `compute_velocity` (30); `compute_trend` (161) | — |
| `services/treasury/propose.py` | `compute_safe_tx_hash` (103) | — |
| `services/trends/accuracy.py` | `compute_mae` (29); `compute_rmse` (36); `compute_mape` (43); `compute_bias` (55) | — |
| `services/trends/dashboard.py` | `compute_trend_metrics` (37); `compute_trend_summary` (135) | — |
| `services/trends/estimator.py` | `compute_trend` (36); `compute_trend_per_metric` (92); `compute_correlation` (180) | — |
| `services/trends/significance.py` | `compute_confidence_interval` (87); `compute_prediction_interval` (120) | — |

Total helpers listed: 221 across 99 files.
