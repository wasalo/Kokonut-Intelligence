# Supervised agents role/scope → ICP capability mapping (docs-only)

**Status:** documentation-only mapping with owner disposition recorded 25 Dec
2026 (Phase 8 Wave 5 SA3 mapping-only decision). This document maps documented
legacy Supervised agents roles/scopes, operator/worker identities, task
attribution/receipts and delegation flows to existing ICP capabilities; it does
**not** add per-action role templates, location-scoped grants, new agent
capabilities, worker identities/credentials, live model/provider paths, or
remove legacy roles/routes. Supervised agents remains evidence-collection /
owner decision pending; legacy Directus agent roles/hooks, Gateway `ai_summary`
routes, Python agent runtime/workers, manifests, task registry and dashboards
remain legacy reference under the rollback checkpoint until owner cutover. G2
is partially-decided with SA3 mapping-only recorded; G4 is
deferred-owner-decision with SA5 explicit deferral recorded 25 Dec 2026 in
[SA5 provenance/reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md);
G1 is deferred-owner-decision with SA1 explicit deferral recorded 25 Dec 2026
in [SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md)
(legacy domain agents/manifests/task registry/worker profiles remain legacy
reference/deferred; three closed capabilities retained); G3 is deferred-owner-decision with SA4 mapping/disposition recorded 25 Dec 2026
in [SA4 safety disposition](supervised-agents-sa4-safety-write-boundary-disposition.md)
(legacy safety policies/collections/triggers/source-reader/write-boundary
remain legacy reference/deferred; core closed rules/human gates unchanged);
SA2 fields are deferred-owner-decision with explicit deferral recorded 25 Dec
2026 in [SA2 task/provenance disposition](supervised-agents-sa2-task-provenance-disposition.md)
(legacy task/ai-summary/provenance/source-reference/result-replay/risk fields
remain legacy reference; core AgentTask/AgentProvenance/AgentAction
unchanged); SA6 consumer/browser mapping-only recorded 25 Dec 2026 in
[SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md)
(all consumers remain legacy reference/owner-gated under rollback checkpoint;
no cutover/deletion; G5 signed-in Orca gate stays open under OD-02); owner
acceptance keeping G5 open/deferred under OD-02 recorded 26 Dec 2026 in
[supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md)
(rendered `/ops/agents` tests functional evidence only; no browser acceptance
or UI/consumer cutover).

Source basis: [Supervised agents retirement](retirement/supervised-agents.md),
[incremental scope proposal](incremental-scope-supervised-agents.md),
`docs/agent-access.md`, `docs/agent-safety.md`,
`docs/refactor/agents-domain-rules-reference.md`,
`services/gateway/operator_auth.py`,
`extensions/kokonut-hooks/src/roles.ts`,
`extensions/kokonut-hooks/src/agent-safety.ts`,
`services/agents/*` (`base.py`, `manifest.py`, `safety.py`,
`task_registry.py`, `tasks.py`, `worker_cli.py`, `worker_draft.py`,
`ai_summary.py`, domain agents),
`services/common/worker_database.py`,
`schemas/postgres/405_signed_worker_tenant_context.sql`,
`529`, `539`, `547`, `580`–`581`, `594`–`597`, `628`,
`docs/refactor/agent-task-attribution-inventory.md`,
`rust/crates/kokonut-policy/src/lib.rs` (`Capability`,
`capabilities_for`), `rust/crates/kokonut-agent/src/lib.rs`, and supervised-
agent methods in `rust/canisters/kokonut-core/src/lib.rs`
(`upgrade_persistence.rs` agent suites).

## ICP capabilities (existing, unchanged)

- **Owner:** read/write/review organization capabilities plus agent
  controller/owner delegation powers. **Member:** `ReadGovernance` and
  `ReviewGovernance`; no `ManageGovernance`/`ManageRegistry`.
- Registered agents are **not** organization members and gain no membership
  capability (`ReadRegistry`, `ManageRegistry`, `ReviewEvidence`, etc.).
  Registered agents are rejected from domain delegation/actions and
  integration authorization; they cannot verify, publish, attest, approve,
  spend, or elevate.
- Closed agent capability enum: `GovernanceSnapshotRead`, `GovernanceDraft`,
  `GovernanceDraftSubmit`. No other agent capability exists; legacy domain
  manifests/agent modules are not mapped to it (G1).
