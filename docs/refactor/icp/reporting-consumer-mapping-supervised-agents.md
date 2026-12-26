# Reporting and consumer mapping — Supervised agents (OD-04)

**Status:** documentation-only mapping record under the owner-confirmed OD-04
minimal batch posture (19 Dec 2026): **mapping docs only**; legacy reports,
exports and dashboards remain legacy reference; ClickHouse TTL pruning stays
disabled; export manifests remain metadata-only; no binary media, R2/object
write, retention/legal-hold threshold, reporting parity, consumer cutover,
legacy deletion or browser acceptance is approved or implemented. Supervised
agents remains evidence-collection / owner decision pending. OD-08 keeps
external provider/live-model effects **sandbox-only / live-deferred**. G2 is
partially-decided with SA3 mapping-only recorded 25 Dec 2026 in
[role capability mapping](supervised-agents-role-capability-mapping.md);
G4 is deferred-owner-decision with SA5 explicit deferral recorded 25 Dec 2026
in
[SA5 provenance/reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md);
G1 is deferred-owner-decision with SA1 explicit deferral recorded 25 Dec 2026
in
[SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md);
G3 is deferred-owner-decision with SA4 mapping/disposition recorded 25 Dec
2026 in
[SA4 safety disposition](supervised-agents-sa4-safety-write-boundary-disposition.md);
SA2 task/provenance fields explicit deferral recorded 25 Dec 2026 in
[SA2 task/provenance disposition](supervised-agents-sa2-task-provenance-disposition.md)
(legacy task/AI-summary/source-reference/result-replay/risk fields remain
legacy reference; core AgentTask/AgentProvenance/AgentAction unchanged);
G5 remains open/deferred; SA6 consumer/browser mapping-only recorded 25 Dec
2026 in
[SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md)
(consumer/rollback mapping recorded; all consumers legacy reference/owner-gated;
no cutover/deletion; G5 signed-in Orca gate stays open under OD-02); owner
acceptance keeping G5 open/deferred under OD-02 recorded 26 Dec 2026 in
[supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md)
(rendered `/ops/agents` tests functional evidence only; no browser acceptance,
UI cutover or consumer migration).

## Source basis

- **Retirement evidence:** [supervised agents retirement](retirement/supervised-agents.md)
  records **G4** (blocking, `deferred-owner-decision`): SA5 explicit deferral
  recorded 25 Dec 2026 in
  [SA5 provenance/reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md)
  — legacy provenance/attribution inventories, outputs, worker observability,
  dashboards and reports remain legacy reference under OD-04; core
  `AgentAction`/provenance/audit evidence remains bounded functional evidence
  only; **G5**
  (blocking, open): signed-in Orca browser pass and `/ops/agents`
  owner/reviewer workflow capture remain open/deferred under OD-02 by owner
  acceptance recorded 26 Dec 2026 in
  [supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md).
  **G1** is deferred-owner-
  decision with SA1 explicit deferral recorded 25 Dec 2026 in
  [SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md)
  (legacy manifests/domain agents/task registry/worker profiles remain legacy
  reference; three closed capabilities retained); **G3** is deferred-owner-
  decision with SA4 mapping/disposition recorded 25 Dec 2026 in
  [SA4 safety disposition](supervised-agents-sa4-safety-write-boundary-disposition.md)
  (legacy safety policies/collections/triggers/source-reader/write-boundary
  inventory remain legacy reference/deferred; core closed rules/human gates
  unchanged; no new policy/threshold/trigger/role/test ported); **G2** is
  partially-decided with SA3 mapping-only recorded 25 Dec 2026 in
  [role capability mapping](supervised-agents-role-capability-mapping.md)
  (operator/worker identities and receipts map to existing capabilities; no
  standalone worker identity model/credentials/role template/location grant;
  worker receipts/attempt history deferred; consumer cutover open). None is
  changed here. The [supervised agents scope proposal](incremental-scope-supervised-agents.md)
  records SA5/G4 provenance/reporting (explicitly owner-deferred 25 Dec 2026
  in [SA5 provenance/reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md))
  and SA6/G5 consumer/browser mapping-only disposition recorded 25 Dec 2026
  in [SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md)
  (consumer/rollback mapping recorded; G5 remains open under OD-02); G5 owner
  acceptance keeping open/deferred recorded 26 Dec 2026 in
  [supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md).
