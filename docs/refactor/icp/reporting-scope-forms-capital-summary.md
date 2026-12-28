# Reporting scope packet — Forms capital summary (Phase 9)

**Status:** owner-confirmed bounded reporting scope packet (28 Dec 2026) and
implementation evidence in
[Forms capital summary reporting](forms-capital-summary-reporting.md). Under
the Phase 9 reporting authorization (26 Dec 2026), **metadata-only** reporting
implementation is authorized after an exact scope packet per domain/concern is
confirmed. Retention/TTL/legal-hold thresholds, binary media, R2/object writes,
URL fetching, live exports, production monitoring, reporting parity and cutover
remain owner-gated.

**Owner confirmation (28 Dec 2026):** all five checkboxes in section 5 were
confirmed as proposed: existing `kokonut_forms` valuation records
(`Verified`/`Published` only) plus all existing capacity-assessment,
diversion-observation and capture-risk records at required location; per-family
512-record snapshot via new `forms_analytics_capital_summary`; no legacy
formula/threshold/composite-report/aggregation/unit-conversion/rounding/credit
port; new Private-only `ProjectionKind::FormsCapitalSummary`, 81-byte
`forms-capital-v1:<scope_digest>` key, canonical payload/source digests,
`ReportSnapshot` `report_digest = payload_digest`, `Json`/`record_count=1`
metadata-only export; Forms stable ID 10 + 3 methods, analytics stable ID 7 + 3
methods, core `forms_authorize` registered-agent denial; capability/
public-allowlist/rollback/OD-11 boundaries; implementation within the 8192 KiB
owner-approved budget.

## 1. Proposed source and scope semantics

- Source semantics: existing `kokonut_forms` records only — existing
  `CapitalValuationRecord` records (only `Verified` and `Published` statuses;
  `Draft` and `Rejected` excluded) and existing capacity-assessment, diversion-
  observation and capture-risk records (all records, because those records have
  no lifecycle status). No legacy capital accounting field, status, formula,
  threshold, composite report, divergence/consumption/capture computation,
  valuation formula, aggregation, count, ratio, unit conversion, rounding,
  credit/reward/token/payment or new field is added or ported. Existing exact
  scaled integers, `UsdCents`, `CapitalForm` keys, `ValuationMethod::as_str()`
  spellings, units and periods are emitted unchanged.
- Proposed source method and trust: a new companion `kokonut_forms` snapshot
  `forms_analytics_capital_summary(organization_id, location_id, principal) ->
  Result<Vec<String>, FormsError>` callable only by the configured Analytics
  canister principal, with requester registered-agent denial and current
  `ReadRegistry` authorization re-checked through core `forms_authorize` before
  reading. Existing `forms_list_valuations` / `forms_list_capacity_assessments`
  / `forms_list_diversion_observations` / `forms_list_capture_risks` cap a page
  at 100 via `resolve_page_limit` and cannot provide the required per-family
  one-call snapshot, so they are not reused or changed. The source descriptor
  records `source_method: "forms_analytics_capital_summary"`.
- Proposed trust configuration (append-only wiring; required because Forms
  data lives in a separate canister):
  - `kokonut_forms` appends stable memory ID **10** (`ANALYTICS_CANISTER`,
    default anonymous) and adds controller-only
    `forms_configure_analytics_canister(principal)` (rejects anonymous, sets
    the principal, records Forms audit `forms_analytics_canister_configured`)
    plus controller-only query `forms_analytics_canister()`; existing stable
    IDs 0–9 and data records are unchanged.
  - `kokonut_analytics` appends stable memory ID **7** (`FORMS_CANISTER`,
    default anonymous) and adds controller-only
    `analytics_configure_forms_canister(principal)` (rejects anonymous, sets
    the principal, records analytics audit `analytics_forms_canister_configured`)
    plus controller-only query `analytics_forms_canister()`; existing stable
    IDs 0–6 and data records are unchanged.
  - Core `forms_authorize` gains registered-agent denial (returns `NotFound`
    for a registered agent before role lookup), matching
    `integration_authorize`; existing Forms methods therefore also deny
    registered agents consistently. No other core method, role, membership or
    location rule is changed; core method count stays **261**. The Forms source
    method independently requires its caller to equal the configured analytics
    principal, validates ids, calls `forms_authorize` requiring `ReadRegistry`,
    and performs no write.
- Scope inputs: required `organization_id`, required exact `location_id`. No
  period, form, status or record-key filters are included in the first slice;
  each family is already stored under a location-scoped prefix. All four
  existing families are included in one summary object; no cross-family
  aggregation or joins are computed.
