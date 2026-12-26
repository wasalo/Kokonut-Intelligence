# Supervised agents SA6 consumer and browser mapping disposition (G5 / OD-02)

**Status:** owner-selected SA6 mapping-only disposition recorded 25 Dec 2026;
**docs-only disposition — no consumer cutover/migration, route/role/schema/
worker/dashboard/script deletion or domain retirement is implemented or
approved; G5 signed-in Orca browser gate remains open under OD-02.** Owner
acceptance keeping G5 open/deferred under OD-02 recorded 26 Dec 2026 in
[supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md);
rendered `/ops/agents` tests remain functional UI evidence only and no browser
acceptance or UI/consumer cutover is approved. Supervised agents remains
evidence-collection / owner decision pending.

Source basis: [supervised agents retirement](retirement/supervised-agents.md)
G5, [incremental scope](incremental-scope-supervised-agents.md),
[role capability mapping](supervised-agents-role-capability-mapping.md),
[reporting consumer mapping](reporting-consumer-mapping-supervised-agents.md),
[SA3 identity mapping](supervised-agents-role-capability-mapping.md) and
[SA5 reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md),
`apps/frontend/apps/control-plane/src/modules/general-operations/AgentScreen.tsx`
and `agentData.ts`, `services/agents/*`, `services/gateway/operator_auth.py`,
`schemas/postgres/350`, `521`–`598`, `628`, `663`,
`extensions/kokonut-hooks/src/*`, `dashboards/directus/*`,
recorded `dashboards/metabase/*` agent/status joins, and
`tests/fixtures/icp-retirement/adelphi/supervised-agents.json`.

## Owner-selected disposition (25 Dec 2026)

Owner selected **SA6 mapping-only**: the Supervised agents consumer inventory
and rollback checkpoints are recorded below; no consumer cutover, migration,
route/scope change, worker provisioning, schema/data migration, dashboard/
report migration, test/script deletion or domain retirement is approved. All
legacy consumers remain **legacy reference / owner-gated** under the rollback
checkpoint. Control Plane `/ops/agents` rendered data/role tests remain
functional UI evidence only. The signed-in Orca browser pass and owner/reviewer
workflow capture remain **open G5** under the OD-02 explicit batch deferral
(19 Dec 2026); no browser acceptance, screenshot/interaction claim or UI
cutover is made.

