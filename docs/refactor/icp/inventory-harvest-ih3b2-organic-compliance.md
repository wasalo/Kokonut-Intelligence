# Inventory IH3b-2 organic compliance records (Phase 9)

**Status:** owner-confirmed Phase 9 defaults recorded 27 Dec 2026 in
[remaining-slice contracts](phase-9-slice-contracts.md); bounded IH3b-2 records
implemented in core 27 Dec 2026 after IH3b-1 boundary measurement. Inventory +
harvest remains evidence-collection / owner decision pending; no production/
live/browser/reporting/retirement claim.

## Boundary measurement (required before IH3b-2)

- IH3b-1 CI manifest-equivalent `kokonut_core` artifact (reviewed PR #487 head
  `defea50e`, manifest-build run 52152387382): **5,067,772 bytes / 4949.0 KiB**
  (171.0 KiB headroom under the owner-set 5120 KiB budget).
- IH3b-2 boundary check after trimming fields to the owner-confirmed list:
  local manifest-equivalent artifact **5,227,967 bytes / 5105.4 KiB**
  (14.6 KiB headroom under 5120 KiB); reviewed-head ICP foundation CI
  manifest build **5,226,431 bytes / 5103.9 KiB** (16.1 KiB headroom under
  5120 KiB, run 52160819177). No budget change is requested.
- Because headroom is tight, fields from `055_organic_certification.sql` that
  were not in the confirmed IH3b-2 field list remain deferred/reference.

## Owner-confirmed scope

- Add three bounded core records with stable keys/maps appended at IDs **83–85**
  (`PROHIBITED_SUBSTANCE_RECORDS`, `BUFFER_ZONES`, `ORGANIC_INPUT_AUDITS`),
  owner-only `ManageRegistry` authoring, `ReadRegistry` reads, registered-agent
  rejection, replay/conflict, cursor paging, audit, cross-tenant denial and
  upgrade persistence:
  - `ProhibitedSubstanceRecord`: location/optional validated plot,
    `prohibited_substance_key`, substance name max 200, closed
    `ProhibitedSubstanceCategory` (`SyntheticPesticide`/`SyntheticFertilizer`/
    `GmoSeed`/`SewageSludge`/`IonizingRadiation`/`ProhibitedAdditive`/`Other`),
    optional CAS max 50, required `date_used`, optional exact
    `quantity_hundredths: Option<u64>` (0..=9,999,999,999) + optional closed
    `QuantityUnit` (OD-07 aliases only, no conversion), optional withdrawal
    period days (u32), optional withdrawal end date, closed
    `ProhibitedSubstanceComplianceStatus` (`Cleared`/`Violation`/
    `PendingRemediation`/`UnderReview`), optional notes max 4096, bounded
    evidence refs (max 32 × 120 bytes).
  - `BufferZone`: location/optional validated plot, `buffer_zone_key`, buffer
    name max 200, closed `BufferZoneType` (`PhysicalFence`/`VegetativeBarrier`/
    `UncultivatedStrip`/`WaterBarrier`/`Road`/`Hedgerow`/`Other`), required
    `width_m_hundredths: u64` (1..=999,999), optional
    `length_m_hundredths: Option<u64>` (0..=99,999,999), optional
    `area_m2_hundredths: Option<u64>` (0..=9,999,999,999), closed
    `BufferZoneConditionStatus` (`Adequate`/`NeedsRepair`/`NonCompliant`),
    optional last inspection date, optional notes max 4096, bounded
    `evidence_refs` (legacy `photos_urls` and evidence references map to this
    bounded ref list; max 32 × 120 bytes). No geometry field beyond existing
    `GeoPolygon`; no area/width/length formula.
  - `OrganicInputAudit`: location/optional validated plot, optional
    `crop_cycle_id`, `input_audit_key`, required `application_date`, closed
    `OrganicInputCategory` (`Fertilizer`/`Pesticide`/`Fungicide`/`Herbicide`/
    `SeedTreatment`/`SoilAmendment`/`Mulch`/`Other`), input name max 200, closed
    `OrganicInputSource` (`OnFarm`/`Purchased`/`Traded`), optional
    `organic_certified: Option<bool>` (`None` preserves unset; no default),
    optional supplier name max 200, required `quantity_hundredths: u64`
    (0..=9,999,999,999) + required closed `QuantityUnit` (OD-07 aliases only),
    optional notes max 4096, bounded evidence refs.
- Methods: `create_`/`get_`/`list_` for each record (9 new service methods;
  **258 core methods**). Map keys, input/output/page DTOs, storage keys and
  audit subjects follow the IH3b-1 pattern; duplicate keys return
  `AlreadyExists`, missing/wrong-tenant/location/plot references return
  `NotFound`.
- Deferred/reference: `metadata`, `source_system`, `source_id`, `source_raw`,
  `boundary_geometry`, `adjacent_use`, `establishment_date`,
  `reason_for_use`/`remediation_action`/`remediation_date`,
  `application_method`/`target_pest_or_nutrient`/interval days/`is_prohibited`/
  `prohibition_standard` and supplier certificate URL are not in the
  owner-confirmed IH3b-2 field list and remain deferred/reference; no
  compliance/clearance conclusions, formulas, thresholds, URL fetching,
  media storage, public views or reporting parity are invented.

## Implementation evidence

- `rust/canisters/kokonut-core/src/lib.rs` adds the enums, input/output/page
  records, validation helpers, three storage maps and create/get/list method
  groups. Candid (`kokonut_core.did`), compact metadata
  (`kokonut_core.meta.did`) and generated TypeScript bindings are synced;
  `scripts/normalize-generated-bindings.py` preserves explicit zero values for
  all new optional numeric fields (`quantity_hundredths`, `withdrawal_period_days`,
  `length_m_hundredths`, `area_m2_hundredths`).
- PocketIC coverage is in
  `rust/canisters/kokonut-core/tests/inventory_harvest.rs::inventory_ih3b2_organic_compliance_records_validate_replay_isolation_paging_and_upgrade`
  covering populated/minimal records, optional None/zero/false preservation,
  date/string/ref/width/length/area/quantity bounds, duplicate/replay/conflict,
  missing-plot/owner/member/foreign denial, cursor paging and upgrade
  persistence/replay.
- Crosswalk/incremental-scope/retirement/harvest-handling docs and IH3b-1
  evidence doc updated. Local verification: `cargo fmt --all --check`, `cargo
  clippy --locked -p kokonut_core --tests -- -D warnings`, inventory/harvest
  PocketIC tests, contract/metadata checks, pytest selection, frontend
  typecheck/tests and `git diff --check`. Manifest size/hash and 5120 KiB gate
  are validated by ICP foundation CI at the reviewed head.

## Non-claims

- No `metadata`/`source_raw`, arbitrary geometry/media/URL fetching, clearance
  or compliance formula/conclusion, threshold, public projection,
  reporting/export parity, consumer cutover, legacy deletion, domain
  retirement, production or live integration is added or claimed. OD-02
  browser acceptance and OD-04 retention/reporting gates remain open.
