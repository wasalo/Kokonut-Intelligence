# Phase 9 remaining-slice contract packet (owner confirmation required)

**Status:** owner-confirmed contracts recorded 27 Dec 2026 under the approved
[Phase 9 plan](phase-9-pilot-acceptance-plan.md). The owner confirmed all
proposed defaults in the checkboxes below ("confirm all proposed defaults").
**No code, schema, Candid, bindings, Wasm or fixture behavior is changed by
this document.** Focused implementation PRs follow separately with tests,
Candid/bindings sync and budget evidence; no production/live/browser/legacy
retirement claim.

Source basis: [Inventory + harvest scope](incremental-scope-inventory-harvest.md),
[Traceability scope](incremental-scope-traceability.md),
[True cost scope](incremental-scope-true-cost.md),
[Workflows scope](incremental-scope-workflows-outbox.md),
[owner decision packet](owner-decision-packet.md), schemas
`013_prd_completion.sql`, `055_organic_certification.sql`,
`143_traceability.sql`, `062_true_cost_accounting.sql`, and the current core
types in `rust/canisters/kokonut-core/src/lib.rs`.

## 1. Inventory + harvest — IH1b / IH2b / IH3b

### IH1b — remaining inventory metadata

Legacy `inventory_event` has `unit_cost NUMERIC(15,4)`, `total_cost
NUMERIC(15,2)`, `currency VARCHAR(10)`, workflow `status`, `schema_version`,
`source_system`/`source_id`/`source_raw`, `event_date` and
`created_by`/`updated_by`. Proposed bounded implementation:

| Item | Proposed owner-confirmed contract |
|---|---|
| Cost metadata | Add optional `unit_cost_ten_thousandths: Option<u64>` and `total_cost_hundredths: Option<u64>` + `currency: Option<String>` (trimmed non-empty max 10 UTF-8 bytes; absent remains `None`, no default currency invented) on `InventoryItemInput`/`InventoryItem`; exact non-negative integer scales, no conversion/rounding/formula; item-level metadata only (per-event cost history remains legacy reference unless event-level cost params are separately selected) |
| Workflow status | Proposed default: keep legacy `inventory_event.status` values (`draft`/`submitted`/`verified`/`published`/`rejected`) reference-only/deferred; do not add a generic inventory lifecycle without a separate workflow contract. Alternative: add optional closed status only if owner explicitly selects lifecycle semantics and review gates |
| Schema/source/event mapping | Add optional bounded string lineage fields on `InventoryItemInput`/`InventoryItem`: `schema_version: Option<String>` max 50 UTF-8 bytes, `source_system: Option<String>` max 100 bytes, `source_id: Option<String>` max 255 bytes (trimmed non-empty; absent None). Do **not** encode string columns into numeric `source_version: Option<u32>` or collapse `source_system`/`source_id` into `source_record`; existing `source_record`/`source_version` remain separate. Map `event_date` to existing event `occurred_at_ns` (no historical override); `created_by`/`updated_by` remain server-derived actor/timestamps; `source_raw` stays legacy reference/deferred (no raw JSON) |

### IH2b — remaining harvest metadata

| Item | Proposed owner-confirmed contract |
|---|---|
| Loss value | Add optional `loss_estimated_value_hundredths: Option<u64>` on `HarvestInput`/`Harvest`; exact legacy `NUMERIC(15,2)` scale, non-negative, no currency assumption/conversion/rounding |
| Loss unit | Add optional `loss_unit: Option<QuantityUnit>` on `HarvestInput`/`Harvest`; closed OD-07 unit aliases, no conversion; absent remains `None` (no fallback/default invented; existing `unit` remains harvest unit) |
| Reviewer/source mapping | Map `verified_by` to existing `reviewed_by`; add optional bounded string lineage fields on `HarvestInput`/`Harvest`: `schema_version: Option<String>` max 50 bytes, `source_system: Option<String>` max 100 bytes, `source_id: Option<String>` max 255 bytes (trimmed non-empty; absent None); do not encode into numeric `source_version` or collapse into `source_record`; server timestamps cover verified/updated times; `source_raw` remains legacy reference/deferred |

### IH3b — organic certification tables

`055_organic_certification.sql` contains seven remaining tables beyond the
already implemented `harvest_handling_record`:
`organic_certification_record`, `organic_transition_plan`,
`prohibited_substance_record`, `buffer_zone`, `organic_input_audit`,
`organic_compliance_checklist` and `organic_readiness_assessment`.

