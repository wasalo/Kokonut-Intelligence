# GNH alignment and inclusion metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (20 Dec 2026); **seven GNH
alignment/inclusion formulas are implemented in `kokonut-metric`,
`fossil_energy_displacement_estimate` is selected in
[governance, risk-level and tCO2e family proposal](metric-governance-risk-tco2e-family-proposal.md)
pending implementation, and the Metrics domain remains evidence-collection /
owner decision pending.** This document records source facts, owner
questions, confirmed decisions, implementation evidence and non-claims for
the GNH alignment/inclusion family.

Source references: `schemas/seeds/039_gnh_alignment_and_inclusion.sql`,
`schemas/seeds/039_pilot_gnh_alignment.sql`,
`schemas/postgres/038_gnh_alignment_and_inclusion.sql`,
`schemas/postgres/034_holistic_wellbeing.sql`,
`schemas/postgres/037_commons_liberation_and_stewardship.sql`,
`schemas/postgres/028_carbon_framework.sql`,
`schemas/postgres/007_modeled_outputs.sql`,
`schemas/seeds/035_holistic_wellbeing.sql`,
`services/agents/gnh_agent.py`,
`services/export/reports/commons/wellbeing.py`,
`dashboards/metabase/sql/39_gnh_alignment.sql`,
`dashboards/metabase/sql/40_cultural_preservation.sql`,
`dashboards/metabase/sql/41_renewable_energy.sql`,
`dashboards/metabase/sql/42_vulnerable_access.sql`,
`dashboards/metabase/sql/43_foundational_wellbeing.sql`,
`tests/test_gnh_alignment.py`,
`tests/test_gnh_alignment_report_scope.py`, `docs/gnh-alignment.md`,
`docs/holistic-wellbeing.md`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`,
`rust/crates/kokonut-metric/src/model.rs`.

## Candidate source family

The candidate is the eight seeded metrics in
`schemas/seeds/039_gnh_alignment_and_inclusion.sql`. All eight are manifest
class B (source record present; owner metadata pending), `not_ported`, and have
no legacy `services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables | Seed frequency |
|---|---|---|---|---|---|
| `gnh_alignment_score` | `Reviewer-normalized 0-10 by domain` | score_0_10 | `0 <= value <= 10`, `domain present` | `gnh_alignment_assessment` | quarterly |
| `cultural_preservation_activity_count` | `COUNT(cultural_preservation_plan WHERE status = published)` | count | `value >= 0`, `consent protocol present` | `cultural_preservation_plan`, `cultural_context_record` | quarterly |
| `local_language_access_coverage_pct` | `local_language_accessible_workflows / target_workflows * 100` | percentage | `0 <= value <= 100`, `language present` | `cultural_preservation_plan`, `wellbeing_metric_observation`, `report_snapshot` | monthly |
| `renewable_energy_share_pct` | `renewable_kwh / total_energy_kwh * 100` | percentage | `0 <= value <= 100`, `implementation_status present` | `renewable_energy_plan` | quarterly |
| `fossil_energy_displacement_estimate` | `renewable_kwh * fossil_grid_or_generator_factor` | tCO2e | `value >= 0`, `methodology documented` | `renewable_energy_plan`, `ghg_emission_factor` | quarterly |
| `vulnerable_group_access_coverage_pct` | `addressed_access_barriers / identified_access_barriers * 100` | percentage | `0 <= value <= 100`, `privacy-safe grouping` | `vulnerable_group_access_plan`, `governance_inclusion_observation` | quarterly |
| `foundational_wellbeing_score` | `Reviewer-normalized score by wellbeing domain` | score_0_10 | `0 <= value <= 10`, `domain present` | `foundational_wellbeing_observation`, `wellbeing_metric_observation`, `stakeholder_feedback` | quarterly |
| `peace_and_safety_signal` | `Reviewed safety and peace observations normalized to 0-10` | score_0_10 | `0 <= value <= 10`, `harms reviewed before public use` | `foundational_wellbeing_observation`, `wellbeing_metric_observation`, `stakeholder_feedback` | quarterly |

Seed-record facts across the eight definitions:

- All eight seed `version = 1`, `active = TRUE`, data type `numeric` except
  `cultural_preservation_activity_count` (`count`), and deprecation policy
  "Supersede through metric_version before changing public interpretation."
- Owners and frequencies: `gnh_alignment_score`,
  `cultural_preservation_activity_count`, `local_language_access_coverage_pct`,
  `vulnerable_group_access_coverage_pct`, `foundational_wellbeing_score` and
  `peace_and_safety_signal` are owned by `Impact Guild`;
  `renewable_energy_share_pct` and `fossil_energy_displacement_estimate` are
  owned by `Climate Guild`. `local_language_access_coverage_pct` is monthly;
  the other seven are quarterly.
