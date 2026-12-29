# Reporting and consumer mapping — Analytics + reporting (OD-04)

**Status:** documentation-only mapping record under the owner-confirmed OD-04
minimal batch posture (19 Dec 2026): **mapping docs only**; legacy reports,
exports and dashboards remain legacy reference; ClickHouse TTL pruning stays
disabled; export manifests remain metadata-only; no binary media, R2/object
write, retention/legal-hold threshold, reporting parity, consumer cutover,
legacy deletion or browser acceptance is approved or implemented. Analytics +
reporting remains evidence-collection / owner decision pending; **G1/G2/G3 are
deferred-owner-decision and G4 is partially-decided (browser open) with
AR1/AR3/AR4 disposition recorded 26 Dec 2026 in
[analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md)
and AR2/G2 and AR5 mapping/deferral recorded 26 Dec 2026 in
[analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md);
AR5 owner-deferred**.

## Source basis

- **Retirement evidence:** [analytics + reporting retirement](retirement/analytics-reporting.md)
  records:
  - **G1** (blocking, `deferred-owner-decision`): AR1 explicit deferral
    recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md)
    — legacy analytics projections/reports/views and source-digest lineage
    remain legacy reference; no field/view/source-digest/reconciliation
    mapping;
  - **G2** (blocking, `deferred-owner-decision`): AR2 mapping-only deferral
    recorded 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md)
    — existing role/scope mapping recorded only; legacy Gateway/reporting/
    export route scopes, reporting-reader roles/curated views and consent/
    privacy resolver/data-governance rules remain legacy reference/deferred;
    no new role template/location grant/OIDC rewrite/consent schema/resolver/
    redaction rule;
  - **G3** (blocking, `deferred-owner-decision`): AR3 explicit deferral
    recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md)
    — legacy report generator/workers, spreadsheet/CSV/CID/R2/object
    artifacts and binary exports remain legacy reference;
  - **G4** (blocking, `partially-decided`): AR4 consumer mapping recorded 26
    Dec 2026 in [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md)
    — all legacy consumers legacy reference/owner-gated, no cutover/deletion;
    signed-in Orca browser pass remains open under OD-02.
- **Disposition and sync references:**
  [reporting/export/retention disposition](reporting-export-retention-disposition.md),
  [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md),
  [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md),
  [owner decision packet](owner-decision-packet.md) (OD-01, OD-02, OD-04,
  OD-08, OD-09, OD-12),
  [owner disposition gap sync](owner-disposition-gap-sync-batch-two.md),
  [analytics + reporting scope proposal](incremental-scope-analytics-reporting.md)
  (AR1–AR5 disposition recorded 26 Dec 2026),
  [analytics canister](analytics-canister.md),
  [reporting parity inventory](../reporting-parity-inventory.md),
  [report snapshot export contract](../report-snapshot-export-contract.md),
  [candidate acceptance check mapping](retirement/candidate-acceptance-check-mapping.md).
- **Current ICP sources:** `rust/crates/kokonut-analytics/src/lib.rs`,
  `rust/canisters/kokonut-analytics/src/lib.rs`,
  `rust/canisters/kokonut-analytics/tests/analytics_registry.rs`,
  Control Plane `/ops/analytics` (`AnalyticsPage.tsx`, `analyticsData.ts`)
  and frontend analytics tests; docs [analytics canister](analytics-canister.md).
