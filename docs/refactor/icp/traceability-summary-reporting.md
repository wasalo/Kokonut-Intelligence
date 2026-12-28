# Traceability batch/certificate summary reporting (Phase 9)

**Status:** owner-confirmed Phase 9 reporting scope implemented 28 Dec 2026 under
[reporting scope packet](reporting-scope-traceability-summary.md), the Phase 9
reporting authorization (26 Dec 2026), and the owner-approved **8192 KiB** core
Wasm budget (28 Dec 2026). This is a bounded metadata-only reporting slice:
**Private only**, no Partner/Public summary visibility, no binary media,
R2/object writes, URL fetching, live exports, production monitoring, reporting
parity, consumer cutover, legacy deletion or domain retirement is claimed.
Traceability remains evidence-collection / owner decision pending.

## Confirmed scope implemented

- **Source snapshot and dates:** new core
  `analytics_traceability_summary(organization_id, location_id,
  harvest_date_from, harvest_date_to, principal)` shares the Analytics-only
  source scope helper (configured `IntegrationDomain::Analytics` canister only;
  requester registered-agent denial and `ReadRegistry`). Optional bounds use
  strict Gregorian `YYYY-MM-DD` validation and require `harvest_date_from <=
  harvest_date_to`; invalid bounds return `InvalidInput`. The method scans the
  organization batch prefix and event prefix from prefix start in stable key
  order, up to **512 raw records per family**, propagating decode errors.
- **Batches:** location-matched batches validate `harvest_date` and optional
  `expiry_date` strictly as real Gregorian `YYYY-MM-DD` dates before inclusive
  date bounds; malformed candidates fail closed with `InvalidInput`. All closed
  `BatchStatus` values are emitted with exact spelling; only fixed metadata
  fields are returned (batch/name/plot/crop-cycle/harvest key/quantity/unit/
  harvest date/crop/variety/organic/expiry/origin farm name/status). Notes,
  GPS origin point, source identifiers/record/version and actor fields are
  excluded.
- **Certificates:** certificate-kind events are resolved against their existing
  `Batch` (missing batch fails closed with `InvalidInput`; other locations are
  skipped); location-matched batches and certificate `issued_date`/optional
  `expiry_date` are strictly validated as real Gregorian dates before date
  bounds, with malformed candidates failing closed. Current lifecycle status
  is read from existing `TRACEABILITY_RECORD_STATUSES` (initialized from the
  event when absent) so owner-only certificate status transitions are
  reflected. All closed `CertificateStatus` values are emitted; notes,
  evidence refs, actor/reason/timestamps and certificate generation are
  excluded.
- **Typed transport:** core returns
  `TraceabilityBatchCertificateSummarySnapshot` with typed
  `TraceabilityBatchSummaryEntry` / `TraceabilityCertificateSummaryEntry`
  rows; analytics decodes the typed snapshot and parses no user-delimited text.
- **Canonical payload/source digests:** new append-only
  `ProjectionKind::TraceabilityBatchCertificateSummary`; owner-only
  `analytics_create_traceability_summary(input, idempotency_key)` (**19 → 20
  analytics Candid methods**) with deterministic 88-byte key
  `traceability-summary-v1:<sha256(canonical scope JSON)>`. Analytics
  independently validates/trims bound dates, performs authorization before
  replay and a post-await receipt recheck, rejects generic
  `analytics_create_projection` creation of summary kinds, and records audit
  `analytics_traceability_summary_created`. Payload schema
  `traceability_summary.v1` and source schema
  `traceability_summary_source.v1` (`source_method:
  "analytics_traceability_summary"`, `source_entry_limit: 512`) use fixed member
  order, sorted `batches` by `batch_key`, sorted `certificates` by `event_key`,
  canonical escaping and exact nullable/quoted field rules. `ReportSnapshot`
  requires `report_digest == payload_digest`; `ExportManifest` requires `Json`,
  `record_count == 1` and existing content-digest verification; no artifact,
  R2 write or export worker is added.
- **Visibility/capabilities:** owner-only `ManageGovernance` create metadata;
  `ReadGovernance` private reads (owner/member); `ReviewGovernance`
  review/publish with creator/reviewer separation; public allowlist output
  remains `null` for this Private-only slice.

## Contract, budget and evidence

- **Core contract:** source method + Candid snapshot types added (**261 → 262
  core service methods**); readable Candid, compact metadata, and generated TS
  bindings synced. Budget remains the owner-approved **8192 KiB** gate.
- **Local manifest-equivalent measurements (28 Dec 2026):** core
  **5,278,242 bytes / 5154.5 KiB** (**3037.5 KiB headroom**, 262 methods);
  analytics **933,613 bytes / 911.7 KiB** (20 methods). Reviewed-head CI
  manifest run `52355775916` measured core **5,261,287 bytes / 5138.0 KiB**
  (3054.0 KiB headroom; 262 methods), Forms **882,094 bytes / 861.4 KiB**,
  analytics **933,365 bytes / 911.5 KiB** (20 methods); exact merge commit/run
  IDs are recorded in the [exact-commit ledger](cutover-and-ledger.md).
- **Tests/evidence:**
  - `rust/crates/kokonut-analytics/src/lib.rs`: canonical scope/key/payload/
    source vectors and strict date validator unit test.
  - `rust/canisters/kokonut-analytics/tests/traceability_summary.rs::traceability_summary_reporting_enforces_scope_visibility_metadata_replay_and_upgrade`:
    core caller/outsider denial, owner-only creation, member/outsider denial,
    batch status transition and current certificate status transition,
    location/date filtering, strict bound date errors, malformed stored batch
    expiry and certificate issued-date fail-closed `InvalidInput`, canonical
    digests, replay/conflict/duplicate, generic-kind rejection, Private-only/
    public-null, snapshot digest equality, Json/record_count=1 metadata-only
    export rules, paging, audit and analytics upgrade persistence.
  - `python3 scripts/check_icp_contract.py` — 262 core / 20 analytics methods;
    `python3 scripts/icp_candid_metadata.py --check`; analytics unit tests and
    existing summary PocketIC tests rerun (see PR verification).

## Non-claims and rollback

Legacy Traceability analytics/CLI, Gateway traceability routes, certificate
generation, food-safety/reference tables, legacy views (`v_batch_provenance`,
`v_certification_status`, `v_cold_chain_log`), workflow-spec, export services,
Directus/Metabase and chain/shipment consumers remain legacy reference under
the rollback checkpoint; OD-14 R7 secondary/consumer scope and OD-04
reporting/retention parity remain open except for this bounded metadata-only
projection. No certificate generation, chain/shipment call, field/view mapping,
aggregation, conversion, score/loss-rate/valuation formula, rounding, binary/
R2/live export, retention/TTL/legal-hold change, consumer cutover, legacy
deletion, domain retirement, browser acceptance or production claim is made.
Rollback is reverting the implementation commit(s) while keeping existing
metadata records under the current retention posture.
