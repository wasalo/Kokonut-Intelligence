# Incremental scope proposal — Inventory + harvest (G1–G7)

**Status:** proposal for owner decision updated 23 Dec 2026. **Owner selected
IH1 inventory item attributes (implemented 23 Dec 2026), IH2 harvest
notes/evidence hashes (implemented 23 Dec 2026) and IH3 bounded
HarvestHandlingRecord (implemented 23 Dec 2026) with contracts in
[inventory fields](inventory-harvest-inventory-fields.md),
[harvest fields](inventory-harvest-harvest-fields.md) and
[harvest handling record](harvest-handling-record.md); recorded IH4 mapping-only disposition in
[role capability mapping](inventory-harvest-role-capability-mapping.md);
deferred IH5 reporting/consumer scope under OD-04 and kept IH6 Orca browser
gate open under OD-02. The Inventory + harvest domain remains evidence-collection
/ owner decision pending.**

Source basis: [inventory harvest retirement](retirement/inventory-harvest.md),
`tests/fixtures/icp/inventory_unit_mapping.json`,
`tests/fixtures/icp-retirement/adelphi/inventory-harvest.json`,
`schemas/postgres/003_operations.sql`,
`schemas/postgres/013_prd_completion.sql`,
`schemas/postgres/055_organic_certification.sql`,
`schemas/postgres/416_sensor_harvest_cache_invalidation.sql`,
`rust/crates/kokonut-farm/src/lib.rs`,
`rust/canisters/kokonut-core/src/lib.rs`,
`services/workflow_specs/harvest_event.py`,
`services/ingestion/harvest_manager.py`, `services/export/exporter.py`,
`services/export/reports/operations.py`,
`services/metrics/calculators/loss_rate_pct.py`. No dedicated
inventory/harvest crosswalk fixture is present under `tests/fixtures/icp/`;
`inventory_unit_mapping.json` is the only dedicated fixture and covers unit
aliases only.

## Already present in core

- `InventoryItem` (`organization_id`, `item_key`, `name`, `location_id`,
  `unit: QuantityUnit`, `on_hand`, `reserved`, `evidence_refs`,
  `source_record`, `source_version`, `created_by`, `created_at_ns`,
  `updated_at_ns`) and input (`initial_on_hand`, evidence and source fields),
  with create/get/list, reserve, release, consume (reserved/available),
  replenish, loss, reconcile and adjust inventory methods.
- Append-only `InventoryEvent` (`event_key`, `item_key`, `kind`, `amount`,
  `unit`, `actor`, `reason`, `evidence_refs`, `source_record`,
  `source_version`, `corrects_event_key`, `occurred_at_ns`) with closed
  `InventoryEventType` variants (`Created`, `Reserved`, `Released`,
  `ConsumedReserved`, `ConsumedAvailable`, `Replenished`, `Loss`,
  `ReconciliationIncrease`, `ReconciliationDecrease`,
  `ReconciliationNoChange`, `AdjustedIncrease`, `AdjustedDecrease`).
- `Harvest` (`organization_id`, `harvest_key`, `location_id`, `plot_id`,
  `crop_cycle_id`, `harvest_date`, `quantity`, `unit`, `loss_quantity`,
  `loss_reason`, `quality_grade`, `destination`, `evidence_refs`,
  `source_record`, `source_version`, `status`, `created_by`, `submitted_by`,
  `reviewed_by`, `review_reason`, timestamps), `HarvestStatus`
  (`Draft`, `Submitted`, `Verified`, `Rejected`, `Published`) and
  `record_harvest` / `submit_harvest` / `verify_harvest` / `reject_harvest` /
  `publish_harvest` / get / list methods.
- Closed `QuantityUnit` vocabulary (`Kilogram`, `Tonne`, `Bag`, `Bunch`,
  `Liter`, `Gram`, `Unit`) and OD-07 fixture aliases (`kg`, `tonnes`, `bags`,
  `bunches`, `liters`, `grams`, `unit`), with no conversion, unknown unit
  strings rejected for owner review, and `loss_unit` using the same mapping.