- Closed agent actions: `TaskCreated`, `DraftGenerated`, `Submitted`,
  `HumanAccepted`, `HumanRejected`; task statuses Draft/Submitted/Accepted/
  Rejected with append-only action log, provenance/digests, audit, paging,
  cross-tenant denial and upgrade persistence.
- Human review (`accept_agent_task`, `reject_agent_task`) requires
  `ReviewGovernance` (owner or member) and rejects self-review when caller
  equals task agent identity. Agent registration is controller-only;
  delegation is organization-owner-only, cannot self-grant/widen/renew, and
  requires subset-of-manifest plus bounded expiry/revocation.
- Core policy has **no location-scoped grant or per-action role-template
  model** unless separately owner-selected. Legacy `ai_summary` operator
  scopes are location-scoped; ICP membership roles are organization-wide and
  registered-agent delegation is per organization/agent with expiry, not a
  location grant.
- Deterministic local draft only; no live model or provider adapter, worker
  credential, or external telemetry is authorized in core.

## Core operation → capability

| Core agent operation | Authority / capability | Effective ICP role or principal |
|---|---|---|
| `register_agent`, `revoke_agent_registration`, `get_agent`, `list_agents` | Controller-only; caller becomes controller; agent principal must be distinct/anonymous-denied | Controller principal (not an org membership capability); no self-registration/self-control |
| `delegate_agent_capabilities`, `revoke_agent_delegation`, `list_agent_delegations` | Organization owner only; delegation subset of manifest with bounded expiry | Organization owner only |
| `create_agent_task` | Active agent delegation for caller with `GovernanceSnapshotRead` + `GovernanceDraft` | Registered agent principal delegated by owner; bounded deterministic governance snapshot/draft only |
| `submit_agent_task` | Active agent delegation for caller with `GovernanceDraftSubmit` | Registered agent principal delegated by owner |
| `get_agent_task`, `list_agent_tasks`, `list_agent_actions` | Task agent itself may read own task via `get_agent_task`; otherwise `ReadGovernance`; list/actions `ReadGovernance` | Owner or member; agent self only for own task |
| `accept_agent_task`, `reject_agent_task` | `ReviewGovernance`, human reviewer with self-review denial when caller equals task agent identity | Owner or member (human) |

No core operation grants agents `ReadRegistry`, `ManageRegistry`,
`ReviewEvidence`, publication, attestation, payment, treasury, or membership
authority.

## Legacy role/scope mapping

"Owner only" means the legacy duty can only be performed by an organization
owner under current ICP capabilities; a legacy Directus agent/operator with
write duties would require an owner membership (or a future owner-approved role
model) after cutover.

