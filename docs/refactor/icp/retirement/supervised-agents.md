# Domain retirement evidence: Supervised agents

## Status

- Status: evidence-collection
- Owner decision: pending
- Last evidence head: pending

## Scope and source lineage

- Domain: Supervised agents
- Legacy source: `services/agents/*` (agent base/runtime, manifests, safety,
  task registry/tasks, worker CLI/draft, AI summary and domain agents),
  agent/worker schemas `schemas/postgres/350_agent_safety_triggers.sql`,
  `521`–`524`, `529`–`532`, `539`–`543`, `547`–`548`, `578`–`581`,
  `594`–`598`, `628`, `663`; seeds `schemas/seeds/013_pilot_registry_mrv_agents.sql`;
  Gateway/operator agent/worker routes and operator auth scopes; agent output
  provenance/attribution inventories in `docs/refactor/agent-*`; docs
  `docs/agent-access.md`, `docs/agent-safety.md`, `docs/agent-workflows.md`,
  `docs/refactor/agents-domain-rules-reference.md`; dashboards/Directus
  views; candidate tests `tests/test_agent*.py`,
  `tests/test_agents_base.py`, `tests/test_ebf_agent*.py`,
  `tests/test_ai_summary_*.py`, `tests/test_agent_worker_*.py`.
- ICP source: `kokonut_core` supervised-agent registry, delegations, tasks,
  actions, and human review methods (`register_agent`, `get_agent`,
  `list_agents`, `revoke_agent_registration`, `delegate_agent_capabilities`,
  `revoke_agent_delegation`, `list_agent_delegations`, `create_agent_task`,
  `get_agent_task`, `list_agent_tasks`, `submit_agent_task`,
  `accept_agent_task`, `reject_agent_task`, `list_agent_actions`); pure
  `rust/crates/kokonut-agent`; closed capability enum
  (`GovernanceSnapshotRead`, `GovernanceDraft`, `GovernanceDraftSubmit`);
  Control Plane `/ops/agents` (`AgentScreen.tsx`, `agentData.ts`,
  `agentData.test.ts`); tests in
  `rust/canisters/kokonut-core/tests/upgrade_persistence.rs` (agent registry,
  delegation, task, action, human review suites).
- Source lineage: synthetic fixture only
  (`tests/fixtures/icp-retirement/adelphi/supervised-agents.json`); real legacy
  source version/checksum/row count and mapping require separate owner input.

## Parity matrix

| Property | Status | Evidence | Gap |
|---|---|---|---|
| Agent registry and manifest | partial | Core `AgentRegistration`/`AgentManifest`/closed capabilities/status; controller-only registration, self-grant denial, status transitions, replay/conflict, cross-tenant tests | G1: legacy agent manifests, domain-specific agent modules, task registry, and worker profiles are not mapped to ICP closed capabilities; legacy scope is much broader than the three core capabilities |
| Delegation subset/expiry/revocation | covered | Core delegation validates subset of manifest capabilities, bounded expiry, revocation, non-widening/non-renewal, registered-agent denial, replay/conflict, paging, cross-tenant controls; tests cover | G2: legacy delegation/operator-scope and worker-identity models need mapping and consumer cutover |
| Task and action lifecycle | partial | Core agent task Draft/Submitted/Accepted/Rejected with human review, append-only actions, provenance/digests, replay/conflict, paging, audit and upgrade persistence; tests cover | G1/G3: legacy agent task/ai-summary draft, worker-run/replay attribution, source-reference isolation, and structured-result replay fields are not fully mapped to core task/action records |
| Human review and agent safety | covered | Core human accept/reject separation, closed action vocabulary, registered-agent rejection from domain delegation/actions, no autonomous verify/publish/attest/approve/spend/elevate; tests cover | G3: legacy safety trigger/worker/source-reader policy and legacy agent write-boundary inventory need disposition against core rules |
| Replay, idempotency, conflict | covered | Core agent receipt replay/conflict tests; synthetic import drill covers deterministic dry-run replay and changed-payload replay-key change | — |
| Paging and bounded queries | covered | Agent/delegation/task/action cursor and limit tests | — |
| Audit and cross-tenant denial | covered | Agent action log, audit actions, cross-tenant denial paired with positive controls, controller/agent role separation tests | — |
| Reporting/observability/provenance | partial | Core action log/provenance fields and audit; no external telemetry claim | G4: legacy agent output provenance/attribution inventories, dashboards, and worker observability are not mapped to ICP reporting/audit evidence |
| Upgrade, recovery, and budget | covered | Agent state/upgrade persistence tests; core artifact 4085.0 KiB < 4096 KiB; production restore/canary remain owner-gated | — |
| Browser/user workflow | partial | `/ops/agents` rendered data/role tests (`agentData.test.ts`, AgentScreen tests); no signed-in Orca capture | G5: signed-in Orca browser pass and agent owner/reviewer workflow capture remain open |

