# Regenerative and IF-efficiency deferred metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (23 Dec 2026); **four deferred
formulas (`soil_carbon_delta_t_ha`, `species_diversity_delta`,
`land_productivity_usd_ha`, `ipm_compliance_score`) are implemented in
`kokonut-metric`, the remaining 6 keys still need metadata confirmation or
disposition, and the Metrics domain remains evidence-collection / owner
decision pending.** This document records source facts, confirmed owner
decisions and implementation evidence for the selected keys.

Source references:
`schemas/seeds/040_regenerative_outcomes_and_stewardship.sql`,
`schemas/postgres/039_regenerative_outcomes_and_stewardship.sql`,
`schemas/seeds/092_if_efficiency_metrics.sql`,
`schemas/postgres/149_pest_management.sql`,
`schemas/postgres/013_prd_completion.sql`,
`services/analytics/pest_management.py`,
`services/scoring/normalization.py`,
`docs/refactor/icp/metric-regenerative-outcomes-family-proposal.md`,
`docs/refactor/icp/metric-if-efficiency-family-proposal.md`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is four deferred definitions from two seed families:
`species_diversity_delta` and `soil_carbon_delta_t_ha` from
`040_regenerative_outcomes_and_stewardship.sql` (class B), and
`land_productivity_usd_ha` and `ipm_compliance_score` from
`092_if_efficiency_metrics.sql` (class C2). All four are `not_ported` with no
ICP formula entry.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|
| `soil_carbon_delta_t_ha` | `latest_soil_carbon_t_ha - baseline_soil_carbon_t_ha` | `t/ha` | `baseline present`, `latest present` | `regenerative_outcome_summary`, `soil_carbon_measurement`, `soil_sample` |
| `species_diversity_delta` | `latest_species_count - baseline_species_count or latest_shannon - baseline_shannon` | `delta` | `baseline present`, `latest present` | `regenerative_outcome_summary`, `species_observation` |
| `land_productivity_usd_ha` | `total_revenue_usd / area_ha` | `USD/ha` | `value >= 0` | `revenue_event`, `location` |
| `ipm_compliance_score` | `scoring(scouting_frequency, threshold_adherence, intervention_ladder, record_keeping)` | `score` | `0 <= value <= 100` | `pest_scouting_record`, `pest_action_threshold`, `pest_intervention` |

Seed and schema facts:

- `soil_carbon_delta_t_ha` and `species_diversity_delta` seed `version = 1`,
  `active = TRUE`, quarterly frequency, data type `numeric`, owner `Impact
  Guild`, report usage `regenerative_outcomes`/`green_paper` (and
  `climate_impact` / `ebf_scorecard`), and deprecation policy "Supersede
  through metric_version before changing public interpretation." Their seed
  inclusion/exclusion rules require reviewed or governed baseline/latest
  observations and carbon-credit evidence Level 6 where applicable.
- `regenerative_outcome_summary` stores precomputed nullable
  `species_diversity_delta NUMERIC(10,4)` and
  `soil_carbon_delta_t_ha NUMERIC(12,4)` with no check constraints or generated
  expressions; it has no Shannon columns. `species_observation` has no Shannon
  columns, and the seed formula names two alternatives (species count or
  Shannon difference). `soil_carbon_delta_t_ha` overlaps the already
  implemented `soil_carbon_delta` (000; unit `tonnes_per_ha`, scale 4);
  `species_diversity_delta` overlaps `biodiversity_delta` (000; now implemented
  as signed `count` difference scale 0).
- `land_productivity_usd_ha` and `ipm_compliance_score` are class C2
  definitions with `version = 1`, `active = TRUE`, seed unit and validation
  tests as listed but missing description/inclusion/exclusion/owner/report
  usage/deprecation fields in the seed. `revenue_event` stores `amount`,
  `currency`, `exchange_rate`, `amount_usd` and workflow status; currency
  aggregation and period rules are source-assembly inputs.
  `pest_management.py::compute_ipm_compliance_score` computes four 0-100
  sub-scores (scouting schedule compliance, threshold adherence, intervention
  ladder, record completeness) with legacy defaults/clamps and equal 25%
  weights, rounds overall to 1 decimal, and defaults to a 90-day period; it is
  a legacy fact, not a confirmed canonical sub-score rule.
- No per-formula ICP scale, rounding mode, period, evidence, consent,
  verification, publication or retention metadata is recorded beyond the
  confirmed owner decisions below. No legacy calculator module maps these four
  keys in the manifest.

## Owner decisions recorded 23 Dec 2026

- **Family scope:** owner selected all four keys for implementation in a
  separate focused PR using existing `MetricUnit::TonnesPerHectare`,
  `MetricUnit::UsdPerHectare` and `MetricUnit::Score0To100`, and adding
  `MetricUnit::Delta` for `species_diversity_delta`.
