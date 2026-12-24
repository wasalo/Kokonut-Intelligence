# Traceability R2 custody fields (OD-14)

**Status:** owner-selected R2 bounded text subset recorded and implemented
17 Dec 2026 (`Custody` optional `transfer_method`, `vehicle_id`, `notes`);
Traceability remains evidence-collection / owner decision pending.
R3 is implemented 23 Dec 2026 in [R3 quality fields](traceability-quality-fields.md);
R4 and R5 are owner-selected with contracts pending implementation in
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

- `sequence_num`, actor names/types, `received_date`, `transfer_date`
  timestamp conversions, GPS latitude/longitude, temperature scale, status
  (`pending`/`in_transit`/`received`/`rejected`/`cancelled`), rejection reason
  mapping, source system/id lineage and metadata.
- R3 quality, R4 certificate/chain, R5 provenance, R7 secondary
  reference/food-safety tables/views/consumers, reporting/export parity,
  public projection, binary media, chain calls and legacy deletion.
