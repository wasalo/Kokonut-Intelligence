# Domain retirement evidence: Inventory + harvest

## Status

- Status: evidence-collection
- Owner decision: pending
- Last evidence head: pending

**Owner update (23 Dec 2026, Phase 8 Wave 3):** owner selected IH1
inventory item attributes in
[inventory fields](../inventory-harvest-inventory-fields.md)
(implemented 23 Dec 2026), IH2 harvest notes/evidence hashes in
[harvest fields](../inventory-harvest-harvest-fields.md)
(implemented 23 Dec 2026) and IH3 bounded `HarvestHandlingRecord` in
[harvest handling record](../harvest-handling-record.md) (implemented 23 Dec
2026); recorded IH4 mapping-only disposition in
[role capability mapping](../inventory-harvest-role-capability-mapping.md);
deferred IH5 reporting/consumer scope under OD-04 and kept IH6 signed-in Orca
gate open under OD-02. Inventory + harvest remains evidence-collection / owner
decision pending.

**Owner update (27 Dec 2026, Phase 9 IH3b-1/IH3b-2):** bounded
`OrganicCertificationRecord`, `OrganicTransitionPlan`,
`OrganicComplianceChecklist` and `OrganicReadinessAssessment` core records
implemented per [IH3b-1 organic records](../inventory-harvest-ih3b1-organic-records.md);
after the recorded IH3b-1 boundary measurement (4949.0 KiB / 171.0 KiB
headroom), `ProhibitedSubstanceRecord`, `BufferZone` and `OrganicInputAudit`
implemented per [IH3b-2 organic compliance](../inventory-harvest-ih3b2-organic-compliance.md)
(local manifest-equivalent 5105.4 KiB / 14.6 KiB headroom; reviewed-head
CI manifest 5103.9 KiB / 16.1 KiB headroom); metadata/source_raw, unconfirmed fields, geometry/formulas/
thresholds and reporting remain deferred. Inventory + harvest remains
evidence-collection / owner decision pending.
**Owner update (28 Dec 2026, Phase 9 reporting):** owner confirmed the bounded
Private-only metadata-only Harvest loss summary scope and it was implemented per
[scope packet](../reporting-scope-harvest-loss-summary.md) and
[implementation evidence](../harvest-loss-summary-reporting.md) (Verified/
Published harvest records only, required location, strict Gregorian inclusive
date bounds, 512-entry snapshot, malformed stored candidate fail closed, no
inventory aggregation/conversion/loss-rate/valuation port; 261 core / 19
analytics methods, owner-approved 8192 KiB core budget). Legacy reports/
dashboards/consumers remain reference and G6 remains open; Inventory + harvest
remains evidence-collection / owner decision pending.

## Scope and source lineage

- Domain: Inventory + harvest
- Legacy source: `schemas/postgres/003_operations.sql`
  (`harvest_event`, quantity/loss/evidence/source fields),
  `013_prd_completion.sql` (`inventory_event`),
  `055_organic_certification.sql` (`harvest_handling_record`),
  `416_sensor_harvest_cache_invalidation.sql`,
  `003`/`015`/`359` related harvest and inventory constraints;
  `services/ingestion/harvest_manager.py`,
  `services/workflow_specs/harvest_event.py`,
  `services/export/exporter.py`, `services/export/reports/operations.py`,
  `services/analytics/*`, `services/metrics/calculators/loss_rate_pct.py`,
  `services/mobile/field-collector.html` (`harvest_v1` form),
  `extensions/kokonut-hooks/src/*`, `dashboards/directus/*`,
  `dashboards/metabase/{01_farm_operations,04_harvest_sales,05_loss_rate,08_eagle_view_harvest}.json`,
  `docs/openapi.yaml` `/items/harvest_event`, `docs/workflow-harvest-event.md`,
  `docs/data-dictionary.md`; candidate tests
  `tests/test_harvest_*.py`, `tests/test_operator_mobile_operations_inventory_contract.py`,
  `tests/test_baserow_harvest_sales_mapping.py`,
  `scripts/check-resource-efficiency-disposable.py`, and related metric/export
  tests.
