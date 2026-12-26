# Supervised agents G5 browser acceptance disposition (OD-02)

**Status:** owner acceptance keeping G5 open/deferred under OD-02 recorded 26
Dec 2026; **docs-only disposition — no browser acceptance, signed-in Orca
capture, screenshot/interaction assertion, human passkey/biometric pass, UI/
consumer cutover or migration, code/schema/Candid/Wasm change, legacy deletion
or domain retirement is implemented or approved.** Supervised agents remains
evidence-collection / owner decision pending.

Source basis: [supervised agents retirement](retirement/supervised-agents.md)
G5, [incremental scope](incremental-scope-supervised-agents.md),
[role capability mapping](supervised-agents-role-capability-mapping.md),
[reporting consumer mapping](reporting-consumer-mapping-supervised-agents.md),
[SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md),
[owner decision packet](owner-decision-packet.md) OD-02,
[browser acceptance runbook](browser-acceptance-runbook.md),
`apps/frontend/apps/control-plane/src/modules/general-operations/AgentScreen.tsx`,
`agentData.ts`, `agentData.test.ts`, AgentScreen tests,
`services/agents/*`, `services/gateway/operator_auth.py`, legacy agent schemas
`350`, `521`–`598`, `628`, `663`,
`extensions/kokonut-hooks/src/*`, `dashboards/directus/*` and recorded
`dashboards/metabase/*` agent/status joins.

## Owner-selected disposition (26 Dec 2026)

Owner accepted **keeping G5 open/deferred under OD-02** for the current
migration batch. The SA6 consumer/browser mapping-only disposition recorded
25 Dec 2026 remains in force: consumer inventory and rollback checkpoints are
recorded with all legacy consumers legacy reference/owner-gated under the
rollback checkpoint. Control Plane `/ops/agents` rendered data/role tests
(`agentData.test.ts` and AgentScreen tests) remain **functional UI evidence
only**; no signed-in Orca browser pass, owner/reviewer workflow capture,
screenshot/interaction assertion, human passkey/biometric pass, UI route
change/cutover, consumer cutover, migration or deletion is claimed or
approved. G5 remains **open/blocking** under OD-02. Any future G5 closure or
consumer cutover requires a separate owner-approved PR or an owner-run
signed-in Orca pass with exact route/role/workflow scope and rollback window;
no agent action substitutes for human acceptance.

| Surface | Legacy reference (kept under rollback checkpoint) | ICP state today | Disposition |
|---|---|---|---|
| Control Plane `/ops/agents` browser workflow | `AgentScreen.tsx`, `agentData.ts`; legacy directus/hook views | Same ICP route with rendered data/role tests; no signed-in Orca capture | **G5 open/deferred under OD-02 by owner acceptance:** rendered tests functional UI evidence only; no browser pass, owner/reviewer workflow capture or UI cutover |
| Supervised agent consumers and rollback | Legacy agent runtime/workers/routes/schemas/Directus/Metabase/provenance outputs per SA6/SA5 | Core agent registry/delegation/task/action methods and bounded audit; SA3/SA5/SA6 mappings recorded | **SA6 unchanged / legacy reference:** all consumers legacy reference/owner-gated; no cutover/migration/deletion; rollback checkpoint preserved; G2 consumer cutover remains open |
| Agent runtime, workers, manifests, task registry and fields | Legacy domain agents/manifests/task registry/worker profiles, worker CLI draft paths and task/provenance fields | Core closed capabilities/actions, controller-registered agents, bounded delegation/human review and existing AgentTask/AgentProvenance/AgentAction fields | **Prior deferrals unchanged:** SA1/G1, SA2 and SA4/G3 deferred-owner-decision; no new capability/action/manifest/field/type/worker identity/credential; OD-08 sandbox-only/live-deferred |
| Reporting, provenance and observability outputs | Legacy provenance/attribution inventories, outputs, worker observability, dashboards and reports | Core AgentAction/provenance/audit bounded evidence only; no telemetry pipeline | **SA5/G4 deferred-owner-decision unchanged under OD-04:** legacy outputs reference; no reporting/telemetry parity, dashboard migration, retention/TTL change or consumer cutover |
| Safety and human-review boundary | Legacy safety policies/collections/triggers/source-reader policies/Directus roles | Core closed capabilities/actions, human ReviewGovernance review, registered-agent denial, no autonomous verify/publish/attest/approve/spend/elevate | **SA4/G3 and core human gates unchanged:** no new policy/threshold/trigger/role/runtime privilege or autonomous action |

Any future G5 acceptance/cutover or additional supervised-agent scope requires
a separate owner-approved PR naming exact route/role/workflow, browser
evidence, consumer/rollback path, tests, privacy/safety review and verification
head. No browser acceptance, UI cutover, production acceptance or domain
retirement is implied or approved.

## Out of scope / non-claims

- No browser acceptance, signed-in Orca capture, screenshot/interaction
  assertion, human passkey/biometric pass, UI route change, UI cutover or
  legacy `/ops/agents`/Directus/Metabase/runtime replacement is approved or
  claimed; G5 stays open/deferred under OD-02; rendered tests are functional
  evidence only.
- No consumer cutover/migration, legacy runtime/worker/schema/route/role/
  dashboard/script deletion or domain retirement is approved; SA6 rollback
  checkpoint and all legacy consumers remain reference/owner-gated.
- No code, schema/migration, Candid/bindings, contract, new agent capability/
  action/manifest field, role template, location-scoped grant, worker identity/
  credential, live model/provider path, telemetry pipeline, reporting parity or
  production acceptance is implemented or approved.
- OD-08 remains sandbox-only/live-deferred, OD-04 remains mapping-docs-only/
  minimal retention with ClickHouse TTL pruning disabled, OD-01 remains
  synthetic-only, OD-12 worker mappings remain recorded/deferred and OD-10
  production inputs remain owner-only; no private pilot data or real source
  export is claimed.
- Supervised agents remains evidence-collection / owner decision pending;
  G1/G3/G4 deferred-owner-decision, G2 partially-decided with consumer cutover
  open, G5 open/deferred under OD-02; no domain retired or legacy deleted.
