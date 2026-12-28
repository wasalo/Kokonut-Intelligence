# Reporting scope packet — Metrics verified-values summary (Phase 9)

**Status:** owner-confirmed bounded reporting scope packet (28 Dec 2026) and
implementation evidence in
[Metrics verified-values summary reporting](metric-values-summary-reporting.md).
Under the Phase 9 reporting authorization (26 Dec 2026), **metadata-only**
reporting implementation is authorized after an exact scope packet per
domain/concern is confirmed. Retention/TTL/legal-hold thresholds, binary media,
R2/object writes, URL fetching, live exports, production monitoring, reporting
parity and cutover remain owner-gated.

**Owner confirmation (28 Dec 2026):** the five checkboxes in section 5 were
confirmed as proposed with these explicit selections:

- new append-only `ProjectionKind::VerifiedMetricValuesSummary` (not reuse of
  existing `MetricSummary`), key `metrics-summary-v1:<scope_digest>` (83 bytes),
  **`Private` only** for the first slice (Partner/Public deferred);
- scope semantics including `Verified`-only entries, required location, optional
  period bounds with null metric periods treated as unbounded on that side,
  512-entry bounded single scan, no `metric_key` filter/aggregation/formula/
  rounding port, and exact entry fields/value-null/unit/scale rules;
- canonical payload/source digest rules, `ReportSnapshot` `report_digest =
  payload_digest`, and `ExportManifest` `Json`/`record_count=1` metadata-only
  boundary;
- capability mapping, public allowlist gates, rollback/legacy-reference
  boundary and no binary/R2/live export/retention change;
- core Wasm budget option: attempt compact implementation within the unchanged
  5120 KiB cap, stopping for a separate owner decision if the measured artifact
  would exceed budget. The first compact attempt measured 5,244,977 bytes /
  5122.0 KiB locally (2,097 bytes over); the owner then authorized a bounded
  optimization pass within the unchanged 5120 KiB cap; see section 3.

## 1. Proposed source and scope semantics

- Source semantics: existing core metric values (`MetricValue` records, all 141
  implemented metric keys) with existing closed `MetricValueStatus`; include
  only `Verified` entries (the reviewed status used by the existing
  `get_public_metric_value` gate); `Draft` and `Rejected` entries are excluded.
  No metric formula is recomputed and no new aggregation, margin, ratio,
  average, rounding, display conversion or lossy scaling is added; values use
  the existing kernel-scaled integer `value`, `unit` and `scale`.
- Proposed source method: a new companion core integration snapshot
  `analytics_metric_values_summary(organization_id, location_id,
  period_start_ns, period_end_ns, principal)` callable only by the configured
  `IntegrationDomain::Analytics` canister, with requester registered-agent
  denial and `ReadRegistry` check. It is required because existing
  `list_my_metric_values` caps a page at 100 via `resolve_page_limit` and cannot
  provide the one-call 512-entry snapshot; this packet does not reuse or change
  that paged endpoint. The source descriptor records
  `source_method: "analytics_metric_values_summary"`.
- Scope inputs: required `organization_id`, required exact `location_id`,
  optional `period_start_ns` and `period_end_ns` with
  `period_start_ns <= period_end_ns`; absent requested period bounds represent
  the unbounded filter. For a requested `period_start_ns`, an entry matches when
  its numeric `period_end_ns` is `>= period_start_ns`; an entry with null
  `period_end_ns` is treated as **unbounded on that side and matches**. For a
  requested `period_end_ns`, an entry matches when its numeric `period_start_ns`
  is `<= period_end_ns`; an entry with null `period_start_ns` is treated as
  **unbounded on that side and matches**. An entry with both metric period
  fields null matches any requested bounds. No `metric_key` filter or per-key
  paging/aggregation engine is included in the first slice.
- Bounded source disclosure: the source snapshot scans the organization metric
  value prefix in stable `value_id` order up to **512** raw metric values before
  location, period and `Verified` filtering. The report records
  `source_entry_limit: 512` and does not claim full-ledger completeness,
  legacy report parity or a new storage/index layout. Changing the scan limit,
  ordering or filter semantics requires a separate owner decision.
