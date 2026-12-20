# Reporting and consumer mapping — 8 Forms of Capital (OD-04)

**Status:** documentation-only mapping record under the owner-confirmed OD-04
minimal batch posture (19 Dec 2026): **mapping docs only**; legacy reports,
exports and dashboards remain legacy reference; ClickHouse TTL pruning stays
disabled; export manifests remain metadata-only; no binary media, R2/object
write, retention/legal-hold threshold, reporting parity, consumer cutover,
legacy deletion or browser acceptance is approved or implemented. 8 Forms of
Capital remains evidence-collection / owner decision pending.

## Source basis

- **Retirement evidence:** [forms of capital retirement](retirement/forms-capital.md)
  records **G4** (blocking, open): legacy capital accounting reports, analytics
  and export consumers are not mapped to ICP reporting/export parity, pending
  owner reporting/export scope (OD-04); **G5** (blocking, open): signed-in
  Orca browser pass and `/ops/forms` owner/member workflow capture remain
  open. G2/G3 are owner-deferred under OD-11 (legacy fields/status/formulas/
  thresholds/composite report retained as legacy reference; credit ledger
  outside Forms scope); G1/G6 are closed under OD-05. None is changed here.
- **Disposition and sync references:**
  [reporting/export/retention disposition](reporting-export-retention-disposition.md),
  [owner decision packet](owner-decision-packet.md) (OD-01, OD-02, OD-04,
  OD-05, OD-08, OD-11),
  [owner disposition gap sync](owner-disposition-gap-sync-batch-two.md),
  [analytics + reporting scope proposal](incremental-scope-analytics-reporting.md),
  [reporting parity inventory](../reporting-parity-inventory.md),
  [report snapshot export contract](../report-snapshot-export-contract.md),
  [forms canister](forms-canister.md).
- **Current ICP and fixtures:** separate `kokonut_forms` canister with
  `forms_list_capital_forms`, valuation lifecycle/export methods,
  capacity/diversion/capture-risk methods and audit/storage methods; core
  delegation through `kokonut_core` stable ID **58** (`configure_forms_canister`
  / `forms_authorize`); Control Plane `/ops/forms` (`FormsPage.tsx`,
  `formsData.ts`, `formsData.test.ts`); tests
  `rust/canisters/kokonut-forms/tests/forms_registry.rs`;
  `tests/fixtures/icp/forms_capital_dictionary_parity.json`,
  `tests/test_icp_forms_capital_dictionary_parity.py`,
  `tests/fixtures/icp/forms_capital_accounting_crosswalk.json`,
  `tests/test_icp_forms_capital_accounting_crosswalk.py`; synthetic fixture
  `tests/fixtures/icp-retirement/adelphi/forms-capital.json`.
- **Legacy consumer sources named by the retirement document:**
  `schemas/postgres/330_capital_accounting.sql`
  (`capital_capacity_assessment`, `capital_diversion_observation`,
  `capital_capture_risk`, advisory views),
  `schemas/postgres/062_true_cost_accounting.sql`,
  `schemas/postgres/270_advantage_assessments.sql`,
  `schemas/seeds/023_impact_frameworks.sql`; `services/capital/capacity.py`,
  `services/capital/diversion.py`, `services/capital/capture.py`,
  `services/capital/cli.py`, `services/capital/accounting_report.py`,
  `services/capital/README.md`; `services/analytics/advantage_assessment.py`,
  `services/analytics/systems_thinking.py`,
  `services/analytics/true_cost_accounting.py`;
  `services/gateway/comprehensive_status_routes.py`;
  `services/export/reports/strategy.py` (registry key `capital_accounting` in
  `services/export/reports/__init__.py`), `services/abundance/*`;
  `extensions/kokonut-hooks/src/*`, `dashboards/directus/*`, recorded
  `dashboards/metabase/*` capital/cost joins; `docs/data-dictionary.md`,
  `docs/green-paper.md`, `docs/refactor/agents-domain-rules-reference.md`;
  candidate tests `tests/test_capital_accounting.py`,
  `tests/test_capital_accounting_error_redaction.py`,
  `tests/test_capital_cli_location_preflight.py`,
  `tests/test_advantage_assessment.py`,
  `tests/test_baserow_impact_reference_mapping.py`,
  `tests/test_gateway_comprehensive_status_reads.py`. Source inventory
  `docs/refactor/report-generator-source-inventory.json` maps
  `capital_accounting` to `services/export/reports/strategy.py`; the 94-type
  registry lives in `services/export/reports/__init__.py`.

