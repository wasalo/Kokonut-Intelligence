# Phase 5 plan — Governance, durable workflows and supervised agents

**Status:** Proposed. Phase 4's Celo EAS/Chain Fusion source/local slice is
merged through PR #157. This plan starts Phase 5; it does not implement it,
authorize a live chain write, or approve a production agent.

## Outcome

ICP canisters support the broader Kokonut coordination model without turning
recorded authority into implicit permission or agent output into verified fact.

The phase is deliberately sequenced:

1. **Governance first:** model circles, roles, assignments, authority domains,
   tensions, proposals, objections and decision history.
2. **Durable workflows second:** make asynchronous work and external effects
   survive upgrades through persisted workflow state, timers and an outbox.
3. **Supervised agents third:** register agent identities and capability
   manifests, delegate bounded authority, and record tasks/actions behind
   backend-enforced human gates.

The first implementation remains **Adelphi-focused, source/local and
mock-first**. It uses deterministic local task and notification adapters. No
Baal/Gnosis write, external notification, model-provider call or production
agent execution is part of this plan.

## Owner decisions recorded

| Question | Decision |
|---|---|
| Implementation order | Governance first, then durable workflows/outbox, then supervised agents |
| Governance authority | **Records before grants.** Circles, roles, assignments and authority domains are governed records; existing owner/member capabilities remain the authorization source. A governance-role grant is a later, separately reviewed change |
| First governance surface | Organization/location-scoped circles, roles, assignments, authority domains, tensions, proposals, objections and decision history |
| Agent boundary | Deterministic local tasks may create `draft` and `submitted` outputs. Agents cannot verify, publish, attest, approve governance outcomes or spend; no external model/provider calls |
| Acceptance boundary | Source and local deterministic adapters only; live chain, notification, provider and production acceptance remain later gates |

## Starting point and constraints

The implementation starts from 63 Candid methods, stable-memory IDs 0–31, 88
passing PocketIC tests plus the ignored metric and attestation budget probes,
and 134 frontend tests.

Existing assets are references, not the target architecture:

- SQL governance tables (`governance_circle`, `governance_role`,
  `governance_role_accountability`, `governance_role_domain`,
  `governance_role_policy`, `governance_role_assignment`,
  `governance_tension`, `governance_proposal`, objection/review tables) define
  useful invariants and lifecycle distinctions.
- `services/governance/` is a read-first Baal/Gnosis adapter. Keep it separate
  from canonical ICP governance and do not add transaction submission,
  execution, ragequit or shaman calls.
- `services/agents/safety.py` and the task registry define high-risk actions and
  draft/submitted/rejected agent-output boundaries. Port the safety invariants,
  not the Python runtime or caller-controlled identity markers.
- `services/scheduler/`, `services/events/notification_outbox.py` and the
  ClickHouse outbox checks are reference implementations for leases,
  idempotency, retry and dead-letter behavior. Redis, Prefect, Mosquitto and
  ClickHouse do not become required ICP dependencies.
- Phase 4's attestation state machine remains intact. Phase 5 does not rewrite
  working signing/submission/reconciliation into a generic workflow engine
  before a concrete need is demonstrated.

## Scope

### Phase 5A — Governance records and human decisions

#### Pure governance kernel

Add a small `kokonut-governance` crate, independent of the canister, RPC,
identity storage and UI:

- closed enums for lifecycle states, authority levels, scope types, tension
  types, proposal types, review types, objection types, assignment types and
  recusal states;
- typed circle, role, assignment, authority-domain, tension, proposal,
  objection, review and decision records with bounded strings and collections;
- deterministic validation and transition functions returning explicit errors;
- no arbitrary status strings, metadata JSON, policy language, caller-provided
  authority labels, canister storage or chain client;
- no automatic mapping from a governance role or authority level to a
  capability.

IDs remain stable strings at the canister boundary. Principals identify actors
and assignees; caller-provided `party_id` or agent names are not authority.

#### Authorization and separation of duties

Add exact capabilities to the existing policy model rather than treating role
labels as permission:

| Capability | Initial grant | Purpose |
|---|---|---|
| `ReadGovernance` | Owner, Member | Read governance records in the caller's organization |
| `ManageGovernance` | Owner | Create/edit/submit governance records and proposals |
| `ReviewGovernance` | Owner, Member | Triage, approve, reject and record independent decisions |

Every write is organization-scoped and default-denied. Anonymous, foreign,
cross-tenant and missing-scope callers receive `NotFound` where record
existence must not leak. Every denial is paired with a positive control.

The following invariants are backend-enforced:

- a creator/proposer cannot review or approve the same record;
- an assignee cannot approve their own role assignment;
- active assignments require an active role and circle, an identified human
  approver, a valid effective window and clear recusal status;
- active roles/circles require a non-empty purpose;
- a proposal cannot become approved or implemented while required harm or
  minority reviews are unresolved, or while a material-harm/consent objection
  remains open;
- implemented proposals require a human approval, a bounded implementation
  summary and an implementation reference;
- governance `observe`, `recommend`, `decide` and `execute` authority levels
  are descriptive records in this phase. They grant no capability by
  themselves.

The first slice intentionally fails closed where independent review is
required but no eligible second principal exists. A separately grantable
governance reviewer/administrator role can be proposed later with its own
authorization PR.

#### Durable governance records

Start stable-memory IDs at 32 and append; never renumber. The expected first
allocations are:

| ID | Purpose |
|---|---|
| 32 | Governance circles |
| 33 | Governance roles |
| 34 | Governance role assignments |
| 35 | Governance authority domains |
| 36 | Governance tensions |
| 37 | Governance proposals |
| 38 | Governance proposal objections |
| 39 | Governance proposal reviews |
| 40 | Governance decisions |

Later workflow and agent IDs are allocated by the PR that introduces them.
Do not reserve IDs by creating unused maps.

Role accountabilities and policy constraints are bounded children of their
role/domain record unless a later query requirement justifies a separate map.
Tension links and lifecycle history use bounded child records and the existing
audit log. Proposals keep independent objection/review maps because those
records have their own actors, states and pagination.

Lifecycle requirements:

- circles: `Draft -> Submitted -> Active -> Suspended -> Retired`, with
  `Rejected` for rework;
- roles: `Draft -> Submitted -> Approved -> Active -> Suspended -> Retired`,
  with `Rejected` for rework;
- assignments: `Proposed -> Active -> Suspended -> Ended`, with `Rejected`;
- tensions: `Draft -> Submitted -> Triaged -> InProgress -> Resolved/Closed`,
  plus `Deferred` and `Rejected`;
- proposals: `Draft -> Submitted -> InReview -> Approved -> Implemented`, plus
  `Rejected`, `Superseded` and `Cancelled`.

Additional invariants:

- `Resolved`/`Closed` tensions require a resolution summary;
- `Deferred` tensions require a deferred-until time;
- active tension ownership requires a role or principal owner;
- severity and urgency are bounded to 1–5;
- effective/expiry windows are ordered and enforced at read/transition time;
- exact idempotent replay returns the original record; changed input under the
  same key conflicts;
- every transition records actor, reason and timestamp in the existing audit
  history, with typed governance subjects appended to `AuditSubjectKind`;
- list reads are organization-scoped, bounded and cursor-paginated.

#### Governance operator screen

Add `/ops/governance` to the existing General Operations shell:

- circle/role registry and assignment views;
- authority-domain display that explicitly says it is descriptive until grants
  are implemented;
- tension submission/triage and proposal review/decision views;
- proposer/assignee/approver separation reflected in disabled controls;
- decision history with actor, reason, evidence and timestamps;
- typed data layer, Vitest coverage and a local Orca browser pass.

No public governance projection is introduced in this phase.

### Phase 5B — Durable workflows, timers and outbox

#### Pure workflow kernel

Add a `kokonut-workflow` crate with:

- workflow definition/run identifiers, due times, attempts, leases and terminal
  outcomes;
- outbox event identity, schema version, tenant scope and idempotency key;
- bounded retry policy and explicit `Pending`, `Leased`, `RetryScheduled`,
  `Delivered`, `DeadLettered` and `Discarded` states;
- lease expiry/reclaim rules, maximum attempts and poison-event isolation;
- deterministic transition functions with no canister timer, network or
  external-provider dependency.

#### Durable orchestration

Persist workflow definitions, schedules, runs, leases, attempts and outbox
events in stable memory:

- a domain update and its event intent commit atomically in the same canister
  update;
- timers are only triggers. Persisted state is authoritative;
- `post_upgrade` re-registers eligible timers from persisted schedules and
  performs a bounded sweep for missed due work;
- a dispatcher claims eligible events with durable leases. A crashed or
  upgraded dispatcher cannot create a second business effect;
- delivery attempts and outcomes are persisted. Retry uses bounded backoff and
  a maximum-attempt/dead-letter policy;
- consumers are idempotent by tenant-scoped event ID and idempotency key;
- replay and discard are separate, explicitly authorized and audited
  operations;
- external effects are reconciled rather than assumed successful;
- ambiguous or irreversible outcomes require human intervention.

