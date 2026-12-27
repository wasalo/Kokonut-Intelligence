# Reporting and consumer mapping — True cost + controls (OD-04)

**Status:** documentation-only mapping record under the owner-confirmed OD-04
minimal batch posture (19 Dec 2026): **mapping docs only**; legacy reports,
exports and dashboards remain legacy reference; ClickHouse TTL pruning stays
disabled; export manifests remain metadata-only; no binary media, R2/object
write, retention/legal-hold threshold, reporting parity, consumer cutover,
legacy deletion or browser acceptance is approved or implemented. True cost +
controls remains evidence-collection / owner decision pending.

**Owner update (27 Dec 2026, Phase 9):** the owner confirmed a bounded
**Private-only**, metadata-only True cost statement summary reporting scope
(seven signed integer cents from one 512-entry bounded core snapshot, canonical
payload/source digests, deterministic 86-byte scope key, no legacy formula/
margin/ratio/float/rounding port, no Partner/Public summary yet). The slice is
implemented in
[True cost statement summary reporting](true-cost-statement-summary-reporting.md);
legacy views/Gateway/analytics/export/dashboard consumers remain reference and
G2/G3/G4 remain open.

## Source basis

- **Retirement evidence:** [true cost retirement](retirement/true-cost.md)
  records **G3** (blocking, open): legacy summary/analytics/export/report/
  dashboard parity not mapped to ICP analytics/export-manifest evidence;
  crosswalk records statement/view facts; formula/rounding/report fields/
  consumers require owner decision OD-13 and reporting scope; **G4** (blocking,
  open): signed-in Orca browser pass and true-cost workflow capture remain
  open. G2 (consumer/role cutover) remains open; G1 is partially-decided; none
  is changed here.
- **Disposition and sync references:**
  [reporting/export/retention disposition](reporting-export-retention-disposition.md),
  [owner decision packet](owner-decision-packet.md) (OD-01, OD-02, OD-04,
  OD-08, OD-13),
  [owner disposition gap sync](owner-disposition-gap-sync-batch-two.md),
  [true cost T5/T6 dispositions](true-cost-t5-t6-disposition.md) (T6
  documentation-only reporting/views mapping),
  [true cost status and amount mapping](true-cost-status-and-amount-mapping.md),
  [true cost T5 secondary tables proposal](true-cost-t5-secondary-tables-proposal.md),
  [living wage benchmark](living-wage-benchmark.md),
  [analytics + reporting scope proposal](incremental-scope-analytics-reporting.md),
  [true cost scope proposal](incremental-scope-true-cost.md),
  [reporting parity inventory](../reporting-parity-inventory.md),
  [report snapshot export contract](../report-snapshot-export-contract.md).
- **Current ICP and crosswalk sources:** core stable IDs **53** true-cost
  ledger, **54** cost allocations, **55** true-cost controls, **60** living-wage
  benchmarks, **61** living-wage active-location index; methods
  `record_true_cost_entry`, `verify_true_cost_entry`, `reject_true_cost_entry`,
  `rework_true_cost_entry`, `publish_true_cost_entry`,
  `list_true_cost_entries`, `get_true_cost_statement`,
  `record_cost_allocation`, `record_capital_flow`,
  `record_true_cost_budget`, `propose_true_cost_reserve`,
  `approve_true_cost_reserve`, `reject_true_cost_reserve`,
  `reconcile_true_cost`, `create_living_wage_benchmark`,
  `supersede_living_wage_benchmark`, `get_living_wage_benchmark`,
  `list_living_wage_benchmarks`; `rust/crates/kokonut-true-cost`;
  `rust/canisters/kokonut-core/tests/true_cost_accounting.rs`,
  `true_cost_controls.rs`, `living_wage.rs`; Control Plane `/ops/true-cost`
  (`TrueCostPage.tsx`, `TrueCostControls.tsx`, `trueCostData.ts`);
  `tests/fixtures/icp/true_cost_crosswalk.json` and
  `tests/test_icp_true_cost_crosswalk.py`; synthetic fixture
  `tests/fixtures/icp-retirement/adelphi/true-cost.json`.
- **Legacy consumer sources named by the retirement document / T6 record:**
  `schemas/postgres/062_true_cost_accounting.sql`; legacy views
  `v_public_hidden_costs`, `v_public_natural_capital_valuation`,
  `v_public_social_impact_valuation`, `v_true_cost_statement`;
  `services/gateway/true_cost.py`, `services/gateway/true_cost_routes.py`,
  `services/gateway/operator_auth.py` (`true_cost_accounting` route scope);
  `services/analytics/true_cost_accounting.py`; generic `services/export/*`
  (e.g. `services/export/exporter.py`, `services/export/report_generator.py`,
  `services/export/reports/__init__.py`; no true-cost-specific report key is
  named in the retirement record); `extensions/kokonut-hooks/src/*`,
  `dashboards/directus/*`; recorded cost/NOI Metabase joins including
  `dashboards/metabase/02_crop_noi.json`,
  `dashboards/metabase/sql/02_crop_noi.sql`,
  `dashboards/metabase/14_farm_operating_margin.json`,
  `dashboards/metabase/28_financial_sustainability.json`,
  `dashboards/metabase/50_perpetual_value_stress.json`; `docs/openapi.yaml`,
  `docs/data-dictionary.md`; candidate tests `tests/test_gateway_true_cost.py`,
  `tests/test_true_cost_accounting.py`.

