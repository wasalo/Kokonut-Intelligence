# True-cost status and USD amount mapping (OD-13 T2+T3)

**Status:** owner-selected first OD-13 incremental slice recorded 16 Dec 2026
(T2+T3 mapping decisions). **No new field, table, formula, rounding change or
reporting/product code is implemented by this document; the True cost +
controls domain remains evidence-collection / owner decision pending.**

Source basis: [true-cost.md](retirement/true-cost.md),
[incremental-scope-true-cost.md](incremental-scope-true-cost.md),
`tests/fixtures/icp/true_cost_crosswalk.json`,
`schemas/postgres/062_true_cost_accounting.sql`,
`services/analytics/true_cost_accounting.py`, and
`rust/crates/kokonut-true-cost/src/lib.rs`.

## T2 — legacy status/lifecycle mapping

Legacy `hidden_cost_observation`, `natural_capital_valuation`,
`social_impact_valuation` and `capital_flow_observation` rows use
`status IN ('draft', 'verified', 'published')` with no rejected or rework
fields in the legacy schema.

| Legacy status | Core `LedgerEntryStatus` mapping | Notes |
|---|---|---|
| `draft` | `Draft` | Source draft rows map to core draft entries. |
| `verified` | `Verified` | Source verified rows map to core verified entries. |
| `published` | `Published` | Source published rows map to core published entries. |
| — (no legacy value) | `Rejected` | Core-only review outcome for independent human rejection; legacy rows cannot originate a `Rejected` state. If an unexpected legacy row cannot map to draft/verified/published, quarantine/reject for owner review rather than inventing a mapping. |

- Core `verify`/`reject`/`rework`/`publish` human review and independent-review
  rules remain the existing core transitions and are not rewritten by this
  mapping; legacy status columns do not encode reviewer identity,
  `updated_by`, approver or rejection reason fields.
- `updated_by`, approver mapping, `metadata`/`source_raw` and observation
  metadata fields are **not** selected in this slice (T1 remains owner-input
  pending); no raw JSON is accepted by the core ledger.
- Secondary tables keep their source-specific statuses and remain T5
  deferred/owner-scope: `worker_safety_observation` (`open`, `investigating`,
  `resolved`, `closed`), `living_wage_benchmark` (`active`, `superseded`),
  `lca_assessment` (`draft`, `verified`, `published`), `gri_indicator`
  (`active`, `deprecated`), and `materiality_assessment` (`draft`,
  `published`). No core lifecycle is invented for those tables here.

## T3 — currency/scale mapping policy

Core amounts use `UsdCents` (checked integer cents). Legacy ledger monetary
columns are `NUMERIC(12,2)` USD values: `monetary_estimate_usd`,
`total_value_usd` (generated `quantity * price_per_unit_usd`),
`monetary_value_usd`, and `flow_value_usd`.

- **Exact mapping:** a legacy `NUMERIC(12,2)` value with at most two fractional
  digits maps to `UsdCents` by exact decimal parsing and multiplication by 100
  into `i64`; no binary floating-point conversion. Range/overflow and
  malformed values reject for owner review rather than wrapping or silently
  rounding.
- **Precision beyond two decimals / floats:** reject or quarantine for owner
  review; do not invent rounding policy. Legacy analytics statements compute
  with Python/Oracle floats, `COALESCE`, status filters
  (`verified`, `published`) and `round(..., 2)`; those analytics/report values
  remain reporting-scope G3/T6 and are not silently changed or imported as
  canonical cents.
- **Core statement behavior:** `TrueCostStatement` remains checked integer
  cents over `verified` or `published` entries (exact source behavior), with
  market profit `market_revenue - market_cost` and true profit
  `market_profit - hidden_costs + natural_capital + social_capital`; no formula
  or rounding change is made by this document.
- **Out of scope:** new currency, non-USD conversion, currency exchange,
  rounding policy, report formulas/margins/denominators, public views, and
  automatic migration of existing legacy rows.

## Non-claims

No legacy table/row migration, field addition (T1/T4/T5), formula/reporting
change (T6), public view, domain retirement, legacy deletion, cutover or
production acceptance is approved or claimed by this document.
