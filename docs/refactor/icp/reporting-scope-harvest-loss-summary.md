# Reporting scope packet — Harvest loss summary (Phase 9)

**Status:** proposed bounded reporting scope packet for owner confirmation (not
owner-confirmed yet; no code, Candid, bindings, fixtures or runtime behavior
is changed by this document). Under the Phase 9 reporting authorization (26 Dec
2026), **metadata-only** reporting implementation is authorized only after an
exact scope packet per domain/concern is confirmed. Retention/TTL/legal-hold
thresholds, binary media, R2/object writes, URL fetching, live exports,
production monitoring, reporting parity and cutover remain owner-gated. This
packet follows the owner-confirmed True cost and Metrics summary packets but
makes no claim that this Inventory + harvest scope is confirmed.

## 1. Proposed source and scope semantics

- Source semantics: existing core `Harvest` records only (all existing bounded
  harvest fields and closed `HarvestStatus`); include only `Verified` and
  `Published` entries (the final human-reviewed states), excluding `Draft`,
  `Submitted` and `Rejected`. No inventory event aggregation, quantity
  conversion, unit conversion, loss-rate recomputation, valuation formula,
  rounding or new formula is added; quantities retain their existing exact
  integer minor units and existing `QuantityUnit` spelling. The already
  implemented `loss_rate_pct` metric is not recomputed or embedded.
- Proposed source method: a new companion core integration snapshot
  `analytics_harvest_loss_summary(organization_id, location_id,
  harvest_date_from, harvest_date_to, principal)` callable only by the
  configured `IntegrationDomain::Analytics` canister, with requester
  registered-agent denial and `ReadRegistry` check. Existing `list_harvest`
  caps a page at 100 via `resolve_page_limit` and cannot provide the required
  single bounded snapshot, so it is not reused or changed. The source
  descriptor records `source_method: "analytics_harvest_loss_summary"`.
- Scope inputs: required `organization_id`, required exact `location_id`,
  optional inclusive `harvest_date_from` and `harvest_date_to`. **Strict date
  validation is required**: every supplied bound must be a real Gregorian
  `YYYY-MM-DD` date (year > 0, valid month/day including leap years, exact
  10-byte ISO shape; reusing/defining the existing strict calendar-date rule
  rather than trusting ten-byte strings), and when both are supplied
  `harvest_date_from <= harvest_date_to`; invalid bounds return `InvalidInput`.
  Entries match when `entry.harvest_date >= harvest_date_from` and/or
  `entry.harvest_date <= harvest_date_to` for supplied bounds; absent bounds
  are unbounded. No plot/crop-cycle/quality/destination/source filters are
  included in the first slice.
- Existing malformed stored rows: the existing harvest kernel accepts ten-byte
  non-date strings, so the report implementation must not assume stored
  `harvest_date` values are valid calendar dates. For every scanned record that
  otherwise matches exact location and `Verified`/`Published` status, validate
  `harvest_date` strictly before applying date bounds; if any such candidate
  has a malformed/non-Gregorian date, the source method returns `InvalidInput`
  (fail closed, no projection/digest created) rather than silently including
  or excluding the row. Records outside the location/status candidate set are
  not date-validated by this report.
- Bounded source disclosure: the source snapshot scans the organization harvest
  prefix in stable `harvest_key` order starting at the prefix up to the first
  **512** raw harvest records before location, date and status filtering. The
  report records `source_entry_limit: 512` and does not claim full-ledger
  completeness, legacy report parity or a new storage/index layout. Changing
  the scan limit, ordering or filter semantics requires a separate owner
  decision.
- Single-snapshot consistency: implementation must build the entry list and
  digests from one bounded filtered snapshot in one read/call via the proposed
  companion source method. It must not combine paged `list_harvest` calls or
  mix states; retries recompute from the same read and harvest changes require
  a new projection attempt. No mixed-state digest is permitted.
- No `loss_reason`, `quality_grade`, `destination`, `notes`, `evidence_refs`,
  `evidence_hashes`, `source_record`/`source_version`, `schema_version`,
  `source_system`/`source_id` or actor/lineage fields are exposed in the
  payload or source descriptor. Only the exact fixed fields below are digested.

