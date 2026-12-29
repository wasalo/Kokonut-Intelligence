# Domain retirement evidence: Metrics

## Status

- Status: evidence-collection
- Owner decision: pending
- Last evidence head: pending

**Owner update (23 Dec 2026, Phase 8 Wave 0):** all 141 seeded metric keys are
implemented with final evidence at #419/#420; the owner recorded in the
[Phase 8 domain closure plan](../phase-8-domain-closure-plan.md) that residual
G2 source-field unknowns are non-blocking for formula implementation and that
the 20 legacy calculator modules and 221 ad hoc helpers remain reference-only
with no deletion and no automatic canonical mapping. G4 reporting/export and G5
signed-in Orca browser gates remain open; Metrics domain retirement remains
owner-only pending.
**Owner update (28 Dec 2026, Phase 9 reporting):** owner confirmed the bounded
Private-only metadata-only Metrics verified-values summary scope and it was
implemented per [scope packet](../reporting-scope-metrics-summary.md) and
[implementation evidence](../metric-values-summary-reporting.md) (`Verified`
core values only, required location, optional period bounds with null periods
unbounded, 512-entry bound, no formula/aggregation/rounding port, 260 core /
18 analytics methods; local core manifest 5,240,858 bytes / 5118.0 KiB with
2.0 KiB headroom under the then-current 5120 KiB budget; the owner approved
8192 KiB on 28 Dec 2026). Legacy calculators/reports/
dashboards remain reference and G4/G5 stay open; Metrics remains
evidence-collection / owner decision pending.