- **Existing source inventories (read as reference facts):**
  `docs/refactor/reporting-parity-inventory.md`,
  `docs/refactor/report-snapshot-export-contract.md`,
  `docs/refactor/metabase-source-inventory.md`,
  `docs/refactor/directus-parity-inventory.md`,
  `docs/refactor/report-generator-source-inventory.json`,
  `docs/refactor/report-generator-query-scope-inventory.json`,
  `docs/refactor/report-generator-helper-scope-inventory.json`,
  `docs/refactor/metabase/kokonut-reporting-cards.json`,
  `docs/refactor/metabase-reporting-contract.md`,
  `docs/export-guide.md`, `docs/openapi.yaml`; schema/consumer files
  `schemas/postgres/026_ground_analytics.sql`,
  `343_report_generation_runs.sql`, `377_kokonut_reporting_contract.sql`,
  `420_iri_public_projection_snapshot.sql`,
  `546_signed_cids_export_source.sql`,
  `683_location_scoped_report_snapshot_exports.sql`,
  `684_report_snapshot_export_candidates.sql`,
  `685_report_snapshot_export_requester_isolation.sql`,
  `651_dashboard_dataset_query_registry.sql`,
  `668_runtime_reporting_registry_read_only.sql`,
  `services/analytics/*` (including `consent_resolver.py` and
  `data_governance.py`), `services/analytics/queries.py`,
  `services/analytics/backend.py`,
  `services/core/adapters/postgres_analytics.py`,
  `services/export/report_generator.py`,
  `services/export/reports/__init__.py`, `services/export/exporter.py`,
  `services/export/spreadsheet_bridge.py`,
  `services/export/dataset_refresh.py`,
  `services/export/report_snapshot_export.py`,
  `services/export/report_snapshot_export_worker.py`,
  `services/export/artifact_storage.py`, `services/gateway/operator_auth.py`;
  synthetic fixture
  `tests/fixtures/icp-retirement/adelphi/analytics-reporting.json`. No
  dedicated analytics crosswalk fixture exists under `tests/fixtures/icp/`.
- **Recorded source-fact caveats:** the retirement/incremental prose records
  `services/export` as **94 report types across 15 modules** and records **176
  direct query sites (131 with a recognized location-scope signal)**; the
  current `docs/refactor/report-generator-query-scope-inventory.json` summary
  states `direct_query_sites: 167` and
  `query_sites_with_bound_location_scope_signal: 131`. This mapping cites both
  inventories as source-review aids only and does not reconcile, update or
  treat either count as authorization/output-parity proof. Archived metadata
  review in the reporting inventory found **43 `dashboard_dataset` rows**
  (41 published, 2 verified) and **3 draft `report_snapshot` rows**
  (`dao_proposal_history`, `state_of_kokonut`); populated reference-output
  parity remains open. The three curated `kokonut_reporting` views and three
  first-party Metabase cards are a deliberately narrow public aggregate slice,
  not parity for the 94 report types, historical Metabase content or domain
  dashboards.

## Current ICP coverage vs legacy reference

