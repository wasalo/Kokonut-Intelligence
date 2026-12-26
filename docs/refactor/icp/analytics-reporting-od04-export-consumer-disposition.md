# Analytics + reporting AR1/AR3/AR4 export and consumer disposition (OD-04)

**Status:** owner-selected AR1/AR3/AR4 disposition under OD-04 recorded 26 Dec
2026; **docs-only disposition — no analytics/reporting field or source-digest
mapping, report-generator/worker/artifact migration, consumer cutover, browser
acceptance, retention/TTL change, binary/R2 write, legacy deletion or domain
retirement is implemented or approved.** Separate AR2/G2 and AR5 mapping/
deferral was recorded 26 Dec 2026 in
[analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md)
(G2 deferred-owner-decision; AR5 owner-deferred; no new role/consent/privacy
rule or script port/deletion). Analytics + reporting remains
evidence-collection / owner decision pending.

Source basis: [analytics + reporting retirement](retirement/analytics-reporting.md)
G1/G3/G4, [reporting consumer mapping](reporting-consumer-mapping-analytics-reporting.md),
[incremental scope](incremental-scope-analytics-reporting.md) AR1/AR3/AR4,
[reporting/export/retention disposition](reporting-export-retention-disposition.md)
(OD-04 minimal batch posture 19 Dec 2026),
[analytics canister](analytics-canister.md),
[reporting parity inventory](../reporting-parity-inventory.md),
[report snapshot export contract](../report-snapshot-export-contract.md),
`services/analytics/*` (including `consent_resolver.py`,
`data_governance.py`, `data_quality.py`, `queries.py`, `backend.py` and domain
projection/report modules), `services/export/report_generator.py`,
`services/export/reports/__init__.py` and `reports/*`,
`services/export/exporter.py`, `spreadsheet_bridge.py`, `dataset_refresh.py`,
`artifact_storage.py`, `report_snapshot_export.py`,
`report_snapshot_export_worker.py`, `services/gateway/operator_auth.py`
reporting/export scopes, `schemas/postgres/026_ground_analytics.sql`, `343`,
`377`, `420`, `546`, `651`, `668`, `683`–`685`,
`docs/refactor/report-generator-*-inventory.json`,
`docs/refactor/metabase/*`, `docs/refactor/directus-parity-inventory.md`,
`rust/crates/kokonut-analytics/src/lib.rs`, `rust/canisters/kokonut-analytics/src/lib.rs`
and `rust/canisters/kokonut-analytics/tests/analytics_registry.rs`.

## Owner-selected disposition (26 Dec 2026)

Owner selected **AR1/AR3/AR4 explicit deferral/mapping-only under OD-04
minimal batch posture**:

- **AR1/G1 explicit deferral:** legacy analytics projections, views, reports,
  source-digest lineage, source tables/queries and reconciliation inputs remain
  legacy reference. No legacy view/report/field/source-digest is mapped to ICP
  `Projection`/`ReportSnapshot`, no projection kind/visibility/lifecycle or
  reconciliation-input mapping is selected, and no arbitrary SQL/source DB
  connection/automatic projection rebuild is approved. G1 is
  deferred-owner-decision.
- **AR3/G3 explicit deferral:** legacy report generators/workers, 94 report
  types/format enum (`Json`/`Csv`/`Pdf`/`Zip`) metadata,
  `report_generation_run`/`item` fields, report snapshot export request/
  attempt/lease/artifact digest/size/error fields, private artifact-store
  local/S3/R2 adapters, spreadsheet/CSV/CID/R2/binary artifacts and export
  workers remain legacy reference. Core `ReportSnapshot`/`ExportManifest`
  remain generic metadata-only digest bindings; no binary/CSV/PDF/Zip/JSON
  artifact generation/delivery, URL fetch, R2/object write, spreadsheet-bridge
  replacement, report-generator worker or export-manifest parity is added. G3
  is deferred-owner-decision.
- **AR4/G4 consumer mapping under OD-04:** all legacy analytics/reporting
  consumers remain legacy reference/owner-gated under the rollback checkpoint
  with no cutover, migration, dashboard migration or deletion; Control Plane
  `/ops/analytics` rendered tests remain functional UI evidence only; G4
  consumer mapping is recorded and G4 browser gate remains open under OD-02.
  G4 is partially-decided with signed-in Orca pass still open.
- **AR2/G2 and AR5 (separately recorded 26 Dec 2026):** Gateway reporting/
  export route scopes, reporting-reader roles/curated views,
  `consent_resolver.py`/`data_governance.py` rules and public-allowlist mapping
  (AR2/G2) and the port-needed/partial candidate checks (AR5) were recorded in
  [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md)
  as mapping-only deferral and explicit deferral: existing role/scope mapping
  recorded only; legacy routes/reader/consent-privacy rules and checks remain
  legacy reference/deferred; no new role template/location grant/OIDC rewrite/
  consent schema/resolver/redaction rule, script port or deletion; G2
  deferred-owner-decision; AR5 owner-deferred; global ClickHouse retention/
  legal-hold policy remains OD-04 owner input pending; no threshold or public
  release is approved.

