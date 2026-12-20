# Demand analysis metric family scope proposal (OD-03)

**Status:** owner-selected documentation-only scope record (19 Dec 2026);
**four arithmetic formulas are selected with metadata confirmed, three
complex keys are deferred, no formula is implemented yet, and the Metrics
domain remains evidence-collection / owner decision pending.** This document
records source facts, owner questions and confirmed decisions for this focused
OD-03 family.

Source references: `schemas/seeds/069_demand_analysis.sql`,
`schemas/postgres/069_demand_analysis.sql`,
`services/analytics/demand.py`,
`tests/test_demand_analysis.py`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the seven seeded metrics in
`schemas/seeds/069_demand_analysis.sql`. All seven are manifest class B
(source record present; owner metadata pending), `not_ported`, and have no
legacy `services/metrics/calculators` module in the manifest.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|
| `demand_coverage_pct` | `confirmed_demand_tonnes / projected_production_tonnes * 100` | percentage | `0 <= value <= 100` | `production_market_match`, `demand_forecast`, `forecast_output` |
| `buyer_pipeline_value` | `SUM(price_offered * quantity_requested) WHERE commitment_level IN ('firm', 'probable') AND status != 'rejected'` | currency | `value >= 0` | `buyer_demand_signal` |
| `market_penetration_pct` | `achieved_revenue / som_value * 100` | percentage | `0 <= value <= 100` | `market_size_estimate`, `sales_event` |
| `demand_supply_gap_tonnes` | `total_demand_tonnes - projected_production_tonnes` | tonnes | `[]` (no seed bound) | `production_market_match` |
| `buyer_retention_rate` | `COUNT(buyers_active_both_periods) / COUNT(buyers_active_prior_period) * 100` | percentage | `0 <= value <= 100` | `sales_event`, `partner` |
| `demand_seasonality_index` | `max_monthly_avg / min_monthly_avg` | ratio | `value >= 1` | `demand_trend` |
| `buyer_diversification_score` | `(1 - SUM(share_i^2)) * 100` | score | `0 <= value <= 100` | `sales_event`, `partner` |

Seed-record facts across the seven definitions:

- All seven seed `version = 1`, `active = TRUE`, owner `Demand Analytics
  Guild`, data type `numeric`, and deprecation policy "Supersede through
  metric_version before changing public interpretation."
- Update frequencies: `demand_coverage_pct`, `buyer_pipeline_value` and
  `demand_supply_gap_tonnes` weekly; `market_penetration_pct`,
  `buyer_retention_rate` and `buyer_diversification_score` monthly;
  `demand_seasonality_index` quarterly.
- Seed inclusion/exclusion rules:
  - `demand_coverage_pct`: only verified/published match records; exclude
    exploratory buyer signals;
  - `buyer_pipeline_value`: only firm and probable signals; exclude
    exploratory and possible signals;
  - `market_penetration_pct`: only verified market size estimates; exclude
    none;
  - `demand_supply_gap_tonnes`: only verified match records; exclude none;
  - `buyer_retention_rate`: only verified/published sales; exclude one-time
    buyers;
  - `demand_seasonality_index`: only verified trend analysis with 12+ months
    data; exclude none;
  - `buyer_diversification_score`: only verified/published sales; exclude
    none.
- No per-formula ICP formula version, unit scale, rounding mode,
  zero-denominator behavior, period semantics, evidence/consent/verification/
  publication/retention rules are recorded in the seed; those remain owner
  inputs.

## Legacy source/schema facts

- `schemas/postgres/069_demand_analysis.sql` defines:
  - `buyer_demand_signal` with `buyer_type`, `signal_type`,
    `quantity_requested NUMERIC(12,4)`, `price_offered NUMERIC(12,4)`,
    `currency` default `USD`, `commitment_level` vocabulary
    `firm/probable/possible/exploratory`, status vocabulary
    `draft/submitted/verified/published/rejected`, and public view
    `v_public_buyer_demand_signals` filtering status to verified/published;
  - `market_size_estimate` with `tam_value`/`sam_value`/`som_value`
    `NUMERIC(15,2)`, `market_penetration_pct NUMERIC(8,4)`, statuses
    `draft/submitted/verified/published`, and public view
    `v_public_market_size_estimates` filtering verified/published;
  - `demand_trend` with seasonal/trend/moving-average fields,
    `avg_monthly_demand NUMERIC(12,4)`, `peak_month`, `trough_month`,
    `data_points`, statuses `draft/submitted/verified/published`, and public
    view `v_public_demand_trends` filtering verified/published;
  - `production_market_match` with `projected_production_tonnes`,
    `confirmed_demand_tonnes`, `pipeline_demand_tonnes`,
    `total_demand_tonnes`, `supply_demand_gap_tonnes NUMERIC(12,4)`,
    `gap_pct NUMERIC(8,4)`, `demand_coverage_pct NUMERIC(8,4)`, statuses
    `draft/submitted/verified/published`, and public view
    `v_public_production_market_match` filtering verified/published;
  - `demand_forecast` and `buyer_segment` tables define forecast and segment
    evidence used by the source rules; no public-view gate beyond their status
    vocabularies is inferred for these metric formulas.
