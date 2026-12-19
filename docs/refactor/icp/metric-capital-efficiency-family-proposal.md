# Capital efficiency and utility metric family scope proposal (OD-03)

**Status:** documentation-only candidate proposal; **no owner selection or
metadata confirmation is recorded, no formula is implemented, and the Metrics
domain remains evidence-collection / owner decision pending.** This document
records source facts and owner questions for a possible next focused OD-03
family after the implemented flow, bio-factory and financial-resilience
families.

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

## Non-claims

- This proposal does not select the family, confirm metadata, implement code,
  schema, formulas, Candid/bindings, import, public report, retention policy,
  legacy deletion or domain retirement.
- No formula, unit scale, rounding, confidence/verification threshold, consent,
  period or threshold is inferred.