Metrics scope decision recorded separately on 15 December 2026: full 141-key
coverage after the 19 Dec 2026 EBF baseline reconciliation in [metric-retirement-scope.md](../metric-retirement-scope.md).
Next bio-factory family scope and metadata were owner-confirmed on 18 December
2026 in
[bio-factory-records-and-metrics-scope.md](../bio-factory-records-and-metrics-scope.md);
all five source records (`BioRecipe`, `BioFactoryBatch`, `BioInputProvenance`,
`BioFactoryDistribution`, `BioFactoryQualityTest`) and all six bio-factory
formulas are implemented 18 December 2026; the financial-resilience family
five formulas were owner-selected with metadata confirmed and implemented
18 December 2026 in
[financial-resilience family proposal](../metric-financial-resilience-family-proposal.md)
with `scaling_readiness_score` implemented on 20 December 2026; the
model-validation family two
formulas were owner-selected with metadata confirmed and implemented on
19 December 2026 in
[model validation family proposal](../metric-model-validation-family-proposal.md);
the open-source capitalist scaling family eight formulas were owner-selected
with metadata confirmed and implemented on 19 December 2026 in
[open-source capitalist scaling family proposal](../metric-open-source-scaling-family-proposal.md);
the economic and social enhancement family two formulas were owner-selected
with metadata confirmed and implemented on 19 December 2026 in
[economic and social family proposal](../metric-economic-social-family-proposal.md);
the batch-one families (capital efficiency five arithmetic keys with
`capital_provider_utility_score` implemented on 20 December 2026,
configurable containers two, grant
network two, emergency response one) were owner-selected with metadata
confirmed on 19 December 2026 in
[capital efficiency family proposal](../metric-capital-efficiency-family-proposal.md),
[configurable containers family proposal](../metric-configurable-containers-family-proposal.md),
[grant network family proposal](../metric-grant-network-family-proposal.md) and
[emergency response family proposal](../metric-emergency-response-family-proposal.md),
all ten formulas implemented on 19 December 2026; batch-two demand-simple 4
(complex demand 3 deferred) and well-being arithmetic/count 3 (four scores
implemented on 20 December 2026) were owner-selected with metadata confirmed
on 19 December 2026 in
[demand analysis family proposal](../metric-demand-analysis-family-proposal.md)
and [well-being family proposal](../metric-wellbeing-family-proposal.md),
all seven formulas implemented on 19 December 2026; batch-three Kokonut commons
governance numeric 7 (five count pass-through keys and two percentage keys;
`community_veto_enabled` deferred) were owner-selected with metadata confirmed
on 19 December 2026 in
[Kokonut commons governance family proposal](../metric-kokonut-commons-governance-family-proposal.md),
all seven formulas implemented on 19 December 2026; batch-four commons
liberation numeric 6 (six numeric keys: `operator_time_reclaimed_hours`,
`field_reporting_burden_reduction_pct`, `aligned_capital_share_pct`,
`extractive_capital_risk_count`,
`governance_representation_coverage_pct`,
`land_stewardship_commitment_count`; `pseudonymous_participation_enabled`
and `landlord_dependency_risk_level` deferred) were owner-selected with
metadata confirmed on 19 December 2026 in
[commons liberation family proposal](../metric-commons-liberation-family-proposal.md),
all six formulas implemented on 19 December 2026; batch-five EBF rubric
scorecard 8 (new `score_0_10` unit scale 1; stored-score pass-through) were
owner-selected with metadata confirmed on 19 December 2026 in
[EBF rubric family proposal](../metric-ebf-rubric-family-proposal.md), all
eight formulas implemented on 19 December 2026; batch-six six remaining
`score_0_10` keys (reuse `score_0_10` unit scale 1; stored-score pass-through)
were owner-selected with metadata confirmed on 20 December 2026 in
[batch-six score proposal](../metric-score-batch-six-family-proposal.md),
all six formulas implemented on 20 December 2026; batch-seven GNH family
(three `score_0_10` stored-score pass-throughs, one count pass-through, three
percent scale 2 half-even ratios) was owner-selected with metadata confirmed
on 20 December 2026 in
[GNH family proposal](../metric-gnh-family-proposal.md), all seven formulas
implemented on 20 December 2026; `fossil_energy_displacement_estimate`
deferred pending `tCO2e` unit/factor metadata; batch-eight regenerative
outcomes family (three percent scale 2 half-even ratios, one `score_0_10`
stored-score pass-through, new `hectares` scale 4 stored-area pass-through)
was owner-selected with metadata confirmed on 21 December 2026 in
[regenerative outcomes family proposal](../metric-regenerative-outcomes-family-proposal.md),
all five formulas implemented on 21 December 2026; `species_diversity_delta`
and `soil_carbon_delta_t_ha` deferred pending metadata; batch-nine ecological
modeling family (count scale 0 pass-through, ratio scale 4 half-even, percent
scale 2 half-even average, new `index` scale 4 half-even) was owner-selected
with metadata confirmed on 21 December 2026 in
[ecological modeling family proposal](../metric-ecological-modeling-family-proposal.md),
all four formulas implemented on 21 December 2026; batch-ten ecological
modeling v2 family (two percent scale 2 half-even averages, new
`kg_per_hour` scale 4 half-even, existing `index` scale 4 half-even) was
owner-selected with metadata confirmed on 21 December 2026 in
[ecological modeling v2 family proposal](../metric-ecological-modeling-v2-family-proposal.md),
all four formulas implemented on 21 December 2026; batch-eleven gap closures
family (new `kg` scale 4 signed difference, new `species_per_ha` scale 2
half-even ratio, new `mm` scale 2 signed difference) was owner-selected with
metadata confirmed on 21 December 2026 in
[gap closures family proposal](../metric-gap-closures-family-proposal.md),
all three formulas implemented on 21 December 2026; batch-twelve remaining
gaps family (new `kg_per_day` scale 4 half-even average, existing `ratio`
scale 4 half-even, new `percentage_per_day` scale 2 half-even average, new
`events_per_day` scale 4 half-even, new `token_amount` scale 8 pass-through,
new `score_0_1` scale 4 pass-through) was owner-selected with metadata
confirmed on 21 December 2026 in
[remaining gaps family proposal](../metric-remaining-gaps-family-proposal.md),
all six formulas implemented on 21 December 2026; batch-thirteen
organic/tree/financial clean three keys (Percent scale 2 half-even ratio, new
`trees_per_hectare` scale 2 half-even ratio, Percent scale 4 pass-through
bounded 0 < value <= 50) was owner-selected with metadata confirmed on
21 December 2026 in
[organic/tree/financial family proposal](../metric-organic-tree-financial-family-proposal.md),
all three formulas implemented on 21 December 2026;
`organic_readiness_score` remained deferred pending metadata until selected in
[organic readiness and wallet retention family proposal](../metric-organic-wallet-family-proposal.md)
(batch-eighteen financial enhancements implemented separately); batch-fourteen IF efficiency family (new
`kg/m³`/`kg/kWh`/`kg/kg`/`kg/ha` scale 4 half-even and Percent scale 2
half-even ratios) was owner-selected with metadata confirmed on 21 December
2026 in [IF efficiency family proposal](../metric-if-efficiency-family-proposal.md),
all seven formulas implemented on 21 December 2026;
`land_productivity_usd_ha` and `ipm_compliance_score` remain deferred;
batch-fifteen demand-analysis leftovers (existing `ratio` scale 4 half-even,
existing `USD` scale 2 pass-through, new `score` scale 2 difference) were
owner-selected with metadata confirmed on 21 December 2026 in
[demand analysis family proposal](../metric-demand-analysis-family-proposal.md),
all three formulas implemented on 21 December 2026; the batch-sixteen
legacy 000 currency family (existing `USD` scale 2 pass-through of u64 aggregate
cents, signed i64 baseline pass-through, and checked signed
`net_crop_revenue`/`crop_noi` differences) was owner-selected with metadata
confirmed on 22 December 2026 in
[legacy 000 currency family proposal](../metric-legacy-000-currency-family-proposal.md),
all ten formulas implemented on 23 December 2026; the batch-seventeen legacy
000 non-currency family (existing `count` scale 0 and `percent` scale 2
half-even contracts) was owner-selected with metadata confirmed on 23 December
2026 in
[legacy 000 non-currency family proposal](../metric-legacy-000-non-currency-family-proposal.md),
all four formulas implemented on 23 December 2026; the batch-eighteen
financial enhancements family (bounded 2..=6 period signed USD-cent series
with exact rational rounding; existing `USD` scale 2 NPV and `percent` scale 4
IRR/MIRR) was owner-selected with metadata confirmed on 23 December 2026 in
[financial enhancements family proposal](../metric-financial-enhancements-family-proposal.md),
all three formulas implemented on 23 December 2026; the batch-nineteen
regenerative and IF-efficiency deferred family (existing
`tonnes_per_ha`/`USD/hectare`/`score` units plus new `delta` scale 4) was
owner-selected with metadata confirmed on 23 December 2026 in
[regenerative and IF-efficiency deferred family proposal](../metric-regenerative-if-deferrals-family-proposal.md),
all four formulas implemented on 23 December 2026; the batch-twenty
governance/risk-level/tCO2e family (new `boolean`/`risk_level` scale 0 and
`tCO2e` scale 6 units) was owner-selected with metadata confirmed on 23 December
2026 in
[governance, risk-level and tCO2e family proposal](../metric-governance-risk-tco2e-family-proposal.md),
all four formulas implemented on 23 December 2026; the batch-twenty-one final two
keys (`organic_readiness_score`, `wallet_retention`) were owner-selected with
metadata confirmed on 23 December 2026 in
[organic readiness and wallet retention family proposal](../metric-organic-wallet-family-proposal.md)
(existing `score` scale 2 stored-score pass-through and `percent` scale 2
half-even ratio; no new units), all two formulas implemented on 23 December
2026; Metrics remains evidence-collection / owner decision pending.

## Scope and source lineage

