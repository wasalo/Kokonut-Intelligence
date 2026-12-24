# Inventory + harvest role/scope → ICP capability mapping (docs-only)

**Status:** documentation-only mapping with owner disposition recorded 23 Dec
2026 (Wave 3 IH4 mapping-only decision). This document maps documented legacy
Inventory + harvest roles/scopes to existing ICP capabilities; it does **not**
add per-action role templates, location-scoped grants, new capabilities, or
remove legacy roles/routes. Inventory + harvest remains evidence-collection /
owner decision pending; legacy workflow, Gateway/mobile/Directus/OpenAPI
consumers remain legacy reference under the rollback checkpoint until owner
cutover, and IH5 reporting/consumer parity plus IH6 signed-in Orca gate remain
deferred/open.

Source basis: [Inventory + harvest retirement](retirement/inventory-harvest.md),
[incremental scope proposal](incremental-scope-inventory-harvest.md),
`services/workflow_specs/harvest_event.py`,
`services/mobile/field-collector.html` (`harvest_v1`),
`services/mobile/api.py`, `services/gateway/operator_auth.py`,
`services/gateway/router.py`,
`rust/crates/kokonut-policy/src/lib.rs` (`Capability`,
`capabilities_for`), and the inventory/harvest methods in
`rust/canisters/kokonut-core/src/lib.rs`
(`rust/canisters/kokonut-core/tests/inventory_harvest.rs`).

## ICP capabilities (existing, unchanged)

- **Owner:** read access, authoring (`ManageRegistry`), review
  (`ReviewEvidence`), publication, membership/governance administration.
- **Member:** read access (`ReadRegistry`) and `ReviewEvidence`; no registry
  authoring, publication, membership administration, or audit log read.
- Registered agents are rejected for inventory/harvest authoring, review, and
  reads; harvest verification/publication tests cover independent human review
  and creator/submitter self-review denial.
- Core policy has **no location-scoped grant or per-action role-template
  model** unless separately owner-selected. Membership roles are
  organization-wide; a record `location_id` is a data field validated against
  the organization (`check_farm_location`), not a per-location authorization
  grant.
- No inventory/harvest role-template module (analogous to
  `services/gateway/farm_activity_roles.py`) or harvest/inventory OIDC
  resource scope was found in `operator_auth.py`; no such scope is invented
  here.

## Core operation → capability

| Core Inventory/Harvest operation | Capability | Effective ICP role |
|---|---|---|
| `get_inventory_item`, `list_inventory_items`, `list_inventory_events`, `get_harvest`, `list_harvest` | `ReadRegistry` | owner or member |
| `create_inventory_item`, `reserve_inventory`, `release_inventory`, `consume_inventory`, `consume_available_inventory`, `replenish_inventory`, `record_inventory_loss`, `adjust_inventory` | `ManageRegistry` | owner only |
| `record_harvest`, `submit_harvest` | `ManageRegistry` | owner only |
| `reconcile_inventory` | `ReviewEvidence` | owner or member |
| `verify_harvest`, `reject_harvest`, `publish_harvest` | `ReviewEvidence` | owner or member, with existing creator/submitter separation and lifecycle guards |

`reconcile_inventory` uses the review capability; `record_inventory_loss` and
`adjust_inventory` use the authoring capability. No separate per-action
inventory or harvest templates exist in ICP.

## Legacy role/scope mapping

"Owner only" means the legacy duty can only be performed by an organization
owner under current ICP capabilities; a legacy field worker or reviewer would
require an owner membership (or a future owner-approved role model) after
cutover.

| Legacy role/scope | Source fact | ICP mapping | Notes / deferred parts |
|---|---|---|---|
| harvest workflow role `farmer` (`harvest_event` draft/submit steps) | `services/workflow_specs/harvest_event.py` records/submits harvest events | Harvest recording/submission → `ManageRegistry` (owner only); reads → `ReadRegistry` (owner/member) | Mobile `harvest_v1` capture is Field Collector intake, not a direct core `record_harvest` grant |
| harvest workflow role `reviewer` (verify/reject/reject-draft steps, `human_approval=True`) | `harvest_event.py` verifies/rejects harvest data | `verify_harvest`, `reject_harvest`, `publish_harvest` → `ReviewEvidence` (owner or member) with existing independent-review/self-review guards | No separate reviewer role or per-action grant |
| harvest workflow role `system` (terminal `published` step) | `harvest_event.py` labels published terminal step `system` | No ICP system actor capability; publication is the human `publish_harvest` gate (`ReviewEvidence`) | Registered agents rejected; no autonomous/system publication is claimed |
| Field Collector/mobile scopes: `mobile_collection_review.read`, `read_detail`, `review`; `mobile_collection_retention.inventory`; `mobile_device.enroll`, `revoke`, `read`; `mobile_participant.create`, `revoke`; `offline_collection.read`, `write` | Shared Gateway mobile/Field Collector route policy in `operator_auth.py` and `router.py` | No direct ICP Inventory/Harvest record or capability mapping; core reads of inventory/harvest records use `ReadRegistry` (owner/member) | Field Collector capture/review/device/participant scopes remain legacy intake/import boundaries; `mobile_collection_review.read_detail` is deferred under OD-06 farm mapping and the same deferral applies here |

Consumer-specific scopes and retained references are listed below. No legacy
per-location role template is created or authorized by this table.

