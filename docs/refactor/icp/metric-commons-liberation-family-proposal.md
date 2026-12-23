# Commons liberation and stewardship metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (19 Dec 2026); **the six numeric
formulas are implemented in `kokonut-metric`,
`pseudonymous_participation_enabled` and `landlord_dependency_risk_level` are
selected in [governance, risk-level and tCO2e family proposal](metric-governance-risk-tco2e-family-proposal.md)
pending implementation, and the Metrics domain remains evidence-collection /
owner decision pending.** This document records source
facts, owner questions, confirmed decisions and implementation evidence for
this focused OD-03 family.

Source references: `schemas/seeds/038_commons_liberation_and_stewardship.sql`,
`schemas/seeds/038_pilot_commons_liberation.sql`,
`schemas/postgres/037_commons_liberation_and_stewardship.sql`,
`schemas/postgres/004_finance.sql`, `schemas/postgres/003_operations.sql`,
`services/agents/commons_agent.py`,
`services/export/reports/commons/liberation.py`,
`dashboards/metabase/sql/35_time_liberation.sql`,
`dashboards/metabase/sql/36_capital_alignment.sql`,
`dashboards/metabase/sql/37_governance_inclusion.sql`,
`dashboards/metabase/sql/38_land_stewardship.sql`,
`tests/test_commons_liberation.py`,
`tests/test_liberation_report_scope.py`,
`tests/test_land_stewardship_trust.py`, `docs/commons-liberation.md`,
`docs/land-stewardship-trust.md`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`,
`rust/crates/kokonut-metric/src/model.rs`.

## Candidate source family

The candidate is the eight seeded metrics in
`schemas/seeds/038_commons_liberation_and_stewardship.sql`. All eight are
manifest class B (source record present; owner metadata pending), `not_ported`,
and have no legacy `services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables | Seed frequency |
|---|---|---|---|---|---|
| `operator_time_reclaimed_hours` | `baseline_hours - observed_hours` | hours | `value >= 0`, `baseline documented` | `time_liberation_observation`, `labor_event`, `ai_summary`, `report_snapshot` | monthly |
| `field_reporting_burden_reduction_pct` | `(baseline_hours - observed_hours) / baseline_hours * 100` | percentage | `-100 <= value <= 100`, `baseline_hours > 0` | `time_liberation_observation` | monthly |
| `aligned_capital_share_pct` | `aligned_or_conditional_assessments / total_assessments * 100` | percentage | `0 <= value <= 100`, `assessment status published` | `capital_alignment_assessment`, `capital_source` | quarterly |
| `extractive_capital_risk_count` | `COUNT(capital_alignment_assessment WHERE extractive_risk_level IN high, critical)` | count | `value >= 0`, `risk level present` | `capital_alignment_assessment` | quarterly |
| `governance_representation_coverage_pct` | `represented_groups / target_groups * 100` | percentage | `0 <= value <= 100`, `privacy-safe representation` | `governance_inclusion_observation` | quarterly |
| `pseudonymous_participation_enabled` | `pseudonymous_participation_enabled` | boolean | `value in true,false` | `governance_inclusion_observation` | quarterly |
| `land_stewardship_commitment_count` | `COUNT(land_stewardship_commitment WHERE status = published)` | count | `value >= 0`, `public summary present` | `land_stewardship_commitment`, `tenure_rights_assessment` | quarterly |
| `landlord_dependency_risk_level` | `Reviewer-assessed risk level` | risk_level | `risk in low,medium,high,critical,unknown` | `land_stewardship_commitment`, `tenure_rights_assessment` | quarterly |

Seed-record facts across the eight definitions:

- All eight seed `version = 1`, `active = TRUE`, data type
  `numeric`/`count`/`boolean`/`text` as shown in the manifest, and
  deprecation policy "Supersede through metric_version before changing public
  interpretation."
- Owners and frequencies: `operator_time_reclaimed_hours` and
  `field_reporting_burden_reduction_pct` are owned by `Impact Guild` and
  monthly; `aligned_capital_share_pct` and `extractive_capital_risk_count`
  are owned by `Finance Guild` and quarterly; the remaining four keys
  (`governance_representation_coverage_pct`,
  `pseudonymous_participation_enabled`, `land_stewardship_commitment_count`,
  `landlord_dependency_risk_level`) are owned by `Governance Guild` and
  quarterly.
