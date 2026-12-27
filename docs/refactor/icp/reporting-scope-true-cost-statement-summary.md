# Reporting scope packet — True cost statement summary (Phase 9)

**Status:** owner-confirmed bounded reporting scope packet (27 Dec 2026) and
implementation evidence in
[True cost statement summary reporting](true-cost-statement-summary-reporting.md).
This document selects no legacy view/report/formula mapping. Under the Phase 9
reporting authorization (26 Dec 2026), **metadata-only** reporting
implementation is authorized after an exact scope packet per domain/concern is
confirmed. Retention/TTL/legal-hold thresholds, binary media, R2/object writes,
URL fetching, live exports, production monitoring, reporting parity and cutover
remain owner-gated.

**Owner confirmation (27 Dec 2026):** the four checkboxes in section 4 were
confirmed as proposed with these explicit selections:

- projection kind: new `ProjectionKind::TrueCostStatementSummary` appended to
  the analytics enum;
- key format: `truecost-statement-v1:<scope_digest>` (the literal key is **86
  bytes**: 22-byte ASCII prefix + 64 lowercase hex, correcting this packet's
  earlier 87-byte annotation; within the analytics 1–120-byte ID limit);
- visibility scope for the first slice: **`Private` only**; `Partner`/`Public`
  summary visibility and metadata gates are deferred to a separately confirmed
  slice;
- all other scope, canonical digest, snapshot/export, capability and rollback
  rules below confirmed as proposed.

## 1. Proposed source and scope semantics

- Source method: existing core `get_true_cost_statement(organization_id,
  location_id, period_start_ns, period_end_ns)`; the report summary uses exactly
  its seven returned signed integer cents (`UsdCents`) fields and does not add
  formulas, margins, ratios, floats or rounding (legacy view/analytics
  formulas and round-to-2/1 behavior remain reference-only and are not ported).
- Included entries: existing kernel `is_verified_for_inclusion` semantics, i.e.
  `Verified` and `Published` entries only; `Draft` and `Rejected` excluded;
  location equality filter; period overlap matches the existing core query
  (`entry.period_end_ns >= period_start_ns` and
  `entry.period_start_ns <= period_end_ns` when bounds are supplied).
- Scope inputs for the report: required `organization_id`, required exact
  `location_id` (the report requires location scope even though the core query
  accepts optional location), optional `period_start_ns` and `period_end_ns`
  with `period_start_ns <= period_end_ns`; absent period bounds represent the
  existing unbounded query scope.
- Bounded source disclosure: existing `get_true_cost_statement` scans the
  organization prefix up to 512 ledger entries before filtering by location and
  period. The report records that bound in its metadata and does not claim
  full-ledger completeness, legacy view parity, or a new paging/aggregation
  engine; changing the source scan limit or aggregation semantics requires a
  separate owner decision.
- Single-snapshot consistency: the implementation must compute the payload and
  `source_digest` from the **same single bounded filtered entry snapshot** in
  one read/call (one filtered entry vector used both to build the seven-field
  statement and to serialize the source descriptor). It must not combine
  `get_true_cost_statement` with separate paginated `list_true_cost_entries`
  reads; if ledger state changes, a new projection/snapshot is required and
  retries recompute both digests from the same read. No mixed-state digest is
  permitted.
- No raw descriptions, evidence refs, `source_system`/`source_id` or actor
  fields are exposed in the payload; the source digest covers only the fixed
  entry metadata listed below.

## 2. Proposed metadata-only report contract

### Projection

- Suggested new closed `ProjectionKind::TrueCostStatementSummary` appended to
  the analytics enum (owner may instead select reuse of an existing kind such
  as `PrivateReport`); no legacy view/report name is claimed as mapped.
- `projection_key` proposal (fits analytics 1–120-byte ID limit for any valid
  UTF-8 organization/location ID): derive the scope digest as lowercase 64-hex
  SHA-256 of canonical UTF-8 JSON
  `{"schema":"true_cost_statement_scope.v1","organization_id":"...","location_id":"...","period_start_ns":null,"period_end_ns":null}`
  (fixed field order, JSON string escaping rule below, period bounds as JSON
  numbers or `null`), then use key
  `truecost-statement-v1:<scope_digest>` (22-byte ASCII prefix + 64 hex = 86
  bytes, deterministic and collision-resistant across any input lengths; the
  earlier 23-byte/87-byte annotation is corrected by owner confirmation).
  Duplicate key remains `AlreadyExists`; replay/conflict uses existing
  analytics idempotency rules.
- Initial visibility proposal: `Private` by default for owner/member reporting;
  `Partner`/`Public` remain permitted only under the existing analytics
  metadata gates (public requires `Published` + `Public` + explicit
  `public_consent = true` + non-empty `public_summary`; no private/partner
  public query; no new public projection or external reader identity is
  introduced). Owner must confirm whether the first implementation exposes
  only `Private` or all three existing visibility values.

### Canonical payload (exactly these fields, fixed order)

```json
{
  "schema": "true_cost_statement_summary.v1",
  "organization_id": "<string>",
  "location_id": "<string>",
  "period_start_ns": null,
  "period_end_ns": null,
  "market_cost_cents": "<signed decimal i64 string>",
  "market_revenue_cents": "<signed decimal i64 string>",
  "market_profit_cents": "<signed decimal i64 string>",
  "hidden_costs_cents": "<signed decimal i64 string>",
  "natural_capital_cents": "<signed decimal i64 string>",
  "social_capital_cents": "<signed decimal i64 string>",
  "true_profit_cents": "<signed decimal i64 string>",
  "source_entry_limit": 512
}
```

