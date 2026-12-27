# Reporting and consumer mapping — Traceability (OD-04)

**Status:** documentation-only mapping record under the owner-confirmed OD-04
minimal batch posture (19 Dec 2026): **mapping docs only**; legacy reports,
exports and dashboards remain legacy reference; ClickHouse TTL pruning stays
disabled; export manifests remain metadata-only; no binary media, R2/object
write, retention/legal-hold threshold, reporting parity, consumer cutover,
legacy deletion or browser acceptance is approved or implemented. Traceability
remains evidence-collection / owner decision pending.

## Source basis

- **Retirement evidence:** [traceability retirement](retirement/traceability.md)
  records **G4** (blocking, open): "Legacy analytics traceability,
  export/report, certificate generation, food-safety/reference tables, and
  chain/shipment consumers are recorded but require owner reporting/export
  scope decision OD-14" (overlaps OD-04); **G5** (blocking, open): signed-in
  Orca browser pass and traceability workflow capture remain open. G3
  (consumer/capability cutover) remains open; G1 fields and G2 lifecycles are
  partially-decided under OD-14; none is changed here.
- **Disposition and sync references:**
  [reporting/export/retention disposition](reporting-export-retention-disposition.md),
  [owner decision packet](owner-decision-packet.md) (OD-01, OD-02, OD-04,
  OD-08, OD-14),
  [owner disposition gap sync](owner-disposition-gap-sync-batch-two.md),
  [analytics + reporting scope proposal](incremental-scope-analytics-reporting.md),
  [traceability scope proposal](incremental-scope-traceability.md),
  [reporting parity inventory](../reporting-parity-inventory.md),
  [report snapshot export contract](../report-snapshot-export-contract.md).
- **Current ICP and crosswalk sources:** core `kokonut_core` stable IDs **51**
  traceability batches and **52** traceability events; methods `create_batch`,
  `get_batch`, `list_batches`, `transfer_custody`, `record_quality`,
  `record_certificate`, `record_shipment`, `add_provenance_link`,
  `list_traceability_events`, plus `transition_batch_status` and Phase 9 R6b
  `transition_custody_status`/`transition_quality_status`/
  `transition_certificate_status`/`transition_provenance_status`; `rust/crates/kokonut-farm`;
  `rust/canisters/kokonut-core/tests/traceability.rs`; Control Plane
  `/ops/farm-operations` traceability panels (`FarmOperationsScreen.tsx`,
  `farmOperationsData.ts`); `tests/fixtures/icp/traceability_crosswalk.json`
  and `tests/test_icp_traceability_crosswalk.py`;
  [traceability batch lifecycle](traceability-batch-lifecycle.md),
  [traceability R6b status lifecycles](traceability-r6b-status-lifecycles.md),
  [traceability batch fields](traceability-batch-fields.md),
  [traceability custody fields](traceability-custody-fields.md); synthetic
  fixture `tests/fixtures/icp-retirement/adelphi/traceability.json`.
- **Legacy consumer sources named by the retirement document:**
  `schemas/postgres/143_traceability.sql` (`certification_type`,
  `quality_grade`, `produce_batch`, `chain_of_custody`, `quality_inspection`,
  `certification_verify`, `provenance_event`); Gateway
  `services/gateway/traceability.py`, `traceability_models.py`,
  `traceability_routes.py`; analytics `services/analytics/traceability.py`,
  `services/analytics/cli_traceability.py`; workflow
  `services/workflow_specs/traceability_batch.py`; certificates
  `services/certificates/generator.py`, `services/certificates/cli.py`,
  `services/certificates/templates/`; generic export `services/export/*`
  (retirement records no traceability-specific report key in the 94-key
  registry); `extensions/kokonut-hooks/src/*`, `dashboards/directus/*` and
  recorded `dashboards/metabase/*` traceability joins; `docs/openapi.yaml`,
  `docs/data-dictionary.md`; candidate tests
  `tests/test_gateway_traceability*.py`, `tests/test_traceability.py`,
  `tests/test_cli_traceability_scope.py`,
  `tests/test_operator_console_traceability.py`,
  `tests/test_certificates_cli_location_preflight.py`. Crosswalk/scope
  records legacy views `v_batch_provenance`, `v_certification_status`,
  `v_cold_chain_log` and `food_safety_record`.