| Legacy role/scope | Source fact | ICP mapping | Notes / deferred parts |
|---|---|---|---|
| Directus `agent_read_only` | `docs/agent-access.md`: read verified/published collections and agent metadata | No ICP membership capability and no general registry read for registered agents; closest closed capability `GovernanceSnapshotRead` (manifest + owner delegation) is used only for the bounded governance snapshot during `create_agent_task` (with `GovernanceDraft`), not `ReadRegistry`/`ReadGovernance` | General verified/published collection reads by agents are not provided by core; legacy role remains reference and owner decision G1 |
| Directus `agent_write` | `docs/agent-access.md`: create drafts, submit for review, log actions | Only `GovernanceDraft` + `GovernanceDraftSubmit` where listed in manifest and independently delegated by organization owner; `create_agent_task` also requires `GovernanceSnapshotRead` | Bounded deterministic governance draft tasks and append-only actions only; no arbitrary collection drafts, Directus write scope parity, or publish |
| Directus `agent_full` | `docs/agent-access.md`: broader writes with approval gates; no agent role can publish | No ICP equivalent; closed capability enum has no broad write/approval capability; agents cannot verify/publish/attest/approve/spend/elevate and are rejected from domain actions | Broad legacy writes, attestation requests and approval gates remain legacy reference/deferred (SA1/G1 and SA4/G3 deferred-owner-decision; no new capability) |
| Any `agent*` Directus role slug (`agent_read_only`, `agent_write`, `agent_full`, or prefix `agent`) | `extensions/kokonut-hooks/src/agent-safety.ts` `isAgentActorByRoles` | No ICP role-slug matching; ICP identifies registered agent principals controlled by a controller and delegated by owner | Legacy hook role detection remains reference; not a capability model |
| Gateway `ai_summary:draft` (location-scoped `POST /operator/api/ai-summaries/{location_id}/synthesis-requests` and `/drafts`) | `operator_auth.py` `ai_summary` `draft`, location-scoped OIDC grant | No direct core operator draft capability/method; core draft path is controller-registered agent principal with owner-delegated `GovernanceSnapshotRead` + `GovernanceDraft` (and `GovernanceDraftSubmit` to submit) | Not mapped to `ManageRegistry`/`ManageGovernance`; deterministic local draft only, no live model/provider; legacy route stays legacy reference |
| Gateway `ai_summary:review` (location-scoped `GET /operator/api/ai-summaries/{location_id}/reviews` and `POST .../decision`) | `operator_auth.py` `ai_summary` `review`, location-scoped OIDC grant | Queue/detail reads → `ReadGovernance` (owner or member) (`get_agent_task`/`list_agent_tasks`/`list_agent_actions`); decisions → `ReviewGovernance` (owner or member) (`accept_agent_task`/`reject_agent_task`) with self-review denial | Legacy location-scoped review scope vs ICP org membership; no location grant; legacy AI summary fields/review records remain G1/G3 |
| Legacy agent workers and DB identities: `services/agents/*` worker CLI/draft/AI summary/domain agents; worker logins `kokonut_agent_*_source_login`, `kokonut_agent_summary_draft_login`, `kokonut_agent_summary_deterministic_source_login`, `kokonut_agent_summary_inspection_login`, etc. | `services/common/worker_database.py`, `services/agents/worker_cli.py`, `worker_draft.py`, `ai_summary.py` | No ICP capability/worker identity; no standalone external worker identity model exists; core agent principal/controller/delegation model applies only to bounded deterministic governance drafts | SA3 mapping-only recorded 25 Dec 2026: no ICP worker identity/capability; legacy worker logins/readers/credentials/profiles remain legacy reference; no standalone worker identity model, role template, location grant or credential storage in canister; live model/provider/LLM pipelines deferred (G2/G3) |
| Legacy Directus agent safety layers and role hooks (`agent_action_log`, DB constraints, `extensions/kokonut-hooks/src/agent-safety.ts`) | `docs/agent-access.md`, `docs/agent-safety.md`, Directus permissions/hooks/DB CHECKs | Core provides append-only actions/audit/provenance, closed action vocabulary, controller/agent separation and human review denial; no Directus RBAC/hook parity | Legacy hook/DB layers remain reference until owner cutover; no Directus token or static-token capability mapping; SA4 mapping/disposition recorded 25 Dec 2026 in [SA4 safety disposition](supervised-agents-sa4-safety-write-boundary-disposition.md): legacy reference/deferred, core closed rules/human gates unchanged |
| Legacy domain agent modules/manifests (MRV, bio-factory, capital efficiency, CIDS, commons, Delphi facilitator, EBF calibration/evidence-gap/scorecard, ecological modeling, feedback, GNH, Kokonut Commons, open-source capitalist, organic readiness, regenerator, resilience, wellbeing) | `services/agents/*`, `docs/refactor/agents-domain-rules-reference.md` | Not mapped to the three closed core capabilities; no domain-agent task implementation in core | SA1 explicit deferral recorded 25 Dec 2026 in [SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md): legacy domain agent modules/manifests/task registry/worker profiles remain legacy reference/deferred, no new capability/action/mapping; SA4/G3 safety review remains open; no invented mapping |

## SA3 delegation/operator-scope/worker identity mapping (owner disposition 25 Dec 2026)

Owner confirmed **SA3 mapping-only**: legacy operator/worker identities, task
attribution/request receipts and delegation flows map to existing ICP
owner/member/agent-delegation/human-review capabilities. No standalone
external worker identity model, worker credential/principal record, role
template or location-scoped grant is added; worker receipts/attempt history,
worker profiles and legacy worker logins/credentials remain legacy reference
and deferred. This is mapping evidence only; no code, schema/Candid/binding,
worker provisioning, live OIDC, automatic dispatch, consumer cutover, legacy
deletion or domain retirement is approved.

- Legacy `ai_summary:draft` location-scoped operator routes map to no direct
  core operator draft capability/method; core draft path is controller-
  registered agent principal with owner-delegated `GovernanceSnapshotRead` +
  `GovernanceDraft` (and `GovernanceDraftSubmit` to submit). Legacy routes/grants
  remain legacy reference; no location-scoped grant.