- Conservation/no-negative/reservation/loss/reconciliation invariants,
  receipt replay/conflict, bounded paging, cross-tenant denial, audit and
  upgrade persistence tests (`rust/canisters/kokonut-core/tests/inventory_harvest.rs`,
  `rust/crates/kokonut-farm`). The synthetic ImportStore drill covers
  deterministic dry-run/replay, independent approval, rollback/tombstones and
  no-duplicate proof only.

## Current gap status

| Gap | Status | Current evidence / open part |
|---|---|---|
| G1 — legacy inventory item/business fields | partially-decided | IH1 item attributes implemented 23 Dec 2026; IH1b item-level cost metadata (`unit_cost_ten_thousandths`/`total_cost_hundredths`/`currency`) and separate `schema_version`/`source_system`/`source_id` fields implemented 27 Dec 2026 in [inventory fields](inventory-harvest-inventory-fields.md); workflow status, `source_raw`, event-date override, per-event cost history and raw metadata remain legacy reference/owner-deferred. |
| G2 — legacy harvest fields and organic handling | partially-decided | IH2 notes/evidence_hashes implemented 23 Dec 2026; IH2b `loss_estimated_value_hundredths`/optional `loss_unit` and separate `schema_version`/`source_system`/`source_id` implemented 27 Dec 2026 in [harvest fields](inventory-harvest-harvest-fields.md); IH3 `HarvestHandlingRecord` implemented 23 Dec 2026; `source_raw` and unconfirmed `055` fields/formulas remain legacy reference/deferred; IH3b-1 `OrganicCertificationRecord`/`OrganicTransitionPlan`/`OrganicComplianceChecklist`/`OrganicReadinessAssessment` implemented 27 Dec 2026 in [IH3b-1 organic records](inventory-harvest-ih3b1-organic-records.md) and IH3b-2 `ProhibitedSubstanceRecord`/`BufferZone`/`OrganicInputAudit` implemented 27 Dec 2026 in [IH3b-2 organic compliance](inventory-harvest-ih3b2-organic-compliance.md) after boundary measurement. |
| G3 — unit vocabulary and mapping | closed | OD-07 exact aliases only; no conversion or rounding; `tests/fixtures/icp/inventory_unit_mapping.json`. |
| G4 — harvest publication lifecycle | closed | `HarvestStatus::Published`, human `publish_harvest` gate and Draft/Submitted/Verified rejection/terminal guards implemented and tested. |
| G5 — legacy farmer/reviewer roles and location-scoped grants | open, blocking | Core uses owner/member `ReadRegistry`, `ManageRegistry` (authoring) and `ReviewEvidence` (review/publication); legacy workflow roles in `services/workflow_specs/harvest_event.py` (`farmer`, `reviewer`, `system`) and location-scoped operator/mobile/Gateway grants are not mapped/cut over. |
| G6 — reporting/export/dashboard/analytics consumers | open, blocking | Legacy OpenAPI items API, export/report services, `loss_rate_pct` metric, Directus/Metabase dashboards and analytics consumers are not mapped to ICP analytics/export-manifest parity. OD-04 keeps legacy reports/exports/dashboards as reference and mapping docs only. |
| G7 — signed-in Orca browser pass | open, blocking | Rendered `/ops/farm-operations` inventory/harvest states are tested; signed-in Orca workflow capture remains open. |

## Candidate incremental slices