- `services/analytics/demand.py` computes demand forecasts, market sizing
  aggregates, demand trends (seasonal indices, moving averages, coefficient of
  variation), buyer segmentation, and production-market matches. Its
  `compute_production_market_match` uses confirmed firm+probable demand,
  pipeline possible+exploratory demand, `total_demand = confirmed + pipeline`,
  `gap = total_demand - projected`, and coverage
  `confirmed / projected * 100` with a zero-production fallback; its
  `compute_market_sizing` reads stored penetration values rather than deriving
  them. It does not define canonical ICP formulas for all seven metrics; the
  seed's `demand_seasonality_index` max/min ratio and buyer HHI inverse are not
  implemented as Python calculators.
- `tests/test_demand_analysis.py` asserts schema/seed existence and mock
  analytics behavior (including empty cases and selected market-sizing sums);
  it does not assert formula value cases for these seven metrics.

## Candidate scope questions (owner confirmation required)

1. **Family scope and order:** implement all seven keys as one focused family,
   or split out/defer `buyer_diversification_score` (share input semantics),
   `demand_seasonality_index` (12-month max/min aggregation) and/or
   `buyer_pipeline_value` (multi-row sum/currency aggregation)?
2. **Exact formulas and versions:** confirm the canonical expression, formula
   version and input representation for each key, including whether
   `buyer_pipeline_value` receives an already summed integer amount or
   price-times-quantity components, whether `buyer_diversification_score`
   receives buyer revenue shares or counts, and whether
   `demand_supply_gap_tonnes` may be negative.
3. **Unit, scale and rounding:** the seed records unit only; confirm each
   ratio/percentage/currency/tonnes/score scale and rounding mode; confirm
   currency input representation (for example integer USD cents or another
   fixed unit) and that no currency conversion is inferred.
4. **Zero and edge behavior:** confirm handling for zero denominators
   (`projected_production_tonnes`, `som_value`,
   `buyers_active_prior_period`, `min_monthly_avg`), missing values,
   negative gap/savings values, share-sum validation, and overflow; state
   explicitly whether zero denominators reject as `InvalidInput` or return
   null.
5. **Period, source and inclusion semantics:** confirm period start/end,
   aggregation, verified/published source states, firm/probable versus
   possible/exploratory signal inclusion, prior/current buyer retention
   periods, 12+ month trend eligibility, and how existing metric period/evidence
   fields map to these source rules. No period or threshold is inferred.
6. **Evidence, privacy and gates:** confirm evidence/provenance requirements,
   consent/public-summary eligibility, independent verification, reject/rework,
   replay/conflict, paging, cross-tenant isolation, publication and retention
   for each key; existing metric kernel gates are not assumed to define
   per-key metadata.
7. **Source-record scope:** none of the seven has an ICP source record today;
   confirm whether bounded core source records are needed for inputs (and, if
   so, their minimal fields/bounds/authorization) or whether formula ports
   should start with caller-supplied aggregate values/counts only. No schema,
   bindings, storage layout, report or legacy deletion is proposed here.

## Owner decisions recorded 19 Dec 2026

- **Family scope:** owner selected the four arithmetic keys
  (`demand_coverage_pct`, `market_penetration_pct`,
  `demand_supply_gap_tonnes`, `buyer_retention_rate`) for implementation in
  a separate focused PR. `buyer_pipeline_value`,
  `demand_seasonality_index` and `buyer_diversification_score` are deferred
  pending input/aggregation/currency/share semantics; no formula is invented
  for them.
- **`demand_coverage_pct`:** existing `percent` unit, scale 2 half-even; u64
  `confirmed_demand_tonnes_scaled` and
  `projected_production_tonnes_scaled` in exact `10^-4` tonnes; compute
  confirmed / projected * 100; reject zero production, confirmed greater than
  projected (result >100), and overflow; result `0..100`.
- **`market_penetration_pct`:** existing `percent` unit, scale 2 half-even;
  u64 `achieved_revenue_cents` and `som_value_cents`; compute achieved / SOM
  * 100; reject zero SOM, achieved greater than SOM (result >100), and
  overflow; result `0..100`.
- **`demand_supply_gap_tonnes`:** add new `MetricUnit::Tonnes` matching
  legacy unit `tonnes`; scale 4 half-even; u64
  `total_demand_tonnes_scaled` and `projected_production_tonnes_scaled` in
  exact `10^-4` tonnes; signed result `total - projected` (negative surplus
  allowed, no seed bound); reject output overflow.
- **`buyer_retention_rate`:** existing `percent` unit, scale 2 half-even; u64
  `buyers_active_both_periods` and `buyers_active_prior_period`; compute
  retained / prior * 100; reject zero prior count, retained greater than prior
  (result >100), and overflow; result `0..100`.
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  aggregates; no new ICP core source records, schema changes, public service
  methods, import or reports; seed inclusion/exclusion/status/source-table/
  period/evidence rules remain source-assembly responsibilities; existing
  metric replay/conflict, independent human verification, self-verification
  denial, consent/public-summary publication, paging, cross-tenant isolation
  and retention gates apply unchanged. No legacy deletion and the Metrics
  domain is not retired.

## Non-claims

- This owner-selected scope record does not implement code, schema, formulas,
  Candid/bindings, import, public report, retention policy, legacy deletion or
  domain retirement.
- No formula, unit scale, rounding, confidence/verification threshold, consent,
  period or threshold is inferred.
