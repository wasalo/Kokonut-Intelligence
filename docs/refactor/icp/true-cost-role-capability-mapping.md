# True cost + controls role/scope → ICP capability mapping (docs-only)

**Status:** documentation-only mapping prepared for owner review; no owner
selection or owner decision is recorded here. This document maps documented
legacy True cost + controls roles/scopes to existing ICP capabilities; it does
**not** add per-action role templates, location-scoped grants, new capabilities,
or remove legacy roles/routes. True cost + controls remains evidence-collection
/ owner decision pending; OD-13 recorded T1/T2/T3/T4/T5 (living-wage) slices,
while route-scope/operator-role cutover G2 and remaining gaps remain open.
Legacy Gateway summary routes, analytics/report/export/dashboard consumers keep
their rollback checkpoint until owner cutover.

Source basis: [True cost + controls retirement](retirement/true-cost.md),
[incremental scope proposal](incremental-scope-true-cost.md),
[status and USD amount mapping](true-cost-status-and-amount-mapping.md),
[T5/T6 dispositions](true-cost-t5-t6-disposition.md),
[living-wage benchmark](living-wage-benchmark.md),
`tests/fixtures/icp/true_cost_crosswalk.json`,
`services/gateway/operator_auth.py`, `services/gateway/true_cost_routes.py`,
`services/gateway/true_cost.py`,
`rust/crates/kokonut-policy/src/lib.rs` (`Capability`,
`capabilities_for`), and the true-cost/living-wage methods in
`rust/canisters/kokonut-core/src/lib.rs`
(`true_cost_accounting.rs`, `true_cost_controls.rs`, `living_wage.rs`).

## ICP capabilities (existing, unchanged)

- **Owner:** read access, authoring (`ManageRegistry`), review
  (`ReviewEvidence`), publication, membership/governance administration.
- **Member:** read access (`ReadRegistry`) and `ReviewEvidence`; no registry
  authoring, publication, membership administration, or audit log read.
- Registered agents are rejected for true-cost and living-wage writes; reads
  are tenant-scoped with cross-tenant denial and positive controls. Core
  true-cost/living-wage records have no public projection.
- Existing independent-review/creator guards apply to ledger entry review
  transitions and reserve approval; tests cover self-review denial and
  independent approval. No credit issuance, payment, or treasury execution
  method exists in core.
- Core policy has **no location-scoped grant or per-action role-template
  model** unless separately owner-selected. Membership roles are
  organization-wide; `location_id` on ledger/allocation/capital-flow/living-
  wage records and statements is a data selector, not a per-location
  authorization grant.
- No legacy true-cost role-template module or write OIDC scope was found:
  `operator_auth.py` exposes only a location-scoped
  `true_cost_accounting` `read` route for
  `GET /operator/api/true-cost/{location_id}/summary`.

## Core operation → capability

| Core True-cost/Living-wage operation | Capability | Effective ICP role |
|---|---|---|
| `list_true_cost_entries`, `get_true_cost_statement`, `get_living_wage_benchmark`, `list_living_wage_benchmarks` | `ReadRegistry` | owner or member |
| `analytics_true_cost_statement_summary` (Phase 9 reporting source) | configured `IntegrationDomain::Analytics` canister only; requester `ReadRegistry` + registered-agent denial | owner or member as authenticated requester; analytics projection create/read/review uses `ManageGovernance`/`ReadGovernance`/`ReviewGovernance` and is Private-only in the first slice |
| `record_true_cost_entry`, `record_cost_allocation`, `propose_true_cost_reserve`, `create_living_wage_benchmark`, `supersede_living_wage_benchmark` | `ManageRegistry` | owner only |
| `verify_true_cost_entry`, `reject_true_cost_entry`, `rework_true_cost_entry`, `publish_true_cost_entry` | `ReviewEvidence` | owner or member, with existing independent-review/creator guards |
| `record_capital_flow`, `record_true_cost_budget`, `reconcile_true_cost` | `ReviewEvidence` | owner or member |
| `approve_true_cost_reserve`, `reject_true_cost_reserve` | `ReviewEvidence` | owner or member, with existing independent approval guard |

Living-wage create/supersede use `ManageRegistry` (owner only) and registered
agents are rejected; `Active -> Superseded` is the explicit terminal
transition with bounded reason/evidence. No per-action true-cost or living-wage
role templates exist in ICP.

Phase 9 bounded metadata-only True cost summary reporting (27 Dec 2026) uses
`analytics_true_cost_statement_summary` only from the configured Analytics
integration canister and creates a **Private** `kokonut_analytics` projection
through `analytics_create_true_cost_statement_summary` (`ManageGovernance`,
owner only); private reads are `ReadGovernance` (owner/member), review/publish
is `ReviewGovernance` with creator/reviewer separation, and no public summary
visibility is enabled. See
[True cost statement summary reporting](true-cost-statement-summary-reporting.md).
Legacy reporting/export/dashboard cutover and G2/G3/G4 gates remain open.

