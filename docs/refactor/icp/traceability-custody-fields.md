# Traceability R2 custody fields (OD-14)

**Status:** owner-selected R2 bounded text subset recorded and implemented
17 Dec 2026 (`Custody` optional `transfer_method`, `vehicle_id`, `notes`);
R2b remaining received instant, temperature, GPS, actor name/type, sequence,
source lineage and rejection-reason disposition recorded and implemented 27
Dec 2026 in [R1b/R2b fields](traceability-r1b-r2b-fields.md); Traceability
remains evidence-collection / owner decision pending. R3, R4 and R5 are
implemented 23 Dec 2026 in [R3 quality fields](traceability-quality-fields.md),
[R4 certificate fields](traceability-certificate-fields.md) and
[R5 provenance fields](traceability-provenance-fields.md); R7 reporting/consumer
scope is deferred in [R7 disposition](traceability-secondary-consumer-disposition.md).

## Owner-selected contract

Legacy `chain_of_custody` fields selected for the focused R2 slice:

| Field | Core representation | Validation / bounds |
|---|---|---|
| `transfer_method` | `Option<String>` on `Custody` plus optional argument on `transfer_custody` | optional; trimmed, non-empty, max 100 UTF-8 bytes (legacy `VARCHAR(100)`) |
| `vehicle_id` | `Option<String>` on `Custody` plus optional argument on `transfer_custody` | optional; trimmed, non-empty, max 100 UTF-8 bytes (legacy `VARCHAR(100)`) |
| `notes` | `Option<String>` on `Custody` plus optional argument on `transfer_custody` | optional; trimmed, non-empty, max 4096 UTF-8 bytes (bounded core text; legacy `TEXT` unbounded is not preserved) |

- `transfer_custody` accepts the three optional fields between `reason` and
  `evidence_refs`; fields participate in replay/conflict request canonicalization
  and are persisted serde-default-compatibly on `Custody` for existing stored
  events/receipts.
- No other custody behavior, quantity bound, Principal mapping, append-only
  event envelope, lifecycle/status, or authorization rule changes.

## Deferred / out of scope

- `transfer_date` timestamp conversion, metadata and custody `updated_at`
  remain deferred/reference; custody status lifecycle is implemented separately
  in [R6b status lifecycles](traceability-r6b-status-lifecycles.md).
  `received_date` (as `received_at_ns`), `temperature_at_transfer_c` (scaled),
  `gps_latitude`/`gps_longitude` (as `gps_point`), actor names/types,
  `sequence_num`, `rejection_reason` (existing `reason`) and
  `source_system`/`source_id` are implemented in
  [R1b/R2b fields](traceability-r1b-r2b-fields.md).
- R3 quality, R4 certificate/chain, R5 provenance, R7 secondary
  reference/food-safety tables/views/consumers, reporting/export parity,
  public projection, binary media, chain calls and legacy deletion.