- Domain: Metrics
- Legacy source: [metric formula manifest](../metric-formula-manifest.md) /
  [JSON](../metric-formula-manifest.json) (141 unique seeded keys, 158 rows,
  28 insertion statements, 20 legacy calculator modules, 221 ad hoc helpers);
  seeds `schemas/seeds/*` metric definition inserts; schemas
  `schemas/postgres/007_modeled_outputs.sql`,
  `024_metric_governance_enforcement.sql`,
  `681_runtime_metric_definition_read_only.sql`,
  `689_prm_portfolio_metric_scope.sql`,
  `703_location_scoped_metric_value_kernel.sql`,
  `744_runtime_public_metric_summary_read_only.sql`,
  `745_runtime_public_wellbeing_metric_summary_read_only.sql`;
  services `services/metrics/engine.py`, `services/metrics/calculators/*`,
  `services/gateway/metric_value_writes.py` and metric/analytics consumers;
  legacy reports/dashboards/Metabase/export consumers; docs
  `docs/refactor/agents-domain-rules-reference.md`,
  `docs/metrics-by-phase.md`, `docs/data-dictionary.md`;
  candidate fixtures/tests `tests/test_metrics.py`,
  `tests/test_flow_metrics.py`, `tests/test_farm_activity_metrics.py`,
  `tests/test_metrics_noi_snapshot_scope.py`,
  `tests/test_prm_metrics.py`,
  `tests/test_baserow_activity_metrics_mapping.py`,
  `tests/test_gateway_metric_value_kernel.py`,
  `tests/test_gateway_public_metrics.py`,
  `tests/test_compute_metrics_script.py`, `scripts/generate_icp_metric_fixtures.py`,
  `scripts/compute-metrics.sh`.
- ICP source: `kokonut_core` metric registry/computation/review/projection
  methods (`list_metric_definitions`, `register_metric_definition`,
  `compute_metric`, `get_my_metric_value`, `list_my_metric_values`,
  `verify_metric_value`, `reject_metric_value`, `get_public_metric_value`);
  pure `rust/crates/kokonut-metric` closed formula registry; Control Plane
  `/ops/metrics` (`MetricEnginePage.tsx`, `MetricListPage.tsx`,
  `metricData.ts`, `metricData.test.ts`); tests in
  `rust/canisters/kokonut-core/tests/upgrade_persistence.rs` (metric suite),
  `tests/test_icp_metric_fixtures.py`, and
  `tests/test_icp_metric_fixtures.py`; docs
  [metric-budget.md](../metric-budget.md),
  [metric-retirement-scope.md](../metric-retirement-scope.md), and
  [phase-3-plan.md](../phase-3-plan.md).
- Source lineage: synthetic fixture only
  (`tests/fixtures/icp-retirement/adelphi/metrics.json`); real legacy source
  version/checksum/row count and per-formula metadata require separate owner
  input. Owner scope decision recorded on 15 December 2026:
  **Option A — full seeded coverage (all 141 keys in scope)** in
  [metric-retirement-scope.md](../metric-retirement-scope.md).

## Parity matrix

