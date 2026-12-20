# Reporting and consumer mapping — Inventory + harvest (OD-04)

**Status:** documentation-only mapping record under the owner-confirmed OD-04
minimal batch posture (19 Dec 2026): **mapping docs only**; legacy reports,
exports and dashboards remain legacy reference; ClickHouse TTL pruning stays
disabled; export manifests remain metadata-only; no binary media, R2/object
write, retention/legal-hold threshold, reporting parity, consumer cutover,
legacy deletion or browser acceptance is approved or implemented. Inventory +
harvest remains evidence-collection / owner decision pending.

## Source basis

- **Retirement evidence:** [inventory + harvest retirement](retirement/inventory-harvest.md)
  records **G6** (blocking, open): legacy CSV/report/dashboard/analytics
  consumers (`04_harvest_sales`, `05_loss_rate`, `08_eagle_view_harvest`,
  export bridge, analytics/metric calculators) are not mapped to ICP
  analytics/export-manifest parity evidence; **G7** (blocking, open):
  signed-in Orca browser pass and inventory/harvest workflow capture remain
  open. G3 is closed by OD-07 exact unit aliases only, G4 is closed by harvest
  publication lifecycle work; G1, G2 and G5 remain as recorded and are not
  changed here. G6 is pending a gap-fix PR and owner reporting scope (OD-04).
- **Disposition and sync references:**
  [reporting/export/retention disposition](reporting-export-retention-disposition.md),
  [owner decision packet](owner-decision-packet.md) (OD-01, OD-02, OD-04,
  OD-07, OD-08),
  [owner disposition gap sync](owner-disposition-gap-sync-batch-two.md),
  [inventory + harvest scope proposal](incremental-scope-inventory-harvest.md),
  [analytics + reporting scope proposal](incremental-scope-analytics-reporting.md),
  [reporting parity inventory](../reporting-parity-inventory.md),
  [report snapshot export contract](../report-snapshot-export-contract.md).
- **Current ICP and fixtures:** core stable IDs **48** inventory items, **49**
  inventory events, **50** harvest; methods `create_inventory_item`,
  `reserve_inventory`, `release_inventory`, `consume_inventory`,
  `consume_available_inventory`, `replenish_inventory`, `record_inventory_loss`,
  `reconcile_inventory`, `adjust_inventory`, `get_inventory_item`,
  `list_inventory_items`, `list_inventory_events`, `record_harvest`,
  `submit_harvest`, `verify_harvest`, `reject_harvest`, `publish_harvest`,
  `get_harvest`, `list_harvest`; `rust/crates/kokonut-farm`;
  `/ops/farm-operations` (`FarmOperationsScreen.tsx`,
  `farmOperationsData.ts`); `rust/canisters/kokonut-core/tests/inventory_harvest.rs`;
  `tests/fixtures/icp/inventory_unit_mapping.json`;
  `tests/test_icp_inventory_unit_mapping.py`; synthetic fixture
  `tests/fixtures/icp-retirement/adelphi/inventory-harvest.json`. No dedicated
  inventory/harvest reporting mapping fixture is present.
- **Legacy consumer sources named by the retirement document:**
  `docs/openapi.yaml` (`/items/harvest_event`), `services/export/exporter.py`,
  `services/export/reports/operations.py`, `services/analytics/*`,
  `services/metrics/calculators/loss_rate_pct.py`,
  `services/ingestion/harvest_manager.py`,
  `services/workflow_specs/harvest_event.py`,
  `services/mobile/field-collector.html` (`harvest_v1` form),
  `extensions/kokonut-hooks/src/*`, `dashboards/directus/*`,
  `dashboards/metabase/01_farm_operations.json`,
  `dashboards/metabase/04_harvest_sales.json`,
  `dashboards/metabase/05_loss_rate.json`,
  `dashboards/metabase/08_eagle_view_harvest.json`,
  `docs/workflow-harvest-event.md`, `docs/data-dictionary.md`; source-only
  inventories `docs/refactor/report-generator-source-inventory.json`,
  `docs/refactor/report-generator-query-scope-inventory.json`,
  `docs/refactor/report-generator-helper-scope-inventory.json`; registry
  `services/export/reports/__init__.py` (94 report types across 15 modules).

## Current ICP coverage vs legacy reference

