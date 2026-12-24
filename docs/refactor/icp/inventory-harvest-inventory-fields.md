# Inventory item business fields — IH1 (OD-07/Wave 3)

**Status:** owner-selected bounded IH1 contract recorded 23 Dec 2026;
**documentation-only scope record — no field, method, Candid/binding, costing
formula or workflow lifecycle is implemented yet, and Inventory + harvest
remains evidence-collection / owner decision pending.** This document records
the confirmed owner contract for a separate focused implementation PR.

Source references:
`schemas/postgres/013_prd_completion.sql` (`inventory_event`),
`services/gateway/traceability*.py`,
`rust/canisters/kokonut-core/src/lib.rs`,
`rust/canisters/kokonut-core/tests/inventory_harvest.rs`,
`docs/refactor/icp/incremental-scope-inventory-harvest.md`,
`docs/refactor/icp/retirement/inventory-harvest.md`,
`docs/refactor/icp/owner-decision-packet.md`.

## Legacy source facts

Legacy `inventory_event` stores `location_id`, optional `plot_id`/
`crop_cycle_id`, `event_date DATE`, `item_name VARCHAR(255)`,
`item_type VARCHAR(100)` (examples seed/tool/equipment/compost/biofertilizer/
packaging/other), `event_type VARCHAR(100)` (received/issued/consumed/produced/
adjusted/disposed), `quantity NUMERIC(15,4)`, `unit VARCHAR(50)`,
`unit_cost NUMERIC(15,4)`, `total_cost NUMERIC(15,2)`, `currency VARCHAR(10)
DEFAULT 'USD'`, `supplier VARCHAR(255)`, `storage_location VARCHAR(255)`,
`notes TEXT`, `evidence_urls TEXT[]`, `evidence_hashes TEXT[]`,
`status VARCHAR(50)` (draft/submitted/verified/published/rejected),
`schema_version`, `source_system`, `source_id`, `source_raw JSONB`,
`created_at`/`updated_at`, `created_by`/`updated_by`.

Core `InventoryItem` stores `organization_id`, `item_key`, `name`,
`location_id`, closed `QuantityUnit`, `on_hand`, `reserved`,
`evidence_refs`, `source_record`, `source_version`, creator/time fields;
append-only `InventoryEvent` stores typed operations, actor/reason/evidence/
source/correction/time fields.

## Owner-selected contract (23 Dec 2026)

Owner selected **Option A — bounded item attributes only**:

| Field | Core representation | Validation / bounds |
|---|---|---|
| `item_type` | `Option<InventoryItemType>` on `InventoryItemInput`/`InventoryItem` | closed enum `Seed`, `Tool`, `Equipment`, `Compost`, `Biofertilizer`, `Packaging`, `Other`; absent remains `None` |
| `supplier` | `Option<String>` | optional; trimmed non-empty max 255 UTF-8 bytes |
| `storage_location` | `Option<String>` | optional; trimmed non-empty max 255 UTF-8 bytes |
| `notes` | `Option<String>` | optional; trimmed non-empty max 4096 UTF-8 bytes |

- All fields are optional and created atomically with the item in
  `create_inventory_item`; fields participate in receipt replay/conflict and
  persist serde-default-compatibly for existing stored items/receipts.
- Legacy `event_type` values received/issued/consumed/produced/adjusted/
  disposed map source-side to existing typed `InventoryEvent` operations
  (e.g. Replenished/ConsumedAvailable/ConsumedReserved/AdjustedIncrease/
  AdjustedDecrease/Loss); no generic workflow status field is added.
- `source_system`/`source_id` map to existing `source_record`/
  `source_version`; no new event-date override is added (existing event
  occurred time remains).

## Deferred / out of scope

- `unit_cost`, `total_cost`, `currency` and any costing formula/currency
  conversion or float money.
- Generic workflow `status` lifecycle, `schema_version`, `source_raw` JSON,
  `created_by`/`updated_by`, historical `event_date` override, raw metadata,
  public views, projections, reporting/export parity and legacy deletion.

## Non-claims

- This scope record does not implement code, schema, Candid/bindings, formulas,
  import, public reporting, retention policy, legacy deletion or domain
  retirement.
- No cost/currency scale, conversion, lifecycle or reporting behavior is
  inferred beyond the recorded owner decision.