- Report usage: `gnh_alignment`/`green_paper` for the alignment score;
  `cultural_preservation`/`green_paper` for cultural activity;
  `cultural_preservation`, `holistic_wellbeing` and `green_paper` for
  local-language coverage; `renewable_energy`/`green_paper` for renewable
  share; `renewable_energy`, `climate_impact` and `green_paper` for fossil
  displacement; `vulnerable_access`/`green_paper` for vulnerable access;
  `foundational_wellbeing`/`green_paper` for the last two keys.
- Seed inclusion/exclusion rules:
  - `gnh_alignment_score`: use published domain assessments with safeguards
    and gaps; exclude Bhutan-readiness claims without local review.
  - `cultural_preservation_activity_count`: use consented and published
    public summaries only; exclude private cultural knowledge and non-consented
    stories.
  - `local_language_access_coverage_pct`: use reviewed local-language plans
    and delivery records; exclude unsupported translation promises.
  - `renewable_energy_share_pct`: use published renewable energy plans and
    mark planned versus implemented status; exclude implemented claims without
    operational evidence.
  - `fossil_energy_displacement_estimate`: use conservative estimates and
    publish implementation status; exclude carbon-credit claims without
    third-party verification.
  - `vulnerable_group_access_coverage_pct`: use public-safe group summaries,
    not raw identity data; exclude private disability, household, or
    protected-class details.
  - `foundational_wellbeing_score`: use published or aggregate consent-safe
    observations; exclude raw private feedback and household-level details.
  - `peace_and_safety_signal`: use reviewed aggregate or published summaries;
    exclude unreviewed allegations or private raw safety reports.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, score normalization/aggregation rule, period
  semantics, or evidence/consent/verification/publication/retention rules are
  recorded in the seed; those remain owner inputs.

## Legacy source/schema facts

- `schemas/postgres/038_gnh_alignment_and_inclusion.sql` defines five source
  tables and five public views:
  - `gnh_alignment_assessment` has `assessment_date`, `gnh_domain`
    constrained to `psychological_wellbeing`, `health`, `education`,
    `culture`, `time_use`, `good_governance`, `community_vitality`,
    `ecological_diversity`, `living_standards`, `other`; nullable
    precomputed `alignment_score NUMERIC(5,2)` constrained 0..10; strengths/
    gaps/safeguards arrays; assessment and public summaries; lifecycle status
    and evidence maturity. `v_public_gnh_alignment_summary` requires
    published status, evidence maturity >= 3, non-empty public summary and a
    verified/published `farm_registry_record`. No domain weighting or
    normalization calculation is defined in this schema.
  - `cultural_preservation_plan` has `plan_date`, cultural element,
    `preservation_type` vocabulary, nullable `local_language`,
    `consent_protocol TEXT` (nullable, no check enforcing presence),
    `local_reviewer_role`, `implementation_status` vocabulary
    `planned/in_progress/implemented/blocked/deferred/cancelled`, optional
    `cultural_context_record_id` reference to
    `cultural_context_record` in `schemas/postgres/034_holistic_wellbeing.sql`
    (which has `consent_given`, `consent_scope`, `is_public` with a
    public-opt-in constraint), public summary and lifecycle status. The public
    view `v_public_cultural_preservation_summary` requires published status,
    maturity >= 3, non-empty public summary and a verified/published
    `farm_registry_record`.
  - `renewable_energy_plan` has `plan_date`, energy use case,
    `renewable_source` vocabulary, `implementation_status` vocabulary,
    nullable `planned_capacity_kw`, `estimated_annual_kwh`, precomputed
    `renewable_share_pct NUMERIC(8,4)` constrained 0..100 and precomputed
    `fossil_displacement_estimate_co2e_tonnes NUMERIC(14,6)` constrained
    >= 0, plan/public summaries and status. It has no `renewable_kwh`,
    `total_energy_kwh` or emission-factor column and no link to
    `ghg_emission_factor`, which is defined in
    `schemas/postgres/028_carbon_framework.sql` with `factor_key`,
    `category`/`subcategory`, `emission_factor NUMERIC(12,6)` documented as
    kg CO2e per unit, `unit` (including `kwh`), region and validity dates.
    `v_public_renewable_energy_summary` requires published status, maturity
    >= 3, non-empty public summary and a verified/published
    `farm_registry_record`.
  - `vulnerable_group_access_plan` has `plan_date`, access scope,
    `vulnerable_groups`, `access_barriers`, `accommodations` and
    `participation_pathways` arrays, `implementation_status`, and precomputed
    `access_coverage_pct NUMERIC(8,4)` constrained 0..100; it has no
    addressed/identified barrier count columns. Its public view requires
    published status, maturity >= 3, non-empty public summary and a
    verified/published `farm_registry_record`. The seed's second source table
    `governance_inclusion_observation` is defined in schema 037, not here.
  - `foundational_wellbeing_observation` has `observation_date`,
    `wellbeing_domain` constrained to `happiness`, `peace`, `safety`,
    `food_security`, `basic_needs`, `dignity`, `belonging`, `other`;
    nullable precomputed `score_value NUMERIC(5,2)` 0..10, nullable
    `count_value INTEGER`, `qualitative_signal` and source table list, with
    a check that at least one value/signal is present. Its public view
    `v_public_foundational_wellbeing_summary` requires published status,
    maturity >= 3, non-empty public summary and a verified/published
    `farm_registry_record`; it exposes score/count but not
    `qualitative_signal` or `source_tables`. There is no review/harms field.
    `wellbeing_metric_observation` (034) has free-text `metric_key`,
    `language`, score/count/text values; `report_snapshot` is defined in
    `schemas/postgres/007_modeled_outputs.sql` with `report_data` JSONB and
    period/status fields; `stakeholder_feedback` is not defined in schema
    038. None of these external tables carries the seed's workflow or
    barrier-count columns.