- Single-snapshot consistency: implementation must build the entry list and
  digests from one single bounded filtered snapshot in one read/call via the
  proposed companion source method. It must not call paged
  `list_my_metric_values` pages or combine pages across calls; retries
  recompute from the same read and ledger/metric changes require a new
  projection attempt. No mixed-state digest is permitted.
- No raw `MetricInput`, source-record refs, `computed_by`/`reviewed_by`/
  `review_reason`/actor fields, `public_summary` or `public_consent` are
  exposed in the payload or source descriptor. `value` is a canonical signed
  base-10 `i64` string, or JSON `null` when the existing core `MetricValue.value`
  is `None`.

## 2. Proposed metadata-only report contract

### Projection

- Proposed new closed `ProjectionKind::VerifiedMetricValuesSummary` appended to
  the analytics enum (owner may instead select reuse of existing
  `ProjectionKind::MetricSummary`); no legacy report/view name is claimed as
  mapped.
- `projection_key` proposal:
  `metrics-summary-v1:<scope_digest>` where `scope_digest` is lowercase 64-hex
  SHA-256 of canonical UTF-8 JSON
  `{"schema":"metrics_summary_scope.v1","organization_id":"...","location_id":"...","period_start_ns":null,"period_end_ns":null}`
  (fixed field order, canonical string escaping below, period bounds as JSON
  numbers or `null`). The literal key is **83 bytes** (19-byte ASCII prefix +
  64 hex), deterministic and within the analytics 1–120-byte ID limit.
  Duplicate key remains `AlreadyExists`; exact replay/conflict uses existing
  analytics idempotency rules.
- Initial visibility proposal: **`Private` only** for this first slice;
  `Partner`/`Public` summary visibility and metadata gates are deferred to a
  separately confirmed slice. Private/partner reads are never exposed through
  `analytics_public_projection`; no new public projection or reader identity
  is introduced.

### Canonical payload (exactly these fields, fixed order)

```json
{
  "schema": "metrics_summary.v1",
  "organization_id": "<string>",
  "location_id": "<string>",
  "period_start_ns": null,
  "period_end_ns": null,
  "source_entry_limit": 512,
  "entries": [
    {
      "value_id": "<string>",
      "metric_key": "<string>",
      "formula_version": 1,
      "value": "<signed decimal i64 string or null>",
      "unit": "<MetricUnit::as_str()>",
      "scale": 2,
      "period_start_ns": null,
      "period_end_ns": null,
      "input_digest": "<64 hex>",
      "status": "verified"
    }
  ]
}
```

- Entries are sorted ascending by `value_id` UTF-8 byte lexicographic order;
  `entries` is `[]` when no entries are included. Object member order is fixed
  exactly as shown. `unit` uses the existing `MetricUnit::as_str()` spelling;
  `scale` is the existing `u8` JSON number; `period_start_ns`/`period_end_ns`
  are JSON numbers or `null`; `input_digest` is the existing core digest.
