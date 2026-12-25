# Supervised agents SA4 safety and write-boundary disposition (G3)

**Status:** owner-selected SA4 mapping/disposition recorded 25 Dec 2026;
**docs-only disposition — no code, schema/migration, DB trigger/guard,
Candid/binding, Wasm change, role/runtime privilege, collection allowlist,
threshold, worker provisioning, consumer cutover, legacy deletion or domain
retirement is implemented or approved.** Supervised agents remains
evidence-collection / owner decision pending.

Source basis: [supervised agents retirement](retirement/supervised-agents.md)
G3, [incremental scope](incremental-scope-supervised-agents.md),
[role capability mapping](supervised-agents-role-capability-mapping.md),
[SA1 domain agents disposition](supervised-agents-sa1-domain-agents-disposition.md),
[SA3 identity mapping](supervised-agents-role-capability-mapping.md),
[SA5 reporting disposition](supervised-agents-sa5-provenance-reporting-disposition.md),
`services/agents/safety.py`, `docs/agent-safety.md`,
`docs/agent-access.md`, `extensions/kokonut-hooks/src/agent-safety.ts` and
`roles.ts`, `schemas/postgres/350_agent_safety_triggers.sql`,
`523`, `529`–`548`, `578`–`581`, `598`,
`docs/refactor/agent-write-boundary-inventory.json`,
`docs/refactor/agents-domain-rules-reference.md`, and core agent methods/tests
in `rust/crates/kokonut-agent/src/lib.rs` and
`rust/canisters/kokonut-core/src/lib.rs`.

## Owner-selected disposition (25 Dec 2026)

Owner selected **SA4 mapping/disposition with explicit deferral of legacy
safety implementations**: legacy safety policies, DB triggers/guards,
collection allowlists, EBF-specific cap/status policy, disabled
`set_agent_context()`, signed source-reader/scoped-view policies, Directus
role/hook policy and write-boundary inventory remain **legacy reference /
deferred** under the rollback checkpoint. Core keeps only its existing closed
capabilities/actions, human `ReviewGovernance` review with self-review denial,
registered-agent rejection from domain delegation/actions/integration
authorization, controller-only registration, owner-only delegation subset/
expiry/revocation/non-widening/non-renewal/self-grant denial, deterministic
local draft only and no autonomous verify/publish/attest/approve/spend/elevate.
No new safety policy, threshold, trigger, role template, location grant or
runtime DB privilege is added or weakened; no new ICP safety test/rule is
ported in this slice. Any future bounded safety/source-reader rule or test
requires a separate owner-approved safety review PR naming exact behavior,
scope, bounds and tests.

### Legacy high-risk action mapping

| Legacy `HIGH_RISK_ACTIONS` action | Legacy behavior | Core disposition and preserved boundary |
|---|---|---|
| `verify` | Denied to agents; human verification only | Not in closed `AgentActionType`; human `ReviewGovernance` review/verification boundary preserved; no agent verify action or capability |
| `publish` | Denied to agents | No agent publish capability/action; human publication gates outside agent authority preserved; no new action |
| `attest` | Denied to agents | No agent attestation capability/action; human-only/external attestation boundary preserved |
| `onchain_submit` | Denied to agents | No agent transaction/onchain capability/action; read-first chain adapters and human-approved flows preserved |
| `delete` | Denied to agents | No core agent delete action; no legacy data deletion/agent deletion authority added |
| `bulk_update` | Denied to agents | No bulk-update action; bounded single task/action record only |
| `financial_write` | Denied to agents | No agent financial write/spend capability; financial/treasury records remain human/domain-only |
| `status_change_to_published` | Denied to agents | No agent publication/status-change-to-published action; human review/publication boundaries preserved |

### Deferred legacy safety implementations