- `services/agents/gnh_agent.py` reads the five public views, averages stored
  `alignment_score` values rounded to 2 decimals (ignoring null scores),
  counts rows per view, and counts planned versus implemented renewable plans.
  It does not compute these eight formulas. Its task writes
  `ai_summary:draft` only (medium risk, non-high-risk).
- `services/export/reports/commons/wellbeing.py` provides the five report
  generators from the same views with explicit location UUID validation and
  date filters: `generate_gnh_alignment` averages stored alignment scores;
  `generate_renewable_energy` counts planned/implemented rows; the other
  generators return rows and limitations. None defines canonical formulas for
  these eight keys.
- The Metabase dashboards `39_gnh_alignment.sql` through
  `43_foundational_wellbeing.sql` select stored fields from the public views
  and do not compute these formulas.
- `tests/test_gnh_alignment.py` asserts schema tables/views, seed keys,
  dashboards, pilot-seed claim boundaries (including planned renewable status
  and Bhutan/local-review boundaries), task catalogue, mocked synthesis
  counts/status, report registration and public-safe view projections.
  `tests/test_gnh_alignment_report_scope.py` asserts invalid location scope
  rejects before database access. None asserts canonical ICP formula values
  for these eight keys.

### Decision callouts

- **Score/value-model keys:** `gnh_alignment_score`,
  `foundational_wellbeing_score` and `peace_and_safety_signal` are
  `score_0_10` numeric signals whose seed formulas are narrative
  "reviewer-normalized 0-10" expressions, while the schema stores precomputed
  `alignment_score`/`score_value` columns. The closed `kokonut-metric`
  `MetricUnit` enum in `rust/crates/kokonut-metric/src/model.rs` currently
  exposes `percent`, `tonnes_per_ha`, `days`, `count`, `months`,
  `unit_of_metric`, `USD`, `USD/farm`, `USD/beneficiary`, `USD/hectare`,
  `usd_per_acre` and `ratio`; it has no `score_0_10` unit. Owner must
  decide score value model, normalization/domain aggregation, scale/rounding
  and whether these are pass-through reviewer scores or computed composites.
- **Precomputed pass-through and missing schema columns:** stored
  `alignment_score`, `score_value`, `renewable_share_pct`,
  `fossil_displacement_estimate_co2e_tonnes` and `access_coverage_pct` are
  selectable pass-through values with no trigger/generated expression in
  schema 038. The renewable table lacks `renewable_kwh`/
  `total_energy_kwh` and factor linkage; `ghg_emission_factor` (028) stores
  kg CO2e per unit while the seed unit is `tCO2e` (any kg-to-tonnes
  conversion is not specified); vulnerable access lacks barrier count
  columns; local-language coverage has no workflow count columns and relies on
  external `wellbeing_metric_observation`/`report_snapshot`; cultural
  activity relies on free-text `consent_protocol` rather than enforced
  consent fields; `peace_and_safety_signal` has no harms-reviewed column and
  its public view hides `qualitative_signal`.