| Property | Status | Evidence | Gap |
|---|---|---|---|
| Formula registry and deterministic computation | partial | Closed `kokonut-metric` registry supports implemented formulas (`loss_rate_pct`, `first_time_through_yield_pct`, `soil_carbon_delta`, `governed_lead_time_days`, `rework_rate_pct`, `bio_batch_yield_pct`, `bio_input_provenance_rate_pct`, `bio_lac_input_share_pct`, `bio_quality_test_pass_rate_pct`, `bio_recipe_reuse_count`, `bio_distribution_recipient_count`, `grant_dependency_pct`, `reinvestment_rate_pct`, `public_goods_allocation_pct`, `sustainability_runway_months`, `risk_mitigation_coverage_pct`, `forecast_mae`, `forecast_accuracy_pct`, `farm_launch_cost_usd`, `cost_per_planned_farm_usd`, `projected_roi_pct`, `cost_per_beneficiary_usd`, `cost_per_hectare_restored_usd`, `downside_runway_months`, `adoption_barrier_resolution_pct`, `open_source_artifact_reuse_count`, `training_improvement_pct`, `revenue_per_acre_usd`, `capital_efficiency_usd_per_output`, `regenerative_cost_savings_pct`, `practice_payback_months`, `governance_decision_latency_days`, `capital_leverage_ratio`, `objective_completion_pct`, `needs_resolution_rate`, `grant_funding_rate`, `network_species_diversity`, `emergency_response_time_days`, `demand_coverage_pct`, `market_penetration_pct`, `demand_supply_gap_tonnes`, `buyer_retention_rate`, `local_language_reporting_coverage`, `training_access_hours`, `cultural_capital_activity_count`, `anti_capture_policy_count`, `federation_protocol_count`, `mutual_aid_support_count`, `redistribution_mechanism_count`, `participatory_signal_experiment_count`, `commons_redistribution_pct`, `operator_or_community_allocation_pct`, `operator_time_reclaimed_hours`, `field_reporting_burden_reduction_pct`, `aligned_capital_share_pct`, `extractive_capital_risk_count`, `governance_representation_coverage_pct`, `land_stewardship_commitment_count`, `ebf_air_quality_score`, `ebf_water_management_score`, `ebf_soil_health_score`, `ebf_biodiversity_score`, `ebf_carbon_sequestration_score`, `ebf_equity_community_score`, `ebf_implementation_quality_score`, `ebf_overall_score`, `benefit_distribution_transparency`, `community_trust_signal`, `operator_capability_score`, `worker_safety_signal`, `scaling_readiness_score`, `capital_provider_utility_score`, `gnh_alignment_score`, `cultural_preservation_activity_count`, `local_language_access_coverage_pct`, `renewable_energy_share_pct`, `vulnerable_group_access_coverage_pct`, `foundational_wellbeing_score`, `peace_and_safety_signal`, `tree_survival_rate_pct`, `community_governance_participation_pct`, `adaptive_stewardship_action_completion_pct`, `replication_readiness_score`, `hectares_restored`, `ecological_interaction_count`, `trophic_balance_index`, `energy_flow_efficiency_pct`, `population_stability_index`, `pest_outbreak_probability`, `biocontrol_effectiveness_pct`, `labor_efficiency_kg_per_hour`, `resource_intensity_index`, `yield_delta_kg`, `species_richness_per_ha`, `rainfall_irrigation_delta_mm`, `leaf_litter_rate_kg_per_day`, `feed_conversion_ratio`, `decomposition_rate_pct_per_day`, `predation_rate_per_day`, `token_rewards_per_epoch`, `reward_calibration_score`, `organic_input_compliance_pct`, `tree_density_per_ha`, `discount_rate_pct`, `water_use_efficiency_kg_m3`, `energy_use_efficiency_kg_kwh`, `fertilizer_use_efficiency_kg_kg`, `pesticide_intensity_kg_ha`, `nutrient_use_efficiency_pct`, `biological_control_pct`, `chemical_use_reduction_pct`, `buyer_pipeline_value`, `demand_seasonality_index`, `buyer_diversification_score`, `allocated_shared_cost`, `baseline_asset_value`, `baseline_cash_flow`, `baseline_cost`, `baseline_revenue`, `crop_noi`, `crop_revenue`, `direct_crop_cost`, `net_crop_revenue`, `value_flowed`, `digital_lego_usage`, `biodiversity_delta`, `attestation_coverage`, `operating_margin_pct`, `npv_usd`, `irr_pct`, `modified_irr_pct`, `soil_carbon_delta_t_ha`, `species_diversity_delta`, `land_productivity_usd_ha`, `ipm_compliance_score`, `community_veto_enabled`, `pseudonymous_participation_enabled`, `landlord_dependency_risk_level`, `fossil_energy_displacement_estimate`, `organic_readiness_score`, `wallet_retention`), integer/rational arithmetic, canonical input digest, version checks, unit/scale, and Python differential fixtures; core compute/replay/conflict/validation tests | G1: 141 of 141 seeded keys are `implemented` (including flow, bio-factory, financial-resilience, model-validation, open-source capitalist scaling, economic and social enhancement, batch-one, batch-two, batch-three, batch-four, batch-five, batch-six, batch-seven, batch-eight, batch-nine, batch-ten, batch-eleven, batch-twelve, batch-thirteen, batch-fourteen, batch-fifteen, batch-sixteen, batch-seventeen, batch-eighteen, batch-nineteen, batch-twenty and batch-twenty-one families); 0 are `not_ported` under the owner's full-coverage decision |
| Formula expression, source, period, inclusion/exclusion, evidence | partial | Source manifest captures seeded fields and unknowns; implemented formulas have explicit formula/unit/scale/source evidence | G2: per-formula scale/rounding is UNKNOWN unless explicit in source; 9 inclusion and 9 exclusion rules, 26 version/active/owner fields, and 17 validation_tests entries are unknown/empty in inventory; period/evidence/source-version/retention/aggregation rules require per-key review |
| Units, scale, rounding | partial | Implemented formulas encode explicit scale/rounding in kernel; manifest preserves `UNKNOWN` rather than inferring policy | G2: 0 unported keys; all 141 keys have owner-confirmed unit, scale, rounding, data type and validation bounds implemented |
| Independent review, reject/rework, replay, public consent | covered for implemented formulas | Core `compute_metric` draft, independent `verify_metric_value`/`reject_metric_value`, self-review denial, replay/conflict, paging, cross-tenant denial, public projection requires Verified + public consent + non-empty summary; tests cover; no formula invented; agents cannot verify/publish | — |
| Legacy calculator/helper parity | partial | Manifest maps 20 legacy calculator modules and 221 ad hoc helpers; no automatic port claim | G3: 20 calculator modules and 221 ad hoc helpers require source-by-source disposition and explicit mapping; unknown formulas remain source-only |
| Replay, idempotency, conflict | covered for implemented formulas | Core metric receipt replay/conflict and input-digest tests; synthetic import drill covers deterministic dry-run replay and changed-payload replay-key change | G1: per-formula ports must carry replay/conflict fixtures |
| Paging and bounded queries | covered | Core metric list values/pages bounded; audit/listing tests; metric budget limits documented | — |
| Audit and cross-tenant denial | covered | Core metric audit/projection tests include cross-tenant denial with positive controls, member reads, public gates, and upgrade persistence | — |
| Reporting/export and public projections | partial | Public `get_public_metric_value` allowlisted projection; Phase 9 owner-confirmed Private-only metadata-only Metrics verified-values summary reporting projection/snapshot/export-metadata slice implemented ([evidence](../metric-values-summary-reporting.md)); existing dashboard consumers remain legacy | G4: legacy metric/analytics/report/dashboard/export consumers and reporting/export-manifest parity are not mapped to ICP evidence; owner-confirmed Partner/Public summary visibility and owner-only retraction implemented per [visibility scope](../reporting-scope-partner-public-visibility.md) and [evidence](../partner-public-summary-visibility-reporting.md); partner reader identity/query remains open |
| Upgrade, recovery, and budget | covered for implemented formulas | Metric suite upgrade persistence; metric budget measurements in `metric-budget.md`; owner-approved 8192 KiB core budget; reviewed-head CI manifest at #517 (`6149f152`, run `52468058346`) core 5,270,612 bytes / 5147.1 KiB (3044.9 KiB headroom; 264 methods), analytics 1,145,815 / 1119.0 KiB (28 methods); production key/cycles and recovery policy remain owner-gated | G1/G2: additional formulas change computation size; re-measure within the owner-approved 8192 KiB budget (raised 28 Dec 2026 from 5120 KiB; prior 4096 KiB) with focused PRs |
| Browser/user workflow | partial | `/ops/metrics` rendered/draft/review/public tests (`metricData.test.ts`, MetricEnginePage/MetricListPage tests); prior Orca metric screen pass exists at earlier slice | G5: signed-in Orca browser pass at the current head and full metric catalogue workflow capture remain open |