| Slice | Candidate scope | Source facts / owner confirmation needed | Explicitly out of scope |
|---|---|---|---|
| **IH1 — Inventory business fields and event mapping** | Owner selects exact legacy inventory fields to add to core `InventoryItem`/`InventoryEvent` or a bounded companion record: `item_type`, `unit_cost`, `total_cost`, `currency`, `supplier`, `storage_location`, `notes`, `schema_version`, `source_system`/`source_id`, `source_raw` disposition, workflow `status`, `event_date`, `created_by`/`updated_by`; confirm how legacy `inventory_event` rows (`item_name`, `event_type` received/issued/consumed/produced/adjusted/disposed, quantity/unit) map to core item + event kinds | Core has item aggregate plus typed event kinds with reason/evidence/source/correction fields; no costs, currency, supplier, storage, item type, raw source or generic workflow status. Owner must name exact fields, bounded types/enums/list limits, cost/currency scale or rejection rule (no FX conversion), and whether inventory business fields live on item, event or new record | Raw `source_raw` JSONB, free-form metadata, float money, currency conversion, new inventory costing formulas, public views or generated projections |
| **IH2 — Harvest event field parity** | Owner selects exact additions to core `Harvest`: `loss_estimated_value`, `loss_unit` representation (OD-07 says same alias mapping; core currently uses `loss_quantity` plus harvest `unit`), `evidence_hashes`, `notes`, `schema_version`, `source_system`/`source_id`, `verified_by`/`verified_at`/`updated_by` mapping to existing review fields, and disposition of `source_raw`/`evidence_urls` | Core has `evidence_refs`, `loss_quantity`, `loss_reason`, `quality_grade`, `destination`, `source_record`/`source_version`, `submitted_by`/`reviewed_by`/`review_reason`. Owner must name exact fields and bounded representations (including hash/evidence-ref limits and date/time mapping) and confirm whether estimated loss value is selected or deferred | Raw `source_raw` JSONB, arbitrary media/URL fetching, loss-value formulas/currency conversion, new status lifecycle |
| **IH3 — Post-harvest organic handling/compliance** | **Owner-selected and implemented in stages:** IH3 bounded `HarvestHandlingRecord` implemented 23 Dec 2026; Phase 9 IH3b-1 implemented 27 Dec 2026 `OrganicCertificationRecord`, `OrganicTransitionPlan`, `OrganicComplianceChecklist`, `OrganicReadinessAssessment` in [IH3b-1 organic records](inventory-harvest-ih3b1-organic-records.md); after IH3b-1 boundary measurement (4949.0 KiB / 171.0 KiB headroom), IH3b-2 implemented 27 Dec 2026 `ProhibitedSubstanceRecord`, `BufferZone`, `OrganicInputAudit` in [IH3b-2 organic compliance](inventory-harvest-ih3b2-organic-compliance.md) (local 5105.4 KiB / 14.6 KiB headroom; reviewed-head CI manifest 5103.9 KiB / 16.1 KiB headroom) | Legacy `055_organic_certification.sql` tables; owner confirmed IH3b record list/bounds and deferral of metadata/source_raw/unconfirmed score formulas/fields; boundary measurement required after IH3b-1 before IH3b-2 | Free-form JSON metadata/source_raw, unconfirmed 055 fields, geometry beyond existing GeoPolygon, binary/photo media, URL fetching, organic claims/score formulas/thresholds, public projections or reporting parity without separate owner decision |
| **IH4 — Role/location grant and consumer mapping document** | Record a mapping/disposition document for legacy `farmer`/`reviewer`/`system` harvest workflow roles and legacy Gateway/operator/mobile/Directus/OpenAPI route scopes to existing ICP owner/member capabilities; confirm whether any location-scoped grant model is in scope or explicitly deferred; map each consumer's cutover/rollback action and reference status | Core capabilities are organization membership roles; retirement records authoring as `ManageRegistry` and review/publication as `ReviewEvidence`; workflow spec names farmer/reviewer/system states Draft → Submitted → Verified → Published/Rejected. No per-action role templates or location-scoped grants exist in the current policy; owner must confirm exact role/capability mapping and consumer actions | OIDC/grant rewrites, new role templates, location-scoped authorization code, consumer deletion or cutover implementation |
| **IH5 — Reporting/export/analytics boundary** | Record inventory/harvest legacy consumer mapping (OpenAPI `/items/harvest_event`, `services/export/exporter.py`, `services/export/reports/operations.py`, `services/metrics/calculators/loss_rate_pct.py`, `services/analytics/*`, Directus/Metabase dashboards `04_harvest_sales`, `05_loss_rate`, `08_eagle_view_harvest`) against ICP analytics/export-manifest evidence. Under OD-04 mapping docs only, legacy reports/dashboards/exports stay reference unless owner selects a slice | Retirement G6 records no parity mapping; OD-04 disposition records metadata-only mapping, no reporting parity migration, no binary media/R2/object write and no retention/TTL change. Owner must confirm whether any inventory/harvest report or projection is selected and what source digest/lineage evidence would be required | New analytics canister projections, dashboards, report formulas, CSV/binary/PDF/R2 exports, ClickHouse retention changes, public views |
| **IH6 — Signed-in browser acceptance** | Owner either supplies a signed-in Orca browser pass and inventory/harvest workflow capture or explicitly accepts keeping G7 open; no code change | `/ops/farm-operations` renders inventory/events/harvest states and has component tests, but no signed-in Orca capture | Browser screenshot/interaction claims, UI removal or route changes |