| Surface | Legacy reference (kept for rollback/reference) | ICP state today | Disposition |
|---|---|---|---|
| Analytics projections/views/reports and source-digest lineage | `services/analytics/*` domain projections/reports/queries/backend/PostgreSQL adapter; schemas `026`, `343`, `377`, `420`, `546` and related reporting views | Generic `kokonut_analytics` `Projection`/`ReportSnapshot`/`ExportManifest` metadata-only primitives with supplied source/payload digests and `analytics_reconcile`; no legacy field/source-digest mapping | **AR1/G1 deferred / legacy reference:** no view/report/field/source-digest/reconciliation-input mapping, arbitrary SQL/catalog execution, source DB connection, live source inference, automatic projection rebuild or private source exposure |
| Report generators, workers and export artifacts | `services/export/report_generator.py`, `services/export/reports/__init__.py` (94-type registry) and `reports/*`, `exporter.py`, `spreadsheet_bridge.py`, `dataset_refresh.py`, `artifact_storage.py`, `report_snapshot_export.py`, `report_snapshot_export_worker.py`; `343`, `546`, `651`, `668`, `683`–`685`; report-generator inventories and export contract | Core analytics export manifests are `Ready` digest bindings only; no file generated; no live worker or object store | **AR3/G3 deferred / legacy reference:** no report-generator worker, binary/CSV/PDF/Zip/JSON artifact generation/delivery, spreadsheet-bridge replacement, URL fetch, R2/object-store write, CID behavior change or export-manifest parity |
| Native public reads/query port and curated views/cards | `public_metric_summary`/`public_location_directory` typed requests over views `v_public_metric_summary`/`v_public_farm_summary`; `377`/`420`/`546`; three curated `kokonut_reporting` views/cards and inventories | Core public output only `analytics_public_projection` allowlist (published + public + explicit consent + non-empty summary); private/partner reads gated | **Legacy reference / owner-gated:** no new public projection/view, catalog for all services, private data release or populated-output parity; public allowlist/capability gates unchanged; AR2/G2 mapping-only deferral recorded 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md) |
| Dashboards, hooks and BI | `extensions/kokonut-hooks/src/*`, `dashboards/directus/*`, `dashboards/metabase/*`, `docs/refactor/metabase/kokonut-reporting-cards.json`, `metabase-reporting-contract.md`, `metabase-source-inventory.md`, `directus-parity-inventory.md` | `/ops/analytics` generic metadata-only UI and rendered role/consent/allowlist tests; anonymous captures only | **AR4/G4 deferred / legacy reference:** no dashboard cutover, historical Metabase/domain dashboard parity, published-output parity or consumer retirement |
| Consumers and browser | Control Plane `/ops/analytics` (`AnalyticsPage.tsx`, `analyticsData.ts`); `services/analytics/*`; report/export services/workers; Gateway reporting/export routes/scopes; consent/privacy resolver; Directus/Metabase; candidate tests/scripts | Core analytics canister/route and rendered tests; no signed-in Orca capture | **AR4/G4 consumer mapping recorded / legacy reference:** no cutover/migration/deletion; rollback checkpoint preserved; signed-in Orca pass remains open under OD-02; candidate checks/scripts retained, no deletion (AR5 owner-deferred 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md)) |
| ClickHouse and retention | ClickHouse outbox/rollups and `scripts/check-clickhouse-retention-disposable.py` (reference) | No analytics retention policy or TTL pruning enabled | **Legacy reference / owner input:** TTL pruning disabled; global analytics/ClickHouse retention and legal-hold policy pending; no threshold approved or invented; AR5 keeps `check-clickhouse-retention-disposable.py` partially-mapped/deferred |

Any future AR1/AR3/AR4 selection (or separate AR2/AR5 selection recorded in
[analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md))
requires a separate owner-approved PR naming exact views/reports/fields,
canonical source/payload digest computation, projection kind/visibility/
lifecycle scope, reconciliation identifiers, report-artifact boundary,
reporting-reader/consent/privacy and retention/legal-hold rules, consumer
cutover/rollback path, fixture and rollback evidence. No telemetry pipeline, reporting parity or production monitoring is
implied or approved.

## Out of scope / non-claims

- No analytics/reporting field/source-digest mapping, consent/privacy/route
  role mapping, report-generator/worker/artifact migration, dashboard parity or
  populated-output parity is added or approved; AR1/G1 and AR3/G3 explicit
  deferrals keep legacy outputs reference-only.
- No consumer cutover/migration, legacy script/service/route/dashboard
  deletion or domain retirement is approved; AR4/G4 consumer mapping is
  recorded with browser gate open under OD-02; G1/G2/G3 deferred-owner-decision;
  G4 partially-decided; AR2/G2 and AR5 separately mapped/deferred 26 Dec 2026
  with AR5 owner-deferred.
- No binary media, CSV/PDF/Zip/JSON artifact generation/delivery, URL
  fetching, R2/object-store write or live connectivity, spreadsheet-bridge
  replacement, CID persistence behavior change, report-generator worker or
  export-manifest parity is approved; no ClickHouse TTL pruning, retention/
  legal-hold threshold, reporting-reader/consent/privacy rule, public
  projection/view or private data release is approved.
- No arbitrary SQL/catalog execution, source database connection, automatic
  projection rebuild from live data, provider/chain write, private pilot data,
  real source export (OD-01), live provider (OD-08), production acceptance or
  browser acceptance (OD-02) is claimed; no code, schema/migration,
  Candid/bindings or Wasm change is implemented.
