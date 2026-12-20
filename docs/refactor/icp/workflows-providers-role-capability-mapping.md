# Workflows + providers role/scope → ICP capability mapping (docs-only)

**Status:** documentation-only mapping prepared for owner review; no owner
selection or owner decision is recorded here. This document maps documented
legacy Workflows + providers roles/scopes to existing ICP capabilities; it does
**not** add per-action role templates, location-scoped grants, new capabilities,
worker identities, live provider adapters, or remove legacy roles/routes.
Workflows + providers remains evidence-collection / owner decision pending;
OD-12 recorded W1/W2 outbox and task-run status mappings and OD-08 keeps
deterministic sandbox-only with live providers deferred. Legacy scheduler,
outbox, notification and provider adapters/workers remain legacy reference
under the rollback checkpoint until owner cutover.

Source basis: [Workflows + providers retirement](retirement/workflows-providers.md),
[workflows + outbox proposal](incremental-scope-workflows-outbox.md),
[outbox status mapping](workflows-outbox-status-mapping.md),
[live-provider proposal](live-provider-proposal.md),
[provider canister](provider-canister.md), [provider sandbox](provider-sandbox.md),
`tests/fixtures/icp/workflows_outbox_crosswalk.json`,
`services/gateway/operator_auth.py`,
`services/gateway/scheduler_operator.py`,
`services/gateway/clickhouse_outbox_operator.py`,
`services/common/worker_database.py`,
`services/core/providers.py`,
`rust/crates/kokonut-policy/src/lib.rs` (`Capability`,
`capabilities_for`), core workflow methods in
`rust/canisters/kokonut-core/src/lib.rs`, and
`rust/canisters/kokonut-provider/src/lib.rs`.

## ICP capabilities (existing, unchanged)

- **Owner:** `ReadGovernance`, `ManageGovernance`, `ReviewGovernance`, plus
  registry/membership capabilities; **Member:** `ReadGovernance` and
  `ReviewGovernance` only — no `ManageGovernance` (workflow schedules, outbox
  mutations, provider config/request writes are owner only).
- Registered agents are rejected from workflow/provider operations;
  provider/scheduler authorization is caller-derived (provider via core
  `integration_authorize` with `IntegrationDomain::Provider`).
- Provider human disposition requires independent `ReviewGovernance` and
  rejects self-review/repeat dispositions; `kokonut_provider` is deterministic
  sandbox-only (`sandbox://` references, no network, credentials, arbitrary URL
  or external effect).
- Workflow lease fields (`lease_owner`, `lease_token`) are data checked by
  core methods, not an authentication identity. Crosswalk records **no
  standalone external worker identity model** in ICP; live workers remain
  owner-gated.
- Core policy has **no location-scoped grant or per-action role-template
  model** unless separately owner-selected. Legacy scheduler/outbox route
  policy uses global operator capabilities (`scope_required: False`,
  `location_id: None`, `operator_global_capability_allows`), not location
  grants; ICP membership roles are organization-wide.

## Core operation → capability

| Core Workflow/Provider operation | Capability | Effective ICP role |
|---|---|---|
| `list_workflow_schedules`, `list_workflow_outbox` | `ReadGovernance` | owner or member |
| `schedule_workflow_run`, `claim_workflow_outbox`, `mark_workflow_outbox_delivered`, `mark_workflow_outbox_failed`, `mark_workflow_outbox_poisoned`, `mark_workflow_outbox_requires_human`, `reclaim_workflow_outbox_lease`, `discard_workflow_outbox_event`, `replay_workflow_outbox_event`, `dispatch_workflow_outbox_once` | `ManageGovernance` | owner only |
| `provider_get_config`, `provider_list_configs`, `provider_get_request`, `provider_list_requests` | `ReadGovernance` | owner or member |
| `provider_register_config`, `provider_update_config`, `provider_submit_request` | `ManageGovernance` | owner only |
| `provider_record_disposition` | `ReviewGovernance` | owner or member, independent reviewer with self-review/repeat-disposition denial |
| `provider_configure_core_canister`, `provider_core_canister`, `provider_storage_state`, `provider_list_audit` | controller-only (no membership role) | canister controller |

