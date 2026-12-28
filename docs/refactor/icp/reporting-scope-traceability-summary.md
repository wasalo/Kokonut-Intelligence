# Reporting scope packet — Traceability batch/certificate summary (Phase 9)

**Status:** owner-confirmed bounded reporting scope packet (28 Dec 2026) and
implementation evidence in
[Traceability batch/certificate summary reporting](traceability-summary-reporting.md).
Under the Phase 9 reporting authorization (26 Dec 2026), **metadata-only**
reporting implementation is authorized after an exact scope packet per
domain/concern is confirmed. Retention/TTL/legal-hold thresholds, binary media,
R2/object writes, URL fetching, live exports, production monitoring, reporting
parity and cutover remain owner-gated.

**Owner confirmation (28 Dec 2026):** all five checkboxes in section 5 were
confirmed as proposed: existing core `Batch` records and certificate
`TraceabilityEvent` details only; required location; optional inclusive
`harvest_date` bounds with strict Gregorian validation of bounds and every
emitted stored date (batch `harvest_date`/`expiry_date`, certificate
`issued_date`/`expiry_date`) and malformed candidate/missing certificate batch
fail-closed `InvalidInput`; per-family 512-record snapshot via new
`analytics_traceability_summary`; all closed batch/certificate statuses and
current certificate lifecycle status; no aggregation/conversion/score/formula/
certificate-generation port; new Private-only
`ProjectionKind::TraceabilityBatchCertificateSummary`, 88-byte
`traceability-summary-v1:<scope_digest>` key, canonical payload/source digests,
`ReportSnapshot` `report_digest = payload_digest`, `Json`/`record_count=1`
metadata-only export, capability/public-allowlist/rollback boundaries, and
implementation within the 8192 KiB owner-approved budget (261 → 262 core
methods).

## 1. Proposed source and scope semantics

- Source semantics: existing core Traceability records only — existing
  `Batch` records and existing `TraceabilityEvent` records whose
  `kind`/`detail` is `Certificate`. No custody, quality, shipment, provenance,
  batch-status or record-status transition events are included in entries; the
  current certificate lifecycle status is read from the existing
  `TRACEABILITY_RECORD_STATUSES` state (initialized from the certificate event
  when absent) so a later owner-only `transition_certificate_status` is
  reflected without inventing a new status or transition rule. No quantity or
  unit conversion, aggregation, loss/quality score, certificate generation,
  chain lookup, food-safety computation, rounding or new formula is added.
- Proposed source method: a new companion core integration snapshot
  `analytics_traceability_summary(organization_id, location_id,
  harvest_date_from, harvest_date_to, principal)` callable only by the
  configured `IntegrationDomain::Analytics` canister, with requester
  registered-agent denial and `ReadRegistry` check (through the shared
  analytics scope helper plus strict date validation). Existing `list_batches`
  and `list_traceability_events` cap a page at 100 via `resolve_page_limit`
  and cannot provide the required one-call bounded snapshot, so they are not
  reused or changed. The source descriptor records
  `source_method: "analytics_traceability_summary"`.
- Scope inputs: required `organization_id`, required exact `location_id`,
  optional inclusive `harvest_date_from` and `harvest_date_to`. **Strict date
  validation is required**: every supplied bound must be a real Gregorian
  `YYYY-MM-DD` date (year > 0, valid month/day including leap years, exact
  10-byte ISO shape; reuse the existing strict calendar-date rule), and when
  both are supplied `harvest_date_from <= harvest_date_to`; invalid bounds
  return `InvalidInput`. An entry matches when its `harvest_date` is
  `>= harvest_date_from` and/or `<= harvest_date_to` for supplied bounds;
  absent bounds are unbounded. No plot/crop-cycle/status/certificate-status/
  quality/shipment/provenance filters are included in the first slice.
- Batch entries: scan the organization batch prefix (`traceabilitybatch:
  {organization_id}:`) in stable `batch_key` order up to the first **512** raw
  batch records before location, date and status filtering. Existing
  `create_batch`/`checked_certificate_date` accepts any ten-byte string, so
  stored `harvest_date` and optional `expiry_date` values must not be assumed
  to be calendar dates. For every scanned record whose `location_id` equals
  the requested location, validate `harvest_date` and optional `expiry_date`
  strictly as real Gregorian `YYYY-MM-DD` dates (year > 0, valid month/day
  including leap years, exact 10-byte ISO shape) before applying date bounds;
  if any location-matched batch candidate has a malformed/non-Gregorian
  `harvest_date` or `expiry_date`, the source method returns `InvalidInput`
  (fail closed, no projection/digest created) rather than silently including
  or excluding it. All existing closed `BatchStatus` values (`active`,
  `in_transit`, `delivered`, `consumed`, `rejected`, `expired`) are included
  with their exact spelling; status does not imply human verification or
  publication. Batches at other locations are skipped without date validation.
