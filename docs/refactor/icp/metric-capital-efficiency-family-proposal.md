# Capital efficiency and utility metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (19 Dec 2026) for the five
arithmetic formulas; **the five arithmetic formulas are implemented in
`kokonut-metric`, `capital_provider_utility_score` was selected with confirmed
metadata on 20 Dec 2026 in the [batch-six score
proposal](metric-score-batch-six-family-proposal.md) pending implementation,
and the Metrics domain remains evidence-collection / owner decision pending.**
This document records source facts, owner questions, confirmed decisions and
implementation evidence for the focused OD-03 family.

Source references: `schemas/seeds/037_capital_efficiency_and_utility.sql`,
`schemas/postgres/036_capital_efficiency_and_utility.sql`,
`schemas/postgres/070_financial_enhancements.sql`,
`services/agents/capital_efficiency_agent.py`,
`dashboards/metabase/sql/32_capital_efficiency.sql`,
`dashboards/metabase/sql/33_governance_throughput.sql`,
`dashboards/metabase/sql/34_capital_provider_utility.sql`,
`tests/test_capital_efficiency.py`,
`docs/capital-efficiency.md`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the six seeded metrics in
`schemas/seeds/037_capital_efficiency_and_utility.sql`. All six are manifest
class B (source record present; owner metadata pending), `not_ported`, and have
no legacy `services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|
| `capital_efficiency_usd_per_output` | `gross_output_value_usd / capital_deployed_usd` | ratio | `capital_deployed_usd > 0`, `value >= 0` | `capital_efficiency_scenario` |
| `regenerative_cost_savings_pct` | `(baseline_cost_usd - observed_cost_usd) / baseline_cost_usd * 100` | percentage | `-100 <= value <= 100`, `baseline_cost_usd > 0` | `regenerative_efficiency_observation`, `farm_practice_event` |
| `practice_payback_months` | `implementation_cost_usd / monthly_savings_or_incremental_value` | months | `value >= 0`, `assumptions documented` | `regenerative_efficiency_observation` |
| `governance_decision_latency_days` | `decision_at - proposal_created_at` | days | `value >= 0`, `proposal_code present` | `governance_throughput_observation`, `governance_event`, `dao_proposal` |
| `capital_leverage_ratio` | `(gross_output_value_usd + public_goods_value_usd) / capital_deployed_usd` | ratio | `capital_deployed_usd > 0`, `value >= 0` | `capital_efficiency_scenario` |
| `capital_provider_utility_score` | `Reviewer-normalized 0-10 scenario score` | score_0_10 | `0 <= value <= 10`, `limitations present` | `capital_provider_utility_scenario` |

Seed-record facts across the six definitions:

- All six seed `version = 1`, `active = TRUE`, data type `numeric`, and
  deprecation policy "Supersede through metric_version before changing public
  interpretation."
- `governance_decision_latency_days` is monthly and owned by `Governance
  Guild`; the other five are quarterly and owned by `Finance Guild`.
- Seed inclusion/exclusion rules:
  - `capital_efficiency_usd_per_output`: use published scenarios with
    documented assumptions; exclude draft scenarios and guaranteed-return claims;
  - `regenerative_cost_savings_pct`: use reviewed baseline and observed cost
    records; exclude observations without baseline context;
  - `practice_payback_months`: use documented implementation cost and
    conservative benefit assumptions; exclude payback claims without limitations;
  - `governance_decision_latency_days`: use proposal creation and execution
    timestamps from governed records; exclude private off-platform discussions
    without timestamps;
  - `capital_leverage_ratio`: use public-safe scenario values and documented
    assumptions; exclude private capital terms and unsupported multiplier claims;
  - `capital_provider_utility_score`: use published public-safe utility
    scenarios with limitations; exclude securities-style guaranteed-return claims.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, evidence/consent/verification/
  publication/retention rules are recorded in the seed; those remain owner
  inputs.

## Legacy source/schema facts

- `schemas/postgres/036_capital_efficiency_and_utility.sql` defines:
  - `capital_efficiency_scenario` with `period_start`/`period_end`,
    `capital_deployed_usd NUMERIC(18,2) NOT NULL` and non-negative gross/net/
    public-goods values, stored `capital_leverage_ratio NUMERIC(12,4)`, status
    vocabulary `draft/submitted/verified/published/rejected`, scenario type
    vocabulary, and public views requiring `status = 'published'`,
    `evidence_maturity >= 3`, non-empty `public_summary`, and a verified/published
    `farm_registry_record` for the location; migration `070` adds
    `irr_pct`, `npv_usd` and `discount_rate_pct` columns outside this six-key
    candidate set;
  - `regenerative_efficiency_observation` with `baseline_cost_usd`,
    `observed_cost_usd`, `incremental_output_value_usd`,
    `implementation_cost_usd`, `cost_savings_pct NUMERIC(8,4)` constrained to
    `-100..100` when non-null, `payback_months NUMERIC(10,2)` constrained
    `>= 0` when non-null, status vocabulary and the same public-view gates;
  - `governance_throughput_observation` with `proposal_code`,
    `proposal_created_at`, `decision_at`, `executed_at`,
    `decision_latency_days`/`execution_latency_days NUMERIC(10,2)`,
    `decision_result` vocabulary
    `approved/rejected/cancelled/deferred/executed/unknown`, status vocabulary
    and public-view gates;
  - `capital_provider_utility_scenario` with `capital_amount_usd`,
    non-negative expected financial/public-goods/verification/payback fields,
    `utility_score NUMERIC(5,2)` constrained to `0..10` when non-null,
    `limitations TEXT[]`, provider type vocabulary, status vocabulary and
    public-view gates.
- `services/agents/capital_efficiency_agent.py` reads the four public views
  for synthesis and computes an average of stored `decision_latency_days`
  (rounded 2) for its summary; it does not define or compute these six metric
  formulas and is not a formula calculator.
- The Metabase dashboards select stored scenario/observation fields; they do not
  define these metric formulas.
- `tests/test_capital_efficiency.py` asserts schema/seed/view/dashboard
  existence, public-view gates, agent synthesis fixture behavior and bounded
  source references; it does not assert formula value cases for these six
  metrics.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement all six keys as one focused family, or
   split out/defer `capital_provider_utility_score` (its seed formula is a
   qualitative reviewer-normalized score rather than an arithmetic expression)
   and/or `governance_decision_latency_days` (timestamp-difference semantics
   need an exact timestamp input and day conversion decision)?
2. **Exact formulas and versions:** confirm the canonical expression, formula
   version and input representation for each key, including whether
   `regenerative_cost_savings_pct` supports negative values (seed bound
   `-100..100`) and whether `practice_payback_months` uses
   `monthly_savings_or_incremental_value` as a single caller-supplied aggregate
   or combines savings and incremental output.
3. **Unit, scale and rounding:** the seed records unit only; confirm each ratio
   scale/rounding, percentage scale/rounding, months scale/rounding, days
   scale/rounding, score scale/rounding, and whether USD amounts are represented
   as integer cents or another fixed unit with no conversion.
4. **Zero and edge behavior:** confirm handling for zero denominators
   (`capital_deployed_usd`, `baseline_cost_usd`,
   `monthly_savings_or_incremental_value`), missing timestamps or
   observations, values at bounds and overflow; state explicitly whether zero
   denominators reject as `InvalidInput` or return null.
5. **Period, source and inclusion semantics:** confirm period start/end,
   aggregation, published/verified source states, baseline/observed cost pairing,
   governance timestamp choice (decision vs execution), limitations/assumptions
   evidence rules, and whether `farm_registry_record` public-view gating maps to
   existing metric consent/public-summary gates. No period or threshold is
   inferred from this proposal.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, independent verification, reject/rework,
   replay/conflict, paging, cross-tenant isolation, publication and retention
   for each key; existing metric kernel gates are not assumed to define
   per-key metadata.
7. **Source-record scope:** none of the six has an ICP source record today;
   confirm whether bounded core source records are needed for inputs (and, if
   so, their minimal fields/bounds/authorization) or whether formula ports
   should start with caller-supplied aggregate values/counts only. No schema,
   bindings, storage layout, report or legacy deletion is proposed here.

## Owner decisions recorded 19 Dec 2026

- **Family scope:** owner selected the five arithmetic keys
  (`capital_efficiency_usd_per_output`, `capital_leverage_ratio`,
  `regenerative_cost_savings_pct`, `practice_payback_months`,
  `governance_decision_latency_days`) for implementation in a separate focused
  PR. `capital_provider_utility_score` is deferred pending exact normalization
  metadata; no score formula or input is invented.
- **`capital_efficiency_usd_per_output`:** add new `MetricUnit::Ratio`
  matching legacy unit `ratio`; scale 4, half-even rounding; u64
  `gross_output_value_cents` / `capital_deployed_cents`; reject zero capital
  and overflow.
- **`capital_leverage_ratio`:** `ratio` scale 4 half-even; u64
  `gross_output_value_cents`, `public_goods_value_cents` and
  `capital_deployed_cents`; compute `(gross + public_goods) / capital`;
  reject zero capital, above-u64 sum overflow and output overflow.
- **`regenerative_cost_savings_pct`:** existing `percent` unit, scale 2
  half-even; u64 `baseline_cost_cents` and `observed_cost_cents`; compute
  `(baseline - observed) / baseline * 100`; reject zero baseline, result
  outside `-100..100` inclusive and overflow.
- **`practice_payback_months`:** existing `months` unit, scale 4 half-even;
  u64 `implementation_cost_cents` / `monthly_savings_or_incremental_value_cents`
  where the denominator is a single caller-supplied aggregate; reject zero
  denominator and overflow.
- **`governance_decision_latency_days`:** existing `days` unit, scale 4
  half-even; averaged latency from u64 `decision_count` and
  `total_elapsed_seconds` (`total_elapsed_seconds * 10000 / (decision_count *
  86400)`); reject zero count and overflow.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  aggregates; no new ICP core source records, schema changes, public service
  methods, import or reports; seed status/assumption/limitation/source-assembly
  facts remain source-assembly responsibilities; existing metric replay/conflict,
  independent human verification, self-verification denial, consent/public-summary
  publication, paging, cross-tenant isolation and retention gates apply
  unchanged. No legacy code, data or reports are deleted and the Metrics domain
  is not retired.

## Batch-six owner selection (20 Dec 2026)

Owner selected the previously deferred `capital_provider_utility_score` with
confirmed metadata in the [batch-six score
proposal](metric-score-batch-six-family-proposal.md); implementation is
pending a separate focused PR and reuses the existing `MetricUnit::Score0To10`
scale 1 stored-score pass-through contract.

## Formula implementation (19 Dec 2026)

- `kokonut-metric` closed registry adds `MetricUnit::Ratio` (`ratio`) and five
  v1 `FormulaId`/`FORMULA_SPECS` entries: `CapitalEfficiencyUsdPerOutput`
  (`capital_efficiency_usd_per_output`, ratio scale 4 half-even),
  `RegenerativeCostSavingsPct` (`regenerative_cost_savings_pct`, percent
  scale 2 half-even signed `-100..100`), `PracticePaybackMonths`
  (`practice_payback_months`, months scale 4 half-even),
  `GovernanceDecisionLatencyDays` (`governance_decision_latency_days`, days
  scale 4 half-even) and `CapitalLeverageRatio` (`capital_leverage_ratio`,
  ratio scale 4 half-even).
- `MetricInputPayload` adds the five fixed-point aggregate inputs with
  zero-denominator/sum-overflow/range/overflow rejection and canonical JSON
  input keys/digests; no new public service method is added (218 core methods
  unchanged). Candid/meta and generated TypeScript bindings are synced.
- Python-reference differential fixture grows to 125 cases (30 batch-one cases
  covering all ten batch-one formulas including 14 capital-efficiency cases);
  `cargo test --locked -p kokonut-metric` passes 21 unit + 1 differential test.
- Core PocketIC test
  `metric_batch_one_matches_confirmed_metadata_and_public_gates` covers all ten
  batch-one formulas, including the five capital-efficiency formulas, replay,
  independent review, public gate, invalid inputs and upgrade persistence.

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