## 2. Proposed metadata-only report contract

### Projection

- Proposed new closed `ProjectionKind::HarvestLossSummary` appended to the
  analytics enum; no legacy report/view name is claimed as mapped.
- `projection_key` proposal:
  `harvest-loss-summary-v1:<scope_digest>` where `scope_digest` is lowercase
  64-hex SHA-256 of canonical UTF-8 JSON
  `{"schema":"harvest_loss_summary_scope.v1","organization_id":"...","location_id":"...","harvest_date_from":null,"harvest_date_to":null}`
  (fixed member order, canonical string escaping below, optional dates as JSON
  strings or `null`). The literal key is **88 bytes** (24-byte ASCII prefix +
  64 hex), deterministic and within the analytics 1–120-byte ID limit.
  Duplicate key remains `AlreadyExists`; exact replay/conflict uses existing
  analytics idempotency rules.
- Initial visibility proposal: **`Private` only** for this first slice;
  `Partner`/`Public` summary visibility and metadata gates are deferred to a
  separately confirmed slice. Private/partner reads never appear through
  `analytics_public_projection`; no new public projection or reader identity is
  introduced.

### Canonical payload (exactly these fields, fixed order)

```json
{
  "schema": "harvest_loss_summary.v1",
  "organization_id": "<string>",
  "location_id": "<string>",
  "harvest_date_from": null,
  "harvest_date_to": null,
  "source_entry_limit": 512,
  "entries": [
    {
      "harvest_key": "<string>",
      "harvest_date": "<YYYY-MM-DD>",
      "quantity": "<unsigned decimal u64 string>",
      "unit": "<QuantityUnit spelling>",
      "loss_quantity": "<unsigned decimal u64 string or null>",
      "loss_estimated_value_hundredths": "<unsigned decimal u64 string or null>",
      "loss_unit": "<QuantityUnit spelling or null>",
      "status": "verified|published"
    }
  ]
}
```

- Entries are sorted ascending by `harvest_key` UTF-8 byte lexicographic order;
  `entries` is `[]` when none are included; object member order is fixed
  exactly as shown. `quantity`, `loss_quantity` and
  `loss_estimated_value_hundredths` use quoted canonical unsigned decimal
  strings (no leading `+`/leading zeros; zero is `"0"`) or JSON `null`;
  `unit`/`loss_unit` use the existing `QuantityUnit` spelling; `harvest_date`
  is the existing validated `YYYY-MM-DD` string; `status` is `"verified"` or
  `"published"`.