- ICP source: `kokonut_core` stable IDs **48** inventory items, **49** inventory
  events, **50** harvest, **77** harvest handling records;
  `create_inventory_item`, `reserve_inventory`,
  `release_inventory`, `consume_inventory`, `consume_available_inventory`,
  `replenish_inventory`, `record_inventory_loss`, `reconcile_inventory`,
  `adjust_inventory`, `get_inventory_item`, `list_inventory_items`,
  `list_inventory_events`, `record_harvest`, `submit_harvest`,
  `verify_harvest`, `reject_harvest`, `publish_harvest`, `get_harvest`,
  `list_harvest`, `create_harvest_handling_record`,
  `get_harvest_handling_record`, `list_harvest_handling_records`,
  `create_organic_certification_record`, `get_organic_certification_record`,
  `list_organic_certification_records`, `create_organic_transition_plan`,
  `get_organic_transition_plan`, `list_organic_transition_plans`,
  `create_organic_compliance_checklist`, `get_organic_compliance_checklist`,
  `list_organic_compliance_checklists`, `create_organic_readiness_assessment`,
  `get_organic_readiness_assessment`, `list_organic_readiness_assessments`;
  pure `rust/crates/kokonut-farm`; Control Plane
  `/ops/farm-operations` (`FarmOperationsScreen.tsx`,
  `farmOperationsData.ts`); tests
  `rust/canisters/kokonut-core/tests/inventory_harvest.rs` and frontend tests.
- Source lineage: synthetic fixture only
  (`tests/fixtures/icp-retirement/adelphi/inventory-harvest.json`); real legacy
  source version/checksum/row count and unit mapping require separate owner
  input.

## Parity matrix

| Property | Status | Evidence | Gap |
|---|---|---|---|
| Field and record shape | partial | Core `InventoryItem`/`InventoryEvent` and `Harvest` records cover keys, location, unit, on-hand/reserved, append-only events, harvest quantity/loss/quality/destination/evidence/source/status; Phase 9 IH3b-1 adds bounded `OrganicCertificationRecord`/`OrganicTransitionPlan`/`OrganicComplianceChecklist`/`OrganicReadinessAssessment` records with closed enums, bounded refs/dates and optional exact hundredth scores; IH3b-2 adds bounded `ProhibitedSubstanceRecord`/`BufferZone`/`OrganicInputAudit` records after boundary measurement; `inventory_harvest.rs` | G1: IH1/IH1b inventory fields/costs/lineage implemented; workflow status/source_raw/event-date/raw metadata deferred; G2: IH2/IH2b harvest fields, IH3 handling record and IH3b-1/IH3b-2 organic records implemented 23–27 Dec 2026 in linked evidence docs; metadata/source_raw, unconfirmed 055 fields/formulas/thresholds/reporting deferred |
| Conservation, units, reservation, no-negative, loss, reconciliation, allocation | covered | Core closed `QuantityUnit` vocabulary (no implicit conversion), conservation/reservation checks, loss/reconciliation/adjustment methods, append-only event history with compensating corrections; tests cover over-reserve, no-negative, overflow, reconciliation and loss; owner-approved exact alias mapping in `tests/fixtures/icp/inventory_unit_mapping.json` | — |
| Lifecycle transitions | covered | Core inventory append-only events + adjustments; harvest Draft → Submitted → Verified → Published or Rejected, plus Draft/Submitted/Verified → Rejected, with independent human review; `inventory_harvest.rs` covers replay/conflict, draft and post-publication terminal rejection, self-review denial, publication, upgrade persistence | — |
| Permissions and human gates | partial | Core authoring/harvest recording uses ManageRegistry (owner); harvest review/publication uses ReviewEvidence (owner/member); registered agents rejected; tests cover independent verification, publication and self-review denial | G5: IH4 mapping-only disposition recorded 23 Dec 2026 in [role capability mapping](../inventory-harvest-role-capability-mapping.md) (farmer→ManageRegistry, reviewer→ReviewEvidence, system→human publish; location-scoped grants deferred); consumer cutover remains open |
| Evidence and consent | partial | Core bounds `evidence_refs`, source record/version, harvest evidence and IH3b-1 bounded refs; tests cover evidence refs | G2: IH2 bounded `evidence_hashes`, IH3 bounded `evidence_refs` and IH3b-1 bounded refs implemented; legacy source raw, IH3b-2 organic tables, public views and consent/use-gate semantics remain deferred |
| Replay, idempotency, conflict | covered | Core create/transition/event correction receipt replay/conflict tests; synthetic import drill covers deterministic dry-run replay and changed-payload replay-key change | — |
| Paging and bounded queries | covered | Inventory items, inventory events, and harvest cursor/limit tests cover bounded paging and unique traversal | — |
| Audit and cross-tenant denial | covered | Core audit/event history and cross-tenant/outsider denial paired with positive owner/member reads in `inventory_harvest.rs` | — |
| Source lineage and reporting/export | partial | Core source record/version fields; synthetic import fixture/drill; `loss_rate_pct` is one implemented metric; Phase 9 owner-confirmed Private-only metadata-only Harvest loss summary reporting slice implemented ([evidence](../harvest-loss-summary-reporting.md)) | G6: IH5 legacy reporting/export/dashboard/analytics consumer parity remains open; bounded Harvest loss summary does not port inventory aggregation/conversion/loss-rate/valuation formulas or dashboards; no reporting parity/cutover claimed |
| Upgrade, recovery, and budget | covered | `inventory_harvest.rs` upgrade persistence including IH1 item attributes, IH2 harvest fields, IH3 handling records and IH3b-1/IH3b-2 organic records; owner-approved 8192 KiB core budget; reviewed-head CI manifest at #517 (`6149f152`, run `52468058346`) core 5,270,612 bytes / 5147.1 KiB (3044.9 KiB headroom; 264 methods), Forms 906,437 / 885.2 KiB (26), provider 779,982 / 761.7 KiB (15), analytics 1,145,815 / 1119.0 KiB (28); production restore/canary remain owner-gated | — |
| Browser/user workflow | partial | `/ops/farm-operations` renders inventory, inventory event history, and harvest; `FarmOperationsScreen.test.tsx` covers rendered states | G7: signed-in Orca browser pass and harvest/inventory workflow capture remain open |