## Consumer inventory

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Control Plane `/ops/metrics` (`MetricEnginePage.tsx`, `MetricListPage.tsx`, `metricData.ts`) | `kokonut_core` metric registry/compute/review/public methods | Same ICP route | retain as reference | Legacy metrics/analytics paths remain available for comparison |
| Legacy metrics engine/calculators (`services/metrics/engine.py`, `services/metrics/calculators/*`) | PostgreSQL metric tables and 20 Python calculator modules | `kokonut-metric` closed formula registry + focused per-formula ports | migrate | Preserve calculators and schema checkpoint until each approved formula port is accepted |
| Legacy analytics/metrics consumers (`services/analytics/*`, metric calculators/helpers) | PostgreSQL metric definitions/values and ad hoc Python helpers | Core metric values/projections and analytics projections | owner decision | Retain legacy helpers until source-by-source disposition and owner scope review |
| Legacy metric schemas/seeds (`schemas/postgres/007`/`024`/`681`/`689`/`703`/`744`/`745`, metric definition seeds) | Canonical/metric_definition and metric_value tables/views | Core metric definitions/values and public projection | owner decision | Keep migrations/seeds as domain reference; do not translate mechanically |
| Legacy Gateway metric routes/operator auth (`services/gateway/metric_value_writes.py`, metric routes/scopes) | PostgreSQL metric write/read paths and operator grants | Core metric methods and `/ops/metrics` | migrate | Retain legacy routes/grants under rollback checkpoint |
| Legacy report/export/dashboard consumers (`services/export/*`, `dashboards/metabase/*`, `dashboards/directus/*`) | PostgreSQL metric values, loss-rate/NOI/efficiency reports and dashboards | `kokonut_analytics` projections/export manifests and metric public projections | owner decision | Retain reports/dashboards as reference until reporting parity |
| Candidate fixtures/tests/scripts (`tests/test_metrics.py`, `test_flow_metrics.py`, `test_farm_activity_metrics.py`, `test_icp_metric_fixtures.py`, `scripts/generate_icp_metric_fixtures.py`, `scripts/compute-metrics.sh`) | Python metric/analytics acceptance and fixture generation | Rust metric tests/Python differential fixtures and synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

## Synthetic Adelphi import evidence

- Fixture path: `tests/fixtures/icp-retirement/adelphi/metrics.json`
- Synthetic source id: `synthetic-adelphi-metrics`
- Synthetic source version: `1`
- Synthetic checksum: `42fef75b9bd7eb4b5a8d11fbbdd67ca6f725216dc6b5b9915fa0123ae3e46e29`
- Row count: `2`
- Dry-run: `2 accepted, 0 rejected, 0 conflicts; deterministic replay equal`
- Rejects/conflicts: `missing mapping: 1 rejected / 1 accepted; existing target: 1 conflict / 1 accepted; apply-time target conflict rejected atomically`
- Independent approval: `requester self-approval rejected; independent synthetic-reviewer approval accepted`
- Apply/reconciliation: `2 applied; reconciles=true; duplicate plan apply rejected`
- Rollback/tombstone: `original reviewer rollback: 2 rolled back, 2 tombstones; requester and double rollback rejected`
- Replay/conflict: `changed payload under the same plan key changes replay key; baseline replay deterministic; core receipt replay/conflict tests cover canister idempotency`
- No-duplicate proof: `ImportStore duplicate plan apply and apply-time target conflict rejected; no partial records or execution`

## Rollback proof

Disposable synthetic drill proves approved apply, target conflict rejection,
requester rollback refusal, independent reviewer rollback with two tombstones,
and double-rollback refusal using `ImportStore`. Core metric tests prove
formula/version registration bounds, draft computation, independent review,
rejection, replay/conflict, public gates, paging, cross-tenant isolation, and
upgrade persistence for implemented formulas. All 141 formula ports have landed; no unported formula port remains.
Per-domain production rollback and retirement evidence remain owner-gated;
this is not production rollback evidence.

## Gap register

| Gap | Blocking | Status | Link or owner decision |
|---|---|---|---|
| G1: Full coverage decision leaves 0 of 141 seeded metric keys `not_ported`; all 141 are implemented | no | closed | Closed at #419/#420: all 141 seeded keys implemented (141 A / 0 B / 0 C1 / 0 C2), 410-case differential fixture, 169 upgrade tests passed, Wasm 4459.4 KiB / 5120 KiB at closure (owner budget later raised to 8192 KiB; current #517 reviewed-head core manifest 5,270,612 bytes / 5147.1 KiB, 264 methods); flow through batch-twenty-one families implemented; domain retirement gates remain open separately |
| G2: Per-formula unknowns (scale/rounding, 9 inclusion/exclusion gaps, 26 version/active/owner gaps, 17 validation gaps, period/evidence/consent/verification/retention) must be sourced and confirmed without invention | no | owner-disposed | Owner disposition 23 Dec 2026 in [Phase 8 plan](../phase-8-domain-closure-plan.md): residual source-field unknowns remain documented manifest unknowns (no invented values) and are non-blocking for formula implementation; all 141 formulas implemented with owner-confirmed metadata |
| G3: 20 legacy calculator modules and 221 ad hoc helpers require source-by-source disposition and mapping | no | owner-disposed | Owner disposition 23 Dec 2026 in [Phase 8 plan](../phase-8-domain-closure-plan.md): keep the 20 legacy calculator modules and 221 ad hoc helpers reference-only, no deletion, no automatic canonical mapping; see [legacy calculator/helper disposition](../metric-legacy-calculator-helper-disposition.md) |
| G4: Legacy Gateway/analytics/report/dashboard/export consumers and reporting/export parity not mapped to ICP evidence | yes | open | Phase 9 owner-confirmed bounded Private-only Metrics verified-values summary slice implemented 28 Dec 2026 per [scope](../reporting-scope-metrics-summary.md) and [evidence](../metric-values-summary-reporting.md) (Verified-only 512-entry snapshot, canonical digests, ReportSnapshot/ExportManifest metadata rules, no artifact/R2); legacy calculators/reports/exports/dashboards remain reference; OD-04 minimal posture recorded 19 Dec 2026 (ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover); reporting-reader/consent/privacy, retention/legal-hold and remaining report/projection/digest/consumer mapping remain open owner inputs; Partner/Public summary visibility and owner-only retraction implemented per [visibility scope](../reporting-scope-partner-public-visibility.md) and [evidence](../partner-public-summary-visibility-reporting.md); see [reporting disposition](../reporting-export-retention-disposition.md) and [owner decision packet](../owner-decision-packet.md) |
| G5: Signed-in Orca browser pass and current-head `/ops/metrics` workflow capture remain open | yes | open | OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open; owner browser pass / explicit acceptance of gate open. See [owner decision packet](../owner-decision-packet.md) and [browser acceptance runbook](../browser-acceptance-runbook.md) |

## Evidence

