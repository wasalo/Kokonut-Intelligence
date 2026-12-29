# Domain retirement evidence: Supervised agents

## Status

- Status: evidence-collection
- Owner decision: pending
- Last evidence head: pending

**Owner update (25 Dec 2026, Phase 8 Wave 5 SA3):** owner selected the SA3
mapping-only disposition in
[role capability mapping](../supervised-agents-role-capability-mapping.md):
legacy location-scoped `ai_summary:draft`/`ai_summary:review` operator routes
map to existing controller-registered agent principal plus owner-granted
delegation (`GovernanceSnapshotRead` + `GovernanceDraft`/`GovernanceDraftSubmit`)
and `ReadGovernance`/`ReviewGovernance` human review with self-review denial;
legacy worker source identities/readers, `worker_principal`/`worker_credential`/
`worker_scope_grant` contexts, worker CLI receipt-gated writes and worker task
attribution/request/result receipt tables have no ICP capability or worker
identity mapping and remain legacy reference/deferred. No standalone external
worker identity model, worker credentials/principal record, role template or
location-scoped grant is added; worker receipts/attempt history remain
deferred. **SA5 explicit deferral recorded 25 Dec 2026** in
[SA5 provenance/reporting disposition](../supervised-agents-sa5-provenance-reporting-disposition.md):
legacy provenance/observability/dashboard/report outputs remain legacy
reference under OD-04 with no telemetry pipeline, field/source-digest mapping
or reporting parity; G4 is deferred-owner-decision. **SA6 consumer/browser
mapping-only recorded 25 Dec 2026** in
[SA6 consumer/browser disposition](../supervised-agents-sa6-consumer-browser-disposition.md):
consumer inventory and rollback checkpoints recorded; all legacy consumers
remain legacy reference/owner-gated under rollback checkpoint; no cutover,
migration or deletion; G5 signed-in Orca gate remains open under OD-02 (no
browser acceptance claim). **SA1 legacy agents/manifests/task registry/worker
profile explicit deferral recorded 25 Dec 2026** in
[SA1 domain agents disposition](../supervised-agents-sa1-domain-agents-disposition.md):
legacy domain agents/manifests/task registry/worker profiles remain legacy
reference/deferred; core retains only the three closed capabilities; no new
capability/action/manifest field/worker profile selected. **SA4
mapping/disposition recorded 25 Dec 2026** in
[SA4 safety disposition](../supervised-agents-sa4-safety-write-boundary-disposition.md):
legacy HIGH_RISK_ACTIONS/GOVERNED_COLLECTIONS/draftable exceptions/EBF cap/
assert_agent_safety triggers/source-reader policies/Directus roles/write-
boundary inventory remain legacy reference/deferred; core closed
capabilities/actions, human ReviewGovernance review, registered-agent denial
and no autonomous verify/publish/attest/approve/spend/elevate remain
unchanged; no new safety policy/threshold/trigger/role/test ported; G3
deferred-owner-decision. **SA2 task/provenance fields explicit deferral
recorded 25 Dec 2026** in
[SA2 task/provenance disposition](../supervised-agents-sa2-task-provenance-disposition.md):
legacy source tables/views/scopes, model_version/confidence, content
hash/length/CID, worker-run/task attribution and request receipts, structured-
result/raw result/replay payloads and task risk/writes/high-risk/legacy
lifecycle metadata remain legacy reference/deferred; core
AgentTask/AgentProvenance/AgentAction keep existing bounded fields/digests/
closed actions; no new field/type/bounds/digest or schema/Candid/Wasm change.
G2 is partially-decided with consumer cutover mapping recorded; G1/G3/G4 are
deferred-owner-decision; G5 remains open under OD-02; OD-08 keeps
sandbox-only/live-deferred and OD-04 keeps mapping docs only. Supervised agents
remains evidence-collection / owner decision pending.