## Current ICP coverage vs legacy reference

| Surface | Current ICP coverage | Legacy reference (exact sources) | Status under OD-04 |
|---|---|---|---|
| Batch / custody / quality / certificate / shipment / provenance records | Core records and append-only events; R6 closed `BatchStatus` linear lifecycle and R6b closed owner-only custody/quality/certificate/provenance status lifecycles; R1/R1b bounded batch fields (including origin point/farm, source lineage, updated_by); R2/R2b bounded custody fields (including received instant, temperature, GPS, actor fields, sequence, source lineage); `traceability.rs`; protected tenant-scoped reads with **no public projection** | `schemas/postgres/143_traceability.sql`; `services/gateway/traceability_routes.py`, `traceability.py`, `traceability_models.py`; crosswalk `tests/fixtures/icp/traceability_crosswalk.json` | Current core record coverage only; reporting/export parity not mapped. G1/G2 partially-decided and G3/G4/G5 remain open. |
| Analytics traceability | Generic `kokonut_analytics` metadata-only primitives (`Projection`, `ReportSnapshot`, `ExportManifest`, reconciliation, public allowlist) only; no traceability projection, digest or dashboard | `services/analytics/traceability.py`, `services/analytics/cli_traceability.py`; crosswalk-recorded legacy views `v_batch_provenance`, `v_certification_status`, `v_cold_chain_log` | Legacy reference. G4 open; no field/view/source-digest mapping, CLI/report parity or populated-output claim. |
| Certificates / reference & food-safety tables | Core `record_certificate` stores bounded certificate/provenance references; no certificate generation, template, food-safety or quality-grade reference records | `services/certificates/generator.py`, `services/certificates/cli.py`, `services/certificates/templates/`; `certification_type`, `quality_grade`, `food_safety_record` in `schemas/postgres/143_traceability.sql`; crosswalk | Legacy reference; owner decision OD-14/OD-04 required for certificate generation, reference tables and attestation/reporting scope. |
| Exports / artifacts | Metadata-only analytics export manifests only; no file generation | `services/export/exporter.py`, `services/export/report_generator.py`, `services/export/reports/__init__.py`, `services/export/report_snapshot_export.py`, `services/export/report_snapshot_export_worker.py`, `services/export/artifact_storage.py`; [report snapshot export contract](../report-snapshot-export-contract.md) | Legacy reference; no CSV/binary/PDF/Zip/R2/object write, URL fetch or export-manifest parity claim. |
| Chain / shipment consumers and browser | Core shipment event record; `/ops/farm-operations` rendered traceability panels (`FarmOperationsScreen.test.tsx`) | Legacy Gateway/workflow/chain/shipment consumers and `services/workflow_specs/traceability_batch.py` | Legacy reference; no chain call or consumer cutover. Signed-in Orca capture deferred (OD-02), gate open (G5). |
| Source lineage | Core `source_record`/`source_version` on batches; synthetic fixture/drill only | Real legacy source exports/checksums/mappings owner-gated/private | Synthetic-only batch disposition (OD-01); no real-data parity or rollback claim. |

## Consumer mapping