## Current ICP coverage vs legacy reference

| Surface | Current ICP coverage | Legacy reference (exact sources) | Status under OD-04 |
|---|---|---|---|
| True-cost ledger / controls / living wage | Core ledger entries, allocations, budgets, capital flows, reserves, reconciliation, independent review; T1 bounded metadata (`cost_subcategory`, `affected_population`, `uncertainty_level`), T4 `CapitalFlow` fields, T5 bounded `LivingWageBenchmark`; `true_cost_accounting.rs`, `true_cost_controls.rs`, `living_wage.rs`; `/ops/true-cost`; no credit/payment/treasury execution | `schemas/postgres/062_true_cost_accounting.sql`; `services/gateway/true_cost.py`, `services/gateway/true_cost_routes.py`; crosswalk `tests/fixtures/icp/true_cost_crosswalk.json` | Current core record/control coverage only; not reporting parity. G1 partially-decided; G2/G3/G4 remain open. |
| Statement / analytics / views | Core `get_true_cost_statement` uses checked integer cents and verified-or-published behavior; Phase 9 adds owner-confirmed bounded **Private-only** metadata-only `ProjectionKind::TrueCostStatementSummary` via `analytics_true_cost_statement_summary` + `analytics_create_true_cost_statement_summary` with canonical payload/source digests and `ReportSnapshot`/`ExportManifest` metadata rules ([evidence](true-cost-statement-summary-reporting.md)); `true-cost-t5-t6-disposition.md` records T6 docs-only mapping; no float/rounding formula port, public view, Partner/Public summary or reporting parity | Views `v_public_hidden_costs`, `v_public_natural_capital_valuation`, `v_public_social_impact_valuation`, `v_true_cost_statement`; `services/analytics/true_cost_accounting.py`; recorded legacy formula facts: `market_profit = market_revenue - market_costs`; `true_profit = market_profit - hidden_costs + natural_capital + social_capital`; Python/Oracle floats and `round(..., 2)`; margins/ratios `round(..., 1)` with zero/positive guards in [true cost T5/T6 dispositions](true-cost-t5-t6-disposition.md) | Legacy reference. G3 open; no statement/view/analytics/report field mapping, float/rounding port, public/partner visibility or output parity claim. |
| Exports / artifacts | Metadata-only `kokonut_analytics` export manifests only; no file generated | `services/export/exporter.py`, `services/export/report_generator.py`, `services/export/reports/__init__.py`, `services/export/report_snapshot_export.py`, `services/export/report_snapshot_export_worker.py`, `services/export/artifact_storage.py`; [report snapshot export contract](../report-snapshot-export-contract.md) | Legacy reference; no CSV/binary/PDF/Zip/R2/object write, URL fetch or export-manifest parity. |
| Dashboards / hooks | `/ops/true-cost` rendered states/controls; generic `kokonut_analytics` projections only | `extensions/kokonut-hooks/src/*`, `dashboards/directus/*`; cost/NOI Metabase dashboards named above; `docs/refactor/directus-parity-inventory.md`, `docs/refactor/metabase-source-inventory.md` | Legacy reference under OD-04; no dashboard cutover or populated-output parity. |
| Browser | `/ops/true-cost` rendered tests (`TrueCostPage.tsx`, `TrueCostControls.tsx`) only | Legacy candidate screens/routes reference | Signed-in Orca pass deferred (OD-02); gate stays open (G4). |
| Source lineage | Core source record/version fields; synthetic fixture/drill only | Real source exports/checksums/mappings owner-gated/private | Synthetic-only batch disposition (OD-01); no real-data parity/rollback claim. |

## Consumer mapping