## Consumer inventory

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Control Plane `/ops/farm-operations` (`FarmOperationsScreen.tsx`, `farmOperationsData.ts`) | `kokonut_core` inventory/harvest methods | Same ICP route | retain as reference | Legacy candidate remains available for comparison |
| OpenAPI generic items API (`docs/openapi.yaml` `/items/harvest_event`) | PostgreSQL `harvest_event` records | `kokonut_core` harvest methods | migrate | Keep legacy items API until owner cutover/redirect |
| Field Collector mobile form (`services/mobile/field-collector.html` `harvest_v1`) | Gateway/offline collection and `harvest_event` | `/field/capture` queue/receipts and import reconciliation | owner decision | Retain form and offline path until Field Collector cutover is owner-approved |
| Harvest workflow spec (`services/workflow_specs/harvest_event.py`) | Legacy worker lifecycle states | Core harvest lifecycle + durable workflow/outbox | migrate | Retain worker spec until workflow/outbox cutover is owner-approved |
| Harvest ingestion manager (`services/ingestion/harvest_manager.py`) | External harvest ingestion adapter | Source-agnostic `kokonut_import` plan/dry-run/reconcile | owner decision | Retain ingestion service until owner import decision |
| Directus hooks (`extensions/kokonut-hooks/src/*`) | Directus harvest/inventory hooks/workflow | Core write methods, audit, validation | owner decision | Directus optional compatibility; retain reference |
| Directus dashboards (`dashboards/directus/*`) | Directus harvest/inventory views | `/ops/farm-operations` and analytics projections | owner decision | Retain reference while Directus profile exists |
| Metabase dashboards (`dashboards/metabase/04_harvest_sales.json`, `05_loss_rate.json`, `08_eagle_view_harvest.json`) | PostgreSQL harvest/inventory joins and loss calculations | `/ops/analytics` projections/export manifests | owner decision | Retain dashboards as reference until reporting parity |
| Export/report services (`services/export/exporter.py`, `services/export/reports/operations.py`) | CSV/report exports of harvest/inventory | ICP import dry-run/reconciliation and analytics export manifests | migrate | Keep legacy export path until G6 closes |
| Analytics/metrics consumers (`services/analytics/*`, `services/metrics/calculators/loss_rate_pct.py`) | PostgreSQL harvest/inventory reads and metric calculators | Core metrics and `kokonut_analytics` projections | migrate | Preserve legacy reads until owner reporting/metric parity |
| Candidate tests/scripts (`tests/test_harvest_*.py`, `tests/test_operator_mobile_operations_inventory_contract.py`, `scripts/check-resource-efficiency-disposable.py`) | PostgreSQL/Gateway/Metabase candidate acceptance | Rust/PocketIC `inventory_harvest.rs` and synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

