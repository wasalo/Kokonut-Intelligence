# Remaining gaps metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (21 Dec 2026); **six remaining gaps
formulas are implemented in `kokonut-metric`, and the Metrics domain remains
evidence-collection / owner decision pending.** This document records source
facts, owner questions, confirmed decisions, implementation evidence and
non-claims for the six seeded `050_remaining_gaps.sql` metrics.

Source references: `schemas/seeds/050_remaining_gaps.sql`,
`schemas/postgres/050_remaining_gaps.sql`,
`services/analytics/livestock_feed.py`,
`services/analytics/reward_calibration.py`,
`services/analytics/ecological_modeling_v2.py`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the six seeded metrics in
`schemas/seeds/050_remaining_gaps.sql`. All six are manifest class B (source
record present; owner metadata pending), `not_ported`, and have no legacy
`services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|
| `leaf_litter_rate_kg_per_day` | `avg(litter_rate_kg_per_day) from leaf_litter_measurement where status in verified/published` | `kg_per_day` | `value >= 0` | `leaf_litter_measurement` |
| `feed_conversion_ratio` | `sum(feed_kg) / sum(weight_gain_kg) from feed_intake_record` | `ratio` | `value > 0` | `feed_intake_record`, `livestock_group` |
| `decomposition_rate_pct_per_day` | `avg(mass_loss_pct / deployment_days) from decomposition_measurement where status in verified/published` | `percentage_per_day` | `0 <= value <= 100` | `decomposition_measurement` |
| `predation_rate_per_day` | `sum(predation_count) / count(distinct observation_date) from pest_observation where status in verified/published` | `events_per_day` | `value >= 0` | `pest_observation` |
| `token_rewards_per_epoch` | `sum(token_amount) from token_reward_distribution where status in verified/published` | `token_amount` | `value >= 0` | `token_reward_distribution` |
| `reward_calibration_score` | `calibration_score from reward_calibration_model where status in verified/published` | `score_0_1` | `0 <= value <= 1` | `reward_calibration_model` |

Seed-record facts:

- All six seed `version = 1`, `active = TRUE`, and deprecation policy
  "Supersede through metric_version before changing public interpretation."
- Owners: `Ecology Guild` for `leaf_litter_rate_kg_per_day`,
  `feed_conversion_ratio`, `decomposition_rate_pct_per_day` and
  `predation_rate_per_day`; `Governance Guild` for
  `token_rewards_per_epoch` and `reward_calibration_score`.
- Update frequencies: monthly for `leaf_litter_rate_kg_per_day`,
  `feed_conversion_ratio`, `decomposition_rate_pct_per_day`,
  `predation_rate_per_day` and `token_rewards_per_epoch`; quarterly for
  `reward_calibration_score`.
- Report usage: `ecological_modeling` plus `nutrient_cycling` for leaf litter
  and decomposition, `livestock_management` for feed conversion,
  `pest_management` for predation, `token_rewards`/`governance` for token
  rewards, and `reward_calibration`/`governance` for reward calibration.
- Inclusion/exclusion rules in the seed:
  - `leaf_litter_rate_kg_per_day`: use published leaf litter measurements with
    valid `litter_rate_kg_per_day`; exclude records without it.
  - `feed_conversion_ratio`: use published feed intake records linked to
    active livestock groups; exclude records without weight gain data.
  - `decomposition_rate_pct_per_day`: use published decomposition
    measurements with retrieval data; exclude records without `retrieval_date`
    or `final_dry_weight_g`.
  - `predation_rate_per_day`: use published pest observations with
    `predation_count` data; exclude records without `predation_count`.
  - `token_rewards_per_epoch`: use published token reward distribution
    records; exclude draft or rejected records.
  - `reward_calibration_score`: use published reward calibration model runs;
    exclude records without `calibration_score`.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, evidence/consent/verification/
  publication/retention rules are recorded in the seed; those remain owner
  inputs.

## Legacy source/schema facts

- `schemas/postgres/050_remaining_gaps.sql` defines:
  - `leaf_litter_measurement` with `measurement_date`, `litter_trap_id`,
    `fresh_weight_g`, `dry_weight_g`, `area_m2`,
    `litter_rate_kg_per_day NUMERIC(8,4)`, `species_source`,
    `decomposition_stage`, `status` constrained to
    `draft/submitted/verified/published/rejected`, and public view
    `v_public_leaf_litter_measurements` gated on active location, status
    `verified`/`published`, and an existing `verified`/`published` farm
    registry record.
  - `livestock_group` with `species`, `animal_count`, `average_weight_kg`,
    `feed_type`, status constrained to
    `active/inactive/sold/deceased/transferred`, and `feed_intake_record` with
    `record_date`, `feed_type`, `quantity_kg NUMERIC(10,3)`,
    `per_animal_kg`, and status constrained to
    `draft/submitted/verified/published/rejected`. `feed_intake_record` has
    no `weight_gain_kg` column (the seed formula references it).
  - `decomposition_measurement` with `initial_dry_weight_g NOT NULL`,
    `final_dry_weight_g`, `deployment_date`, `retrieval_date`, generated
    columns `deployment_days` (`retrieval_date - deployment_date`),
    `decomposition_rate_kg_per_day`, and `mass_loss_pct`
    (`((initial - final) / initial) * 100`), status constrained to
    `draft/submitted/verified/published/rejected`; there is no constraint
    preventing `final_dry_weight_g > initial_dry_weight_g` or
    `deployment_days <= 0`.
  - `token_reward_distribution` with `reward_type`, `token_type`,
    `token_amount NUMERIC(18,8) NOT NULL`, `usd_value`, `distribution_date`,
    `epoch VARCHAR(100)`, `linked_metric_key`, `linked_metric_value`,
    `is_onchain`, status constrained to `draft/submitted/verified/published/
    rejected`, and no uniqueness constraint on `epoch`.
  - `reward_calibration_model` with `model_name`, `model_type` constrained to
    `linear_weighted/threshold_based/proportional/custom`, `run_date`,
    `input_metrics`/`output_weights` JSONB, `calibration_score NUMERIC(6,4)`
    (no `0..1` constraint), `confidence_level NUMERIC(5,2)` constrained to
    `0..100`, status constrained to `draft/submitted/verified/published/
    rejected`.
  - The schema also extends `pest_observation` with `predation_count INTEGER`
    and `predation_rate_per_day NUMERIC(8,4)`.
  - Public views `v_public_livestock_feed_intake`,
    `v_public_decomposition_measurements`,
    `v_public_token_reward_distribution` and `v_public_reward_calibration`
    require an active location, record status `verified`/`published`, and an
    existing `verified`/`published` `farm_registry_record`.
- Pilot seed facts: the seed inserts three `published` leaf-litter
  measurements, one active livestock group, two `published` feed-intake
  records (90 kg and 85 kg), two `published` decomposition measurements
  (146-day deployments; notes cite 64% and 70.7% mass loss), three `published`
  token reward distributions, and one `published` reward calibration model
  run; it also updates two `pest_observation` rows with predation count/rate
  values.
- `services/analytics/livestock_feed.py` helper facts:
  - `compute_feed_conversion_ratio` filters feed records to status
    `verified`/`published` and active livestock groups, returns per-group
    feed totals, feeding days, average per-animal feed and daily totals; it
    does not compute a feed per weight-gain ratio and does not read
    `weight_gain_kg` (the column is absent from the schema).
  - `compute_feed_intake_summary` aggregates feed quantities and
    per-animal consumption per group.
- `services/analytics/reward_calibration.py` helper facts:
  - `compute_reward_calibration` filters `token_reward_distribution` to status
    `verified`/`published` and aggregates by reward type, token type, linked
    metric and distribution method (not by `epoch`), returning total tokens
    (8 decimals) and USD; it does not produce a per-epoch total.
  - `compute_reward_calibration_model` reads status `verified`/`published`
    model runs ordered by `run_date DESC`, returns the latest stored
    `calibration_score` rounded to 4 decimals, and uses `0` when the stored
    score is null; the seed excludes records without `calibration_score` and
    does not state a latest-run selection rule.
  - `compute_reward_metric_correlation` computes SQL `CORR` between linked
    metric value and token amount with `HAVING COUNT(*) >= 2`;
    `detect_overjustification_risk` is an advisory helper using a `0.8`
    correlation threshold (not named `compute_*`/`calculate_*`).
- The manifest's `ad_hoc_compute_helpers` list includes
  `compute_feed_intake_summary`, `compute_feed_conversion_ratio`,
  `compute_reward_calibration`, `compute_reward_metric_correlation` and
  `compute_reward_calibration_model`; it lists no `compute_*`/`calculate_*`
  helper for leaf litter, decomposition rate, predation rate or per-epoch
  token rewards. None is mapped as a canonical calculator.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement all six keys together, or split the
   ecological subfamily (leaf litter, feed conversion, decomposition,
   predation), token-reward subfamily (`token_rewards_per_epoch`), and
   `reward_calibration_score` if their inputs and owners need separate
   agreement?
2. **Exact formulas and versions:** confirm canonical expressions, versions
   and input representation:
   - for `leaf_litter_rate_kg_per_day`, whether the mean is over records,
     traps, plots or periods, and whether the stored rate or raw
     weights/area/period should be the input;
   - for `feed_conversion_ratio`, the source of `feed_kg` and
     `weight_gain_kg` (the schema has no weight-gain column), the populations
     and period linkage, and whether the result is overall or per group;
   - for `decomposition_rate_pct_per_day`, whether it is the mean of
     per-record `mass_loss_pct / deployment_days` or pooled mass loss over
     pooled days, and how `deployment_days` is defined;
   - for `predation_rate_per_day`, whether the denominator is distinct
     observation dates across the location/plot/pest population and whether
     zero/blank predation counts are excluded;
   - for `token_rewards_per_epoch`, how an epoch is defined and selected
     (`epoch`, date range, or input), whether multiple token types are summed
     or separated, and whether the formula groups by epoch;
   - for `reward_calibration_score`, whether one latest run is selected,
     which run/date/model ordering applies, and whether the stored score is
     used directly.
3. **Unit, scale and rounding:** the seed records unit only; confirm scales
   and rounding modes for `kg_per_day`, `ratio`, `percentage_per_day`,
   `events_per_day`, `token_amount` (including token decimals/type) and
   `score_0_1`, plus validation bounds for fields not constrained in schema
   (`calibration_score`, `predation_rate_per_day`, decomposition values).
4. **Zero and edge behavior:** confirm handling for empty populations, zero
   `weight_gain_kg`, `deployment_days <= 0`, `final_dry_weight_g >
   initial_dry_weight_g` (negative mass loss), zero distinct observation
   dates, null/blank values, non-positive `token_amount` or
   `calibration_score`, and overflow; state explicitly whether invalid
   populations reject as `InvalidInput` or return null.
5. **Period, source and inclusion semantics:** confirm period start/end,
   location/plot/group/epoch grouping, record status filters
   (`verified`/`published` versus `published`), active livestock group
   semantics, decomposition retrieval-data eligibility, follow-up date/epoch
   handling and how existing metric period/evidence fields map to these rules.
   No period or threshold is inferred.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, independent verification, reject/rework,
   replay/conflict, paging, cross-tenant isolation, publication and retention
   for each key; existing metric kernel gates are not assumed to define
   per-key metadata.
7. **Source-record scope:** none of the six keys has an ICP source record
   today; confirm whether bounded core source records are needed for inputs
   (and, if so, their minimal fields/bounds/authorization) or whether formula
   ports should start with caller-supplied aggregate values/counts only. No
   schema, bindings, storage layout, report or legacy deletion is proposed
   here.

## Owner decisions recorded 21 Dec 2026

- **Family scope:** owner selected all six keys (`leaf_litter_rate_kg_per_day`,
  `feed_conversion_ratio`, `decomposition_rate_pct_per_day`,
  `predation_rate_per_day`, `token_rewards_per_epoch`,
  `reward_calibration_score`) for implementation in a separate focused PR.
- **`leaf_litter_rate_kg_per_day`:** add new `MetricUnit::KilogramsPerDay`
  matching legacy unit `kg_per_day`; v1 active scale 4 half-even; u64
  `total_litter_rate_kg_per_day_scaled` (sum of stored per-record rates at
  exact `10^-4` kg/day) and `measurement_count`; compute the rounded mean;
  reject zero count or overflow.
- **`feed_conversion_ratio`:** reuse existing `MetricUnit::Ratio`; v1 active
  scale 4 half-even; u64 `total_feed_kg_scaled` and
  `total_weight_gain_kg_scaled` in exact `10^-4` kg; compute feed / gain
  scaled to scale 4 with half-even rounding; reject zero gain or overflow.
- **`decomposition_rate_pct_per_day`:** add new `MetricUnit::PercentPerDay`
  matching legacy unit `percentage_per_day`; v1 active scale 2 half-even; u64
  `total_daily_rate_pct_hundredths` (source-assembled sum of per-record
  `mass_loss_pct / deployment_days` at exact `10^-2` percentage points/day)
  and `measurement_count`; compute the rounded mean; reject zero count, result
  greater than 100 or overflow.
- **`predation_rate_per_day`:** add new `MetricUnit::EventsPerDay` matching
  legacy unit `events_per_day`; v1 active scale 4 half-even; u64
  `total_predation_count` and `distinct_observation_date_count`; compute
  count / dates scaled to scale 4 with half-even rounding; reject zero dates or
  overflow.
- **`token_rewards_per_epoch`:** add new `MetricUnit::TokenAmount` matching
  legacy unit `token_amount`; v1 active scale 8 pass-through; u64
  `total_token_amount_scaled` in exact `10^-8` tokens; convert to i64 and
  reject overflow; zero is allowed.
- **`reward_calibration_score`:** add new `MetricUnit::Score0To1` matching
  legacy unit `score_0_1`; v1 active scale 4 pass-through; u64
  `published_calibration_score_scaled` in exact `10^-4`; require result in
  `0..10000` and reject greater than 1 or overflow; zero is allowed.
- **Source-record scope and gates:** formula-only caller-supplied aggregate
  values/counts; no new ICP core source records, schema changes, public service
  methods, import or reports; existing metric replay/conflict, independent
  human verification, self-verification denial, consent/public-summary
  publication, paging, cross-tenant isolation and retention gates apply
  unchanged. Verified/published record filters, group/location/period
  selection, epoch selection and summation, latest model-run selection, active
  livestock group and feed/weight-gain linkage, unit matching and conversion,
  null/non-estimated filtering, evidence and report semantics remain
  source-assembly responsibilities. No legacy deletion and the Metrics domain
  is not retired.

## Formula implementation (21 Dec 2026)

- `kokonut-metric` closed registry adds `MetricUnit::KilogramsPerDay`
  (`kg_per_day`), `MetricUnit::PercentPerDay` (`percentage_per_day`),
  `MetricUnit::EventsPerDay` (`events_per_day`),
  `MetricUnit::TokenAmount` (`token_amount`) and
  `MetricUnit::Score0To1` (`score_0_1`) plus six v1 `FormulaId`/`FORMULA_SPECS`
  entries: `LeafLitterRateKgPerDay`, `FeedConversionRatio` (reusing
  `Ratio`), `DecompositionRatePctPerDay`, `PredationRatePerDay`,
  `TokenRewardsPerEpoch` and `RewardCalibrationScore`.
- `MetricInputPayload` adds the six fixed-point aggregate inputs with zero
  count/denominator, result-range and overflow rejection, canonical JSON input
  keys and SHA-256 input digests; no new public service method (226 core
  methods unchanged). Candid/meta and generated TypeScript bindings are synced.
- Python-reference differential fixture grows to 276 cases (18 batch-twelve
  cases covering all six formulas including half-even edges); `cargo test
  --locked -p kokonut-metric` passes 32 unit + 1 differential test.
- Core PocketIC test
  `metric_batch_twelve_matches_confirmed_metadata_and_public_gates` covers all
  six batch-twelve formulas, replay/conflict, independent review, public gate,
  invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4194.7 KiB**
  (4,295,344 bytes; **925.3 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `4c7a78812051d209919f998a40165f4ad2a7f021e75a747c384ac3566f9668b2`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut-metric --tests -- -D warnings`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p
  kokonut-metric` (32 unit + 1 differential), `python3 -m pytest
  tests/test_icp_contract.py tests/test_icp_metric_fixtures.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (226
  core service methods, batch-twelve metric and worker-safety tests passed,
  160 upgrade tests passed (3 ignored)).

## Non-claims

- This formula implementation does not add source records, schema, import,
  public report, retention policy, legacy deletion or domain retirement.
- No formula, unit conversion, unit scale, rounding, confidence/verification
  threshold, consent, period or threshold is inferred beyond the recorded
  owner decisions.