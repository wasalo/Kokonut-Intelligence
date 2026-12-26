# Farm operations deferred extras (G1) and G6 Orca gate disposition

**Status:** owner-selected docs-only deferral recorded 26 Dec 2026 — remaining
G1 legacy extras (outputs/reported metrics, `source_raw`, `updated_by`,
`submitted_at` and other unlisted legacy fields) are explicitly owner-deferred
under OD-06/OD-04, and G6 signed-in Orca browser gate remains open under OD-02.
**No new FarmActivity field/method, storage schema/migration, Candid/Wasm
change, role/consumer cutover, browser acceptance, legacy deletion or domain
retirement is implemented or approved.** Farm operations remains
evidence-collection / owner decision pending.

Source basis: [farm operations retirement](retirement/farm-operations.md)
G1/G6, [reporting consumer mapping](reporting-consumer-mapping-farm-operations.md),
[farm operations reporting/consumer disposition](farm-operations-reporting-consumer-disposition.md)
(G5/OD-04), [farm role capability mapping](farm-role-capability-mapping.md),
[farm use-gate proposal](farm-use-gate-proposal.md),
[owner decision packet](owner-decision-packet.md) OD-02/OD-04/OD-06,
`tests/fixtures/icp/farm_operations_crosswalk.json`,
`schemas/postgres/003_operations.sql`, `359_activity_scope_and_outputs.sql`,
`383_farm_activity_workflow_events.sql`,
`384_farm_activity_lifecycle_guards.sql`,
`385_farm_activity_draft_edit_events.sql`,
`386_farm_activity_consent_use_gate.sql`,
`404_gateway_farm_activity_operations.sql`,
`728_farm_activity_operator_event_signed_location_rls.sql`,
`734_runtime_farm_activity_workflow_event_append_only.sql`,
`services/gateway/farm_activity_{routes,lifecycle,records,roles,workflow,intake_responses}.py`,
`apps/frontend/apps/control-plane/src/modules/general-operations/FarmOperationsScreen.tsx`
(`FarmOperationsScreen.test.tsx`), and the `FarmActivity`/lifecycle methods
in `rust/canisters/kokonut-core/src/lib.rs`.

## Owner-selected disposition (26 Dec 2026)

- **G1 remaining legacy extras explicitly deferred under OD-06/OD-04:** the
  OD-06 selected fields/relationships, draft-edit and role/use-gate disposition
  recorded 16–17 Dec 2026 remain unchanged. Legacy outputs/reported metrics,
  `source_raw` payloads (Field Collector/import-layer owner scope per G4),
  `updated_by`, `submitted_at` and other unlisted legacy farm fields remain
  **legacy reference / unmodeled / deferred** under OD-06 and the OD-04
  mapping-docs-only/minimal retention posture (19 Dec 2026). No new
  `FarmActivityDetails` field, `FarmActivity` record shape, output/reported-
  metric table, raw source payload, core consent/use-gate predicate, actor/
  audit field, storage-layout change, method, schema/migration, Candid/Wasm
  change or fixture semantics are added or approved. G1 keeps the implemented
  owner-selected subset and records the remaining extras as
  deferred-owner-decision.
- **G6 signed-in Orca browser gate stays open under OD-02:** owner accepts
  keeping G6 open/deferred for the current migration batch. Rendered
  `FarmOperationsScreen.test.tsx` role/action tests and anonymous route
  captures remain functional UI evidence only; no signed-in Orca capture,
  browser acceptance, screenshot/interaction assertion, human passkey/
  biometric pass, `/ops/farm-operations` UI cutover or legacy `/field/records`
  route migration/cutover is claimed or approved. G6 remains open/blocking;
  any future browser acceptance or consumer cutover requires a separate
  owner-approved PR or owner-run signed-in Orca pass with explicit scope and
  rollback window; no agent action substitutes for human acceptance.