- **Units:** seed units are `score_0_10`, `percentage`, `tCO2e` and
  `count`; the registry has no `score_0_10` or `tCO2e` unit and calls
  percentages `percent`. No unit mapping, scale, rounding or conversion is
  inferred.
- **Duplicate semantic keys:** `local_language_access_coverage_pct`
  overlaps `local_language_reporting_coverage` in
  `schemas/seeds/035_holistic_wellbeing.sql` (class B; formula
  `local_language_summaries_delivered / expected_operator_summaries * 100`);
  `cultural_preservation_activity_count` overlaps
  `cultural_capital_activity_count` (035; counts published
  `cultural_context_record` rows); `foundational_wellbeing_score` and
  `peace_and_safety_signal` overlap `community_trust_signal` and
  `worker_safety_signal` (035; reviewer-normalized 0-10 signals);
  `gnh_alignment_score` also overlaps the domain/belonging framing of
  `foundational_wellbeing_score`. Owner must decide distinctness or shared
  definitions. `renewable_energy_share_pct` and
  `fossil_energy_displacement_estimate` also distinguish planned versus
  implemented status in the seed; the pilot seed stores a planned solar plan
  with 3600 kWh, 35% share and 1.8 tCO2e displacement without a factor row in
  schema 038.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement all eight keys as one focused family,
   or split out/defer the three narrative score keys
   (`gnh_alignment_score`, `foundational_wellbeing_score`,
   `peace_and_safety_signal`) pending normalization metadata, the renewable/
   fossil pair pending kWh/factor source semantics, and/or coverage keys
   pending missing count columns?
2. **Exact formulas, versions and input representation:** confirm canonical
   expressions, formula versions and input representations for each key:
   whether each score is a caller-supplied reviewer score or computed from
   domain sub-scores (including exact rubric/weights/aggregation, none
   inferred); exact numerators/denominators for local-language workflow
   coverage, vulnerable barrier coverage and renewable share; whether fossil
   displacement uses `estimated_annual_kwh`/`renewable_kwh` and which
   `ghg_emission_factor` row/region/basis applies (including any kg-to-tonnes
   conversion); and whether cultural activity counts all published plans or
   only implemented ones.
3. **Unit, scale, rounding and value model:** confirm unit representation,
   scale and rounding for `score_0_10`, `percentage`/`percent`,
   `tCO2e` and `count`; decide whether new registry units or mappings are
   needed for `score_0_10` and `tCO2e`, and how fractional/negative
   displacement, score bounds and count values are handled; no conversion,
   scaling or rounding is inferred.
4. **Zero and edge behavior:** confirm handling for zero `target_workflows`,
   zero identified access barriers, zero `total_energy_kwh`, missing
   alignment/wellbeing scores, missing consent protocol or null
   `local_language`, missing emission factor/implementation status, empty
   arrays/groups, unverified/private rows and overflow; state whether invalid
   populations reject as `InvalidInput` or return null.
5. **Period, source and inclusion semantics:** confirm period start/end and
   monthly versus quarterly windows; date basis
   (`assessment_date`/`plan_date`/`observation_date`); published status,
   evidence maturity >= 3, public-summary and `farm_registry_record` view
   gates; eligible `implementation_status` values (planned versus
   implemented) for renewable and cultural rows; local-language source
   mapping across 034/007 tables; emission-factor validity/region and
   cultural-context consent linkage; and resolution of overlapping
   holistic-wellbeing keys. No period, threshold or join is inferred.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, privacy-safe grouping, independent
   human verification, reject/rework, replay/conflict, paging, cross-tenant
   isolation, publication and retention for each key; raw private feedback,
   household details, protected-class data and private cultural knowledge
   must remain excluded from public claims. Existing metric kernel gates are
   not assumed to define per-key metadata.
7. **Source-record scope:** none of the eight has an ICP source record today;
   confirm whether bounded core source records are needed for inputs (and, if
   so, their minimal fields/bounds/authorization/privacy model) or whether
   formula ports should start with caller-supplied aggregates/pass-through
   values only. No schema, bindings, storage layout, report or legacy deletion
   is proposed here.

## Owner decisions recorded 20 Dec 2026

- **Family scope:** owner selected seven keys (`gnh_alignment_score`,
  `cultural_preservation_activity_count`,
  `local_language_access_coverage_pct`, `renewable_energy_share_pct`,
  `vulnerable_group_access_coverage_pct`, `foundational_wellbeing_score`,
  `peace_and_safety_signal`) for implementation in a separate focused PR;
  `fossil_energy_displacement_estimate` is selected in
  [governance, risk-level and tCO2e family proposal](metric-governance-risk-tco2e-family-proposal.md)
  pending implementation.