- Bounded source disclosure: the source snapshot scans each family's location
  prefix in stable key order up to the first **512** raw records per family
  (`valuation:{organization_id}:{location_id}:`,
  `assessment:{organization_id}:{location_id}:`,
  `diversion:{organization_id}:{location_id}:`,
  `capture-risk:{organization_id}:{location_id}:`). The report records
  `source_entry_limit: 512`, which applies **independently to each of the four
  families**; it does not claim full-ledger completeness, legacy report parity
  or a new storage/index layout. Changing the scan limit, ordering or filter
  semantics requires a separate owner decision.
- Stored-record integrity: decode errors propagate/fail closed. Because the
  existing colon-delimited map keys are ambiguous when identifiers contain `:`,
  each scanned record's map key is recomputed from its stored identifiers and
  must equal the entry key (otherwise the source method returns `InvalidInput`,
  fail closed, no projection/digest created). Valid records whose stored scope
  differs from the requested scope (e.g. another valid scope sharing an
  ambiguous prefix) are skipped rather than failing the authorized request;
  corrupted key/scope records still fail closed. Valuations with other statuses
  are skipped.
  No implicit creation, repair or migration of Forms records is performed.
- Single-snapshot consistency: one Forms source call builds all four entry
  lists and both digests from one bounded read; analytics must not combine
  paged Forms list calls or mix states. Retries recompute from the same read
  and Forms changes require a new projection attempt. No mixed-state digest is
  permitted.
- Excluded fields: no `organization_id`/`location_id` inside entries (held in
  scope), `description`, `notes`, `evidence_refs`, `source_record`,
  `source_version`, `created_by`, `reviewed_by`, `review_reason`,
  `created_at_ns`, `updated_at_ns`, `reviewed_at_ns`, `forms` counts,
  `status` for capacity/diversion/capture-risk, or raw/binary/artifact data is
  exposed in the payload or source descriptor. Payload includes only the exact
  fields below.

## 2. Proposed metadata-only report contract

### Projection

- Proposed new closed `ProjectionKind::FormsCapitalSummary` appended to the
  analytics enum; no legacy report/view name is claimed as mapped.
- `projection_key` proposal: `forms-capital-v1:<scope_digest>` where
  `scope_digest` is lowercase 64-hex SHA-256 of canonical UTF-8 JSON
  `{"schema":"forms_capital_summary_scope.v1","organization_id":"...","location_id":"..."}`
  (fixed member order, canonical string escaping below). The literal key is
  **81 bytes** (17-byte ASCII prefix + 64 hex), deterministic and within the
  analytics 1–120-byte ID limit. Duplicate key remains `AlreadyExists`; exact
  replay/conflict uses existing analytics idempotency rules.
- Initial visibility proposal: **`Private` only** for this first slice;
  `Partner`/`Public` summary visibility and metadata gates are deferred to a
  separately confirmed slice. Private/partner reads never appear through
  `analytics_public_projection`; no new public projection or reader identity
  is introduced.

### Canonical payload (exactly these fields, fixed order)

```json
{
  "schema": "forms_capital_summary.v1",
  "organization_id": "<string>",
  "location_id": "<string>",
  "source_entry_limit": 512,
  "valuations": [
    {
      "valuation_key": "<string>",
      "form": "<CapitalForm::key()>",
      "period_start_ns": 0,
      "period_end_ns": 0,
      "quantity_scaled": "<signed decimal i64 string>",
      "unit": "<stored unit string>",
      "total_value_cents": "<signed decimal i64 string>",
      "valuation_method": "<ValuationMethod::as_str()>",
      "status": "verified|published"
    }
  ],
  "capacity_assessments": [
    {
      "assessment_key": "<string>",
      "form": "<CapitalForm::key()>",
      "period_start_ns": 0,
      "period_end_ns": 0,
      "stock_scaled": "<signed decimal i64 string>",
      "output_capacity_scaled": "<signed decimal i64 string>",
      "mobilization_pct_scaled": "<signed decimal i64 string or null>"
    }
  ],
  "diversion_observations": [
    {
      "observation_key": "<string>",
      "form": "<CapitalForm::key()>",
      "period_start_ns": 0,
      "period_end_ns": 0,
      "consumption_cents": "<signed decimal i64 string>",
      "reinvestment_cents": "<signed decimal i64 string>",
      "diversion_index_scaled": "<signed decimal i64 string or null>"
    }
  ],
  "capture_risks": [
    {
      "risk_key": "<string>",
      "form": "<CapitalForm::key()>",
      "level": "<stored level string>"
    }
  ]
}
```

