# Holistic well-being and cultural capital metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (19 Dec 2026) for the three
arithmetic/count formulas; **the three arithmetic/count formulas are
implemented in `kokonut-metric`, the four deferred normalized score keys were
selected with confirmed metadata on 20 Dec 2026 in the [batch-six score
proposal](metric-score-batch-six-family-proposal.md) pending implementation,
and the Metrics domain remains evidence-collection / owner decision pending.**
This document records source facts, owner questions, confirmed decisions and
implementation evidence for this focused OD-03 family.

Source references: `schemas/seeds/035_holistic_wellbeing.sql`,
`schemas/postgres/034_holistic_wellbeing.sql`,
`services/agents/wellbeing_agent.py`,
`tests/test_holistic_wellbeing.py`,
`dashboards/metabase/sql/26_holistic_wellbeing.sql`,
`dashboards/metabase/sql/27_participatory_governance.sql`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the seven seeded metrics in
`schemas/seeds/035_holistic_wellbeing.sql`. All seven are manifest class B
(source record present; owner metadata pending), `not_ported`, and have no
legacy `services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables | Seed frequency |
|---|---|---|---|---|---|
| `operator_capability_score` | `Reviewed training, feedback, and practice records normalized to 0-10` | score_0_10 | `0 <= value <= 10`, `source records reviewed` | `wellbeing_metric_observation`, `stakeholder_feedback`, `stakeholder_outcome`, `farm_practice_event` | quarterly |
| `local_language_reporting_coverage` | `local_language_summaries_delivered / expected_operator_summaries * 100` | percentage | `0 <= value <= 100`, `language recorded` | `wellbeing_metric_observation`, `report_snapshot`, `stakeholder_feedback` | monthly |
| `community_trust_signal` | `Privacy-safe stakeholder feedback balance and review coverage normalized to 0-10` | score_0_10 | `0 <= value <= 10`, `privacy-safe aggregation` | `stakeholder_feedback`, `stakeholder_feedback_review`, `wellbeing_metric_observation` | quarterly |
| `worker_safety_signal` | `Safety observations and unresolved harm counts normalized to 0-10` | score_0_10 | `0 <= value <= 10`, `harms reviewed before public use` | `stakeholder_feedback`, `participatory_action_record`, `wellbeing_metric_observation` | quarterly |
| `training_access_hours` | `SUM(training_hours)` | hours | `value >= 0`, `source lineage present` | `labor_event`, `guild_contribution`, `wellbeing_metric_observation` | monthly |
| `benefit_distribution_transparency` | `Published benefit allocation evidence normalized to 0-10` | score_0_10 | `0 <= value <= 10`, `public summary present` | `value_flow_event`, `governance_event`, `participatory_action_record`, `wellbeing_metric_observation` | quarterly |
| `cultural_capital_activity_count` | `COUNT(cultural_context_record) WHERE status = published` | count | `value >= 0`, `public records consented` | `cultural_context_record` | quarterly |

Seed-record facts across the seven definitions:

- All seven seed `version = 1`, `active = TRUE`, owner `Impact Guild`
  except `benefit_distribution_transparency` (`Finance Guild`), data types
  `numeric`/`count`/`percentage`, and deprecation policy "Supersede through
  metric_version before changing public interpretation."
- Seed inclusion/exclusion rules:
  - `operator_capability_score`: reviewed or published aggregate records only;
    exclude raw private feedback from public reporting;
  - `local_language_reporting_coverage`: report delivery records and
    consent-safe feedback only; exclude private raw feedback text;
  - `community_trust_signal`: aggregate consent-safe feedback and review
    counts; exclude raw private feedback and household-level observations;
  - `worker_safety_signal`: reviewed safety and harm signals only; exclude
    unreviewed allegations from public claims;
  - `training_access_hours`: governed training or contribution records;
    exclude informal estimates without source notes;
  - `benefit_distribution_transparency`: published public-goods, value-flow
    and governance records; exclude private household-level distribution notes;
  - `cultural_capital_activity_count`: published consented public summaries
    only; exclude private cultural knowledge and non-consented stories.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, evidence/consent/verification/
  publication/retention rules are recorded in the seed; those remain owner
  inputs.

## Legacy source/schema facts

- `schemas/postgres/034_holistic_wellbeing.sql` defines:
  - `cultural_context_record` with `practice_type`, `stakeholder_group`,
    `language`, `public_summary`, `consent_given`, `consent_scope`,
    `is_public`, evidence hashes/URLs, evidence maturity and status
    `draft/submitted/verified/published/rejected`; the public-opt-in constraint
    requires `is_public = FALSE` or consent_given with `consent_scope` in
    `public_summary/public_quote/public_full`, published status and a non-empty
    public summary; public view `v_public_cultural_context_summary` also
    requires a verified/published `farm_registry_record`;
  - `wellbeing_metric_observation` with free-text `metric_key`,
    observation date, stakeholder group/language, `score_value NUMERIC(12,4)`,
    `count_value INTEGER`, optional `text_value`, `source_tables`,
    `source_record_ids`, evidence maturity and status vocabulary;
    `v_public_wellbeing_metric_summary` requires published status,
    `evidence_maturity >= 3` and a verified/published `farm_registry_record`;
  - `participatory_action_record` with feedback/metric-proposal/report
    references, `action_type`, `action_date`, `decision_status` vocabulary
    and status; `v_public_participatory_governance_summary` requires published
    status, non-empty public summary and a verified/published
    `farm_registry_record`.
- `services/agents/wellbeing_agent.py` reads the three public views for
  synthesis and language coverage counts; it does not define or compute these
  seven metric formulas. `tests/test_holistic_wellbeing.py` asserts schema,
  seed, public-view/consent gates, agent privacy behavior and report
  registration; it does not assert formula value cases for these seven metrics.
- The Metabase dashboards select public-safe stored fields/metric observations;
  they do not define these metric formulas.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement all seven keys as one focused family,
   or split out/defer the four qualitative normalized scores
   (`operator_capability_score`, `community_trust_signal`,
   `worker_safety_signal`, `benefit_distribution_transparency`), whose seed
   expressions are normalization narratives rather than exact arithmetic
   formulas, and/or `training_access_hours` depending on source-field mapping?
2. **Exact formulas, versions and normalization:** confirm canonical
   expressions, versions and inputs for each key; for normalized scores,
   confirm exact sub-scores/weights/caps/defaults (none is inferred from the
   seed), and for `training_access_hours`, `local_language_reporting_coverage`
   and `cultural_capital_activity_count`, confirm exact counted/summed inputs
   and source fields.
3. **Unit, scale and rounding:** confirm each percentage/score/hours/count
   scale and rounding mode, input representation, and validation bounds for
   all seven keys.
4. **Zero and edge behavior:** confirm handling for zero denominators
   (`expected_operator_summaries`), missing/private/consented data,
   unreviewed or draft records, negative values and overflow; state explicitly
   whether zero denominators reject as `InvalidInput` or return null.
5. **Period, source and inclusion semantics:** confirm period start/end,
   aggregation, verified/published/consented status filters, reviewed aggregate
   evidence, language/stakeholder scope, public-summary and farm-registry gates,
   and whether privacy-safe aggregation can produce a public metric from
   private feedback without exposing raw text. No threshold is inferred.
6. **Evidence, privacy and gates:** confirm evidence/provenance, consent,
   public-summary eligibility, independent verification, reject/rework,
   replay/conflict, paging, cross-tenant isolation, publication and retention
   for each key; existing metric kernel gates are not assumed to define
   per-key metadata. Raw private feedback/cultural knowledge must remain
   excluded from public claims.
7. **Source-record scope:** none of the seven has an ICP source record today;
   confirm whether bounded core source records are needed for inputs (and, if
   so, their minimal fields/bounds/authorization/privacy model) or whether
   formula ports should start with caller-supplied reviewed aggregates only.
   No schema, bindings, storage layout, report or legacy deletion is proposed
   here.

## Owner decisions recorded 19 Dec 2026

- **Family scope:** owner selected the three arithmetic/count keys
  (`local_language_reporting_coverage`, `training_access_hours`,
  `cultural_capital_activity_count`) for implementation in a separate focused
  PR. `operator_capability_score`, `community_trust_signal`,
  `worker_safety_signal` and `benefit_distribution_transparency` are deferred
  pending exact normalization/weights metadata; no score formula or input is
  invented.
- **`local_language_reporting_coverage`:** existing `percent` unit, scale 2
  half-even; u64 `local_language_summaries_delivered` and
  `expected_operator_summaries`; compute delivered / expected * 100; reject
  zero expected, delivered greater than expected (result >100), and overflow;
  result `0..100`.
- **`training_access_hours`:** add new `MetricUnit::Hours` matching legacy
  unit `hours`; scale 2 half-even; pass-through of u64
  `total_training_hours_hundredths` representing summed training hours in
  exact `10^-2` hours; reject output overflow.
- **`cultural_capital_activity_count`:** existing `count` unit, scale 0
  pass-through of u64 `published_cultural_context_record_count`; reject
  output overflow.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  aggregates; no new ICP core source records, schema changes, public service
  methods, import or reports; seed language/consent/public-record/source-lineage
  and inclusion/exclusion/period/evidence rules remain source-assembly
  responsibilities; existing metric replay/conflict, independent human
  verification, self-verification denial, consent/public-summary publication,
  paging, cross-tenant isolation and retention gates apply unchanged. Raw
  private feedback/cultural knowledge remains excluded from public claims. No
  legacy deletion and the Metrics domain is not retired.

## Batch-six owner selection (20 Dec 2026)

Owner selected the four previously deferred normalized score keys
(`operator_capability_score`, `community_trust_signal`,
`worker_safety_signal`, `benefit_distribution_transparency`) with confirmed
metadata in the [batch-six score proposal](metric-score-batch-six-family-proposal.md);
implementation is pending a separate focused PR and reuses the existing
`MetricUnit::Score0To10` scale 1 stored-score pass-through contract.

## Formula implementation (19 Dec 2026)

- `kokonut-metric` closed registry adds three v1 `FormulaId`/`FORMULA_SPECS`
  entries: `LocalLanguageReportingCoverage`
  (`local_language_reporting_coverage`, percent scale 2 half-even),
  `TrainingAccessHours` (`training_access_hours`, new
  `MetricUnit::Hours` matching legacy `hours`, scale 2 pass-through) and
  `CulturalCapitalActivityCount` (`cultural_capital_activity_count`, count
  scale 0 pass-through).
- `MetricInputPayload` adds the three fixed-point aggregate inputs with
  zero-denominator, above-total and overflow rejection, canonical JSON input
  keys and SHA-256 input digests; no new public service method is added
  (218 core methods unchanged). Candid/meta and generated TypeScript bindings
  are synced.
- Python-reference differential fixture grows to 146 cases (7 batch-two
  well-being cases covering all three well-being formulas);
  `cargo test --locked -p kokonut-metric` passes 22 unit + 1 differential
  test.
- Core PocketIC test
  `metric_batch_two_matches_confirmed_metadata_and_public_gates` covers all
  seven batch-two formulas, including the three well-being formulas,
  replay/conflict, independent review, public gate, invalid inputs and upgrade
  persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **3817.3 KiB** (3,908,920 bytes; **278.7 KiB** headroom under the unchanged 4096 KiB budget), SHA-256 `69e648a7091ea091e1c76ca514e8e9c91b82be33fdb2f28e17570213355af03e`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut-metric`
  (22 unit + 1 differential), `python3 -m pytest tests/test_icp_metric_fixtures.py
  tests/test_icp_contract.py tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 with all eight manifest/contract artifacts valid, **218 core service methods** and **150 upgrade tests passed (3 ignored)**.

## Non-claims

- This formula implementation does not add source records, schema, import,
  public report, retention policy, legacy deletion or domain retirement.
- No formula, normalization rule, unit scale, rounding, confidence/
  verification threshold, consent, period or threshold is inferred.