| Surface | Legacy reference (kept for rollback/reference) | ICP state today | Disposition |
|---|---|---|---|
| Outputs and reported metrics | Legacy output/reported-metric tables and source-edge identifiers recorded in `359_activity_scope_and_outputs.sql`, `383`–`386`, `404`, `728`, `734` and farm crosswalk | Core `FarmActivity`/`FarmActivityDetails` selected fields only; no outputs/reported-metric record, table or relationship | **G1 deferred / legacy reference:** no output/reported-metric field/table/relationship or aggregation/reporting mapping added; existing selected fields unchanged |
| Raw source/use-gate fields | `source_raw`, legacy consent/use-gate fields and Field Collector intake/import eligibility | Core retains bounded source/evidence refs and selected details only; G4 keeps use-gate/consent eligibility at Field Collector/import owner scope | **G1/G4 deferred / legacy reference:** no core `source_raw`, use-gate predicate or consent field added; Field Collector/import owner scope unchanged |
| `updated_by`, `submitted_at` and other unlisted extras | Legacy `updated_by`/`submitted_at` and other unlisted farm columns/records recorded in crosswalk | Core actors/timestamps only for selected lifecycle actions; no legacy `updated_by`/`submitted_at` mapping or unlisted extras | **G1 deferred / legacy reference:** no new actor/timestamp field mapping, audit semantic, unlisted field or storage-layout change; existing core actor/lifecycle timestamps remain bounded coverage only |
| Selected fields, draft-edit, roles and G5 reporting | Prior OD-06 selected fields/relationships/draft-edit/role mapping; legacy farm reports/exports/projections/dashboards | Implemented owner-selected subset (G1), draft-edit (G2 closed), role mapping (G3), Field Collector use-gate (G4 closed), G5 reporting deferral 25 Dec 2026 | **Unchanged:** no new field/relationship/role/grant/consumer/reporting change; legacy assets remain under rollback checkpoint |
| Browser and consumer cutover | Legacy `/field/records` (`FarmActivityListPage.tsx`), Gateway farm-activity routes/operator scopes, intake queue, workflow spec and candidate checks | `/ops/farm-operations` and `/field/capture` retained reference; rendered tests and anonymous captures only | **G6 open/blocking under OD-02:** no signed-in Orca pass, browser acceptance, UI cutover, route migration or legacy deletion; human passkey/biometric pass open |

Any future G1 extras or G6 acceptance/cutover selection requires a separate
owner-approved PR naming exact field/table/relationship and representation,
bounds, lifecycle/authorization/use-gate semantics, source-digest/reconciliation
mapping (if any), browser scope/evidence and rollback window. No new
field, policy, threshold, role template, consent rule, browser acceptance or
production claim is implied or approved.

## Out of scope / non-claims

- No outputs/reported metrics, `source_raw`, `updated_by`, `submitted_at` or
  other unlisted legacy farm field/table/relationship, raw payload, use-gate
  predicate, actor/audit semantic or consent rule is added or approved; no
  core `FarmActivity` field/record-shape, method, storage-layout, schema/
  migration, Candid/bindings or Wasm change is implemented.
- No role template, location grant, OIDC rewrite, consumer cutover, route
  migration, report/projection/dashboard/export mapping, legacy deletion or
  domain retirement is approved; G5 reporting/consumer deferral recorded 25
  Dec 2026 and G1–G4 statuses remain unchanged.
- No signed-in Orca capture, browser acceptance, screenshot/interaction
  assertion, human passkey/biometric pass, UI cutover or legacy `/field/records`
  migration is claimed or approved; G6 remains open under OD-02; rendered
  tests and anonymous captures are functional evidence only.
- No real canonical source export/private pilot data (OD-01), live provider/
  network effect (OD-08), production deployment/acceptance (OD-10) or domain
  retirement is claimed; ClickHouse TTL pruning stays disabled and OD-04
  minimal retention posture remains in force.
