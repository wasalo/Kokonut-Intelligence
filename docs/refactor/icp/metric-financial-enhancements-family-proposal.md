# Financial enhancements metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (23 Dec 2026); **three legacy
`070_financial_enhancements.sql` formulas (`irr_pct`, `npv_usd`,
`modified_irr_pct`) are implemented in `kokonut-metric`, `discount_rate_pct`
remains separately implemented, `organic_readiness_score` is selected in
[organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md)
pending implementation, the remaining 10 keys still need metadata confirmation
or disposition, and the Metrics domain remains evidence-collection / owner
decision pending.** This document
records source facts, confirmed owner decisions and implementation evidence
for this focused OD-03 family.

Source references: `schemas/seeds/070_financial_enhancements.sql`,
`schemas/postgres/070_financial_enhancements.sql`,
`services/finance/return_calculator.py`,
`docs/refactor/icp/metric-organic-tree-financial-family-proposal.md`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is three formulas in `schemas/seeds/070_financial_enhancements.sql`.
At scope time all three were manifest class B (source record present; owner
metadata pending), `not_ported`, with no ICP formula entry. `discount_rate_pct`
from the same seed is already implemented separately.

| Metric key | Seed formula/expression | Seed unit | Seed validation tests | Seed source tables |
|---|---|---|---|---|
| `irr_pct` | `irr(cash_flow_series)` | percentage | `[]` (no seed bound) | `farm_launch_unit_economics`, `capital_efficiency_scenario` |
| `npv_usd` | `npv(discount_rate, cash_flow_series)` | currency | `[]` (no seed bound) | `farm_launch_unit_economics`, `capital_efficiency_scenario` |
| `modified_irr_pct` | `mirr(cash_flow_series, finance_rate, reinvestment_rate)` | percentage | `[]` (no seed bound) | `farm_launch_unit_economics`, `capital_efficiency_scenario` |

Seed and legacy facts:

- All four seed rows in 070 use `version = 1`, `active = TRUE`, quarterly
  frequency, data type `numeric`, owner `Finance Guild`, report usage
  `investment_analysis`/`financial_sustainability`, and deprecation policy
  "Supersede through metric_version before changing public interpretation."
- Inclusion for the three selected keys is "Only verified/published records
  with valid cash flow series". Exclusions: `irr_pct` excludes records with
  fewer than 2 non-zero cash flows; `npv_usd` and `modified_irr_pct` exclude
  records without discount rate. Seed descriptions mention Newton-Raphson for
  IRR and separating reinvestment and finance rates for MIRR.
- No per-formula ICP version, scale, rounding mode, period semantics,
  evidence/consent/verification/publication/retention metadata or edge
  behavior is recorded in the seed.
- `schemas/postgres/070_financial_enhancements.sql` adds `irr_pct NUMERIC(10,4)`,
  `npv_usd NUMERIC(18,2)`, `discount_rate_pct NUMERIC(8,4) DEFAULT 8.0`,
  `mirr_pct NUMERIC(10,4)` and `cash_flow_series JSONB` to
  `farm_launch_unit_economics`, and `irr_pct`/`npv_usd`/`discount_rate_pct` to
  `capital_efficiency_scenario` (no `mirr_pct` or `cash_flow_series` column);
  neither table enforces the seed exclusions or `0 < discount_rate_pct <= 50`;
  `modified_irr_pct` does not match the physical `mirr_pct` column name.
- `services/finance/return_calculator.py` implements floating-point
  Newton-Raphson IRR (guess 0.1, up to 1000 iterations, tolerance 1e-8,
  failure returning `None` when final NPV exceeds 1e-6), NPV summing
  `cf / (1 + discount_rate) ** t`, and MIRR separating negative cash flows
  discounted at `finance_rate` and positive cash flows compounded at
  `reinvestment_rate` using `(fv_positives / abs(pv_negatives)) ** (1 / n) - 1`.
  It rounds `irr_pct`/`mirr_pct` to 4 decimals and `npv_usd` to 2 decimals, has
  no sign-change, multiple-root or discount-rate `<= -1` guard, and
  `compute_investment_analysis` conflates decimal and percentage rate units.
- `discount_rate_pct` remains the separately implemented v1 Percent scale 4
  pass-through bounded `0 < value <= 50`; `organic_readiness_score` is selected
  in [organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md)
  pending implementation; the other remaining canonical keys stay outside this
  family.

## Owner decisions recorded 23 Dec 2026

- **Family scope:** owner selected `irr_pct`, `npv_usd` and `modified_irr_pct`
  for implementation in a separate focused PR using bounded signed USD-cent
  cash-flow vectors and exact rational arithmetic with half-even final rounding
  (no floating-point computation).