- **Disposition and sync references:**
  [reporting/export/retention disposition](reporting-export-retention-disposition.md),
  [supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md),
  [owner decision packet](owner-decision-packet.md) (OD-01, OD-02, OD-04,
  OD-08, OD-12),
  [owner disposition gap sync](owner-disposition-gap-sync-batch-two.md),
  [live-provider scope proposal](live-provider-proposal.md) (sandbox-only/
  live-deferred disposition),
  [analytics + reporting scope proposal](incremental-scope-analytics-reporting.md),
  [reporting parity inventory](../reporting-parity-inventory.md),
  [report snapshot export contract](../report-snapshot-export-contract.md).
- **Current ICP sources:** `kokonut_core` supervised-agent registry,
  delegations, tasks, actions and human review methods: `register_agent`,
  `get_agent`, `list_agents`, `revoke_agent_registration`,
  `delegate_agent_capabilities`, `revoke_agent_delegation`,
  `list_agent_delegations`, `create_agent_task`, `get_agent_task`,
  `list_agent_tasks`, `submit_agent_task`, `accept_agent_task`,
  `reject_agent_task`, `list_agent_actions`; pure `rust/crates/kokonut-agent`;
  closed capability enum (`GovernanceSnapshotRead`, `GovernanceDraft`,
  `GovernanceDraftSubmit`); Control Plane `/ops/agents` (`AgentScreen.tsx`,
  `agentData.ts`, `agentData.test.ts`); tests in
  `rust/canisters/kokonut-core/tests/upgrade_persistence.rs` (agent registry,
  delegation, task, action, human review suites); synthetic fixture
  `tests/fixtures/icp-retirement/adelphi/supervised-agents.json`.
- **Existing source inventories (read as reference facts):**
  [agent output provenance inventory](../agent-output-provenance-inventory.md),
  [agent task attribution inventory](../agent-task-attribution-inventory.md),
  [agent write boundary inventory](../agent-write-boundary-inventory.json),
  `docs/refactor/report-generator-source-inventory.json`,
  `docs/refactor/report-generator-query-scope-inventory.json`,
  `docs/refactor/report-generator-helper-scope-inventory.json`,
  `docs/refactor/metabase-source-inventory.md`,
  `docs/refactor/directus-parity-inventory.md`.
- **Legacy consumer/reporting sources named by the retirement document:**
  `services/agents/base.py`, `services/agents/manifest.py`,
  `services/agents/safety.py`, `services/agents/task_registry.py`,
  `services/agents/tasks.py`, `services/agents/worker_cli.py`,
  `services/agents/worker_draft.py`, `services/agents/ai_summary.py`,
  `services/agents/cli.py` and domain agents in `services/agents/` (for
  example `cids_agent.py`, `delphi_facilitator_agent.py`,
  `ebf_scorecard_agent.py`, `ebf_evidence_gap_agent.py`);
  schemas `schemas/postgres/350_agent_safety_triggers.sql`,
  `521_location_scoped_ai_summary_review.sql`,
  `522_authenticated_ai_summary_drafts.sql`,
  `523_ai_summary_source_references.sql`,
  `524_ai_summary_global_source_references.sql`,
  `529_signed_agent_ai_summary_drafts.sql`,
  `530_signed_agent_ai_summary_source_references.sql`,
  `531_capital_efficiency_synthesis_source_references.sql`,
  `532_registered_agent_source_reference_views.sql`,
  `539_agent_worker_structured_result_replay.sql`,
  `540_scoped_agent_source_references.sql`,
  `541_agent_synthesis_source_reader.sql`,
  `542_agent_deterministic_summary_source_reader.sql`,
  `543_tenant_scoped_agent_synthesis_source_views.sql`,
  `547_signed_ai_summary_inspection_source.sql`,
  `548_signed_delphi_agent_summary_source.sql`,
  `578_authenticated_agent_safety_trigger.sql`,
  `579_agent_safety_insert_guard.sql`,
  `580_agent_source_worker_identity_split.sql`,
  `581_isolated_ai_summary_inspection_worker.sql`,
  `594_retire_shared_agent_source_identity.sql`,
  `595_agent_task_draft_attribution.sql`,
  `596_agent_task_run_review_attribution.sql`,
  `597_ai_summary_operator_run_review_attribution.sql`,
  `598_agent_safety_superuser_session_guard.sql`,
  `628_authenticated_agent_task_requests.sql`,
  `663_runtime_agent_action_log_read_only.sql`; seed
  `schemas/seeds/013_pilot_registry_mrv_agents.sql`;
  Gateway/operator agent/worker routes and `services/gateway/operator_auth.py`;
  provenance/attribution inventories `docs/refactor/agent-output-provenance-inventory.md`,
  `docs/refactor/agent-task-attribution-inventory.md`,
  `docs/refactor/agent-write-boundary-inventory.json`; docs
  `docs/agent-access.md`, `docs/agent-safety.md`, `docs/agent-workflows.md`,
  `docs/refactor/agents-domain-rules-reference.md`; dashboards
  `extensions/kokonut-hooks/src/*`, `dashboards/directus/agent-activity.json`
  and recorded `dashboards/metabase/*` agent/status joins; candidate tests
  `tests/test_agent*.py`, `tests/test_agents_base.py`,
  `tests/test_ebf_agent*.py`, `tests/test_ai_summary_*.py`,
  `tests/test_agent_worker_*.py`.

