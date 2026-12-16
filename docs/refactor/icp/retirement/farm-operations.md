# Domain retirement evidence: Farm operations

## Status

- Status: evidence-collection
- Owner decision: pending
- Last evidence head: pending

## Scope and source lineage

- Domain: Farm operations
- Legacy source: `schemas/postgres/003_operations.sql`,
  `359_activity_scope_and_outputs.sql`, `383_farm_activity_workflow_events.sql`,
  `384_farm_activity_lifecycle_guards.sql`,
  `385_farm_activity_draft_edit_events.sql`,
  `386_farm_activity_consent_use_gate.sql`,
  `404_gateway_farm_activity_operations.sql`,
  `728_farm_activity_operator_event_signed_location_rls.sql`,
  `734_runtime_farm_activity_workflow_event_append_only.sql`;
  `services/gateway/farm_activity_{routes,lifecycle,records,roles,workflow,intake_responses}.py`;
  `services/workflow_specs/farm_activity.py`; `services/export/exporter.py`,
  `services/export/spreadsheet_bridge.py`; `services/analytics/*`;
  `extensions/kokonut-hooks/src/*`; `dashboards/directus/*`,
  `dashboards/metabase/01_farm_operations.json`; legacy Control Plane
  `/field/records` (`FarmActivityListPage.tsx`) and Gateway routes; tests
  `tests/test_farm_activity_*.py`,
  `tests/fixtures/farm_activity_*.sql`,
  `scripts/check-farm-activity-*-disposable.py`.
- ICP source: `kokonut_core` stable ID **47** (`FARM_ACTIVITY`), methods
  `create_farm_activity`, `submit_farm_activity`, `verify_farm_activity`,
  `reject_farm_activity`, `request_farm_activity_rework`,
  `publish_farm_activity`, `close_farm_activity_exception`,
  `get_farm_activity`, `list_farm_activity`; pure kernel
  `rust/crates/kokonut-farm`; Candid `kokonut_core.did`; Control Plane
  `/ops/farm-operations` (`FarmOperationsScreen.tsx`, `farmOperationsData.ts`)
  and `/field/capture`; tests
  `rust/canisters/kokonut-core/tests/farm_operations.rs` and
  `FarmOperationsScreen.test.tsx`.
- Source lineage: synthetic fixture only at this stage
  (`tests/fixtures/icp-retirement/adelphi/farm-operations.json`); real legacy
  source version/checksum/row count and mapping require separate owner input.

## Parity matrix

| Property | Status | Evidence | Gap |
|---|---|---|---|
| Field and record shape | partial | Core `FarmActivity` covers activity key/type/date/status, location, optional plot/crop cycle, description, evidence refs, source record/version, actors/timestamps; `farm_operations.rs`; field/relationship crosswalk in `tests/fixtures/icp/farm_operations_crosswalk.json` | G1: owner decision OD-06 (16 Dec 2026) selected adding `labor_hours`, `labor_cost`, `materials_used`, `notes`, `duration_minutes`, `activity_end_date`, `farm_id`, `farm_task_id`, multi-plot `farm_activity_plot` links and responsible staff; outputs/reported metrics, `source_raw`/use-gate, `updated_by`, `submitted_at` and other unlisted fields deferred; implementation pending |
| Lifecycle transitions | covered | Core Draft/Submitted/Verified/Published/Rejected, rework, close exception; Draft-only `edit_farm_activity` for current core `FarmActivity` fields (`activity_type`, `activity_date`, `description`, `evidence_refs`, `plot_id`, `crop_cycle_id`) with required reason, replay/conflict receipt, plot scope check and `draft_edited` audit action; tests cover transitions, draft edits, replays, upgrade persistence; legacy `383`/`384` guards; draft-edit/operator-event crosswalk | — (G2 closed for current core fields; selected additional legacy fields remain G1 and are not draft-editable until separately implemented) |
| Permissions and human gates | partial | Core authoring uses ManageRegistry (owner) and independent review uses ReviewEvidence; registered agents rejected; tests cover owner/member/self-review/cross-tenant denial; role crosswalk records legacy per-action scopes | G3: owner decision OD-06 (16 Dec 2026) maps legacy role scopes/templates to existing ICP owner/member capabilities; mapping recorded in [farm-role-capability-mapping.md](../farm-role-capability-mapping.md); legacy Gateway routes/roles remain under rollback until owner cutover |
| Evidence and consent | partial | Core carries bounded `evidence_refs` and source record/version; tests cover evidence refs; use-gate crosswalk records legacy eligibility predicate | G4: legacy use-gate/consent eligibility (`386_farm_activity_consent_use_gate.sql`, `farm_activity_source_eligible_for_use`) remains unselected/deferred under OD-06 (not part of selected field subset); owner disposition pending |
| Replay, idempotency, conflict | covered | Core create/transition receipt replay/conflict tests; synthetic import drill covers deterministic dry-run replay and changed-payload replay-key change | — |
| Paging and bounded queries | covered | `list_farm_activity` cursor/limit tests including invalid limit and full pagination uniqueness | — |
| Audit and cross-tenant denial | covered | Core audit actions and cross-tenant/outsider denial tests paired with positive owner/member reads | — |
| Source lineage and reporting/export | partial | `source_record`/`source_version` fields; synthetic import fixture/drill | G5: legacy CSV export/summary report/analytics consumers are not mapped to ICP analytics/export-manifest parity evidence |
| Upgrade, recovery, and budget | covered | `farm_operations.rs` upgrade persistence; `scripts/ci-icp-pocket-ic.sh` full suite; core artifact 4085.0 KiB < 4096 KiB; production restore/canary remain owner-gated | — |
| Browser/user workflow | partial | Anonymous route captures exist for other routes; `FarmOperationsScreen.test.tsx` covers rendered roles/actions | G6: signed-in Orca browser pass and `/ops/farm-operations` capture remain open; legacy `/field/records` route migration not accepted |