- Certificate entries: scan the organization traceability-event prefix
  (`traceabilityevent:{organization_id}:`) in stable `event_key` order up to
  the first **512** raw event records before kind/batch/location/date
  filtering. Only events with `kind` `Certificate` and `detail` `Certificate`
  are candidates. For each candidate, load its referenced batch
  (`batch_key`) in the same organization: a missing or undecodable batch fails
  closed with `InvalidInput`; a batch at another location is skipped; a batch
  at the requested location has its `harvest_date` and optional `expiry_date`
  strictly validated before optional date bounds are applied (malformed batch
  date fails closed with `InvalidInput`). For every certificate candidate
  attached to a location-matched valid batch, `issued_date` and optional
  `expiry_date` are also strictly validated as real Gregorian `YYYY-MM-DD`
  dates before the optional batch `harvest_date` bounds are applied; malformed
  certificate dates fail closed with `InvalidInput` (no projection/digest
  created). Certificates attached to batches at other locations are skipped
  without validating their dates. All existing closed `CertificateStatus`
  values (`pending`, `verified`, `expired`, `revoked`, `suspended`) are
  included using the current lifecycle status. Certificate transitions
  themselves are not listed in this summary.
- Bounded source disclosure: the report records `source_entry_limit: 512`,
  which applies **independently to each source family** (at most 512 raw batch
  records and at most 512 raw event records scanned in one call). It does not
  claim full-ledger completeness, legacy view/report parity or a new
  storage/index layout. Changing the scan limit, ordering or filter semantics
  requires a separate owner decision.
- Single-snapshot consistency: implementation must build both entry lists and
  both digests from one bounded filtered snapshot in one read/call via the
  proposed companion source method. It must not combine paged `list_batches`/
  `list_traceability_events` calls or mix states; retries recompute from the
  same read and traceability changes require a new projection attempt. No
  mixed-state digest is permitted.
- Excluded fields: no `notes`, `origin_point`, `source_system`, `source_id`,
  `source_record`, `source_version`, `created_by`, `updated_by`,
  `created_at_ns`, `issues`/`reason`, `evidence_refs`, `actor`,
  `occurred_at_ns`, certificate `created_by`, `scope_areas` order changes or
  any raw/binary evidence is exposed in the payload or source descriptor.
  Payload includes only the exact fields below. `origin_farm_name` is included
  because it is one bounded existing batch field; GPS coordinates and raw
  source identifiers are not.

## 2. Proposed metadata-only report contract

### Projection

- Proposed new closed `ProjectionKind::TraceabilityBatchCertificateSummary`
  appended to the analytics enum; no legacy view/report name is claimed as
  mapped.
- `projection_key` proposal: `traceability-summary-v1:<scope_digest>` where
  `scope_digest` is lowercase 64-hex SHA-256 of canonical UTF-8 JSON
  `{"schema":"traceability_summary_scope.v1","organization_id":"...","location_id":"...","harvest_date_from":null,"harvest_date_to":null}`
  (fixed member order, canonical string escaping below, optional dates as JSON
  strings or `null`). The literal key is **88 bytes** (24-byte ASCII prefix +
  64 hex), deterministic and within the analytics 1–120-byte ID limit.
  Duplicate key remains `AlreadyExists`; exact replay/conflict uses existing
  analytics idempotency rules.
- Initial visibility proposal: **`Private` only** for this first slice;
  `Partner`/`Public` summary visibility and metadata gates are deferred to a
  separately confirmed slice. Private/partner reads never appear through
  `analytics_public_projection`; no new public projection or reader identity
  is introduced.

### Canonical payload (exactly these fields, fixed order)

```json
{
  "schema": "traceability_summary.v1",
  "organization_id": "<string>",
  "location_id": "<string>",
  "harvest_date_from": null,
  "harvest_date_to": null,
  "source_entry_limit": 512,
  "batches": [
    {
      "batch_key": "<string>",
      "name": "<string>",
      "plot_id": "<string or null>",
      "crop_cycle_id": "<string or null>",
      "harvest_key": "<string or null>",
      "quantity": "<unsigned decimal u64 string>",
      "unit": "<QuantityUnit spelling>",
      "harvest_date": "<YYYY-MM-DD>",
      "crop_name": "<string or null>",
      "variety": "<string or null>",
      "organic": "<bool or null>",
      "expiry_date": "<YYYY-MM-DD or null>",
      "origin_farm_name": "<string or null>",
      "status": "active|in_transit|delivered|consumed|rejected|expired"
    }
  ],
  "certificates": [
    {
      "event_key": "<string>",
      "batch_key": "<string>",
      "certificate_key": "<string>",
      "name": "<string>",
      "issuing_body": "<string>",
      "certificate_number": "<string or null>",
      "issued_date": "<YYYY-MM-DD>",
      "expiry_date": "<YYYY-MM-DD or null>",
      "scope": "<string or null>",
      "scope_areas": ["<string>"],
      "status": "pending|verified|expired|revoked|suspended"
    }
  ]
}
```