## Recorded legacy provenance/attribution inventory facts (reference only)

These inventories are source-review maps, **not** runtime execution logs,
populated-output parity proofs or production acceptance:

- `docs/refactor/agent-output-provenance-inventory.md` records provenance for
  **12 registered synthesis workers** (`source_tables`/`source_references`,
  exact location scope, explicit exclusions), deterministic AI summaries,
  AI-summary review list/digest, EBF evidence-gap analysis, CIDS Essential
  export (six signed input views, sorted `kokonut:sourceViews` union,
  `kokonut:propertySourceViews` map, separate `source_scope.property_source_records`
  sidecar capped at 50 rows per property, canonical SHA-256 digest binding
  JSON-LD to the sidecar; digest is neither a signature nor retained content
  snapshot) and Delphi facilitation summary (consent and minimum-panel privacy
  thresholds; no participant identity, free text or participant-level rows).
- `docs/refactor/agent-task-attribution-inventory.md` records operator
  attribution for AI-summary drafts/requests, Delphi recommendation drafts,
  consent-gated pseudonymous minority-report submission, operator review
  ledgers, fail-closed legacy Delphi CLI/direct services, absence of a generic
  `agent_task` OIDC route, and receipt-gated worker CLI persistence; it does
  not claim automatic dispatch, worker credential provisioning, live OIDC or
  human attribution for CLI/scheduled runs.
- `docs/refactor/agent-write-boundary-inventory.json` is a static literal-SQL
  inventory of Gateway receipt creator, worker receipt verifier, review
  projection and draft functions; dynamic SQL and runtime privileges require
  separate review.

## Current ICP coverage vs legacy reference