## Consumer inventory

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Control Plane `/ops/agents` (`AgentScreen.tsx`, `agentData.ts`) | `kokonut_core` agent registry/delegation/task methods | Same ICP route | retain as reference | Legacy candidate remains available for comparison |
| Legacy agent runtime (`services/agents/base.py`, domain agents, `manifest.py`, `safety.py`, `task_registry.py`, `tasks.py`) | Legacy Python agent framework/manifests and task registry | Core supervised-agent registry, closed capabilities, tasks/actions, human review | owner decision | Retain legacy agent services until owner defines agent-domain retirement scope |
| Agent workers (`services/agents/worker_cli.py`, `worker_draft.py`, `ai_summary.py`) | Legacy worker/LLM/draft pipelines | Deterministic local draft paths; no live model/provider authorized | owner decision | Keep workers and credentials out of ICP scope until separate owner decision |
| Agent schemas (`schemas/postgres/350`, `521`–`598`, `628`, `663`) | Legacy agent safety, AI summary drafts, source references, worker identities, action log | Core agent records/audit and closed provenance | migrate | Preserve schema/data checkpoint until owner cutover |
| Gateway/operator agent and worker routes/scopes | OIDC route-scoped operator/agent/worker access | Core agent methods and future control-plane route | migrate | Retain legacy routes and grants under rollback checkpoint |
| Directus hooks/dashboards (`extensions/kokonut-hooks/src/*`, `dashboards/directus/*`) | Directus agent/extension views and hooks | Core agent/audit and control-plane views | owner decision | Optional compatibility layer; retain reference |
| Metabase dashboards (`dashboards/metabase/*` agent/status joins) | PostgreSQL agent/worker reads | Analytics projections/audit evidence | owner decision | Retain reference until reporting parity |
| Documentation/provenance inventories (`docs/agent-*.md`, `docs/refactor/agent-*`) | Legacy agent contracts, output provenance, task attribution, write boundaries | Updated ICP agent/task/action contract and audit evidence | retain as reference | Preserve history; update links only after owner review |
| Candidate tests (`tests/test_agent*.py`, `tests/test_agents_base.py`, `tests/test_ebf_agent*.py`, `tests/test_agent_worker_*.py`) | Python agent/worker acceptance checks | Rust/PocketIC agent tests, frontend agent tests, synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

## Synthetic Adelphi import evidence

- Fixture path: `tests/fixtures/icp-retirement/adelphi/supervised-agents.json`
- Synthetic source id: `synthetic-adelphi-supervised-agents`
- Synthetic source version: `1`
- Synthetic checksum: `768e09b6e499364d2bb4fe5d5f8d4289272b00f32da51990dcc004a6da3f701c`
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
and double-rollback refusal using `ImportStore`. Core agent registry/delegation/
task/action tests prove replay/conflict, human review, cross-tenant isolation,
paging, audit, and upgrade persistence. This is not production rollback
evidence; owner backup/restore and rollback window remain prerequisites for
cutover.

## Gap register

| Gap | Blocking | Status | Link or owner decision |
|---|---|---|---|
| G1: Legacy domain agents, manifests, task registry, and worker profiles not mapped to ICP closed capabilities/task/action records | yes | open | Owner agent-domain scope decision and gap-fix PRs |
| G2: Legacy delegation/operator-scope and worker-identity models need capability/consumer cutover mapping | yes | open | Pending consumer cutover mapping; OD-08 sandbox-only/live-deferred; legacy adapters reference with rollback checkpoint; future live work needs separate owner-approved PR with inputs in ../live-provider-proposal.md; no live acceptance ([live-provider-proposal.md](../live-provider-proposal.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-08) |
| G3: Legacy safety trigger/worker/source-reader policy and agent write-boundary inventory need disposition against core rules | yes | open | Owner/domain safety review and gap-fix PR |
| G4: Legacy agent output provenance/attribution, worker observability, and dashboard/report evidence not mapped to ICP audit/reporting | yes | open | Pending gap-fix PR and owner reporting scope; OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-supervised-agents.md](../reporting-consumer-mapping-supervised-agents.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; SA5 legacy provenance/observability/reporting reference remains; open owner inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and selected provenance/report/dashboard/projection/digest mapping remain pending |
| G5: Signed-in Orca browser pass and `/ops/agents` owner/reviewer workflow capture remain open | yes | open | Owner browser pass / explicit acceptance of gate open; OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02 and [browser-acceptance-runbook.md](../browser-acceptance-runbook.md) |

## Evidence

- Commands: `cargo test --locked -p kokonut-core --test upgrade_persistence`;
  `cargo test --locked -p kokonut-agent`;
  `cargo test --locked -p kokonut-import --test retirement_fixtures`;
  `python3 scripts/check_icp_retirement_evidence.py`;
  `python3 scripts/icp_retirement_fixtures.py --check`; frontend
  `cd apps/frontend && npm test` and typecheck/lint/build.
- Artifact budget: 4096 KiB unchanged; core 4085.0 KiB (11.0 KiB headroom);
  refresh at merged domain head.
- Browser/role evidence: rendered agent tests exist; signed-in Orca capture
  is open (G5).
- Candid/bindings reproduction: `python3 scripts/check_icp_contract.py` (185
  core methods) and `npm run generate:icp-bindings` diff gate; no Candid method
  changes in this evidence PR.

## Owner decision

Recorded batch dispositions (owner decision remains pending; gap statuses/blocking unchanged; G1–G3 stay open owner-scope decisions):
- OD-01: OD-01 synthetic-only batch disposition; real exports/checksums/mappings/dry-run/apply/reconciliation/rollback remain owner-gated/private ([owner-decision-packet.md](../owner-decision-packet.md) OD-01).
- OD-02: OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02, [browser-acceptance-runbook.md](../browser-acceptance-runbook.md)).
- OD-04: OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-supervised-agents.md](../reporting-consumer-mapping-supervised-agents.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-04). SA5 legacy provenance/observability/reporting reference remains; open owner inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and selected provenance/report/dashboard/projection/digest mapping remain pending.
- OD-08: External-effect/live-model/worker-credential references remain OD-08 sandbox-only/live-deferred; legacy adapters reference with rollback checkpoint; future live work needs separate owner-approved PR with inputs in ../live-provider-proposal.md; no live acceptance ([live-provider-proposal.md](../live-provider-proposal.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-08); legacy adapters/workers remain reference with rollback checkpoint and no live acceptance.

<pending: proceed / repeat-evidence / defer / stop — owner only>
