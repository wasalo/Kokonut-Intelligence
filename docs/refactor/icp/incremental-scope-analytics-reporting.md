# Incremental scope proposal — Analytics + reporting (G1–G4, OD-04)

**Status:** proposal for owner decision updated 26 Dec 2026. The owner recorded
OD-04 on 17 Dec 2026 as **mapping docs only**; legacy reports/exports/
dashboards remain reference. **Owner selected AR1/AR3/AR4 disposition under
OD-04 26 Dec 2026 in
[analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md):
AR1/G1 projection/view/source-digest mapping and AR3/G3 generator/workers/
artifacts remain legacy reference/deferred; AR4/G4 consumer mapping recorded
with all consumers legacy reference/owner-gated and browser gate open.**
**Owner selected AR2/G2 and AR5 docs-only mapping/deferral 26 Dec 2026 in
[analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md)
(AR2/G2 under the OD-04 minimal retention posture; AR5 candidate-check explicit
deferral with OD-04/OD-08/OD-12 boundaries preserved):
existing role/scope mapping recorded only; legacy Gateway reporting/export
route scopes, reporting-reader roles/curated views, consent/privacy resolver
and data-governance rules remain legacy reference/deferred; AR5 port-needed/
partial candidate checks remain reference/deferred with no port or script
deletion; G2 deferred-owner-decision; AR5 owner-deferred.** No
projection/view/source-digest mapping implementation, new route/role/consent/
privacy rule, report-generator/worker/artifact migration, consumer cutover or reporting
parity is approved by this document; no code, schema, Candid or deletion change
is implemented here, and the Analytics + reporting domain remains
evidence-collection / owner decision pending.**

Source basis: [analytics reporting retirement](retirement/analytics-reporting.md),
[analytics canister](analytics-canister.md),
[reporting/export/retention disposition](reporting-export-retention-disposition.md),
[analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md),
[reporting parity inventory](../reporting-parity-inventory.md),
[report snapshot export contract](../report-snapshot-export-contract.md),
`schemas/postgres/026_ground_analytics.sql`,
`schemas/postgres/343_report_generation_runs.sql`,
`schemas/postgres/377_kokonut_reporting_contract.sql`,
`schemas/postgres/420_iri_public_projection_snapshot.sql`,
`schemas/postgres/683_location_scoped_report_snapshot_exports.sql`,
`684_report_snapshot_export_candidates.sql`,
`685_report_snapshot_export_requester_isolation.sql`,
`546_signed_cids_export_source.sql`, `services/analytics/*`,
`services/analytics/consent_resolver.py`, `services/analytics/data_governance.py`,
`services/analytics/data_quality.py`, `services/export/report_generator.py`,
`services/export/reports/__init__.py`, `rust/crates/kokonut-analytics/src/lib.rs`,
`rust/canisters/kokonut-analytics/src/lib.rs`,
`rust/canisters/kokonut-analytics/tests/analytics_registry.rs`,
[candidate acceptance check mapping](retirement/candidate-acceptance-check-mapping.md),
and `tests/fixtures/icp-retirement/adelphi/analytics-reporting.json`. No
dedicated analytics crosswalk fixture is present under `tests/fixtures/icp/`;
the retirement fixture is synthetic only.

## Already present in core

- Separate `kokonut_analytics` canister with core-delegated authorization
  (`IntegrationDomain::Analytics`; controller-only
  `configure_integration_canister(Analytics, principal)` and
  `analytics_configure_core_canister`), stable IDs 0–6 (core principal,
  projections, report snapshots, export manifests, idempotency receipts,
  append-only audit, audit sequence), versioned CBOR records and 16 Candid
  service methods.
- `Projection`: `projection_key`, `organization_id`, `location_id:
  Option<String>`, `kind` (`FarmSummary`, `MetricSummary`, `ImpactSummary`,
  `GovernanceSummary`, `PartnerReport`, `PrivateReport`, `ExportManifest`),
  `visibility` (`Private`, `Partner`, `Public`), `source_digest`,
  `payload_digest`, `public_summary: Option<String>`, `public_consent` (only
  allowed for `Public` visibility), `status` (`Draft`, `Verified`, `Published`,
  `Rejected`), `created_by`, `reviewed_by`, `review_reason`, timestamps.