- **`soil_carbon_delta_t_ha`:** reuse existing `MetricUnit::TonnesPerHectare`
  (code `tonnes_per_ha`, scale 4; seed records `t/ha`); signed i64
  `latest_soil_carbon_t_ha_scaled` and `baseline_soil_carbon_t_ha_scaled`
  exact `10^-4` t/ha; compute checked signed `latest - baseline`; negative and
  zero allowed; overflow rejects.
- **`species_diversity_delta`:** add new `MetricUnit::Delta` (code `delta`,
  scale 4); u64 `latest_species_count` and `baseline_species_count`; compute
  signed checked `(latest - baseline) * 10_000`; negative and zero allowed;
  overflow rejects; resolves the seed's count-or-Shannon alternative to count
  delta only (Shannon remains source/report metadata, no Shannon fields).
- **`land_productivity_usd_ha`:** reuse existing `MetricUnit::UsdPerHectare`
  (code `USD/hectare`, scale 2; semantic alias of seed `USD/ha`); u64
  `total_revenue_cents` and `total_area_hectares_scaled` exact `10^-4` ha;
  reject zero area; compute `revenue_cents * 10_000 / area_scaled` rounded
  half-even to scale 2; zero revenue allowed; overflow rejects.
- **`ipm_compliance_score`:** reuse existing `MetricUnit::Score0To100` (code
  `score`, scale 2); u64 `scouting_frequency_score_scaled`,
  `threshold_adherence_score_scaled`, `intervention_ladder_score_scaled` and
  `record_keeping_score_scaled` exact `10^-2` each in `0..100` (scaled
  `0..=10_000`); reject any component greater than 100; compute the
  equal-weight average of the four components rounded half-even to scale 2;
  zero allowed; overflow rejects; source assembly owns legacy sub-score
  rules/defaults/clamps/90-day period/evidence.
- **Source-record scope and gates:** formula-only caller-supplied aggregates;
  no new ICP core source records, schema changes, public service methods,
  import or reports; existing metric replay/conflict, independent human
  verification, self-verification denial, consent/public-summary publication,
  paging, cross-tenant isolation and retention gates apply unchanged. Reviewed
  / Level 6 filters, aggregation, status/period scope, revenue currency
  conversion, observation baseline/latest selection, evidence and report
  semantics remain source-assembly responsibilities. No legacy deletion and
  the Metrics domain is not retired.
- **Deferred keys:** the remaining 6 keys (`organic_readiness_score`,
  `wallet_retention`, `community_veto_enabled`,
  `pseudonymous_participation_enabled`, `landlord_dependency_risk_level` and
  `fossil_energy_displacement_estimate`) still need owner metadata or
  disposition.

## Formula implementation (23 Dec 2026)

- `kokonut-metric` closed registry adds `MetricUnit::Delta` (code `delta`,
  scale 4) plus four v1 `FormulaId`/`FORMULA_SPECS` entries:
  `SoilCarbonDeltaTHa` (reuse `TonnesPerHectare` scale 4 signed difference),
  `SpeciesDiversityDelta` (`delta` scale 4 signed count difference × 10000),
  `LandProductivityUsdHa` (reuse `UsdPerHectare` scale 2 half-even ratio) and
  `IpmComplianceScore` (reuse `Score0To100` scale 2 equal-weight average).
- `MetricInputPayload` adds four fixed-point aggregate inputs with
  area/component-bound/overflow rejection, canonical JSON keys and SHA-256
  input digests; no new public service method (226 core methods unchanged).
  Candid/meta and generated TypeScript bindings are synced.
- Python-reference differential fixture grows to 388 cases (15 batch-nineteen
  cases covering all four formulas); `cargo test --locked -p kokonut-metric`
  passes 39 unit + 1 differential test.
- Core PocketIC test
  `metric_batch_nineteen_matches_confirmed_metadata_and_public_gates` covers
  all four batch-nineteen formulas, replay/conflict, independent review,
  public gate, invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4425.0 KiB**
  (4,531,203 bytes; **695.0 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `3ac2bb64df5b51bf7f1a8f23590b1c7bdee8f56e1bd121d5d02fa222aa464e51`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut-metric --tests -- -D warnings`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p
  kokonut-metric` (39 unit + 1 differential), `python3 -m pytest
  tests/test_icp_contract.py tests/test_icp_metric_fixtures.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (226
  core service methods, batch-nineteen metric test passed, 167 upgrade tests
  passed (3 ignored)).

## Non-claims

- This owner-selected scope record does not implement code, schema, formulas,
  Candid/bindings, import, public report, retention policy, legacy deletion or
  domain retirement.
- No formula, unit conversion, unit scale, rounding, confidence/verification
  threshold, consent, period or threshold is inferred beyond the recorded
  owner decisions.
