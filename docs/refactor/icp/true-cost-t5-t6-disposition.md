# True-cost T5/T6 dispositions (OD-13)

**Status:** owner-selected dispositions recorded 17 Dec 2026; updated 23 Dec
2026 with LCA Option A and GRI Option B selections. **No formula, view,
dashboard, export or reporting parity is implemented by this document; LCA
Option A is implemented in a separate focused PR/evidence document and GRI
Option B has no core record; True cost + controls remains
evidence-collection / owner decision pending.**

## T5 — secondary legacy tables scoped for later proposals

Owner selected **all five** secondary tables for later focused proposals with
explicit field/lifecycle/formula input; no code in this batch:

- `worker_safety_observation` (incident type/severity/medical cost/status
  `open`/`investigating`/`resolved`/`closed`)
- `living_wage_benchmark` (hourly wages/country/source/status
  `active`/`superseded`)
- `lca_assessment` (lifecycle stages/quantity/unit/carbon-water-energy-waste
  footprints/source ids/status `draft`/`verified`/`published`)
- `gri_indicator` (indicator mapping/data type/status `active`/`deprecated`)
- `materiality_assessment` (stakeholder/importance/performance/status
  `draft`/`published`)

Each future proposal must supply exact fields, units/scales/rounding,
thresholds/formulas, lifecycle/human gates, status mapping and bounded
representations before implementation; none is approved or invented here.
The documentation-only source inventory and per-table owner questions are in
[true-cost T5 secondary tables proposal](true-cost-t5-secondary-tables-proposal.md).
Owner updates 23 Dec 2026: `lca_assessment` selected **Option A — bounded core
record** with contract and implementation evidence in
[lca-assessment.md](lca-assessment.md); `gri_indicator` selected **Option B —
reporting-only / deferred** in [gri-indicator-disposition.md](gri-indicator-disposition.md) with
no core record or dynamic SQL.

## T6 — documentation-only reporting/views mapping

Owner selected **record T6 mapping docs only**. Legacy views
(`v_public_hidden_costs`, `v_public_natural_capital_valuation`,
`v_public_social_impact_valuation`, `v_true_cost_statement`) and consumers in
`services/analytics/true_cost_accounting.py` / `services/export/*` remain
legacy reference:

- statement facts recorded: `market_profit = market_revenue - market_costs`;
  `true_profit = market_profit - hidden_costs + natural_capital + social_capital`;
  legacy status filter `verified`/`published`; Python/Oracle floats and
  `round(..., 2)`; margins/ratios use `round(...,1)` with zero/positive guards.
- Core statement continues existing checked integer-cent/verified-or-published
  behavior; no float/rounding formula port, view, dashboard, export or reporting
  parity is approved or changed.
- T6 remains reporting/analytics owner-scope and overlaps OD-04; no public
  projection or legacy report deletion is claimed.