## Selected slices and owner decisions (23 Dec 2026)

- **IH1 inventory:** owner selected Option A — bounded optional item attributes
  (`item_type` closed enum Seed/Tool/Equipment/Compost/Biofertilizer/Packaging/
  Other, `supplier` max 255 bytes, `storage_location` max 255 bytes, `notes`
  max 4096 bytes) on `InventoryItem`/`InventoryItemInput`; costs/currency/
  workflow status/schema_version/source_raw/event_date deferred. Contract in
  [inventory fields](inventory-harvest-inventory-fields.md); implemented 23 Dec
  2026.
- **IH2 harvest:** owner selected Option A — optional `notes` max 4096 bytes
  and bounded `evidence_hashes` (max 32 refs, each 1–120 bytes, empty allowed)
  on `Harvest`/`HarvestInput`; loss_estimated_value/loss_unit/schema/raw/actor
  timestamp mapping deferred. Contract in
  [harvest fields](inventory-harvest-harvest-fields.md); implemented 23 Dec
  2026.
- **IH3 organic handling:** owner selected Option A — bounded core
  `HarvestHandlingRecord` on planned storage map 77 with stable
  handling/location/harvest keys, YYYY-MM-DD handling_date, closed handling
  and contamination-risk enums, optional booleans/conditions/lot/notes/evidence
  refs, create/get/list, ManageRegistry/ReadRegistry, agent rejection,
  replay/conflict/audit/paging/tenant isolation; adjacent 055 certification
  workflow tables and metadata/source raw remain deferred. Contract in
  [harvest handling record](harvest-handling-record.md); implemented 23 Dec
  2026.
- **IH4 roles/consumers:** owner confirmed mapping-only disposition in
  [role capability mapping](inventory-harvest-role-capability-mapping.md) —
  farmer authoring→ManageRegistry, reviewer→ReviewEvidence, system terminal
  publication→human publish_harvest gate; no location-scoped grants or
  role-template model in this phase; legacy consumer scopes reference-only.
- **IH5 reporting/consumer:** deferred under OD-04 mapping-docs-only; no new
  report/projection or binary/CSV/R2 export or retention/TTL change.
- **IH6 browser:** signed-in Orca browser gate stays open under OD-02;
  rendered farm-operations coverage retained without browser acceptance claim.

## Historical owner questions (answered 23 Dec 2026)

