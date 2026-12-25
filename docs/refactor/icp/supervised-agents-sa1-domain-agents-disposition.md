# Supervised agents SA1 legacy agents, manifests and task disposition (G1)

**Status:** owner-selected SA1 explicit deferral recorded 25 Dec 2026;
**docs-only disposition — no new agent capability, action type, manifest field,
task/action implementation, worker profile, code/schema/Candid/Wasm change,
migration, consumer cutover, legacy deletion or domain retirement is
implemented or approved.** Supervised agents remains evidence-collection /
owner decision pending.

Source basis: [supervised agents retirement](retirement/supervised-agents.md)
G1, [incremental scope](incremental-scope-supervised-agents.md),
[role capability mapping](supervised-agents-role-capability-mapping.md),
[SA3 identity mapping](supervised-agents-role-capability-mapping.md),
[SA5 reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md),
`services/agents/*` (base/runtime, manifests, safety, task registry/tasks,
worker CLI/draft, AI summary and domain agents),
`schemas/postgres/350`, `521`–`598`, `628`, `663`,
`docs/agent-access.md`, `docs/agent-safety.md`, `docs/agent-workflows.md`,
`docs/refactor/agents-domain-rules-reference.md`,
`docs/refactor/agent-task-attribution-inventory.md`,
`rust/crates/kokonut-agent/src/lib.rs`, and supervised-agent methods in
`rust/canisters/kokonut-core/src/lib.rs`.

## Owner-selected disposition (25 Dec 2026)

Owner selected **SA1 explicit deferral under the closed capability boundary**:
core keeps only its existing three closed capabilities
(`GovernanceSnapshotRead`, `GovernanceDraft`, `GovernanceDraftSubmit`), closed
actions/statuses, bounded manifest and controller/owner-delegation/human-
review model. No legacy domain agent module, legacy manifest field, synthesis
task key, `TASK_CATALOGUE` entry or worker profile is mapped to a new closed
capability, new core task implementation or new action in this slice; all
remain **legacy reference / deferred** under the rollback checkpoint. No new
capability or action is selected; any future mapping or capability addition
requires a separate owner-approved PR naming exact closed semantics, risk,
bounds, tests and privacy/safety review.

| Legacy surface | Source facts | ICP state today | SA1 disposition |
|---|---|---|---|
| Legacy agent framework and domain agent modules (`services/agents/*`: `base.py`, `manifest.py`, `safety.py`, `task_registry.py`, `tasks.py`, `worker_cli.py`, `worker_draft.py`, `ai_summary.py` and domain agents such as bio-factory, capital efficiency, CIDS, commons, Delphi facilitator, EBF calibration/evidence-gap/scorecard, ecological modeling, feedback, GNH, Kokonut Commons, open-source capitalist, organic readiness, regenerator, resilience, wellbeing) | Python read-first synthesis agents, manifests, safety/task registry, deterministic/local worker paths and domain-specific modules | Core `AgentRegistration`/`AgentManifest`, three closed capabilities, task Draft/Submitted/Accepted/Rejected, append-only `AgentAction`, human review and audit | **Legacy reference / deferred:** no domain agent module or framework is mapped to a new capability, core task implementation or action; no module execution or deletion; SA4/G3 safety policy remains open |
| Legacy manifests (`manifest.py`: `agent_name`, `version`, `description`, `inputs`/`outputs`, `pricing`, `marketplace_logic`, CID/hash/local-sha256 metadata) | Legacy manifest metadata is broader than core bounded schema references and closed capabilities | Core `AgentManifest` carries version, non-empty bounded closed capabilities, `input_schema`/`output_schema` `SchemaRef` and bounded `AgentResourceLimits` only | **Legacy reference / deferred:** no mapping of pricing/marketplace/CID/hash/name/description metadata; no arbitrary URLs, tools, code, credentials, model/provider keys, secrets or policy language; no manifest field added |
| Legacy task registry and catalogue (`task_registry.py` synthesis task keys/worker keys, `tasks.py` `TASK_CATALOGUE` descriptions/risk/inputs/outputs/writes/high-risk flags, source-view allowlists/artifact digest logic) | Legacy task catalogue maps synthesis tasks to dedicated worker keys and broad task metadata/source views | Core `AgentTask` carries `task_definition`, `originating_workflow`, digests, bounded draft output/provenance and human review; closed actions only | **Legacy reference / deferred:** no task key, worker-key equality rule, risk/writes/source-view metadata or arbitrary task write target is mapped to core; no automatic dispatch or new task implementation; source/privacy exclusion boundaries preserved (SA5 reporting deferred) |
| Legacy worker profiles and receipt-gated persistence (`worker_cli.py`, `worker_draft.py`, `ai_summary.py` read-only defaults, immutable operator request receipt, deterministic summary types) | Legacy workers run registered synthesis tasks with dedicated credentials and receipt-gated draft writes | Deterministic local draft paths only in core; no worker profile, credential, live model/provider or automatic dispatch; SA3 maps operator/worker identities to no ICP worker identity | **Legacy reference / owner decision:** worker profiles, credentials and live model/LLM pipelines remain out of ICP scope until separate owner decision; OD-08 sandbox-only/live-deferred; SA3 identity mapping and SA6 consumer mapping recorded; no worker profile added |

## Core closed capability relationship

| Core capability / action | Existing bounded use | SA1 relationship |
|---|---|---|
| `GovernanceSnapshotRead` | Bounded governance snapshot read for `create_agent_task` (with `GovernanceDraft`) | No legacy domain-agent task or summary synthesis mapping added |
| `GovernanceDraft` | Bounded deterministic governance draft task in `create_agent_task` | No legacy agent module, manifest task or draft pipeline mapped |
| `GovernanceDraftSubmit` | Bounded submission in `submit_agent_task` | No legacy worker route or worker credential mapped |
| Closed `AgentActionType` (`TaskCreated`, `DraftGenerated`, `Submitted`, `HumanAccepted`, `HumanRejected`) | Append-only task/action lifecycle and human review | No new action type selected; no verify/publish/attest/approve/spend/elevate action |

## Out of scope / non-claims

- No new closed capability, action type, manifest field, task registry entry,
  `TASK_CATALOGUE` entry, worker profile, worker credential, live model/
  provider, automatic dispatch, arbitrary tools/URLs/code, policy language or
  source-view expansion is added, approved or implied.
- No code, schema/migration, Candid/bindings, contract, new core field/method,
  Wasm change, data migration, consumer cutover, legacy deletion or domain
  retirement is implemented; OD-08 remains sandbox-only/live-deferred, OD-04
  remains mapping-docs-only, OD-02 Orca gate open and OD-01 synthetic-only.
- Controller/registered-agent separation, owner-only delegation subset/
  expiry/revocation/non-widening/non-renewal/self-grant denial, registered-
  agent rejection, human `ReviewGovernance` review separation and no autonomous
  verify/publish/attest/approve/spend/elevate authority remain unchanged.
- Supervised agents remains evidence-collection / owner decision pending; SA1
  deferral leaves G1 deferred-owner-decision, G2 partially-decided (SA3), G4
  deferred-owner-decision (SA5), G3/SA4 safety open and G5 open (SA6 mapping
  recorded); no domain retired or legacy deleted.