| Surface | Current ICP coverage | Legacy reference (exact sources) | Status under OD-04 |
|---|---|---|---|
| Analytics canister and records | Separate `kokonut_analytics` canister; core delegation via `IntegrationDomain::Analytics`; controller-only `configure_integration_canister(Analytics, principal)` and `analytics_configure_core_canister`; stable IDs **0–8** (core principal, projections, report snapshots, export manifests, idempotency receipts, append-only audit, audit sequence, Forms principal, provider principal); 28 Candid methods (Phase 9 summary creation methods plus Forms/provider trust config/getters, and owner-only summary `analytics_retract_projection`); versioned CBOR records; `Projection` (`projection_key`, organization/location, kinds `FarmSummary`/`MetricSummary`/`ImpactSummary`/`GovernanceSummary`/`PartnerReport`/`PrivateReport`/`ExportManifest`/`TrueCostStatementSummary`/`VerifiedMetricValuesSummary`/`HarvestLossSummary`/`TraceabilityBatchCertificateSummary`/`FormsCapitalSummary`/`WorkflowOutboxSummary`/`ProviderOperationsSummary`, visibility `Private`/`Partner`/`Public`, `source_digest`, `payload_digest`, `public_summary`, `public_consent`, status `Draft`/`Verified`/`Published`/`Rejected`, creator/reviewer/reason/timestamps) | Legacy schemas `026_ground_analytics.sql`, `343_report_generation_runs.sql`, `377_kokonut_reporting_contract.sql`, `420_iri_public_projection_snapshot.sql`, `546_signed_cids_export_source.sql`, `683`–`685`; `services/analytics/*` | Current generic projection/snapshot/export/reconcile primitives plus the Phase 9 owner-confirmed bounded metadata-only True cost statement summary slice (`TrueCostStatementSummary`, canonical digests from one core bounded snapshot; [evidence](true-cost-statement-summary-reporting.md)) Metrics verified-values summary slice (`VerifiedMetricValuesSummary`, Verified-only 512-bound snapshot; [evidence](metric-values-summary-reporting.md)) Harvest loss summary slice (`HarvestLossSummary`, Verified/Published 512-bound date-filtered snapshot; [evidence](harvest-loss-summary-reporting.md)) Traceability batch/certificate summary slice (`TraceabilityBatchCertificateSummary`, per-family 512-bound date-filtered batch/certificate snapshot; [evidence](traceability-summary-reporting.md)) Forms capital summary slice (`FormsCapitalSummary`, per-family 512-bound Forms snapshot; [evidence](forms-capital-summary-reporting.md)), Workflow outbox summary slice (`WorkflowOutboxSummary`, org-scoped first-512 schedule/outbox snapshot) and Provider operations summary slice (`ProviderOperationsSummary`, location-scoped sandbox config/request snapshot) ([evidence](workflows-provider-summary-reporting.md)), plus owner-confirmed Partner/Public summary visibility and owner-only summary retraction ([scope](reporting-scope-partner-public-visibility.md), [evidence](partner-public-summary-visibility-reporting.md); Private default, Partner metadata-only via ReadGovernance, Public operator summary + explicit consent + unchanged allowlist); G1 deferred-owner-decision with AR1 explicit deferral recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md); legacy field/view/source-digest mapping, arbitrary SQL/source DB connection, automatic rebuild, reporting parity and cutover remain unapproved. |
| Public allowlist and lifecycle | `PublicProjection` allowlist (`projection_key`, organization/location, `kind`, `source_digest`, `payload_digest`, `public_summary`, `published_at_ns`) returned only when `Published` + `Public` + explicit consent + non-empty summary; private/draft/no-consent/empty-summary/missing/cross-tenant return `null`; `ReadGovernance` private/partner reads/reconciliation, `ManageGovernance` creation and owner-only summary retract (Published → Rejected with reason/audit/replay, immediately public `null`, no delete), `ReviewGovernance` verify/reject/publish; creator/reviewer separation; registered agents rejected; `analytics_registry.rs` and `summary_visibility.rs` test visibility/retraction/replay/conflict/paging/audit/isolation/revocation/upgrade; analytics artifact **1,146,596 bytes / 1119.7 KiB local manifest-equivalent** (28 methods; below 8192 KiB; see [implementation evidence](partner-public-summary-visibility-reporting.md)) | Legacy consent/privacy resolver `services/analytics/consent_resolver.py` and `services/analytics/data_governance.py`; legacy public views `377` (`kokonut_reporting.v_farm_summary`, `v_verified_metric_values`, `v_attestation_summary`, `metric_publication_policy`), `420` (`iri_registry.public_projection`), `546` CIDS source views/reader roles | Current generic public-allowlist gates only; AR2/G2 mapping-only deferral recorded 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md): existing role/scope mapping recorded only; legacy route scopes/reporting-reader roles/consent-privacy rules remain legacy reference/deferred; no new role template/location grant/OIDC rewrite/consent schema/resolver/reader/redaction rule; Partner remains metadata-only with no partner query. |
| Snapshots, export manifests and reconciliation | `ReportSnapshot` (`snapshot_key`, `projection_key`, source/payload/report digests, timestamp); `ExportManifest` (`manifest_key`, `projection_key`, format `Json`/`Csv`/`Pdf`/`Zip`, `content_digest`, `record_count >= 1`, status `Pending`/`Ready`/`Failed`, creator/timestamp) must be `Ready` with content digest matching projection payload; **no binary file generated**; `ReconciliationReport` (`source_count`, `projection_count`, `missing`, `stale`) from supplied expected source-digest set, no hidden repair/arbitrary SQL; tests cover digest mismatch/empty/stale; `/ops/analytics` metadata-only JSON UI | `services/export/report_generator.py`, `services/export/reports/__init__.py` (94 report types/15 modules), `services/export/dataset_refresh.py`, `services/export/exporter.py`, `services/export/spreadsheet_bridge.py`, `services/export/artifact_storage.py`, `services/export/report_snapshot_export.py`, `services/export/report_snapshot_export_worker.py`; `343_report_generation_runs.sql`, `651_dashboard_dataset_query_registry.sql`, `668_runtime_reporting_registry_read_only.sql`, `683`–`685`; [report snapshot export contract](../report-snapshot-export-contract.md) (private JSON request lifecycle, bounded worker attempts/leases, local/S3-compatible private R2 adapter default-off, no auto-prune); `docs/refactor/report-generator-source-inventory.json`, `query-scope`, `helper-scope` JSONs | Current metadata-only digest/reconcile coverage only; G3/G1 deferred-owner-decision with AR3/AR1 explicit deferrals recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md). Legacy generator/workers/artifacts remain reference; no binary generation, R2/object writes, URL fetching, spreadsheet bridge, worker implementation or export-manifest parity. |
| Native public reads and query port | Narrow public contract routes (`services/gateway/router.py`, `services/gateway/public_models.py`) and typed analytics query port (`services/analytics/queries.py`, `services/analytics/backend.py`, `services/core/adapters/postgres_analytics.py`) are recorded legacy surfaces; ICP public output is only `analytics_public_projection` | `public_metric_summary` and `public_location_directory` typed requests over `v_public_metric_summary`/`v_public_farm_summary` (location list capped 100; read-only transaction; bounded timeouts) per [reporting parity inventory](../reporting-parity-inventory.md); `377`, `420`, `546` | Legacy reference; not a catalog for all `services/analytics/*`, not generic report execution; no caller SQL/scope inference; no provider/live parity claim. |
| Dashboards / hooks / BI | `/ops/analytics` renders role/consent/public-allowlist tests and metadata-only UI; anonymous route capture only | `extensions/kokonut-hooks/src/*`, `dashboards/directus/*`, `dashboards/metabase/*`, `docs/refactor/metabase/kokonut-reporting-cards.json`, `docs/refactor/metabase-reporting-contract.md`, `docs/refactor/metabase-source-inventory.md` (39 H2 demo cards/22 placements vs 3 first-party Kokonut cards; archived/startup checks not parity), `docs/refactor/directus-parity-inventory.md` | Legacy reference; G4 partially-decided with AR4 consumer mapping recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md). No dashboard cutover, historical Metabase parity, published-output parity or consumer retirement. |
| ClickHouse / retention | No analytics retention policy or TTL pruning enabled; `scripts/check-clickhouse-retention-disposable.py` mechanism remains reference; field-evidence prune decisions cover field evidence only | ClickHouse rollups/outbox surfaces recorded in [reporting parity inventory](../reporting-parity-inventory.md): `analytics-read-views-v2.md` reference, `335_clickhouse_outbox.sql`, `374_clickhouse_outbox_operator_audit.sql`, `434_financial_events_clickhouse_outbox.sql`, `646_isolated_clickhouse_outbox_worker.sql`, `746_clickhouse_outbox_operator_actions.sql` | TTL pruning disabled; global analytics/ClickHouse retention and legal-hold policy owner-input pending; no invented threshold; no ClickHouse parity claim. |
| Browser / source lineage | Rendered `/ops/analytics` tests; synthetic fixture/drill only | Legacy routes/screens and real source exports (owner-gated/private) | Signed-in Orca pass deferred (OD-02), G4 consumer mapping recorded 26 Dec 2026, browser gate remains open; synthetic-only (OD-01). |