| Surface | Current ICP coverage | Legacy reference (exact sources) | Status under OD-04 |
|---|---|---|---|
| Inventory / harvest records and lifecycle | Core `InventoryItem`/`InventoryEvent`/`Harvest` records, conserved quantities, closed `QuantityUnit`, append-only events, harvest Draft/Submitted/Verified/Published/Rejected lifecycle; `inventory_harvest.rs`; `/ops/farm-operations` | `schemas/postgres/003_operations.sql` (`harvest_event`), `013_prd_completion.sql` (`inventory_event`), `055_organic_certification.sql` (`harvest_handling_record`), `416_sensor_harvest_cache_invalidation.sql`; Gateway/ingestion services | Current core coverage is record/conservation/lifecycle only; not reporting parity. G1/G2/G5/G6/G7 statuses unchanged. |
| Units / loss metric | OD-07 exact aliases only (`kg`→Kilogram, `tonnes`→Tonne, `bags`→Bag, `bunches`→Bunch, `liters`→Liter, `grams`→Gram, `unit`→Unit), no conversion or rounding; `loss_rate_pct` is one implemented metric | `services/metrics/calculators/loss_rate_pct.py`; legacy free-form `harvest_event.unit` / `loss_unit` | Unit decision closed and preserved; legacy calculator/report formulas are not mapped or ported. |
| Reporting / dashboards / analytics | Generic `kokonut_analytics` metadata-only primitives (`Projection`, `ReportSnapshot`, `ExportManifest`, reconciliation, public allowlist) only; no inventory/harvest projection, digest or dashboard | `services/export/reports/operations.py`, `services/export/exporter.py`, `services/analytics/*`, `services/metrics/calculators/loss_rate_pct.py`, `dashboards/metabase/01_farm_operations.json`, `04_harvest_sales.json`, `05_loss_rate.json`, `08_eagle_view_harvest.json`, `dashboards/directus/*` | Legacy reference. G6 open; no populated-output, dashboard or reporting parity claim. |
| Exports / artifacts | Metadata-only analytics export manifests only; no file generation | `services/export/exporter.py`, `services/export/reports/operations.py`, `services/export/report_snapshot_export.py`, `services/export/report_snapshot_export_worker.py`, `services/export/artifact_storage.py`, optional `PrivateArtifactStore` local/R2 adapter per [report snapshot export contract](../report-snapshot-export-contract.md) | Legacy reference; no CSV/binary/PDF/Zip/R2/object write, URL fetch or export-manifest parity. |
| Field capture / browser | `/field/capture` queue/receipts; `/ops/farm-operations` rendered inventory/harvest states (`FarmOperationsScreen.test.tsx`) | `services/mobile/field-collector.html` (`harvest_v1`), Gateway `/field/records` and legacy `/items/harvest_event` route | Retained reference / owner decision; signed-in Orca capture deferred (OD-02), gate open (G7). |
| Source lineage | Core `source_record`/`source_version`; synthetic fixture only | Real source exports/checksums/mappings owner-gated/private | Synthetic-only batch disposition (OD-01); no real-data parity or rollback claim. |

## Consumer mapping