- Legacy `ai_summary:review` reads map to `ReadGovernance` (owner/member) via
  `get_agent_task`/`list_agent_tasks`/`list_agent_actions`; decisions map to
  `ReviewGovernance` (owner/member) via `accept_agent_task`/`reject_agent_task`
  with self-review denial. Membership remains organization-wide.
- Legacy worker DB logins/readers, `worker_principal`/`worker_credential`/
  `worker_scope_grant` contexts and worker CLI receipt-gated write identity
  have **no ICP capability or worker identity mapping**. Core authority stays
  controller-only agent registration, organization-owner-granted delegation
  and human review.
- Legacy worker task registry/attribution/request/result-receipt tables and
  per-attempt/worker history remain **deferred / legacy reference**; no new
  receipt table, worker history record, worker result JSON or automatic
  dispatch is added.
- Preserve self-grant denial, non-widening/non-renewal, bounded expiry,
  revocation, registered-agent denial, no live OIDC/worker provisioning and no
  live model/provider effects. SA1/G1 and SA4/G3 are deferred-owner-decision in
  [SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md)
  and [SA4 safety disposition](supervised-agents-sa4-safety-write-boundary-disposition.md);
  G5 browser remains open/deferred; SA5/G4 reporting/observability is explicitly
  owner-deferred 25 Dec 2026 in
  [SA5 provenance/reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md);
  SA6 consumer/browser mapping-only recorded 25 Dec 2026 in
  [SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md).

### Operator and worker identity mapping

| Legacy identity / route / receipt | Source fact | ICP mapping | Authority / deferral boundary |
|---|---|---|---|
| Gateway `ai_summary:draft` (`POST /operator/api/ai-summaries/{location_id}/synthesis-requests` and `/drafts`) | `operator_auth.py` location-scoped OIDC grant | No direct core operator draft capability/method; core draft path is controller-registered agent principal with owner-delegated `GovernanceSnapshotRead` + `GovernanceDraft` (and `GovernanceDraftSubmit` to submit) | Legacy location-scoped route/grant remains legacy reference; no location grant or direct operator draft method; deterministic local draft only |
| Gateway `ai_summary:review` (`GET /operator/api/ai-summaries/{location_id}/reviews` and `POST .../decision`) | `operator_auth.py` location-scoped OIDC grant | Queue/detail reads → `ReadGovernance` (owner or member) via `get_agent_task`/`list_agent_tasks`/`list_agent_actions`; decisions → `ReviewGovernance` (owner or member) via `accept_agent_task`/`reject_agent_task` with self-review denial | Legacy location-scoped review scope vs organization-wide membership; no location grant; legacy AI summary fields/review records remain G1/G3 |
| Signed worker source identities/readers: `kokonut_agent_*_source_login` / `kokonut_agent_*_reader`, `kokonut_agent_*_login` / `kokonut_agent_*_reader`, `kokonut_agent_summary_draft_login`, `kokonut_agent_summary_inspection_login`/reader; retired shared `kokonut_agent_summary_source_login`/reader | `services/common/worker_database.py`, `schemas/postgres/405_signed_worker_tenant_context.sql`, `529`, `547`, `580`–`581`, `594` (shared identity retired) | No ICP worker DB login/principal/role or capability mapping; core agent tasks use controller-registered agent principal plus owner delegation; human review uses membership `ReviewGovernance` | Legacy worker logins/credentials/readers remain legacy reference; no worker credential/principal/scope-grant model, worker registry, live OIDC or provisioning |
| Worker task registry/attribution/request/result receipts: `ai_summary_worker_task_registry`, `ai_summary_worker_task_attribution`, `ai_summary_worker_task_summary_type`, `ai_summary_operator_task_request`, `ai_summary_agent_draft_request`, `ai_summary_agent_draft_result` and worker review/result functions | `529`, `539`, `595`–`597`, `628`; `docs/refactor/agent-task-attribution-inventory.md` | Core `AgentTask`/`AgentAction`/provenance/digests/audit capture bounded task/draft/action evidence; no worker request/receipt/result table, worker-task registry or JSON result replay mapped | **Deferred / legacy reference:** no worker receipt/result/attempt table, worker task registry, operator request receipt or automatic dispatch added; receipt-gated worker persistence remains legacy reference/owner decision |
| Worker CLI receipt-gated write identity (`worker_cli.py`, `worker_draft.py`, `ai_summary.py` signed context) | `services/common/worker_database.py`, `services/agents/worker_cli.py`, `worker_draft.py`, `ai_summary.py`, `529`/`595`/`628` | No ICP worker identity or write authority; core registered agent principal/owner delegation remains the only agent task path; no worker CLI or dispatch in core | Worker credentials/profiles/live model/draft pipelines remain out of ICP scope until separate owner decision; no automatic dispatch or external effect |
| Legacy `worker_principal` / `worker_credential` / `worker_scope_grant` signed worker context | `schemas/postgres/405_signed_worker_tenant_context.sql`, `529`, `595` | No ICP equivalent; core authority is caller-derived membership/controller/owner-granted agent delegation plus human review, not signed worker tenant context | **Deferred / legacy reference:** no worker identity, credential, scope-grant or tenant-context record added; legacy worker contexts/credentials remain reference |
| Legacy agent delegation flows | No standalone legacy agent-delegation table/route found in `services/agents` or Gateway `operator_auth.py`; legacy worker/operator route grants are location-scoped OIDC grants | Core `AgentDelegation` is organization-scoped and owner-granted, subset-of-manifest, bounded expiry/revocation with non-widening/non-renewal/self-grant denial; agent principal is controller-registered and distinct from controller | No legacy location-scoped agent grant or worker delegation; preserve owner-only grant, subset/expiry/revocation/self-grant denial and registered-agent denial; no role template added |