- **Cash-flow input:** all three take a signed USD-cent vector
  `cash_flow_series_cents` (period 0 first) with length 2..=6 and at least 2
  non-zero values; source assembly owns series selection, period frequency,
  verified/published filtering and evidence; out-of-range lengths or invalid
  sign patterns reject as `InvalidInput`; arithmetic overflow rejects.
- **`npv_usd`:** reuse existing `MetricUnit::Usd` (code `USD`, scale 2) with
  `discount_rate_pct_scaled` in existing Percent scale 4 bounded
  `0 < rate <= 50.0000%` (`0 < scaled <= 500_000`); compute exact
  `sum cf_t / (1+r)^t` with `r = discount_rate_pct_scaled / 1_000_000`, round
  half-even to USD cents scale 2; negative and zero results allowed; overflow
  rejects.
- **`irr_pct`:** reuse existing `MetricUnit::Percent` (code `percent`, scale 4);
  require the standard investment pattern (period 0 negative, later periods
  non-negative, at least one positive) so the root above `-100%` is unique;
  find the exact root in `[-99.9999%, 1000.0000%]` percent (scaled
  `-999_999..=10_000_000`) and round half-even to scale 4; reject out-of-range
  roots or overflow.
- **`modified_irr_pct`:** reuse existing `MetricUnit::Percent` (code
  `percent`, scale 4) with `finance_rate_pct_scaled` and
  `reinvestment_rate_pct_scaled` both in existing Percent scale 4 bounded
  `0 < rate <= 50.0000%` (`0 < scaled <= 500_000`); require at least one
  negative and one positive cash-flow value; compute exact
  `(FV_positives / |PV_negatives|)^(1/n) - 1` with `n = length - 1` over
  `FV_positives = sum cf_t * (1 + reinvestment_rate)^(n - t)` for positive
  flows and `PV_negatives = sum cf_t / (1 + finance_rate)^t` for negative
  flows, round half-even to scale 4; reject roots outside `[-99.9999%,
  1000.0000%]` or overflow.
- **Source-record scope and gates:** formula-only caller-supplied series/rates;
  no new ICP core source records, schema changes, public service methods,
  import or reports; existing metric replay/conflict, independent human
  verification, self-verification denial, consent/public-summary publication,
  paging, cross-tenant isolation and retention gates apply unchanged. Source
  table/column mapping, period/frequency selection, verified/published status
  filters, rate configuration, evidence and report semantics remain
  source-assembly responsibilities. No legacy deletion and the Metrics domain
  is not retired.
- **Deferred keys:** `organic_readiness_score` is selected in
  [organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md)
  pending implementation; the remaining 10 keys still need owner metadata or
  disposition; `discount_rate_pct` remains the separately implemented
  configuration pass-through.

## Formula implementation (23 Dec 2026)

- `kokonut-metric` closed registry adds three v1 `FormulaId`/`FORMULA_SPECS`
  entries using existing `MetricUnit::Usd` (code `USD`, scale 2) for `npv_usd`
  and existing `MetricUnit::Percent` (code `percent`, scale 4) for `irr_pct`
  and `modified_irr_pct`; exact rational arithmetic uses pinned
  `num-bigint =0.4.8` / `num-traits =0.2.19` workspace dependencies (already
  present in the lock; `Cargo.lock` adds only the metric dependency edge).
- `MetricInputPayload` adds three aggregate inputs with bounded
  `cash_flow_series_cents` vectors (length 2..=6, at least 2 non-zero values),
  rate bounds, sign-pattern/range/overflow rejection, canonical JSON array of
  decimal strings and SHA-256 input digests; no new public service method (226
  core methods unchanged). Candid/meta and generated TypeScript bindings are
  synced.
- Python-reference differential fixture grows to 373 cases (17 financial
  cases covering all three formulas); `cargo test --locked -p kokonut-metric`
  passes 38 unit + 1 differential test.
- Core PocketIC test
  `metric_batch_eighteen_matches_confirmed_metadata_and_public_gates` covers
  all three batch-eighteen formulas, replay/conflict, independent review,
  public gate, invalid inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4403.2 KiB**
  (4,508,909 bytes; **716.8 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `a6896765142f682da9bf44273927ff945c8d85990209ffaf3c20652a02b72334`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut-metric --tests -- -D warnings`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p
  kokonut-metric` (38 unit + 1 differential), `python3 -m pytest
  tests/test_icp_contract.py tests/test_icp_metric_fixtures.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (226
  core service methods, batch-eighteen metric test passed, 166 upgrade tests
  passed (3 ignored)).

## Non-claims

- This owner-selected scope record does not implement code, schema, formulas,
  Candid/bindings, import, public report, retention policy, legacy deletion or
  domain retirement.
- No formula, unit conversion, unit scale, rounding, confidence/verification
  threshold, consent, period or threshold is inferred beyond the recorded
  owner decisions.