## Gap register status (recorded, unchanged)

| Gap | Status | Current evidence / open part |
|---|---|---|
| G1 — projection/view/source-digest lineage | deferred-owner-decision | Core projection/snapshot/export records and reconciliation exist; AR1/G1 explicit deferral recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md): legacy analytics views/reports/fields/source-digest lineage remain legacy reference; no field/view/source-digest/reconciliation mapping. |
| G2 — route scopes/consent/privacy | deferred-owner-decision | Core capability/public-allowlist gates exist; AR2/G2 mapping-only deferral recorded 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md): existing role/scope mapping recorded only; legacy Gateway reporting/export route scopes, reporting-reader roles/curated views, `consent_resolver.py`/`data_governance.py` rules and operator roles remain legacy reference/deferred; no new role template/location grant/OIDC rewrite/consent schema/resolver/redaction rule. |
| G3 — report generator/workers/artifact boundary | deferred-owner-decision | Core snapshots/export manifests are metadata-only digest bindings; AR3/G3 explicit deferral recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md): legacy report generators/workers, 94 report types/format metadata, report snapshot export requests/attempts/leases/artifacts/errors, private artifact stores and spreadsheet/CSV/CID/R2/binary artifacts remain legacy reference; no binary/R2/object write, URL fetch, spreadsheet bridge or export-manifest parity. |
| G4 — consumers and browser | partially-decided | AR4/G4 consumer mapping recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md): Control Plane `/ops/analytics`, legacy analytics/report/export services, Gateway routes/consent resolver/Directus/Metabase/candidate tests remain legacy reference/owner-gated under rollback checkpoint; no consumer cutover/migration/deletion; signed-in Orca browser pass remains open under OD-02. |

