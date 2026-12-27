# Incremental scope proposal — Traceability (OD-14)

**Status:** proposal for owner decision updated 23 Dec 2026. **Owner selected
R3 bounded quality measurements in [traceability-quality-fields.md](traceability-quality-fields.md),
R4 bounded non-chain certificate metadata in [traceability-certificate-fields.md](traceability-certificate-fields.md),
R5 provenance mapping + location_name in [traceability-provenance-fields.md](traceability-provenance-fields.md),
and deferred R7 reporting/consumer scope in [traceability-secondary-consumer-disposition.md](traceability-secondary-consumer-disposition.md);
R3, R4 and R5 are implemented 23 Dec 2026; Phase 9 R1b/R2b remaining batch and
custody fields recorded owner-confirmed 27 Dec 2026 and implemented in
[traceability R1b/R2b fields](traceability-r1b-r2b-fields.md), and Phase 9 R6b
remaining status lifecycles owner-confirmed and implemented in
[R6b status lifecycles](traceability-r6b-status-lifecycles.md); R7
reporting/consumer scope is deferred pending bounded scope packet, and
Traceability remains evidence-collection / owner decision pending.**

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
| **R3 — Quality measurement fields** | **Owner-selected and implemented 23 Dec 2026:** bounded optional inspector_name/org (250 bytes), `score_scaled` (u64 0..=10,000), five NUMERIC(5,2) fields (`moisture_pct`/`foreign_material`/`appearance_score`/`freshness_score`/`size_uniformity` as i64 -99,999..=99,999), `temperature_c_scaled` (u64 0..=99,999), `defect_count` u32, `defect_notes`/`corrective_action`/`notes` 4096 bytes; `inspection_date` maps to event observed time; status/metadata deferred | Contract and evidence in [traceability-quality-fields.md](traceability-quality-fields.md); `Quality`/`QualityMeasurementsInput`/`record_quality` implemented 23 Dec 2026 | Quality score formulas/thresholds, legacy reference `quality_grade` table, status lifecycle and metadata |
| **R4 — Certificate fields** | **Owner-selected and implemented 23 Dec 2026:** optional `scope` max 100 bytes, `scope_areas` max 32 refs (1–120 bytes), `notes` max 4096 bytes on `Certificate`/`record_certificate`; `document_url` maps to existing `evidence_refs`; `location_id` derived from batch; chain fields/verification actor/timestamp/status/metadata deferred | Contract and evidence in [traceability-certificate-fields.md](traceability-certificate-fields.md); `Certificate`/`record_certificate` implemented 23 Dec 2026 | On-chain verification/transaction metadata, certificate generation documents, media storage, status lifecycle |
| **R5 — Provenance fields** | **Owner-selected and implemented 23 Dec 2026:** mapping `event_type`→`relationship`, `description`→`reason`, `evidence_urls`→`evidence_refs`, actor/event_time→event envelope, `immutable` not stored (append-only); optional `location_name` max 250 bytes on `ProvenanceLink`/`add_provenance_link` implemented | Contract and evidence in [traceability-provenance-fields.md](traceability-provenance-fields.md) | Arbitrary `data` JSON, GPS, actor_name/type, chain metadata, status lifecycle |
| **R6 — Lifecycle/status representation** | **Owner-selected and implemented:** R6 batch lifecycle (`BatchStatus` + `transition_batch_status`) implemented 17 Dec 2026; Phase 9 R6b status lifecycles confirmed 27 Dec 2026 and implemented for custody (`CustodyStatus`/`transition_custody_status`), quality (`QualityStatus`/`transition_quality_status`), certificate (`CertificateStatus`/`transition_certificate_status`) and provenance (`ProvenanceStatus`/`transition_provenance_status`) with closed serde-default enums, owner-only `ManageRegistry`, exact transitions/terminal states, required reason/evidence and append-only typed status events | Contract and evidence in [traceability-batch-lifecycle.md](traceability-batch-lifecycle.md) and [R6b status lifecycles](traceability-r6b-status-lifecycles.md); implementation and PocketIC/unit tests 17 Dec 2026 / 27 Dec 2026 | Automatic expiry, new review/approval gates or reviewer-separation rules, status getters, metadata, notifications/public projection without separate owner decision |
| **R7 — Secondary records and consumers** | **Owner-disposed 23 Dec 2026:** defer R7 reporting/consumer scope under OD-04/OD-14; no new core reference/food-safety schema, view, public projection or consumer cutover; legacy assets retained reference-only; existing role capability mapping retained | Disposition in [traceability-secondary-consumer-disposition.md](traceability-secondary-consumer-disposition.md) | New reference/food-safety schema, public views, certificate generation, chain/shipment consumers, reporting parity |

## Selected implementation slices (owner selection 23 Dec 2026)

R1/R2 are implemented, with R1b/R2b remaining batch/custody fields implemented
27 Dec 2026 in [traceability R1b/R2b fields](traceability-r1b-r2b-fields.md);
R3, R4 and R5 are implemented 23 Dec 2026 in
[traceability-quality-fields.md](traceability-quality-fields.md),
[traceability-certificate-fields.md](traceability-certificate-fields.md) and
[traceability-provenance-fields.md](traceability-provenance-fields.md); R6
batch lifecycle and Phase 9 R6b custody/quality/certificate/provenance status
lifecycles are implemented in
[traceability-batch-lifecycle.md](traceability-batch-lifecycle.md) and
[R6b status lifecycles](traceability-r6b-status-lifecycles.md); R7
reporting/consumer scope is deferred in
[traceability-secondary-consumer-disposition.md](traceability-secondary-consumer-disposition.md).

Owner decisions 23 Dec 2026:

1. R3 bounded quality measurements selected (Option A) and implemented 23 Dec 2026.
2. R4 bounded non-chain certificate metadata selected (Option A) and implemented 23 Dec 2026.
3. R5 provenance mapping + optional location_name selected (Option A) and implemented 23 Dec 2026.
4. R7 reporting/consumer scope deferred; R6 batch lifecycle remains implemented.
5. Phase 9 R1b/R2b fields owner-confirmed 27 Dec 2026 and implemented as a
   separate focused slice; Phase 9 R6b custody/quality/certificate/provenance
   status lifecycles owner-confirmed and implemented from the transition tables
   in [phase-9 slice contracts](phase-9-slice-contracts.md) and
   [R6b status lifecycles](traceability-r6b-status-lifecycles.md).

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
