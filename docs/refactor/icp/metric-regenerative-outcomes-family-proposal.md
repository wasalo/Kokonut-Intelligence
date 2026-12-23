# Regenerative outcomes and stewardship metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (21 Dec 2026); **five regenerative
outcomes formulas are implemented in `kokonut-metric`,
`species_diversity_delta` and `soil_carbon_delta_t_ha` are selected in
[regenerative and IF-efficiency deferred family proposal](metric-regenerative-if-deferrals-family-proposal.md)
pending implementation, and the Metrics domain remains evidence-collection /
owner decision pending.** This document records source facts, owner questions, confirmed
decisions, implementation evidence and non-claims for the regenerative
outcomes and stewardship family.

Source references:
`schemas/seeds/040_regenerative_outcomes_and_stewardship.sql`,
`schemas/seeds/040_pilot_regenerative_outcomes.sql`,
`schemas/postgres/039_regenerative_outcomes_and_stewardship.sql`,
`schemas/postgres/005_environmental.sql`,
`schemas/postgres/028_carbon_framework.sql`,
`schemas/postgres/025_kokonut_framework_alignment.sql`,
`schemas/postgres/037_commons_liberation_and_stewardship.sql`,
`schemas/seeds/000_metric_definitions.sql`,
`schemas/seeds/036_financial_resilience_and_scaling.sql`,
`schemas/seeds/054_grant_network.sql`,
`schemas/seeds/032_ebf_rubric.sql`,
`services/metrics/calculators/soil_carbon_delta.py`,
`services/agents/regenerator_agent.py`,
`services/export/reports/commons/stewardship.py`,
`services/gateway/comprehensive_status_routes.py`,
`dashboards/metabase/sql/44_regenerative_outcomes.sql`,
`dashboards/metabase/sql/45_community_governance.sql`,
`dashboards/metabase/sql/46_replication_readiness.sql`,
`dashboards/metabase/sql/47_adaptive_stewardship.sql`,
`tests/test_regenerative_outcomes.py`,
`tests/test_regenerative_outcomes_scope.py`,
`tests/test_stewardship_report_scope.py`,
`tests/test_adaptive_stewardship_report_scope.py`,
`tests/test_land_stewardship_trust.py`,
`tests/test_gateway_comprehensive_status_reads.py`,
`docs/regenerative-outcomes.md`, `docs/land-stewardship-trust.md`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`,
`rust/crates/kokonut-metric/src/model.rs`,
`rust/crates/kokonut-metric/src/formula.rs`.

## Candidate source family

The candidate is the seven seeded metrics in
`schemas/seeds/040_regenerative_outcomes_and_stewardship.sql`. All seven are
manifest class B (source record present; owner metadata pending),
`not_ported`, and have no legacy `services/metrics/calculators` module in
the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables | Seed frequency |
|---|---|---|---|---|---|
| `hectares_restored` | `hectares_restored from regenerative_outcome_summary` | hectares | `value >= 0`, `methodology documented` | `regenerative_outcome_summary`, `farm_zone`, `underplanting_event` | quarterly |
| `species_diversity_delta` | `latest_species_count - baseline_species_count or latest_shannon - baseline_shannon` | delta | `baseline present`, `latest present` | `regenerative_outcome_summary`, `species_observation` | quarterly |
| `soil_carbon_delta_t_ha` | `latest_soil_carbon_t_ha - baseline_soil_carbon_t_ha` | t/ha | `baseline present`, `latest present` | `regenerative_outcome_summary`, `soil_carbon_measurement`, `soil_sample` | quarterly |
| `tree_survival_rate_pct` | `trees_surviving_count / trees_planted_count * 100` | percentage | `0 <= value <= 100`, `survey present` | `regenerative_outcome_summary`, `tree_inventory`, `underplanting_event` | quarterly |
| `community_governance_participation_pct` | `represented_groups / target_groups * 100` | percentage | `0 <= value <= 100`, `privacy-safe groups` | `community_governance_mechanism`, `governance_inclusion_observation` | quarterly |
| `replication_readiness_score` | `Reviewer-normalized 0-10` | score_0_10 | `0 <= value <= 10`, `barriers documented` | `replication_readiness_assessment`, `scaling_roadmap_milestone` | quarterly |
| `adaptive_stewardship_action_completion_pct` | `completed_corrective_actions / corrective_actions * 100` | percentage | `0 <= value <= 100`, `review cadence present` | `adaptive_stewardship_review` | quarterly |

Seed-record facts across the seven definitions:

- All seven seed `version = 1`, `active = TRUE`, data type `numeric`, and
  deprecation policy "Supersede through metric_version before changing public
  interpretation."
- Owners: `hectares_restored`, `species_diversity_delta`,
  `soil_carbon_delta_t_ha` and `tree_survival_rate_pct` are owned by
  `Impact Guild`; `community_governance_participation_pct`,
  `replication_readiness_score` and
  `adaptive_stewardship_action_completion_pct` are owned by
  `Governance Guild`. All seven are quarterly.
- Report usage: regenerative outcome keys use `regenerative_outcomes` and
  `green_paper` (with `ebf_scorecard` for species diversity,
  `climate_impact` for soil carbon); `community_governance`/`green_paper`
  for governance participation; `replication_readiness`,
  `scaling_roadmap` and `green_paper` for replication readiness; and
  `adaptive_stewardship`/`green_paper` for action completion.
- Seed inclusion/exclusion rules:
  - `hectares_restored`: use published outcome summaries with source
    methodology; exclude planned areas without intervention evidence.
  - `species_diversity_delta`: use baseline and latest observations from
    governed records; exclude unverified species lists or raw private
    observations.
  - `soil_carbon_delta_t_ha`: use reviewed baseline and latest measurements;
    exclude public carbon-credit claims without Level 6 evidence.
  - `tree_survival_rate_pct`: use published or verified survival counts;
    exclude estimates without survey date.
  - `community_governance_participation_pct`: use public-safe group
    summaries; exclude raw private identity records.
  - `replication_readiness_score`: use published readiness assessments with
    barriers and enablers; exclude unlimited-scaling claims.
  - `adaptive_stewardship_action_completion_pct`: use published reviews with
    triggers and responsible role; exclude actions without review cadence.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, score normalization rule, period semantics, or
  evidence/consent/verification/publication/retention rules are recorded in the
  seed; those remain owner inputs.

## Legacy source/schema facts

- `schemas/postgres/039_regenerative_outcomes_and_stewardship.sql` defines
  four source tables and four public views:
  - `regenerative_outcome_summary` has `period_start`/`period_end`
    (ordered by check), precomputed nullable `hectares_restored NUMERIC(12,4)`
    >= 0, `baseline_species_count`/`latest_species_count INTEGER` >= 0,
    precomputed `species_diversity_delta NUMERIC(10,4)` with no check
    constraint, `baseline_soil_carbon_t_ha`/`latest_soil_carbon_t_ha`
    `NUMERIC(12,4)`, precomputed `soil_carbon_delta_t_ha NUMERIC(12,4)` with
    no check constraint, `trees_planted_count`/`trees_surviving_count`
    `INTEGER` >= 0, precomputed `tree_survival_rate_pct NUMERIC(8,4)`
    0..100, `regenerative_score NUMERIC(5,2)` 0..100, jobs/training/
    beneficiary fields, `evidence_confidence` vocabulary,
    `methodology_summary TEXT NOT NULL`, public summary and lifecycle status.
    It has no survey-date column and no trigger/generated expression for the
    precomputed fields. `v_public_regenerative_outcome_summary` requires
    published status, evidence maturity >= 3, non-empty public summary and a
    verified/published `farm_registry_record`; it does not enforce the
    seed's Level 6 carbon exclusion. The seed's `farm_zone`
    (`schemas/postgres/025_kokonut_framework_alignment.sql`, area in
    `area_m2`), `underplanting_event` and `tree_inventory` (028, with
    `plant_count`, `survival_count`, `survival_survey_date`,
    `survey_date`, status), `species_observation` (005, `species_name`,
    `count`, no Shannon fields), `soil_carbon_measurement` (005,
    `carbon_tonnes_per_ha`, `is_baseline`, `baseline_id`) and
    `soil_sample` (005) are not defined in schema 039, have no FK link from
    the summary table, and do not carry the summary's Shannon/derived fields.
  - `community_governance_mechanism` has nullable `location_id`,
    `governance_level` vocabulary, decision body/method, quorum rule,
    voting/consensus rights, `community_veto_rights` text, escalation path,
    power-distribution summary, participation cadence, public summary and
    lifecycle status. It has no `represented_groups`, `target_groups` or
    participation-percentage columns and no FK/link to
    `governance_inclusion_observation`. The public view
    `v_public_community_governance_mechanism` requires published status,
    maturity >= 3, non-empty public summary and either null location or a
    verified/published `farm_registry_record`. The seed's second source
    table `governance_inclusion_observation` is defined in schema 037 with
    `represented_groups`/`missing_groups` arrays and precomputed
    `representation_coverage_pct`, but no `target_groups` column.
  - `replication_readiness_assessment` has nullable `location_id`,
    `assessment_date`, target region/farm model, precomputed nullable
    `readiness_score NUMERIC(5,2)` 0..10, ecological/cultural-governance/
    infrastructure prerequisite arrays, barriers/enablers/support arrays,
    minimum evidence maturity, `replication_status` vocabulary
    `assessment/not_ready/conditional/ready_for_pilot/ready_for_replication/blocked`,
    assessment/public summaries and lifecycle status. The public view
    `v_public_replication_readiness_summary` requires published status,
    maturity >= 3 and a non-empty public summary; unlike the sibling views it
    has no `farm_registry_record` gate. `scaling_roadmap_milestone` is not
    defined in schema 039 and has no link/column in this table; no
    normalization calculation is defined.
  - `adaptive_stewardship_review` has `review_date`, ordered
    `review_period_start`/`review_period_end`, `stewardship_scope`
    vocabulary, nullable `review_cadence`, trigger/observed-trigger/
    corrective-action arrays, precomputed `action_completion_pct NUMERIC(8,4)`
    0..100, responsible role, funding-continuity plan, next review date,
    review/public summaries and lifecycle status. There are no counted
    completed/total corrective-action columns. The public view
    `v_public_adaptive_stewardship_summary` requires published status,
    maturity >= 3, non-empty public summary and a verified/published
    `farm_registry_record`.
- `services/agents/regenerator_agent.py` reads the four public views; sums
  stored `hectares_restored` rounded to 4 decimal places as
  `total_hectares_restored`; counts rows and `conditional`/`ready_for_pilot`
  replication assessments; and returns rows. It does not compute the seven
  formulas. Its task writes `ai_summary:draft` only (medium risk,
  non-high-risk), and its source-reference query reads location-scoped
  published views.
- `services/export/reports/commons/stewardship.py` reports from the same
  views: `generate_regenerative_outcomes` sums stored `hectares_restored`
  rounded to 4; `generate_community_governance` and
  `generate_replication_readiness` return location/global rows;
  `generate_adaptive_stewardship` returns rows; generators validate explicit
  location UUIDs and use optional date filters. None defines canonical
  formulas for these seven keys.
  `services/gateway/comprehensive_status_routes.py` models the
  regenerative-outcome response fields and asserts
  `total_hectares_restored` equals the rounded sum of stored
  `hectares_restored` rows; it does not recompute metric formulas.
- The Metabase dashboards `44_regenerative_outcomes.sql` through
  `47_adaptive_stewardship.sql` select stored fields from the public views and
  do not compute these formulas.
- `tests/test_regenerative_outcomes.py` asserts schema tables/views, seed
  keys, dashboards, pilot-seed claim boundaries, task catalogue, mocked
  synthesis outputs (including stored hectare sum 1.3838), location-scoped
  worker lineage, report registration and public-safe view projections.
  `tests/test_regenerative_outcomes_scope.py`,
  `tests/test_stewardship_report_scope.py` and
  `tests/test_adaptive_stewardship_report_scope.py` assert invalid location
  scope rejects before database access. `tests/test_land_stewardship_trust.py`
  asserts lifecycle columns, the farm-registry public-view gates and
  `commons_trust_pathway`. `tests/test_gateway_comprehensive_status_reads.py`
  asserts gateway report projection/consistency. None asserts canonical ICP
  formula values for these seven keys.

### Decision callouts

- **Score/value-model key:** `replication_readiness_score` is a
  `score_0_10` numeric signal whose seed formula is narrative
  "Reviewer-normalized 0-10", while the schema stores precomputed
  `readiness_score`. The closed `kokonut-metric` `MetricUnit` enum in
  `rust/crates/kokonut-metric/src/model.rs` currently exposes `percent`,
  `tonnes_per_ha`, `days`, `count`, `months`, `unit_of_metric`, `USD`,
  `USD/farm`, `USD/beneficiary`, `USD/hectare`, `usd_per_acre` and
  `ratio`; it has no `score_0_10` unit. Owner must decide score value
  model, normalization/aggregation, scale/rounding and pass-through versus
  composite computation.
- **Precomputed pass-through and missing schema columns:** every summary
  percentage/delta in `regenerative_outcome_summary` and the readiness/action
  percentages are stored pass-through columns with no trigger/generated
  expression in schema 039. `species_diversity_delta` names two alternative
  formulas (species count or Shannon index) but schema 039 and
  `species_observation` contain no Shannon columns; `soil_carbon_delta_t_ha`
  and `species_diversity_delta` have no check constraints; `tree_survival_rate_pct`
  validation "survey present" has no survey column in the summary table;
  `community_governance_participation_pct` has no group/target columns in
  `community_governance_mechanism` and no link to
  `governance_inclusion_observation`; `adaptive_stewardship_action_completion_pct`
  has only corrective-action text arrays, no completed/total counts;
  `hectares_restored` relies on `farm_zone` (`area_m2`) and
  `underplanting_event` without a conversion/link rule.
- **Units:** seed units are `hectares`, `delta`, `t/ha`, `percentage` and
  `score_0_10`; the registry has none of `hectares`, `delta`, `t/ha` or
  `score_0_10` (its closest existing unit is `tonnes_per_ha`) and calls
  percentages `percent`. No unit mapping, scale, rounding or conversion is
  inferred.
- **Duplicate semantic keys:**
  - `soil_carbon_delta_t_ha` overlaps the already implemented
    `soil_carbon_delta` in `schemas/seeds/000_metric_definitions.sql`
    (class A; formula
    `after_measurement.carbon_tonnes_per_ha - baseline.carbon_tonnes_per_ha`;
    unit `tonnes_per_ha`; legacy
    `services/metrics/calculators/soil_carbon_delta.py`; ICP formula v1
    scale 4) and overlaps `ebf_carbon_sequestration_score` /
    `ebf_soil_health_score` (032, score_0_10).
  - `species_diversity_delta` overlaps `biodiversity_delta` in
    `schemas/seeds/000_metric_definitions.sql` (class B; formula
    `after_observation.species_count - baseline.species_count`; unit
    `count`; legacy `services/metrics/calculators/biodiversity_delta.py`),
    `network_species_diversity` (054, implemented count of distinct species)
    and `ebf_biodiversity_score` (032).
  - `community_governance_participation_pct` has the same
    `represented_groups / target_groups * 100` formula as
    `governance_representation_coverage_pct` in
    `schemas/seeds/038_commons_liberation_and_stewardship.sql`.
  - `replication_readiness_score` overlaps `scaling_readiness_score` in
    `schemas/seeds/036_financial_resilience_and_scaling.sql` (class B,
    deferred pending metadata; `score_0_10`, narrative normalized roadmap
    evidence over `scaling_roadmap_milestone`, financial plan and risk
    register).

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement all seven keys as one focused family,
   or split out/defer the narrative score
   (`replication_readiness_score`), keys whose formulas outrun schema columns
   (`species_diversity_delta`, `soil_carbon_delta_t_ha`,
   `community_governance_participation_pct`,
   `adaptive_stewardship_action_completion_pct`), and/or duplicate-overlap
   keys pending an explicit distinctness/disposition decision?
2. **Exact formulas, versions and input representation:** confirm canonical
   expressions, formula versions and input representations for each key:
   whether hectares are summed/stored as summary pass-through or derived from
   zones/underplanting (including `area_m2` conversion); whether species delta
   uses species counts or Shannon index (and which schema fields supply
   either); whether soil carbon delta uses `_t_ha` inputs or
   `soil_carbon_measurement.carbon_tonnes_per_ha` and how per-plot baseline/
   latest aggregation works; whether tree survival uses summary counts or
   tree/underplanting records; whether governance participation uses a join to
   `governance_inclusion_observation` and how target groups are counted; and
   whether action completion uses stored `action_completion_pct` or parsed
   action arrays/counts.
3. **Unit, scale, rounding and value model:** confirm unit representation,
   scale and rounding for `hectares`, `delta`, `t/ha`, `percentage`/
   `percent` and `score_0_10`; decide new registry units or mapping
   (including whether `t/ha` is distinct from `tonnes_per_ha`) and score
   model; no conversion, scaling or rounding is inferred.
4. **Zero and edge behavior:** confirm handling for zero planted trees, zero
   target groups, zero corrective actions, missing baseline/latest species or
   soil values, missing survey date, negative deltas, null/blank arrays,
   duplicate groups, unverified/raw records and overflow; state whether
   invalid populations reject as `InvalidInput` or return null.
5. **Period, source and inclusion semantics:** confirm period start/end and
   quarterly windows; date basis (`period_start`/`period_end`,
   `assessment_date`, `review_date`); published status, evidence maturity
   >= 3, public-summary and `farm_registry_record` view gates (including the
   replication-readiness view's missing farm-registry gate); Level 6 carbon
   claim evidence and planned/intervention evidence exclusions; how
   `governance_inclusion_observation` rows join community mechanisms; and how
   overlapping keys in seeds 000/036/038 are reconciled. No period, threshold
   or join is inferred.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, privacy-safe group summaries,
   independent human verification, reject/rework, replay/conflict, paging,
   cross-tenant isolation, publication and retention for each key; raw private
   identity/protected-class observations and unverified claims must remain
   excluded, and carbon/biodiversity claims require separate maturity gates.
   Existing metric kernel gates are not assumed to define per-key metadata.
7. **Source-record scope:** none of the seven has an ICP source record today;
   confirm whether bounded core source records are needed for inputs (and, if
   so, their minimal fields/bounds/authorization/privacy model) or whether
   formula ports should start with caller-supplied aggregates/pass-through
   values only. No schema, bindings, storage layout, report or legacy deletion
   is proposed here.

## Owner decisions recorded 21 Dec 2026

- **Family scope:** owner selected five keys (`tree_survival_rate_pct`,
  `community_governance_participation_pct`,
  `adaptive_stewardship_action_completion_pct`,
  `replication_readiness_score`, `hectares_restored`) for implementation in a
  separate focused PR; `species_diversity_delta` and
  `soil_carbon_delta_t_ha` are selected in
  [regenerative and IF-efficiency deferred family proposal](metric-regenerative-if-deferrals-family-proposal.md)
  pending implementation.
- **Percentage keys:** `tree_survival_rate_pct`,
  `community_governance_participation_pct` and
  `adaptive_stewardship_action_completion_pct` use existing `percent` unit,
  scale 2 half-even:
  - `tree_survival_rate_pct`: u64 `trees_surviving_count` /
    `trees_planted_count` * 100; reject zero planted, numerator greater than
    denominator and overflow; result 0..100.
  - `community_governance_participation_pct`: u64 `represented_groups` /
    `target_groups` * 100; reject zero target, numerator greater than
    denominator and overflow; result 0..100.
  - `adaptive_stewardship_action_completion_pct`: u64
    `completed_corrective_actions` / `corrective_actions` * 100; reject zero
    actions, numerator greater than denominator and overflow; result 0..100.
- **`replication_readiness_score`:** reuse existing `MetricUnit::Score0To10`
  (`score_0_10`), v1 active scale 1, as u64 `normalized_score_tenths`
  stored-score pass-through in exact 0.1 units; reject greater than 100
  (above 10.0) or output overflow. No recomputation, averaging, weights, caps,
  defaults or raw-input normalization is added in the closed metric kernel.
- **`hectares_restored`:** add new `MetricUnit::Hectares` matching legacy unit
  `hectares`; v1 active scale 4 half-even; u64 `hectares_restored_scaled`
  pass-through of a caller-supplied stored area in exact `10^-4` hectares;
  reject output overflow.
- **Overlapping keys:** the selected keys remain distinct canonical seeded keys
  under the full-coverage decision; no alias, dedup or shared-formula mapping
  to earlier holistic-wellbeing, commons-governance, financial-resilience or
  soil-carbon keys is defined; source assembly owns distinctness and source
  selection.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  aggregates/stored values; no new ICP core source records, schema changes,
  public service methods, import or reports; existing metric replay/conflict,
  independent human verification, self-verification denial, consent/
  public-summary publication, paging, cross-tenant isolation and retention
  gates apply unchanged. Survey date, review cadence, methodology, source
  lineage, published/verified status, privacy-safe group summaries,
  intervention evidence, barriers/enablers and quarterly/period rules remain
  source-assembly responsibilities; raw private identity observations and
  unsupported/planned claims remain excluded from public claims. No legacy
  deletion and the Metrics domain is not retired.

## Formula implementation (21 Dec 2026)

- `kokonut-metric` closed registry adds `MetricUnit::Hectares` (`hectares`)
  and five v1 `FormulaId`/`FORMULA_SPECS` entries:
  `TreeSurvivalRatePct`, `CommunityGovernanceParticipationPct` and
  `AdaptiveStewardshipActionCompletionPct` (`Percent` scale 2 half-even
  ratios), `ReplicationReadinessScore` (`Score0To10` scale 1 stored-score
  pass-through) and `HectaresRestored` (`Hectares` scale 4 stored-area
  pass-through).
- `MetricInputPayload` adds the five fixed-point inputs with zero-denominator,
  above-total, >100 score and overflow rejection, canonical JSON input keys
  and SHA-256 input digests; no new public service method (226 core methods
  unchanged). Candid/meta and generated TypeScript bindings are synced.
- Python-reference differential fixture grows to 232 cases (10 batch-eight
  cases covering all five formulas); `cargo test --locked -p kokonut-metric`
  passes 28 unit + 1 differential test.
- Core PocketIC test
  `metric_batch_eight_matches_confirmed_metadata_and_public_gates` covers all
  five batch-eight formulas, replay/conflict, independent review, public gate,
  invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4091.6 KiB**
  (4,189,767 bytes; **4.4 KiB** headroom under the unchanged 4096 KiB
  budget), SHA-256
  `539ae4195770d8123b906dc3c670afe2abcb1ab37b3ceaf02ce36cc2bec2a96b`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo clippy --locked -p
  kokonut-metric --tests -- -D warnings`, `cargo test --locked -p
  kokonut-metric` (28 unit + 1 differential), `python3 -m pytest
  tests/test_icp_metric_fixtures.py tests/test_icp_contract.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (226
  core service methods, batch-eight metric and worker-safety tests passed, 156
  upgrade tests passed (3 ignored)).

## Non-claims

- This formula implementation does not add source records, schema, import,
  public report, retention policy, legacy deletion or domain retirement.
- No formula, normalization rule, unit mapping, conversion, scale, rounding,
  duplicate-key disposition, confidence/verification threshold, consent,
  period or threshold is inferred beyond the recorded owner decisions.