- Report usage: time-liberation keys are used by `time_liberation` and
  `green_paper`; capital keys by `capital_alignment` and `green_paper`;
  governance-inclusion keys by `governance_inclusion` and `green_paper`;
  land-stewardship keys by `land_stewardship` and `green_paper`.
- Seed inclusion/exclusion rules:
  - `operator_time_reclaimed_hours`: use published observations with
    documented baseline and observed hours; exclude unreviewed productivity
    claims or surveillance-derived private labor data.
  - `field_reporting_burden_reduction_pct`: use governed observations with
    operator-facing public summary; exclude claims without operator-visible
    benefit.
  - `aligned_capital_share_pct`: use published capital alignment assessments
    only; exclude private terms unless summarized safely.
  - `extractive_capital_risk_count`: use published assessments with public
    summaries; exclude unreviewed allegations and private negotiations.
  - `governance_representation_coverage_pct`: use public-safe representation
    summaries; exclude raw identity details and private protected-class
    records.
  - `pseudonymous_participation_enabled`: use published governance inclusion
    observations; exclude anonymous participation that bypasses safety or
    accountability gates.
  - `land_stewardship_commitment_count`: use published stewardship
    commitments and tenure assessments; exclude unsupported claims of
    ownership transfer or landlord abolition.
  - `landlord_dependency_risk_level`: use reviewed tenure and stewardship
    evidence; exclude legal conclusions without source evidence.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, boolean/risk-level value model, period semantics,
  or evidence/consent/verification/publication/retention rules are recorded in
  the seed; those remain owner inputs.

## Legacy source/schema facts

- `schemas/postgres/037_commons_liberation_and_stewardship.sql` defines four
  source tables and four public views:
  - `time_liberation_observation` stores `baseline_hours`,
    `observed_hours` and `hours_reclaimed` as `NUMERIC(12,4)`, plus
    `burden_reduction_pct NUMERIC(8,4)`, with checks that baseline/observed/
    hours reclaimed are non-negative and `burden_reduction_pct` is between
    -100 and 100. It has status vocabulary
    `draft/submitted/verified/published/rejected`, `evidence_maturity`,
    public summary and automation/beneficiary fields. The public view
    `v_public_time_liberation_summary` requires published status, evidence
    maturity >= 3, a non-empty public summary and a verified/published
    `farm_registry_record`. The schema does not enforce the seed's "baseline
    documented" or `baseline_hours > 0` rules and stores `hours_reclaimed`
    and `burden_reduction_pct` as ordinary columns with no trigger or
    generated expression in this schema. The seed also names `labor_event`
    (defined in `schemas/postgres/003_operations.sql` with `hours_worked`,
    `status`), `ai_summary` and `report_snapshot` (in
    `schemas/postgres/007_modeled_outputs.sql`); none is defined in schema 037
    or linked to a time-liberation observation.
  - `capital_alignment_assessment` stores `alignment_status` vocabulary
    `aligned/conditionally_aligned/under_review/misaligned/rejected`,
    nullable `extractive_risk_level` vocabulary
    `low/medium/high/critical/unknown`, provider type vocabulary,
    `commons_reinvestment_commitment_pct NUMERIC(7,4)` between 0 and 100,
    public summary and lifecycle status. The public view
    `v_public_capital_alignment_summary` requires published status, evidence
    maturity >= 3, a non-empty public summary and a verified/published
    `farm_registry_record`. There is no precomputed aligned-share column;
    `capital_source_id` references `capital_source` in
    `schemas/postgres/004_finance.sql` (name, source type, amount, currency,
    status; no alignment/risk fields).
  - `governance_inclusion_observation` has nullable `location_id`, arrays
    `represented_groups` and `missing_groups`, boolean
    `pseudonymous_participation_enabled` default `FALSE`, nullable
    `marginalized_voice_count` and `total_participant_count` (non-negative),
    and precomputed `representation_coverage_pct NUMERIC(8,4)` between 0 and
    100. There is no `target_groups` column. The public view
    `v_public_governance_inclusion_summary` requires published status,
    evidence maturity >= 3, a non-empty public summary and either a null
    location or a verified/published `farm_registry_record`.
  - `land_stewardship_commitment` has nullable
    `landlord_dependency_risk VARCHAR(50)` constrained to
    `low/medium/high/critical/unknown`, stewardship-model vocabulary,
    nullable `tenure_rights_assessment_id` (referenced table not defined in
    schema 037), public summary and lifecycle status. The public view
    `v_public_land_stewardship_summary` requires published status, evidence
    maturity >= 3, a non-empty public summary and a verified/published
    `farm_registry_record`. There is no computed count or risk-level column
    beyond the stored risk field.