## Consumer cutover and rollback boundary

SA6 mapping-only disposition recorded 25 Dec 2026 in
[SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md):
the consumer inventory and rollback checkpoints are recorded; all legacy
consumers remain legacy reference/owner-gated under the rollback checkpoint;
no cutover, migration or deletion is approved; G5 signed-in Orca capture
remains open/deferred under OD-02 by owner acceptance 26 Dec 2026 in
[supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md).

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Control Plane `/ops/agents` (`AgentScreen.tsx`, `agentData.ts`) | `kokonut_core` agent registry/delegation/task methods | Same ICP route | retain as reference | Legacy candidate remains available for comparison; rendered tests functional only; G5 open/deferred under OD-02 by owner acceptance 26 Dec 2026 ([G5 disposition](supervised-agents-g5-browser-acceptance-disposition.md)); no browser acceptance/UI cutover |
| Legacy agent runtime (`services/agents/base.py`, domain agents, `manifest.py`, `safety.py`, `task_registry.py`, `tasks.py`) | Legacy Python agent framework/manifests and task registry | Core supervised-agent registry, closed capabilities, tasks/actions, human review | owner decision | Retain legacy agent services until owner defines agent-domain retirement scope |
| Agent workers (`worker_cli.py`, `worker_draft.py`, `ai_summary.py`) | Legacy worker/LLM/draft pipelines | Deterministic local draft paths; no live model/provider authorized | owner decision | Keep workers and credentials out of ICP scope until separate owner decision |
| Agent schemas (`350`, `521`–`598`, `628`, `663`) | Legacy agent safety, AI summary drafts, source references, worker identities, action log | Core agent records/audit and closed provenance | migrate | Preserve schema/data checkpoint until owner cutover |
| Gateway/operator agent and worker routes/scopes (`ai_summary` scopes and worker auth) | OIDC route-scoped operator/agent/worker access | Core agent methods and future control-plane route | migrate | Retain legacy routes and grants under rollback checkpoint |
| Directus hooks/dashboards and Metabase dashboards | Directus agent views/hooks and PostgreSQL joins | Core agent/audit and control-plane views | owner decision | Optional compatibility/reference until reporting parity |
| Documentation/provenance inventories (`docs/agent-*.md`, `docs/refactor/agent-*`) | Legacy agent contracts, output provenance, task attribution, write boundaries | Updated ICP agent/task/action contract and audit evidence | retain as reference | Preserve history; update links only after owner review |
| Candidate tests (`test_agent*.py`, `test_agents_base.py`, `test_ebf_agent*.py`, `test_agent_worker_*.py`) | Python agent/worker acceptance checks | Rust/PocketIC agent tests, frontend agent tests, synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

Rollback proof for this domain remains the disposable synthetic import drill
plus core agent registry/delegation/task/action tests (replay/conflict, human
review, cross-tenant isolation, paging, audit, upgrade persistence). It is not
production rollback evidence; owner backup/restore and rollback window remain
cutover prerequisites.

## Open owner questions (historical; SA1 domain agents, SA3 identity/roles, SA4 safety, SA5 reporting, SA6 consumer/browser mapping and G5 owner acceptance keeping open answered 25–26 Dec 2026)

