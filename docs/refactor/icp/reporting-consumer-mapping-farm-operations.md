# Reporting and consumer mapping — Farm operations (OD-04)

**Status:** documentation-only mapping record. The owner-confirmed OD-04
minimal batch posture (19 Dec 2026) applies: **mapping docs only**; legacy
reports, exports and dashboards remain legacy reference; ClickHouse TTL
pruning stays disabled; export manifests remain metadata-only; no binary
media, R2/object write, retention/legal-hold threshold, reporting parity,
consumer cutover, legacy deletion or browser acceptance is approved or
implemented. Farm operations remains evidence-collection / owner decision
pending. G5 is deferred-owner-decision with explicit reporting/export/analytics
consumer deferral recorded 25 Dec 2026 in
[farm operations reporting/consumer disposition](farm-operations-reporting-consumer-disposition.md);
remaining G1 legacy extras are explicitly owner-deferred 26 Dec 2026 in
[farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md)
under OD-06/OD-04; G6 remains open/deferred under OD-02 by owner acceptance 26
Dec 2026 (no browser acceptance or UI cutover).

## Source basis

- **Retirement evidence:** [farm operations retirement](retirement/farm-operations.md)
  records **G5** (blocking, `deferred-owner-decision`): G5 explicit deferral
  recorded 25 Dec 2026 in
  [farm operations reporting/consumer disposition](farm-operations-reporting-consumer-disposition.md)
  — legacy reports/exports/projections/dashboards/analytics consumers remain
  legacy reference under OD-04; no reporting/export/analytics parity,
  projection/source-digest mapping, dashboard cutover or retention/TTL change;
  **G6** (blocking, open): signed-in Orca browser pass and `/ops/farm-operations`
  / legacy `/field/records` cutover acceptance remain open/deferred under OD-02
  by owner acceptance 26 Dec 2026. G1 is selected-subset-implemented with
  remaining outputs/reported metrics, `source_raw`, `updated_by`,
  `submitted_at` and other unlisted extras explicitly owner-deferred 26 Dec
  2026 under OD-06/OD-04 in
  [farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md);
  G2 is closed, G3 is mapped-owner-decision-recorded and G4 is closed; none is
  changed by this document.
- **Disposition and sync references:**
  [reporting/export/retention disposition](reporting-export-retention-disposition.md),
  [farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md),
  [owner decision packet](owner-decision-packet.md) (OD-01, OD-02, OD-04,
  OD-06, OD-08),
  [owner disposition gap sync](owner-disposition-gap-sync-batch-two.md),
  [analytics + reporting scope proposal](incremental-scope-analytics-reporting.md),
  [reporting parity inventory](../reporting-parity-inventory.md),
  [report snapshot export contract](../report-snapshot-export-contract.md).
- **Current ICP and crosswalk sources:**
  `rust/canisters/kokonut-core/tests/farm_operations.rs`,
  `apps/frontend/apps/control-plane/src/modules/general-operations/FarmOperationsScreen.tsx`
  (UI test `FarmOperationsScreen.test.tsx`), `farmOperationsData.ts`,
  `tests/fixtures/icp/farm_operations_crosswalk.json`,
  `tests/test_icp_farm_operations_crosswalk.py`,
  [farm role capability mapping](farm-role-capability-mapping.md),
  [farm use-gate proposal](farm-use-gate-proposal.md), and synthetic fixture
  `tests/fixtures/icp-retirement/adelphi/farm-operations.json`.
- **Legacy consumer inventory sources named by the retirement document:**
  `services/export/exporter.py`, `services/export/spreadsheet_bridge.py`,
  `services/analytics/*`, `extensions/kokonut-hooks/src/*`,
  `dashboards/directus/*`, `dashboards/metabase/01_farm_operations.json` and
  `dashboards/metabase/sql/01_farm_operations.sql`. The reporting inventory
  registry (`services/export/reports/__init__.py`) maps `farm_summary` to
  `services/export/reports/core.py`; source-only inventories are
  `docs/refactor/report-generator-source-inventory.json`,
  `docs/refactor/report-generator-query-scope-inventory.json` and
  `docs/refactor/report-generator-helper-scope-inventory.json`.
  `docs/refactor/metabase-source-inventory.md` and
  `docs/refactor/directus-parity-inventory.md` describe optional presentation
  adapters and their open parity boundaries.