## Synthetic Adelphi import evidence

- Fixture path: `tests/fixtures/icp-retirement/adelphi/inventory-harvest.json`
- Synthetic source id: `synthetic-adelphi-inventory-harvest`
- Synthetic source version: `1`
- Synthetic checksum: `a8bd9c8bbc0e607aaaed311f10e15281468fb11086a76c4372390c3e9b7ccd15`
- Row count: `2`
- Dry-run: `2 accepted, 0 rejected, 0 conflicts; deterministic replay equal`
- Rejects/conflicts: `missing mapping: 1 rejected / 1 accepted; existing target: 1 conflict / 1 accepted; apply-time target conflict rejected atomically`
- Independent approval: `requester self-approval rejected; independent synthetic-reviewer approval accepted`
- Apply/reconciliation: `2 applied; reconciles=true; duplicate plan apply rejected`
- Rollback/tombstone: `original reviewer rollback: 2 rolled back, 2 tombstones; requester and double rollback rejected`
- Replay/conflict: `changed payload under the same plan key changes replay key; baseline replay deterministic; core receipt replay/conflict tests cover canister idempotency`
- No-duplicate proof: `ImportStore duplicate plan apply and apply-time target conflict rejected; no partial records or execution`

## Rollback proof

Disposable synthetic drill proves approved apply, target conflict rejection,
requester rollback refusal, independent reviewer rollback with two tombstones,
and double-rollback refusal using `ImportStore`. Core inventory/event/harvest
tests prove compensating corrections and upgrade persistence. This is not
production rollback evidence; owner backup/restore and rollback window remain
prerequisites for cutover.

## Gap register