| Consumer | Current legacy dependency | ICP target / coverage | SA6 disposition and rollback checkpoint |
|---|---|---|---|
| Control Plane `/ops/agents` (`AgentScreen.tsx`, `agentData.ts`) | `kokonut_core` agent registry/delegation/task methods | Same ICP route; rendered `agentData.test.ts`/`AgentScreen` tests | **Retain as reference**; legacy candidate remains available for comparison; no cutover or browser acceptance (G5 open) |
| Legacy agent runtime (`services/agents/base.py`, domain agents, `manifest.py`, `safety.py`, `task_registry.py`, `tasks.py`) | Legacy Python agent framework, manifests and task registry | Core supervised-agent registry, closed capabilities, tasks/actions, human review | **Owner decision / legacy reference**; retain legacy services until owner defines agent-domain retirement scope (SA1/G1); rollback checkpoint preserved |
| Agent workers (`worker_cli.py`, `worker_draft.py`, `ai_summary.py`) | Legacy worker/LLM/draft pipelines | Deterministic local draft paths; no live model/provider authorized | **Owner decision / legacy reference**; keep workers and credentials out of ICP scope until separate owner decision; OD-08 sandbox-only/live-deferred; no automatic dispatch; rollback checkpoint preserved |
| Agent schemas (`350`, `521`–`598`, `628`, `663`) | Legacy agent safety, AI summary drafts, source references, worker identities, action log | Core agent records/audit and closed provenance; SA3 identity mapping and SA5 reporting disposition | **Legacy reference / owner-gated**; preserve schema/data checkpoint until owner cutover; no schema migration, data migration or deletion approved |
| Gateway/operator agent and worker routes/scopes (`operator_auth.py` `ai_summary` scopes and worker auth) | OIDC route-scoped operator/agent/worker access | Core agent methods and future control-plane route; SA3 mapping-only recorded | **Legacy reference / owner-gated**; legacy routes/grants remain under rollback checkpoint; no route/scope cutover approved |
| Directus hooks/dashboards (`extensions/kokonut-hooks/src/*`, `dashboards/directus/*`) | Directus agent/extension views and hooks | Core agent/audit and control-plane views | **Owner decision / legacy reference**; optional compatibility layer; no dashboard migration/parity; rollback checkpoint preserved |
| Metabase dashboards (`dashboards/metabase/*` agent/status joins) | PostgreSQL agent/worker reads | Analytics projections/audit evidence (unmapped) | **Owner decision / legacy reference**; OD-04/SA5 explicit deferral; no dashboard cutover or referenced metric parity |
| Documentation/provenance inventories (`docs/agent-*.md`, `docs/refactor/agent-*`) | Legacy agent contracts, output provenance, task attribution, write boundaries | Updated ICP agent/task/action contract and audit evidence (not claimed) | **Retain as reference**; preserve history; update links only after owner review; no rewrite/port |
| Candidate tests (`tests/test_agent*.py`, `test_agents_base.py`, `test_ebf_agent*.py`, `test_ai_summary_*.py`, `test_agent_worker_*.py`) | Python agent/worker acceptance checks | Rust/PocketIC agent tests, frontend agent tests, synthetic retirement drill | **Retain as reference**; do not delete until the 30-check mapping records disposition; rollback checkpoint preserved |
| Provenance outputs (CIDS/summaries/EBF gap/Delphi summary) | Legacy provenance/export/aggregate outputs | Core `AgentAction`/provenance/audit bounded evidence only | **Owner decision / legacy reference**; SA5 explicit deferral under OD-04; no cutover, telemetry pipeline or reporting parity |

## Browser boundary

`/ops/agents` renders registry/delegation/task data and role states with
frontend tests (`agentData.test.ts` and `AgentScreen` tests); no signed-in
Orca capture exists. SA6 records these rendered tests as functional UI
evidence only. The signed-in Orca browser pass and owner/reviewer workflow
capture remain **open G5** under OD-02 explicit batch deferral (19 Dec 2026).
Owner acceptance keeping G5 open/deferred under OD-02 recorded 26 Dec 2026 in
[supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md):
no browser acceptance, screenshot/interaction capture, UI cutover or consumer
migration is claimed or approved. Any future browser acceptance or consumer
cutover requires a separate owner-approved PR or owner-run signed-in Orca pass
with explicit scope and rollback window; no agent action substitutes for human
acceptance.

## Rollback boundary

All legacy runtime, workers, schemas, routes/grants, Directus/Metabase views,
documentation/provenance inventories and candidate tests remain available
under the rollback checkpoint. Rollback proof remains the disposable synthetic
import drill plus core agent registry/delegation/task/action tests
(replay/conflict, human review, cross-tenant isolation, paging, audit, upgrade
persistence). It is not production rollback evidence; owner backup/restore and
rollback window remain cutover prerequisites.

## Out of scope / non-claims

- No consumer cutover/migration, legacy runtime/worker/schema/route/role/
  dashboard/script deletion, worker credential provisioning, automatic
  dispatch, live model/provider effect or domain retirement is approved.
- No browser acceptance claim, signed-in Orca capture, screenshot/interaction
  assertion, UI route change or G5 closure is made; G5 remains open under
  OD-02/OD-01/OD-04/OD-08 as applicable.
- No code, schema/migration, Candid/bindings, contract, agent capability,
  role template, location-scoped grant, worker identity, telemetry pipeline
  or production acceptance is implemented or approved.
- Supervised agents remains evidence-collection / owner decision pending;
  SA1/G1 agent-domain/manifests, SA2 fields, SA4/G3 safety remain open, while
  SA3/G2 is partially-decided and SA5/G4 is deferred-owner-decision; no domain
  retired or legacy deleted.