Use the pinned `ic-cdk` timer surface (`global_timer_set` and the exported
`canister_global_timer` hook). Prove timer behavior with PocketIC time
advancement and an upgrade, not by relying on timer registration surviving.

The first integration should be a governance notification/external-action
intent written atomically with an approved decision. The adapter is a
deterministic local test double; no email, webhook, chat, HTTP or chain call is
made.

#### Adapter boundary

Notification and external-action adapters expose only the required typed
operations. They are not an arbitrary HTTP, canister-call or JSON-RPC proxy.
Each adapter records:

- the source record and version;
- the exact requested action and payload digest;
- the external reference, when one exists;
- delivery/confirmation/failure state;
- the reconciliation result and any human disposition.

### Phase 5C — Supervised agents

#### Identity, manifests and delegation

Register agent identities by cryptographic principal, not by a caller-supplied
name:

- controller-only registration records the agent principal, manifest version,
  manifest hash, status and creation time;
- a closed manifest declares bounded capabilities, input/output schemas and
  maximum resource limits. Arbitrary URLs, tools, code and credentials are not
  accepted;
- organization owners may delegate only capabilities present in the manifest,
  scoped to their organization and a bounded expiry;
- delegation is a subset of the manifest and is revocable. Revocation and expiry
  take effect before the next task/action;
- agents cannot grant, widen or renew their own capabilities;
- agent secrets and model-provider credentials are not stored in ordinary
  canister memory.

#### Tasks, actions and human gates

The first agent task is a deterministic local draft generator:

- input is an authorized, bounded governance snapshot and a task definition;
- output is a `draft` task result with input/output digests, provenance, task
  ID, agent identity and originating workflow;
- an agent may submit that result for human review;
- an agent cannot directly mutate a governance record, verify, publish, attest,
  approve a governance outcome, spend funds or call a chain;
- human acceptance/rejection is a separate `ReviewGovernance` action with
  actor, reason and timestamp;
- accepted output does not silently apply itself. Any later application to a
  governance record is a separate, explicitly authorized transition;
- every task attempt and action is durable, idempotent and auditable.

The UI adds `/ops/agents` with registry, delegation, task and action-history
views. It shows exactly why an agent cannot perform an action and which human
gate is required.

## PR sequence

Each PR is independently reviewable and lands through `develop`. Authorization,
stable-storage and agent-boundary changes carry their own test evidence.

| Order | Branch / concern | Evidence |
|---|---|---|
| 0 | `docs/icp-phase-5-sprint-plan` — this plan | Owner decisions and scope only |
| 1 | `feat/icp-governance-kernel` — pure governance records/transitions | Closed enums, validation, lifecycle invariants, deterministic tests; no canister or storage |
| 2 | `feat/icp-governance-authorization` — capabilities only | Owner/member allow, anonymous/foreign/cross-tenant denial with positive controls; no governance storage |
| 3 | `feat/icp-governance-circles-roles` — durable circles and roles | Stable IDs 32–33, lifecycle/replay/idempotency, audit, paging and upgrade persistence |
| 4 | `feat/icp-governance-assignments` — assignments and authority domains | Stable IDs 34–35, approver/assignee separation, effective windows, recusal and positive denial controls |
| 5 | `feat/icp-governance-tensions` — durable tensions | Stable ID 36, ownership/triage/deferral/resolution invariants, links, audit and paging |
| 6 | `feat/icp-governance-proposals` — proposals, objections, reviews and decisions | Stable IDs 37–40, material-objection gates, independent approval, implementation evidence and decision history |
| 7 | `feat/icp-governance-screen` — typed client and `/ops/governance` | Vitest, role-aware controls, decision history and Orca pass |
| 8 | `feat/icp-workflow-kernel` — pure workflow/outbox state machines | Lease/retry/dead-letter/idempotency invariants; no canister |
| 9 | `feat/icp-durable-workflow-timers` — schedules and timer recovery | Stable workflow maps, atomic domain/event intent, upgrade timer reconstruction and bounded missed-work sweep |
| 10 | `feat/icp-durable-outbox` — dispatcher, leases, retry and dead letters | Duplicate delivery without duplicate business effects, lease reclaim, replay/discard authorization and audit |
| 11 | `feat/icp-workflow-adapters` — deterministic notification/external-action adapters | Typed payloads, delivery/reconciliation/failure paths, bounded responses; no live provider |
| 12 | `feat/icp-agent-registry` — identities, manifests and delegations | Controller registration, owner delegation, subset/expiry/revocation and self-grant denial |
| 13 | `feat/icp-agent-tasks` — tasks, actions and human gates | Draft/submit-only behavior, durable provenance, idempotent attempts, human accept/reject and high-risk denial |
| 14 | `feat/icp-agent-screen` — typed client and `/ops/agents` | Vitest, delegation/task/action views, explicit gate display and Orca pass |
| 15 | `chore/icp-phase-5-budgets` — execution and storage evidence | Governance transition/list, timer recovery, outbox replay and agent task instruction/cycle/stable-page measurements |