- Commands: `cargo test --locked -p kokonut-metric`;
  `cargo test --locked -p kokonut-core --test upgrade_persistence`;
  `python3 -m pytest tests/test_icp_metric_fixtures.py -q`;
  `cargo test --locked -p kokonut-import --test retirement_fixtures`;
  `python3 scripts/check_icp_retirement_evidence.py`;
  `python3 scripts/icp_retirement_fixtures.py --check`; frontend
  `cd apps/frontend && npm test` and typecheck/lint/build; optional
  `./scripts/measure-icp-metric-budget.sh`.
- Historical metric-closure full gate (earlier head):
  `./scripts/ci-icp-pocket-ic.sh` exit 0 with all eight
  manifest/contract artifacts valid, **226 core service methods at that head**,
  and the full
  Rust/PocketIC suite including
  `bio_factory_metrics_match_confirmed_metadata_and_public_gates`,
  `financial_resilience_metrics_match_confirmed_metadata_and_public_gates`,
  `model_validation_metrics_match_confirmed_metadata_and_public_gates`,
  `open_source_capitalist_scaling_metrics_match_confirmed_metadata_and_public_gates`,
  `economic_social_enhancement_metrics_match_confirmed_metadata_and_public_gates`,
  `metric_batch_one_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_two_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_three_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_four_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_five_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_six_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_seven_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_eight_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_nine_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_ten_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_eleven_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_twelve_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_thirteen_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_fourteen_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_fifteen_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_sixteen_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_seventeen_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_eighteen_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_nineteen_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_twenty_matches_confirmed_metadata_and_public_gates`,
  `metric_batch_twenty_one_matches_confirmed_metadata_and_public_gates` and
  **169 upgrade tests passed (3 ignored)**.
- Artifact budget (current reviewed-head reference): owner-approved 8192 KiB
  core budget; reviewed-head CI manifest at #517 (`6149f152`, run
  `52468058346`) is **5,270,612 bytes / 5147.1 KiB** (**3044.9 KiB headroom;
  264 methods**), analytics **1,145,815 bytes / 1119.0 KiB** (28 methods).
  Historical #419 metric-family-head measurement (4459.4 KiB / 5120 KiB) was
  captured with pinned Binaryen 132 wasm-opt packaging and
  `--inline-max-combined-binary-size=50000`, including
  all five bio-factory source records, all six bio-factory formulas, all five
  financial-resilience formulas, both model-validation formulas, all eight
  open-source capitalist scaling formulas, both economic and social enhancement
  formulas, all ten batch-one formulas, all seven batch-two formulas, all seven
  batch-three formulas, all six batch-four formulas, all eight batch-five
  formulas, all six batch-six score formulas, all seven batch-seven GNH
  formulas, all five batch-eight regenerative outcomes formulas, all four
  batch-nine ecological modeling formulas, all four batch-ten ecological
  modeling v2 formulas, all three batch-eleven gap closure formulas and all six
  batch-twelve remaining gaps formulas and all three batch-thirteen
  organic/tree/financial formulas and all seven batch-fourteen IF efficiency
  formulas and all three batch-fifteen demand-analysis leftover formulas and
  all ten batch-sixteen legacy 000 currency formulas and all four
  batch-seventeen legacy 000 non-currency formulas and all three
  batch-eighteen financial enhancement formulas and all four batch-nineteen
  regenerative/IF deferred formulas, all four batch-twenty
  governance/risk/tCO2e formulas and both batch-twenty-one
  organic-readiness/wallet-retention formulas; SHA-256
  `03a01bb70ddeb9e91507090fefec9246dcde54e9d9ed5de81946f68f9dbdbc18`.
- Browser/role evidence: rendered metric draft/review/public tests exist;
  signed-in Orca capture is open (G5).
- Readiness classification:
  [metric readiness classification](../metric-readiness-classification.md)
  classifies all 141 keys (141 implemented, 0 source-record-present owner
  metadata pending, 0 C1 and 0 C2 source-record gaps); owner selected and
  confirmed flow-family metadata in
  [flow family metadata](../metric-flow-family-metadata.md) on 16 Dec 2026 and
  the registry now implements `first_time_through_yield_pct`,
  `governed_lead_time_days` and `rework_rate_pct`; owner selected and confirmed
  the bio-factory family metadata and five minimal source-record scope on
  18 Dec 2026 in
  [bio-factory records and metrics scope](../bio-factory-records-and-metrics-scope.md),
  with all five source records and all six bio-factory formulas implemented;
  the financial-resilience five-formula family was selected with metadata
  confirmed and implemented on 18 Dec 2026 in
  [financial resilience family proposal](../metric-financial-resilience-family-proposal.md),
  with `scaling_readiness_score` implemented on 20 December 2026; the
