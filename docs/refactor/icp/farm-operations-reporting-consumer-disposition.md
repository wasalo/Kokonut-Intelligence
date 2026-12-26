# Farm operations reporting, export and consumer disposition (G5 / OD-04)

**Status:** owner-selected G5 explicit deferral under OD-04 recorded 25 Dec
2026; **docs-only disposition — no farm reporting/export/analytics parity,
consumer cutover, retention/TTL change, binary/CSV/R2 write, legacy deletion
or domain retirement is implemented or approved.** Farm operations remains
evidence-collection / owner decision pending.

Source basis: [farm operations retirement](retirement/farm-operations.md) G5,
[reporting consumer mapping](reporting-consumer-mapping-farm-operations.md),
[reporting/export/retention disposition](reporting-export-retention-disposition.md)
(OD-04 minimal batch posture 19 Dec 2026),
[farm role capability mapping](farm-role-capability-mapping.md),
[farm use-gate proposal](farm-use-gate-proposal.md),
`services/export/reports/core.py` (`farm_summary`) and
`services/export/reports/__init__.py` (94-type registry),
`services/export/exporter.py`, `services/export/spreadsheet_bridge.py`,
`services/export/report_snapshot_export.py`,
`services/export/report_snapshot_export_worker.py`,
`services/export/artifact_storage.py`, `services/analytics/*`,
`dashboards/metabase/01_farm_operations.json` and
`dashboards/metabase/sql/01_farm_operations.sql`,
`dashboards/directus/*`, `extensions/kokonut-hooks/src/*`,
`docs/refactor/report-generator-source-inventory.json`,
`docs/refactor/report-generator-query-scope-inventory.json`,
`docs/refactor/report-generator-helper-scope-inventory.json`,
`schemas/postgres/003_operations.sql`, `359`, `383`–`386`, `404`, `728`,
`734`, and core `kokonut_core`/`kokonut_analytics` farm/analytics methods.

## Owner-selected disposition (25 Dec 2026)

Owner selected **G5 explicit deferral under OD-04**: legacy farm operations
reports, CSV/spreadsheet exports, analytics projections/consumers, Directus/
Metabase dashboards and export workers remain **legacy reference** under the
OD-04 mapping-docs-only/minimal retention posture (19 Dec 2026). No farm
report key (`farm_summary` or other registry type), source view/query,
source/payload digest, projection, dashboard, CSV/spreadsheet artifact or
export manifest is selected for mapping to ICP evidence in this slice. Core
`FarmActivity`/lifecycle and generic `kokonut_analytics` metadata-only
primitives remain bounded functional coverage only; no farm-specific
projection, aggregation, reconciliation input, report/dashboard or
export-manifest parity is claimed or approved. G5 is deferred-owner-decision;
G6 signed-in Orca browser gate remains open under OD-02.

| Surface | Legacy reference (kept for rollback/reference) | ICP state today | G5 disposition |
|---|---|---|---|
| Farm summary report and reporting registry | `services/export/reports/core.py` (`farm_summary`), `services/export/reports/__init__.py` (94-type registry), report-generator source/query/helper inventories | Core `FarmActivity` lifecycle/authorization and generic `kokonut_analytics` metadata-only primitives; no farm report mapping or digest/lineage parity | **Deferred / legacy reference:** no report key, source view/query, canonical digest, aggregation or field mapping; no report generation or populated-output parity |
| CSV/spreadsheet exports and artifacts | `services/export/exporter.py`, `services/export/spreadsheet_bridge.py`, `services/export/report_snapshot_export.py`, `services/export/report_snapshot_export_worker.py`, `services/export/artifact_storage.py`; report snapshot export contract (optional R2 adapter, worker default-off) | Core analytics export manifests are `Ready` digest bindings only; no file is generated | **Deferred / legacy reference:** no CSV/PDF/Zip/JSON/binary artifact generation, spreadsheet-bridge replacement, URL fetch, R2/object-store write, CID behavior change or export-manifest parity |
| Analytics projections, views and consumers | `services/analytics/*`, report generator/query/helper inventories, `scripts/check-clickhouse-retention-disposable.py` (reference) | Generic `kokonut_analytics` projection/snapshot/reconcile primitives only; no farm-specific projection/source-digest/reconciliation mapping | **Deferred / legacy reference:** no farm projection/query/source-digest/reconciliation mapping; ClickHouse TTL pruning stays disabled; no retention/legal-hold threshold approved |
| Dashboards and optional adapters | `dashboards/metabase/01_farm_operations.json`, `dashboards/metabase/sql/01_farm_operations.sql`, `dashboards/directus/*`, `extensions/kokonut-hooks/src/*` | `/ops/farm-operations` and `/ops/analytics` generic routes only | **Deferred / legacy reference:** no dashboard migration, cutover, parity claim or deletion; optional Directus compatibility remains reference |
| Consumer routes, intake, workflow spec and candidate checks | Legacy Control Plane `/field/records`, Gateway farm-activity routes/operator scopes/intake queue, `services/workflow_specs/farm_activity.py`, candidate checks/tests | `/ops/farm-operations` and `/field/capture` retained reference; OD-06 role mapping and use-gate disposition unchanged | **Legacy reference / owner-gated:** no cutover, route migration, workflow parity or script/test deletion; rollback checkpoint preserved; G6 signed-in Orca gate stays open under OD-02 |
| `/ops/farm-operations` rendered evidence | Rendered role/action tests in `FarmOperationsScreen.test.tsx` | Functional rendered UI evidence only; no signed-in capture | **Retain as reference; G6 open:** no browser acceptance, signed-in Orca capture or UI cutover claimed |

Any future G5 selection requires a separate owner-approved PR naming exact
report key/source files/views, canonical source/payload digest computation,
projection kind/visibility/scope, lifecycle/publication filters,
reconciliation identifiers, reporting-reader/consent/privacy mapping, retention/
legal-hold policy (OD-04), fixture and rollback path. No telemetry pipeline,
reporting parity or production monitoring is implied or approved.

## Out of scope / non-claims

- No farm operations reporting parity, report/export/query/source-digest/field
  mapping, dashboard parity, populated-output parity or analytics projection/
  reconciliation mapping is added or approved.
- No consumer cutover, route migration, dashboard migration, legacy delete,
  script delete or domain retirement is approved; G5 is
  deferred-owner-decision, G6 remains open under OD-02, and G1–G4 are
  unchanged (G1 selected-subset, G2 closed, G3 mapped-owner-decision-recorded,
  G4 closed).
- No binary media, CSV/PDF/Zip/JSON artifact generation, spreadsheet-bridge
  replacement, URL fetching, R2/object-store write, CID behavior change or
  export-manifest parity is approved; no ClickHouse TTL pruning, analytics
  retention policy, legal-hold threshold, reporting-reader/consent/privacy
  rule or public projection change is approved.
- No real canonical source export/private pilot data, production deployment/
  acceptance or browser acceptance is claimed (OD-01/OD-02); no live provider,
  network call, credential or external effect is approved (OD-08); no code,
  schema/migration, Candid/bindings or Wasm change is implemented.