1. **IH1 fields and bounds:** Which exact legacy `inventory_event` fields are
   in scope first (or defer all)? For selected fields, confirm `item_type` and
   `event_type` representation (closed enum vs bounded string; exact values),
   `unit_cost`/`total_cost`/`currency` representation, scale, rounding or
   rejection rule (is any currency conversion ever allowed?), string/list
   bounds for supplier/storage/notes/evidence, and whether `source_system`/
   `source_id` map to existing `source_record`/`source_version` or need new
   fields. Confirm how an inventory row maps to `InventoryItem` + an
   `InventoryEvent` kind, and confirm `source_raw` is deferred or represented
   as a bounded value (no arbitrary JSON).
2. **IH2 harvest fields and loss mapping:** Which exact legacy harvest fields
   are selected (or deferred): `loss_estimated_value`, `loss_unit`,
   `evidence_hashes`, `notes`, `schema_version`, `source_system`/`source_id`,
   `verified_by`/`verified_at`, `updated_by`, `source_raw`? Confirm how
   `loss_amount`/`loss_unit` map to core `loss_quantity`/`unit` given OD-07,
   whether `loss_estimated_value` needs currency/scale rules or is deferred,
   exact evidence-hash bounds, and how legacy verification identity/time maps
   to core `reviewed_by`/review fields.
3. **IH3 organic scope:** Is post-harvest organic handling in ICP scope for a
   later slice, or explicitly deferred/reference? If in scope, name the exact
   `harvest_handling_record` fields/enums/booleans/source fields, their bounded
   representation, evidence/consent/use-gate rules, lifecycle and human review
   gates, and whether any adjacent `055` organic tables belong here or in a
   separate owner decision. Confirm no `metadata`/JSON or raw source blobs are
   required.
4. **IH4 roles/consumers:** Confirm the mapping of legacy farmer/reviewer/
   system workflow roles and operator/mobile/OpenAPI/Directus roles/scopes to
   existing `ReadRegistry`/`ManageRegistry`/`ReviewEvidence` (or name exact
   differences). Is a per-location grant or role-template model in scope, or
   explicitly deferred? Which consumers cut over later, which remain legacy
   reference, what rollback window applies, and does G7 stay open or get an
   owner browser pass?
5. **IH5 reporting scope:** Under OD-04, confirm inventory/harvest reports,
   dashboards, `loss_rate_pct` and export consumers remain legacy reference
   unless the owner selects a bounded report/projection contract. If selected,
   which exact report/projection and source-digest/lineage evidence is
   required? Confirm no binary/CSV/R2/object artifact or retention/TTL change
   is included.

## Acceptance gates for any approved slice

- One focused PR per concern; any storage-layout or Candid change gets its own
  migration/typed Candid/bindings review and tests, separate from authorization
  changes. Core artifact remains within 4096 KiB with refreshed budget
  evidence.
- Preserve closed `QuantityUnit` and OD-07 exact-alias/no-conversion behavior
  (unknown units reject for owner review), conservation/no-negative/reservation
  invariants, append-only events and compensating corrections, replay/conflict,
  bounded paging, audit, cross-tenant denial, independent human review and
  upgrade persistence.
- No raw JSON/`source_raw`, binary media, URL fetching, float money, currency
  conversion, invented organic/cost formulas, public projection or reporting
  parity; selected fields must have owner-named bounds and exact mappings.
- Update [inventory harvest retirement](retirement/inventory-harvest.md) gap
  statuses/evidence and any dedicated fixture only in the same PR that changes
  the evidence; do not mark the domain retired or delete legacy code/scripts.

## Non-claims

This scope-proposal update records owner selections but implements no code,
schema or Candid change. IH1–IH3 implementation follows separate focused
PR(s); IH4 is mapping-only with no location-scoped grants; IH5 reporting/
consumer parity remains deferred under OD-04; IH6 browser gate remains open
under OD-02. No inventory/harvest legacy deletion, consumer cutover, domain
retirement, reporting parity, browser acceptance or production acceptance is
claimed or approved.
