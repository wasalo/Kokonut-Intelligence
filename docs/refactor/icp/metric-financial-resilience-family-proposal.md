# Financial resilience metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (18 Dec 2026) for five formulas;
**five formulas selected and metadata confirmed, all five implemented in
`kokonut-metric`; `scaling_readiness_score` was selected with confirmed
metadata on 20 Dec 2026 in the [batch-six score
proposal](metric-score-batch-six-family-proposal.md) pending implementation,
and the Metrics domain remains evidence-collection / owner decision pending.**
This document records source facts, owner questions, confirmed decisions and
implementation evidence for the focused OD-03 family after the implemented
flow and bio-factory families.

Source references: `schemas/seeds/036_financial_resilience_and_scaling.sql`,
`schemas/postgres/035_financial_resilience_and_scaling.sql`,
`services/analytics/financial_sustainability.py`,
`dashboards/metabase/sql/28_financial_sustainability.sql`,
`tests/test_financial_resilience.py`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the six seeded metrics in
`schemas/seeds/036_financial_resilience_and_scaling.sql`. All six are manifest
class B (source record present; owner metadata pending), `not_ported`, and have
no legacy `services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed source tables | Seed inclusion / exclusion |
|---|---|---|---|---|
| `grant_dependency_pct` | `grants_received / total_inflows * 100` | percentage | `cash_flow_snapshot`, `capital_source` | Use verified cash-flow snapshots and active capital sources; exclude unverified pledged funding |
| `reinvestment_rate_pct` | `reinvestment_value / eligible_value_flowed * 100` | percentage | `value_flow_event`, `cash_flow_snapshot` | Use verified value-flow and cash-flow records; exclude grants unless explicitly reinvested after receipt |
| `public_goods_allocation_pct` | `public_goods_allocation / eligible_revenue * 100` | percentage | `cash_flow_snapshot`, `value_flow_event`, `farm_registry_record` | Use verified allocations and published allocation policy; exclude informal commitments without source records |
| `sustainability_runway_months` | `running_balance / monthly_net_burn` | months | `cash_flow_snapshot`, `financial_sustainability_plan` | Use verified cash-flow snapshots and published sustainability plans; exclude restricted funds unavailable for operations |
| `risk_mitigation_coverage_pct` | `mitigated_material_risks / material_risks * 100` | percentage | `risk_mitigation_register` | Use published register entries with owner and review cadence; exclude draft or rejected risks |
| `scaling_readiness_score` | `Roadmap evidence normalized to 0-10` | score_0_10 | `scaling_roadmap_milestone`, `financial_sustainability_plan`, `risk_mitigation_register` | Use published roadmap milestones and risk gates; exclude unsupported unlimited-scaling claims |

Seed-record facts across the six definitions:

- All six seed `version = 1`, `active = TRUE`, quarterly frequency,
  data type `numeric`/`percentage`, owner `Finance Guild` (except
  `risk_mitigation_coverage_pct` and `scaling_readiness_score`, owned by
  `Governance Guild`), and deprecation policy "Supersede through metric_version
  before changing public interpretation."
- Seed validation tests:
  - `grant_dependency_pct`: `0 <= value <= 100`, `total_inflows > 0`;
  - `reinvestment_rate_pct`: `0 <= value <= 100`, verified flows only;
  - `public_goods_allocation_pct`: `0 <= value <= 100`, source allocation present;
  - `sustainability_runway_months`: `value >= 0`, assumptions documented;
  - `risk_mitigation_coverage_pct`: `0 <= value <= 100`, `owner_role` present;
  - `scaling_readiness_score`: `0 <= value <= 10`, risk gates documented.
- No per-formula ICP formula version, unit scale, rounding mode, zero-denominator
  behavior, period semantics, evidence/consent/verification/publication/retention
  rules are recorded in the seed; those remain owner inputs.

## Legacy source/schema facts

- `schemas/postgres/035_financial_resilience_and_scaling.sql` defines:
  - `financial_sustainability_plan` with `grant_dependency_pct`,
    `reinvestment_pct`, `public_goods_allocation_pct` as
    `NUMERIC(7,4)` constrained to `0..100` when non-null, and `runway_months`
    as `NUMERIC(8,2)`; statuses `draft/submitted/verified/published/rejected`
    and `sustainability_status` vocabulary `draft/grant_dependent/transitioning/self_sustaining/surplus_generating/needs_rework`;
  - `risk_mitigation_register` with `risk_category`, `likelihood`,
    `impact_level`, `mitigation_strategy`, `owner_role`,
    `review_cadence`, `residual_risk_level`, `review_date`,
    `next_review_date`, status, evidence maturity, metadata and source fields;
  - `scaling_roadmap_milestone` with `farm_model`, `planned_farm_count`,
    `capital_required_usd`, `partner_requirements`,
    `operational_dependencies`, `risk_gates`, `target_date`,
    `milestone_status` vocabulary and status fields;
  - public views require `status = 'published'`, `evidence_maturity >= 3`,
    non-empty `public_summary`, and an existing verified/published
    `farm_registry_record` for the location.
- `services/analytics/financial_sustainability.py` is a plan calculator that
  reads verified/published revenue and expense events, computes break-even,
  revenue trend, cost-efficiency ratio and cash-flow projection, and stores
  `runway_months` (rounded to 1 decimal) among plan fields. It does not compute
  `grant_dependency_pct`, `reinvestment_rate_pct`,
  `public_goods_allocation_pct`, `risk_mitigation_coverage_pct` or
  `scaling_readiness_score`; its derived break-even/efficiency/status thresholds
  are legacy helper facts, not one of these six seeded metric keys.
- The dashboard SQL selects stored plan fields from the public view; it does not
  define these metric formulas.
- `tests/test_financial_resilience.py` asserts schema/seed/dashboard existence,
  constraint text and agent/report fixture behavior; it does not assert formula
  value cases for these six metrics.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement all six keys as one focused family, or
   split out/defer `scaling_readiness_score` (its seed formula is a qualitative
   0-10 normalization rather than an arithmetic formula) and possibly
   `sustainability_runway_months` if its source-record scope is separate?
2. **Exact formulas and versions:** confirm the canonical expression, formula
   version, input names/representation (integer counts, hundredths, USD cents,
   months) and whether any seed wording (for example "verified flows only" or
   "mitigated material risks") requires a precise counted-input definition.
3. **Unit, scale and rounding:** the seed records unit only; confirm each
   percent scale/rounding, runway-months scale/rounding, score scale/rounding,
   and whether negative values (for example a savings percentage) are excluded
   or allowed by a revised validation rule.
4. **Zero and edge behavior:** confirm handling for zero denominators
   (`total_inflows`, `eligible_value_flowed`, `eligible_revenue`,
   `monthly_net_burn`, `material_risks`), missing/blank inputs, and values at
   bounds; state explicitly whether zero denominators reject as `InvalidInput`
   or return null.
5. **Period, source and inclusion semantics:** confirm period start/end,
   aggregation, source record states (verified/published), grant reinvestment
   inclusion, restricted-fund exclusions, risk-register publication/owner/cadence
   criteria and roadmap risk-gate evidence rules. No period or threshold is
   inferred from this proposal.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, independent verification, reject/rework,
   replay/conflict, paging, cross-tenant isolation, publication and retention
   for each key; existing metric kernel gates are not assumed to define
   per-key metadata.
7. **Source-record scope:** none of the six has an ICP source record today;
   confirm whether bounded core source records are needed for inputs (and, if
   so, their minimal fields/bounds/authorization) or whether formula ports
   should start with caller-supplied counts/values only. No schema, bindings,
   storage layout, report or legacy deletion is proposed here.

## Owner decisions recorded 18 Dec 2026

- **Family scope:** owner selected the five arithmetic formula keys
  (`grant_dependency_pct`, `reinvestment_rate_pct`,
  `public_goods_allocation_pct`, `sustainability_runway_months`,
  `risk_mitigation_coverage_pct`) for implementation in a separate focused PR.
  `scaling_readiness_score` is deferred pending exact normalization metadata;
  no score formula or input is invented.
- **Percent formulas:** `grant_dependency_pct`, `reinvestment_rate_pct`,
  `public_goods_allocation_pct` and `risk_mitigation_coverage_pct` use the
  `percent` unit, scale 2, half-even rounding, and u64 seed-named numerator and
  denominator aggregate inputs. Reject numerator greater than total and zero
  denominator as `InvalidInput`; result range is `0-100`.
- **Runway formula:** `sustainability_runway_months` uses the `months` unit,
  scale 4, half-even rounding, u64 input cents `running_balance_cents` and
  `monthly_net_burn_cents`; reject zero monthly burn as `InvalidInput`, reject
  overflow, and require a non-negative result.
- **Source-record scope:** formula-only with caller-supplied aggregate inputs;
  no new core source records or public service methods are added.
- **Gates and semantics:** the seed inclusion/exclusion, source-table and
  period/evidence rules remain source-assembly facts; the existing metric
  replay/conflict, independent human verification, consent/public-summary,
  paging, cross-tenant isolation, publication and retention gates apply
  unchanged. No other metric metadata is inferred.

## Batch-six owner selection (20 Dec 2026)

Owner selected the previously deferred `scaling_readiness_score` with confirmed
metadata in the [batch-six score proposal](metric-score-batch-six-family-proposal.md);
implementation is pending a separate focused PR and reuses the existing
`MetricUnit::Score0To10` scale 1 stored-score pass-through contract.

## Formula implementation (18 Dec 2026)

- `kokonut-metric` closed registry adds `MetricUnit::Months` (months, scale 4)
  and five v1 `FormulaId`/`FORMULA_SPECS` entries:
  `GrantDependencyPct` (`grant_dependency_pct`, percent scale 2 half-even),
  `ReinvestmentRatePct` (`reinvestment_rate_pct`, percent scale 2 half-even),
  `PublicGoodsAllocationPct` (`public_goods_allocation_pct`, percent scale 2
  half-even), `SustainabilityRunwayMonths` (`sustainability_runway_months`,
  months scale 4 half-even) and `RiskMitigationCoveragePct`
  (`risk_mitigation_coverage_pct`, percent scale 2 half-even).
- `MetricInputPayload` adds `GrantDependency(GrantDependencyPctInput {
  grants_received, total_inflows })`,
  `ReinvestmentRate(ReinvestmentRatePctInput { reinvestment_value,
  eligible_value_flowed })`, `PublicGoodsAllocation(PublicGoodsAllocationPctInput
  { public_goods_allocation, eligible_revenue })`,
  `SustainabilityRunway(SustainabilityRunwayMonthsInput {
  running_balance_cents, monthly_net_burn_cents })` and
  `RiskMitigationCoverage(RiskMitigationCoveragePctInput {
  mitigated_material_risks, material_risks })`; canonical JSON input keys and
  SHA-256 input digests, zero-denominator and above-total rejection, zero-burn/overflow rejection
  and bounds reuse shared metric helpers.
- Candid (`kokonut_core.did`, `kokonut_core.meta.did`), generated TypeScript
  bindings and `icp-client` type exports are synced; no public service method is
  added (218 core methods unchanged).
- Python-reference differential fixture grows to 49 cases (13
  financial-resilience cases covering basic, half-even down/up, repeating and
  unit/scale cases); `cargo test --locked -p kokonut-metric` passes 17 unit + 1
  differential test and `python3 -m pytest tests/test_icp_metric_fixtures.py -q`
  passes.
- Core PocketIC test
  `financial_resilience_metrics_match_confirmed_metadata_and_public_gates`
  covers all five formulas, percent/months units and scales, replay/conflict,
  invalid zero denominator and above-total rejection, zero-burn rejection,
  self-verification denial, independent human verification, public
  verified+consent+summary gate and upgrade persistence (`list_metric_values`
  returns five values).
- Budget: manifest-equivalent `kokonut_core` Wasm is **3638.4 KiB**
  (3,725,688 bytes; **457.6 KiB** headroom under the unchanged 4096 KiB budget),
  SHA-256
  `d286469c4988ff64596e823ea49b6a79949a01b28f88937f9c6ca7bdd02d6806`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p kokonut_core
  --tests -- -D warnings`, `cargo test --locked -p kokonut-metric` (17 unit + 1
  differential), `python3 -m pytest tests/test_icp_metric_fixtures.py
  tests/test_icp_contract.py tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q`, frontend `npm run typecheck`
  and `npm test` (247 passed), `git diff --check`,
  `scripts/check-tracked-secrets.sh`, and full `./scripts/ci-icp-pocket-ic.sh`
  exit 0 with all eight manifest/contract artifacts valid, **218 core service
  methods**, and the full Rust/PocketIC suite including
  `financial_resilience_metrics_match_confirmed_metadata_and_public_gates` and
  **145 upgrade tests passed (3 ignored)**.

## Non-claims

- This proposal does not select the family, confirm metadata, implement code,
  schema, formulas, Candid/bindings, import, public report, retention policy,
  legacy deletion or domain retirement.
- No formula, unit scale, rounding, confidence/verification threshold, consent,
  period or threshold is inferred.
