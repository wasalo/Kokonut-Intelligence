# Legacy 000 currency metric family scope proposal (OD-03)

**Status:** owner-selected and implemented (22-23 Dec 2026); **the ten legacy
`000_metric_definitions.sql` currency keys are implemented in
`kokonut-metric`, four of the five remaining unported legacy 000 non-currency
keys are implemented in [legacy 000 non-currency family proposal](metric-legacy-000-non-currency-family-proposal.md)
and `wallet_retention` is selected in
[organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md)
pending implementation (the seed's other two, `loss_rate_pct` and
`soil_carbon_delta`, were already implemented), and the Metrics domain remains
evidence-collection / owner decision pending.** This document records source facts, owner questions,
confirmed decisions, implementation evidence and non-claims for this focused
OD-03 family.

Source references: `schemas/seeds/000_metric_definitions.sql`,
`services/metrics/calculators/allocated_shared_cost.py`,
`services/metrics/calculators/baseline_asset_value.py`,
`services/metrics/calculators/baseline_cash_flow.py`,
`services/metrics/calculators/baseline_cost.py`,
`services/metrics/calculators/baseline_revenue.py`,
`services/metrics/calculators/crop_noi.py`,
`services/metrics/calculators/crop_revenue.py`,
`services/metrics/calculators/direct_crop_cost.py`,
`services/metrics/calculators/net_crop_revenue.py`,
`services/metrics/calculators/value_flowed.py`,
`docs/refactor/icp/metric-formula-manifest.json`,
`docs/refactor/icp/metric-readiness-classification.md`,
`docs/refactor/icp/metric-retirement-scope.md`.

## Candidate source family

The candidate is the ten currency definitions in
`schemas/seeds/000_metric_definitions.sql`. At scope time all ten were manifest
class C1 (source-record governance/validation gaps), `not_ported`,
legacy-inventory currency definitions with existing calculators, and no ICP
formula entry; all ten are now implemented.

| Metric key | Seed formula/expression | Unit | Seed source tables |
|---|---|---|---|
| `crop_revenue` | `SUM(sales_event.total_amount) WHERE status = verified` | currency | `sales_event`, `crop_cycle` |
| `net_crop_revenue` | `crop_revenue - SUM(return_amount + discount_amount)` | currency | `sales_event`, `crop_cycle` |
| `direct_crop_cost` | `SUM(expense_event.amount) WHERE crop_cycle_id IS NOT NULL AND allocation_method = direct` | currency | `expense_event`, `crop_cycle` |
| `allocated_shared_cost` | `SUM(crop_cost_allocation.allocated_amount)` | currency | `crop_cost_allocation`, `expense_event` |
| `crop_noi` | `net_crop_revenue - direct_crop_cost - allocated_shared_cost` | currency | `noi_snapshot`, `crop_cycle` |
| `baseline_revenue` | `location.baseline_revenue` | currency | `location` |
| `baseline_asset_value` | `location.baseline_asset_value` | currency | `location` |
| `baseline_cash_flow` | `location.baseline_cash_flow` | currency | `location` |
| `baseline_cost` | `location.baseline_cost` | currency | `location` |
| `value_flowed` | `SUM(value_flow_event.amount) WHERE verified = true AND is_excluded = false` | currency | `value_flow_event` |

Seed facts and gaps:

- The ten seed rows use `unit = currency`, `data_type = currency`, with
  frequencies `daily` for crop revenue/net revenue/direct cost/allocated
  shared cost/crop NOI, `once` for the four baseline location values, and
  `weekly` for value flowed. The seed records no version, active/owner,
  validation tests, report usage or deprecation policy fields for these
  keys; no per-formula scale, rounding, period, evidence, consent,
  verification, publication or retention metadata is recorded.
- Existing legacy calculators return floating-point rounded values (2 decimal
  currency-style output) and aggregate in PostgreSQL; `crop_noi` subtracts
  direct and allocated shared costs from net crop revenue; `net_crop_revenue`
  subtracts returns/discounts from gross revenue; `operating_margin_pct`,
  `wallet_retention`, `biodiversity_delta`, `digital_lego_usage` and
  `attestation_coverage` are non-currency legacy 000 keys retained outside
  this family for separate owner disposition.

## Owner decisions recorded 22 Dec 2026