- `PublicProjection` allowlist (`projection_key`, `organization_id`,
  `location_id`, `kind`, `source_digest`, `payload_digest`, `public_summary`,
  `published_at_ns`) returned only when status is `Published`, visibility is
  `Public`, consent is true and summary is non-empty; private, draft,
  no-consent, empty-summary, missing and cross-tenant records return `null`.
- `ReportSnapshot` (`snapshot_key`, `projection_key`, `source_digest`,
  `payload_digest`, `report_digest`, `created_at_ns`) and `ExportManifest`
  (`manifest_key`, `projection_key`, `format` `Json`/`Csv`/`Pdf`/`Zip`,
  `content_digest`, `record_count >= 1`, status `Pending`/`Ready`/`Failed`,
  `created_by`, `created_at_ns`). Manifests must be `Ready` and
  `content_digest` must match the projection `payload_digest`; no binary file
  is generated.
- `ReconciliationReport` (`source_count`, `projection_count`, `missing`,
  `stale`); `analytics_reconcile` compares a supplied expected source-digest
  set keyed by projection key against current projections and reports
  missing/stale keys without hidden repair or arbitrary SQL.
- Authorization: `ReadGovernance` protects private reads/reconciliation,
  `ManageGovernance` projection/snapshot/export creation, `ReviewGovernance`
  verify/reject/publish; creator/reviewer separation and public
  consent/non-empty-summary gates are enforced; registered agents rejected;
  replay/conflict, paging, audit, cross-tenant denial, revocation/regrant and
  upgrade persistence are tested. Artifact is recorded at 830.3 KiB < 4096 KiB.
- Recorded OD-04 disposition (17 Dec 2026): mapping docs only for reporting/
  export/retention/artifact disposition; legacy reports, CSV/spreadsheet
  exports, Directus/Metabase dashboards, analytics/ClickHouse projections stay
  legacy reference; no consumer retired/deleted/migrated or claimed at parity;
  no report/export parity migration, retention/TTL/legal-hold threshold,
  binary media or R2/object write is enabled; ClickHouse TTL pruning stays
  disabled; reporting-reader/consent/privacy mapping remains owner-input
  pending.
- Legacy reporting source inventory (reference facts): `services/export`
  registers 94 report types across 15 modules; a source-only generator
  inventory maps signatures and a query-scope inventory records 176 direct
  query sites (131 with a recognized location-scope signal), without proving
  authorization or output parity. Archived metadata review found 43
  `dashboard_dataset` rows and 3 draft `report_snapshot` rows; populated
  reference-output parity remains open. `377` defines curated views
  `kokonut_reporting.v_farm_summary`, `v_verified_metric_values`,
  `v_attestation_summary` and `metric_publication_policy`; `420` adds
  `iri_registry.public_projection`; `683`–`685` define signed report snapshot
  export request/attempt tables/functions; `546` defines CIDS source views and
  scoped reader roles.

## Current gap status

| Gap | Status | Current evidence / open part |
|---|---|---|
| G1 — projection/view/source-digest lineage | deferred-owner-decision | Core projection/snapshot/export records and reconciliation exist; AR1/G1 explicit deferral recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md): legacy analytics views/reports/fields/source-digest lineage remain legacy reference; no field/view/source-digest/reconciliation mapping; no arbitrary SQL/source DB connection/automatic projection rebuild. |
| G2 — route scopes/consent/privacy | deferred-owner-decision | Core capability/public-allowlist gates exist; AR2 mapping-only deferral recorded 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md): existing role/scope mapping recorded only; legacy Gateway reporting/export route scopes, reporting-reader roles/curated views, `consent_resolver.py`/`data_governance.py` rules and operator roles remain legacy reference/deferred; no new role template/location grant/OIDC rewrite/consent schema/resolver/redaction rule; G2 deferred-owner-decision. |
| G3 — report generator/workers/artifact boundary | deferred-owner-decision | Core snapshots/export manifests are metadata-only digest bindings; AR3/G3 explicit deferral recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md): legacy report generators/workers, 94 report types/format metadata, report snapshot export requests/attempts/leases/artifacts/errors, private artifact stores, spreadsheet/CSV/CID/R2/binary artifacts and export workers remain legacy reference; no binary/R2/object write, URL fetch, spreadsheet bridge or export-manifest parity. |
| G4 — consumers and browser | partially-decided | AR4/G4 consumer mapping recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md): Control Plane `/ops/analytics`/legacy analytics/report/export services/Gateway routes/consent resolver/Directus/Metabase/candidate tests remain legacy reference/owner-gated under rollback checkpoint; no consumer cutover/migration/deletion; signed-in Orca browser pass remains open under OD-02. |