- `batches` are sorted ascending by `batch_key` UTF-8 byte lexicographic order;
  `certificates` are sorted ascending by `event_key` UTF-8 byte lexicographic
  order; both arrays are `[]` when none are included; object member order is
  fixed exactly as shown. `quantity` uses a quoted canonical unsigned decimal
  string (no leading `+`/leading zeros; zero is `"0"`); `unit` uses the
  existing `QuantityUnit` spelling; `harvest_date` is the validated
  `YYYY-MM-DD` string; `status` uses the existing closed enum spellings above.
  `scope_areas` preserves the stored string array order and each string is
  canonical-JSON escaped; optional fields are JSON `null` when absent.
- Canonical JSON byte rule for all digest inputs (payload, source descriptor,
  scope descriptor): UTF-8 without BOM, no insignificant whitespace or trailing
  newline, fixed member order, JSON strings use minimal escapes (`"` -> `\"`,
  `\` -> `\\`, control U+0000–U+001F -> lowercase `\u00xx`; other Unicode raw
  UTF-8; `/` not escaped), booleans/null/unsigned integers use canonical JSON
  tokens, and quoted unsigned strings have no leading `+` or leading zeros.
- `payload_digest`: lowercase 64-hex SHA-256 of canonical payload UTF-8 bytes.
- `source_digest`: lowercase 64-hex SHA-256 of this exact canonical source
  descriptor JSON object (fixed member order; same sorted entries and fields;
  no raw excluded fields):

```json
{
  "schema": "traceability_summary_source.v1",
  "organization_id": "<string>",
  "location_id": "<string>",
  "harvest_date_from": null,
  "harvest_date_to": null,
  "source_method": "analytics_traceability_summary",
  "source_entry_limit": 512,
  "batches": [
    {
      "batch_key": "<string>",
      "name": "<string>",
      "plot_id": "<string or null>",
      "crop_cycle_id": "<string or null>",
      "harvest_key": "<string or null>",
      "quantity": "<unsigned decimal u64 string>",
      "unit": "<QuantityUnit spelling>",
      "harvest_date": "<YYYY-MM-DD>",
      "crop_name": "<string or null>",
      "variety": "<string or null>",
      "organic": "<bool or null>",
      "expiry_date": "<YYYY-MM-DD or null>",
      "origin_farm_name": "<string or null>",
      "status": "active|in_transit|delivered|consumed|rejected|expired"
    }
  ],
  "certificates": [
    {
      "event_key": "<string>",
      "batch_key": "<string>",
      "certificate_key": "<string>",
      "name": "<string>",
      "issuing_body": "<string>",
      "certificate_number": "<string or null>",
      "issued_date": "<YYYY-MM-DD>",
      "expiry_date": "<YYYY-MM-DD or null>",
      "scope": "<string or null>",
      "scope_areas": ["<string>"],
      "status": "pending|verified|expired|revoked|suspended"
    }
  ]
}
```

- `ReportSnapshot`: existing metadata-only `ReportSnapshot` bound to the
  projection/digests; proposed `report_digest = payload_digest`.
- `ExportManifest`: existing metadata-only `ExportManifest` with proposed
  `format = Json`, `content_digest = payload_digest`, `record_count = 1` (one
  summary object); **no artifact/file is generated and no R2/object write or
  export worker is introduced**.

### Visibility / reader capability mapping

- Private read: existing `ReadGovernance` (owner or member); private/partner
  reads are never exposed through `analytics_public_projection`.
- Create projection/snapshot/export metadata: existing `ManageGovernance`
  (owner only); review/publish: existing `ReviewGovernance` with
  creator/reviewer separation.
- Source method requester check: existing `ReadRegistry` plus
  registered-agent denial via the Analytics integration canister, matching
  existing traceability read access.
- Public read: only existing `analytics_public_projection` allowlist after
  published + public + explicit consent + non-empty summary; first slice is
  Private-only so no public summary is enabled. No legacy view, dashboard,
  CSV/PDF/Zip/binary artifact, live export or external share is added.

## 3. Core Wasm budget / source-read boundary (owner-confirmed)

At #504 reviewed head `829bef12` (ICP foundation manifest run `52241689128`)
the core manifest-equivalent artifact is **5,244,554 bytes / 5121.6 KiB**
(**3070.4 KiB headroom** under the owner-approved 8192 KiB budget, raised from
5120 KiB on 28 December 2026 per
[wasm-opt-packaging.md](wasm-opt-packaging.md) and `AGENTS.md`), with **261
core service methods**. The analytics artifact is **869,792 bytes / 849.4
KiB** (19 methods). Existing paginated traceability endpoints are capped at
100 per page and are not a substitute for the required one-call bounded
snapshot. Proposed additions: one core companion source method (**261 → 262**
core methods) and one analytics creation method (**19 → 20** analytics
methods). This packet does not authorize a budget increase, fabrication of
new storage or unlimited scans. The owner confirmed implementation within the
current **8192 KiB** owner-approved budget with a stop-and-return rule if the
compiled manifest-equivalent would exceed budget. Local implementation
measurement is **5,278,242 bytes / 5154.5 KiB** (3037.5 KiB headroom; 262
methods) with analytics **933,613 bytes / 911.7 KiB** (20 methods); exact
reviewed-head CI manifest evidence is recorded in the
[exact-commit ledger](cutover-and-ledger.md).

## 4. Proposed tests and rollback/consumer boundary

- Implementation (after this packet is confirmed) should add deterministic
  unit/fixture coverage for canonical scope/payload/source vectors,
  `BatchStatus`/`CertificateStatus` spelling, location and strict Gregorian
  date bounds including leap-year/invalid dates, malformed stored batch
  `harvest_date`/`expiry_date` and certificate `issued_date`/`expiry_date`
  fail-closed, missing certificate batch fail-closed, current certificate
  lifecycle status after transitions, per-family 512-record scan bounds,
  visibility/consent gates, reader capability mapping, replay/conflict/
  duplicate/paging/audit/cross-tenant denial, generic summary-kind creation
  rejection, snapshot/export metadata-only gates and core/analytics upgrade
  persistence.
- Legacy Traceability analytics/CLI (`services/analytics/traceability.py`,
  `cli_traceability.py`), Gateway traceability routes, certificate generation
  (`services/certificates/*`), legacy PostgreSQL traceability tables/views
  (`v_batch_provenance`, `v_certification_status`, `v_cold_chain_log`,
  `food_safety_record`, `certification_type`, `quality_grade`),
  workflow-spec consumers, export services, Directus/Metabase consumers and
  chain/shipment consumers remain reference/legacy under the rollback
  checkpoint; no certificate generation, food-safety/reference table,
  chain/shipment call, field/view mapping or report/consumer cutover is
  included.
- Rollback: revert the implementation commit(s) and keep existing metadata
  records/history under the current retention posture; no automatic TTL,
  legal-hold or artifact deletion is introduced. OD-14 R7 secondary/consumer
  scope and OD-04 reporting/retention parity remain open except for this
  bounded metadata-only projection; no domain retirement is approved.

## 5. Owner confirmation requested (confirmed 28 Dec 2026)

- [x] Confirm scope semantics: existing core `Batch` records and existing
  `TraceabilityEvent` certificate details only, required location, optional
  inclusive `harvest_date` bounds with strict Gregorian bound validation and
  strict Gregorian validation of every emitted stored date (`harvest_date`,
  optional batch `expiry_date`, certificate `issued_date`/`expiry_date`) plus
  malformed stored candidate/missing certificate batch fail-closed
  `InvalidInput`, disclosed 512-record scan per source family via proposed
  `analytics_traceability_summary`, all closed batch/certificate statuses with
  exact spelling and current certificate lifecycle status, no aggregation/
  conversion/score/loss-rate/valuation formula/rounding/certificate-generation
  port, and exact fixed fields/exclusions/order rules.
- [x] Confirm projection kind choice (new
  `TraceabilityBatchCertificateSummary`), 88-byte key format
  `traceability-summary-v1:<scope_digest>`, and **`Private` only** for this
  first slice.
- [x] Confirm canonical payload/source digest rules, `ReportSnapshot`
  `report_digest = payload_digest`, and `ExportManifest` `Json`/`record_count=1`
  metadata-only boundary.
- [x] Confirm reader/capability mapping, public allowlist gates, rollback/
  legacy-reference boundary and no binary/R2/live export/retention change.
- [x] Confirm the core Wasm budget/source-read option in section 3: implement
  within the current 8192 KiB owner-approved budget (261 → 262 core methods),
  stop/return for a separate owner decision if measured over budget, and
  disclose the per-family 512-record source scan.

## 6. Non-claims

This scope packet selects no legacy traceability ingestion/report/view/
certificate/chain mapping, aggregation, conversion, score, formula, float or
rounding behavior, retention/TTL/legal-hold threshold, binary media,
R2/object write, URL fetch, live export, production monitoring, reporting
parity, consumer cutover, legacy deletion, domain retirement, production or
browser acceptance. No implementation may begin until the checkboxes above are
confirmed by the owner in a focused implementation PR; all existing owner
gates remain open.
