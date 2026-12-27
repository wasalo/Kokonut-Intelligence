# Traceability R1b / R2b provenance and custody metadata (Phase 9)

**Status:** owner-confirmed Phase 9 defaults recorded 27 Dec 2026 in
[remaining-slice contracts](phase-9-slice-contracts.md); bounded R1b/R2b fields
implemented in core 27 Dec 2026. Traceability remains evidence-collection /
owner decision pending; no production/live/browser/reporting/retirement claim.

## Owner-confirmed scope

### R1b — batch provenance metadata

- Add optional `origin_point: Option<GeoPoint>` on `BatchInput`/`Batch` using
  the existing fixed-point `GeoPoint` type (`x`/`y` at the existing 1e-7 degree
  scale); no floats, rounding, GIS provider calls or new coordinate scale.
- Add optional `origin_farm_name: Option<String>` trimmed non-empty max 250
  UTF-8 bytes.
- Add optional separate `source_system: Option<String>` max 100 UTF-8 bytes and
  `source_id: Option<String>` max 255 UTF-8 bytes on `BatchInput`/`Batch`;
  existing `source_record`/`source_version` remain separate and are neither
  collapsed nor encoded from strings.
- Add optional server-recorded `updated_by: Option<Principal>` on `Batch`: set
  from the caller on `create_batch` and updated on owner
  `transition_batch_status`; pre-existing stored records default `None`; no
  caller input override.
- `metadata` and `updated_at` remain legacy reference/deferred.

### R2b — custody transfer metadata

- Add `CustodyDetailsInput` (bounded optional input record grouped like
  `QualityMeasurementsInput`) and matching optional fields on `Custody`:
  - `received_at_ns: Option<u64>` exact UTC-nanosecond instant preserving the
    legacy `TIMESTAMPTZ` (no date-only truncation);
  - `temperature_at_transfer_c_scaled: Option<u64>` exact `10^-2` °C range
    `0..=99,999` consistent with quality `temperature_c_scaled`; owner-confirmed
    non-negative range, no unit conversion;
  - `gps_point: Option<GeoPoint>` existing fixed-point point, no float/GIS
    provider calls;
  - `from_actor_name` max 250 / `from_actor_type` max 100 /
    `to_actor_name` max 250 / `to_actor_type` max 100 UTF-8 bytes, distinct
    from the Principal `from`/`to` envelope;
  - `sequence_num: Option<u64>` stored metadata without invented ordering
    behavior;
  - separate `source_system` max 100 / `source_id` max 255 UTF-8 bytes.
- Legacy `rejection_reason` maps to existing bounded `Custody.reason`; no
  separate field is added. All new fields are optional, absent `None`, and
  participate in replay/conflict request canonicalization; metadata remains
  legacy reference/deferred.

## Implementation evidence

- `rust/canisters/kokonut-core/src/lib.rs` adds the R1b fields to
  `BatchInput`/`Batch`, `updated_by` server attribution in `create_batch` and
  `transition_batch_status`, and the R2b fields to `Custody` plus
  `CustodyDetailsInput`; `transfer_custody` validates bounds and canonicalizes
  all new fields in its idempotency request digest. New record fields are
  `#[serde(default)]` for existing stored batches/events/receipts.
- No new service method was added (**233 core methods** unchanged); `transfer_custody`
  takes one new optional `CustodyDetailsInput` argument appended after
  `idempotency_key` to preserve existing argument positions and stay within
  Candid tuple limits. Candid (`kokonut_core.did`), compact metadata
  (`kokonut_core.meta.did`) and generated TypeScript bindings are synced;
  `scripts/normalize-generated-bindings.py` preserves explicitly supplied
  zero values for `received_at_ns`, `temperature_at_transfer_c_scaled` and
  `sequence_num`.
- PocketIC coverage in
  `rust/canisters/kokonut-core/tests/traceability.rs::traceability_r1b_r2b_fields_validate_replay_isolation_and_upgrade`
  covers populated and absent fields, pre-existing default compatibility,
  bounds (origin farm name 250/251, source strings 100/255, actor fields
  250/100, temperature 99,999/100,000), zero-valued optional numeric fields,
  replay/conflict for every new field, updated_by on create/transition,
  minimal batch, cross-tenant denial and upgrade persistence/replay; the main
  traceability test also carries populated R2b fields through upgrade replay.
- Local verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut_core
  --test traceability` (5 passed), `python3 scripts/check_icp_contract.py`
  (233 methods), crosswalk/retirement contract pytest, frontend typecheck and
  `FarmOperationsScreen` Vitest, tracked-secret scan and `git diff --check`.
  Manifest artifact size/hash and 5120 KiB budget are measured by ICP
  foundation CI at the reviewed head.
- Crosswalk fixture `tests/fixtures/icp/traceability_crosswalk.json` maps every
  R1b/R2b legacy column to the new core fields and records the owner decisions.

## Deferred / non-claims

- No metadata/source_raw JSON, new GPS scale or float conversion, temperature
  unit conversion or negative range, automatic updated_at, or inferred
  ordering behavior is added.
- R6b remaining custody/quality/certificate/provenance status lifecycles are a
  separate owner-confirmed slice and remain unimplemented; custody `status`
  stays unmapped here.
- No reporting/export parity, public projection, binary media, chain metadata,
  consumer cutover, legacy deletion, domain retirement, production or live
  integration is added or claimed. OD-02 browser acceptance and OD-04
  retention/reporting gates remain open.