## Candidate check mapping (recorded; no script deleted)

| Candidate check | Disposition | Current coverage / open dependency |
|---|---|---|
| `scripts/check-analytics-event-aggregation-disposable.py` | `port-needed` | Projection/reconcile tests cover digests/reconciliation only; deterministic event aggregation per scope is not an ICP projection builder. AR5 owner-deferred 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md): no port; script retained; no event-grouping/scope semantics invented (G1/G2/G3; OD-04). |
| `scripts/check-prm-portfolio-metric-scope-disposable.py` | `port-needed` | Location-scoped projection/reconcile and metric scope/version primitives exist; portfolio aggregation/reporting over authorized member scopes is absent; AR5 owner-deferred 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md): no portfolio aggregation/reporting port; script retained; no member-scope aggregation semantics invented (G1/G2; OD-04). |
| `scripts/check-revenue-stream-location-join-disposable.py` | `port-needed` | Location-scoped projections and true-cost ledger exist; explicit revenue-stream/farm-location join model absent; AR5 owner-deferred 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md): no revenue-stream/location join port; script retained; no join semantics invented (G1/G3; OD-04). |
| `scripts/check-clickhouse-retention-disposable.py` | `partially-mapped` | Field-evidence prune decisions cover field evidence only; AR5 keeps this row partially-mapped/deferred; global analytics/ClickHouse retention and legal-hold policy remains owner input; automatic TTL pruning disabled (OD-04). |
| `scripts/check-report-generator-readonly-disposable.py` | `mapped-existing` | `analytics_registry.rs` covers snapshot/export/reconcile digest bindings and non-mutation; no report-generator worker exists in ICP. |
| `scripts/check-public-ebf-scorecard-runtime-boundary-disposable.py` | `partially-mapped` | General public allowlist/consent/verified gates covered in analytics tests; EBF-specific scorecard schema/fields absent; AR5 owner-deferred 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md): no EBF schema/projection/allowlist port; script retained (G1/G3; OD-04). |
| `scripts/check-forecast-resource-location-scope-disposable.py` | `partially-mapped` | Location-scoped digests and deterministic provider records exist; forecast/resource provider adapter absent and owner-gated (OD-08); AR5 keeps this row reference/deferred. |
| `scripts/check-isolated-worker-runtime-write-boundary-disposable.py` | `partially-mapped` | Bounded authorization/outbox failure/replay tests exist; no standalone external worker identity model exists and live workers remain owner-gated (OD-12); AR5 keeps this row reference/deferred. |

Deletion stays blocked for every non-mapped row; no legacy script is deleted or
retired by this mapping.

## Consumer mapping

AR4/G4 consumer mapping recorded 26 Dec 2026 in
[analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md):
all legacy consumers remain legacy reference/owner-gated under rollback
checkpoint; no cutover, migration or deletion approved; signed-in Orca browser
pass remains open under OD-02.