| Legacy safety surface | Source facts | ICP state today | SA4 disposition |
|---|---|---|---|
| `GOVERNED_COLLECTIONS` (170 collections), `STAKEHOLDER_HUMAN_REVIEW_COLLECTIONS` (47 Python / 46 TypeScript), draftable exceptions (`coordination_alliance`, `governance_tension`, `governance_proposal`, `governance_tactical_item`, `regenerative_credit_ledger`) | Python safety allowlist/human-review collections/draft exceptions; Directus hook filters | Core has closed capabilities/actions, bounded tasks/actions and human review; no per-collection allowlist or collection write-policy engine | **Legacy reference / deferred:** no collection allowlist, draftable exception, Directus hook parity or new safety policy ported; no threshold/rule invented |
| EBF-specific rules (allowed draft/submitted/rejected statuses, `evidence_maturity_level` cap ≤ 3 on `ebf_scorecard`/`ebf_score`) | Legacy Python/Directus safety | Core has closed actions/human review only; no EBF-specific agent capability or maturity threshold | **Legacy reference / deferred:** no EBF-specific agent rule or maturity threshold added; preserve privacy/human review boundaries |
| Disabled `set_agent_context()` / caller-controlled `app.agent_id` | Legacy compatibility helper disabled; caller-controlled DB setting is not identity | Core agent authority is caller principal + controller/owner-granted delegation + human review; no worker identity model | **Legacy reference / deferred:** no caller-controlled identity/setting accepted; SA3 identity mapping records no ICP worker identity |
| `assert_agent_safety` triggers/guards (`350`, `578`, `579`, `598`) and runtime privileges | Legacy PostgreSQL triggers/guards and role grants | Core methods enforce closed actions, registered-agent denial, human review and no autonomous authority; no DB trigger/role mapping | **Legacy reference / deferred:** no DB trigger/guard, migration, role/grant or runtime-privilege change; no claim runtime privileges verified |
| Signed source-reader/scoped-view policies (`523`, `529`–`548`, `580`, `581`) and worker/source-reader roles | Legacy signed worker/source view isolation and reader roles | Core bounded provenance/audit and domain methods; no source-reader DB role/view model | **Legacy reference / deferred:** no source-reader view/role policy port; no raw source/participant rows; SA3 identity mapping and SA5 reporting deferral separate |
| Directus agent roles and hooks (`agent_read_only`, `agent_write`, `agent_full`, any `agent*` role slug; `agent-safety.ts`/`roles.ts`) | Legacy Directus role slugs/hooks/detection | Core uses registered agent principals/controller plus owner delegation and human review; no Directus role-slug or static-token model | **Legacy reference / deferred:** no Directus RBAC/hook/static-token parity or role-slug matching; no legacy role/token change |
| Static `agent-write-boundary-inventory.json` | Literal-SQL inventory: zero direct agent write sites, zero legacy direct AI-summary inserts, zero agent action-log inserts and counted authenticated operator/worker function calls; dynamic SQL/runtime privileges require separate review | Core bounded task/action/audit methods and tests; no runtime privilege audit claim | **Legacy reference / deferred:** static source-review evidence only, not runtime privilege proof; no dynamic SQL review claim, DB/runtime grant change or legacy script/data deletion |

## Preserved core safety invariants

- Closed capabilities remain exactly `GovernanceSnapshotRead`,
  `GovernanceDraft`, `GovernanceDraftSubmit`; closed actions remain
  `TaskCreated`, `DraftGenerated`, `Submitted`, `HumanAccepted`,
  `HumanRejected`.
- Agent registration is controller-only; agent principal is distinct from
  controller; delegation is organization-owner-only, subset-of-manifest,
  bounded expiry/revocation and non-widening/non-renewal/self-grant denial.
- Human review uses `ReviewGovernance` via `accept_agent_task`/
  `reject_agent_task` with self-review denial when caller equals task agent
  identity; registered agents are rejected from domain delegation/actions and
  integration authorization.
- No autonomous verify/publish/attest/approve/spend/elevate, no live model/
  provider/worker credential, no arbitrary tools/URLs/code/policy language,
  no raw private rows/JSON payloads and no external effects are authorized.

## Out of scope / non-claims

- No new safety policy, threshold, collection allowlist, EBF cap, DB trigger/
  guard, migration, role/grant/runtime privilege, source-reader view policy,
  Directus role/hook, agent capability/action, worker profile/credential, live
  model/provider, telemetry pipeline, consumer cutover, legacy deletion or
  domain retirement is added, approved or implied.
- No code, schema/migration, Candid/bindings, contract, new core field/method
  or Wasm change is implemented; OD-08 remains sandbox-only/live-deferred,
  OD-04 mapping-docs-only, OD-02 Orca gate open and OD-01 synthetic-only.
- Supervised agents remains evidence-collection / owner decision pending; SA4
  disposition leaves G3 deferred-owner-decision, G1/G4 deferred-owner-decision,
  G2 partially-decided, G5 open and SA2 fields/bounds/privacy open; no domain
  retired or legacy deleted.