| Surface | Current ICP coverage | Legacy reference (exact sources) | Status under OD-04 |
|---|---|---|---|
| Agent registry / delegation / tasks / actions | Core `AgentRegistration`/`AgentManifest`/closed capabilities; controller-only registration, self-grant denial, status transitions, subset/expiry/revocation delegation checks, non-widening/non-renewal, task Draft/Submitted/Accepted/Rejected with human review, append-only `AgentAction`, provenance/digests, replay/conflict, paging, audit, cross-tenant and upgrade tests; `rust/crates/kokonut-agent`; `/ops/agents` | `services/agents/*` runtime/manifests/task registry; schemas `350`, `521`–`524`, `529`–`532`, `539`–`543`, `547`–`548`, `578`–`581`, `594`–`598`, `628`, `663`; candidate tests | Current supervised-agent record/lifecycle coverage only; G1/G3 deferred-owner-decision with SA1/SA4 dispositions recorded 25 Dec 2026; SA2 fields explicitly deferred 25 Dec 2026 in [SA2 task/provenance disposition](supervised-agents-sa2-task-provenance-disposition.md); G2 partially-decided with SA3 mapping-only recorded 25 Dec 2026; not reporting parity. |
| Provenance / audit / observability | Core action log, bounded provenance fields and audit; **no external telemetry claim or full row/field-level source footprint**; no reports/dashboards mapping | Provenance/attribution inventories above (12 synthesis workers, deterministic summaries, CIDS export, Delphi aggregate, AI-summary list/digest); `extensions/kokonut-hooks/src/*`, `dashboards/directus/agent-activity.json`, recorded `dashboards/metabase/*` agent/status joins; docs `docs/agent-*.md` | Legacy reference under OD-04; SA5 explicitly owner-deferred 25 Dec 2026 in [SA5 provenance/reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md); G4 deferred-owner-decision; no field/source-digest mapping, telemetry pipeline, dashboard or report parity claim. |
| Analytics / exports / artifacts | Generic `kokonut_analytics` metadata-only primitives only; no agent projection/digest mapping; no binary file generated | Generic `services/export/*` surfaces (`services/export/exporter.py`, `report_generator.py`, `report_snapshot_export.py`, `report_snapshot_export_worker.py`, `artifact_storage.py`); [report snapshot export contract](../report-snapshot-export-contract.md) | Legacy reference; no CSV/binary/PDF/Zip/R2/object write, URL fetch or export-manifest parity. |
| Worker / provider boundary | Deterministic local draft paths only; `kokonut_provider` sandbox-only; no live model/provider authorized; workers/credentials out of ICP scope until separate owner decision | `services/agents/worker_cli.py`, `services/agents/worker_draft.py`, `services/agents/ai_summary.py`, `services/agents/cli.py`, domain agents; legacy worker/LLM/draft pipelines | Legacy reference / owner decision. OD-08 sandbox-only/live-deferred; G2 SA3 mapping-only recorded 25 Dec 2026 (no standalone worker identity/credentials/role template/location grant; worker receipts/history deferred); no live integration/credentials/network/external effect. |
| Browser / source lineage | `/ops/agents` rendered data/role tests (`agentData.test.ts`, `AgentScreen` tests) only; synthetic fixture only | Legacy routes/screens and real source exports (owner-gated/private) | SA6 mapping-only recorded 25 Dec 2026 in [SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md): rendered tests functional only; signed-in Orca capture deferred (OD-02), gate open (G5); synthetic-only (OD-01). |

## Consumer mapping

SA6 consumer/browser mapping-only disposition recorded 25 Dec 2026 in
[SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md):
consumer inventory and rollback checkpoints recorded; all legacy consumers
remain legacy reference/owner-gated; no cutover, migration or deletion
approved; G5 signed-in Orca gate remains open/deferred under OD-02 by owner
acceptance 26 Dec 2026 in
[supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md).