## Current ICP coverage vs legacy reference

| Surface | Current ICP coverage | Legacy reference (exact sources) | Status under OD-04 |
|---|---|---|---|
| Farm activity record and lifecycle | `kokonut_core` stable ID **47** (`FARM_ACTIVITY`); `create_farm_activity`, `submit_farm_activity`, `verify_farm_activity`, `reject_farm_activity`, `request_farm_activity_rework`, `publish_farm_activity`, `close_farm_activity_exception`, `edit_farm_activity`, `get_farm_activity`, `list_farm_activity`; `rust/crates/kokonut-farm`; `/ops/farm-operations` and `/field/capture`; PocketIC `farm_operations.rs` | `schemas/postgres/003_operations.sql`, `359_activity_scope_and_outputs.sql`, `383_farm_activity_workflow_events.sql`, `384_farm_activity_lifecycle_guards.sql`, `385_farm_activity_draft_edit_events.sql`, `386_farm_activity_consent_use_gate.sql`, `404_gateway_farm_activity_operations.sql`, `728_farm_activity_operator_event_signed_location_rls.sql`, `734_runtime_farm_activity_workflow_event_append_only.sql`; Gateway routes in `services/gateway/farm_activity_routes.py` | Current core coverage is record lifecycle/authorization and owner-selected fields only; it is not reporting parity. G5 deferred-owner-decision with G5 explicit deferral recorded 25 Dec 2026; G1 remaining extras explicitly owner-deferred 26 Dec 2026 in [farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md); G6 open/deferred under OD-02 by owner acceptance 26 Dec 2026. |
| Reporting / analytics projections | Generic `kokonut_analytics` metadata-only primitives (`Projection`, `ReportSnapshot`, `ExportManifest`, reconciliation, public allowlist) per [analytics canister](analytics-canister.md); **no farm-specific projection, source-digest mapping, aggregation, or dashboard** | `services/export/reports/core.py` (`farm_summary`), `services/export/reports/__init__.py` (94-type registry), `services/export/report_generator.py`, `services/analytics/*`, `dashboards/metabase/01_farm_operations.json`, `dashboards/metabase/sql/01_farm_operations.sql`, `dashboards/directus/*` | Legacy reference; G5 explicitly owner-deferred 25 Dec 2026 in [farm operations reporting/consumer disposition](farm-operations-reporting-consumer-disposition.md) (G5 deferred-owner-decision); no farm report/view is mapped to ICP projection kinds, visibility, source/payload digests or `analytics_reconcile` inputs. |
| Exports / spreadsheet / artifacts | Core analytics export manifests are `Ready` digest bindings only; no file is generated | `services/export/exporter.py`, `services/export/spreadsheet_bridge.py`, `services/export/report_snapshot_export.py`, `services/export/report_snapshot_export_worker.py`, `services/export/artifact_storage.py`; [report snapshot export contract](../report-snapshot-export-contract.md) (private JSON/artifact request lifecycle, optional R2 adapter, worker default-off) | Legacy reference; G5 explicitly owner-deferred 25 Dec 2026 in [farm operations reporting/consumer disposition](farm-operations-reporting-consumer-disposition.md) (G5 deferred-owner-decision); no CSV/spreadsheet bridge replacement, binary/PDF/Zip/JSON artifact generation, R2/object write, URL fetch or export-manifest parity claim. |
| Browser / consumer workflow | `/ops/farm-operations` rendered role/action tests (`FarmOperationsScreen.test.tsx`); `/field/capture` queue/receipts | Legacy Control Plane `/field/records` (`FarmActivityListPage.tsx`) and Gateway routes | `/ops/farm-operations` retained reference; `/field/records` remains legacy reference with no cutover. Signed-in Orca pass deferred (OD-02); owner acceptance keeping G6 open/deferred recorded 26 Dec 2026 in [farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md); rendered tests/anonymous captures functional only; gate stays open (G6). |
| Source lineage and import | Core `source_record` / `source_version`; synthetic fixture/drill only | Legacy source exports/mappings remain owner-gated/private | Synthetic-only batch disposition (OD-01); no real-data parity, dry-run, apply, reconciliation or rollback claim. |