Proposed bounded implementation in two measured PR stages (both included in the
Phase 9 queue):
1. **IH3b-1:** bounded core records/methods for
   `OrganicCertificationRecord` (location/standard/certification type/body/dates/
   certificate number/status closed enum/scope notes/evidence refs; bounded
   fields), `OrganicTransitionPlan` (location/optional plot/standard/start/
   expected dates/current and required years closed bounds/status closed enum/
   milestone dates/optional readiness score as exact integer hundredths or
   explicitly deferred formula/notes/evidence refs), `OrganicComplianceChecklist`
   and `OrganicReadinessAssessment` (bounded structured fields; no invented
   score formula or threshold).
2. **IH3b-2:** bounded core records/methods for `ProhibitedSubstanceRecord`
   (substance name/category closed enum/CAS bounded/date/quantity+unit exact
   OD-07/withdrawal days/date/compliance status closed enum/notes/evidence
   refs), `BufferZone` (name/type closed enum/width+length+area exact scaled
   integers or bounded strings; no geometry beyond existing `GeoPolygon` unless
   owner confirms; condition status closed enum/inspection date/notes/evidence
   refs) and `OrganicInputAudit` (location/optional plot/crop cycle/application
   date/input category closed enum/name/source closed enum/organic certified
   bool/supplier/quantity+unit exact OD-07/notes/evidence refs).

Common IH3b constraints:
- JSON arrays (`scope_areas`, `evidence_urls`, `photos_urls`, `barriers`) map
  to bounded `Vec<String>` refs (existing 32-item/120-byte convention where
  applicable); `metadata` and `source_raw` remain legacy reference/deferred.
- No readiness/risk formulas, thresholds, defaults (boolean `None` preserves
  unset unless owner confirms legacy default), compliance conclusions or
  public projections are invented.
- Each record uses stable ID/map registry, owner-only authoring, read capability,
  registered-agent denial, replay/conflict, paging, audit, cross-tenant denial
  and upgrade tests. **Boundary measurement is required after IH3b-1 before
  committing IH3b-2**; 504.1 KiB core headroom may not fit all seven tables.

**Owner confirmation requested:**
- [x] Confirm IH1b item-level cost metadata fields/scales/currency bound and
      workflow-status default (reference/deferred) or select workflow slice.
- [x] Confirm IH2b loss-value scale/name and optional `loss_unit`.
- [x] Confirm IH3b two-stage record list, field bounds/closed enums and
      deferral of metadata/source_raw and unconfirmed score formulas; confirm
      owner-supplied readiness formula if IH3b-1 includes a score.

## 2. Traceability — R1b / R2b / R6b

### R1b — remaining batch provenance metadata

Legacy `produce_batch` remaining fields: `origin_latitude`/`origin_longitude`
`NUMERIC(10,7)`, `origin_farm_name VARCHAR(250)`, `metadata JSONB`,
`updated_at`/`updated_by`, `source_system`/`source_id` (some already mapped to
`source_record`/`source_version`). Proposed:

- Add optional `origin_point: Option<GeoPoint>` (existing microdegree
  `GeoPoint`, decimal-degree parsing through existing geo helper; no float/GIS
  provider calls) on `BatchInput`/`Batch` — or separate
  `origin_latitude_microdegrees`/`origin_longitude_microdegrees` if owner
  prefers explicit column names.
- Add optional `origin_farm_name: Option<String>` max 250 UTF-8 bytes trimmed.
- Add optional `updated_by: Option<Principal>` if owner wants actor attribution
  beyond existing `created_by`/timestamps; otherwise map from lifecycle actor
  and keep reference-only.
- `metadata`/raw JSON remains deferred/reference; add optional `source_system:
  Option<String>` max 100 bytes and `source_id: Option<String>` max 255 bytes on
  `BatchInput`/`Batch` (separate from existing `source_record`/`source_version`;
  no string-to-u32 encoding), or explicitly defer if owner prefers; no
  arbitrary JSON, formulas or GPS scale invention.

### R2b — remaining custody metadata

Legacy `chain_of_custody` remaining fields: `received_date TIMESTAMPTZ`,
`temperature_at_transfer_c NUMERIC(5,2)`, `gps_latitude`/`gps_longitude`
`NUMERIC(10,7)`, `from_actor_name`/`from_actor_type`/`to_actor_name`/`to_actor_type`,
`sequence_num`, source system/id, metadata, status. Proposed optional fields
on `Custody`/`transfer_custody`:

- `received_at_ns: Option<u64>` exact instant preserving the legacy
  `TIMESTAMPTZ` time/offset as UTC nanoseconds (no date-only truncation).
- `temperature_at_transfer_c_scaled: Option<u64>` exact `10^-2` range
  `0..=99,999` consistent with existing quality `temperature_c_scaled`; or
  `Option<i64>` if owner confirms negative temperatures; no unit conversion.
- `gps_point: Option<GeoPoint>` existing microdegree type (or explicit
  scaled coordinates); no float/GPS provider calls.
- Four distinct optional actor-detail fields on `Custody`/`transfer_custody`:
  `from_actor_name: Option<String>` max 250 bytes,
  `from_actor_type: Option<String>` max 100 bytes,
  `to_actor_name: Option<String>` max 250 bytes,
  `to_actor_type: Option<String>` max 100 bytes; `sequence_num: Option<u64>`
  non-negative; add optional `source_system: Option<String>` max 100 bytes and
  `source_id: Option<String>` max 255 bytes on custody detail (not collapsed
  into numeric `source_version`); metadata remains deferred/reference.
- Rejection reason maps to existing `reason`; all new fields optional and
  replay-conflict canonicalized; no other custody behavior changes.

### R6b — remaining traceability status lifecycles

Already implemented: `BatchStatus` + append-only `BatchStatus` event detail.
Remaining legacy statuses:

| Record | Legacy values | Proposed contract |
|---|---|---|
| Custody | `pending`, `in_transit`, `received`, `rejected`, `cancelled` | Optional `status` on custody detail with closed enum and append-only status transition events; owner confirms exact transition table, who may transition (owner/member/reviewer separation) and terminal states |
| Quality | `recorded`, `reviewed`, `escalated`, `closed` | Optional closed status + append-only status events; confirm whether review/escalation requires `ReviewEvidence`, reviewer separation and allowed transitions |
| Certificate | `pending`, `verified`, `expired`, `revoked`, `suspended` | Optional closed status + append-only status events; confirm expiration handling (no automatic time transition without owner rule), revocation/suspension authorization and transitions |
| Provenance | `recorded`, `verified`, `disputed` | Optional closed status + append-only status events; confirm who can verify/dispute and separation rules |

Proposed transition tables for owner confirmation (each transition appends a
typed append-only status event carrying from/to; existing traceability
authoring guard ManageRegistry, owner-only, registered-agent denial, required
reason/evidence bounds, replay/conflict, audit and upgrade persistence; no new
reviewer gate unless explicitly selected; status enums serde-default for
pre-existing records):

| Record | Proposed default | Proposed allowed transitions | Terminal / notes |
|---|---|---|---|
| Custody | Pending | Pending -> InTransit, Cancelled; InTransit -> Received, Rejected, Cancelled | Received, Rejected, Cancelled terminal |
| Quality | Recorded | Recorded -> Reviewed, Escalated, Closed; Reviewed -> Escalated, Closed; Escalated -> Closed | Closed terminal; owner confirm whether Reviewed/Closed require ReviewEvidence and reviewer separation |
| Certificate | Pending | Pending -> Verified, Expired, Revoked, Suspended; Verified -> Expired, Revoked, Suspended; Suspended -> Verified, Expired, Revoked | Expired and Revoked terminal; no automatic time-based expiration |
| Provenance | Recorded | Recorded -> Verified, Disputed; Verified -> Disputed; Disputed -> Verified | No terminal state; owner confirm dispute/verification authority |

Each lifecycle proposes one bounded transition method keyed by the record key
with reason, evidence_refs and idempotency key; owner confirms method names and
whether a single generic transition method is preferred. No status transitions,
review gates or time-based expiration behavior are inferred from legacy
strings; each lifecycle may be a separate focused PR after its owner-confirmed
transition table. Preserve append-only event history and no public projection.

**Owner confirmation requested:**
- [x] R1b: choose `GeoPoint` vs explicit microdegree fields; confirm
      `origin_farm_name` 250 bytes, `updated_by` inclusion, metadata deferral.
- [x] R2b: confirm `received_at_ns` instant preservation, temperature
      representation/sign range, GPS `GeoPoint`, four actor-detail bounds,
      sequence and separate source_system/source_id fields.