| Consumer | Legacy source files (exact) | Current ICP target / coverage | Recorded retirement action | OD-04 disposition and open owner input |
|---|---|---|---|---|
| Control Plane `/ops/agents` | `AgentScreen.tsx`, `agentData.ts` | Same ICP route using core agent registry/delegation/task methods | retain as reference | Retained reference; rendered tests functional evidence only; signed-in Orca capture open (G5/OD-02); owner acceptance keeping G5 open/deferred recorded 26 Dec 2026 in [supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md); no browser acceptance or UI cutover. |
| Legacy agent runtime | `services/agents/base.py`, domain agents in `services/agents/`, `services/agents/manifest.py`, `services/agents/safety.py`, `services/agents/task_registry.py`, `services/agents/tasks.py` | Core supervised-agent registry, closed capabilities, tasks/actions, human review | owner decision | Retained reference until owner defines agent-domain retirement scope; no migration/deletion/parity. |
| Agent workers | `services/agents/worker_cli.py`, `services/agents/worker_draft.py`, `services/agents/ai_summary.py`, domain agents; legacy LLM/draft pipelines | Deterministic local draft paths; no live model/provider authorized | owner decision | Retained reference; keep workers and credentials out of ICP scope until separate owner decision; OD-08 sandbox-only/deferred; no automatic dispatch or live call. |
| Agent schemas | `schemas/postgres/350_agent_safety_triggers.sql`, `521`–`524`, `529`–`532`, `539`–`543`, `547`–`548`, `578`–`581`, `594`–`598`, `628`, `663` | Core agent records/audit and closed provenance | migrate | Preserve schema/data checkpoint until owner cutover; no schema migration or deletion approved; G1/G3 deferred-owner-decision (SA1/SA4), G2 SA3 mapping recorded, G4 SA5 deferred; consumer cutover open. |
| Gateway/operator agent and worker routes/scopes | `services/gateway/operator_auth.py` and legacy agent/worker routes | Core agent methods and future control-plane route | migrate | Legacy routes/grants under rollback checkpoint; SA3 mapping-only recorded 25 Dec 2026; G2 consumer cutover open; no cutover. |
| Directus hooks / dashboards | `extensions/kokonut-hooks/src/*`, `dashboards/directus/*` (including `agent-activity.json`) | Core agent/audit and control-plane views | owner decision | Legacy reference; optional compatibility layer; no dashboard migration/parity. |
| Metabase dashboards | recorded `dashboards/metabase/*` agent/status joins (no exact agent dashboard file is named in the retirement record) | Analytics projections/audit evidence (unmapped) | owner decision | Legacy reference under OD-04; no dashboard cutover or referenced metric parity. |
| Documentation / provenance inventories | `docs/agent-access.md`, `docs/agent-safety.md`, `docs/agent-workflows.md`, `docs/refactor/agents-domain-rules-reference.md`, `docs/refactor/agent-output-provenance-inventory.md`, `docs/refactor/agent-task-attribution-inventory.md`, `docs/refactor/agent-write-boundary-inventory.json` | Updated ICP agent/task/action contract and audit evidence (not claimed) | retain as reference | Preserve history; update links only after owner review; this mapping does not edit them. |
| Provenance outputs (CIDS, summaries, EBF gap, Delphi summary) | CIDS Essential export views/worker: `schemas/postgres/546_signed_cids_export_source.sql` and `services/agents/cids_agent.py`; `services/agents/ai_summary.py`, `services/agents/ebf_evidence_gap_agent.py`, `services/agents/delphi_facilitator_agent.py`; inventory rows above | Core `AgentAction`/provenance/audit evidence only; no bounded output-field mapping | owner decision | Legacy reference under OD-04/SA5 explicit deferral 25 Dec 2026; no new telemetry pipeline, raw source/participant rows, public projection, dashboard/report generation or external log export; privacy/consent limits preserved. |
| Candidate tests | `tests/test_agent*.py`, `tests/test_agents_base.py`, `tests/test_ebf_agent*.py`, `tests/test_ai_summary_*.py`, `tests/test_agent_worker_*.py` | Rust/PocketIC agent tests, frontend agent tests, synthetic retirement drill | retain as reference | Retained reference; do not delete until the 30-check mapping records disposition. |

## Open owner decisions

1. **OD-04 / SA5 / G4 provenance and reporting selection (answered 25 Dec 2026):**
   SA5 explicit deferral recorded in
   [SA5 provenance/reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md):
   legacy provenance/attribution inventories, provenance outputs, worker
   observability, dashboards and reports remain legacy reference under OD-04;
   core `AgentAction`/provenance/audit evidence remains bounded functional
   evidence only. Any future selection requires a separate owner-approved PR
   naming exact bounded evidence fields, digest semantics, reporting-reader
   scope, privacy/consent limits, fixture and rollback path. No external
   telemetry pipeline, production monitoring, dashboard/report generation, raw
   source/participant rows or external log export is implied.
2. **OD-08 / G2 provider/live-model/worker boundary:** Keep deterministic
   sandbox-only and defer live providers; no live model/provider adapter,
   endpoint, credential/secret, network call or external effect is approved.
   Legacy workers/credentials remain out of ICP scope until a separate
   owner-approved PR supplies the inputs in
   [live-provider-proposal.md](live-provider-proposal.md); legacy adapters/
   workers remain reference with rollback checkpoint.