## Consumer mapping

| Consumer | Legacy source files (exact) | Current ICP target / coverage | Recorded retirement action | OD-04 disposition and open owner input |
|---|---|---|---|---|
| Control Plane `/field/records` | `FarmActivityListPage.tsx`; Gateway `/operator/api/farm-activity-records*` (`services/gateway/farm_activity_routes.py`, `services/gateway/operator_auth.py`) | `/ops/farm-operations` and `/field/capture` | migrate | Legacy reference; **no cutover approved**. Owner must confirm cutover/rollback and browser acceptance; OD-02 batch deferral and 26 Dec 2026 owner acceptance leave G6 open/deferred (see [farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md)). |
| Control Plane `/ops/farm-operations` | `FarmOperationsScreen.tsx`, `farmOperationsData.ts` | Same ICP route using `kokonut_core` methods | retain as reference | Retained reference; rendered tests functional evidence only; signed-in Orca capture open (OD-02/G6); owner acceptance keeping G6 open/deferred recorded 26 Dec 2026 in [farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md). |
| Gateway farm-activity routes | `services/gateway/farm_activity_routes.py`, `services/gateway/farm_activity_records.py`, `services/gateway/farm_activity_lifecycle.py`, `services/gateway/farm_activity_roles.py`, `services/gateway/farm_activity_workflow.py`, `services/gateway/farm_activity_intake_responses.py` | `kokonut_core` farm activity methods with idempotency keys | migrate | Legacy routes/grants remain under rollback checkpoint; no consumer migration approved by this mapping. |
| Gateway intake queue | `services/gateway/farm_activity_workflow.py`; legacy `offline_collection` / Field Collector path | `/field/capture` queue/receipts and `kokonut_import` reconciliation | owner decision | Retained reference; Field Collector cutover/use-gate prerequisites remain in [farm use-gate proposal](farm-use-gate-proposal.md). |
| Gateway operator auth / roles | `services/gateway/operator_auth.py`, `services/gateway/farm_activity_roles.py` | Core owner/member capabilities; [farm role capability mapping](farm-role-capability-mapping.md) records mapping | migrate | Recorded role mapping (OD-06) unchanged; legacy grants remain under rollback checkpoint until owner cutover. |
| Directus hooks | `extensions/kokonut-hooks/src/*` | Core write methods, audit and validation | owner decision | Legacy reference; Directus remains optional compatibility layer; no migration/deletion. |
| Directus dashboards | `dashboards/directus/*` | `/ops/farm-operations` and `kokonut_analytics` projections (unmapped) | owner decision | Legacy reference under OD-04; no dashboard migration, parity claim or deletion. |
| Metabase dashboard | `dashboards/metabase/01_farm_operations.json`, `dashboards/metabase/sql/01_farm_operations.sql` | `/ops/analytics` projections/export manifests (generic primitives only) | owner decision | Legacy reference under OD-04; no dashboard cutover or populated-output parity claim. |
| Export bridge | `services/export/spreadsheet_bridge.py`, `services/export/exporter.py` | ICP import dry-run/reconciliation and metadata-only analytics export manifests | migrate | Legacy reference; no CSV generation/delivery, spreadsheet-bridge replacement, R2/object write or URL fetch. G5 deferred-owner-decision (explicit deferral). |
| Analytics consumers / farm summary report | `services/analytics/*`; `services/export/reports/core.py` (`farm_summary`); `services/export/reports/__init__.py`; source inventory JSONs under `docs/refactor/` | `kokonut_analytics` generic projection/snapshot/reconcile records | migrate | Legacy reference; no field/view/source-digest mapping, no projection builder, no arbitrary SQL or live source connection. G5 deferred-owner-decision (explicit deferral). |
| Workflow spec | `services/workflow_specs/farm_activity.py` | Core lifecycle methods and durable workflow/outbox (generic) | owner decision | Legacy reference; workflow parity not approved here. |
| Candidate checks / scripts | `scripts/check-farm-activity-*-disposable.py`, `tests/test_farm_activity_*.py` | `farm_operations.rs`, synthetic retirement drill | retain as reference | Retained reference; do not delete until the 30-check mapping records disposition. |