## Current ICP coverage vs legacy reference

| Surface | Current ICP coverage | Legacy reference (exact sources) | Status under OD-04 |
|---|---|---|---|
| Canonical Forms dictionary and valuation lifecycle | `forms_list_capital_forms` returns canonical eight Forms in source order; valuations create/verify/reject/rework/publish; creator/reviewer separation, revocation/regrant replay, cross-tenant denial; `/ops/forms`; `forms_registry.rs`; dictionary parity fixture/test | Legacy seed/schema dictionary and advisory views in `schemas/postgres/330_capital_accounting.sql` and `schemas/seeds/023_impact_frameworks.sql`; divergences resolved by OD-05/OD-06 as recorded | Canonical dictionary decision preserved; reporting mapping not approved. G4/G5 remain open. |
| Capacity / diversion / capture-risk and valuation exports | `kokonut_forms` capacity/diversion/capture-risk records, paging, audit; valuation-only and all-record **JSON** export manifests with exact payload SHA-256; page-scoped bounded report in `/ops/forms`, **no global total or financial aggregation claim**; docs [forms canister](forms-canister.md) | `services/capital/capacity.py`, `diversion.py`, `capture.py`, `accounting_report.py`, `cli.py`; legacy `330_capital_accounting.sql` columns/computations/formulas/thresholds/composite report | Current ICP coverage is bounded internal JSON/page-scoped summary, not legacy report/export parity. G2/G3 remain owner-deferred (OD-11); G4 open. |
| Analytics / reports / accounts / abundance consumers | Generic `kokonut_analytics` metadata-only primitives only; no capital-specific projection mapping | `services/analytics/advantage_assessment.py`, `services/analytics/systems_thinking.py`, `services/analytics/true_cost_accounting.py`; `services/capital/accounting_report.py`; `services/export/reports/strategy.py` (`capital_accounting`); `services/abundance/*`; `services/gateway/comprehensive_status_routes.py` | Legacy reference under OD-04; no field/digest mapping, composite report port or populated-output parity. |
| Dashboards / hooks | `/ops/forms` rendered data/render tests only | `extensions/kokonut-hooks/src/*`, `dashboards/directus/*`, recorded `dashboards/metabase/*` capital/cost joins | Legacy reference under OD-04; no dashboard cutover or parity. |
| Browser / source lineage | `/ops/forms` rendered tests and anonymous capture; synthetic fixture only | Legacy routes/screens and real source exports (owner-gated/private) | Signed-in Orca pass deferred (OD-02), gate open (G5); synthetic-only (OD-01). |

## Consumer mapping