- `services/agents/commons_agent.py` reads the four public views; sums stored
  `hours_reclaimed` rounded to 2 decimal places as `total_hours_reclaimed`;
  counts assessments whose `extractive_risk_level` is `high` or
  `critical`; counts observations whose `pseudonymous_participation_enabled`
  is true; and returns rows/counts for land stewardship. It does not compute
  aligned capital share, representation coverage, burden-reduction percentage
  from hours, or landlord risk levels. Its task writes
  `ai_summary:draft` only (medium risk, non-high-risk).
- `services/export/reports/commons/liberation.py` reports from the same public
  views with explicit location UUID validation and optional date filters:
  `generate_time_liberation` sums stored `hours_reclaimed` rounded to 2;
  `generate_capital_alignment` counts high/critical extractive risk;
  `generate_governance_inclusion` counts true pseudonymous-participation rows
  and includes location-null rows; `generate_land_stewardship` returns rows
  and limitations. None defines canonical formulas for these eight keys.
- The Metabase dashboards `35_time_liberation.sql` through
  `38_land_stewardship.sql` select stored fields from the public views and do
  not compute these formulas.
- `tests/test_commons_liberation.py` asserts schema tables/views, seed keys,
  dashboards, pilot-seed claim boundaries, the task catalogue, mocked synthesis
  outputs (stored `hours_reclaimed` sum and counts), report registration and
  public-safe view projections. `tests/test_liberation_report_scope.py`
  asserts invalid location scope rejects before database access.
  `tests/test_land_stewardship_trust.py` asserts lifecycle columns, public
  view `farm_registry_record` gates and the `commons_trust_pathway` model.
  None asserts canonical ICP formula values for these eight keys.

### Decision callouts

- **Non-numeric/value-model keys:** `pseudonymous_participation_enabled` is
  boolean and `landlord_dependency_risk_level` is text `risk_level` with an
  enum vocabulary; neither is arithmetic. The closed `kokonut-metric`
  `MetricUnit` enum in `rust/crates/kokonut-metric/src/model.rs` currently
  exposes `percent`, `tonnes_per_ha`, `days`, `count`, `months`,
  `unit_of_metric`, `USD`, `USD/farm`, `USD/beneficiary`, `USD/hectare`,
  `usd_per_acre` and `ratio`; it has no boolean or risk-level unit. Owner
  must decide value model, unit/encoding, aggregation (per record versus
  count/any/all across records) or deferral; no encoding is inferred.
- **Precomputed pass-through and missing schema columns:** stored
  `hours_reclaimed` and `burden_reduction_pct` are selectable pass-through
  values rather than enforced calculations; `governance_inclusion_observation`
  stores `representation_coverage_pct` but has no `target_groups` column,
  and the pilot seed stores 4 represented and 2 missing groups with
  `representation_coverage_pct = 75.0000` (4/(4+2) = 66.67% if derived from
  the arrays); `pseudonymous_participation_enabled` and
  `landlord_dependency_risk` are nullable/stored fields; the seed's
  `labor_event`, `ai_summary` and `report_snapshot` source tables are
  absent from schema 037 and unlinked. `tenure_rights_assessment` and
  `capital_source` are referenced but defined in other schemas.
- **Units and numeric model:** seed units are `hours`, `percentage`, `count`,
  `boolean` and `risk_level`; the registry has no `hours` unit and calls
  percentages `percent`. No unit mapping, scale or rounding is inferred.