- **Family scope:** owner selected the ten currency keys for implementation
  in a separate focused PR using existing `MetricUnit::Usd` (code `USD`,
  scale 2) for all ten keys.
- **Sum pass-throughs:** `allocated_shared_cost` (u64
  `total_allocated_shared_cost_cents`), `crop_revenue` (u64
  `total_crop_revenue_cents`), `direct_crop_cost` (u64
  `total_direct_crop_cost_cents`) and `value_flowed` (u64
  `total_value_flowed_cents`) pass through to i64 currency cents; reject
  overflow; zero allowed.
- **Baseline values:** `baseline_asset_value`, `baseline_cash_flow`,
  `baseline_cost` and `baseline_revenue` take signed i64
  `baseline_*_cents` and pass through unchanged; negative values allowed.
- **`net_crop_revenue`:** u64 `gross_revenue_cents` and
  `returns_discount_cents`; compute signed `gross - returns discounts` with
  checked arithmetic; negative allowed if returns exceed gross; reject
  overflow.
- **`crop_noi`:** i64 `net_crop_revenue_cents` with u64
  `direct_crop_cost_cents` and `allocated_shared_cost_cents`; compute
  signed `net - direct - allocated` with checked arithmetic; negative
  allowed; reject overflow.
- **Deferred keys:** `wallet_retention` was deferred pending count-versus-rate
  semantics (seed unit `count` versus legacy calculator retention-rate
  percentage) and is now selected in
  [organic readiness and wallet retention family proposal](metric-organic-wallet-family-proposal.md);
  `attestation_coverage`, `biodiversity_delta`, `digital_lego_usage` and
  `operating_margin_pct` are implemented in
  [legacy 000 non-currency family proposal](metric-legacy-000-non-currency-family-proposal.md).
- **Source-record scope and gates:** formula-only caller-supplied fixed-point
  aggregates; no new ICP core source records, schema changes, public service
  methods, import or reports; existing metric replay/conflict, independent
  human verification, self-verification denial, consent/public-summary
  publication, paging, cross-tenant isolation and retention gates apply
  unchanged. Aggregation, verified/published/status filters, location/period
  scope, currency conversion, deduplication, evidence and report semantics
  remain source-assembly responsibilities. No legacy deletion and the Metrics
  domain is not retired.

## Formula implementation (23 Dec 2026)

- `kokonut-metric` closed registry adds ten v1 `FormulaId`/`FORMULA_SPECS`
  entries using existing `MetricUnit::Usd` (code `USD`, scale 2):
  `allocated_shared_cost`, `crop_revenue`, `direct_crop_cost` and
  `value_flowed` pass through u64 aggregate cents with overflow rejection;
  `baseline_asset_value`, `baseline_cash_flow`, `baseline_cost` and
  `baseline_revenue` pass through signed i64 cents; `net_crop_revenue` and
  `crop_noi` use checked signed arithmetic and reject overflow, allowing
  negative results where defined.
- `MetricInputPayload` adds the ten fixed-point aggregate inputs with
  canonical JSON input keys and SHA-256 input digests; no new public service
  method (226 core methods unchanged). Candid/meta and generated TypeScript
  bindings are synced.
- Python-reference differential fixture grows to 337 cases (24 batch-sixteen
  cases covering all ten formulas); `cargo test --locked -p kokonut-metric`
  passes 36 unit + 1 differential test.
- Core PocketIC test
  `metric_batch_sixteen_matches_confirmed_metadata_and_public_gates` covers all
  ten batch-sixteen formulas, replay/conflict, independent review, public gate,
  overflow inputs and upgrade persistence.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4317.9 KiB**
  (4,421,538 bytes; **802.1 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `91c10cab0b04ec6b5cabc9def96ada98cfb8e28187981b73915c3a29d7ad5d20`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut-metric --tests -- -D warnings`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p
  kokonut-metric` (36 unit + 1 differential), `python3 -m pytest
  tests/test_icp_contract.py tests/test_icp_metric_fixtures.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (27 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (226
  core service methods, batch-sixteen metric and worker-safety tests passed,
  164 upgrade tests passed (3 ignored)).

## Non-claims

- This formula implementation does not add source records, schema, import,
  public report, retention policy, legacy deletion or domain retirement.
- No formula, unit conversion, unit scale, rounding, confidence/verification
  threshold, consent, period or threshold is inferred beyond the recorded
  owner decisions.
