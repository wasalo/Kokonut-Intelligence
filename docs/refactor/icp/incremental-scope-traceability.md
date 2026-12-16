# Incremental scope proposal — Traceability (OD-14)

**Status:** proposal for owner decision. **No field, lifecycle/status, secondary
record, certificate/chain, consumer or reporting mapping is approved by this
document; no code is implemented here, and the Traceability domain remains
evidence-collection / owner decision pending.**

Source basis: [traceability.md](retirement/traceability.md),
`tests/fixtures/icp/traceability_crosswalk.json`,
`schemas/postgres/143_traceability.sql`, `services/gateway/traceability*.py`,
`services/analytics/traceability.py`, `services/certificates/*`,
`services/export/*`, `services/workflow_specs/traceability_batch.py`,
`rust/crates/kokonut-farm/src/lib.rs`, `rust/canisters/kokonut-core/src/lib.rs`
(batch/traceability methods).

## Already present in core

- `Batch` (`batch_key`, `name`, `location_id`, `plot_id`, `crop_cycle_id`,
  `harvest_key`, `quantity`, closed `QuantityUnit`, `harvest_date`,
  `source_record`, `source_version`, `created_by`, `created_at_ns`) and
  `list_batches`.
- Append-only `TraceabilityEvent` envelope (`event_key`, `batch_key`, `kind`,
  `actor: Principal`, `reason`, `evidence_refs`, `occurred_at_ns`, typed
  `detail`) covering `Custody`, `Quality`, `Certificate`, `Shipment`,
  `ProvenanceLink`; replay/conflict, paging, cross-tenant denial, quantity
  bounds, upgrade persistence tests; no public projection.
- Crosswalk records legacy `produce_batch`, `chain_of_custody`,
  `quality_inspection`, `certification_verify`, `provenance_event`, secondary
  `certification_type`/`quality_grade`/`food_safety_record`, views and
  lifecycle vocabularies.

## Candidate incremental slices