- Each array is sorted ascending by its key (`valuation_key`,
  `assessment_key`, `observation_key`, `risk_key`) in UTF-8 byte lexicographic
  order and is `[]` when none are included; object member order is fixed
  exactly as shown. `form` uses the canonical lowercase `CapitalForm::key()`
  (`natural`, `social`, `human`, `financial`, `manufactured`, `intellectual`,
  `cultural`, `spiritual`); `unit` is the existing bounded stored string;
  `valuation_method` uses `ValuationMethod::as_str()` (`market_price`,
  `replacement_cost`, `damage_cost`, `willingness_to_pay`,
  `social_cost_of_carbon`, `benefit_transfer`, `integrated_valuation`,
  `other`); numeric values/periods are JSON numbers or quoted canonical signed
  base-10 strings; nullable scaled fields are JSON `null`.
- Canonical JSON byte rule for all digest inputs (payload, source descriptor,
  scope descriptor): UTF-8 without BOM, no insignificant whitespace or trailing
  newline, fixed member order, JSON strings use minimal escapes (`"` -> `\"`,
  `\` -> `\\`, control U+0000–U+001F -> lowercase `\u00xx`; other Unicode raw
  UTF-8; `/` not escaped), booleans/null/unsigned integers use canonical JSON
  tokens, and signed decimal strings have no leading `+` or leading zeros
  (zero is `"0"`; null is JSON `null`).
- `payload_digest`: lowercase 64-hex SHA-256 of canonical payload UTF-8 bytes.
- `source_digest`: lowercase 64-hex SHA-256 of this exact canonical source
  descriptor JSON object (fixed member order; same sorted entries and fields;
  no excluded fields):

```json
{
  "schema": "forms_capital_summary_source.v1",
  "organization_id": "<string>",
  "location_id": "<string>",
  "source_method": "forms_analytics_capital_summary",
  "source_entry_limit": 512,
  "valuations": [
    {
      "valuation_key": "<string>",
      "form": "<CapitalForm::key()>",
      "period_start_ns": 0,
      "period_end_ns": 0,
      "quantity_scaled": "<signed decimal i64 string>",
      "unit": "<stored unit string>",
      "total_value_cents": "<signed decimal i64 string>",
      "valuation_method": "<ValuationMethod::as_str()>",
      "status": "verified|published"
    }
  ],
  "capacity_assessments": [
    {
      "assessment_key": "<string>",
      "form": "<CapitalForm::key()>",
      "period_start_ns": 0,
      "period_end_ns": 0,
      "stock_scaled": "<signed decimal i64 string>",
      "output_capacity_scaled": "<signed decimal i64 string>",
      "mobilization_pct_scaled": "<signed decimal i64 string or null>"
    }
  ],
  "diversion_observations": [
    {
      "observation_key": "<string>",
      "form": "<CapitalForm::key()>",
      "period_start_ns": 0,
      "period_end_ns": 0,
      "consumption_cents": "<signed decimal i64 string>",
      "reinvestment_cents": "<signed decimal i64 string>",
      "diversion_index_scaled": "<signed decimal i64 string or null>"
    }
  ],
  "capture_risks": [
    {
      "risk_key": "<string>",
      "form": "<CapitalForm::key()>",
      "level": "<stored level string>"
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
- Source method caller check: only the configured Analytics canister; Forms
  re-checks the requester with core `forms_authorize` requiring existing
  `ReadRegistry` access plus registered-agent denial. Existing Forms
  owner/member roles and core capabilities are unchanged.
- Public read: only existing `analytics_public_projection` allowlist after
  published + public + explicit consent + non-empty summary; first slice is
  Private-only so no public summary is enabled. No legacy view, dashboard,
  CSV/PDF/Zip/binary artifact, live export or external share is added.

## 3. Canister contract, source-read and Wasm budget boundary (owner-confirmed)

At #504 reviewed head `829bef12` (ICP foundation manifest run `52241689128`)
the core manifest-equivalent artifact is **5,244,554 bytes / 5121.6 KiB**
(**3070.4 KiB headroom** under the owner-approved 8192 KiB budget, raised from
5120 KiB on 28 December 2026 per
[wasm-opt-packaging.md](wasm-opt-packaging.md) and `AGENTS.md`), with **261
core service methods**; the analytics artifact is **869,792 bytes / 849.4
KiB** (19 methods) and the Forms artifact is **882,094 bytes / 861.4 KiB**
(23 methods). Proposed additions: Forms **23 → 26** methods (analytics
principal configuration/getter and source snapshot), analytics **19 → 22**
methods (Forms principal configuration/getter and creation method), and core
stays **261** methods with only the `forms_authorize` registered-agent-denial
check. This packet does not authorize a budget increase or require new Forms
storage/index layout. The owner confirmed implementation within the current
**8192 KiB** owner-approved budget with a stop-and-return rule if any compiled
manifest-equivalent would exceed budget. Combined Traceability + Forms local
manifest measurement was core **5,278,376 bytes / 5154.7 KiB** (262 methods,
3037.3 KiB headroom), Forms **907,083 bytes / 885.8 KiB** (26 methods) and
analytics **1,023,869 bytes / 999.9 KiB** (23 methods); final reviewed-head CI
manifest evidence is recorded in the [exact-commit ledger](cutover-and-ledger.md).

## 4. Proposed tests and rollback/consumer boundary

- Implementation (after this packet is confirmed) should add deterministic
  unit/fixture coverage for canonical scope/payload/source vectors, all four
  Forms families and canonical eight-form keys, `Verified`/`Published`
  inclusion and `Draft`/`Rejected` exclusion, exact scaled integers/cents and
  null fields, per-family 512-record scan bounds, malformed/mismatched stored
  organization/location fail-closed behavior, caller configuration checks,
  registered-agent denial via `forms_authorize`, controller-only config/audit,
  existing Forms role/member/outsider/cross-tenant denial, replay/conflict/
  duplicate/paging/audit, generic summary-kind creation rejection,
  snapshot/export metadata-only gates and Forms/analytics/core upgrade
  persistence.
- Legacy capital accounting/valuation/analytics/export consumers
  (`schemas/postgres/330_capital_accounting.sql`, `services/capital/*`,
  `services/analytics/advantage_assessment.py`, `systems_thinking.py`,
  `true_cost_accounting.py`, `services/export/reports/strategy.py` key
  `capital_accounting`, `services/abundance/*`, Gateway comprehensive status,
  Directus/Metabase consumers and candidate tests) remain reference/legacy
  under the rollback checkpoint; OD-11 deferrals of legacy fields, statuses,
  formulas, thresholds, composite report and credit ledger are preserved; no
  legacy report/view mapping or consumer cutover is included.
- Rollback: revert the implementation commit(s); appended stable IDs 10 (Forms)
  and 7 (analytics) are additive and existing Forms/analytics records and
  exports remain intact under the current retention posture; no automatic TTL,
  legal-hold or artifact deletion is introduced. G4/OD-04 remain open except
  for this bounded metadata-only projection; no domain retirement is approved.

## 5. Owner confirmation requested (confirmed 28 Dec 2026)

- [x] Confirm scope semantics: existing `kokonut_forms` valuation records
  (`Verified`/`Published` only) plus all existing capacity-assessment,
  diversion-observation and capture-risk records at the required location,
  per-family 512-record bounded snapshot via proposed
  `forms_analytics_capital_summary`, no period/form/status filters, no legacy
  formula/threshold/composite-report/aggregation/unit-conversion/rounding/credit
  port, and exact fixed fields/exclusions/order rules.
- [x] Confirm projection kind choice (new `FormsCapitalSummary`), 81-byte key
  format `forms-capital-v1:<scope_digest>`, and **`Private` only** for this
  first slice.
- [x] Confirm canonical payload/source digest rules, `ReportSnapshot`
  `report_digest = payload_digest`, and `ExportManifest` `Json`/`record_count=1`
  metadata-only boundary.
- [x] Confirm the cross-canister trust/reader additions and capability mapping:
  Forms stable ID 10 + `forms_configure_analytics_canister`/
  `forms_analytics_canister`, analytics stable ID 7 +
  `analytics_configure_forms_canister`/`analytics_forms_canister`, core
  `forms_authorize` registered-agent denial, owner-only ManageGovernance
  creation, private ReadGovernance reads, public allowlist gates unchanged,
  rollback/legacy-reference boundary and no binary/R2/live export/retention
  change.
- [x] Confirm the canister contract/source-read/Wasm budget option in section
  3: implement within the current 8192 KiB owner-approved budget (Forms 23 →
  26, analytics 19 → 22, core 261 methods), stop/return for a separate owner
  decision if measured over budget, and disclose the per-family 512-record
  source scan.

## 6. Non-claims

This scope packet selects no legacy capital accounting/report/view/dashboard
mapping, formula, threshold, composite report, aggregation, float or rounding
behavior, credit/reward/token/payment, retention/TTL/legal-hold threshold,
binary media, R2/object write, URL fetch, live export, production monitoring,
reporting parity, consumer cutover, legacy deletion, domain retirement,
production or browser acceptance. No implementation may begin until the
checkboxes above are confirmed by the owner in a focused implementation PR;
all existing owner gates remain open.