3. **G1/G2/G3 scope and mapping:** SA3 delegation/operator-scope/worker-
   identity mapping recorded 25 Dec 2026 in
   [role capability mapping](supervised-agents-role-capability-mapping.md)
   (no standalone worker identity model/credentials/role template/location
   grant; worker receipts/attempt history deferred; consumer cutover open).
   SA1 explicit deferral recorded 25 Dec 2026 in
   [SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md)
   (legacy manifests/domain agents/task registry/worker profiles remain legacy
   reference/deferred; three closed capabilities retained; no new capability/
   action/manifest field/worker profile). SA4 mapping/disposition recorded 25
   Dec 2026 in
   [SA4 safety disposition](supervised-agents-sa4-safety-write-boundary-disposition.md)
   (legacy safety policies/collections/triggers/source-reader/write-boundary
   inventory remain legacy reference/deferred; core closed rules/human gates
   unchanged; no new policy/threshold/trigger/role/test ported; G3
   deferred-owner-decision). SA2 explicit deferral recorded 25 Dec 2026 in
   [SA2 task/provenance disposition](supervised-agents-sa2-task-provenance-disposition.md)
   (legacy task/AI-summary/source-reference/result-replay/risk fields remain
   legacy reference/deferred; core AgentTask/AgentProvenance/AgentAction
   unchanged; no new field/type/bounds/digest). No new capability, worker
   identity model, grant or agent-domain retirement is approved.
4. **OD-02 browser / G5 (owner acceptance recorded 26 Dec 2026):** SA6
   mapping-only recorded 25 Dec 2026 in
   [SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md);
   owner acceptance keeping G5 open/deferred under OD-02 recorded 26 Dec 2026
   in
   [supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md):
   rendered `/ops/agents` tests remain functional UI
   evidence only; explicit batch deferral (19 Dec 2026) leaves signed-in Orca
   gate open (G5); no browser acceptance, UI cutover or consumer migration
   claim.
5. **OD-04 privacy/retention:** Reporting-reader/consent/privacy mapping
   (including Delphi participant consent/minimum-panel privacy and CIDS
   sidecar exposure limits) and global analytics/ClickHouse retention/
   legal-hold policy remain owner-input pending; TTL pruning stays disabled;
   no threshold approved; `scripts/check-clickhouse-retention-disposable.py`
   remains reference.
6. **OD-01 source lineage:** Real source exports/checksums/mappings/dry-run/
   apply/rollback remain owner-gated/private; synthetic Adelphi fixture only.
7. **Consumer cutover (SA6 mapping recorded 25 Dec 2026):** SA6 mapping-only
   disposition recorded in
   [SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md):
   per-consumer inventory/rollback mapping recorded; all legacy runtime,
   workers, schemas, routes/scopes, Directus/Metabase, docs/inventories and
   candidate tests remain legacy reference/owner-gated; no cutover,
   migration or deletion approved.

## Explicit non-claims

- No supervised-agent reporting/observability/provenance/dashboard parity,
  field/view/source-digest mapping, populated-output parity or production
  monitoring claim is approved; SA5 explicit deferral recorded 25 Dec 2026
  keeps legacy provenance/observability outputs reference-only. The source
  inventories are source-review maps, not runtime logs, complete provenance
  snapshots or parity proofs.
- No consumer cutover/migration, legacy runtime/worker/schema/route/
  dashboard/script deletion or domain retirement is approved; SA6 mapping-only
  recorded 25 Dec 2026 with all consumers legacy reference/owner-gated;
  **G1/G3/G4 are deferred-owner-decision and G2 is partially-decided with
  SA1/SA2/SA3/SA4/SA5/SA6 dispositions recorded; SA2 fields reference-only;
  G5 remains open/deferred under OD-02 by owner acceptance 26 Dec 2026;
  rendered tests functional only; no browser acceptance or UI cutover**.
- No external telemetry pipeline, production monitoring deployment, raw
  source/participant rows, participant/operator identity exposure, external
  log export, new dashboard/report, public projection or binary media/CSV/
  PDF/Zip/JSON artifact generation, URL fetch, R2/object write or CID
  behavior change is approved.
- No ClickHouse TTL pruning, retention/legal-hold threshold or
  reporting-reader/consent/privacy rule is approved.
- No live model/provider, network call, credential/worker provisioning,
  automatic dispatch, external effect or autonomous verify/publish/approve/
  spend/elevate is approved or claimed (OD-08).
- No real source export/private data, production deployment/acceptance or
  browser acceptance is claimed (OD-01/OD-02).