| Consumer | Legacy source files (exact) | Current ICP target / coverage | Recorded retirement action | OD-04 disposition and open owner input |
|---|---|---|---|---|
| Gateway traceability routes | `services/gateway/traceability_routes.py`, `services/gateway/traceability.py`, `services/gateway/traceability_models.py` | `kokonut_core` batch/traceability event methods | migrate | Legacy routes and database checkpoint remain reference under rollback; no route migration approved here. G3 open. |
| Workflow spec | `services/workflow_specs/traceability_batch.py` | Core traceability events and R6 batch lifecycle; future review lifecycle deferred | migrate | Retained reference; no lifecycle expansion beyond R6; G2 remaining statuses deferred. |
| Analytics traceability / CLI | `services/analytics/traceability.py`, `services/analytics/cli_traceability.py` | `kokonut_analytics` projections (unmapped) and owner reporting | migrate | Legacy reference under OD-04; no CLI/report/projection mapping or parity; G4 open. |
| Certificate generation | `services/certificates/generator.py`, `services/certificates/cli.py`, `services/certificates/templates/` | Core `record_certificate` records; future certificate/attestation reporting owner-scoped | owner decision | Retained reference until OD-14/OD-04 attestation/reporting scope is decided; no generation, binary/media or chain claim. |
| Directus hooks / dashboards | `extensions/kokonut-hooks/src/*`, `dashboards/directus/*` | Core writes, audit and control-plane views | owner decision | Legacy reference; optional compatibility layer; no dashboard migration/parity. |
| Metabase traceability joins | `dashboards/metabase/` traceability joins as recorded in the retirement document | `/ops/analytics` projections/export manifests (generic only) | owner decision | Legacy reference under OD-04; no dashboard cutover or populated-output parity. |
| Export services | `services/export/*` (generic export surface; no traceability-specific key named by the retirement record) | ICP import dry-run/reconciliation and metadata-only analytics export manifests | migrate | Legacy reference; no CSV/PDF/Zip/R2/object export, URL fetch or export parity; G4 stays open. |
| Candidate tests / scripts | `tests/test_gateway_traceability*.py`, `tests/test_traceability.py`, `tests/test_cli_traceability_scope.py`, `tests/test_operator_console_traceability.py`, `tests/test_certificates_cli_location_preflight.py` | `traceability.rs`, synthetic retirement drill | retain as reference | Retained reference; do not delete until the 30-check mapping records disposition. |

## Open owner decisions

1. **OD-14 / OD-04 / G4 reporting and consumer selection:** Confirm disposition
   of legacy analytics traceability, export/report, certificate generation,
   `certification_type` / `quality_grade` / `food_safety_record`, legacy views
   (`v_batch_provenance`, `v_certification_status`, `v_cold_chain_log`) and
   chain/shipment consumers: select a bounded mapping slice or explicitly
   retain legacy reference. If selected, name exact views/reports/fields,
   source/payload digest rules, scope/lifecycle/publication filters, fixture,
   privacy rules and rollback path.
2. **OD-14 remaining field/lifecycle/consumer gaps:** R3–R5 fields and R7
   secondary/consumer/reporting scope stay deferred/pending; G3 route scopes/
   operator roles/workflow transitions and consumer cutover remain open. This
   mapping does not decide them.
3. **OD-04 consumer cutover:** Confirm per-consumer reference/migrate/defer and
   rollback for Gateway routes, analytics/CLI, certificate service,
   Directus/Metabase and export services; no cutover, migration, retirement,
   deletion or parity claim is approved now.
4. **OD-04 privacy/retention:** Reporting-reader/consent/privacy mapping and
   global analytics/ClickHouse retention/legal-hold policy remain owner-input
   pending; TTL pruning stays disabled; no threshold approved;
   `scripts/check-clickhouse-retention-disposable.py` remains reference.
5. **OD-01 source lineage:** Real source exports/checksums/mappings/dry-run/
   apply/rollback remain owner-gated/private; synthetic Adelphi fixture only.
6. **OD-02 browser:** Explicit batch deferral (19 Dec 2026) leaves signed-in
   Orca gate open (G5); no browser acceptance claim.
7. **OD-08 providers/chain:** No live provider, chain write, credentials,
   network or external effect is approved; read-first governance/chain rules
   remain.

## Explicit non-claims

- No traceability reporting/export/certificate/analytics/chain parity,
  field/view/source-digest mapping, dashboard parity or populated-output parity
  is claimed or approved.
- No consumer cutover/migration, legacy route/service/dashboard/script
  deletion or domain retirement is approved; **G3, G4 and G5 remain open**.
- No new reference/food-safety schema, public view/projection, certificate
  generation, binary media, CSV/PDF/Zip/JSON artifact generation, URL fetching,
  R2/object write, CID change or live chain/shipment call is approved.
- No ClickHouse TTL pruning, retention/legal-hold threshold or
  reporting-reader/consent/privacy rule is approved.
- No private evidence/GPS/chain metadata exposure or public projection is
  claimed; bounded core evidence refs only.
- No real source export/private data, production deployment/acceptance or
  browser acceptance is claimed (OD-01/OD-02); no live provider is approved
  (OD-08).