**Owner update (26 Dec 2026, Phase 8 Wave 5 G5):** owner acceptance keeping G5
open/deferred under OD-02 recorded in
[supervised agents G5 browser acceptance disposition](../supervised-agents-g5-browser-acceptance-disposition.md):
SA6 consumer/browser mapping and rollback checkpoint remain in force; rendered
`/ops/agents` tests remain functional UI evidence only;
no signed-in Orca capture, browser acceptance, UI/consumer cutover, migration
or legacy deletion; G5 remains open/blocking under OD-02; G1/G2/G3/G4 statuses
unchanged.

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
| Agent registry and manifest | partial | Core `AgentRegistration`/`AgentManifest`/closed capabilities/status; controller-only registration, self-grant denial, status transitions, replay/conflict, cross-tenant tests | G1: SA1 explicit deferral recorded 25 Dec 2026 in [SA1 domain agents disposition](../supervised-agents-sa1-domain-agents-disposition.md) — legacy agent manifests, domain modules, task registry and worker profiles remain legacy reference/deferred; core retains only the three closed capabilities; no new capability/action/manifest field/worker profile |
| Delegation subset/expiry/revocation | covered | Core delegation validates subset of manifest capabilities, bounded expiry, revocation, non-widening/non-renewal, registered-agent denial, replay/conflict, paging, cross-tenant controls; tests cover | G2: SA3 mapping-only recorded 25 Dec 2026 in [role capability mapping](../supervised-agents-role-capability-mapping.md) — legacy ai_summary draft/review scopes, worker source identities/readers, worker CLI receipt-gated writes and worker task attribution/request/result receipts map to existing controller/owner-delegation/human-review capabilities; no standalone worker identity model, worker credentials/principal record, role template or location grant; worker receipts/attempt history deferred; consumer cutover remains open |
| Task and action lifecycle | partial | Core agent task Draft/Submitted/Accepted/Rejected with human review, append-only actions, provenance/digests, replay/conflict, paging, audit and upgrade persistence; tests cover | G1: SA1 explicit deferral recorded 25 Dec 2026 in [SA1 domain agents disposition](../supervised-agents-sa1-domain-agents-disposition.md) (legacy task registry/catalogue/domain agents/manifests deferred); SA2: explicit deferral recorded 25 Dec 2026 in [SA2 task/provenance disposition](../supervised-agents-sa2-task-provenance-disposition.md) — legacy task/ai-summary draft, worker-run/replay attribution, source-reference isolation and structured-result replay fields remain legacy reference/deferred; core AgentTask/AgentProvenance/AgentAction unchanged |
| Human review and agent safety | covered | Core human accept/reject separation, closed action vocabulary, registered-agent rejection from domain delegation/actions, no autonomous verify/publish/attest/approve/spend/elevate; tests cover | G3: SA4 mapping/disposition recorded 25 Dec 2026 in [SA4 safety disposition](../supervised-agents-sa4-safety-write-boundary-disposition.md) — legacy safety policies/collections/triggers/source-reader/write-boundary inventory remain legacy reference/deferred; core closed capabilities/actions and human gates unchanged; no new policy/threshold/trigger/role/test ported |
| Replay, idempotency, conflict | covered | Core agent receipt replay/conflict tests; synthetic import drill covers deterministic dry-run replay and changed-payload replay-key change | — |
| Paging and bounded queries | covered | Agent/delegation/task/action cursor and limit tests | — |
| Audit and cross-tenant denial | covered | Agent action log, audit actions, cross-tenant denial paired with positive controls, controller/agent role separation tests | — |
| Reporting/observability/provenance | partial | Core action log/provenance fields and audit; no external telemetry claim | G4: SA5 explicit deferral recorded 25 Dec 2026 in [SA5 provenance/reporting disposition](../supervised-agents-sa5-provenance-reporting-disposition.md) — legacy agent output provenance/attribution inventories, provenance outputs, dashboards and worker observability remain legacy reference under OD-04; core AgentAction/provenance/audit bounded evidence only; no telemetry pipeline or reporting parity |
| Upgrade, recovery, and budget | covered | Agent state/upgrade persistence tests; owner-approved 8192 KiB core budget; reviewed-head CI manifest at #517 (`6149f152`, run `52468058346`) core 5,270,612 bytes / 5147.1 KiB (3044.9 KiB headroom; 264 methods); production restore/canary remain owner-gated | — |
| Browser/user workflow | partial | `/ops/agents` rendered data/role tests (`agentData.test.ts`, AgentScreen tests); no signed-in Orca capture | G5: SA6 consumer/browser mapping-only recorded 25 Dec 2026 in [SA6 consumer/browser disposition](../supervised-agents-sa6-consumer-browser-disposition.md) — consumer inventory/rollback checkpoints recorded; rendered tests functional UI evidence only; owner acceptance keeping G5 open/deferred under OD-02 recorded 26 Dec 2026 in [supervised agents G5 browser acceptance disposition](../supervised-agents-g5-browser-acceptance-disposition.md); signed-in Orca browser pass and agent owner/reviewer workflow capture remain open; no browser acceptance or UI/consumer cutover |

