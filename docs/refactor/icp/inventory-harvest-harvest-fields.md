# Harvest field parity — IH2 (OD-07/Wave 3)

**Status:** owner-selected bounded IH2 contract recorded and implemented 23 Dec
2026; **the bounded harvest `notes`/`evidence_hashes` fields, Candid/meta/TS
bindings and PocketIC tests are implemented; Phase 9 IH2b loss-value/loss-unit
and separate schema/source metadata was owner-confirmed 27 Dec 2026 and
implemented in core (see below), while Inventory + harvest remains
evidence-collection / owner decision pending for remaining gaps; IH3 is
recorded in [harvest handling record](harvest-handling-record.md).**
This document records the confirmed owner contract and implementation
evidence.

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

## Implementation evidence (23 Dec 2026)

- Core `HarvestInput`/`Harvest` add optional `notes` (max 4096 bytes) and
  `evidence_hashes` (empty allowed; max 32 refs, each 1–120 bytes);
  `record_harvest` validates every bound and preserves optional absence. No new
  service method is added (**230 core methods** unchanged); Candid/meta and
  generated TypeScript bindings are synced.
- PocketIC coverage is in
  `rust/canisters/kokonut-core/tests/inventory_harvest.rs::harvest_ih2_notes_evidence_hashes_validate_replay_isolation_and_upgrade`.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4557.6 KiB**
  (4,666,967 bytes; **562.4 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `e7a0de20887476b9408a4ba4685a27395c6bd7b4583756c460bafc7c1b4bb4e4`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut_core
  --test inventory_harvest` (3 passed), `python3 -m pytest
  tests/test_icp_contract.py tests/test_icp_inventory_unit_mapping.py
  tests/test_icp_retirement_evidence.py tests/test_icp_traceability_crosswalk.py
  tests/test_icp_true_cost_crosswalk.py tests/test_icp_metric_fixtures.py
  tests/test_icp_candidate_check_mapping.py -q` (38 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (230
  core service methods, all three inventory/harvest PocketIC tests passed, 169
  upgrade tests passed (3 ignored)).

## IH2b implementation evidence (27 Dec 2026)

Owner confirmed Phase 9 proposed defaults on 27 Dec 2026:
- Added optional fields on `HarvestInput`/`Harvest`:
  `loss_estimated_value_hundredths: Option<u64>` (exact legacy `NUMERIC(15,2)`
  scale, non-negative, no currency assumption/conversion/rounding/formula),
  `loss_unit: Option<QuantityUnit>` (closed OD-07 unit aliases, no conversion,
  absent `None`), separate `schema_version: Option<String>` max 50 bytes,
  `source_system: Option<String>` max 100 bytes and `source_id: Option<String>`
  max 255 bytes (trimmed non-empty, absent `None`; not encoded into numeric
  `source_version`/generic `source_record`).
- `verified_by` maps to existing `reviewed_by`; server timestamps cover
  verified/updated times; `source_raw` remains legacy reference/deferred.
- Fields are created atomically with the harvest in `record_harvest`,
  participate in receipt replay/conflict and are serde-default-compatible for
  existing stored harvests/receipts. No new service method was added (**233
  core methods** unchanged); Candid/meta and generated TypeScript bindings are
  synced.
- PocketIC coverage extends
  `rust/canisters/kokonut-core/tests/inventory_harvest.rs::harvest_ih2_notes_evidence_hashes_validate_replay_isolation_and_upgrade`
  with value/absence/bound validation and upgrade persistence.
- Local verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut_core
  --test inventory_harvest` (5 passed), contract/retirement fixture checks,
  frontend typecheck + FarmOperationsScreen Vitest (8 passed), tracked-secret
  scan and `git diff --check`; manifest artifact size/hash and 5120 KiB budget
  are measured by ICP foundation CI at the reviewed head.

## Deferred / out of scope

- `source_raw`, arbitrary metadata/media/URL fetching, loss-value/currency
  formula/conversion, reporting/export parity, public projection and legacy
  deletion.

## Non-claims

- This implementation record does not add schema migration, formulas, import,
  public reporting, retention policy, legacy deletion or domain retirement, and
  does not claim production or live integration.
- No loss-value/currency formula/conversion, media handling or lifecycle
  behavior is inferred beyond the recorded owner decisions; IH2b records exact
  optional metadata only.
