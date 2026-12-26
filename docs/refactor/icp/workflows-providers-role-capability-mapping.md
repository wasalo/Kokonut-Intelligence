# Workflows + providers role/scope → ICP capability mapping (docs-only)

**Status:** documentation-only mapping with owner disposition recorded 24 Dec
2026 (Phase 8 Wave 4 W5 mapping-only decision). This document maps documented
legacy Workflows + providers roles/scopes and worker/operator identities to
existing ICP capabilities; it does **not** add per-action role templates,
location-scoped grants, new capabilities, worker identities, per-attempt
history records, live provider adapters, or remove legacy roles/routes.
Workflows + providers remains evidence-collection / owner decision pending;
OD-12 recorded W1/W2 outbox and task-run status mappings (W1
`delivered_at_ns` implemented) and the W5 mapping-only disposition
(per-attempt history deferred), and OD-08 keeps deterministic sandbox-only
with live providers deferred. W4 schedule definition/state fields are
explicitly owner-deferred 25 Dec 2026 in
[W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md);
W6 observability/reporting is explicitly owner-deferred 25 Dec 2026 in
[W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md);
W3 completion metadata is explicitly owner-deferred 26 Dec 2026 in [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md). Legacy scheduler,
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
  standalone external worker identity model** in ICP; W5 mapping-only records
  that legacy worker/operator identities map to existing owner/member
  governance capabilities with per-attempt history deferred, and live
  workers remain owner-gated.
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
| `scheduler:enable`, `scheduler:disable` | `operator_auth.py` global capabilities for scheduler task enable/disable | No exact core enable/disable operation; schedule mutation authorization class is `ManageGovernance` (owner only) (`schedule_workflow_run`) | Legacy schedule definition/enable fields are explicitly owner-deferred 25 Dec 2026 in [W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md); no cron/dependency engine or toggle parity claimed |
| `clickhouse_outbox:read` | `operator_auth.py` global capability for dead-letter list | `ReadGovernance` (owner or member) (`list_workflow_outbox`) | ClickHouse projection itself remains optional/owner-decision scope |
| `clickhouse_outbox:replay` | `operator_auth.py` global capability for dead-letter replay | `ManageGovernance` (owner only) (`replay_workflow_outbox_event`) | Legacy arbitrary payload/sink/target columns not mapped |
| `clickhouse_outbox:resolve` | `operator_auth.py` global capability for dead-letter resolve | OD-12 W2 maps `resolved` → `Discarded` with reason; core `discard_workflow_outbox_event` requires `ManageGovernance` (owner only) | No new core status; prior operator audit remains legacy history until consumer cutover |
| `clickhouse_outbox:discard` | `operator_auth.py` global capability for dead-letter discard | `ManageGovernance` (owner only) (`discard_workflow_outbox_event`) | Terminal reason recorded on core event/audit |
| Legacy worker/operator identities: `kokonut_scheduler_login`, `kokonut_clickhouse_outbox_login`, `kokonut_notification_enqueue_login`, `kokonut_notification_delivery_login`, `kokonut_clickhouse_outbox_operator_login`; legacy `worker_id`/`lease_owner` fields | `services/common/worker_database.py`, `services/gateway/clickhouse_outbox_operator.py`, scheduler/outbox schemas | No ICP role capability; core workflow mutations require caller-derived `ManageGovernance` (owner only) and reads `ReadGovernance`; lease owner/token are data fields | No standalone external worker identity or DB-login role model; W5 mapping-only recorded 24 Dec 2026 (worker/operator identities map to existing owner/member capabilities; `worker_id`/`lease_owner` are data fields; per-attempt history deferred); legacy workers/credentials remain legacy reference |
| Notification outbox worker paths (`services/events/notification_outbox.py`, notification worker) | Legacy notification outbox rows/worker; no notification operator route scope found in `operator_auth.py` | Core outbox reads `ReadGovernance` (owner/member); delivery/retry/discard mutations `ManageGovernance` (owner only) | Arbitrary JSON payload, channels/destination keys/credentials and notification worker identity remain legacy/owner-gated; W4/W6 deferred; W5 mapping-only recorded 24 Dec 2026 (no standalone worker identity/login model; per-attempt history deferred) |
| Provider adapters/workers (`services/core/providers.py`, ingestion/EAS/RPC/notification/remote-sensing/export workers) | Legacy provider HTTP/RPC/notification adapters and credentials; no provider operator route scope/role template found in `operator_auth.py` | No legacy role-to-capability mapping; `kokonut_provider` operations use `ReadGovernance`/`ManageGovernance`/`ReviewGovernance` as above | OD-08 keeps deterministic sandbox-only and defers live providers; no live adapter, credential, endpoint, network call or arbitrary URL approved; legacy adapters remain reference with rollback checkpoint |