1. **G1/G2 agent-domain and identity mapping (SA1 and SA3 answered 25 Dec
   2026):** SA3 mapping-only disposition recorded above — legacy operator/
   worker identities and delegation mapping recorded; no standalone worker
   identity model, worker credentials, role template or location-scoped grant
   in scope (deferred). SA1 explicit deferral recorded in
   [SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md):
   legacy domain agents/manifests/task registry/worker profiles remain legacy
   reference/deferred; core retains only the three closed capabilities; no new
   capability, action, manifest field or worker profile selected; future
   mapping/new capability requires a separate owner-approved PR.
2. **G3 safety/write boundary (answered 25 Dec 2026):** SA4
   mapping/disposition recorded in
   [SA4 safety disposition](supervised-agents-sa4-safety-write-boundary-disposition.md):
   legacy HIGH_RISK_ACTIONS/GOVERNED_COLLECTIONS/draftable exceptions/EBF
   cap/assert_agent_safety triggers/source-reader policies/Directus roles/
   write-boundary inventory remain legacy reference/deferred; core closed
   capabilities/actions, human ReviewGovernance review, registered-agent
   denial and no autonomous verify/publish/attest/approve/spend/elevate
   remain unchanged; no new policy/threshold/trigger/role/test ported.
3. **Consumer cutover (SA6 mapping recorded 25 Dec 2026):** SA6 mapping-only
   disposition recorded in
   [SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md):
   consumer/rollback mapping recorded for legacy runtime, workers, schemas,
   Gateway/operator routes/scopes, Directus/Metabase, docs/provenance
   inventories and candidate tests; all remain legacy reference/owner-gated
   under rollback checkpoint; no cutover, migration or deletion approved; any
   future cutover requires separate owner-approved PR with scope and rollback
   window.
4. **G4 provenance/reporting (answered 25 Dec 2026):** SA5 explicit deferral
   recorded in
   [SA5 provenance/reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md):
   legacy provenance/observability/dashboard/report outputs remain legacy
   reference under OD-04 with no telemetry pipeline, field/source-digest
   mapping or reporting parity; core AgentAction/provenance/audit remains
   bounded functional evidence only.
5. **G5 browser acceptance (answered 26 Dec 2026; G5 stays open/deferred):**
   SA6 mapping-only recorded 25 Dec 2026 in
   [SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md);
   owner acceptance keeping G5 open/deferred under OD-02 recorded 26 Dec 2026
   in
   [supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md):
   rendered `/ops/agents` tests remain functional UI
   evidence only; signed-in Orca browser pass and owner/reviewer workflow
   capture remain open G5 under OD-02 explicit batch deferral (19 Dec 2026);
   no browser acceptance, UI cutover or consumer migration claim.

## Browser boundary

`/ops/agents` renders registry/delegation/task data and role states with
frontend tests (`agentData.test.ts`, `AgentScreen` tests); no signed-in Orca
capture exists. SA6 mapping-only recorded 25 Dec 2026 in
[SA6 consumer/browser disposition](supervised-agents-sa6-consumer-browser-disposition.md)
retains rendered tests as functional UI evidence only; the signed-in Orca
browser pass and agent owner/reviewer workflow capture remain open (G5) under
OD-02. Owner acceptance keeping G5 open/deferred under OD-02 recorded 26 Dec
2026 in
[supervised agents G5 browser acceptance disposition](supervised-agents-g5-browser-acceptance-disposition.md);
no browser acceptance, UI cutover or consumer migration is claimed.

## Non-claims

- Documentation-only mapping; the owner-selected SA3 identity/roles and SA6
  consumer/browser mapping-only and G5 owner acceptance keeping G5 open/deferred
  dispositions are recorded here (and SA5 in the linked disposition), while no
  policy expansion, new agent capability,
  incremental-scope expansion, worker implementation, live-provider approval
  or consumer cutover is made or implied.
- No code, schema/migration, Candid/bindings, contract, agent capability,
  role-template, location-scoped authorization, worker identity/credential/
  scope-grant record, worker receipt/attempt history table, live model/
  provider adapter, or legacy route/role change.
- No domain retirement, legacy deletion, consumer cutover, data migration,
  production acceptance, agent marketplace/payment/escrow/reputation
  integration claim, or reporting/telemetry parity is claimed.
- No agent verify/publish/attest/approve/spend/elevate authority, Directus
  static-token parity, credential storage in canister, private evidence
  leakage, or autonomous agent execution is approved by this document.