## Legacy role/scope mapping

"Owner only" means the legacy duty can only be performed by an organization
owner under current ICP capabilities; a legacy operator/analyst with write
duties would require an owner membership (or a future owner-approved role
model) after cutover.

| Legacy role/scope | Source fact | ICP mapping | Notes / deferred parts |
|---|---|---|---|
| Gateway `true_cost_accounting.read` (location-scoped summary `GET`) | `operator_auth.py` and `true_cost_routes.py` expose read-only summary route | `ReadRegistry` (owner or member) for reads of core ledger/statement/living-wage records | Capability mapping only; legacy summary calculations, float/rounding/status filters and report fields remain OD-13 T6 / G3 reporting scope |
| Gateway write/operator roles | No true-cost write route or role template found in `operator_auth.py` | Core authoring → `ManageRegistry` (owner only); core review/controls → `ReviewEvidence` (owner or member) | Do not invent legacy true-cost write scopes; legacy operator roles are not enumerated in source |
| Analytics/report/export/dashboard consumers (`services/analytics/true_cost_accounting.py`, `services/export/*`, Directus/Metabase) | Legacy PostgreSQL reads and report outputs; no operator capability template | No role/capability mapping; core reads require `ReadRegistry` (owner or member) when cut over | Reporting/export parity and legacy summary behavior remain G3 owner decision; legacy consumers stay reference |

## Consumer cutover and rollback boundary

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Control Plane `/ops/true-cost` | `kokonut_core` true-cost ledger/controls methods | Same ICP route | retain as reference | Legacy candidate remains available for comparison |
| Gateway true-cost summary (`true_cost.py`, `true_cost_routes.py`) | PostgreSQL true-cost tables and `/operator/api/true-cost/{location_id}/summary` | `kokonut_core` true-cost statement methods | migrate | Keep legacy route and database checkpoint until owner rollback window closes |
| Gateway operator authorization (`true_cost_accounting` scope) | OIDC route-scoped operator grants | Core owner/member capabilities | migrate | Retain legacy grants under rollback checkpoint |
| Analytics true-cost (`services/analytics/true_cost_accounting.py`) | PostgreSQL hidden/natural/social cost computations | Core statements and `kokonut_analytics` projections | migrate | Preserve legacy analytics reads until reporting parity |
| Export/report consumers (`services/export/*` true-cost references) | Legacy export/report outputs | ICP analytics export manifests | owner decision | Retain export paths until G3 closes |
| Directus hooks/dashboards and Metabase dashboards | Directus true-cost hooks/views and PostgreSQL joins | Core controls/audit and `/ops/analytics` projections | owner decision | Optional compatibility layer; retain reference |
| Candidate tests (`test_gateway_true_cost.py`, `test_true_cost_accounting.py`) | PostgreSQL/Gateway/analytics acceptance checks | Rust/PocketIC true-cost tests and synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

Rollback proof for this domain remains the disposable synthetic import drill
and core replay/conflict/controls/reconciliation/upgrade tests. It is not
production rollback evidence; owner backup/restore and rollback window remain
cutover prerequisites.

## Open owner questions

1. **G2 roles/consumers:** Confirm the `true_cost_accounting.read` mapping and
   cutover/rollback for Gateway summary, operator grants, analytics, export and
   dashboard consumers. Is a per-location grant or role-template model in
   scope, or explicitly deferred? Are any legacy operator roles beyond this
   read scope documented elsewhere?
2. **G1 remaining fields:** Confirm disposition of worker-safety/LCA/GRI/
   materiality tables, `observation_date`, `updated_at`/`updated_by`, metadata/
   `source_raw`, and source-lineage mapping not selected under OD-13.
3. **G3 reporting/export:** Decide legacy summary/float/rounding/status-filter
   behavior, report fields/margins/denominators, and export/dashboard parity
   (OD-13 T6 / OD-04 mapping docs only).
4. **G4 browser acceptance:** Supply a signed-in Orca browser pass and
   true-cost workflow capture, or explicitly accept keeping G4 open.

## Browser boundary

`/ops/true-cost` renders ledger/controls states with frontend tests
(`TrueCostPage.tsx`, `TrueCostControls.tsx`). The signed-in Orca browser pass
and true-cost workflow capture remain open (G4); no browser acceptance is
claimed.

## Non-claims

- Documentation-only mapping; no owner selection, policy approval, or OD-13
  scope expansion is made or implied here.
- No code, schema/migration, Candid/bindings, contract, role-template,
  location-scoped authorization, formula/rounding change, or legacy
  route/role change.
- No domain retirement, legacy deletion, consumer cutover, data migration,
  production acceptance, public projection, or reporting/export parity is
  claimed.
- No new true-cost field, credit/payment/treasury execution, worker-safety/LCA/
  GRI/materiality schema, secret, or private evidence exposure is approved by
  this document.