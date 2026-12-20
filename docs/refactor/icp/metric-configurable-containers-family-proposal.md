# Configurable containers metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (19 Dec 2026); **both formulas are implemented in `kokonut-metric`, and the Metrics domain remains evidence-collection / owner decision pending.** This document records source facts, owner questions, confirmed decisions and implementation evidence for the focused OD-03 family.

Source references: `schemas/seeds/053_configurable_containers.sql`,
`schemas/postgres/053_configurable_containers.sql`,
`services/analytics/configurable_containers.py`,
`tests/test_configurable_containers.py`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the two seeded metrics in
`schemas/seeds/053_configurable_containers.sql`. Both are manifest class B
(source record present; owner metadata pending), `not_ported`, and have no
legacy `services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables | Seed frequency |
|---|---|---|---|---|---|
| `objective_completion_pct` | `avg(progress_pct) from objective where status in approved/in_progress` | percentage | `0 <= value <= 100` | `objective` | monthly |
| `needs_resolution_rate` | `count(resolved needs) / count(total needs) * 100` | percentage | `0 <= value <= 100` | `needs_assessment` | quarterly |

Seed-record facts across the two definitions:

- Both seed `version = 1`, `active = TRUE`, data type `numeric`, owner
  `Governance Guild`, and deprecation policy "Supersede through metric_version
  before changing public interpretation."
- Seed inclusion/exclusion rules:
  - `objective_completion_pct`: use approved or `in_progress` objectives with
    progress data; exclude objectives without `target_value`. Its description
    says "Average progress across all active objectives", although the schema
    status vocabulary has no `active` state.
  - `needs_resolution_rate`: use published needs assessments; exclude draft or
    rejected records. The schema has five lifecycle statuses
    (`draft/submitted/verified/published/rejected`), so the seed wording leaves
    `submitted` and `verified` unmentioned in the exclusion list.
- Neither definition records an ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, or
  evidence/consent/verification/publication/retention rules; those remain owner
  inputs.

## Legacy source/schema facts

- `schemas/postgres/053_configurable_containers.sql` defines:
  - `objective` with `target_value NUMERIC(15,4)`,
    `current_value NUMERIC(15,4)`, `unit`, `target_date`/`start_date`,
    owner/priority, hierarchy `parent_id`, and stored generated
    `progress_pct NUMERIC(5,2)`:
    `CASE WHEN target_value IS NOT NULL AND target_value > 0 AND current_value
    IS NOT NULL THEN LEAST(ROUND((current_value / target_value * 100)::numeric,
    2), 100) ELSE NULL END`. The generation cap is upper-only (100); it does
    not clamp negative progress. Status vocabulary is
    `proposed/approved/in_progress/achieved/deferred/cancelled/rejected`.
  - `needs_assessment` with `mitigation_status` vocabulary
    `identified/planned/in_progress/resolved/deferred/accepted` and separate
    lifecycle `status` vocabulary `draft/submitted/verified/published/rejected`.
    There is no `resolved` lifecycle status; "resolved needs" can only map to
    `mitigation_status = 'resolved'` in this schema unless the owner chooses
    another rule. Severity/urgency/category have bounded vocabularies;
    `assessment_date DATE NOT NULL`, optional `target_resolution_date`.
  - `v_public_objectives` returns objectives where the location is `active`,
    objective status is `approved/in_progress/achieved`, and a
    verified/published `farm_registry_record` exists. `v_public_needs_assessment`
    requires active location, needs lifecycle status `verified/published`, and
    a verified/published `farm_registry_record`. The public views therefore add
    both an `achieved` objective status and a `verified` source state beyond
    the seed expressions.
  - Other configurable-container tables (`farm_template`,
    `farm_specification`, `stakeholder_aspiration`) are outside this two-key
    candidate.
- `services/analytics/configurable_containers.py` is an ad-hoc analytics helper,
  not a manifest metric calculator:
  - `compute_objectives_progress(conn, location_id)` filters objective status
    `approved/in_progress/achieved` (includes `achieved`), reads stored
    `progress_pct`, computes `avg_progress_pct` over non-null progress values
    (null rows excluded from both numerator and denominator), divides by
    `max(non_null_count, 1)`, and returns `0.0` when no objective has progress;
    result is rounded to 2 decimals.
  - `compute_needs_assessment_summary(conn, location_id)` filters lifecycle
    status `verified/published` (not published-only) and location; counts
    `resolved_needs` as rows with `mitigation_status = 'resolved'`; all
    `verified/published` rows count in the denominator regardless of
    mitigation status; `resolution_rate_pct = round(resolved / total * 100, 2)`
    when `total > 0`, otherwise `0.0`.
  - The helpers filter by a caller-supplied `location_id` and do not apply the
    public-view location/farm-registry/achieved status or privacy gates.
- `tests/test_configurable_containers.py` asserts schema tables/views/constraints,
  generated `progress_pct`, seed key/pilot presence, and fixture behavior of the
  analytics helpers (including a 0% resolution fixture and a 42.08% average
  progress fixture); it does not assert formula value cases for the two seeded
  metrics as ICP formulas.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement both keys as one focused family, or
   split/defer `objective_completion_pct` because its input is a generated
   denominator-store field and its status set conflicts across seed, schema view
   and legacy helper?
2. **Exact formulas, versions and inputs:** confirm canonical expression,
   formula version, and source representation for each key. In particular:
   should `objective_completion_pct` average stored `objective.progress_pct`
   (schema-generated) or recompute from `current_value/target_value`; which
   objective statuses are included (`approved/in_progress` per seed in
   `approved/in_progress/achieved` per legacy/public view; whether `proposed`
   is excluded); and is `needs_resolution_rate`'s numerator
   `mitigation_status = 'resolved'` and denominator all qualifying assessment
   rows or only resolved/non-resolved subsets?
3. **Unit, scale and rounding:** the seed records `percentage` only; confirm
   0-100 percentage scale (not 0-1 fraction), rounding mode and decimal places
   (legacy uses 2), and whether the stored generated `progress_pct` 2-decimal
   value and 100 cap are canonical or whether a higher-precision unrounded input
   is averaged.
4. **Zero and edge behavior:** confirm handling for zero/no denominators
   (no qualifying objectives; zero total needs), null `target_value`,
   `target_value <= 0`, null `current_value`, negative `progress_pct` (the
   generated expression can produce a negative value, while seed validation is
   `0 <= value <= 100`), progress values above 100 (generated expression caps
   at 100), missing timestamps, and duplicate/rolled-up parent-child objectives.
   State explicitly whether empty populations reject as `InvalidInput`, return
   null, or return 0 as the legacy helpers do.
5. **Period, source and inclusion semantics:** confirm period start/end and
   aggregation for monthly/quarterly reporting, snapshot date versus period
   observation, lifecycle status filters (`published` versus legacy
   `verified/published`, and whether `achieved` objectives are included),
   location and `farm_registry_record` public-view gating, whether needs
   assessments are counted per row or per need/category, and how
   `target_date`/`assessment_date`/`target_resolution_date` interact with the
   period. No period or threshold is inferred here.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, independent verification, reject/rework,
   replay/conflict, paging, cross-tenant isolation, publication and retention
   for each key. Existing metric kernel gates are not assumed to define per-key
   metadata; source rows carry `source_raw` privacy metadata
   (`public_summary` in the pilot seed) and public views impose location and
   farm-registry gates.
7. **Source-record scope:** neither key has an ICP source record today; confirm
   whether bounded core source records are needed for inputs (and, if so, their
   minimal fields/bounds/authorization/privacy model) or whether formula ports
   should start with caller-supplied aggregate counts/progress only. No schema,
   bindings, storage layout, report or legacy deletion is proposed here.

## Owner decisions recorded 19 Dec 2026

- **Family scope:** owner selected both seeded keys (`objective_completion_pct`
  and `needs_resolution_rate`) for implementation in a separate focused PR; no
  key is deferred.
- **`objective_completion_pct`:** existing `percent` unit, scale 2 half-even;
  u64 `progress_pct_total_hundredths` and `objective_count` caller-supplied
  aggregate inputs; average stored/generated progress values where each
  objective progress is `0..100` in exact hundredths; reject zero objective
  count, total progress above `objective_count * 10000`, and overflow;
  result `0..100`; source assembly uses approved/in-progress objectives with
  progress data and excludes objectives without target values.
- **`needs_resolution_rate`:** existing `percent` unit, scale 2 half-even; u64
  `resolved_need_count` and `total_need_count`; compute
  `resolved_need_count / total_need_count * 100`; reject zero total, resolved
  greater than total, and overflow; result `0..100`.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  aggregates; no new ICP core source records, schema changes, public service
  methods, import or reports; seed inclusion/exclusion/status/period/evidence
  rules remain source-assembly responsibilities; existing metric
  replay/conflict, independent human verification, self-verification denial,
  consent/public-summary publication, paging, cross-tenant isolation and
  retention gates apply unchanged. No legacy deletion and the Metrics domain
  is not retired.

## Formula implementation (19 Dec 2026)

- `kokonut-metric` closed registry adds two v1 `FormulaId`/`FORMULA_SPECS`
  entries: `ObjectiveCompletionPct` (`objective_completion_pct`, percent scale
  2 half-even) and `NeedsResolutionRate` (`needs_resolution_rate`, percent
  scale 2 half-even) using existing `MetricUnit::Percent`.
- `MetricInputPayload` adds `ObjectiveCompletion(ProgressPctTotalHundredths,
  ObjectiveCount)` and `NeedsResolution(ResolvedNeedCount, TotalNeedCount)`
  fixed-point aggregate inputs with zero/above-total/overflow rejection and
  canonical JSON input keys/digests; no new public service method is added
  (218 core methods unchanged). Candid/meta and generated TypeScript bindings
  are synced.
- Python-reference differential fixture grows to 125 cases (30 batch-one cases
  covering all ten batch-one formulas including 3 configurable-container
  cases); `cargo test --locked -p kokonut-metric` passes 21 unit + 1
  differential test.
- Core PocketIC test
  `metric_batch_one_matches_confirmed_metadata_and_public_gates` covers both
  configurable-container formulas, replay, independent review, public gate,
  invalid inputs and upgrade persistence.

- Budget: manifest-equivalent `kokonut_core` Wasm is **3776.5 KiB**
  (3,867,114 bytes; **319.5 KiB** headroom under the unchanged 4096 KiB
  budget), SHA-256
  `ed66bf6913c19db55f61888d5262f2ce848b6e367934aaf508e67e0b93df4399`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut-metric`
  (21 unit + 1 differential), `python3 -m pytest tests/test_icp_metric_fixtures.py
  tests/test_icp_contract.py tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck` and `npm test` (262 passed), retirement evidence/fixture
  checks, `scripts/check-tracked-secrets.sh`, `git diff --check`, and full
  `./scripts/ci-icp-pocket-ic.sh` exit 0 with all eight manifest/contract
  artifacts valid, **218 core service methods** and **149 upgrade tests passed
  (3 ignored)**.

## Non-claims

- This formula implementation does not add source records, schema, import,
  public report, retention policy, legacy deletion or domain retirement.
- No formula, unit scale, rounding, confidence/verification threshold, consent,
  period or threshold is inferred.