model-validation two-formula
  family was selected with metadata confirmed and implemented on 19 Dec 2026 in
  [model validation family proposal](../metric-model-validation-family-proposal.md);
  the open-source capitalist scaling eight-formula family was selected with
  metadata confirmed and implemented on 19 Dec 2026 in
  [open-source capitalist scaling family proposal](../metric-open-source-scaling-family-proposal.md);
  the economic and social enhancement two-formula family was selected with
  metadata confirmed and implemented on 19 Dec 2026 in
  [economic and social family proposal](../metric-economic-social-family-proposal.md);
  the batch-one ten-key selection with metadata confirmed on 19 Dec 2026 is
  recorded in [capital efficiency family proposal](../metric-capital-efficiency-family-proposal.md),
  [configurable containers family proposal](../metric-configurable-containers-family-proposal.md),
  [grant network family proposal](../metric-grant-network-family-proposal.md) and
  [emergency response family proposal](../metric-emergency-response-family-proposal.md)
  and implemented on 19 Dec 2026; the batch-two seven-key selection with
  metadata confirmed on 19 Dec 2026 is recorded in
  [demand analysis family proposal](../metric-demand-analysis-family-proposal.md)
  and [well-being family proposal](../metric-wellbeing-family-proposal.md),
  all seven formulas implemented on 19 Dec 2026; the batch-three seven-key
  selection with metadata confirmed on 19 Dec 2026 is recorded in
  [Kokonut commons governance family proposal](../metric-kokonut-commons-governance-family-proposal.md),
  all seven formulas implemented on 19 Dec 2026; the batch-four six-key
  selection with metadata confirmed on 19 Dec 2026 is recorded in
  [commons liberation family proposal](../metric-commons-liberation-family-proposal.md),
  all six formulas implemented on 19 Dec 2026; the batch-five eight-key
  selection with metadata confirmed on 19 Dec 2026 is recorded in
  [EBF rubric family proposal](../metric-ebf-rubric-family-proposal.md), all
  eight formulas implemented on 19 Dec 2026; the batch-six six-key selection
  with metadata confirmed on 20 Dec 2026 is recorded in
  [batch-six score proposal](../metric-score-batch-six-family-proposal.md), all
  six formulas implemented on 20 December 2026; the batch-seven seven-key GNH
  selection with metadata confirmed on 20 Dec 2026 is recorded in
  [GNH family proposal](../metric-gnh-family-proposal.md), all seven formulas
  implemented on 20 December 2026 and `fossil_energy_displacement_estimate`
  deferred pending `tCO2e` unit/factor metadata; the batch-eight five-key
  regenerative selection with metadata confirmed on 21 Dec 2026 is recorded in
  [regenerative outcomes family proposal](../metric-regenerative-outcomes-family-proposal.md),
  all five formulas implemented on 21 December 2026 and
  `species_diversity_delta`/`soil_carbon_delta_t_ha` deferred pending
  metadata; the batch-nine four-key ecological modeling selection with metadata
  confirmed on 21 Dec 2026 is recorded in
  [ecological modeling family proposal](../metric-ecological-modeling-family-proposal.md),
  all four formulas implemented on 21 December 2026; the batch-ten four-key
  ecological modeling v2 selection with metadata confirmed on 21 Dec 2026 is
  recorded in
  [ecological modeling v2 family proposal](../metric-ecological-modeling-v2-family-proposal.md),
  all four formulas implemented on 21 December 2026; the batch-eleven
  three-key gap closures selection with metadata confirmed on 21 Dec 2026 is
  recorded in
  [gap closures family proposal](../metric-gap-closures-family-proposal.md),
  all three formulas implemented on 21 December 2026; the batch-twelve six-key
  remaining gaps selection with metadata confirmed on 21 Dec 2026 is recorded
  in
  [remaining gaps family proposal](../metric-remaining-gaps-family-proposal.md),
  all six formulas implemented on 21 December 2026; the batch-thirteen
  three-key organic/tree/financial selection with metadata confirmed on 21 Dec
  2026 is recorded in
  [organic/tree/financial family proposal](../metric-organic-tree-financial-family-proposal.md),
  all three formulas implemented on 21 December 2026; the batch-fourteen
  seven-key IF efficiency selection with metadata confirmed on 21 Dec 2026 is
  recorded in
  [IF efficiency family proposal](../metric-if-efficiency-family-proposal.md),
  all seven formulas implemented on 21 December 2026; the batch-fifteen
  three-key demand-analysis selection with metadata confirmed on 21 Dec 2026 is
  recorded in
  [demand analysis family proposal](../metric-demand-analysis-family-proposal.md),
  all three formulas implemented on 21 December 2026; the batch-sixteen
  ten-key legacy 000 currency selection with metadata confirmed on 22 Dec 2026
  is recorded in
  [legacy 000 currency family proposal](../metric-legacy-000-currency-family-proposal.md),
  all ten formulas implemented on 23 December 2026; the batch-seventeen
  four-key legacy 000 non-currency selection with metadata confirmed on 23 Dec
  2026 is recorded in
  [legacy 000 non-currency family proposal](../metric-legacy-000-non-currency-family-proposal.md),
  all four formulas implemented on 23 December 2026; the batch-eighteen
  three-key financial enhancements selection with metadata confirmed on 23 Dec
  2026 is recorded in
  [financial enhancements family proposal](../metric-financial-enhancements-family-proposal.md),
  all three formulas implemented on 23 December 2026; the batch-nineteen
  four-key regenerative/IF deferred selection with metadata confirmed on 23 Dec
  2026 is recorded in
  [regenerative and IF-efficiency deferred family proposal](../metric-regenerative-if-deferrals-family-proposal.md),
  all four formulas implemented on 23 December 2026; the batch-twenty
  governance/risk-level/tCO2e four-key selection with metadata confirmed on
  23 Dec 2026 is recorded in
  [governance, risk-level and tCO2e family proposal](../metric-governance-risk-tco2e-family-proposal.md),
  all four formulas implemented on 23 December 2026; the batch-twenty-one final two
  keys (`organic_readiness_score` and `wallet_retention`) were selected with
  metadata confirmed on 23 December 2026 in
  [organic readiness and wallet retention family proposal](../metric-organic-wallet-family-proposal.md),
  all two formulas implemented on 23 December 2026; no remaining keys need
  OD-03 metadata confirmation or disposition.
- Candid/bindings reproduction: `python3 scripts/check_icp_contract.py` (226
  core methods) and `npm run generate:icp-bindings` diff gate; metric formula
  PRs must add Candid input/unit variants and regenerated bindings without new
  public methods unless required.