| Consumer | Legacy source files (exact) | Current ICP target / coverage | Recorded retirement action | OD-04 disposition and open owner input |
|---|---|---|---|---|
| Control Plane `/ops/analytics` | `AnalyticsPage.tsx`, `analyticsData.ts` | Same ICP route using `kokonut_analytics` actor + core-delegated auth | retain as reference | Retained reference; rendered tests + anonymous capture only; signed-in Orca capture open (G4/OD-02 deferral). |
| Legacy analytics services | `services/analytics/*` (including domain projections/reports, `queries.py`, `backend.py`, `consent_resolver.py`, `data_governance.py`, `data_quality.py`, `governance_cockpit.py`, `cooperative_governance.py`, `value_stream.py`) | `kokonut_analytics` projections/snapshots with explicit source digests (generic) | migrate | Legacy reference under OD-04; preserve legacy services/DB checkpoint for rollback; no mapping/cutover/parity (G1/G2 deferred). |
| Report generator / export services / workers | `services/export/report_generator.py`, `services/export/reports/__init__.py`, `services/export/reports/*`, `services/export/exporter.py`, `services/export/spreadsheet_bridge.py`, `services/export/dataset_refresh.py`, `services/export/artifact_storage.py`, `services/export/report_snapshot_export.py`, `services/export/report_snapshot_export_worker.py`; `343_report_generation_runs.sql`, `546_signed_cids_export_source.sql`, `651_dashboard_dataset_query_registry.sql`, `668_runtime_reporting_registry_read_only.sql`, `683`–`685`; `docs/refactor/report-generator-*-inventory.json`; `docs/refactor/report-snapshot-export-contract.md` | Analytics metadata-only `ReportSnapshot`/`ExportManifest` plus owner-approved object/import disposition (unmapped) | owner decision | G3 deferred-owner-decision (AR3 explicit deferral recorded 26 Dec 2026); legacy reference; no binary/CSV/PDF/Zip/JSON generation/delivery, spreadsheet bridge, CID behavior change, R2/object writes, URL fetch, live worker, generator worker implementation or export-manifest parity. |
| Gateway reporting/export routes and scopes | `services/gateway/operator_auth.py` reporting/export scopes; `services/gateway/router.py`, `services/gateway/public_models.py`; `docs/openapi.yaml` | `kokonut_analytics` methods and `/ops/analytics` | migrate | Legacy routes/grants remain under rollback checkpoint; AR2/G2 mapping-only deferral recorded 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md); no new role template/location grant/OIDC rewrite/route scope cutover; legacy routes/grants reference. |
| Consent/privacy resolver and data governance | `services/analytics/consent_resolver.py`, `services/analytics/data_governance.py` | Core consent/public-summary/visibility gates and analytics public allowlist | migrate | Legacy reference; AR2/G2 mapping-only deferral keeps resolver/data-governance rules legacy reference/deferred with no new consent/privacy/reader/redaction rule; retention/legal-hold policy remains OD-04 owner input pending; no resolver/schema change. |
| Directus hooks / dashboards | `extensions/kokonut-hooks/src/*`, `dashboards/directus/*`; `docs/refactor/directus-parity-inventory.md` | ICP control-plane and analytics projections (generic) | owner decision | Legacy reference; optional compatibility layer retained; no dashboard migration/parity. |
| Metabase dashboards and curated cards | `dashboards/metabase/*`; `docs/refactor/metabase/kokonut-reporting-cards.json`, `docs/refactor/metabase-reporting-contract.md`, `docs/refactor/metabase-source-inventory.md` | `kokonut_analytics` projections/export manifests | owner decision | Legacy reference; retain dashboards until reporting parity; three-card curated public slice has bounded copied-fixture evidence only, not historical/domain dashboard parity (G4 partially-decided/browser open). |
| Candidate tests | `tests/test_report_*.py`, `tests/test_reporting_*.py`, `tests/test_operator_report*.py`, `tests/test_export_*.py`, `tests/test_cids_export.py`, `tests/test_analytics_*.py`, `tests/test_postgres_analytics.py` | Rust/PocketIC `analytics_registry.rs`, frontend analytics tests, synthetic retirement drill | retain as reference | Retained reference; AR5 owner-deferred 26 Dec 2026 keeps checks/scripts reference; do not delete (30-check mapping deletion blocked). |

## Open owner decisions (AR1/AR2/AR3/AR4/AR5 answered 26 Dec 2026)

1. **AR1 / G1 projection/view/source-digest lineage (answered 26 Dec 2026):**
   AR1/G1 explicit deferral recorded in
   [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md):
   legacy views/reports/projections/source tables and source-digest/
   reconciliation inputs remain legacy reference; no field/digest mapping,
   arbitrary SQL, source DB connection, automatic rebuild or private source
   inference.