Relevant candidate-check dispositions from the
[candidate acceptance check mapping](retirement/candidate-acceptance-check-mapping.md):

| Candidate check | Disposition | Current coverage / open dependency |
|---|---|---|
| `scripts/check-analytics-event-aggregation-disposable.py` | `port-needed` | Projection/reconcile tests cover digests/reconciliation only; deterministic event aggregation per scope is not implemented as an ICP projection builder. AR5 owner-deferred 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md): no port; script retained; no event-grouping/scope semantics invented (G1/G2/G3; OD-04). |
| `scripts/check-prm-portfolio-metric-scope-disposable.py` | `port-needed` | Location-scoped projection/reconcile and metric scope/version primitives exist; portfolio aggregation/reporting over authorized member scopes is absent. AR5 owner-deferred 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md): no portfolio member-scope aggregation/reporting port; script retained; no scope/aggregation semantics invented (G1/G2; OD-04). |
| `scripts/check-revenue-stream-location-join-disposable.py` | `port-needed` | Location-scoped projections and true-cost ledger exist; an explicit revenue-stream/farm-location join model is absent. AR5 owner-deferred 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md): no revenue-stream/location join port; script retained; no join semantics invented (G1/G3; OD-04). |
| `scripts/check-clickhouse-retention-disposable.py` | `partially-mapped` | Field evidence prune decisions cover field evidence only; AR5 keeps this row partially-mapped/deferred with global analytics/ClickHouse retention and legal-hold policy still owner input, and automatic TTL pruning disabled (OD-04; AGENTS.md rule). |
| `scripts/check-report-generator-readonly-disposable.py` | `mapped-existing` | `analytics_registry.rs` covers snapshot/export/reconcile digest bindings and non-mutation; no report-generator worker exists in ICP. |
| `scripts/check-public-ebf-scorecard-runtime-boundary-disposable.py` | `partially-mapped` | General public allowlist/consent/verified gates are covered in analytics tests; EBF-specific scorecard schema/fields are absent. AR5 owner-deferred 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md): no EBF schema/projection/allowlist port; script retained (G1/G3; OD-04). |
| `scripts/check-forecast-resource-location-scope-disposable.py` | `partially-mapped` | Location-scoped digests and deterministic provider records exist; forecast/resource provider adapter is absent and owner-gated (OD-08); AR5 keeps this row reference/deferred. |
| `scripts/check-isolated-worker-runtime-write-boundary-disposable.py` | `partially-mapped` | Bounded authorization/outbox failure/replay tests exist; no standalone external worker identity model exists and live workers remain owner-gated (OD-12); AR5 keeps this row reference/deferred. |

No legacy script is deleted or retired by this mapping; deletion stays blocked
for every non-mapped row.

## Candidate incremental slices