| Consumer | Legacy source files (exact) | Current ICP target / coverage | Recorded retirement action | OD-04 disposition and open owner input |
|---|---|---|---|---|
| Control Plane `/ops/farm-operations` | `FarmOperationsScreen.tsx`, `farmOperationsData.ts` | Same ICP route using core inventory/harvest methods | retain as reference | Retained reference; rendered tests only; signed-in Orca workflow capture open (G7/OD-02). |
| OpenAPI generic items API | `docs/openapi.yaml` (`/items/harvest_event`) | `kokonut_core` harvest methods | migrate | Legacy reference; keep items API until owner cutover/redirect; no route migration approved here. |
| Field Collector mobile form | `services/mobile/field-collector.html` (`harvest_v1` form) | `/field/capture` queue/receipts and import reconciliation | owner decision | Retained reference; keep form/offline path until Field Collector cutover is owner-approved. |
| Harvest workflow spec | `services/workflow_specs/harvest_event.py` | Core harvest lifecycle + durable workflow/outbox (generic) | migrate | Legacy reference; retain worker spec until workflow/outbox cutover is owner-approved. |
| Harvest ingestion manager | `services/ingestion/harvest_manager.py` | Source-agnostic `kokonut_import` plan/dry-run/reconcile | owner decision | Retained reference until owner import decision; no live ingestion/source claim (OD-01). |
| Directus hooks | `extensions/kokonut-hooks/src/*` | Core write methods, audit, validation | owner decision | Legacy reference; optional compatibility layer; no deletion. |
| Directus dashboards | `dashboards/directus/*` | `/ops/farm-operations` and analytics projections (unmapped) | owner decision | Legacy reference under OD-04; no dashboard migration/parity. |
| Metabase dashboards | `dashboards/metabase/01_farm_operations.json`, `04_harvest_sales.json`, `05_loss_rate.json`, `08_eagle_view_harvest.json`; corresponding `dashboards/metabase/sql/` SQL files (`01_farm_operations.sql`, `04_harvest_sales.sql`, `05_loss_rate.sql`, `08_eagle_view_harvest.sql`) | `/ops/analytics` projections/export manifests (generic only) | owner decision | Legacy reference under OD-04; no dashboard cutover or populated-output parity claim. |
| Export/report services | `services/export/exporter.py`, `services/export/reports/operations.py` | ICP import dry-run/reconciliation and metadata-only analytics export manifests | migrate | Legacy reference; no CSV/spreadsheet/binary artifact delivery, R2/object write or spreadsheet-bridge replacement. G6 stays open. |
| Analytics/metrics consumers | `services/analytics/*`, `services/metrics/calculators/loss_rate_pct.py` | Core metric `loss_rate_pct` and `kokonut_analytics` generic projections | migrate | Legacy reference; calculator/report fields and projection digests unmapped; preserve legacy reads until owner reporting/metric parity. |
| Candidate tests/scripts | `tests/test_harvest_*.py`, `tests/test_operator_mobile_operations_inventory_contract.py`, `tests/test_baserow_harvest_sales_mapping.py`, `scripts/check-resource-efficiency-disposable.py` | `inventory_harvest.rs`, synthetic retirement drill | retain as reference | Retained reference; do not delete until the 30-check mapping records disposition. |

## Open owner decisions

1. **OD-04 / G6 reporting selection:** Confirm whether any inventory/harvest
   report type, `loss_rate_pct` report/dashboard, CSV export, analytics
   projection or dashboard (`04_harvest_sales`, `05_loss_rate`,
   `08_eagle_view_harvest`, `01_farm_operations`, export bridge, analytics
   consumers) is selected for mapping, or explicitly remains legacy reference.
   If selected, name exact report/projection, source digest/lineage evidence,
   scope/lifecycle filters, units/rounding (preserving OD-07 exact aliases and
   no conversion), reconciliation input keys, fixture and rollback path.
2. **OD-04 consumer cutover:** Confirm per-consumer reference/migrate/defer and
   rollback for OpenAPI `/items/harvest_event`, Field Collector flow, export
   services, Directus/Metabase dashboards and analytics consumers; no cutover
   or migration is approved now.
3. **OD-04 privacy/retention:** Reporting-reader/consent/privacy mapping and
   global analytics/ClickHouse retention/legal-hold policy remain owner-input
   pending; TTL pruning stays disabled; no threshold approved;
   `scripts/check-clickhouse-retention-disposable.py` remains reference.
4. **OD-01 source lineage:** Real source exports/checksums/mappings/dry-run/
   apply/rollback remain owner-gated/private; synthetic Adelphi fixture only.
5. **OD-02 browser:** Explicit batch deferral (19 Dec 2026) leaves signed-in
   Orca gate open (G7); no browser acceptance claim.
6. **OD-08 providers:** Any live provider/ingestion/export worker remains
   sandbox-only/deferred; no live adapter, credentials, network or external
   effect.
7. **Existing open domain gaps:** G1 inventory business fields, G2 harvest/
   organic fields and G5 role/location grant mapping remain as recorded; this
   mapping does not close or expand them.

## Explicit non-claims

- No inventory/harvest reporting parity, dashboard parity, field/view/source
  digest mapping, populated-output parity or export-manifest parity is claimed.
- No consumer cutover/migration, legacy/service/dashboard deletion, script
  deletion or domain retirement is approved; **G6 and G7 remain open**.
- No binary media, CSV/PDF/Zip/JSON artifact generation, spreadsheet bridge
  replacement, URL fetch, R2/object write, CID change or live ingestion/source
  connection is approved.
- No ClickHouse TTL pruning, retention/legal-hold threshold or
  reporting-reader/consent/privacy rule is approved; no public projection is
  added.
- No unit conversion or rounding is introduced beyond OD-07 exact aliases; no
  organic/cost/loss formulas are invented.
- No real source export/private data, production deployment/acceptance or
  browser acceptance is claimed (OD-01/OD-02); no live provider is approved
  (OD-08).