- **Semantic overlap:** `governance_representation_coverage_pct` shares the
  exact `represented_groups / target_groups * 100` expression with
  `community_governance_participation_pct` in the regenerative-outcomes seed
  (OD-03 family proposal for `schemas/seeds/040_regenerative_outcomes_and_stewardship.sql`);
  `operator_time_reclaimed_hours` and
  `field_reporting_burden_reduction_pct` share baseline/observed inputs and
  precomputed outputs. Owner must confirm whether overlapping governance keys
  are distinct or need a shared definition.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement all eight keys as one focused family,
   or split out/defer the boolean and risk-level keys
   (`pseudonymous_participation_enabled`, `landlord_dependency_risk_level`)
   pending a value model, and/or the precomputed pass-through keys
   (`operator_time_reclaimed_hours`, `field_reporting_burden_reduction_pct`,
   `governance_representation_coverage_pct`) pending input/source mapping?
2. **Exact formulas, versions and input representation:** confirm the
   canonical expression, formula version and input representation for each key:
   whether the time-liberation keys use stored `hours_reclaimed`/
   `burden_reduction_pct` or recompute from baseline/observed hours and whether
   inputs are paired values or aggregate totals; whether
   `aligned_capital_share_pct` counts only `aligned` and
   `conditionally_aligned` against all published assessments or excludes
   `under_review`/`rejected` rows; whether
   `extractive_capital_risk_count` counts `high` and `critical` published
   rows; whether `governance_representation_coverage_pct` derives
   `target_groups` from arrays (and how duplicates/null rows behave) or passes
   through `representation_coverage_pct`; and the pass-through behavior for
   the boolean, count and risk-level keys.
3. **Unit, scale, rounding and value model:** confirm `hours`,
   `percentage`/`percent`, `count`, `boolean` and `risk_level`
   representations, scale and rounding; explicitly decide how boolean and
   risk-level values are represented (new registry units, encoded values,
   per-record output or deferral) and whether counts use scale 0; no conversion
   or encoding is inferred.
4. **Zero and edge behavior:** confirm handling for zero `baseline_hours` and
   zero representation denominators, negative reclaimed hours (observed
   hours above baseline) versus the seed's `value >= 0` validation, missing/
   null baseline/observed/group/risk values, array duplicates or empty groups,
   unknown risk levels and non-boolean inputs, missing public summaries, and
   overflow; state whether invalid populations reject as `InvalidInput` or
   return null.
5. **Period, source and inclusion semantics:** confirm period start/end,
   monthly versus quarterly windows, date basis
   (`observation_date`/`assessment_date`/`commitment_date`), published
   status and evidence-maturity >= 3/public-summary/farm-registry view gates,
   location-null governance rows, which capital/risk statuses and risk levels
   are eligible, and whether `labor_event`, `ai_summary`,
   `report_snapshot`, `capital_source` or `tenure_rights_assessment`
   participate in source assembly. No period or source join is inferred.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, independent human verification,
   reject/rework, replay/conflict, paging, cross-tenant isolation,
   publication and retention for each key; raw identity/protected-class data,
   private labor records and private capital terms must remain excluded from
   public claims. Existing metric kernel gates are not assumed to define
   per-key metadata.
7. **Source-record scope:** none of the eight has an ICP source record today;
   confirm whether bounded core source records are needed for inputs (and, if
   so, their minimal fields/bounds/authorization/privacy model) or whether
   formula ports should start with caller-supplied aggregates/pass-through
   values only. No schema, bindings, storage layout, report or legacy deletion
   is proposed here.

## Owner decisions recorded 19 Dec 2026

- **Family scope:** owner selected the six numeric keys
  (`operator_time_reclaimed_hours`, `field_reporting_burden_reduction_pct`,
  `aligned_capital_share_pct`, `extractive_capital_risk_count`,
  `governance_representation_coverage_pct`,
  `land_stewardship_commitment_count`) for implementation in a separate
  focused PR. `pseudonymous_participation_enabled` and
  `landlord_dependency_risk_level` are selected in
  [governance, risk-level and tCO2e family proposal](metric-governance-risk-tco2e-family-proposal.md)
  pending implementation.
- **`operator_time_reclaimed_hours`:** existing `hours` unit, scale 4
  half-even; u64 `baseline_hours_scaled` and `observed_hours_scaled` in
  exact `10^-4` hours; compute baseline minus observed; reject observed
  greater than baseline (negative result; seed validation `value >= 0`) and
  output overflow; result non-negative.