## Consumer inventory

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Control Plane `/field/records` (`FarmActivityListPage.tsx`) | Gateway `/operator/api/farm-activity-records*` and operator OIDC scopes | `/ops/farm-operations` and `/field/capture` | migrate | Keep legacy `/field/records` route and Gateway endpoints until owner cutover |
| Control Plane `/ops/farm-operations` (`FarmOperationsScreen.tsx`, `farmOperationsData.ts`) | `kokonut_core` farm activity methods | Same ICP route | retain as reference | Legacy route remains available for comparison |
| Gateway farm-activity routes (`services/gateway/farm_activity_routes.py`) | PostgreSQL `farm_activity` writes/reads | `kokonut_core` farm activity methods with idempotency keys | migrate | Preserve legacy service and database checkpoint until owner rollback window closes |
| Gateway intake queue (`farm_activity_workflow.py`) | `offline_collection` and Field Collector promotion | `/field/capture` queue/receipts and `kokonut_import` reconciliation | owner decision | Retain intake route until Field Collector cutover is owner-approved |
| Gateway operator auth/roles (`operator_auth.py`, `farm_activity_roles.py`) | OIDC operator grants and role templates | Core owner/member capabilities and session | migrate | Keep legacy grants under rollback checkpoint |
| Directus hooks (`extensions/kokonut-hooks/src/*`) | Directus `farm_activity` hooks/tenant/workflow rules | Core write methods, audit, and validation | owner decision | Directus is optional compatibility; retain reference until explicit disposition |
| Directus dashboards (`dashboards/directus/*`) | Directus `farm_activity` fields/views | `/ops/farm-operations` and analytics projections | owner decision | Retain as reference while Directus profile exists |
| Metabase dashboard (`dashboards/metabase/01_farm_operations.json`, `sql/01_farm_operations.sql`) | PostgreSQL `farm_activity`/harvest join and use gate | `/ops/analytics` projections/export manifests | owner decision | Retain dashboard as reference until owner reporting cutover |
| Export bridge (`services/export/spreadsheet_bridge.py`, `services/export/exporter.py`) | CSV template/export/import of `farm_activity` | ICP import dry-run/reconciliation and analytics export manifests | migrate | Keep legacy export path until G5 closes |
| Analytics consumers (`services/analytics/*`) | PostgreSQL `farm_activity` reads and source-use gates | `kokonut_analytics` projections after source parity | migrate | Preserve legacy analytics reads until reporting parity accepted |
| Workflow spec (`services/workflow_specs/farm_activity.py`) | Legacy worker workflow transitions | Core durable workflow/outbox and transition methods | owner decision | Retain spec as reference until workflow parity is owner-approved |
| Candidate checks/scripts (`scripts/check-farm-activity-*-disposable.py`, `tests/test_farm_activity_*.py`) | PostgreSQL/Gateway candidate acceptance | Rust/PocketIC `farm_operations.rs` and synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

## Synthetic Adelphi import evidence

