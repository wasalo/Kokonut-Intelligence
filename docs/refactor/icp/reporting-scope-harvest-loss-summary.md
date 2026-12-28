# Reporting scope packet — Harvest loss summary (Phase 9)

**Status:** owner-confirmed bounded reporting scope packet (28 Dec 2026) and
implementation evidence in
[Harvest loss summary reporting](harvest-loss-summary-reporting.md). Under the
Phase 9 reporting authorization (26 Dec 2026), **metadata-only** reporting
implementation is authorized after an exact scope packet per domain/concern is
confirmed. Retention/TTL/legal-hold thresholds, binary media, R2/object writes,
URL fetching, live exports, production monitoring, reporting parity and cutover
remain owner-gated.

**Owner confirmation (28 Dec 2026):** the five checkboxes in section 5 were
confirmed as proposed with these explicit selections:

- scope semantics including `Verified`/`Published` only, required location,
  strict Gregorian optional inclusive `harvest_date` bounds and malformed
  stored candidate fail-closed `InvalidInput`, 512-entry bounded single scan via
  new `analytics_harvest_loss_summary`, no inventory aggregation/unit
  conversion/loss-rate/valuation formula/rounding port, and exact fixed
  fields/reason/evidence/actor exclusions/quantity-null/unit/status rules;
- new append-only `ProjectionKind::HarvestLossSummary` (not existing kind),
  key `harvest-loss-summary-v1:<scope_digest>` (88 bytes), **`Private` only**
  for the first slice (Partner/Public deferred);
- canonical payload/source digest rules, `ReportSnapshot` `report_digest =
  payload_digest`, and `ExportManifest` `Json`/`record_count=1` metadata-only
  boundary;
- capability mapping, public allowlist gates, rollback/legacy-reference
  boundary and no binary/R2/live export/retention change;
- core Wasm budget option: attempt compact implementation within the then
  remaining 3.1 KiB headroom, stopping for a separate owner decision if the
  measured artifact would exceed budget. The compact attempt measured
  **5,245,758 bytes / 5122.8 KiB locally (2,878 bytes over 5120 KiB)** and
  stopped; the owner then explicitly approved a new **8192 KiB** core Wasm
  budget on 28 December 2026 per
  [wasm-opt-packaging.md](wasm-opt-packaging.md) and `AGENTS.md`; see section 3.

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

## 3. Core Wasm budget / source-read boundary (owner-confirmed)

At #499 the reviewed-head core manifest-equivalent artifact was **5,239,663
bytes / 5116.9 KiB / 3.1 KiB headroom** under the prior 5120 KiB budget (260
core methods). Existing `list_harvest` is capped at 100 per page and is not a
substitute for the required single 512-entry snapshot. The compact
`analytics_harvest_loss_summary` companion-method attempt measured **5,245,758
bytes / 5122.8 KiB locally (2,878 bytes over the prior 5120 KiB cap)** and
stopped. The owner then explicitly approved a new **8192 KiB** core Wasm budget
on 28 December 2026 (recorded in
[wasm-opt-packaging.md](wasm-opt-packaging.md) and `AGENTS.md`); the measured
artifact has **3069.2 KiB headroom** under the new budget. Only the numeric
contract-check gate and active budget documentation changed; packaging recipe,
`ic-wasm shrink`, metadata compaction, Candid contract and runtime behavior are
unchanged. Reviewed-head CI manifest run `52234615071` measured 5,244,554
bytes / 5121.6 KiB; exact merge commit and run IDs are recorded in the
follow-up docs-only [exact-commit ledger](cutover-and-ledger.md) refresh after
merge.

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

## 5. Owner confirmation requested (confirmed 28 Dec 2026)

- [x] Confirm scope semantics: existing core `Harvest` records only,
  `Verified`/`Published` entries only, required location, optional inclusive
  `harvest_date` bounds with strict Gregorian bound validation and malformed
  stored candidate fail-closed `InvalidInput` handling, disclosed 512-entry
  bounded source scan via `analytics_harvest_loss_summary`, no inventory
  aggregation/unit conversion/loss-rate/valuation formula/rounding port, and
  exact fixed fields/reason/evidence/actor exclusions/quantity-null/unit/status
  rules.
- [x] Confirm projection kind choice (new `HarvestLossSummary`), 88-byte key
  format `harvest-loss-summary-v1:<scope_digest>`, and **`Private` only** for
  this first slice.
- [x] Confirm canonical payload/source digest rules, `ReportSnapshot`
  `report_digest = payload_digest`, and `ExportManifest` `Json`/`record_count=1`
  metadata-only boundary.
- [x] Confirm reader/capability mapping, public allowlist gates, rollback/
  legacy-reference boundary and no binary/R2/live export/retention change.
- [x] Confirm the core Wasm budget/source-read option in section 3: compact
  attempt within remaining 5120 KiB headroom with stop-if-over; after the
  attempt measured 2,878 bytes over, the owner explicitly approved the 8192 KiB
  owner budget update (28 December 2026).

## 6. Non-claims

This scope packet selects no legacy ingestion/report/view mapping, aggregation,
conversion, loss-rate/valuation formula, float or rounding behavior,
retention/TTL/legal-hold threshold, binary media, R2/object write, URL fetch,
live export, production monitoring, reporting parity, consumer cutover, legacy
deletion, domain retirement, production or browser acceptance. No
implementation may begin until the checkboxes above are confirmed by the owner
in a focused implementation PR; all existing owner gates remain open.