- Canonical JSON byte rule for all digest inputs (payload, source descriptor,
  scope descriptor): UTF-8 without BOM, no insignificant whitespace or trailing
  newline, fixed member order, JSON strings use minimal escapes (`"` -> `\"`,
  `\` -> `\\`, control U+0000–U+001F -> lowercase `\u00xx`; other Unicode raw
  UTF-8; `/` not escaped), booleans/null/unsigned integers use canonical JSON
  tokens, and signed `value` strings have no leading `+` or leading zeros
  (zero is `"0"`; null is JSON `null`).
- `payload_digest`: lowercase 64-hex SHA-256 of canonical payload UTF-8 bytes.
- `source_digest`: lowercase 64-hex SHA-256 of this exact canonical source
  descriptor JSON object (fixed member order; entries sorted by `value_id`; no
  raw input/source/actor/public-summary fields):

```json
{
  "schema": "metrics_summary_source.v1",
  "organization_id": "<string>",
  "location_id": "<string>",
  "period_start_ns": null,
  "period_end_ns": null,
  "source_method": "analytics_metric_values_summary",
  "source_entry_limit": 512,
  "entries": [
    {
      "value_id": "<string>",
      "metric_key": "<string>",
      "formula_version": 1,
      "value": "<signed decimal i64 string or null>",
      "unit": "<MetricUnit::as_str()>",
      "scale": 2,
      "period_start_ns": null,
      "period_end_ns": null,
      "input_digest": "<64 hex>",
      "status": "verified"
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

Current reviewed-head core manifest-equivalent artifact at #495 is **5,235,170
bytes / 5112.5 KiB / 7.5 KiB headroom** under the unchanged 5120 KiB budget
(259 core methods). Existing `list_my_metric_values` is capped at 100 per page
and is not a substitute for the required single 512-entry snapshot. The first
compact typed-return attempt for
`analytics_metric_values_summary` measured **5,244,977 bytes / 5122.0 KiB
locally (2,097 bytes over 5120 KiB)** and implementation stopped. The owner
then authorized a bounded optimization pass within the unchanged 5120 KiB cap
(no budget increase). Factoring the shared analytics-summary authorization
helper and using a compact internal pipe-delimited fixed-metadata transport
produced a local manifest-equivalent artifact of **5,240,858 bytes / 5118.0
KiB (2.0 KiB headroom; 260 core methods)**; reviewed-head CI manifest evidence
is recorded in the exact-commit ledger after merge. No budget value changed.

## 4. Proposed tests and rollback/consumer boundary

- Implementation (after this packet is confirmed) should add deterministic
  unit/fixture coverage for canonical scope/payload/source vectors, `Verified`
  inclusion and `Draft`/`Rejected` exclusion, location and period-overlap
  filtering, source scan bound metadata, visibility/consent gates, reader
  capability mapping, replay/conflict/duplicate/paging/audit/cross-tenant
  denial and analytics upgrade persistence.
- Legacy Metrics calculators (`services/metrics/calculators/*`), ad hoc
  helpers, reports/export/dashboards/Metabase/Directus consumers and legacy
  analytics remain reference/legacy under the rollback checkpoint; no formula,
  average, ratio, rounding, display conversion or report/view mapping is
  ported; no cutover, migration, deletion or dashboard change is included.
- Rollback: revert the implementation commit(s) and keep existing metadata
  records/history under the current retention posture; no automatic TTL,
  legal-hold or artifact deletion is introduced.

## 5. Owner confirmation requested (confirmed 28 Dec 2026)

- [x] Confirm scope semantics: existing core metric values only via the
  `analytics_metric_values_summary` companion source method, `Verified` entries
  only, required location, optional period-overlap bounds including the
  null-period unbounded rule, disclosed 512-entry bounded source scan, no
  `metric_key` filter/aggregation/formula/rounding port, and the exact entry
  fields/value-null/unit/scale rules.
- [x] Confirm projection kind choice: new `VerifiedMetricValuesSummary` with
  the 83-byte `metrics-summary-v1:<scope_digest>` key and **`Private` only** for
  this first slice.
- [x] Confirm canonical payload/source digest rules, `ReportSnapshot`
  `report_digest = payload_digest`, and `ExportManifest` `Json`/`record_count=1`
  metadata-only boundary.
- [x] Confirm reader/capability mapping, public allowlist gates, rollback/
  legacy-reference boundary and no binary/R2/live export/retention change.
- [x] Confirm the core Wasm budget/source-read option in section 3: attempt
  compact implementation within remaining 5120 KiB headroom with stop-if-over-
  budget; after the first attempt measured 2,097 bytes over, authorize a bounded
  optimization pass within the unchanged 5120 KiB cap.

## 6. Non-claims

This scope packet selects no legacy calculator/report/view mapping, formula,
aggregation, float or rounding behavior, retention/TTL/legal-hold threshold,
binary media, R2/object write, URL fetch, live export, production monitoring,
reporting parity, consumer cutover, legacy deletion, domain retirement,
production or browser acceptance. No implementation may begin until the
checkboxes above are confirmed by the owner in a focused implementation PR; all
existing owner gates remain open.