## Legacy role/scope mapping

"Owner only" means the legacy duty can only be performed by an organization
owner under current ICP capabilities; a legacy operator/worker with write
duties would require an owner membership (or a future owner-approved role or
worker model) after cutover.

| Legacy role/scope | Source fact | ICP mapping | Notes / deferred parts |
|---|---|---|---|
| `scheduler:read` (global operator capability) | `operator_auth.py` global capability for `GET /operator/api/scheduler/tasks` | `ReadGovernance` (owner or member) for workflow schedule/outbox reads | Route is global (`scope_required: False`), not location-scoped |
| `scheduler:enable`, `scheduler:disable` | `operator_auth.py` global capabilities for scheduler task enable/disable | No exact core enable/disable operation; schedule mutation authorization class is `ManageGovernance` (owner only) (`schedule_workflow_run`) | Legacy schedule definition/enable fields remain W4 deferred; no cron/dependency engine or toggle parity claimed |
| `clickhouse_outbox:read` | `operator_auth.py` global capability for dead-letter list | `ReadGovernance` (owner or member) (`list_workflow_outbox`) | ClickHouse projection itself remains optional/owner-decision scope |
| `clickhouse_outbox:replay` | `operator_auth.py` global capability for dead-letter replay | `ManageGovernance` (owner only) (`replay_workflow_outbox_event`) | Legacy arbitrary payload/sink/target columns not mapped |
| `clickhouse_outbox:resolve` | `operator_auth.py` global capability for dead-letter resolve | OD-12 W2 maps `resolved` → `Discarded` with reason; core `discard_workflow_outbox_event` requires `ManageGovernance` (owner only) | No new core status; prior operator audit remains legacy history until consumer cutover |
| `clickhouse_outbox:discard` | `operator_auth.py` global capability for dead-letter discard | `ManageGovernance` (owner only) (`discard_workflow_outbox_event`) | Terminal reason recorded on core event/audit |
| Legacy worker/operator identities: `kokonut_scheduler_login`, `kokonut_clickhouse_outbox_login`, `kokonut_notification_enqueue_login`, `kokonut_notification_delivery_login`, `kokonut_clickhouse_outbox_operator_login`; legacy `worker_id`/`lease_owner` fields | `services/common/worker_database.py`, `services/gateway/clickhouse_outbox_operator.py`, scheduler/outbox schemas | No ICP role capability; core workflow mutations require caller-derived `ManageGovernance` (owner only) and reads `ReadGovernance`; lease owner/token are data fields | No standalone external worker identity or DB-login role model; worker identity/attempt mapping W5 owner-deferred; legacy workers/credentials remain legacy reference |
| Notification outbox worker paths (`services/events/notification_outbox.py`, notification worker) | Legacy notification outbox rows/worker; no notification operator route scope found in `operator_auth.py` | Core outbox reads `ReadGovernance` (owner/member); delivery/retry/discard mutations `ManageGovernance` (owner only) | Arbitrary JSON payload, channels/destination keys/credentials and notification worker identity remain legacy/owner-gated; W4/W5/W6 deferred |
| Provider adapters/workers (`services/core/providers.py`, ingestion/EAS/RPC/notification/remote-sensing/export workers) | Legacy provider HTTP/RPC/notification adapters and credentials; no provider operator route scope/role template found in `operator_auth.py` | No legacy role-to-capability mapping; `kokonut_provider` operations use `ReadGovernance`/`ManageGovernance`/`ReviewGovernance` as above | OD-08 keeps deterministic sandbox-only and defers live providers; no live adapter, credential, endpoint, network call or arbitrary URL approved; legacy adapters remain reference with rollback checkpoint |

No role-template module exists for scheduler/outbox/provider. Global operator
capabilities in legacy Gateway are accounted for above; no location-scoped
grant or role template is created by this mapping.

