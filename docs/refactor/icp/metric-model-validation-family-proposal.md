# Model validation metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (19 Dec 2026); **both formulas
selected, metadata confirmed and implemented in `kokonut-metric`, and the
Metrics domain remains evidence-collection / owner decision pending.** This
document records source facts, owner questions, confirmed decisions and
implementation evidence for the focused OD-03 family after the implemented
flow, bio-factory and financial-resilience families.

Source references: `schemas/seeds/049_model_validation.sql`,
`schemas/postgres/049_model_validation.sql`,
`services/trends/accuracy.py`,
`services/predictions/service.py`,
`services/export/reports/operations.py`,
`tests/test_ecological_modeling_v2.py`,
`tests/test_trend_forecasting.py`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the two seeded metrics in
`schemas/seeds/049_model_validation.sql`. Both are manifest class B (source
record present; owner metadata pending), `not_ported`, and have no legacy
`services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source table |
|---|---|---|---|---|
| `forecast_mae` | `avg(absolute_error) from prediction_accuracy_record where status in verified/published` | `unit_of_metric` | `value >= 0` | `prediction_accuracy_record` |
| `forecast_accuracy_pct` | `100 - avg(percentage_error) from prediction_accuracy_record where metric_name = yield and status in verified/published` | percentage | `0 <= value <= 100` | `prediction_accuracy_record` |

Seed-record facts:

- Both seed `version = 1`, `active = TRUE`, owner `Ecology Guild`, data type
  `numeric`, update frequency quarterly, and deprecation policy "Supersede
  through metric_version before changing public interpretation."
- Seed inclusion/exclusion rules:
  - `forecast_mae`: use published prediction accuracy records with actual
    values; exclude records without `actual_value`;
  - `forecast_accuracy_pct`: use published yield prediction accuracy records;
    exclude records without `percentage_error`.
- Seed report usage: `model_validation`, `green_paper`.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, evidence/consent/verification/
  publication/retention rules are recorded in the seed; those remain owner
  inputs.

## Legacy source/schema facts

- `schemas/postgres/049_model_validation.sql` defines
  `prediction_accuracy_record` with `location_id`, `zone_id`, `model_type`
  vocabulary (yield_prediction, pest_dynamics, carbon_projection, etc.),
  prediction/actual dates, `predicted_value`, `actual_value`,
  `absolute_error`, `squared_error`, `percentage_error`, stored `mae`,
  `rmse`, `mape`, `r_squared`, `sample_size`, `metric_name`, `unit`,
  status vocabulary `draft/submitted/verified/published/rejected`, and source
  fields. The public view `v_public_prediction_accuracy` joins active
  locations, filters record status to verified/published and requires a
  verified/published `farm_registry_record`. The sibling
  `feature_importance_record` table is not a metric input for these two keys.
- `services/trends/accuracy.py` contains legacy `ForecastAccuracy` helpers
  for MAE/MAPE/RMSE/bias over predicted/actual lists (empty/mismatched lists
  return zero; MAPE uses `abs((actual - predicted) / actual) * 100` with
  `abs(actual) > 1e-10`), and `services/predictions/service.py` computes
  mae/mape-like metrics from a separate `prediction_evaluation` record with
  calibration policies. Neither is the seeded
  `prediction_accuracy_record` formula, and neither is assumed canonical.
- `services/export/reports/operations.py::generate_model_validation` reads
  `v_public_prediction_accuracy` and currently computes report-level
  `avg_mape` from the stored `mape` column (defaulting missing values to 0)
  and `overall_accuracy = 100 - avg_mape`, rounded to 2 decimals. That report
  differs from the seed's `percentage_error`/yield filter wording and is not
  assumed canonical for ICP.
- `tests/test_ecological_modeling_v2.py` asserts schema/seed presence and a
  report projection fixture (including `avg_mape_pct = 11.11` and
  `overall_accuracy_pct = 88.89`); `tests/test_trend_forecasting.py` covers
  legacy trend accuracy helpers. Neither defines canonical ICP formula values
  for these two metrics.

## Candidate scope questions (owner confirmation required)

1. **Family scope:** implement both keys together, or split/defer one if its
   source-field semantics need separate owner agreement?
2. **Exact formulas and versions:** confirm canonical expressions, versions and
   input representation for both keys:
   - for `forecast_mae`, whether to average stored `absolute_error` or compute
     `abs(actual_value - predicted_value)` per record, and whether the input is
     a caller-supplied aggregate or per-record values;
   - for `forecast_accuracy_pct`, the exact `metric_name` filter matching
     "yield" (seed examples include `lettuce_yield_kg`, while other rows use
     different metric names), whether to average `percentage_error` or stored
     `mape`, and whether the formula supports `metric_name` filtering in the
     kernel input.
3. **Unit, scale and rounding:** `forecast_mae` uses seed unit
   `unit_of_metric`, which can vary by forecast metric (`kg`,
   `percentage`, `tonnes_per_hectare`, etc.); confirm how mixed or unknown
   units are represented/handled and confirm percentage scale/rounding and MAE
   scale/rounding.
4. **Zero and edge behavior:** confirm handling for zero/empty record sets,
   missing actual/percentage_error values, negative errors (if any), values
   outside `0..100` for accuracy, and overflow; state explicitly whether
   empty populations return null or reject.
5. **Period, source and inclusion semantics:** confirm period start/end,
   aggregation, verified/published status and farm-registry/public-view gates,
   whether the report's missing-value-to-zero behavior is excluded, and how
   existing metric period/evidence fields map to these rules.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, independent verification, reject/rework,
   replay/conflict, paging, cross-tenant isolation, publication and retention
   for both keys; existing metric kernel gates are not assumed to define
   per-key metadata.
7. **Source-record scope:** neither key has an ICP source record today; confirm
   whether bounded core source records are needed for inputs (and, if so,
   their minimal fields/bounds/authorization) or whether formula ports should
   start with caller-supplied aggregate values/counts only. No schema,
   bindings, storage layout, report or legacy deletion is proposed here.

## Owner decisions recorded 19 Dec 2026

- **Family scope:** owner selected both seeded keys (`forecast_mae` and
  `forecast_accuracy_pct`) for implementation in a separate focused PR.
- **`forecast_mae`:** add generic `MetricUnit::UnitOfMetric` matching the
  legacy `unit_of_metric` unit; scale 4, half-even rounding; u64
  `absolute_error_total_scaled` (sum of stored `absolute_error` in `10^-4`
  metric units) and `sample_count` inputs; reject zero sample count and
  overflow; caller supplies verified/published records with `actual_value`.
- **`forecast_accuracy_pct`:** percent unit, scale 2, half-even rounding; u64
  `percentage_error_total_scaled` (sum of stored `percentage_error` in `10^-4`
  percent units, caller filtered to yield `metric_name` and verified/published
  records with `percentage_error`) and `sample_count` inputs; reject zero
  sample count, average error above 100% (accuracy outside `0..100`) and
  overflow; caller excludes missing values.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  aggregates; no new core source records or public service methods are added;
  existing metric replay/conflict, independent human verification,
  consent/public-summary, paging, cross-tenant isolation, publication and
  retention gates apply unchanged. No other metric metadata is inferred.

## Formula implementation (19 Dec 2026)

- `kokonut-metric` closed registry adds `MetricUnit::UnitOfMetric` matching
  the legacy `unit_of_metric` unit and two v1 `FormulaId`/`FORMULA_SPECS`
  entries: `ForecastMae` (`forecast_mae`, unit_of_metric scale 4 half-even) and
  `ForecastAccuracyPct` (`forecast_accuracy_pct`, percent scale 2 half-even).
- `MetricInputPayload` adds `ForecastMae(ForecastMaeInput {
  absolute_error_total_scaled, sample_count })` and
  `ForecastAccuracy(ForecastAccuracyPctInput { percentage_error_total_scaled,
  sample_count })`; canonical JSON input keys and SHA-256 input digests,
  zero-sample/above-100%-average-error/overflow rejection and bounds reuse
  shared metric helpers. No new public service method is added (218 core
  methods unchanged).
- Candid (`kokonut_core.did`, `kokonut_core.meta.did`), generated TypeScript
  bindings and `icp-client` type exports are synced.
- Python-reference differential fixture grows to 57 cases (8 model-validation
  cases covering basic, multi-sample, half-even down/up, repeating and
  unit/scale cases); `cargo test --locked -p kokonut-metric` passes 18 unit + 1
  differential test and `python3 -m pytest tests/test_icp_metric_fixtures.py -q`
  passes.
- Core PocketIC test
  `model_validation_metrics_match_confirmed_metadata_and_public_gates` covers
  both formulas, unit_of_metric and percent units/scales, replay/conflict,
  zero-sample and above-100% rejection, self-verification denial, independent
  human verification, public verified+consent+summary gate and upgrade
  persistence (`list_metric_values` returns two values).
- Budget: manifest-equivalent `kokonut_core` Wasm is **3650.6 KiB**
  (3,738,247 bytes; **445.4 KiB** headroom under the unchanged 4096 KiB budget),
  SHA-256
  `676ee2021e4d963436602027dde773561a201ead91e8a3ed92970a5dc4bac65a`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p kokonut_core
  --tests -- -D warnings`, `cargo test --locked -p kokonut-metric` (18 unit + 1
  differential), `python3 -m pytest tests/test_icp_metric_fixtures.py
  tests/test_icp_contract.py tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q`, frontend `npm run typecheck`
  and `npm test` (247 passed), `git diff --check`,
  `scripts/check-tracked-secrets.sh`, and full `./scripts/ci-icp-pocket-ic.sh`
  exit 0 with all eight manifest/contract artifacts valid, **218 core service
  methods**, and the full Rust/PocketIC suite including
  `model_validation_metrics_match_confirmed_metadata_and_public_gates` and
  **146 upgrade tests passed (3 ignored)**.

## Non-claims

- This proposal does not select the family, confirm metadata, implement code,
  schema, formulas, Candid/bindings, import, public report, retention policy,
  legacy deletion or domain retirement.
- No formula, unit scale, rounding, confidence/verification threshold, consent,
  period or threshold is inferred.