- All cents values are canonical signed base-10 strings of the `UsdCents` i64
  values (no float/JSON number precision ambiguity); absent period bounds are
  JSON `null`; exact field order is fixed above with no insignificant
  whitespace.
- Canonical JSON byte rule for all digest inputs (payload, source descriptor,
  scope descriptor): UTF-8 without BOM, no insignificant whitespace or trailing
  newline, object member order fixed exactly as shown, JSON strings use minimal
  escapes (`"` -> `\"`, `\` -> `\\`, control U+0000–U+001F -> lowercase
  `\u00xx`; other Unicode is raw UTF-8; `/` is not escaped), booleans/null/
  unsigned integers use their canonical JSON tokens, and signed cents are
  quoted decimal strings without leading `+` or leading zeros (zero is `"0"`).
- `payload_digest`: lowercase 64-hex SHA-256 of the canonical payload UTF-8
  bytes.
- `source_digest`: lowercase 64-hex SHA-256 of this exact canonical source
  descriptor JSON object (fixed member order; entries sorted ascending by
  `entry_key` UTF-8 byte lexicographic order; no descriptions/evidence/lineage/
  actor fields):

```json
{
  "schema": "true_cost_statement_source.v1",
  "organization_id": "<string>",
  "location_id": "<string>",
  "period_start_ns": null,
  "period_end_ns": null,
  "source_method": "get_true_cost_statement",
  "source_entry_limit": 512,
  "entries": [
    {
      "entry_key": "<string>",
      "kind": "market_cost|market_revenue|hidden_cost|natural_capital|social_capital",
      "amount_cents": "<signed decimal i64 string>",
      "location_id": "<string>",
      "period_start_ns": 0,
      "period_end_ns": 0,
      "status": "verified|published"
    }
  ]
}
```
  Each entry uses lowercase `kind` names (`market_cost`, `market_revenue`,
  `hidden_cost`, `natural_capital`, `social_capital`) and `status`
  (`verified`, `published`); `entries` is `[]` when no entries are included;
  entry object member order is fixed as shown.
- `ReportSnapshot`: existing metadata-only `ReportSnapshot` bound to the
  projection/digests; proposed `report_digest = payload_digest`.
- `ExportManifest`: existing metadata-only `ExportManifest` with proposed
  `format = Json`, `content_digest = payload_digest`, `record_count = 1` (one
  summary object); **no artifact/file is generated and no R2/object write or
  export worker is introduced**.

### Visibility / reader capability mapping

- Private read: existing `ReadGovernance` (owner or member); private/partner
  reads are never exposed through `analytics_public_projection`.
- Create snapshot/export/projection metadata: existing `ManageGovernance`
  (owner only); review/publish: existing `ReviewGovernance` with
  creator/reviewer separation.
- Public read: only existing `analytics_public_projection` allowlist after
  published + public + explicit consent + non-empty summary; no legacy view,
  dashboard, CSV/PDF/Zip/binary artifact, live export or external share is
  added.

## 3. Proposed tests and rollback/consumer boundary

- Implementation (after this packet is confirmed) should add deterministic
  unit/fixture coverage for canonical payload/digest vectors, draft/rejected
  exclusion, location and period-overlap filtering, source scan bound
  metadata, visibility/consent gates, reader capability mapping, replay/
  conflict/paging/audit/cross-tenant denial and analytics upgrade persistence.
- Legacy True cost views (`v_true_cost_statement`, hidden/natural/social
  views), `services/analytics/true_cost_accounting.py`, Gateway summary/routes,
  exports/reports, Directus/Metabase dashboards and `/ops/true-cost` remain
  reference/legacy under the rollback checkpoint; no cutover, migration,
  deletion or dashboard change is included.
- Rollback: revert the implementation commit(s) and keep existing metadata
  records/history under the current retention posture; no automatic TTL,
  legal-hold or artifact deletion is introduced.

## 4. Owner confirmation requested (confirmed 27 Dec 2026)

- [x] Confirm the proposed scope fields, location-required rule, bounded
  512-entry source disclosure, seven signed cents fields and no legacy
  formula/rounding/margin port.
- [x] Confirm projection kind choice (`TrueCostStatementSummary` vs reuse
  existing kind), key format and visibility scope for this first slice
  (`Private` only vs all existing visibility values). Owner selected new
  `TrueCostStatementSummary` kind with the scope-digest key and **`Private`
  only** for this first slice.
- [x] Confirm canonical payload/source digest rules, `ReportSnapshot`
  `report_digest = payload_digest`, and `ExportManifest` `Json`/`record_count=1`
  metadata-only boundary.
- [x] Confirm reader/capability mapping, public allowlist gates, rollback/
  legacy-reference boundary and no binary/R2/live export/retention change.

## 5. Non-claims

This scope packet selects no legacy view/report mapping, formula, float or
rounding behavior, retention/TTL/legal-hold threshold, binary media, R2/object
write, URL fetch, live export, production monitoring, reporting parity,
consumer cutover, legacy deletion, domain retirement, production or browser
acceptance. No implementation may begin until the checkboxes above are confirmed
by the owner in a focused implementation PR; all existing owner gates remain
open.