| Consumer | Legacy source files (exact) | Current ICP target / coverage | Recorded retirement action | OD-04 disposition and open owner input |
|---|---|---|---|---|
| Control Plane `/ops/true-cost` | `TrueCostPage.tsx`, `TrueCostControls.tsx`, `trueCostData.ts` | Same ICP route using core true-cost methods | retain as reference | Retained reference; rendered tests only; signed-in Orca capture open (OD-02/G4). |
| Gateway true-cost summary | `services/gateway/true_cost.py`, `services/gateway/true_cost_routes.py` | `kokonut_core` true-cost statement methods | migrate | Legacy route/database checkpoint retained; no route migration approved here; G2/G3 open. |
| Gateway operator authorization | `services/gateway/operator_auth.py` (`true_cost_accounting` scope) | Core owner/member capabilities | migrate | Legacy grants remain under rollback checkpoint; no grant/role cutover approved. |
| Analytics true-cost | `services/analytics/true_cost_accounting.py`; T6 legacy statement/float/rounding facts | Core statement (integer cents) and `kokonut_analytics` generic projections | migrate | Legacy reference under OD-04/T6; no float/rounding/report formula port or projection mapping; G3 open. |
| Export/report consumers | `services/export/*` (`services/export/exporter.py`, `services/export/report_generator.py`, `services/export/reports/__init__.py`, export workers) | ICP metadata-only analytics export manifests | owner decision | Retained reference until G3 owner decision; no CSV/binary/R2/object exports or parity. |
| Directus hooks / dashboards | `extensions/kokonut-hooks/src/*`, `dashboards/directus/*` | Core controls/audit and control-plane views | owner decision | Legacy reference; optional compatibility layer; no dashboard migration/parity. |
| Metabase dashboards | `dashboards/metabase/02_crop_noi.json`, `14_farm_operating_margin.json`, `28_financial_sustainability.json`, `50_perpetual_value_stress.json` (recorded cost/NOI joins) | `/ops/analytics` projections/export manifests (generic only) | owner decision | Legacy reference; no dashboard cutover or populated-output parity; T6 remains reporting/analytics owner scope. |
| Candidate tests | `tests/test_gateway_true_cost.py`, `tests/test_true_cost_accounting.py` | `true_cost_accounting.rs`, `true_cost_controls.rs`, `living_wage.rs`, synthetic retirement drill | retain as reference | Retained reference; do not delete until the 30-check mapping records disposition. |

## Open owner decisions

1. **OD-13 T6 / OD-04 / G3 reporting mapping:** The bounded metadata-only
   Private-only True cost statement summary slice was selected, confirmed and
   implemented 27 Dec 2026 ([scope](reporting-scope-true-cost-statement-summary.md),
   [evidence](true-cost-statement-summary-reporting.md)). Confirm disposition of
   the remaining legacy views (`v_public_hidden_costs`,
   `v_public_natural_capital_valuation`, `v_public_social_impact_valuation`,
   `v_true_cost_statement`), Gateway summary,
   `services/analytics/true_cost_accounting.py`, exports/reports and dashboards:
   retain all as legacy reference or select further bounded slices. Any further
   slice must name exact views/reports/fields, statement fields/margins/
   denominators, status filters, float/rounding treatment (no silent port),
   source/payload digest rules, fixture and rollback path.
2. **OD-13 T6 / OD-04 non-ports:** No float/rounding formula port, public
   projection, view, dashboard, export or reporting parity is approved;
   legacy `5.0` fallback, first-active-row selection and wage-score formulas
   remain reporting-only per the retirement record.
3. **OD-04 / G2 consumer cutover:** Confirm consumer-by-consumer
   reference/migrate/defer and rollback for Gateway summary/routes/operator
   scopes, analytics, export/report, Directus/Metabase; no cutover approved.
4. **OD-04 privacy/retention:** Reporting-reader/consent/privacy mapping and
   global analytics/ClickHouse retention/legal-hold policy remain owner-input
   pending; TTL pruning stays disabled; no threshold approved;
   `scripts/check-clickhouse-retention-disposable.py` remains reference.
5. **OD-01 source lineage:** Real source exports/checksums/mappings/dry-run/
   apply/rollback remain owner-gated/private; synthetic Adelphi fixture only.
6. **OD-02 browser:** Explicit batch deferral (19 Dec 2026) leaves signed-in
   Orca gate open (G4); no browser acceptance claim.
7. **OD-08 providers:** Any live provider/worker remains sandbox-only/deferred;
   no live adapter, credentials, network or external effect.
8. **Existing T5 pending tables:** Worker safety, LCA, GRI and materiality
   tables remain pending owner input; this mapping does not model them.

## Explicit non-claims

- No true-cost reporting/export/dashboard/public-view parity, field/view/
  source-digest mapping, formula/rounding port or populated-output parity is
  claimed or approved.
- No consumer cutover/migration, legacy view/route/dashboard/service/script
  deletion or domain retirement is approved; **G2, G3 and G4 remain open**.
- No binary media, CSV/PDF/Zip/JSON artifact generation, URL fetching,
  R2/object write, CID change, public projection or new dashboard is approved.
- No ClickHouse TTL pruning, retention/legal-hold threshold or
  reporting-reader/consent/privacy rule is approved.
- No credit, payment, treasury execution, private source/evidence exposure or
  production acceptance is claimed.
- No real source export/private data, production deployment/acceptance or
  browser acceptance is claimed (OD-01/OD-02); no live provider is approved
  (OD-08).