- [x] R6b: confirm or revise each status transition table/authorization and
      which lifecycle PRs are included now.

## 3. True cost — T1b remaining ledger metadata

Already implemented: T1 `cost_subcategory`/`affected_population`/
`uncertainty_level`; T2/T3 mappings; T4 CapitalFlow fields; T5 living-wage,
worker-safety, materiality and LCA bounded records; GRI indicator Option B
deferred. Remaining T1b items:

- `updated_by`: proposed optional server-recorded `Option<Principal>` actor on
  `TrueCostEntry` mutations (derived from caller; no arbitrary input override).
- `source_system`/`source_id`: add optional `source_system: Option<String>` max
  100 UTF-8 bytes and `source_id: Option<String>` max 255 bytes on
  `TrueCostEntryInput`/`TrueCostEntry` (separate from existing
  `source_record`/`source_version`; no string-to-u32 encoding), or explicitly
  defer if owner prefers.
- `metadata`/`source_raw`: keep legacy reference/deferred (no raw JSON).
- `observation_date`: existing `period_start_ns`/`period_end_ns` remain the
  canonical period; proposed source-side mapping of legacy DATE to UTC day
  period (`00:00Z` to next `00:00Z`) only if owner confirms; otherwise keep
  legacy observation date reference and require explicit period inputs.
- G2 route/role mapping-only disposition can be completed alongside T1b
  implementation PR; no new per-location grant or OIDC rewrite.

**Owner confirmation requested:**
- [x] Confirm `updated_by` server attribution, separate bounded
      `source_system`/`source_id` fields, raw metadata deferral and
      observation-date-to-period rule (or defer rule).

## 4. Workflows — W1b outbox source lineage

Proposed bounded fields on `OutboxEvent` creation/replay path:

- `source_table: Option<String>` trimmed non-empty max 120 UTF-8 bytes;
- `source_id: Option<String>` trimmed non-empty max 120 UTF-8 bytes.

Both optional, serde-default compatible, preserved on exact replay and included
in request canonicalization/conflict detection; no raw payload, sink tables,
channel/destination keys or delivery semantics change. Existing bounded
`delivered_at_ns` and retry/lease/status rules remain unchanged. W3/W4/W5/W6
stay explicitly deferred (no reopening here). G4 role/consumer mapping-only
disposition can be recorded with the same owner packet.

**Owner confirmation requested:**
- [x] Confirm separate `source_table`/`source_id` fields and 120-byte bounds
      (or choose one `source_record` string); confirm replay/conflict behavior.

## 5. Reporting implementation scope (authorized 26 Dec 2026)

Owner authorized reporting implementation for remaining Forms, Metrics,
Inventory, Traceability, True cost and Workflows reporting/consumer gaps. The
following remain owner-gated and are **not** implied by this authorization:
retention/TTL/legal-hold thresholds, binary media, R2/object writes, URL
fetching, live exports, production monitoring and reporting parity/cutover.

Proposed first reporting scope pattern for each domain (separate scope packet
needed before code):
- Define bounded metadata-only `Projection`/`ReportSnapshot`/`ExportManifest`
  inputs/outputs and source/payload digest computation from existing core
  records; keep analytics canister metadata-only manifest behavior (no file
  generated, no R2 write).
- Define private/partner/public visibility and reader capability mapping;
  public output only through existing verified/published + explicit
  `public_consent` + non-empty `public_summary` allowlist; no private/partner
  public query.
- Define exact report/projection keys, fields, aggregation/scope semantics,
  tests and rollback/consumer cutover. No legacy dashboard/report deletion or
  automatic retention/TTL policy.

Candidate first scope order: True cost statement summary → Metrics summary →
Inventory/harvest summary/loss → Traceability batch/certificate summary →
Forms capital summary → Workflows outbox/provider operational summary. Owner
must confirm exact keys/fields/audience per domain before implementation.

**Owner confirmation requested:**
- [x] Confirm the reporting scope pattern and first domain slice; confirm that
      retention/TTL/legal-hold, binary/R2/object writes, live exports and
      production/reporting cutover remain owner-gated.

## 6. Non-claims

This packet records proposed contracts only. No field, record, method, schema,
Candid/binding, Wasm, fixture, consumer cutover, reporting implementation,
legacy deletion, domain retirement, browser acceptance, production/live effect
or monetary/status/score policy is implemented or approved until the owner
confirms the checkboxes and a focused implementation PR is reviewed and merged.
