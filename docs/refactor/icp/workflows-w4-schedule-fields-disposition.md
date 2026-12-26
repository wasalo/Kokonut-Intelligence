# Workflows W4 schedule definition fields disposition (OD-12)

**Status:** owner-selected W4 explicit deferral recorded 25 Dec 2026;
**docs-only disposition — no core field/method, schema/Candid/binding,
scheduler engine, migration, consumer cutover, legacy deletion or domain
retirement is implemented or approved.** Workflows + providers remains
evidence-collection / owner decision pending.

Source basis: [workflows-providers.md](retirement/workflows-providers.md),
[incremental scope](incremental-scope-workflows-outbox.md),
[outbox status mapping](workflows-outbox-status-mapping.md),
[role capability mapping](workflows-providers-role-capability-mapping.md),
`tests/fixtures/icp/workflows_outbox_crosswalk.json`,
`schemas/postgres/117_task_scheduler.sql`,
`schemas/postgres/164_scheduler_durability.sql`,
`schemas/postgres/337_scheduler_ownership.sql`,
`schemas/postgres/371_scheduler_run_windows.sql`, `services/scheduler/*`,
`rust/crates/kokonut-workflow/src/lib.rs` (`WorkflowRun`, `OutboxEvent`,
fixed retry policy), and core workflow schedule/outbox methods in
`rust/canisters/kokonut-core/src/lib.rs`.

## Owner-selected disposition (25 Dec 2026)

Owner selected **W4 explicit deferral**: keep bounded due-at workflow
schedules and explicitly defer legacy scheduler definition/state fields.
Core schedules remain `WorkflowRun` with `run_id`, `definition_id`,
`tenant_scope`, `due_at_ns`, bounded status/attempts/lease/terminal outcome
and timestamps; core outbox retry policy remains fixed source behavior
(`max_attempts=3`, `initial_backoff_ns=1s`, `max_backoff_ns=60s`). No new
core field, method, cron parser, priority queue, dependency graph, overlap
policy, run-window logic, resource execution engine, enable/disable toggle or
arbitrary command args are selected.

| Legacy `scheduled_task`/scheduler field | Legacy meaning | W4 disposition and core boundary |
|---|---|---|
| `module_path` | executable module path | **Deferred**; core schedules carry `definition_id` only and never load arbitrary code paths |
| `cron_expression` | cron schedule | **Deferred**; `schedule_workflow_run` takes `due_at_ns` only; no cron parsing, next-run or period semantics |
| `priority` | critical/high/normal/low priority | **Deferred**; no core priority field or priority queue |
| `timeout_seconds` | per-task timeout | **Deferred**; no core timeout field or execution-timeout enforcement |
| `max_retries` | per-task retry limit | **Deferred**; fixed core retry policy applies; no per-task override |
| `retry_delay_seconds` | per-task retry delay | **Deferred**; fixed core bounded exponential backoff applies; no per-task override |
| `depends_on` | task dependency UUID array | **Deferred**; no job graph or dependency execution |
| `is_enabled` | task enabled state | **Deferred**; no core enable/disable state or toggle method; schedule mutation authorization class is `ManageGovernance` (owner only) as recorded in [role capability mapping](workflows-providers-role-capability-mapping.md); legacy `scheduler:enable`/`scheduler:disable` routes remain legacy reference |
| `last_run_at` | last run timestamp | **Deferred**; no core schedule last-run field; bounded run state lives on `WorkflowRun` |
| `last_duration_ms` | last run duration | **Deferred**; no duration field |
| `consecutive_failures` | failure counter | **Deferred**; no consecutive-failure counter; core stores attempts/terminal outcome only |
| `command_args` | arbitrary JSONB command arguments | **Deferred**; arbitrary JSON args are not accepted; bounded `payload_digest` only |
| `allow_overlap` | overlap policy | **Deferred**; no overlap policy or execution engine |
| `dependency_mode` | `last_completed`/`same_window` mode | **Deferred**; no dependency-mode or window semantics |
| `run_window_at` | run window timestamp | **Deferred**; no run-window semantics |
| `retry_attempt` | retry attempt counter | **Deferred**; core `attempts` counter and fixed retry policy only; no separate retry counter or reset rule |
| `retry_at` | retry due timestamp | **Deferred**; core uses fixed retry policy and `due_at_ns` only |

Adjacent fields already dispositioned elsewhere: `scheduled_task.last_status`
and task-run statuses map via W2 in
[outbox status mapping](workflows-outbox-status-mapping.md);
`next_run_at` maps only to bounded `due_at_ns` due time (no cron/period
semantics or TIMESTAMPTZ-to-nanoseconds conversion approved); lease
`lease_owner`/`lease_token` remain bounded data fields and W5 maps
`worker_id`/`lease_owner` as data fields only to `Lease.owner` in
[role capability mapping](workflows-providers-role-capability-mapping.md).
Lease-expiry/timestamp conversions, task-run completion/timing/log/heartbeat
fields (`completed_at`, `duration_ms`, `error_message`, `retry_count`,
`stdout`, `stderr`, `heartbeat_at`, `attempt_count`) and per-attempt history
remain deferred/owner-gated under W3 (explicitly owner-deferred 26 Dec 2026 in [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md))/W4/W5; no raw logs, heartbeat, worker
history table or automatic migration is added.

## Out of scope / non-claims

- No cron parser, priority queue, timeout/resource enforcement, dependency
  graph, overlap policy, run-window logic, enable/disable core method,
  arbitrary command arguments or executable module loading is added.
- No code, schema/migration, Candid/bindings, new core field/method, retry
  policy change, lease timestamp conversion, scheduler engine change or
  automatic import/migration of legacy rows is implemented or approved.
- W3 workflow completion metadata is explicitly owner-deferred 26 Dec 2026 in [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md); W6
  observability/reporting is explicitly owner-deferred 25 Dec 2026 in
  [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md);
  consumer cutover/rollback, OD-08 live providers/workers and G6 signed-in
  Orca browser gate remain deferred/owner-gated; Workflows + providers remains
  evidence-collection / owner decision pending.
- No legacy scheduler/worker code, schema, route, role, credential or data is
  deleted or cut over, and no production acceptance is claimed.