| Slice | Candidate scope | Source facts / owner confirmation needed | Explicitly out of scope |
|---|---|---|---|
| **R1 — Batch provenance metadata** | Owner selects exact legacy `produce_batch` fields to add to core `Batch`: `crop_name`, `variety`, `organic`, `origin_latitude`/`origin_longitude`, `origin_farm_name`, `expiry_date`, `notes`, `metadata`, `updated_at`/`updated_by`, `source_system`/`source_id`; and confirms `batch_number` ↔ `name`, `crop_name`, quantity/unit/date mappings | Core `Batch` has bounded key/name/location/plot/crop-cycle/harvest/quantity/unit/date/source/creator/time fields. Crosswalk flags conflicting `batch_number` vs `crop_name` → `name`, missing origin/GPS/organic/expiry/notes/metadata/update fields, free-form `quantity_unit`, and `source_system`/`source_id` vs `source_record`. Owner must name exact fields, bounded representations (no GPS scale invention), and date/unit mapping | Raw metadata JSON, public provenance view, arbitrary media/URLs |
| **R2 — Custody fields** | Owner selects exact `chain_of_custody` additions to `Custody` detail: `transfer_method`, `vehicle_id`, `received_date`, `temperature_at_transfer_c`, GPS coordinates, `notes`, actor name/type fields, `sequence_num`, source lineage; confirm `from_actor_id`/`to_actor_id` → `Principal`, rejection_reason/notes → bounded `reason`, event envelope timestamp mapping | Core `Custody` has Principal `from`/`to`, optional from_location/to_location, quantity/unit, reason, evidence refs; append-only event envelope has occurred_at_ns/actor. Owner must confirm Principal mapping and whether GPS/temperature/actor-name fields are modeled or deferred | Chain-of-custody status lifecycle, arbitrary note/metadata blobs |
| **R3 — Quality measurement fields** | Owner selects exact `quality_inspection` additions to `Quality` detail: `inspection_date`, inspector name/org, `score`, moisture/foreign-material/temperature, appearance/freshness/size scores, defect count/notes, `corrective_action`, `notes`, `metadata`, evidence URL mapping, status | Core `Quality` has inspection_point, passed, grade, reason, evidence refs. Crosswalk flags score/measurement fields, free-form inspection point vocabulary vs legacy CHECK, status `recorded`/`reviewed`/`escalated`/`closed`, and notes/metadata. Owner must confirm exact numeric fields/scales (no invented rounding) and status disposition | Quality score formulas/thresholds, legacy reference `quality_grade` table |
| **R4 — Certificate fields** | Owner selects exact `certification_verify` additions to `Certificate` detail: `scope`/`scope_areas`, `verified`/`verified_by`/`verified_at`, `location_id`, `notes`, `metadata`, `document_url` mapping to bounded evidence refs, status; decide chain fields explicitly | Core `Certificate` has name, issuing_body, certificate_number, issued_date, expiry_date, evidence_refs, created_by. Legacy `chain_verified`/`onchain_tx_hash`/`onchain_schema_uid` are chain metadata and must not be stored/invented without separate chain gate; status `pending`/`verified`/`expired`/`revoked`/`suspended` has no core representation. Owner must select non-chain fields or defer | On-chain verification/transaction metadata, certificate generation documents, media storage |
| **R5 — Provenance fields** | Owner selects exact `provenance_event` additions to `ProvenanceLink` detail: `event_type` ↔ `relationship` vocabulary, actor name/type, location name, GPS, description ↔ `reason`, evidence refs, immutable flag semantics; confirm `batch_id` subject vs `linked_batch_key` semantic difference | Core `ProvenanceLink` has provenance_key, linked_batch_key, relationship, reason, evidence_refs; event envelope carries actor/occurred_at_ns. Legacy links a subject batch and has arbitrary `data` JSON/status `recorded`/`verified`/`disputed`; owner must confirm mapping fields vs defer | Arbitrary `data` JSON, chain metadata, status lifecycle without separate decision |
| **R6 — Lifecycle/status representation** | Decide whether legacy batch/custody/quality/certificate/provenance statuses/review transitions are represented as append-only typed traceability events/review records, or explicitly deferred as legacy reference | Core traceability events are append-only with no review/status lifecycle. Adding status lifecycles requires owner-confirmed semantics, human gates and tests; do not infer transitions from legacy strings | Approval/verification workflow implementation without owner decision |
| **R7 — Secondary records and consumers** | Decide disposition for `certification_type`, `quality_grade`, `food_safety_record`, legacy views (`v_batch_provenance`, `v_certification_status`, `v_cold_chain_log`), analytics/export/certificate consumers, Gateway route scopes/operator roles and workflow spec transitions | Crosswalk notes no core records/views/public projection and no consumer cutover. Owner must select scope/defer/retirement reference; consumer/route capability mapping separate from code changes | New reference/food-safety schema, public views, certificate generation, chain/shipment consumers, reporting parity |

## Proposed first implementation slice (owner selection required)

Recommended smallest candidate: **R1 with owner-selected batch fields only**
(exact list and bounded types named by owner), while R2–R7 remain proposal-only
or explicitly deferred. If owner prefers lifecycle first, R6 must define exact
status transitions/human gates before any code.

Questions for owner:

1. For R1, name the exact `produce_batch` fields to add (or defer all) and
   confirm `batch_number`/`crop_name` → `name`, quantity/unit, source lineage
   and GPS representation.
2. For R2/R3/R4/R5, name any exact fields you want in a later slice and confirm
   chain metadata and status lifecycles are deferred unless stated otherwise.
3. For R6/R7, confirm explicit deferral or selected lifecycle/consumer scope.

## Acceptance gates for any approved slice

- Focused PR per concern: storage-layout change and Candid/bindings changes get
  their own review/tests; batch/event replay/conflict, paging, bounded strings,
  closed `QuantityUnit`, cross-tenant denial, no public projection and upgrade
  persistence remain; core artifact within 4096 KiB.
- No GPS scale, temperature unit, score/rounding, status lifecycle, chain
  metadata, binary media or public/reporting semantics invented.
- Update traceability crosswalk/evidence gap statuses without marking the
  domain retired or deleting legacy code.

## Non-claims

No status lifecycle, secondary record, certificate/chain metadata, public view,
consumer cutover, reporting parity, domain retirement, legacy deletion, cutover
or production acceptance is claimed or approved by this proposal.