No role-template module exists for scheduler/outbox/provider. Global operator
capabilities in legacy Gateway are accounted for above; no location-scoped
grant or role template is created by this mapping.

## W5 worker/operator identity and attempt history mapping (owner disposition 24 Dec 2026)

Owner confirmed the **W5 mapping-only** disposition: legacy Workflows +
providers worker/operator identities map to existing ICP owner/member
governance capabilities, and per-attempt history remains deferred. This is
mapping evidence only; it adds no code, schema/Candid/binding, worker identity
model, DB-login role, location-scoped grant, per-action role template,
consumer cutover, automatic migration or legacy deletion.

- Legacy Gateway scheduler/outbox global operator scopes map to
  `ReadGovernance` (owner or member) for reads and `ManageGovernance` (owner
  only) for mutation classes; no new core enable/disable toggle, cron engine,
  location grant or operator scope is invented.
- Legacy worker/operator DB logins and `worker_id`/`lease_owner` have no
  standalone ICP worker identity or authority mapping. `worker_id`/`lease_owner`
  map as data fields only to bounded core `Lease.owner`; core lease
  owner/token checks are not authentication, and callers still require
  organization-membership capability.
- Per-attempt history, legacy task-run worker logs/heartbeat/completion fields
  and operator-audit prior counters/payload hashes remain **deferred**; no
  append-only attempt record, worker registry, audit schema change or legacy
  row migration is added.
- W4 schedule definition/state fields are explicitly owner-deferred 25 Dec
  2026 in [W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md);
  W6 observability/reporting is explicitly owner-deferred 25 Dec 2026 in
  [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md);
  W3 completion metadata is explicitly owner-deferred 26 Dec 2026 in [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md); OD-08 keeps providers
  deterministic sandbox-only with live workers/providers deferred; G6
  signed-in Orca pass stays open; the domain remains evidence-collection /
  owner decision pending.

### Legacy operator route scopes

The legacy Gateway OIDC route policies in `operator_auth.py` use global
operator capabilities (`scope_required: False`, `location_id: None`). Their
mapping to existing ICP capabilities is recorded in the legacy table above:
`scheduler:read` and `clickhouse_outbox:read` map to `ReadGovernance`
(owner or member), while scheduler enable/disable mutation authorization and
`clickhouse_outbox:replay`/`resolve`/`discard` map to `ManageGovernance`
(owner only). W2 maps `resolved` to `Discarded` with reason and no new status;
scheduler enable/disable fields remain explicitly owner-deferred under W4
(25 Dec 2026) in
[W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md).

### Legacy worker/operator identities

| Legacy identity / field | Source | ICP mapping | Authority and deferral boundary |
|---|---|---|---|
| `kokonut_scheduler_login` (scheduler worker DB login) | `services/common/worker_database.py`, `services/scheduler/*`, scheduler schemas `748_scheduler_executor_privileges.sql` | No ICP DB login, worker principal or standalone worker role; any caller using core workflow methods is authorized by organization membership: mutations/claims `ManageGovernance` (owner only), reads `ReadGovernance` (owner or member) | Legacy worker login and credentials remain legacy reference; no credential, worker registry or autonomous capability is added |
| `kokonut_clickhouse_outbox_login` (ClickHouse outbox worker DB login) | `services/common/worker_database.py`, `services/ingestion/clickhouse_outbox*.py`, `schemas/postgres/646_isolated_clickhouse_outbox_worker.sql` | Same caller-derived membership mapping: core outbox reads `ReadGovernance`; claim/deliver/fail/poison/requires-human/reclaim/replay/discard `ManageGovernance` (owner only) | ClickHouse projection remains optional/owner-decision scope; no worker identity/login mapping; W4/W6 deferred |
| `kokonut_notification_enqueue_login`, `kokonut_notification_delivery_login` (notification outbox workers) | `services/common/worker_database.py`, `services/events/notification_outbox.py`, `schemas/postgres/375_notification_outbox.sql` | No ICP worker identity/login; core outbox reads `ReadGovernance` (owner/member) and mutations `ManageGovernance` (owner only); notification outbox rows/worker remain legacy reference | No notification channel/destination/credential, live delivery or worker migration is approved; live provider/worker work stays OD-08 deferred |
| `kokonut_clickhouse_outbox_operator_login` (legacy operator-action DB login) | `services/gateway/clickhouse_outbox_operator.py`, `schemas/postgres/746_clickhouse_outbox_operator_actions.sql` | No ICP operator login/principal; legacy operator route scopes map as above (read `ReadGovernance`; replay/resolve/discard `ManageGovernance` owner only) | Core audit actor is the authenticated caller principal, not the legacy operator login; legacy routes/actions stay under rollback checkpoint |
| Other dedicated legacy worker DB logins in `services/common/worker_database.py` (provider/indexer/sensor/agent/export workers) | `services/common/worker_database.py`, provider/ingestion/worker services | No inherent ICP worker login/role mapping; any workflow/provider core operation still requires organization-membership capability and agent rejection applies where implemented | Provider-related adapters stay deterministic sandbox-only under OD-08; other domains' worker logins remain governed by their own domain mappings/owner decisions; live workers remain owner-gated |
| Legacy `worker_id`/`lease_owner` fields | `schemas/postgres/117_task_scheduler.sql`, `164_scheduler_durability.sql`, `335_clickhouse_outbox.sql`, `375_notification_outbox.sql`, scheduler/outbox workers | Data-field mapping only to bounded core `Lease.owner` on `WorkflowRun`/`OutboxEvent`; no identity or authority mapping | Core lease owner/token are validated data fields checked by lease transitions, not authentication; `worker_id` is not an ICP Principal or capability; no standalone worker record or heartbeat field is added |