## Consumer inventory

SA6 consumer/browser mapping-only disposition recorded 25 Dec 2026 in
[SA6 consumer/browser disposition](../supervised-agents-sa6-consumer-browser-disposition.md):
the inventory and rollback checkpoints below are mapped; all legacy consumers
remain legacy reference/owner-gated under the rollback checkpoint; no cutover,
migration or deletion is approved; G5 signed-in Orca capture remains open
under OD-02. Owner acceptance keeping G5 open/deferred recorded 26 Dec 2026 in
[supervised agents G5 browser acceptance disposition](../supervised-agents-g5-browser-acceptance-disposition.md):
rendered `/ops/agents` tests remain functional evidence only; no browser
acceptance, UI cutover or consumer migration.

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Control Plane `/ops/agents` (`AgentScreen.tsx`, `agentData.ts`) | `kokonut_core` agent registry/delegation/task methods | Same ICP route | retain as reference | Legacy candidate remains available for comparison |
| Legacy agent runtime (`services/agents/base.py`, domain agents, `manifest.py`, `safety.py`, `task_registry.py`, `tasks.py`) | Legacy Python agent framework/manifests and task registry | Core supervised-agent registry, closed capabilities, tasks/actions, human review | owner decision | Retain legacy agent services until owner defines agent-domain retirement scope |
| Agent workers (`services/agents/worker_cli.py`, `worker_draft.py`, `ai_summary.py`) | Legacy worker/LLM/draft pipelines | Deterministic local draft paths; no live model/provider authorized | owner decision | Keep workers and credentials out of ICP scope until separate owner decision |
| Agent schemas (`schemas/postgres/350`, `521`–`598`, `628`, `663`) | Legacy agent safety, AI summary drafts, source references, worker identities, action log | Core agent records/audit and closed provenance | migrate | Preserve schema/data checkpoint until owner cutover; G2 SA3 mapping recorded, consumer cutover open |
| Gateway/operator agent and worker routes/scopes | OIDC route-scoped operator/agent/worker access | Core agent methods and future control-plane route | migrate | Retain legacy routes and grants under rollback checkpoint; SA3 mapping-only recorded 25 Dec 2026, G2 consumer cutover open |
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
| G1: Legacy domain agents, manifests, task registry, and worker profiles not mapped to ICP closed capabilities/task/action records | yes | deferred-owner-decision | SA1 explicit deferral recorded 25 Dec 2026 in [SA1 domain agents disposition](../supervised-agents-sa1-domain-agents-disposition.md): legacy domain agents/manifests/task registry/worker profiles remain legacy reference/deferred; core retains only three closed capabilities and closed actions; no new capability/action/manifest field/worker profile; future mapping/new capability requires separate owner-approved PR naming exact closed semantics, risk, bounds, tests and privacy/safety review |
| G2: Legacy delegation/operator-scope and worker-identity models need capability/consumer cutover mapping | yes | partially-decided | SA3 mapping-only disposition recorded 25 Dec 2026 in [role capability mapping](../supervised-agents-role-capability-mapping.md): legacy ai_summary draft/review scopes, worker source identities/readers, worker CLI receipt-gated writes, worker_principal/credential/scope-grant contexts and worker task attribution/request/result receipts map to existing controller/owner-delegation/human-review capabilities; no standalone worker identity model, worker credentials/principal record, role template or location grant; worker receipts/attempt history deferred; consumer cutover remains open; OD-08 sandbox-only/live-deferred; future live work needs separate owner-approved PR with inputs in ../live-provider-proposal.md; no live acceptance ([live-provider-proposal.md](../live-provider-proposal.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-08) |
| G3: Legacy safety trigger/worker/source-reader policy and agent write-boundary inventory need disposition against core rules | yes | deferred-owner-decision | SA4 mapping/disposition recorded 25 Dec 2026 in [SA4 safety disposition](../supervised-agents-sa4-safety-write-boundary-disposition.md): legacy HIGH_RISK_ACTIONS/GOVERNED_COLLECTIONS/draftable exceptions/EBF cap/assert_agent_safety triggers/source-reader policies/Directus roles/write-boundary inventory remain legacy reference/deferred; core closed capabilities/actions, human ReviewGovernance review, registered-agent denial and no autonomous verify/publish/attest/approve/spend/elevate unchanged; no new safety policy/threshold/trigger/role/runtime privilege/test ported; future bounded safety rule/test requires separate owner-approved safety review PR |
| G4: Legacy agent output provenance/attribution, worker observability, and dashboard/report evidence not mapped to ICP audit/reporting | yes | deferred-owner-decision | SA5 explicit deferral recorded 25 Dec 2026 in [SA5 provenance/reporting disposition](../supervised-agents-sa5-provenance-reporting-disposition.md): legacy provenance/observability/dashboard/report outputs remain legacy reference, no telemetry pipeline or reporting parity; future selection requires separate owner-approved PR naming exact outputs/fields/digests/privacy/consent/reporting-reader/retention/fixture/rollback. OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-supervised-agents.md](../reporting-consumer-mapping-supervised-agents.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; SA5 is explicitly deferred (no provenance/dashboard/report outputs selected); remaining OD-04 open inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and any future selected provenance/report/dashboard/projection/digest mapping remain pending |
| G5: Signed-in Orca browser pass and `/ops/agents` owner/reviewer workflow capture remain open | yes | open | Owner acceptance keeping G5 open/deferred under OD-02 recorded 26 Dec 2026 in [supervised agents G5 browser acceptance disposition](../supervised-agents-g5-browser-acceptance-disposition.md): SA6 consumer/browser mapping and rollback checkpoint unchanged (all consumers legacy reference/owner-gated; no cutover/deletion); rendered `/ops/agents` tests functional UI evidence only; no signed-in Orca capture, browser acceptance, screenshot/interaction assertion, human passkey/biometric pass or UI/consumer cutover; OD-02 explicit batch deferral 19 Dec 2026; gate stays open; future acceptance/cutover requires separate owner-approved PR or owner-run signed-in pass. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02, [browser-acceptance-runbook.md](../browser-acceptance-runbook.md) |

## Evidence

- Commands: `cargo test --locked -p kokonut-core --test upgrade_persistence`;
  `cargo test --locked -p kokonut-agent`;
  `cargo test --locked -p kokonut-import --test retirement_fixtures`;
  `python3 scripts/check_icp_retirement_evidence.py`;
  `python3 scripts/icp_retirement_fixtures.py --check`; frontend
  `cd apps/frontend && npm test` and typecheck/lint/build.
- SA3 mapping evidence (25 Dec 2026, docs-only): owner disposition in
  [role capability mapping](../supervised-agents-role-capability-mapping.md)
  records operator/worker identity and delegation mapping with no standalone
  worker identity model/credentials/role template/location grant and defers
  worker receipts/attempt history; consumer cutover remains open.
- SA5 reporting/provenance evidence (25 Dec 2026, docs-only): owner explicit
  deferral in
  [SA5 provenance/reporting disposition](../supervised-agents-sa5-provenance-reporting-disposition.md)
  keeps legacy provenance/attribution inventories, provenance outputs, worker
  observability, dashboards and reports as legacy reference under OD-04; no
  telemetry pipeline, field/source-digest mapping, populated-output parity,
  dashboard/report migration or retention/TTL change is added.
- SA6 consumer/browser evidence (25 Dec 2026, docs-only): owner mapping-only
  disposition in
  [SA6 consumer/browser disposition](../supervised-agents-sa6-consumer-browser-disposition.md)
  records consumer inventory/rollback checkpoints with all legacy consumers
  reference/owner-gated, rendered `/ops/agents` tests as functional UI
  evidence, no consumer cutover/migration/deletion and G5 signed-in Orca gate
  open under OD-02.
- G5 browser acceptance evidence (26 Dec 2026, docs-only): owner acceptance in
  [supervised agents G5 browser acceptance disposition](../supervised-agents-g5-browser-acceptance-disposition.md)
  keeps G5 open/deferred under OD-02; rendered `/ops/agents` tests remain
  functional UI evidence only; no browser
  acceptance, UI cutover, consumer migration/deletion or domain retirement.
- SA1 domain-agent evidence (25 Dec 2026, docs-only): owner explicit deferral
  in
  [SA1 domain agents disposition](../supervised-agents-sa1-domain-agents-disposition.md)
  keeps legacy domain agent modules, manifests, synthesis task keys/
  `TASK_CATALOGUE` entries and worker profiles as legacy reference/deferred;
  core retains only the three closed capabilities/actions, bounded manifest
  and worker profiles remain outside ICP scope; no new capability/action/
  manifest field or live model/provider.
- SA4 safety/write-boundary evidence (25 Dec 2026, docs-only): owner
  mapping/disposition in
  [SA4 safety disposition](../supervised-agents-sa4-safety-write-boundary-disposition.md)
  maps legacy HIGH_RISK_ACTIONS to no core agent action and defers legacy
  collections/draftable exceptions/EBF cap/triggers/source-reader policies/
  Directus roles/write-boundary inventory as legacy reference; core closed
  capabilities/actions and human gates unchanged, no new policy/threshold/
  trigger/role/test ported.
- SA2 task/provenance evidence (25 Dec 2026, docs-only): owner explicit
  deferral in
  [SA2 task/provenance disposition](../supervised-agents-sa2-task-provenance-disposition.md)
  keeps legacy source tables/views/scopes, model_version/confidence, content
  hash/length/CID, worker-run/request receipts, structured-result/raw result/
  replay payloads and task risk/writes/high-risk/legacy lifecycle metadata as
  legacy reference; core AgentTask/AgentProvenance/AgentAction unchanged, no
  new field/type/bounds/digest or schema/Candid/Wasm change.
- Artifact budget (current reviewed-head reference): owner-approved 8192 KiB
  core budget; reviewed-head CI manifest at #517 (`6149f152`, run
  `52468058346`) is **5,270,612 bytes / 5147.1 KiB** (**3044.9 KiB headroom;
  264 core methods**); production restore/canary remain owner-gated.
