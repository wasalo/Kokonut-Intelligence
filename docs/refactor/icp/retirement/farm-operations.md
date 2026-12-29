# Domain retirement evidence: Farm operations

## Status

- Status: evidence-collection
- Owner decision: pending
- Last evidence head: pending

**Owner update (25 Dec 2026, Phase 8 Wave 5 G5/OD-04):** owner selected
**G5 explicit deferral under OD-04** in
[farm operations reporting/consumer disposition](../farm-operations-reporting-consumer-disposition.md):
legacy farm reports (`farm_summary` or any other 94-type registry key),
CSV/spreadsheet exports, analytics projections/consumers, Directus/Metabase
dashboards and export workers remain legacy reference under OD-04 minimal
batch posture; no farm-specific report/projection/source-digest/dashboard/
export-manifest parity, telemetry pipeline, retention/TTL change or consumer
cutover is added; G5 is deferred-owner-decision. G6 signed-in Orca gate
remains open under OD-02; G1–G4 statuses unchanged; Farm operations remains
evidence-collection / owner decision pending.

**Owner update (26 Dec 2026, Phase 8 Wave 5 G1 remaining extras/G6):** owner
selected docs-only deferral in
[farm deferred extras/G6 disposition](../farm-operations-deferred-extras-g6-disposition.md):
remaining G1 legacy extras (outputs/reported metrics, `source_raw`,
`updated_by`, `submitted_at` and other unlisted farm fields) are explicitly
owner-deferred under OD-06/OD-04 with the implemented OD-06 selected subset
unchanged; G6 signed-in Orca browser gate stays open/deferred under OD-02
(rendered `FarmOperationsScreen.test.tsx` tests and anonymous captures remain
functional evidence only; no browser acceptance or UI cutover); G2/G3/G4 and
G5 dispositions unchanged; Farm operations remains evidence-collection / owner
decision pending.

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
| Field and record shape | partial | Core `FarmActivity` covers activity key/type/date/status, location, optional plot/crop cycle, description, evidence refs, source record/version, actors/timestamps, plus `details: FarmActivityDetails` implementing owner-selected `labor_hours_hundredths` (integer hundredths), `labor_cost_hundredths` (integer hundredths, no currency conversion), bounded `materials_used` text entries, `notes`, `duration_minutes`, `activity_end_date`, `farm_id`, `farm_task_id`, bounded `plot_ids` and `responsible_staff_ids`; tests cover validation/scope/replay/upgrade; crosswalk fixture | G1: selected OD-06 fields implemented; remaining outputs/reported metrics, `source_raw`, `updated_by`, `submitted_at` and other unlisted fields explicitly owner-deferred 26 Dec 2026 in [farm deferred extras/G6 disposition](../farm-operations-deferred-extras-g6-disposition.md) under OD-06/OD-04 as legacy reference; use-gate kept Field Collector/import owner scope (G4); no arbitrary JSON or invented currency/scales |
| Lifecycle transitions | covered | Core Draft/Submitted/Verified/Published/Rejected, rework, close exception; Draft-only `edit_farm_activity` for current core fields plus optional `FarmActivityDetails` snapshot (owner-selected new fields) with required reason, replay/conflict receipt, plot/farm scope checks and `draft_edited` audit action; tests cover transitions, draft edits, replays, upgrade persistence; legacy `383`/`384` guards; draft-edit/operator-event crosswalk | — (G2 closed for current core + selected fields; deferred legacy fields are not modeled) |
| Permissions and human gates | partial | Core authoring uses ManageRegistry (owner) and independent review uses ReviewEvidence; registered agents rejected; tests cover owner/member/self-review/cross-tenant denial; role crosswalk records legacy per-action scopes | G3: owner decision OD-06 (16 Dec 2026) maps legacy role scopes/templates to existing ICP owner/member capabilities; mapping recorded in [farm-role-capability-mapping.md](../farm-role-capability-mapping.md); legacy Gateway routes/roles remain under rollback until owner cutover |
| Evidence and consent | partial | Core carries bounded `evidence_refs` and source record/version only; tests cover evidence refs; use-gate crosswalk records legacy eligibility predicate | G4 closed by owner disposition 17 Dec 2026: use-gate/consent eligibility (`386_farm_activity_consent_use_gate.sql`, `farm_activity_source_eligible_for_use`) remains in Field Collector/import-layer owner scope; no core gate fields are added; consumer cutover/rollback prerequisites recorded in [farm-use-gate-proposal.md](../farm-use-gate-proposal.md) |
| Replay, idempotency, conflict | covered | Core create/transition receipt replay/conflict tests; synthetic import drill covers deterministic dry-run replay and changed-payload replay-key change | — |
| Paging and bounded queries | covered | `list_farm_activity` cursor/limit tests including invalid limit and full pagination uniqueness | — |
| Audit and cross-tenant denial | covered | Core audit actions and cross-tenant/outsider denial tests paired with positive owner/member reads | — |
| Source lineage and reporting/export | partial | `source_record`/`source_version` fields; synthetic import fixture/drill | G5 explicit deferral recorded 25 Dec 2026 in [farm operations reporting/consumer disposition](../farm-operations-reporting-consumer-disposition.md) — legacy CSV export/summary report/analytics consumers remain legacy reference under OD-04; no analytics/export-manifest parity or consumer cutover; G5 deferred-owner-decision |
| Upgrade, recovery, and budget | covered | `farm_operations.rs` upgrade persistence; `scripts/ci-icp-pocket-ic.sh` full suite; owner-approved 8192 KiB core budget; reviewed-head CI manifest at #517 (`6149f152`, run `52468058346`) 5,270,612 bytes / 5147.1 KiB (3044.9 KiB headroom; 264 core methods); production restore/canary remain owner-gated | — |
| Browser/user workflow | partial | Anonymous route captures exist for other routes; `FarmOperationsScreen.test.tsx` covers rendered roles/actions | G6: signed-in Orca browser pass and `/ops/farm-operations` capture remain open under OD-02 with owner acceptance keeping G6 open/deferred recorded 26 Dec 2026 in [farm deferred extras/G6 disposition](../farm-operations-deferred-extras-g6-disposition.md); rendered tests/anonymous captures functional only; legacy `/field/records` route migration not accepted |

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
| G1: Legacy field/relationship parity (`farm_id`, `farm_task_id`, multi-plot links, responsible staff, outputs/reported metrics, `source_raw`, consent/use-gate fields) not mapped to core `FarmActivity` | yes | selected-subset-implemented | Owner OD-06 selected and representation confirmed 16 Dec 2026 (integer hundredths, bounded text/ID refs, 32/120/4096 byte limits); fields implemented in `FarmActivityDetails` with farm/plot scope validation; use-gate kept Field Collector/import scope (G4); remaining outputs/reported metrics/`source_raw`/`updated_by`/`submitted_at` and unlisted fields explicitly owner-deferred 26 Dec 2026 in [farm deferred extras/G6 disposition](../farm-operations-deferred-extras-g6-disposition.md) under OD-06/OD-04; status remains selected-subset-implemented for the implemented owner-selected subset |
| G2: Legacy draft edit events and Gateway draft PATCH route have no ICP edit-draft method/event evidence | no | closed | Implemented `edit_farm_activity` for owner-selected current core fields (Draft-only, required reason, replay/conflict receipt, plot scope check, `draft_edited` audit event, creator/submitter/reviewer separation preserved); kernel `edit_draft` + PocketIC tests; no additional selected fields added yet |
| G3: Legacy per-operator action grants/role templates and Gateway route policy consumer cutover not mapped to ICP capabilities | yes | mapped-owner-decision-recorded | Owner OD-06 mapping recorded in [farm-role-capability-mapping.md](../farm-role-capability-mapping.md); no new per-action templates; Gateway routes/legacy roles remain until owner cutover |
| G4: Legacy use-gate/consent eligibility is not represented in core `FarmActivity` | no | closed | Owner disposition recorded 17 Dec 2026: keep Field Collector/import-layer owner scope; no core `source_raw`/use-gate fields or predicate added; core retains bounded source/evidence refs only; consumer cutover/rollback prerequisites in [farm-use-gate-proposal.md](../farm-use-gate-proposal.md) |
| G5: Reporting/export CSV, summary report, and analytics consumer parity not mapped to ICP export manifests | yes | deferred-owner-decision | G5 explicit deferral recorded 25 Dec 2026 in [farm operations reporting/consumer disposition](../farm-operations-reporting-consumer-disposition.md): legacy reports/exports/projections/dashboards/consumers remain legacy reference; no reporting/export/analytics parity, telemetry pipeline or consumer cutover; future selection requires separate owner-approved PR naming exact report key/source files/views/digests/projection/reconciliation/privacy/retention/fixture/rollback. OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-farm-operations.md](../reporting-consumer-mapping-farm-operations.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; G5 is explicitly deferred (no farm report/CSV/spreadsheet/projection/dashboard selected); remaining OD-04 open inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and any future selected farm report/CSV/spreadsheet/projection/digest mapping remain pending |
| G6: Signed-in Orca browser pass and `/ops/farm-operations`/legacy `/field/records` cutover acceptance remain open | yes | open | Owner acceptance keeping G6 open/deferred under OD-02 recorded 26 Dec 2026 in [farm deferred extras/G6 disposition](../farm-operations-deferred-extras-g6-disposition.md): rendered `FarmOperationsScreen.test.tsx` tests and anonymous captures functional evidence only; no browser acceptance, screenshot/interaction assertion, human passkey/biometric pass or UI/legacy route cutover; OD-02 explicit batch deferral 19 Dec 2026 and signed-in Orca gate open; future acceptance/cutover requires separate owner-approved PR or owner-run signed-in pass. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02 and [browser-acceptance-runbook.md](../browser-acceptance-runbook.md) |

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
- G5 reporting/consumer evidence (25 Dec 2026, docs-only): owner explicit
  deferral in
  [farm operations reporting/consumer disposition](../farm-operations-reporting-consumer-disposition.md)
  keeps legacy farm reports/exports/projections/dashboards/consumers as legacy
  reference under OD-04; no reporting/export/analytics parity, source-digest/
  dashboard mapping, telemetry pipeline, retention/TTL change or consumer
  cutover.
- G1 remaining extras/G6 disposition evidence (26 Dec 2026, docs-only): owner
  explicit deferral/acceptance in
  [farm deferred extras/G6 disposition](../farm-operations-deferred-extras-g6-disposition.md)
  keeps outputs/reported metrics, `source_raw`, `updated_by`, `submitted_at`
  and other unlisted farm extras legacy reference/deferred and keeps G6 open
  under OD-02; no new field/schema/Candid/Wasm change, browser acceptance, UI
  cutover, legacy deletion or domain retirement.
- Artifact budget (current reviewed-head reference): owner-approved 8192 KiB
  core budget; reviewed-head CI manifest at #517 (`6149f152`, run
  `52468058346`) is **5,270,612 bytes / 5147.1 KiB** (**3044.9 KiB headroom;
  264 core methods**); the historical #440 slice measurement (4615.9 KiB /
  233 methods) is superseded; production restore/canary remain owner-gated.