- Canonical JSON byte rule for all digest inputs (payload, source descriptor,
  scope descriptor): UTF-8 without BOM, no insignificant whitespace or trailing
  newline, fixed member order, JSON strings use minimal escapes (`"` -> `\"`,
  `\` -> `\\`, control U+0000–U+001F -> lowercase `\u00xx`; other Unicode raw
  UTF-8; `/` not escaped), booleans/null/unsigned integers use canonical JSON
  tokens, and quoted unsigned strings have no leading `+` or leading zeros.
- `payload_digest`: lowercase 64-hex SHA-256 of canonical payload UTF-8 bytes.
- `source_digest`: lowercase 64-hex SHA-256 of this exact canonical source
  descriptor JSON object (fixed member order; entries sorted by `harvest_key`;
  no raw reason/evidence/actor/lineage fields):

```json
{
  "schema": "harvest_loss_summary_source.v1",
  "organization_id": "<string>",
  "location_id": "<string>",
  "harvest_date_from": null,
  "harvest_date_to": null,
  "source_method": "analytics_harvest_loss_summary",
  "source_entry_limit": 512,
  "entries": [
    {
      "harvest_key": "<string>",
      "harvest_date": "<YYYY-MM-DD>",
      "quantity": "<unsigned decimal u64 string>",
      "unit": "<QuantityUnit spelling>",
      "loss_quantity": "<unsigned decimal u64 string or null>",
      "loss_estimated_value_hundredths": "<unsigned decimal u64 string or null>",
      "loss_unit": "<QuantityUnit spelling or null>",
      "status": "verified|published"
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
- Public read: only existing `analytics_public_projection` allowlist after
  published + public + explicit consent + non-empty summary; first slice is
  Private-only so no public summary is enabled. No legacy view, dashboard,
  CSV/PDF/Zip/binary artifact, live export or external share is added.

## 3. Core Wasm budget / source-read boundary (owner decision required)

Current reviewed-head core manifest-equivalent artifact at #499 is **5,239,663
bytes / 5116.9 KiB / 3.1 KiB headroom** under the unchanged 5120 KiB budget
(260 core methods). The proposed `analytics_harvest_loss_summary` companion
core method is likely to exceed remaining headroom; existing `list_harvest` is
capped at 100 per page and is not a substitute. This packet does not authorize
a budget increase, extraction/architecture change or assume the method fits.
Before implementation, the owner must select one of:

- attempt a compact core integration snapshot within the remaining 5120 KiB
  budget (implementation must stop and return for a separate decision if the
  measured artifact would exceed budget);
- defer implementation pending a separate owner-approved budget or extraction
  decision; or
- revise/defer this scope packet.

## 4. Proposed tests and rollback/consumer boundary

- Implementation (after this packet is confirmed) should add deterministic
  unit/fixture coverage for canonical scope/payload/source vectors,
  `Verified`/`Published` inclusion and `Draft`/`Submitted`/`Rejected`
  exclusion, strict Gregorian bound validation (including leap-year/invalid
  dates), malformed stored candidate fail-closed behavior, location/date
  filtering, source scan bound metadata,
  visibility/consent gates, reader capability mapping, replay/conflict/
  duplicate/paging/audit/cross-tenant denial and analytics upgrade persistence.
- Legacy inventory/harvest ingestion (`services/ingestion/harvest_manager.py`),
  reports/export (`services/export/reports/operations.py`,
  `services/export/exporter.py`), `loss_rate_pct` calculators,
  dashboards/Metabase/Directus consumers and legacy analytics remain
  reference/legacy under the rollback checkpoint; no aggregation, conversion,
  loss-rate/valuation formula, rounding or report/view mapping is ported and no
  cutover, migration, deletion or dashboard change is included.
- Rollback: revert the implementation commit(s) and keep existing metadata
  records/history under the current retention posture; no automatic TTL,
  legal-hold or artifact deletion is introduced.

## 5. Owner confirmation requested

- [ ] Confirm scope semantics: existing core `Harvest` records only,
  `Verified`/`Published` entries only, required location, optional inclusive
  `harvest_date` bounds, disclosed 512-entry bounded source scan via proposed
  `analytics_harvest_loss_summary`, no inventory aggregation/unit conversion/
  loss-rate/valuation formula/rounding port, and exact fixed fields/reason/evidence/actor exclusions/quantity-null/unit/status rules.
- [ ] Confirm projection kind choice (new `HarvestLossSummary`), 88-byte key
  format `harvest-loss-summary-v1:<scope_digest>`, and **`Private` only** for
  this first slice.
- [ ] Confirm canonical payload/source digest rules, `ReportSnapshot`
  `report_digest = payload_digest`, and `ExportManifest` `Json`/`record_count=1`
  metadata-only boundary.
- [ ] Confirm reader/capability mapping, public allowlist gates, rollback/
  legacy-reference boundary and no binary/R2/live export/retention change.
- [ ] Confirm the core Wasm budget/source-read option in section 3 (attempt
  compact implementation within remaining 5120 KiB headroom with stop-if-over-
  budget vs defer for separate budget/extraction decision vs revise/defer).

## 6. Non-claims

This scope packet selects no legacy ingestion/report/view mapping, aggregation,
conversion, loss-rate/valuation formula, float or rounding behavior,
retention/TTL/legal-hold threshold, binary media, R2/object write, URL fetch,
live export, production monitoring, reporting parity, consumer cutover, legacy
deletion, domain retirement, production or browser acceptance. No
implementation may begin until the checkboxes above are confirmed by the owner
in a focused implementation PR; all existing owner gates remain open.