- Browser/role evidence: rendered agent tests exist; signed-in Orca capture
  is open (G5).
- Candid/bindings reproduction: `python3 scripts/check_icp_contract.py` (264
  core methods at the #517 reviewed head) and `npm run generate:icp-bindings`
  diff gate; no Candid method
  changes in SA4 mapping/disposition or G5 disposition PRs.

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

Recorded owner scope input (25 Dec 2026, Phase 8 Wave 5): SA3 mapping-only
disposition recorded in
[role capability mapping](../supervised-agents-role-capability-mapping.md):
legacy operator/worker identities, task attribution/request/result receipts
and delegation flows mapped to existing ICP controller/owner-delegation/human-
review capabilities; no standalone external worker identity model, worker
credentials/principal record, role template or location-scoped grant;
worker receipts/attempt history remain deferred; G2 partially-decided with
consumer cutover open; later SA1/SA4/SA6 dispositions record G1/G3 deferred-owner-decision and G5 open under OD-02.

Recorded owner scope input (25 Dec 2026, Phase 8 Wave 5 SA5): explicit
reporting/provenance deferral recorded in
[SA5 provenance/reporting disposition](../supervised-agents-sa5-provenance-reporting-disposition.md):
legacy provenance/observability/dashboard/report outputs remain legacy
reference under OD-04; no telemetry pipeline, field/source-digest mapping,
populated-output parity or reporting/export parity; G4 deferred-owner-decision.

Recorded owner scope input (25 Dec 2026, Phase 8 Wave 5 SA6): consumer/browser
mapping-only disposition recorded in
[SA6 consumer/browser disposition](../supervised-agents-sa6-consumer-browser-disposition.md):
consumer inventory/rollback checkpoints mapped for all legacy consumers; no
cutover/migration/deletion/retirement; rendered tests functional only; G5
signed-in Orca gate remains open under OD-02; no browser acceptance.

Recorded owner scope input (25 Dec 2026, Phase 8 Wave 5 SA1): explicit
deferral recorded in
[SA1 domain agents disposition](../supervised-agents-sa1-domain-agents-disposition.md):
legacy domain agents/manifests/task registry/worker profiles remain legacy
reference/deferred; core retains only three closed capabilities and closed
actions; no new capability/action/manifest field/worker profile; G1
deferred-owner-decision.

Recorded owner scope input (25 Dec 2026, Phase 8 Wave 5 SA4): mapping/
disposition recorded in
[SA4 safety disposition](../supervised-agents-sa4-safety-write-boundary-disposition.md):
legacy safety policies/collections/triggers/source-reader/write-boundary
inventory remain legacy reference/deferred; core closed rules and human gates
unchanged; no new policy/threshold/trigger/role/test ported; G3
deferred-owner-decision.

Recorded owner scope input (25 Dec 2026, Phase 8 Wave 5 SA2): explicit
deferral recorded in
[SA2 task/provenance disposition](../supervised-agents-sa2-task-provenance-disposition.md):
legacy task/AI-summary/source-reference/result-replay/risk fields remain
legacy reference/deferred; core AgentTask/AgentProvenance/AgentAction keep
existing bounded fields/digests/closed actions; no new field/type/bounds/
digest/schema/Candid/Wasm change.

Recorded owner scope input (26 Dec 2026, Phase 8 Wave 5 G5): owner acceptance
keeping G5 open/deferred under OD-02 recorded in
[supervised agents G5 browser acceptance disposition](../supervised-agents-g5-browser-acceptance-disposition.md):
SA6 consumer/browser mapping and rollback checkpoint unchanged; rendered
`/ops/agents` tests functional UI evidence only; no
signed-in Orca browser pass, browser acceptance, screenshot/interaction
assertion, UI/consumer cutover, migration/deletion or legacy retirement; G5
remains open/blocking under OD-02; G1/G2/G3/G4 unchanged.

Recorded batch dispositions (owner decision remains pending; G1/G3/G4 deferred-owner-decision; G2 partially-decided after SA1/SA2/SA3/SA4/SA5/SA6 dispositions; G5 stays open/deferred under OD-02 by owner acceptance 26 Dec 2026 with consumer/browser mapping recorded via SA6):
- OD-01: OD-01 synthetic-only batch disposition; real exports/checksums/mappings/dry-run/apply/reconciliation/rollback remain owner-gated/private ([owner-decision-packet.md](../owner-decision-packet.md) OD-01).
- OD-02: OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open; owner acceptance keeping G5 open/deferred recorded 26 Dec 2026 in [supervised agents G5 browser acceptance disposition](../supervised-agents-g5-browser-acceptance-disposition.md). See [owner-decision-packet.md](../owner-decision-packet.md) OD-02, [browser-acceptance-runbook.md](../browser-acceptance-runbook.md).
- OD-04: OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-supervised-agents.md](../reporting-consumer-mapping-supervised-agents.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-04). SA5 is explicitly deferred (no provenance/dashboard/report outputs selected); remaining OD-04 open inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and any future selected provenance/report/dashboard/projection/digest mapping remain pending.
- OD-08: External-effect/live-model/worker-credential references remain OD-08 sandbox-only/live-deferred; legacy adapters reference with rollback checkpoint; future live work needs separate owner-approved PR with inputs in ../live-provider-proposal.md; no live acceptance ([live-provider-proposal.md](../live-provider-proposal.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-08); legacy adapters/workers remain reference with rollback checkpoint and no live acceptance.

<pending: proceed / repeat-evidence / defer / stop — owner only>