- **`field_reporting_burden_reduction_pct`:** existing `percent` unit,
  scale 4 half-even; u64 `baseline_hours_scaled` and
  `observed_hours_scaled` in exact `10^-4` hours; compute
  `(baseline - observed) / baseline * 100`; reject baseline equal to zero,
  result outside `-100..100`, and overflow; signed result.
- **`aligned_capital_share_pct`:** existing `percent` unit, scale 2
  half-even; u64 `aligned_or_conditional_assessment_count` and
  `total_assessment_count`; reject total count zero or aligned count greater
  than total; result `0..100`.
- **`extractive_capital_risk_count`:** existing `count` unit, scale 0
  pass-through of u64 `published_extractive_capital_risk_count`; reject
  output overflow.
- **`governance_representation_coverage_pct`:** existing `percent` unit,
  scale 2 half-even; u64 `represented_group_count` and
  `target_group_count`; reject target count zero or represented count greater
  than target; result `0..100`. Source assembly derives target groups (for
  example represented plus missing) and owns the legacy 75%-stored mismatch
  and privacy-safe representation rules.
- **`land_stewardship_commitment_count`:** existing `count` unit, scale 0
  pass-through of u64 `published_land_stewardship_commitment_count`; reject
  output overflow.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  aggregates; no new ICP core source records, schema changes, public service
  methods, import or reports; no new `MetricUnit`; seed published/evidence/
  summary/privacy/public-record/period inclusion rules remain source-assembly
  responsibilities; existing metric replay/conflict, independent human
  verification, self-verification denial, consent/public-summary publication,
  paging, cross-tenant isolation and retention gates apply unchanged. Private
  labor data, raw identity/protected-class details, private terms and
  unsupported ownership claims remain excluded from public claims. No legacy
  deletion and the Metrics domain is not retired.

## Formula implementation (19 Dec 2026)

- `kokonut-metric` closed registry adds six v1 `FormulaId`/`FORMULA_SPECS`
  entries: `OperatorTimeReclaimedHours` (`operator_time_reclaimed_hours`,
  hours scale 4), `FieldReportingBurdenReductionPct`
  (`field_reporting_burden_reduction_pct`, percent scale 4 half-even signed
  `-100..100`), `AlignedCapitalSharePct` (`aligned_capital_share_pct`,
  percent scale 2 half-even), `ExtractiveCapitalRiskCount`
  (`extractive_capital_risk_count`, count scale 0),
  `GovernanceRepresentationCoveragePct`
  (`governance_representation_coverage_pct`, percent scale 2 half-even) and
  `LandStewardshipCommitmentCount`
  (`land_stewardship_commitment_count`, count scale 0).
- `MetricInputPayload` adds the six fixed-point aggregate inputs with
  zero-denominator, above-total, range and overflow rejection, canonical JSON
  input keys and SHA-256 input digests; no new `MetricUnit` and no new public
  service method is added (222 core methods unchanged). Candid/meta and
  generated TypeScript bindings are synced.
- Python-reference differential fixture grows to 180 cases (18 batch-four
  cases covering all six commons-liberation formulas);
  `cargo test --locked -p kokonut-metric` passes 24 unit + 1 differential
  test.
- Core PocketIC test
  `metric_batch_four_matches_confirmed_metadata_and_public_gates` covers all
  six batch-four formulas, replay/conflict, independent review, public gate,
  invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **3938.3 KiB** (4,032,852 bytes; **157.7 KiB** headroom under the unchanged 4096 KiB budget), SHA-256 `b3ddaacac1acd0223c2cda69baf4fd6dc303a2e37aff61ffdc7650f989db7ce1`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut-metric`
  (24 unit + 1 differential), `python3 -m pytest
  tests/test_icp_metric_fixtures.py tests/test_icp_contract.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 with all eight manifest/contract artifacts valid, **222 core service methods**, full Rust/PocketIC suite including batch-four acceptance tests, and **152 upgrade tests passed (3 ignored)**.

## Non-claims

- This formula implementation does not add source records, schema, import,
  public report, retention policy, legacy deletion or domain retirement.
- No formula, unit mapping, encoding, scale, rounding, confidence/verification
  threshold, consent, period or threshold is inferred.