| Gap | Blocking | Status | Link or owner decision |
|---|---|---|---|
| G1: Legacy inventory item/business fields (item type, costs/currency, supplier, storage, notes, source raw, schema/workflow status) not mapped to core inventory records | yes | partially-decided | IH1 item_type/supplier/storage_location/notes implemented 23 Dec 2026; IH1b item-level cost metadata (`unit_cost_ten_thousandths`/`total_cost_hundredths`/`currency`) and separate `schema_version`/`source_system`/`source_id` fields implemented 27 Dec 2026 in [inventory fields](../inventory-harvest-inventory-fields.md); workflow status, `source_raw`, historical event-date override, per-event cost history and raw metadata remain legacy reference/owner-deferred |
| G2: Legacy harvest fields (loss unit/estimated value, evidence hashes, notes, source system/raw) and post-harvest organic handling/compliance records not mapped | yes | partially-decided | IH2/IH2b harvest fields implemented 23/27 Dec 2026 in [harvest fields](../inventory-harvest-harvest-fields.md); IH3 `HarvestHandlingRecord` implemented 23 Dec 2026; IH3b-1 organic certification/transition/checklist/readiness records implemented 27 Dec 2026 in [IH3b-1 organic records](../inventory-harvest-ih3b1-organic-records.md); IH3b-2 prohibited substance/buffer zone/input audit implemented 27 Dec 2026 in [IH3b-2 organic compliance](../inventory-harvest-ih3b2-organic-compliance.md) after IH3b-1 boundary measurement; `source_raw`, metadata, unconfirmed legacy fields, formulas/thresholds and reporting remain legacy reference/deferred |
| G3: Legacy free-form unit vocabulary versus closed `QuantityUnit`; unit mapping/conversion policy needed without inventing conversions | no | closed | Owner decision OD-07 (16 Dec 2026): exact aliases only (`kg`→Kilogram, `tonnes`→Tonne, `bags`→Bag, `bunches`→Bunch, `liters`→Liter, `grams`→Gram, `unit`→Unit); unknown unit strings reject for owner review; `loss_unit` same mapping; no conversion/rounding; fixture/test `tests/fixtures/icp/inventory_unit_mapping.json` / `tests/test_icp_inventory_unit_mapping.py` |
| G4: Legacy harvest Published state/reject transitions versus core `HarvestStatus` (Draft/Submitted/Verified/Rejected) | no | closed | Closed by harvest publication lifecycle gap-fix PR: `HarvestStatus::Published`, human `publish_harvest` gate, Draft/Submitted/Verified rejection paths, Published/Rejected terminal guards, Candid/bindings sync, and PocketIC tests |
| G5: Legacy farmer/reviewer workflow roles and location-scoped grants need cap/consumer cutover mapping | yes | partially-decided | IH4 mapping-only disposition recorded 23 Dec 2026 in [role capability mapping](../inventory-harvest-role-capability-mapping.md); location-scoped grants explicitly deferred; legacy consumer scopes reference-only/rollback boundary retained |
| G6: Reporting/export/dashboard/analytics consumer parity not mapped to ICP analytics/export manifests | yes | open | Phase 9 owner-confirmed bounded Private-only Harvest loss summary slice implemented 28 Dec 2026 per [scope](../reporting-scope-harvest-loss-summary.md) and [evidence](../harvest-loss-summary-reporting.md) (Verified/Published 512-entry date-filtered snapshot, canonical digests, ReportSnapshot/ExportManifest metadata rules, no artifact/R2); legacy reports/exports/dashboards/consumers remain reference; IH5 other reporting/consumer scope remains pending; OD-04 minimal batch posture 19 Dec 2026: legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-inventory-harvest.md](../reporting-consumer-mapping-inventory-harvest.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; open owner inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and remaining inventory/harvest report/dashboard/export/projection/digest mapping remain pending |
| G7: Signed-in Orca browser pass and inventory/harvest workflow capture remain open | yes | open | Owner browser pass / explicit acceptance of gate open; OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02 and [browser-acceptance-runbook.md](../browser-acceptance-runbook.md) |

## Evidence

- Commands: `python3 -m pytest tests/test_icp_inventory_unit_mapping.py -q`;
  `cargo test --locked -p kokonut_core --test inventory_harvest` (7 passed, includes IH1/IH1b, IH2/IH2b, IH3 handling and IH3b-1/IH3b-2 organic records);
  `cargo test --locked -p kokonut-farm` (8 passed);
  `cargo test --locked -p kokonut-import --test retirement_fixtures`;
  `python3 scripts/check_icp_retirement_evidence.py --require-all`;
  `python3 scripts/icp_retirement_fixtures.py --check`;
  `python3 scripts/check_icp_contract.py --wasm <manifest>`;
  `python3 -m pytest tests/test_icp_contract.py tests/test_icp_retirement_evidence.py -q`;
  frontend `cd apps/frontend && npm run typecheck && npm run lint && npm test`.
- Unit mapping fixture: `tests/fixtures/icp/inventory_unit_mapping.json`
  records owner decision OD-07 exact aliases/no conversion; test verifies
  coverage of the closed `QuantityUnit` vocabulary.
- Artifact budget (current reviewed-head reference): owner-approved 8192 KiB
  core budget; reviewed-head CI manifest at #517 (`6149f152`, run
  `52468058346`) is **5,270,612 bytes / 5147.1 KiB** (**3044.9 KiB headroom;
  264 core methods**), Forms 906,437 / 885.2 KiB (26), provider 779,982 /
  761.7 KiB (15), analytics 1,145,815 / 1119.0 KiB (28); production
  restore/canary remain owner-gated.
