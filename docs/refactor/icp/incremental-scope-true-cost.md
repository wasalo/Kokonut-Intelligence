# Incremental scope proposal — True cost + controls (OD-13)

**Status:** owner selected T2+T3 mappings as the first slice (16 Dec 2026);
see [true-cost status and amount mapping](true-cost-status-and-amount-mapping.md).
Owner confirmed Phase 9 T1b metadata defaults 27 Dec 2026 and T1b optional
`source_system`/`source_id` lineage plus server-recorded `updated_by` were
implemented in [true-cost T1b metadata](true-cost-t1b-metadata.md).
**No field, table, formula, rounding, reporting or code change is implemented
by this proposal; the True cost + controls domain remains evidence-collection /
owner decision pending.**

Source basis: [true-cost.md](retirement/true-cost.md),
`tests/fixtures/icp/true_cost_crosswalk.json`,
`schemas/postgres/062_true_cost_accounting.sql`,
`services/gateway/true_cost.py`, `services/gateway/true_cost_routes.py`,
`services/analytics/true_cost_accounting.py`, `services/export/*`,
`rust/crates/kokonut-true-cost/src/lib.rs`,
`rust/canisters/kokonut-core/src/lib.rs` (true-cost ledger/controls methods).

## Already present in core

- `LedgerEntry` (`entry_key`, `kind`, `amount: UsdCents`, `location_id`,
  `period_start_ns`, `period_end_ns`, `source_record`, `source_version`,
  `evidence_refs`, `cost_category`, `valuation_method`, `description`,
  `status` Draft/Verified/Published/Rejected, creator/submitter/reviewer/reason,
  timestamps) with independent review/reject/rework/publish gates, replay,
  paging, audit, cross-tenant denial and upgrade tests.
- Core controls: cost allocations, budgets, capital flows
  (`flow_key`, `from`, `to`, `amount`, `reason`, `evidence_refs`, `approved_by`),
  reserves, reconciliation and `TrueCostStatement` using checked integer cents
  with verified/published inclusion.
- Crosswalk records legacy `hidden_cost_observation`,
  `natural_capital_valuation`, `social_impact_valuation`,
  `capital_flow_observation`, secondary safety/wage/LCA/GRI/materiality tables,
  views and statement facts.

## Candidate incremental slices

| Slice | Candidate scope | Source facts / owner confirmation needed | Explicitly out of scope |
|---|---|---|---|
| **T1 — Ledger entry observation metadata** | **Phase 9 T1b implemented 27 Dec 2026:** optional `source_system: Option<String>` max 100, `source_id: Option<String>` max 255 and server-recorded `updated_by: Option<Principal>` in [true-cost T1b metadata](true-cost-t1b-metadata.md); T1 cost_subcategory/affected_population/uncertainty_level previously implemented; metadata/source_raw and observation-date conversion remain deferred/no invented conversion. Source facts: Owner must name exact fields and bounded representations (for example bounded strings/enums/evidence references; no raw JSON or unbounded metadata). Existing core already has `description`, `source_record`, `source_version`, `evidence_refs`, `cost_category`, `valuation_method`, `status`, timestamps | Raw `source_raw`/free-form JSON metadata, invented uncertainty scales or category vocabularies |
| **T2 — Legacy status mapping document** | Record legacy `draft`/`verified`/`published` → core Draft/Verified/Published/Rejected; confirm rejection/rework/`updated_by`/approver behavior and any row dispositions | Crosswalk says core adds Rejected and rework; owner must confirm mapping and whether legacy rows lacking reject/rework fields remain readable mapping notes | Legacy table/lifecycle rewrite, automatic migration of existing rows |
| **T3 — Currency/scale mapping document** | Confirm `NUMERIC(12,2)`/float legacy USD amounts map exactly to integer `UsdCents` (2-decimal source amounts; reject/subdivide rule for precision beyond 2 decimals) and that legacy `round(...,2)` analytics differences are documented, not silently changed | Core already uses integer `UsdCents`; crosswalk flags legacy float/rounding and source query/status filters. Owner must confirm conversion/rounding/rejection policy and whether any legacy values need explicit disposition | New currency, float fields, rounding policy invention, formula changes |
| **T4 — `CapitalFlow` parity fields** | Add a focused set of legacy `capital_flow_observation` fields to core `CapitalFlow` if owner selects them: `location_id`, date/period, `flow_type`, `status`, `source_system`/`source_id` lineage, `created_by`, `created_at`/timestamps | Core `CapitalFlow` currently has `flow_key`, `from`, `to`, `amount`, `reason`, `evidence_refs`, `approved_by`; crosswalk notes missing location/date/status/source/timestamps and `approved_by` mapping. A storage-layout change requires its own PR/migration/tests | Credit issuance, payment, treasury execution, arbitrary statuses without owner mapping |
| **T5 — Secondary true-cost tables** | Decide scope/defer/retirement reference for `worker_safety_observation`, `living_wage_benchmark`, `lca_assessment`, `gri_indicator`, `materiality_assessment` (living-wage, worker-safety, materiality and LCA bounded core records selected/implemented; GRI indicator Option B reporting-only/deferred) | Crosswalk notes no direct core ledger/control records exist; LCA contract and implementation evidence are recorded in [lca-assessment.md](lca-assessment.md) and GRI disposition in [gri-indicator-disposition.md](gri-indicator-disposition.md) | New LCA/GRI/materiality schema invented without owner inputs |
| **T6 — Reporting/analytics/views** | Map legacy views (`v_public_hidden_costs`, `v_public_natural_capital_valuation`, `v_public_social_impact_valuation`, `v_true_cost_statement`), summary/analytics/export consumers and float/rounding/report margins to ICP reporting/export evidence | Core statement uses checked integer cents and includes verified/published entries; legacy analytics uses floats and rounding. This overlaps OD-04 reporting/export disposition | Public views, dashboards, report formulas/thresholds or production reporting cutover |

## Proposed first implementation slice (owner selection required)

Recommended smallest candidate: **T2 + T3 mapping decisions recorded**, then
**T1 with owner-selected ledger metadata fields only** if exact fields and
bounded representations are named. T4 waits for a dedicated storage-layout PR
once exact fields are selected; T5 living-wage, worker-safety, materiality and LCA bounded core records are implemented, GRI indicator Option B is reporting-only/deferred in [gri-indicator-disposition.md](gri-indicator-disposition.md), and T6 remains owner-decision pending.

Questions for owner:

1. Confirm T2 status/lifecycle mapping and T3 exact USD amount mapping policy.
2. For T1, name the exact legacy columns to add and how `metadata`/`source_*`
   should be represented as bounded core fields (or confirm deferral).
3. For T4, confirm whether to add `location_id`/date/status/source/created
   fields to `CapitalFlow` or defer; for T5/T6, confirm defer or select records.

## Acceptance gates for any approved slice

- Focused PR per concern: storage-layout change and migrations separate from
  authorization changes; integer-cent invariants, replay/conflict, independent
  review/approval, paging, cross-tenant denial, reconciliation and upgrade
  persistence tested; core artifact within 4096 KiB.
- No float money, no credit/payment/treasury execution, no invented formulas or
  rounding, no public/report parity claim without owner confirmation.
- Update true-cost crosswalk/evidence gap statuses without marking the domain
  retired or deleting legacy code.

## Non-claims

No formula change, float/rounding decision, new schema, public view,
reporting/export parity, domain retirement, legacy deletion, cutover or
production acceptance is claimed or approved by this proposal.