- Phase 9 preparation refresh (28 Dec 2026): evidence baseline refreshed at
  `develop` `898d5b724b517750b9ff4fca73c748ea3be58960` (#512; source tree
  unchanged from #511 merge `271a6630`); reviewed-head CI manifest at #511
  (`60a337f6`, run `52389114577`) is core 5,270,612 bytes / 5147.1 KiB
  (3044.9 KiB headroom under the owner-approved 8192 KiB budget; 264 methods),
  Forms 906,437 / 885.2 KiB (26), provider 779,982 / 761.7 KiB (15), analytics
  1,122,370 / 1096.1 KiB (27); [synthetic import rehearsal](../phase-9-synthetic-import-rehearsal.md)
  revalidated all ten synthetic fixtures and the `kokonut-import` drill at
  this head; [owner input manifest](../phase-9-owner-input-manifest.md) keeps
  this domain's real-source inputs `PENDING — owner input`. No real source/
  import, production or retirement claim.

## Owner decision

Preparation refresh (28 Dec 2026): this per-domain decision packet links the
current-head rehearsal and PENDING owner inputs above; all recorded owner
scope inputs and open gates remain unchanged, and the owner decision remains
pending and owner-only.

<pending: proceed / repeat-evidence / defer / stop — owner only>. The Metrics
scope decision (full 141-key coverage after EBF reconciliation) is recorded separately in
[metric-retirement-scope.md](../metric-retirement-scope.md); the bio-factory
family metadata/source-record selection and all five source-record and six
formula implementations are recorded in
[bio-factory-records-and-metrics-scope.md](../bio-factory-records-and-metrics-scope.md);
the financial-resilience five-formula selection and confirmed metadata and
implementation are recorded in
[financial resilience family proposal](../metric-financial-resilience-family-proposal.md),
with `scaling_readiness_score` implemented on 20 December 2026; the model-validation two-formula
selection, confirmed metadata and implementation are recorded in
[model validation family proposal](../metric-model-validation-family-proposal.md);
the open-source capitalist scaling eight-formula selection, confirmed
metadata and implementation are recorded in
[open-source capitalist scaling family proposal](../metric-open-source-scaling-family-proposal.md);
the economic and social enhancement two-formula selection, confirmed metadata
and implementation are recorded in
[economic and social family proposal](../metric-economic-social-family-proposal.md);
the batch-one ten-key selection and confirmed metadata are recorded in
[capital efficiency family proposal](../metric-capital-efficiency-family-proposal.md),
[configurable containers family proposal](../metric-configurable-containers-family-proposal.md),
[grant network family proposal](../metric-grant-network-family-proposal.md) and
[emergency response family proposal](../metric-emergency-response-family-proposal.md),
with all ten formulas implemented; the batch-two seven-key selection and
confirmed metadata are recorded in
[demand analysis family proposal](../metric-demand-analysis-family-proposal.md)
and [well-being family proposal](../metric-wellbeing-family-proposal.md), with
all seven formulas implemented; the batch-three seven-key selection and
confirmed metadata are recorded in
[Kokonut commons governance family proposal](../metric-kokonut-commons-governance-family-proposal.md),
with all seven formulas implemented; the batch-four six-key selection and
confirmed metadata are recorded in
[commons liberation family proposal](../metric-commons-liberation-family-proposal.md),
with all six formulas implemented; the batch-five eight-key selection and
confirmed metadata are recorded in
[EBF rubric family proposal](../metric-ebf-rubric-family-proposal.md), with
all eight formulas implemented; the batch-six six-key selection and confirmed
metadata are recorded in
[batch-six score proposal](../metric-score-batch-six-family-proposal.md), with
all six formulas implemented; the batch-seven seven-key GNH selection and
confirmed metadata are recorded in
[GNH family proposal](../metric-gnh-family-proposal.md), with all seven
formulas implemented and `fossil_energy_displacement_estimate` deferred
pending `tCO2e` unit/factor metadata; the batch-eight five-key regenerative
selection and confirmed metadata are recorded in
[regenerative outcomes family proposal](../metric-regenerative-outcomes-family-proposal.md),
with all five formulas implemented and
`species_diversity_delta`/`soil_carbon_delta_t_ha` deferred pending
metadata; the batch-nine four-key ecological modeling selection and confirmed
metadata are recorded in
[ecological modeling family proposal](../metric-ecological-modeling-family-proposal.md),
with all four formulas implemented; the batch-ten four-key ecological modeling
v2 selection and confirmed metadata are recorded in
[ecological modeling v2 family proposal](../metric-ecological-modeling-v2-family-proposal.md),
with all four formulas implemented; the batch-eleven three-key gap closures
selection and confirmed metadata are recorded in
[gap closures family proposal](../metric-gap-closures-family-proposal.md),
with all three formulas implemented; the batch-twelve six-key remaining gaps
selection and confirmed metadata are recorded in
[remaining gaps family proposal](../metric-remaining-gaps-family-proposal.md),
with all six formulas implemented; the batch-thirteen three-key
organic/tree/financial selection and confirmed metadata are recorded in
[organic/tree/financial family proposal](../metric-organic-tree-financial-family-proposal.md),
with all three formulas implemented; the batch-fourteen seven-key IF
efficiency selection and confirmed metadata are recorded in
[IF efficiency family proposal](../metric-if-efficiency-family-proposal.md),
with all seven formulas implemented; the batch-fifteen three-key
demand-analysis selection and confirmed metadata are recorded in
[demand analysis family proposal](../metric-demand-analysis-family-proposal.md),
with all three formulas implemented; the batch-sixteen legacy 000 currency
ten-key selection and confirmed metadata are recorded in
[legacy 000 currency family proposal](../metric-legacy-000-currency-family-proposal.md),
with all ten formulas implemented; the batch-seventeen legacy 000 non-currency
four-key selection and confirmed metadata are recorded in
[legacy 000 non-currency family proposal](../metric-legacy-000-non-currency-family-proposal.md),
with all four formulas implemented; the batch-eighteen financial enhancements
three-key selection and confirmed metadata are recorded in
[financial enhancements family proposal](../metric-financial-enhancements-family-proposal.md),
with all three formulas implemented; the batch-nineteen regenerative/IF
deferred four-key selection and confirmed metadata are recorded in
[regenerative and IF-efficiency deferred family proposal](../metric-regenerative-if-deferrals-family-proposal.md),
with all four formulas implemented; the batch-twenty governance/risk-level/tCO2e
four-key selection and confirmed metadata are recorded in
[governance, risk-level and tCO2e family proposal](../metric-governance-risk-tco2e-family-proposal.md),
with all four formulas implemented. Recorded domain disposition notes:
OD-01 keeps synthetic Adelphi fixtures only; real exports/checksums/mappings/
dry-run/apply/reconciliation/rollback remain owner-gated/private. OD-02 records
an explicit batch deferral for the signed-in Orca gate; the gate stays open
with no browser acceptance claim and the human passkey/biometric pass open.
This owner decision remains pending / owner-only: full 141-key coverage is
implemented, while G4 reporting/export and G5 signed-in Orca browser gates
remain open; no domain retirement or production acceptance is claimed.
