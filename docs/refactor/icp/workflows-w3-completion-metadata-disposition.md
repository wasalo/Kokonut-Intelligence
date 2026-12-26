# Workflows W3 workflow-run completion metadata disposition (OD-12)

**Status:** owner-selected W3 explicit deferral recorded 26 Dec 2026;
**docs-only disposition — no new core field/method, schema/Candid/binding,
Wasm change, migration, consumer cutover, legacy deletion or domain retirement
is implemented or approved.** Workflows + providers remains evidence-collection
/ owner decision pending.

Source basis: [workflows + providers retirement](retirement/workflows-providers.md)
G1, [incremental scope](incremental-scope-workflows-outbox.md),
[outbox status mapping](workflows-outbox-status-mapping.md),
[role capability mapping](workflows-providers-role-capability-mapping.md),
[W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md),
[W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md),
`tests/fixtures/icp/workflows_outbox_crosswalk.json`,
`schemas/postgres/117_task_scheduler.sql`,
`164_scheduler_durability.sql`, `services/scheduler/*`,
`rust/crates/kokonut-workflow/src/lib.rs` (`WorkflowRun`, `OutboxEvent`), and
core workflow methods in `rust/canisters/kokonut-core/src/lib.rs`.

## Owner-selected disposition (26 Dec 2026)

Owner selected **W3 explicit deferral**: legacy task-run completion/timing and
error fields remain **legacy reference / deferred** under the rollback
checkpoint. No completion metadata field is added to `WorkflowRun` (or
`OutboxEvent`) in this slice; core keeps existing bounded run/outbox state only.
`WorkflowRun` retains `run_id`, `definition_id`, `tenant_scope`, `due_at_ns`,
`attempts`, `lease`, `status`, `terminal_outcome`, `created_at_ns`,
`updated_at_ns`; `OutboxEvent` retains existing `delivered_at_ns`,
`last_error`, `terminal_reason`, audit/digest/status fields. No new method,
action, status, timestamp, duration, error-summary, log, heartbeat or
per-attempt history field is selected. Any future W3 selection requires a
separate owner-approved PR naming exact field(s), target record, type/bounds,
terminal-transition and replay/conflict invariants, error redaction/bounds,
tests, fixture and rollback path.

| Legacy W3 candidate field / source | Legacy source facts | ICP state today | W3 disposition |
|---|---|---|---|
| `completed_at` / `completed_at_ns` | Legacy `task_run.completed_at` TIMESTAMPTZ; completion timing relative to last run | Core `WorkflowRun` has `updated_at_ns`, `status`/`terminal_outcome` and lease/due timestamps; `OutboxEvent` has `delivered_at_ns` set only on Delivered and preserved on exact replay | **Deferred:** no `completed_at_ns` field, terminal-transition completion timestamp, conversion/semantic mapping or derived default added; existing W1/W2 status/timestamp behavior unchanged |
| `duration_ms` | Legacy `task_run.duration_ms` / `scheduled_task.last_duration_ms` timing | Core has no duration field; bounded timestamps only | **Deferred:** no duration field, derived computation or per-run timing mapping; no unbounded timing metadata |
| `error_message` / bounded error summary | Legacy `task_run.error_message` raw text; worker/log errors | Core has bounded `terminal_outcome` / `last_error` and `terminal_reason` where applicable; no raw error/log payload field | **Deferred:** no `error_summary` field, raw `error_message`/`stdout`/`stderr`/log payload or arbitrary error JSON; no new error taxonomy or redaction rule invented |
| `retry_count` / per-attempt history / `heartbeat_at` / worker logs | Legacy task-run counters/heartbeat/logs and `notification_outbox_attempt` history | Core has `attempts` counter, fixed retry policy, lease expiry and bounded `last_error`/audit only; no per-attempt rows or raw logs | **Deferred:** no per-attempt history, retry_count field, heartbeat field, worker log/stdout/stderr or worker-history table; W5 identity mapping/per-attempt deferral remains unchanged |
| Task-run status and terminal mapping | Legacy task-run/scheduled_task statuses | W2 mapping recorded in [outbox status mapping](workflows-outbox-status-mapping.md) (running→Leased, completed→Delivered, failed/timeout→DeadLettered, cancelled→Discarded; resolved→Discarded with reason) | **Unchanged:** W2 status mapping remains recorded; W3 adds no new status, transition or terminal-outcome behavior |

## Out of scope / non-claims

- No new `WorkflowRun`/`OutboxEvent` field, type, bound, method, action,
  status, timestamp conversion, duration/error-summary/log/heartbeat/per-attempt
  history field or Candid/binding/Wasm/schema/migration change is added or
  approved; no raw stdout/stderr/logs, arbitrary JSON, credentials or provider
  data.
- No code, schema/migration, Candid/bindings, contract, new core field/method,
  Wasm change, consumer cutover, legacy deletion or domain retirement is
  implemented or approved; OD-08 remains sandbox-only/live-deferred, OD-04
  mapping-docs-only, OD-02 Orca gate open and OD-01 synthetic-only.
- Workflows + providers remains evidence-collection / owner decision pending;
  W3 deferral leaves G1 partially-decided (W3/W4/W6 deferred, W5 mapped,
  sink/provider adapters OD-08); G4 consumer cutover and G6 signed-in Orca pass
  remain open; no domain retired or legacy deleted.