## Open owner decisions

1. **OD-04 / G5 reporting selection (answered 25 Dec 2026):** G5 explicit
   deferral recorded in
   [farm operations reporting/consumer disposition](farm-operations-reporting-consumer-disposition.md):
   no farm operations report type (`farm_summary` or other 94-type registry
   key), CSV/spreadsheet export, analytics projection, dashboard or export
   manifest is selected; all remain legacy reference under OD-04. Any future
   selection requires a separate owner-approved PR naming exact source
   files/views/reports, canonical source/payload digest, projection kind/
   visibility/scope, lifecycle/publication filters, reconciliation identifiers,
   privacy/consent/retention rules, fixture and rollback path.
2. **OD-04 consumer cutover:** Confirm consumer-by-consumer
   reference/migrate/defer disposition and rollback path for legacy
   `/field/records`, Gateway routes, Directus/Metabase dashboards and analytics
   consumers. Current posture approves no cutover, migration, retirement or
   parity claim.
3. **OD-04 privacy/retention:** Reporting-reader/consent/privacy mapping and
   global analytics/ClickHouse retention/legal-hold policy remain owner-input
   pending; ClickHouse TTL pruning stays disabled and no threshold is approved.
   `scripts/check-clickhouse-retention-disposable.py` remains reference.
4. **OD-01 source lineage:** Real canonical source exports/checksums/mappings,
   dry-run, independent approval, apply/reconciliation and rollback evidence
   remain owner-gated/private; synthetic Adelphi fixture only for this batch.
5. **OD-02 browser (owner acceptance recorded 26 Dec 2026):** explicit batch
   deferral recorded 19 Dec 2026 for all ten domains; owner acceptance keeping
   G6 open/deferred recorded 26 Dec 2026 in
   [farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md);
   rendered tests/anonymous captures are functional evidence only; signed-in
   Orca gate remains open (G6), human passkey/biometric pass remains open, and
   no browser acceptance or UI cutover is claimed.
6. **OD-08 provider boundary:** Any export/report/provider worker remains
   sandbox-only/deferred; no live adapter, credentials, network or external
   effect is approved.
7. **Existing deferred farm fields (owner deferral recorded 26 Dec 2026):**
   outputs/reported metrics, `source_raw`, `updated_by`, `submitted_at` and
   other unlisted farm extras are explicitly owner-deferred under OD-06/OD-04
   in [farm deferred extras/G6 disposition](farm-operations-deferred-extras-g6-disposition.md);
   this mapping does not select or model them.

## Explicit non-claims

- No farm operations reporting parity, report/export field mapping,
  source-digest mapping, dashboard parity or populated-output parity is claimed
  or approved; G5 explicit deferral recorded 25 Dec 2026 keeps legacy
  reporting/export/analytics outputs reference-only.
- No consumer cutover, route migration, dashboard migration, legacy delete,
  script delete or domain retirement is approved; **G5 is
  deferred-owner-decision with explicit deferral recorded 25 Dec 2026; G1
  remaining extras are explicitly deferred-owner-decision 26 Dec 2026; G6
  remains open/deferred under OD-02 by owner acceptance 26 Dec 2026**.
- No binary media, CSV/PDF/Zip/JSON artifact generation, spreadsheet-bridge
  replacement, URL fetching, R2/object-store write, CID behavior change or
  export-manifest parity is approved or enabled.
- No ClickHouse TTL pruning, analytics retention policy, legal-hold threshold,
  reporting-reader/consent/privacy rule or public projection change is approved.
- No real canonical source export, private pilot data, production deployment,
  production acceptance or browser acceptance is claimed (OD-01/OD-02).
- No live provider, network call, credential or external effect is approved
  (OD-08); no new code, schema or Candid change is made by this document;
  crosswalk fixture notes record the 26 Dec 2026 deferral/acceptance.