- Browser/role evidence: rendered role/action tests in
  `FarmOperationsScreen.test.tsx`; anonymous route captures do not include the
  signed-in owner/member workflow. Orca signed-in gate remains open (G6).
- Candid/bindings reproduction: `python3 scripts/check_icp_contract.py`
  (264 core methods at the #517 reviewed head) and
  `npm run generate:icp-bindings` diff gate;
  `edit_farm_activity` and regenerated TS bindings/client wrapper remain from
  prior implementation; no Candid method changes in G5 or G1 extras/G6
  disposition PRs.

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
- Representation confirmed (16 Dec 2026): `labor_hours_hundredths` Option<u32>
  (source NUMERIC(8,2)), `labor_cost_hundredths` Option<u64> with no currency
  conversion, `materials_used` bounded Vec<String> text entries, bounded
  `notes`, non-negative `duration_minutes` u32, `activity_end_date` YYYY-MM-DD
  >= activity_date, `farm_id`/plots validated against core Farm same
  org/location, `farm_task_id`/responsible staff bounded ID references
  (no local registry), reuse 32-item/120-byte/4096-byte collection bounds.
- Draft-edit allowlist extended to the new selected fields under the same
  Draft-only reason/replay/audit rules.
- Defer outputs/reported metrics, `source_raw` and other unlisted legacy
  fields; 17 Dec 2026: Field Collector use-gate disposition recorded as Option
  1 — keep Field Collector/import-layer owner scope, no core gate fields or
  predicate, consumer cutover/rollback prerequisites in
  [farm-use-gate-proposal.md](../farm-use-gate-proposal.md); other deferred
  extras remain unmodeled.

Recorded owner scope input (25 Dec 2026, Phase 8 Wave 5 G5/OD-04): explicit
reporting/export/analytics consumer deferral recorded in
[farm operations reporting/consumer disposition](../farm-operations-reporting-consumer-disposition.md):
legacy reports/exports/projections/dashboards/consumers remain legacy
reference under OD-04; no reporting/export/analytics parity, telemetry
pipeline, retention/TTL change or consumer cutover; G5 deferred-owner-decision.

Recorded owner scope input (26 Dec 2026, Phase 8 Wave 5 G1 remaining extras/G6):
docs-only deferral/acceptance recorded in
[farm deferred extras/G6 disposition](../farm-operations-deferred-extras-g6-disposition.md):
outputs/reported metrics, `source_raw`, `updated_by`, `submitted_at` and other
unlisted legacy farm fields remain legacy reference/unmodeled/deferred under
OD-06/OD-04 with the implemented OD-06 selected subset unchanged; G6
signed-in Orca browser gate remains open/deferred under OD-02 with rendered
tests/anonymous captures functional only and no browser acceptance or UI
cutover; G2/G3/G4/G5 unchanged.

Recorded batch dispositions (owner decision remains pending; G5 deferred-owner-decision after farm reporting deferral; G1 selected-subset-implemented with remaining extras explicitly deferred-owner-decision 26 Dec 2026; G2 closed; G3 mapped-owner-decision-recorded; G4 closed; G6 open under OD-02 by owner acceptance 26 Dec 2026):
- OD-01: OD-01 synthetic-only batch disposition; real exports/checksums/mappings/dry-run/apply/reconciliation/rollback remain owner-gated/private ([owner-decision-packet.md](../owner-decision-packet.md) OD-01).
- OD-02: OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open; owner acceptance keeping G6 open/deferred recorded 26 Dec 2026 in [farm deferred extras/G6 disposition](../farm-operations-deferred-extras-g6-disposition.md). See [owner-decision-packet.md](../owner-decision-packet.md) OD-02, [browser-acceptance-runbook.md](../browser-acceptance-runbook.md).
- OD-04: OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-farm-operations.md](../reporting-consumer-mapping-farm-operations.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-04). G5 is explicitly deferred (no farm report/CSV/spreadsheet/projection/dashboard selected); remaining OD-04 open inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and any future selected farm report/CSV/spreadsheet/projection/digest mapping remain pending.

<pending: proceed / repeat-evidence / defer / stop — owner only>