## Consumer cutover and rollback boundary

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Control Plane `/ops/farm-operations` | `kokonut_core` inventory/harvest methods | Same ICP route | retain as reference | Legacy candidate remains available for comparison |
| OpenAPI generic items API (`docs/openapi.yaml` `/items/harvest_event`) | PostgreSQL `harvest_event` records | `kokonut_core` harvest methods | migrate | Keep legacy items API until owner cutover/redirect |
| Field Collector mobile form (`services/mobile/field-collector.html` `harvest_v1`) | Gateway/offline collection and `harvest_event` | `/field/capture` queue/receipts and import reconciliation | owner decision | Retain form and offline path until Field Collector cutover is owner-approved |
| Harvest workflow spec (`services/workflow_specs/harvest_event.py`) | Legacy worker lifecycle states | Core harvest lifecycle + durable workflow/outbox | migrate | Retain worker spec until workflow/outbox cutover is owner-approved |
| Harvest ingestion manager (`services/ingestion/harvest_manager.py`) | External harvest ingestion adapter | Source-agnostic `kokonut_import` plan/dry-run/reconcile | owner decision | Retain ingestion service until owner import decision |
| Directus hooks/dashboards | Directus harvest/inventory hooks and views | Core write methods, audit, validation | owner decision | Directus optional compatibility; retain reference |
| Metabase dashboards (`04_harvest_sales`, `05_loss_rate`, `08_eagle_view_harvest`) | PostgreSQL harvest/inventory joins and loss calculations | `/ops/analytics` projections/export manifests | owner decision | Retain dashboards as reference until reporting parity |
| Export/report services, analytics/metrics consumers (`loss_rate_pct`) | CSV/report exports and PostgreSQL reads | ICP import/reconciliation and analytics export manifests | migrate | Keep legacy export/analytics paths until G6 closes |
| Candidate tests/scripts (`test_harvest_*.py`, mobile inventory contract, disposable resource-efficiency) | PostgreSQL/Gateway/Metabase acceptance | Rust/PocketIC `inventory_harvest.rs` and synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

Rollback proof for this domain remains the disposable synthetic import drill
(approved apply, target-conflict rejection, requester rollback refusal,
independent reviewer rollback with tombstones, double-rollback refusal) and
core replay/upgrade tests. It is not production rollback evidence; owner
backup/restore and rollback window remain cutover prerequisites.

## Owner disposition (23 Dec 2026)

Owner confirmed the **IH4 mapping-only** disposition:

- Legacy `farmer` authoring maps to `ManageRegistry` (owner), `reviewer`
  review/publication maps to `ReviewEvidence` (owner/member with existing
  creator/submitter separation), and `system` terminal publication maps to the
  human `publish_harvest` gate (no autonomous/system capability).
- No per-location grant or per-action role-template model is added in this
  phase; location-scoped grants are explicitly deferred. Membership remains
  organization-wide and record `location_id` remains a validated data field.
- Legacy Gateway/operator/mobile/Directus/OpenAPI scopes and consumers remain
  legacy reference with the documented rollback boundary; no consumer cutover,
  deletion or authorization change is approved.
- IH5 reporting/export/dashboards/`loss_rate_pct` remain deferred under OD-04
  mapping-docs-only; IH6 signed-in Orca browser gate stays open per OD-02.
- IH1 inventory item attributes and IH2 harvest notes/evidence hashes
  implemented 23 Dec 2026, IH3 bounded `HarvestHandlingRecord` implemented
  23 Dec 2026 with contract/evidence in
  [inventory fields](inventory-harvest-inventory-fields.md),
  [harvest fields](inventory-harvest-harvest-fields.md) and
  [harvest handling record](harvest-handling-record.md).

## Open owner questions (historical; IH4 answered 23 Dec 2026)


1. **IH4 roles/consumers:** Confirm the mapping of legacy `farmer`/`reviewer`/
   `system` harvest workflow roles and shared mobile/operator scopes to existing
   `ReadRegistry`/`ManageRegistry`/`ReviewEvidence`, or name exact differences.
   Is a per-location grant or role-template model in scope, or explicitly
   deferred?
2. **Consumer cutover:** Confirm cutover/rollback actions for OpenAPI items,
   Field Collector capture, workflow spec, ingestion manager, Directus/Metabase,
   export and analytics consumers (G6).
3. **IH1/IH2/IH3 fields and organic scope:** Legacy inventory business fields
   (costs/currency/supplier/storage/source raw/workflow status), remaining
   harvest fields/evidence hashes, and post-harvest organic handling/compliance
   records remain open (G1/G2; OD-07 covered only exact unit aliases).
4. **IH5 reporting/export:** Decide whether any inventory/harvest report or
   projection is selected; OD-04 keeps reports/exports/dashboards reference
   unless selected.
5. **IH6 browser acceptance:** Supply a signed-in Orca browser pass and
   inventory/harvest workflow capture, or explicitly accept keeping G7 open.

## Browser boundary

`/ops/farm-operations` renders inventory, inventory event history, and harvest
states with component tests (`FarmOperationsScreen.test.tsx`). The signed-in
Orca browser pass and inventory/harvest workflow capture remain open (G7); no
browser acceptance is claimed.

## Non-claims

- Documentation-only mapping; no owner selection, OD-06-style decision, or
  policy approval is made or implied here.
- No code, schema/migration, Candid/bindings, contract, role-template,
  location-scoped authorization, or legacy route/role change.
- No domain retirement, legacy deletion, consumer cutover, data migration,
  production acceptance, public/reporting parity, or signed-in browser
  acceptance is claimed.
- No new inventory/harvest field, organic record, reporting formula, secret,
  or private evidence handling is approved by this document.