| Consumer | Legacy source files (exact) | Current ICP target / coverage | Recorded retirement action | OD-04 disposition and open owner input |
|---|---|---|---|---|
| Control Plane `/ops/forms` | `FormsPage.tsx`, `formsData.ts` | Same ICP route using `kokonut_forms` actor + core-delegated auth | retain as reference | Retained reference; rendered tests only; signed-in Orca capture open (G5/OD-02). |
| Capital capacity/diversion/capture services | `services/capital/capacity.py`, `diversion.py`, `capture.py`, `cli.py` | `kokonut_forms` capacity/diversion/capture-risk methods | migrate | Legacy service/schema checkpoint retained; no cutover approved here. |
| Capital accounting report | `services/capital/accounting_report.py` | Forms valuation/domain JSON export manifests and analytics projections (unmapped) | migrate | Legacy reference; retain report until G4 owner scope; no composite-report port, global total or parity claim. |
| Analytics consumers | `services/analytics/advantage_assessment.py`, `systems_thinking.py`, `true_cost_accounting.py` | `kokonut_analytics` projections (unmapped) | owner decision | Legacy reference under OD-04; preserve reads until reporting parity; OD-11 deferred formulas remain reference. |
| Gateway comprehensive status | `services/gateway/comprehensive_status_routes.py` | Core/Forms reads and analytics projections | migrate | Legacy route retained; no consumer migration approved. |
| Export/report consumers | `services/export/reports/strategy.py` (`capital_accounting` key), `services/export/reports/__init__.py`; `services/abundance/*`; generic `services/export/exporter.py`, `report_snapshot_export.py`, `report_snapshot_export_worker.py`, `artifact_storage.py` | ICP metadata-only export manifests | owner decision | Legacy reference until owner disposition; no CSV/binary/PDF/Zip/R2/object write, spreadsheet bridge or parity claim. |
| Directus hooks/dashboards | `extensions/kokonut-hooks/src/*`, `dashboards/directus/*` | Forms/core routes and projections (unmapped) | owner decision | Legacy reference; optional compatibility layer; no deletion. |
| Metabase dashboards | recorded `dashboards/metabase/*` capital/cost joins (no exact Forms-capital dashboard file is named in the retirement record) | `/ops/analytics` projections/export manifests (generic only) | owner decision | Legacy reference; no dashboard cutover or populated-output parity. |
| Candidate tests | `tests/test_capital_accounting.py`, `tests/test_capital_accounting_error_redaction.py`, `tests/test_capital_cli_location_preflight.py`, `tests/test_advantage_assessment.py`, `tests/test_baserow_impact_reference_mapping.py`, `tests/test_gateway_comprehensive_status_reads.py` | `forms_registry.rs`, frontend Forms tests, synthetic retirement drill | retain as reference | Retained reference; do not delete until the 30-check mapping records disposition. |

## Open owner decisions

1. **OD-04 / G4 reporting selection:** Confirm whether any legacy capital
   accounting report, `capital_accounting` report type, analytics consumer
   (`advantage_assessment.py`, `systems_thinking.py`,
   `true_cost_accounting.py`), export or dashboard is selected for mapping, or
   remains legacy reference. If selected, name exact reports/fields, source
   digests, scope/lifecycle filters, **metadata-only** boundary, fixture and
   rollback path. No formula, threshold or composite report is ported under
   this mapping; OD-11 deferrals remain.
2. **OD-04 consumer cutover:** Confirm per-consumer reference/migrate/defer and
   rollback for legacy services, `accounting_report.py`, `services/abundance/*`,
   `strategy.py`, Gateway comprehensive status, Directus/Metabase; no cutover
   approved.
3. **OD-04 privacy/retention:** Reporting-reader/consent/privacy mapping and
   global analytics/ClickHouse retention/legal-hold policy remain owner-input
   pending; TTL pruning stays disabled; no threshold approved;
   `scripts/check-clickhouse-retention-disposable.py` remains reference.
4. **OD-01 source lineage:** Real source exports/checksums/mappings/dry-run/
   apply/rollback remain owner-gated/private; synthetic fixture only.
5. **OD-02 browser:** Explicit batch deferral (19 Dec 2026) leaves signed-in
   Orca gate open (G5); no browser acceptance claim.
6. **OD-08 providers:** Any live provider/worker remains sandbox-only/deferred;
   no live adapter, credentials, network or external effect.
7. **OD-11 preserved deferrals:** Legacy `330_capital_accounting.sql` fields/
   statuses/formulas/thresholds/composite report and credit ledger stay
   outside the narrow Forms boundary; this mapping does not expand scope.

## Explicit non-claims

- No Forms reporting/export/dashboard/analytics parity, legacy report mapping,
  formula/composite-report port or populated-output parity is claimed or
  approved. The bounded page summary and JSON export manifests are not a
  global total, financial aggregation or legacy export-parity claim.
- No consumer cutover/migration, legacy service/report/dashboard/script
  deletion or domain retirement is approved; **G4 and G5 remain open**.
- No binary media, CSV/PDF/Zip artifact generation, spreadsheet bridge
  replacement, URL fetch, R2/object write or CID behavior change is approved;
  exports stay metadata/JSON-manifest bounded as currently documented, with no
  parity claim.
- No ClickHouse TTL pruning, retention/legal-hold threshold or
  reporting-reader/consent/privacy rule is approved; no public projection is
  added.
- No credit, reward, token, payment or financial execution is added or claimed.
- No real source export/private data, production deployment/acceptance or
  browser acceptance is claimed (OD-01/OD-02); no live provider is approved
  (OD-08).