- Fixture path: `tests/fixtures/icp-retirement/adelphi/farm-operations.json`
- Synthetic source id: `synthetic-adelphi-farm-operations`
- Synthetic source version: `1`
- Synthetic checksum: `ff34221604a82068adf34dde653867319c54f595857822d00b6af988e8da8ec6`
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
and double-rollback refusal using `ImportStore`; the synthetic fixture records
the expected two tombstones. This is not production rollback evidence. The
owner-selected backup/restore and rollback window remain prerequisites for
actual cutover.

## Gap register

| Gap | Blocking | Status | Link or owner decision |
|---|---|---|---|
| G1: Legacy field/relationship parity (`farm_id`, `farm_task_id`, multi-plot links, responsible staff, outputs/reported metrics, `source_raw`, consent/use-gate fields) not mapped to core `FarmActivity` | yes | partially-decided | Owner OD-06 selected labor/time/notes + relationship/staff subset; outputs/reported metrics/`source_raw`/use-gate and unlisted fields deferred; implementation pending |
| G2: Legacy draft edit events and Gateway draft PATCH route have no ICP edit-draft method/event evidence | no | closed | Implemented `edit_farm_activity` for owner-selected current core fields (Draft-only, required reason, replay/conflict receipt, plot scope check, `draft_edited` audit event, creator/submitter/reviewer separation preserved); kernel `edit_draft` + PocketIC tests; no additional selected fields added yet |
| G3: Legacy per-operator action grants/role templates and Gateway route policy consumer cutover not mapped to ICP capabilities | yes | mapped-owner-decision-recorded | Owner OD-06 mapping recorded in [farm-role-capability-mapping.md](../farm-role-capability-mapping.md); no new per-action templates; Gateway routes/legacy roles remain until owner cutover |
| G4: Legacy use-gate/consent eligibility is not represented in core `FarmActivity` | yes | open | Unselected/deferred under OD-06; owner disposition pending |
| G5: Reporting/export CSV, summary report, and analytics consumer parity not mapped to ICP export manifests | yes | open | Pending owner reporting/export scope and consumer parity PR (OD-04) |
| G6: Signed-in Orca browser pass and `/ops/farm-operations`/legacy `/field/records` cutover acceptance remain open | yes | open | Owner browser pass / explicit acceptance of gate open |

## Evidence

- Commands: `python3 -m pytest tests/test_icp_farm_operations_crosswalk.py -q`;
  `cargo test --locked -p kokonut-core --test farm_operations`;
  `python3 -m pytest tests/test_icp_farm_role_capability_mapping.py -q`;
  `cargo test --locked -p kokonut-import --test retirement_fixtures`;
  `python3 scripts/check_icp_retirement_evidence.py --require-all`;
  `python3 scripts/icp_retirement_fixtures.py --check`; frontend
  `cd apps/frontend && npm test` and typecheck/lint/build.
- Crosswalk fixture: `tests/fixtures/icp/farm_operations_crosswalk.json`
  accounts for every farm_activity column and core FarmActivity field,
  secondary plot/staff/output/reported-metric/workflow/operator-event tables,
  draft-edit/use-gate/role source facts, status vocabularies and boundary
  notes; owner decision OD-06.
- Artifact budget: 4096 KiB unchanged; current core manifest-equivalent
  artifact 4057.8 KiB (38.2 KiB headroom at this PR head after shared
  capability guard refactor); refresh at the merged domain head.
- Browser/role evidence: rendered role/action tests in
  `FarmOperationsScreen.test.tsx`; anonymous route captures do not include the
  signed-in owner/member workflow. Orca signed-in gate remains open (G6).
- Candid/bindings reproduction: `python3 scripts/check_icp_contract.py`
  (187 core methods) and `npm run generate:icp-bindings` diff gate; this PR
  adds `edit_farm_activity` and regenerated TS bindings/client wrapper.

## Owner decision

Recorded owner scope input (16 Dec 2026):
- Map legacy role scopes to existing owner/member capabilities (see
  [farm-role-capability-mapping.md](../farm-role-capability-mapping.md)).
- Add draft-edit for current core `FarmActivity` fields (`activity_type`,
  `activity_date`, `description`, `evidence_refs`, `plot_id`, `crop_cycle_id`)
  while Draft-only, with reason/idempotency/audit event and submitter/reviewer
  separation preserved.
- Add selected fields: `labor_hours`, `labor_cost`, `materials_used`, `notes`,
  `duration_minutes`, `activity_end_date`, `farm_id`, `farm_task_id`,
  multi-plot `farm_activity_plot` links and responsible staff.
- Defer outputs/reported metrics, `source_raw`/use-gate and other unlisted
  legacy fields.

<pending: proceed / repeat-evidence / defer / stop — owner only>
