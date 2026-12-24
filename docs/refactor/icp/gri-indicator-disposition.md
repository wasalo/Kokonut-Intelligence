# GRI indicator disposition (OD-13 T5)

**Status:** owner-disposed reporting-only / deferred 23 Dec 2026; **no core
GRI record, schema, Candid, dynamic SQL or reporting parity is implemented or
approved by this record, and True cost + controls remains evidence-collection /
owner decision pending.** This document records the owner disposition and
non-claims for `gri_indicator`. The LCA assessment slice is separately
owner-selected in [LCA assessment](lca-assessment.md).

Source references:
`schemas/postgres/062_true_cost_accounting.sql`,
`schemas/seeds/062_true_cost_accounting.sql`,
`services/analytics/gri_reporting.py`,
`docs/refactor/icp/true-cost-t5-owner-decision-packet.md`,
`docs/refactor/icp/true-cost-t5-secondary-tables-proposal.md`,
`docs/refactor/icp/retirement/true-cost.md`,
`docs/refactor/icp/reporting-export-retention-disposition.md`,
`docs/refactor/icp/owner-decision-packet.md`.

## Source facts

- Legacy `gri_indicator` is a global reference table (no `location_id`,
  organization or actor columns) with `gri_code VARCHAR(20) NOT NULL UNIQUE`,
  `gri_standard VARCHAR(100)`, `indicator_name VARCHAR(200)`,
  optional `description`, optional `platform_metric_key` / `platform_table`
  / `platform_field`, `data_type VARCHAR(50)` constrained to
  `quantitative`/`qualitative`, `status VARCHAR(50)` constrained to
  `active`/`deprecated`, `metadata`, `created_at`/`updated_at`.
- Seed rows contain ten active indicators with NULL `platform_metric_key` and
  `platform_table` references such as `expense_event`,
  `resource_consumption`, `water_access`, `ghg_emissions_inventory`,
  `climate_impact_summary`, `staff`, `worker_safety_observation`,
  `training_session`, `community_governance_mechanism` and
  `revenue_event`; `GRI 413-1` is qualitative.
- Legacy `services/analytics/gri_reporting.py` computes compliance by executing
  dynamic SQL against `platform_table` (`SELECT COUNT(*) FROM
  {platform_table} WHERE location_id = %s`); that dynamic SQL is not safe or
  approved for core implementation.

## Owner disposition (23 Dec 2026)

Owner selected **Option B — reporting-only mapping / defer**:

- `gri_indicator` remains a legacy/reporting reference; **no core record,
  global reference table, organization-scoped table, dynamic SQL query or
  arbitrary table/field execution is implemented**.
- The ten seed rows and legacy table/consumer are retained without deletion,
  migration or schema changes. The legacy compliance formula/rounding remains
  reporting-only and is not ported.
- GRI indicator stays under G3 reporting/consumer parity and OD-04 reporting
  scope (mapping docs only per the 19 Dec 2026 minimal batch posture); this
  removes GRI as a pending core-record question while keeping reporting/export
  consumer parity open for a separate owner decision.
- No global authority/capability model is invented; no location/tenant scope
  is added; no data import, public view, report/export parity, legacy deletion,
  domain retirement or production acceptance is claimed.

## Non-claims

- This disposition does not implement code, schema, formulas, Candid/bindings,
  import, public reporting, retention policy, legacy deletion or domain
  retirement.
- No field mapping, SQL allowlist, compliance formula, rounding or
  authorization model is inferred or approved beyond the recorded owner
  decision.