| Slice | Candidate scope | Source facts / owner confirmation needed | Explicitly out of scope |
|---|---|---|---|
| **AR1 — Projection/view/source-digest lineage mapping** | Owner decides whether any legacy analytics projection/view/report maps to ICP `Projection` kinds/visibility/source_digest/payload_digest and `analytics_reconcile` inputs, or explicitly remains legacy reference under OD-04. Candidate legacy surfaces include `services/analytics/*` domain projections/reports, `026_ground_analytics.sql` observation tables, `377` curated reporting views/policy, `420` `iri_registry.public_projection`, `546` CIDS source views, `343` report generation runs/items and related reporting views | Core has bounded digest/summary fields, projection kinds/statuses and explicit digest reconciliation, but no arbitrary SQL, source database connection or automatic rebuild. Owner must select exact views/reports and specify canonical source/payload digest computation, projection kind/visibility, organization/location scope, lifecycle/publication filters, reconciliation key semantics and fixture expectations; no field/digest mapping invented | Arbitrary SQL/catalog execution, live source inference/connection, automatic projection rebuild, new public views/dashboards, backend warehouse/ClickHouse parity |
| **AR2 — Route scopes, consent/privacy and reporting-reader mapping** | Record a mapping/disposition document for legacy Gateway reporting/export route scopes, reporting-reader roles, operator roles and consent/privacy rules (`consent_resolver.py`: scope types network/organization/location/farm/cooperative/value_stream/initiative/decision; event types grant/withdraw/deny/expire; consent fields such as data_category/purpose/recipient/consent_version/effective/expiry/evidence; `data_governance.py`: access audit, portability, sharing agreements, retention approval/retire) to ICP capabilities (`ReadGovernance`/`ManageGovernance`/`ReviewGovernance`) and the public allowlist; decide consumer cutover | Core public output is only the allowlisted `PublicProjection` with published + explicit consent + non-empty summary gates; private/partner visibility has no public query. OD-04 records reporting-reader/consent/privacy mapping as owner-input pending and no retention threshold. Owner must confirm exact role/capability mapping, consent/privacy/redaction rules, reader scope, public/partner/private audience rules and whether retention/legal-hold policy is out of scope | OIDC/grant rewrites, new consent resolver/schema, retention/TTL/legal-hold thresholds, public release of private data, inferred audience grants, access-audit deletion |
| **AR3 — Report generator/workers and artifact boundary (OD-04 metadata-only)** | Record metadata-only disposition/mapping between legacy report generation/export surfaces (`report_generation_run`/`item` with location scope, requester, status, counts, timestamps, error; report snapshot export request/attempt lease/attempt/artifact digest/size/error fields; 94 report types; read-only generator session behavior; private artifact store local/S3/R2 adapter; spreadsheet/CSV/CID/R2/binary artifacts) and ICP `ReportSnapshot`/`ExportManifest` metadata records. Owner decides whether any metadata field maps or legacy remains reference | Core export manifests are metadata-only `Ready` digest bindings; no binary file is generated. OD-04 records mapping docs only: no binary media, URL fetching, R2/object writes, CID persistence behavior change, spreadsheet bridge replacement or export-manifest parity claim is added. Owner must confirm whether any format (`Json`/`Csv`/`Pdf`/`Zip`) metadata is in scope, disposition of worker/attempt/lease/artifact fields, report-type retention/reference status and rollback; no live worker/provider/R2 test or retention change | Binary/CSV/PDF/Zip artifact generation or delivery, R2/object store writes or live connectivity, URL fetching, spreadsheet bridge, report-generator worker implementation, retention/TTL/legal-hold policy, export parity claim |
| **AR4 — Consumers and browser boundary** | Map legacy consumers (Control Plane `/ops/analytics` reference; services/analytics; export/report services/workers; Gateway routes/operator scopes; consent resolver; Directus hooks/dashboards; Metabase dashboards) to retained-reference/migrate/defer disposition and rollback paths; owner supplies signed-in Orca browser pass for private/public analytics workflow or explicitly accepts keeping G4 open | OD-04 keeps legacy reports/exports/dashboards reference and mapping docs only; `/ops/analytics` renders role/consent/public-allowlist tests and has anonymous capture but no signed-in Orca capture. Owner must confirm consumer-by-consumer disposition and browser acceptance | Consumer deletion/retirement, dashboard cutover, reporting parity, browser acceptance claim |
| **AR5 — Port-needed analytics checks decision/port** | For each port-needed/partial check above, owner records scope or deferral; if a check is ported, add focused ICP tests only after owner confirms event-grouping/scope, portfolio member-scope, revenue/location-join or retention semantics; keep existing mapped/partial assertions as current coverage | Candidate mapping states exact missing assertion/next step/dependency for each row; all legacy scripts remain in place. Core analytics has no projection builder/arbitrary SQL and no automatic pruning; provider/worker checks remain owner-gated. No port is approved here | Legacy script deletion/retirement, invented grouping/join/portfolio aggregation models, ClickHouse retention changes, live provider/worker behavior |