- Browser/role evidence: rendered inventory/harvest states in
  `FarmOperationsScreen.test.tsx`; no signed-in Orca capture yet (G7).
- Candid/bindings reproduction: `python3 scripts/check_icp_contract.py` (264
  core methods at the #517 reviewed head) and `npm run generate:icp-bindings`
  diff gate;
  `publish_harvest`, `HarvestStatus::Published`, IH1 optional inventory item
  attributes (`InventoryItemType`, `supplier`, `storage_location`, `notes`),
  IH2 optional `notes`/`evidence_hashes` on `Harvest`/`HarvestInput`, IH3
  `HarvestHandlingRecord`/`HarvestHandlingType`/`HarvestContaminationRisk`
  and regenerated metadata/bindings are included.
- Historical slice gate (earlier head): `./scripts/ci-icp-pocket-ic.sh` exit 0
  with all eight manifest/contract artifacts valid, **233 core service methods
  at that head**, all four inventory/
  harvest PocketIC tests passed and **169 upgrade tests passed (3 ignored)**.

- Phase 9 preparation refresh (28 Dec 2026): evidence baseline refreshed at
  `develop` `898d5b724b517750b9ff4fca73c748ea3be58960` (#512; source tree
  unchanged from #511 merge `271a6630`); reviewed-head CI manifest at #511
  (`60a337f6`, run `52389114577`) is core 5,270,612 bytes / 5147.1 KiB
  (3044.9 KiB headroom under the owner-approved 8192 KiB budget; 264 methods),
  Forms 906,437 / 885.2 KiB (26), provider 779,982 / 761.7 KiB (15), analytics
  1,122,370 / 1096.1 KiB (27); [synthetic import rehearsal](../phase-9-synthetic-import-rehearsal.md)
  revalidated all ten synthetic fixtures and the `kokonut-import` drill at
  this head; [owner input manifest](../phase-9-owner-input-manifest.md) keeps
  this domain's real-source inputs `PENDING — owner input`. No real source/
  import, production or retirement claim.

## Owner decision

Preparation refresh (28 Dec 2026): this per-domain decision packet links the
current-head rehearsal and PENDING owner inputs above; all recorded owner
scope inputs and open gates remain unchanged, and the owner decision remains
pending and owner-only.

Recorded owner scope input (16 Dec 2026): OD-07 exact unit aliases only, no
conversion; unknown units reject for owner review; `loss_unit` uses same
mapping.
- OD-07/Wave 3 decisions 23 Dec 2026: IH1 bounded inventory item attributes
  selected Option A and implemented 23 Dec 2026 in
  [inventory fields](../inventory-harvest-inventory-fields.md) (item_type enum,
  supplier/storage_location max 255 bytes, notes max 4096 bytes; costs/
  currency/workflow/source_raw/event_date deferred); IH2 optional notes max
  4096 bytes and evidence_hashes max 32 × 1–120 bytes selected Option A and
  implemented 23 Dec 2026 in
  [harvest fields](../inventory-harvest-harvest-fields.md); IH3 bounded
  `HarvestHandlingRecord` selected Option A and implemented 23 Dec 2026 in
  [harvest handling record](../harvest-handling-record.md) with storage map
  77; IH4 mapping-only disposition recorded in
  [role capability mapping](../inventory-harvest-role-capability-mapping.md);
  IH5 reporting/consumer deferred under OD-04; IH6 Orca browser gate stays
  open under OD-02.

Recorded batch dispositions (owner decision remains pending; gap statuses/blocking unchanged):
- OD-01: OD-01 synthetic-only batch disposition; real exports/checksums/mappings/dry-run/apply/reconciliation/rollback remain owner-gated/private ([owner-decision-packet.md](../owner-decision-packet.md) OD-01).
- OD-02: OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02, [browser-acceptance-runbook.md](../browser-acceptance-runbook.md)).
- OD-04: OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-inventory-harvest.md](../reporting-consumer-mapping-inventory-harvest.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-04). Open owner inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and selected inventory/harvest report/dashboard/export/projection/digest mapping remain pending.

<pending: proceed / repeat-evidence / defer / stop — owner only>
