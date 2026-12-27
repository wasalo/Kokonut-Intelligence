# Reporting scope packet — True cost statement summary (Phase 9)

**Status:** proposed bounded reporting scope packet for owner confirmation (not
owner-confirmed yet; no code, Candid, bindings, fixtures or runtime behavior
is changed by this document). Under the Phase 9 reporting authorization (26 Dec
2026), **metadata-only** reporting implementation is authorized after an exact
scope packet per domain/concern is confirmed. Retention/TTL/legal-hold
thresholds, binary media, R2/object writes, URL fetching, live exports,
production monitoring, reporting parity and cutover remain owner-gated.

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
- No raw descriptions, evidence refs, `source_system`/`source_id` or actor
  fields are exposed in the payload; the source digest covers only the fixed
  entry metadata listed below.

## 2. Proposed metadata-only report contract

### Projection

- Suggested new closed `ProjectionKind::TrueCostStatementSummary` appended to
  the analytics enum (owner may instead select reuse of an existing kind such
  as `PrivateReport`); no legacy view/report name is claimed as mapped.
- `projection_key` proposal:
  `truecost-statement:{location_id}:{period_start_ns|all}:{period_end_ns|all}`
  (ASCII, trimmed, max 120 bytes; location id as supplied; bounds decimal u64
  or literal `all`). Duplicate key remains `AlreadyExists`; replay/conflict
  uses existing analytics idempotency rules.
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
- `payload_digest`: lowercase 64-hex SHA-256 of the canonical payload UTF-8
  bytes.
- `source_digest`: lowercase 64-hex SHA-256 of a canonical source descriptor
  listing the included verified/published entry metadata sorted by
  `entry_key`: `entry_key`, `kind`, `amount` (signed cents string),
  `location_id`, `period_start_ns`, `period_end_ns`, and `status` (`verified`/
  `published`), plus the report scope (`schema =
  "true_cost_statement_source.v1"`, `organization_id`, `location_id`, period
  bounds, `source_method = "get_true_cost_statement"`, `source_entry_limit =
  512`). No descriptions/evidence/lineage/actor fields are included.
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

## 4. Owner confirmation requested

- [ ] Confirm the proposed scope fields, location-required rule, bounded
  512-entry source disclosure, seven signed cents fields and no legacy
  formula/rounding/margin port.
- [ ] Confirm projection kind choice (`TrueCostStatementSummary` vs reuse
  existing kind), key format and visibility scope for this first slice
  (`Private` only vs all existing visibility values).
- [ ] Confirm canonical payload/source digest rules, `ReportSnapshot`
  `report_digest = payload_digest`, and `ExportManifest` `Json`/`record_count=1`
  metadata-only boundary.
- [ ] Confirm reader/capability mapping, public allowlist gates, rollback/
  legacy-reference boundary and no binary/R2/live export/retention change.

## 5. Non-claims

This scope packet selects no legacy view/report mapping, formula, float or
rounding behavior, retention/TTL/legal-hold threshold, binary media, R2/object
write, URL fetch, live export, production monitoring, reporting parity,
consumer cutover, legacy deletion, domain retirement, production or browser
acceptance. No implementation may begin until the checkboxes above are confirmed
by the owner in a focused implementation PR; all existing owner gates remain
open.