## Selected slices and owner decisions (26 Dec 2026)

- **AR1/G1 projection/view/source-digest lineage (explicit deferral):** owner
  selected 26 Dec 2026 in
  [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md).
  Legacy `services/analytics/*` projections/views/reports, schemas
  `026`/`343`/`377`/`420`/`546` and source-digest/reconciliation inputs remain
  legacy reference; no `Projection`/`ReportSnapshot` field mapping, source/
  payload digest mapping, reconciliation-input mapping, arbitrary SQL/source
  DB connection/automatic rebuild; G1 deferred-owner-decision.
- **AR3/G3 generator/workers/artifact boundary (explicit deferral):** owner
  selected 26 Dec 2026 in
  [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md).
  Legacy report generators/workers, 94 report types/format enum
  (`Json`/`Csv`/`Pdf`/`Zip`) metadata, `report_generation_run`/`item` fields,
  report snapshot export request/attempt/lease/artifact digest/size/error
  fields, private artifact store local/S3/R2 adapters, spreadsheet/CSV/CID/R2/
  binary artifacts and export workers remain legacy reference; no binary/
  CSV/PDF/Zip/JSON generation/delivery, URL fetch, R2/object write, spreadsheet
  bridge, generator worker or export-manifest parity; G3 deferred-owner-decision.
- **AR4/G4 consumers and browser (mapping-only):** owner selected 26 Dec 2026
  in
  [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md).
  All legacy analytics/reporting consumers remain legacy reference/owner-gated
  under rollback checkpoint; Control Plane `/ops/analytics` rendered tests
  remain functional UI evidence only; no consumer cutover/migration/deletion;
  signed-in Orca browser pass remains open under OD-02; G4 partially-decided.
- **AR2/G2 route scopes/consent/privacy/reporting-reader (mapping-only
  deferral):** owner selected 26 Dec 2026 in
  [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md).
  Existing role/scope mapping recorded only; legacy Gateway reporting/export
  route scopes, reporting-reader roles/curated views, consent/privacy resolver
  and data-governance rules remain legacy reference/deferred; no new role
  template, location grant, OIDC rewrite, consent schema/resolver, reader/
  redaction/audience rule, access-audit deletion or retention threshold; G2
  deferred-owner-decision.
- **AR5 port-needed/partial candidate checks (explicit deferral):** owner
  selected 26 Dec 2026 in
  [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md).
  Event-aggregation, portfolio metric-scope and revenue-stream/location-join
  port-needed checks and the EBF partial check remain reference/deferred; no
  grouping/scope/join/EBF semantics or port; partial rows remain with TTL
  disabled/OD-08/OD-12; mapped-existing coverage retained; no legacy script
  deletion.
- **Remaining open items:** global ClickHouse retention/legal-hold policy and
  any future selected projection/view/report/consumer/artifact/digest/reader/
  consent mapping remain owner input pending; G4 signed-in Orca browser pass
  remains open under OD-02; OD-08 sandbox-only/live-deferred; AR2/G2 and AR5
  are mapped/deferred 26 Dec 2026; no domain retirement or legacy deletion.

## Open owner questions (AR1/AR2/AR3/AR4/AR5 answered 26 Dec 2026)

1. **AR1 projection/source-digest lineage (answered 26 Dec 2026):** AR1/G1
   explicit deferral recorded in
   [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md):
   legacy views/reports/projections/source tables and source-digest/
   reconciliation inputs remain legacy reference; no field/digest mapping,
   arbitrary SQL, source DB connection, automatic rebuild or private source
   inference.
