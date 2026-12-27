# Inventory item business fields — IH1 (OD-07/Wave 3)

**Status:** owner-selected bounded IH1 contract recorded and implemented 23 Dec
2026; **the bounded item attributes, Candid/meta/TS bindings and PocketIC tests
are implemented; Phase 9 IH1b bounded cost/schema/source metadata was
owner-confirmed 27 Dec 2026 and implemented in core (see below), while
Inventory + harvest remains evidence-collection / owner decision pending for
remaining gaps; IH2 and IH3 are recorded in
[harvest fields](inventory-harvest-harvest-fields.md) and
[harvest handling record](harvest-handling-record.md).** This document records
the confirmed owner contract and implementation evidence.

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

## Implementation evidence (23 Dec 2026)

- Core `InventoryItemInput`/`InventoryItem` add optional `item_type`
  (`InventoryItemType` closed enum Seed/Tool/Equipment/Compost/Biofertilizer/
  Packaging/Other), `supplier` (max 255 bytes), `storage_location` (max 255
  bytes) and `notes` (max 4096 bytes); `create_inventory_item` validates every
  bound and preserves optional absence. No new service method is added (**230
  core methods** unchanged); Candid/meta and generated TypeScript bindings are
  synced.
- PocketIC coverage is in
  `rust/canisters/kokonut-core/tests/inventory_harvest.rs::inventory_ih1_business_attributes_validate_replay_isolation_and_upgrade`.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4554.7 KiB**
  (4,664,013 bytes; **565.3 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `bd1c5f8586b86e1a3b7d717176d190d24f0e9c140684cf15e3e75ab0b0daea79`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut_core
  --test inventory_harvest` (2 passed), `python3 -m pytest
  tests/test_icp_contract.py tests/test_icp_inventory_unit_mapping.py
  tests/test_icp_retirement_evidence.py tests/test_icp_traceability_crosswalk.py
  tests/test_icp_true_cost_crosswalk.py tests/test_icp_metric_fixtures.py
  tests/test_icp_candidate_check_mapping.py -q` (38 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (230
  core service methods, both inventory/harvest PocketIC tests passed, 169
  upgrade tests passed (3 ignored)).

## IH1b implementation evidence (27 Dec 2026)

Owner confirmed the Phase 9 proposed defaults on 27 Dec 2026:
- Added optional fields on `InventoryItemInput`/`InventoryItem`:
  `unit_cost_ten_thousandths: Option<u64>` (exact legacy `NUMERIC(15,4)` scale,
  non-negative, no conversion/rounding/formula), `total_cost_hundredths:
  Option<u64>` (exact legacy `NUMERIC(15,2)` scale), `currency: Option<String>`
  max 10 UTF-8 bytes, `schema_version: Option<String>` max 50 bytes,
  `source_system: Option<String>` max 100 bytes and `source_id: Option<String>`
  max 255 bytes. String fields are trimmed, non-empty and absent `None` (no
  default currency/schema/source invented); separate from numeric
  `source_version` and generic `source_record`.
- Fields are created atomically with the item in `create_inventory_item`,
  participate in receipt replay/conflict and are serde-default-compatible for
  existing stored items/receipts. No new service method was added (**233 core
  methods** unchanged); Candid/meta and generated TypeScript bindings are
  synced.
- PocketIC coverage extends
  `rust/canisters/kokonut-core/tests/inventory_harvest.rs::inventory_ih1_business_attributes_validate_replay_isolation_and_upgrade`
  with value/absence/bound validation and upgrade persistence.
- Local verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut_core
  --test inventory_harvest` (5 passed), contract/retirement fixture checks,
  tracked-secret scan and `git diff --check`; manifest artifact size/hash and
  5120 KiB budget are measured by the ICP foundation CI at the reviewed head
  (no value invented here).

## Deferred / out of scope

- Costing formula, currency conversion/rounding or float money; per-event cost
  history remains legacy reference because cost metadata is item-level only.
- Generic workflow `status` lifecycle, `source_raw` JSON,
  `created_by`/`updated_by` overrides, historical `event_date` override, raw
  metadata, public views, projections, reporting/export parity and legacy
  deletion.

## Non-claims

- This implementation record does not add schema migration, formulas, import,
  public reporting, retention policy, legacy deletion or domain retirement, and
  does not claim production or live integration.
- No currency conversion/formula, lifecycle or reporting behavior is inferred
  beyond the recorded owner decisions; IH1b records exact item-level metadata
  scales only.
