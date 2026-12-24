# Harvest field parity — IH2 (OD-07/Wave 3)

**Status:** owner-selected bounded IH2 contract recorded 23 Dec 2026;
**documentation-only scope record — no field, method, Candid/binding, formula or
lifecycle is implemented yet, and Inventory + harvest remains evidence-collection
/ owner decision pending.** This document records the confirmed owner contract
for a separate focused implementation PR.

Source references:
`schemas/postgres/003_operations.sql` (`harvest_event`),
`rust/canisters/kokonut-core/src/lib.rs`,
`rust/canisters/kokonut-core/tests/inventory_harvest.rs`,
`tests/fixtures/icp/inventory_unit_mapping.json`,
`docs/refactor/icp/incremental-scope-inventory-harvest.md`,
`docs/refactor/icp/retirement/inventory-harvest.md`,
`docs/refactor/icp/owner-decision-packet.md`.

## Legacy source facts

Legacy `harvest_event` stores `crop_cycle_id`, `plot_id`, `location_id`,
`harvest_date`, `quantity NUMERIC(12,4)`, `unit VARCHAR(50)`,
`quality_grade`, `destination`, `loss_amount NUMERIC(12,4)`,
`loss_unit VARCHAR(50)`, `loss_reason`, `loss_estimated_value NUMERIC(15,2)`,
`evidence_urls TEXT[]`, `evidence_hashes TEXT[]`, `notes TEXT`,
`status`, `verified_by`, `verified_at`, `schema_version`, `source_system`,
`source_id`, `source_raw JSONB`, timestamps and actor fields.

Core `Harvest` stores stable keys/location/plot/crop cycle/date/quantity/unit/
loss_quantity/loss_reason/quality_grade/destination/evidence_refs/source_record/
source_version/review lifecycle/status and creator/reviewer/timestamps.

## Owner-selected contract (23 Dec 2026)

Owner selected **Option A — notes plus bounded evidence hashes**:

| Field | Core representation | Validation / bounds |
|---|---|---|
| `notes` | `Option<String>` on `HarvestInput`/`Harvest` | optional; trimmed non-empty max 4096 UTF-8 bytes |
| `evidence_hashes` | `Vec<String>` on `HarvestInput`/`Harvest` | optional/empty allowed; max 32 refs, each trimmed 1–120 UTF-8 bytes |

- Both fields are optional and created atomically with the harvest in
  `record_harvest`; fields participate in receipt replay/conflict and persist
  serde-default-compatibly for existing stored harvests/receipts.
- Existing `evidence_refs` maps legacy `evidence_urls`; `evidence_hashes`
  is a separate bounded field (no URL/media fetching, no binary storage).
- `source_system`/`source_id` map to existing `source_record`/`source_version`;
  `verified_by` maps to existing `reviewed_by`; existing `loss_quantity`/
  `unit` mapping follows OD-07 exact aliases (no conversion).

## Deferred / out of scope

- `loss_estimated_value`, separate `loss_unit` when different from harvest
  unit, `schema_version`, `source_raw`, `verified_at`/`updated_by`,
  arbitrary metadata/media/URL fetching, loss-value/currency formulas,
  reporting/export parity, public projection and legacy deletion.

## Non-claims

- This scope record does not implement code, schema, Candid/bindings, formulas,
  import, public reporting, retention policy, legacy deletion or domain
  retirement.
- No loss-value/currency policy, media handling or lifecycle behavior is
  inferred beyond the recorded owner decision.