2. **AR2 route scopes/consent/privacy (answered 26 Dec 2026):** AR2/G2
   mapping-only deferral recorded in
   [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md):
   existing role/scope mapping to `ReadGovernance`/`ManageGovernance`/
   `ReviewGovernance` and public allowlist recorded only; legacy Gateway
   reporting/export scopes, reporting-reader roles/curated views, consent/
   privacy resolver and data-governance rules remain legacy reference/deferred;
   no new role template/location grant/OIDC rewrite/consent schema/resolver/
   reader/redaction/audience rule; retention/TTL/legal-hold policy remains
   OD-04 owner input pending; G2 deferred-owner-decision.
3. **AR3 generator/workers/artifacts (answered 26 Dec 2026):** AR3/G3 explicit
   deferral recorded in
   [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md):
   legacy report generators/workers, 94 report types/format metadata, report
   snapshot export fields/attempts/leases/artifacts/errors, private artifact
   stores, spreadsheet/CSV/CID/R2/binary artifacts and export workers remain
   legacy reference; no binary generation, R2/object write, URL fetch,
   spreadsheet bridge, live worker or retention/TTL change.
4. **AR4 consumers/browser (answered 26 Dec 2026):** AR4/G4 consumer mapping
   recorded in
   [analytics reporting OD-04 export/consumer disposition](analytics-reporting-od04-export-consumer-disposition.md):
   all legacy consumers remain legacy reference/owner-gated under rollback
   checkpoint; no consumer cutover/migration/deletion; rendered `/ops/analytics`
   tests functional only; signed-in Orca browser pass remains open under OD-02
   (G4 partially-decided).
5. **AR5 port-needed checks (answered 26 Dec 2026):** AR5 explicit deferral
   recorded in
   [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md):
   `check-analytics-event-aggregation-disposable.py`,
   `check-prm-portfolio-metric-scope-disposable.py`,
   `check-revenue-stream-location-join-disposable.py` and the EBF partial
   check remain reference/deferred with no port; partial checks remain with
   retention/legal-hold owner input pending (TTL disabled), OD-08 sandbox-only/
   live-deferred and OD-12 deferred; mapped-existing coverage retained; no
   script deletion; no aggregation/join/EBF semantics invented.

## Acceptance gates for any approved slice

- One focused PR per concern; any analytics canister stable-state/Candid change
  gets its own PR with typed Candid/bindings diff gate, record-version/upgrade
  persistence tests, replay/conflict, bounded paging, audit, cross-tenant
  denial, creator/reviewer separation, public consent/summary allowlist gates,
  digest reconciliation and artifact budget within the owner-raised 5120 KiB
  budget (current analytics artifact 830.3 KiB; refresh at merged head).
- OD-04 remains constraining: no binary media, CSV/PDF/Zip/JSON artifact
  generation, URL fetching, R2/object writes, spreadsheet bridge replacement,
  export-manifest parity claim, ClickHouse TTL pruning or retention/legal-hold
  threshold, no consumer retirement/migration/parity without separate owner
  selection, and no private source/evidence exposure.
- No arbitrary SQL/catalog execution, source DB connection, automatic
  projection rebuild from live data, new public projection/view, provider/
  chain write, private pilot data or production claim; selected mappings must
  name exact fields, scopes, digest rules and privacy rules.
- Update retirement gap statuses/evidence and synthetic fixture only in the
  evidence PR; do not delete any legacy script/consumer/code or mark the domain
  retired.

## Non-claims

No analytics/reporting field or source-digest mapping, consent/privacy/route
role mapping, report-generator/worker/artifact migration, binary media or
R2/object write, retention/TTL/legal-hold policy, consumer cutover, reporting
parity, browser acceptance, domain retirement, legacy deletion, cutover or
production acceptance is claimed or approved by this proposal. AR1/G1 and
AR3/G3 explicit deferrals, AR4/G4 consumer mapping, and AR2/G2 and AR5
mapping/deferral are recorded 26 Dec 2026; G2 deferred-owner-decision, AR5
owner-deferred. No code, schema or Candid change is implemented by it. OD-04's
recorded mapping-docs-only disposition remains in force.