2. **AR2 / G2 route scopes, consent/privacy and reporting reader (answered
   26 Dec 2026):** AR2/G2 mapping-only deferral recorded in
   [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md):
   existing role/scope mapping to `ReadGovernance`/`ManageGovernance`/
   `ReviewGovernance` and public allowlist recorded only; legacy Gateway
   reporting/export route scopes, reporting-reader roles/curated views,
   `consent_resolver.py` scope types/events/fields and `data_governance.py`
   access audit/portability/sharing/retention rules remain legacy reference/
   deferred; no new role template/location grant/OIDC rewrite/consent schema/
   resolver/reader/redaction/audience rule; retention/TTL/legal-hold policy
   remains OD-04 owner input pending; G2 deferred-owner-decision.
3. **AR3 / G3 generator/workers/artifact boundary (answered 26 Dec 2026):**
   AR3/G3 explicit deferral recorded in
   [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md):
   legacy report generators/workers, 94 report types/format metadata, report
   snapshot export fields/attempts/leases/artifacts/errors, private artifact
   stores, spreadsheet/CSV/CID/R2/binary artifacts and export workers remain
   legacy reference; no binary generation, R2/object write, URL fetch,
   spreadsheet bridge, live worker or retention/TTL change.
4. **AR4 / G4 consumers and browser (answered 26 Dec 2026):** AR4/G4
   consumer mapping recorded in
   [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md):
   all legacy consumers remain legacy reference/owner-gated under rollback
   checkpoint; no consumer cutover/migration/deletion; rendered `/ops/analytics`
   tests functional only; signed-in Orca browser pass remains open under OD-02
   (G4 partially-decided).
5. **AR5 port-needed checks (answered 26 Dec 2026):** AR5 explicit deferral
   recorded in
   [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md):
   `scripts/check-analytics-event-aggregation-disposable.py`,
   `scripts/check-prm-portfolio-metric-scope-disposable.py`,
   `scripts/check-revenue-stream-location-join-disposable.py` and the EBF
   partial check remain reference/deferred with no port; partial checks remain
   with retention/legal-hold owner input pending (TTL disabled), OD-08
   sandbox-only/live-deferred and OD-12 deferred; mapped-existing coverage
   retained; no aggregation/join/EBF semantics invented and no script deletion.
6. **OD-04 retention/legal hold:** Global analytics/ClickHouse retention and
   legal-hold policy remain owner-input pending; ClickHouse TTL pruning stays
   disabled; `scripts/check-clickhouse-retention-disposable.py` remains
   reference; no threshold is approved.
7. **OD-01 / OD-08 cross-domain constraints:** Real source exports/checksums/
   mappings remain owner-gated/private (synthetic fixture only); live
   providers/workers stay sandbox-only/deferred with no live adapter,
   credentials, network, URL fetch or external effects.

## Explicit non-claims

- No analytics/reporting field or source-digest mapping, new consent/privacy/
  route role rule, report-generator/worker/artifact migration, dashboard parity
  or populated-output parity is claimed or approved; AR1/G1 and AR3/G3 explicit
  deferrals recorded 26 Dec 2026 keep legacy outputs reference-only; AR2/G2
  mapping-only deferral and AR5 explicit deferral keep legacy routes/roles/
  resolver rules and port-needed candidate checks reference/deferred.
- No consumer cutover/migration, legacy script/service/route/dashboard
  deletion or domain retirement is approved; **G1/G2/G3 are deferred-owner-
  decision and G4 is partially-decided with browser gate open; AR5 is
  owner-deferred**; AR1/AR3/AR4/AR2/AR5 dispositions recorded 26 Dec 2026.
- No binary media, CSV/PDF/Zip/JSON artifact generation or delivery, URL
  fetching, R2/object-store writes or live connectivity, spreadsheet bridge
  replacement, CID persistence behavior change, report-generator worker
  implementation or export-manifest parity claim is approved or enabled.
- No ClickHouse TTL pruning, global analytics/ClickHouse retention policy,
  legal-hold threshold or reporting-reader/consent/privacy rule is approved;
  no invented threshold, public view/projection or private data release.
- No arbitrary SQL/catalog execution, source database connection, automatic
  projection rebuild from live data, provider/chain write, private pilot data
  or production acceptance is claimed.
- No real source export/private data or browser acceptance is claimed
  (OD-01/OD-02); no live provider is approved (OD-08). No code, schema,
  Candid or fixture change is made by this document.
