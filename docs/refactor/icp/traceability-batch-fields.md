# Traceability R1 batch provenance fields (OD-14)

**Status:** owner-selected R1 bounded subset recorded and implemented 17 Dec
2026 (`Batch` optional `crop_name`, `variety`, `organic`, `expiry_date`,
`notes`); Traceability remains evidence-collection / owner decision pending.
R3 is implemented 23 Dec 2026 in [R3 quality fields](traceability-quality-fields.md); R4 and R5 are owner-selected with contracts pending implementation in [R4 certificate fields](traceability-certificate-fields.md) and [R5 provenance fields](traceability-provenance-fields.md); R7 reporting/consumer scope is deferred in [R7 disposition](traceability-secondary-consumer-disposition.md).

## Owner-selected contract

Legacy `produce_batch` fields selected for the focused R1 slice:

| Field | Core representation | Validation / bounds |
|---|---|---|
| `crop_name` | `Option<String>` on `BatchInput` and `Batch` | optional; trimmed, non-empty, max 200 UTF-8 bytes (legacy `VARCHAR(200)`) |
| `variety` | `Option<String>` on `BatchInput` and `Batch` | optional; trimmed, non-empty, max 200 UTF-8 bytes (legacy `VARCHAR(200)`) |
| `organic` | `Option<bool>` on `BatchInput` and `Batch` | optional; `None` preserves unset distinct from `Some(false)`/`Some(true)`; no default invented |
| `expiry_date` | `Option<String>` on `BatchInput` and `Batch` | optional; trimmed non-empty; YYYY-MM-DD length validation consistent with existing core date helper |
| `notes` | `Option<String>` on `BatchInput` and `Batch` | optional; trimmed, non-empty, max 4096 UTF-8 bytes (bounded core text; legacy `TEXT` unbounded is not preserved) |

- All fields are optional and created atomically with the batch in
  `create_batch`; new fields participate in receipt replay/conflict and are
  persisted serde-default-compatibly for existing stored batches/receipts.
- `batch_number` → `name` remains mapped-requires-owner-decision; `crop_name`
  is now its own field rather than a conflicting alternative to `name`.
- No new mutation/lifecycle method, no extra reviewer gate, and no change to
  R6 `BatchStatus` transitions.

## Deferred / out of scope

- `origin_latitude`, `origin_longitude`, `origin_farm_name`, `grade` (quality
  record has grade), `metadata`, `source_system`/`source_id` lineage,
  `updated_at`, `updated_by`.
- Custody R2, quality R3, certificate/chain R4, provenance R5, secondary
  reference/food-safety tables/views/consumers R7, reporting/export parity,
  public projection, binary media, chain calls and legacy deletion.