Do not combine the governance kernel, authorization, stable state, timer
recovery, outbox and agent execution into one large PR.

## Acceptance criteria

- Governance records use closed types and lifecycle states. Free-form status or
  authority strings cannot grant permission.
- Anonymous, member, foreign and cross-tenant callers are denied with positive
  controls. Missing and foreign records are indistinguishable where required.
- Creator/proposer and reviewer, assigner and assignee, and agent and approver
  are distinct where required. Self-approval fails closed.
- Active roles/circles/assignments, effective windows, recusal, tension
  resolution and proposal approval/implementation invariants are enforced in
  the backend, not just the UI.
- Material objections and required harm/minority reviews block approval.
  Decision history is append-only and carries actor, reason, evidence and
  timestamp.
- Exact idempotent replay returns the original record; changed input conflicts.
  Lists are bounded and tenant-scoped.
- Workflow business writes and event intents are atomic. Replayed events do not
  duplicate business effects.
- Timers are reconstructed after upgrade and missed work is found by bounded
  sweeps. Lease expiry, retry, dead-letter, replay and discard behavior is
  durable and auditable.
- External effects are reconciled, not assumed successful. Ambiguous or
  irreversible outcomes require human intervention.
- Agents cannot elevate their own permissions, bypass human gates, verify,
  publish, attest, approve governance outcomes or spend. Delegation is scoped,
  time-bounded, revocable and a subset of the manifest.
- Agent tasks/actions and human decisions are durable and upgrade-persistent.
  Prompt/model/external output is treated as untrusted input.
- Candid, generated bindings, Rust, PocketIC, frontend, security and budget
  checks pass on the exact commit. Orca verifies local mocked governance,
  workflow and agent flows without claiming live external effects.

## Out of scope

- Baal/Gnosis writes, proposal submission/execution, ragequit, shaman calls and
  any change to the read-first Baal adapter. Legacy Moloch v2 remains separate.
- Governance-role-derived authorization grants. Authority domains are records
  until a later, separately reviewed delegation PR activates them.
- Tactical sessions/dispositions, cross-circle representative links and
  organization-wide governance analytics in the first governance slice.
- Live email, push, webhook, chat, HTTP, model-provider, x402/ERC-8004 payment,
  escrow or marketplace calls. Agent identity/payment/reputation infrastructure
  remains external to Kokonut-Agentic-Marketplace.
- Arbitrary workflow languages, arbitrary canister calls, arbitrary HTTP or
  JSON-RPC proxies, unattended ambiguous recovery and automatic nonce
  replacement.
- Public governance/agent projections, confidential pilot data, production
  deployment, production keys/controllers/cycles and mainnet acceptance.
- Phase 6 domain expansion, candidate-data import, legacy-service retirement,
  Phase 1 increment 8, and FastAPI/Gateway changes.

## Risks and decisions

| Risk / decision | Handling |
|---|---|
| Governance roles become a shadow privilege system | Records-before-grants; existing capabilities authorize every write; authority levels are descriptive only |
| Self-approval or role/assignee conflict | Backend separation invariants, positive controls and fail-closed behavior when no eligible second principal exists |
| Cross-tenant governance leakage | Organization-scoped keys, default-deny reads/writes, `NotFound` for foreign records, positive controls |
| Replay or timer loss duplicates effects | Atomic domain/event writes, stable idempotency keys, durable leases, timer reconstruction and bounded sweeps |
| Poison events or unbounded retries | Bounded backoff/attempts, dead-letter isolation, explicit replay/discard authorization and audit |
| Agent prompt/output becomes authority | Draft/submit-only outputs, no direct domain mutation, human review and separate application transition |
| Delegation outlives intent | Expiry and revocation checked before every task/action; delegation is a manifest subset and cannot self-renew |
| Private governance data leaks | No public projection; bounded private reads; typed subjects; privacy review |
| Generic workflow scope grows without a consumer | First workflow integration is one governance notification intent with a deterministic adapter; no arbitrary workflow language |

## External gates that remain open

Independent security/cryptographic review of authorization and agent
boundaries, production key/controller custody, cycles and timer/RPC funding,
notification/provider approval, governance-role grant activation, production
backup/recovery, and testnet/mainnet/device acceptance. Nothing in this plan
authorizes confidential pilot data, autonomous agent action or a production
governance write.