## Consumer cutover and rollback boundary

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Core durable workflow and provider canisters | `kokonut_core` workflow methods + `kokonut_provider` methods | Same ICP canisters | retain as reference | Legacy scheduler/outbox stack remains until owner cutover |
| Legacy scheduler engine/worker (`services/scheduler/*`, `scheduler_operator.py`) | PostgreSQL scheduler tables and task runs | Core durable workflow schedules/outbox | migrate | Keep legacy scheduler and database checkpoint until owner rollback window closes |
| Notification outbox and worker | Legacy notification outbox rows and delivery worker | Core workflow outbox + deterministic adapter; future owner-approved provider | migrate | Retain legacy notification path until owner cutover |
| ClickHouse outbox (`clickhouse_outbox*.py`, `clickhouse_outbox_operator.py`) | PostgreSQL ClickHouse outbox and optional analytics projection | Optional analytical projection; core workflow outbox for owned orchestration | owner decision | Retain optional worker/operator until analytics disposition |
| Workflow specs (`services/workflow_specs/*`) | Legacy workflow definitions/worker renderers | Core durable workflow/outbox and state-machine tests | migrate | Retain specs as reference until all spec dispositions are mapped |
| Provider adapters/credentials (`providers.py`, ingestion/notification/remote-sensing/export providers) | Legacy provider HTTP/RPC/notification adapters and credentials | `kokonut_provider` deterministic sandbox records; live adapter only if separately owner-approved | owner decision | Retain existing providers/worker identities until live-provider or retirement decision |
| Gateway scheduler/outbox operator routes and `operator_auth.py` scopes | OIDC route/global capabilities | Core workflow methods and `/ops/providers`/provider route | migrate | Preserve legacy routes/scopes under rollback checkpoint |
| Directus hooks/dashboards and Metabase dashboards | Directus workflow/provider integration views and PostgreSQL joins | Core/provider routes, audit and analytics projections | owner decision | Optional compatibility/reference until reporting parity |
| Candidate tests | PostgreSQL/Gateway/worker acceptance checks | Rust/PocketIC workflow/provider tests and synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

Rollback proof for this domain remains the disposable synthetic import drill
plus core workflow timer/lease/retry/dead-letter/replay/discard and provider
sandbox/disposition/upgrade tests. It is not production rollback evidence;
owner backup/restore and rollback window remain cutover prerequisites.

## Open owner questions

1. **W5/G4 roles and cutover:** Confirm mapping/cutover of legacy
   scheduler/outbox global operator scopes and `worker_id`/`lease_owner`/worker
   DB logins to existing core owner/member governance capabilities, or confirm
   deferral. Is a per-location grant, worker identity model, or role-template
   model in scope, or explicitly deferred?
2. **W4/W6 deferred scope:** Confirm schedule/task-run fields (cron, priority,
   dependency, overlap, run windows, logs) and observability metrics/dashboards
   remain deferred or specify a scoped slice.
3. **Provider cutover/live boundary:** Confirm legacy provider adapter
   disposition and cutover/rollback; live-provider work requires a separate
   owner-approved PR with the inputs in the live-provider proposal (no live
   credentials/network/effects are approved here).
4. **Consumer cutover:** Confirm cutover/rollback actions for scheduler,
   notification, ClickHouse outbox, workflow specs, provider adapters,
   Directus/Metabase and candidate tests.
5. **G6 browser acceptance:** Supply a signed-in Orca browser pass and
   workflow/provider UI capture, or explicitly accept keeping G6 open.

## Browser boundary

`/ops/providers` renders provider configs, deterministic sandbox requests,
independent dispositions, core outbox states, and client-mediated core outbox
actions with rendered/data tests (`ProviderOutboxPage.test.tsx`,
`providerOutboxData.test.ts`). The signed-in Orca browser pass and
workflow/provider UI capture remain open (G6); no browser acceptance is
claimed.

## Non-claims

- Documentation-only mapping; no owner selection, policy approval, OD-12/OD-08
  scope expansion, or live-provider approval is made or implied here.
- No code, schema/migration, Candid/bindings, contract, role-template,
  location-scoped authorization, worker identity model, provider adapter, secret,
  credential, network call, or legacy route/role change.
- No domain retirement, legacy deletion, consumer cutover, automatic migration
  of existing rows, production acceptance, telemetry pipeline, or
  reporting/observability parity is claimed.
- No arbitrary JSON payload, external sink/channel, binary/artifact export,
  live provider effect, or credential storage in canister is approved by this
  document.