### Attempt and audit history

| Legacy history source | Legacy facts | ICP state today | W5 disposition |
|---|---|---|---|
| `notification_outbox_attempt` rows | Per-attempt `attempt_number`, `lease_owner`, `lease_token`, `status`, `error_class`, `started_at`, `finished_at` | Core `OutboxEvent` keeps `attempts` count, `last_error`, `lease`, `terminal_reason`, status and timestamps only | **Deferred:** no append-only attempt record, per-attempt history table, error-class taxonomy or automatic row migration is added; legacy attempt rows remain legacy reference |
| Scheduler `task_run` / worker history | Per-run rows with `worker_id`, `attempt_count`, `retry_count`, `heartbeat_at`, `stdout`/`stderr`, `completed_at`, `duration_ms`, `error_message` | Core `WorkflowRun` keeps bounded run state (`attempts`, `status`, `lease`, `terminal_outcome`, `due_at_ns`, timestamps) only | **Deferred:** per-run history, worker logs, heartbeat and completion/timing fields (W3/W4) remain legacy reference; no worker history table or log storage is added |
| `notification_outbox_operator_audit` and `clickhouse_outbox_operator_audit` prior-state fields | `prior_status`, `prior_attempt_count`, `replay_count`, `payload_hash`, `reason` for operator replay/resolve/discard | Core append-only audit records caller actor, action, subject and timestamp; core event `terminal_reason` captures discard/resolve reason where applicable | **Deferred:** audit entries do not gain prior-count/payload-hash fields, and legacy operator audit rows remain legacy history until consumer cutover; no audit schema or import change |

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

## Open owner questions (historical; W5 mapping answered 24 Dec 2026)

1. **W5/G4 roles and cutover (answered 24 Dec 2026):** W5 mapping-only
   disposition recorded above — legacy global operator scopes and worker DB
   logins map to existing owner/member `ReadGovernance`/`ManageGovernance`;
   no per-location grant, worker identity model or role-template model is in
   scope; per-attempt history remains deferred. Consumer cutover/rollback for
   legacy routes/workers remains open (see #4).
2. **W4/W6 deferred scope (W4 and W6 answered 25 Dec 2026):** W4 legacy
   scheduler definition/state fields are explicitly owner-deferred in
   [W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md);
   W6 legacy observability metrics/dashboards are explicitly owner-deferred
   in
   [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md);
   W3 completion metadata is explicitly owner-deferred 26 Dec 2026 in
   [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md);
   task-run logs/heartbeat remain deferred/owner-gated or specify a scoped
   slice.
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

- Documentation-only mapping; the owner-selected W5 mapping-only disposition
  is recorded here (and W4 explicit deferral in the linked disposition), while
  no policy expansion, per-attempt history approval, W4 field implementation,
  W6 observability/reporting implementation, OD-08 live-provider approval or
  consumer cutover is made or implied.
- No code, schema/migration, Candid/bindings, contract, role-template,
  location-scoped authorization, worker identity model, per-attempt history
  record, provider adapter, secret, credential, network call, or legacy
  route/role change.
- No domain retirement, legacy deletion, consumer cutover, automatic migration
  of existing rows, production acceptance, telemetry pipeline, or
  reporting/observability parity is claimed.
- No arbitrary JSON payload, external sink/channel, binary/artifact export,
  live provider effect, or credential storage in canister is approved by this
  document.