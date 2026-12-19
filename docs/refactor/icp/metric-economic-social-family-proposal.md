# Economic and social enhancement metric family scope proposal (OD-03)

**Status:** owner-selected documentation-only scope record (19 Dec 2026);
**both formulas selected and metadata confirmed, no formula is implemented
yet, and the Metrics domain remains evidence-collection / owner decision
pending.** This document records source facts, owner questions and confirmed
decisions for the next focused OD-03 family after the implemented flow,
bio-factory, financial-resilience, model-validation and open-source capitalist
scaling families.

Source references: `schemas/seeds/048_economic_social_enhancement.sql`,
`schemas/postgres/048_economic_social_enhancement.sql`,
`services/analytics/economic_performance.py`,
`services/analytics/true_cost_accounting.py`,
`tests/test_ecological_modeling_v2.py`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the two seeded metrics in
`schemas/seeds/048_economic_social_enhancement.sql`. Both are manifest class B
(source record present; owner metadata pending), `not_ported`, and have no
legacy `services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|
| `training_improvement_pct` | `avg(post_score - pre_score) / avg(pre_score) * 100 from training_session where pre_score > 0` | percentage | `value >= -100`, `value <= 500` | `training_session` |
| `revenue_per_acre_usd` | `sum(revenue_event.amount_usd) / sum(cycle.area_planted) where area_unit = hectares` | `usd_per_acre` | `value >= 0` | `revenue_event`, `crop_cycle` |

Seed-record facts:

- Both seed `version = 1`, `active = TRUE`, data type `numeric`, update
  frequency quarterly, and deprecation policy "Supersede through metric_version
  before changing public interpretation."
- `training_improvement_pct` is owned by `Wellbeing Guild`; report usage
  `training_impact`, `green_paper`. Inclusion: use published training sessions
  with both pre and post scores. Exclusion: exclude sessions without pre/post
  score pairs.
- `revenue_per_acre_usd` is owned by `Finance Guild`; report usage
  `economic_performance`, `green_paper`. Inclusion: use verified revenue events
  with `area_planted` data. Exclusion: exclude revenue events without area
  linkage.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, evidence/consent/verification/
  publication/retention rules are recorded in the seed; those remain owner
  inputs.

## Legacy source/schema facts

- `schemas/postgres/048_economic_social_enhancement.sql` defines:
  - `training_session` with participant/role, session date/topic/type,
    `duration_hours NUMERIC(6,2)`, `pre_score NUMERIC(5,2)`,
    `post_score NUMERIC(5,2)`, `improvement_pct NUMERIC(5,2)`, status
    vocabulary `draft/submitted/verified/published/rejected`, and source
    fields; public view `v_public_training_impact` joins active locations,
    filters session status to verified/published and requires a
    verified/published `farm_registry_record`.
  - `revenue_stream_contribution` with period, stream category,
    `gross_revenue`, costs, net contribution and contribution percentage;
    public view `v_public_revenue_streams` filters active locations,
    verified/published status and a verified/published farm registry record.
    The seed metric formula instead references `revenue_event` and
    `crop_cycle` (defined in other schemas); neither is a source table for this
    candidate's metric rows beyond the schema's stated source rule.
- `services/analytics/economic_performance.py` has legacy calculators:
  - `compute_revenue_per_acre` selects eligible crop cycles and
    verified/published revenue and expense events, converts hectares using the
    hard-coded factor `area * 2.47105` when `area_unit == 'hectares'` (otherwise
    treats the value as acres), divides revenue by area with a zero-area
    fallback of 0, and rounds to 2 decimals. This differs from the seed's
    `sum(revenue_event.amount_usd) / sum(cycle.area_planted)` with
    `area_unit = hectares`; the owner must decide which representation is
    canonical and whether any unit conversion is permitted.
  - `compute_training_impact` reads verified/published `training_session` rows
    and averages stored `improvement_pct` values (weighted by session count in
    its summary) rather than computing the seed's
    `avg(post_score - pre_score) / avg(pre_score) * 100`. The legacy behavior
    is not assumed canonical.
- `services/analytics/true_cost_accounting.py::compute_human_capital_score`
  averages stored `improvement_pct` over published training sessions for a
  composite score; this is a legacy helper, not a canonical metric formula.
- `tests/test_ecological_modeling_v2.py` asserts the schema/seed/dashboard
  existence and mock analytics behavior (for example revenue per acre and
  training fixture output); it does not assert canonical ICP formula values for
  these two metrics.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement both keys together, or split/defer one
   if its source/unit semantics need separate agreement?
2. **Exact formulas and versions:** confirm canonical expressions, versions and
   input representation:
   - for `training_improvement_pct`, whether the seed means
     `avg(post_score - pre_score) / avg(pre_score) * 100` over sessions with
     `pre_score > 0` or an average of per-session percentage improvements, and
     whether inputs are caller-supplied score sums/counts or paired values;
   - for `revenue_per_acre_usd`, confirm the revenue numerator, crop-cycle
     denominator, whether aggregation is across cycles or per cycle, and
     whether the formula truly divides by hectares without conversion (noting
     the legacy hectares-to-acres factor `2.47105`).
3. **Unit, scale and rounding:** confirm percentage scale/rounding for
   `training_improvement_pct` (including negative/above-500 behavior),
   `usd_per_acre` scale/rounding and USD amount/cents/area input
   representation for `revenue_per_acre_usd`; no conversion/rounding is
   inferred.
4. **Zero and edge behavior:** confirm handling for `pre_score = 0` or missing
   pre/post scores, zero/non-positive `area_planted`, missing cycle link,
   mixed area units, negative scores/revenue, and overflow; state explicitly
   whether invalid populations reject as `InvalidInput` or return null.
5. **Period, source and inclusion semantics:** confirm period start/end,
   verified/published status and farm-registry/public-view gates, eligible
   cycle statuses, session/topic grouping, currency handling and how existing
   metric period/evidence fields map to these rules. No period or conversion
   is inferred.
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

- **Family scope:** owner selected both seeded keys
  (`training_improvement_pct` and `revenue_per_acre_usd`) for implementation
  in a separate focused PR; no key is deferred.
- **`training_improvement_pct`:** existing `percent` unit, scale 2,
  half-even rounding; u64 `pre_score_total_hundredths` and signed i64
  `post_score_total_hundredths` aggregate inputs over the same eligible
  published training-session population with both scores and `pre_score > 0`;
  compute `(post_score_total - pre_score_total) / pre_score_total * 100`
  (equivalent to the seed `avg(post-pre) / avg(pre)` because the shared
  session count cancels); reject zero pre-score total, reject results outside
  `-100..500` inclusive, and reject overflow; signed post-score totals are
  permitted only when the result stays in range.
- **`revenue_per_acre_usd`:** add new `MetricUnit::UsdPerAcre` matching the
  legacy unit `usd_per_acre`; scale 2, half-even rounding; u64
  `total_revenue_cents` and u64 `total_area_hectares_scaled` (exact
  `10^-4` hectares) inputs; compute
  `total_revenue_cents * 1_000_000_000 / (total_area_hectares_scaled * 247105)`
  using the legacy exact factor `2.47105` (247105/100000) to convert
  hectares to acres and produce USD per acre; reject zero area and overflow; no
  other conversion or currency conversion; negative revenue cannot occur
  because revenue cents are u64.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  aggregates; no new ICP core source records, schema changes, public service
  methods, import or reports are added; seed inclusion/exclusion/source-table/
  period/evidence rules and validation facts (published training sessions with
  pre/post scores and `pre_score > 0`; verified revenue events with area
  linkage and `area_unit = hectares`; USD `amount_usd`; quarterly) remain
  source-assembly eligibility checks rather than kernel inputs; existing metric
  replay/conflict, independent human verification, self-verification denial,
  consent/public-summary publication, paging, cross-tenant isolation and
  retention gates apply unchanged. No legacy code, data or reports are deleted,
  and the Metrics domain is not retired.

## Formula implementation (19 Dec 2026)

- `kokonut-metric` closed registry adds `MetricUnit::UsdPerAcre`
  (`usd_per_acre`) and two v1 `FormulaId`/`FORMULA_SPECS` entries:
  `TrainingImprovementPct` (`training_improvement_pct`, percent scale 2
  half-even with signed result range `-100..500`) and `RevenuePerAcreUsd`
  (`revenue_per_acre_usd`, usd_per_acre scale 2 half-even).
- `MetricInputPayload` adds
  `TrainingImprovement(TrainingImprovementPctInput { pre_score_total_hundredths, post_score_total_hundredths })`
  and
  `RevenuePerAcre(RevenuePerAcreUsdInput { total_revenue_cents, total_area_hectares_scaled })`;
  canonical JSON input keys and SHA-256 input digests, zero pre-score/area
  rejection, signed range rejection for training improvement, exact rational
  `2.47105` hectares-to-acres conversion and overflow rejection reuse shared
  metric helpers. No new public service method is added (218 core methods
  unchanged).
- Candid (`kokonut_core.did`, `kokonut_core.meta.did`), generated TypeScript
  bindings and `icp-client` type exports are synced.
- Python-reference differential fixture grows to 95 cases (13 economic and
  social enhancement cases covering both formulas, negative results, bounds,
  half-even down/up, repeating values and unit/scale cases);
  `cargo test --locked -p kokonut-metric` passes 20 unit + 1 differential test
  and `python3 -m pytest tests/test_icp_metric_fixtures.py -q` passes.
- Core PocketIC test
  `economic_social_enhancement_metrics_match_confirmed_metadata_and_public_gates`
  covers both formulas, percent and usd_per_acre units/scales, replay/conflict,
  zero-pre-score, out-of-range and zero-area rejection, self-verification
  denial, independent human verification, public verified+consent+summary gate
  and upgrade persistence (`list_metric_values` returns two values).
- Budget: manifest-equivalent `kokonut_core` Wasm is **3719.0 KiB**
  (3,808,254 bytes; **377.0 KiB** headroom under the unchanged 4096 KiB
  budget), SHA-256
  `8ac94f4df98f609e452555ae2157794268e94f833bfe974db93eb04de3410519`.
- Verification: `cargo fmt --all --check`,
  `cargo clippy --locked -p kokonut_core --tests -- -D warnings`,
  `cargo test --locked -p kokonut-metric` (20 unit + 1 differential), Python
  `tests/test_icp_metric_fixtures.py`, `tests/test_icp_contract.py`,
  `tests/test_icp_retirement_evidence.py` and
  `tests/test_icp_candidate_check_mapping.py` (27 passed), frontend
  `npm run typecheck` and `npm test` (247 passed),
  `python3 scripts/check_icp_retirement_evidence.py --require-all`,
  `python3 scripts/icp_retirement_fixtures.py --check`,
  `python3 scripts/icp_candid_metadata.py --check`,
  `python3 scripts/generate_icp_metric_fixtures.py --check`,
  `git diff --check`, `scripts/check-tracked-secrets.sh`, and full
  `./scripts/ci-icp-pocket-ic.sh` exit 0 with all eight manifest/contract
  artifacts valid, **218 core service methods**, and **148 upgrade tests
  passed (3 ignored)**.

## Non-claims

- This owner-selected scope record does not implement code, schema, formulas,
  Candid/bindings, import, public report, retention policy, legacy deletion or
  domain retirement.
- No formula, unit conversion, unit scale, rounding, confidence/verification
  threshold, consent, period or threshold is inferred beyond the recorded
  owner decisions.