- **Score keys:** `gnh_alignment_score`, `foundational_wellbeing_score` and
  `peace_and_safety_signal` reuse existing `MetricUnit::Score0To10`
  (`score_0_10`), v1 active scale 1, as u64 `normalized_score_tenths`
  stored-score pass-throughs in exact 0.1 units; reject greater than 100
  (above 10.0) or output overflow. No recomputation, averaging, rubric weights,
  caps, defaults or raw-input normalization is added in the closed metric
  kernel.
- **`cultural_preservation_activity_count`:** existing `count` unit, scale 0
  pass-through of u64 `published_cultural_preservation_plan_count`; reject
  output overflow.
- **Percentage keys:** `local_language_access_coverage_pct`,
  `renewable_energy_share_pct` and `vulnerable_group_access_coverage_pct` use
  existing `percent` unit, scale 2 half-even:
  - `local_language_access_coverage_pct`: u64
    `local_language_accessible_workflows` / `target_workflows` * 100; reject
    zero target, numerator greater than denominator and overflow; result
    0..100.
  - `renewable_energy_share_pct`: u64 `renewable_kwh` / `total_energy_kwh`
    * 100; reject zero total, numerator greater than denominator and overflow;
    result 0..100.
  - `vulnerable_group_access_coverage_pct`: u64 `addressed_access_barriers`
    / `identified_access_barriers` * 100; reject zero identified, numerator
    greater than denominator and overflow; result 0..100.
- **Overlapping keys:** the seven keys remain distinct canonical seeded keys
  under the full-coverage decision; no alias, dedup or shared-formula mapping
  to earlier holistic-wellbeing keys is defined; source assembly owns
  distinctness and source selection.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  aggregates/scores; no new ICP core source records, schema changes, public
  service methods, new units, import or reports; existing metric
  replay/conflict, independent human verification, self-verification denial,
  consent/public-summary publication, paging, cross-tenant isolation and
  retention gates apply unchanged. Privacy-safe grouping, consent, published/
  reviewed source eligibility, implementation status, source-lineage,
  evidence maturity and period/frequency rules remain source-assembly
  responsibilities; raw private feedback/household details, protected-class
  data, private cultural knowledge and unreviewed allegations remain excluded
  from public claims. No legacy deletion and the Metrics domain is not retired.

## Formula implementation (20 Dec 2026)

- `kokonut-metric` closed registry adds seven v1 `FormulaId`/`FORMULA_SPECS`
  entries reusing existing units: `GnhAlignmentScore`,
  `FoundationalWellbeingScore` and `PeaceAndSafetySignal` (`Score0To10`
  scale 1 stored-score pass-through), `CulturalPreservationActivityCount`
  (`Count` scale 0 pass-through), and `LocalLanguageAccessCoveragePct`,
  `RenewableEnergySharePct` and `VulnerableGroupAccessCoveragePct`
  (`Percent` scale 2 half-even ratios).
- `MetricInputPayload` adds the seven fixed-point inputs with zero-denominator,
  above-total and overflow rejection, canonical JSON input keys and SHA-256
  input digests; no new unit and no new public service method (226 core
  methods unchanged). Candid/meta and generated TypeScript bindings are synced.
- Python-reference differential fixture grows to 222 cases (14 batch-seven
  cases covering all seven GNH formulas); `cargo test --locked -p kokonut-metric`
  passes 27 unit + 1 differential test.
- Core PocketIC test
  `metric_batch_seven_matches_confirmed_metadata_and_public_gates` covers all
  seven batch-seven formulas, replay/conflict, independent review, public gate,
  invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4062.0 KiB**
  (4,159,461 bytes; **34.0 KiB** headroom under the unchanged 4096 KiB
  budget), SHA-256
  `e6583581ca8d3ed6bb11c582bee35106c33989666b12a506bf96700e3ea5546d`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo clippy --locked -p
  kokonut-metric --tests -- -D warnings`, `cargo test --locked -p
  kokonut-metric` (27 unit + 1 differential), `python3 -m pytest
  tests/test_icp_metric_fixtures.py tests/test_icp_contract.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (226
  core service methods, batch-seven metric and worker-safety tests passed, 155
  upgrade tests passed (3 ignored)).

## Non-claims

- This formula implementation does not add source records, schema, import,
  public report, retention policy, legacy deletion or domain retirement.
- No formula, normalization rule, unit mapping, conversion, scale, rounding,
  confidence/verification threshold, consent, period or threshold is inferred
  beyond the recorded owner decisions.
