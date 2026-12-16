# Incremental scope proposal — Workflows + outbox (OD-12)

**Status:** owner selected W2 + W1 (delivered_at_ns) as first slice (16 Dec
2026); see [workflows outbox status mapping](workflows-outbox-status-mapping.md).
**No field, worker identity or provider mapping is implemented by this
proposal; the Workflows + providers domain remains evidence-collection / owner
decision pending.**

Source basis: [workflows-providers.md](retirement/workflows-providers.md),
`tests/fixtures/icp/workflows_outbox_crosswalk.json`,
`schemas/postgres/` scheduler/outbox migrations,
`services/gateway/scheduler_operator.py`, `services/gateway/operator_auth.py`,
`services/events/notification_outbox.py`, `services/ingestion/clickhouse_outbox*.py`,
`rust/crates/kokonut-workflow/src/lib.rs`, `rust/canisters/kokonut-core/src/lib.rs`
(workflow schedule/outbox methods), `rust/canisters/kokonut-provider/`.

## Already present in core

- `WorkflowRun` bounded schedule/run record: `run_id`, `definition_id`,
  `tenant_scope`, `due_at_ns`, `attempts`, `lease`, `status`,
  `terminal_outcome`, timestamps.
- `OutboxEvent` bounded event record: `event_id`, `tenant_scope`,
  `idempotency_key`, `schema_version`, `payload_digest`,
  `originating_workflow`, `status` (`Pending`, `Leased`, `RetryScheduled`,
  `Delivered`, `DeadLettered`, `Discarded`), `attempts`, `retry_policy`,
  `due_at_ns`, `lease`, `terminal_reason`, `last_error`, `poisoned`,
  timestamps.
- Fixed retry policy/backoff source behavior (3 attempts, 1s initial, 60s cap),
  durable lease/reclaim/replay/discard/poison/requires-human transitions,
  idempotency/conflict receipts, paging, audit, upgrade persistence,
  `/ops/providers` sandbox and outbox UI.

## Candidate incremental slices

| Slice | Candidate scope | Source facts / owner confirmation needed | Explicitly out of scope |
|---|---|---|---|
| **W1 — Outbox delivery + lineage metadata** | Add `delivered_at_ns: Option<u64>` and/or bounded `source_table`/`source_id` lineage fields to `OutboxEvent`; define whether `delivered_at_ns` is set only on `Delivered` terminal transition and preserved across replay | Legacy `clickhouse_outbox`/`notification_outbox` have `delivered_at`, `source_table`/`source_id`, `source_event_id`; core currently has `updated_at_ns` and `originating_workflow` only. Owner must confirm exact fields, whether lineage is one bounded `source_record` string or separate fields, and replay behavior | Arbitrary JSON payload/columns/rows, sink tables, channels/destination keys, credentials, live provider effects |
| **W2 — Outbox status mapping document** | Record exact legacy → core mapping for `pending`, `processing`, `retryable`, `succeeded`, `dead_letter`, `resolved`, `discarded` and task-run `running`, `completed`, `failed`, `timeout`, `cancelled`; decide whether `resolved` stays a legacy-only operator-audit outcome or adds a new core terminal representation | Crosswalk notes `resolved` has no core `OutboxStatus` variant; core already has `Discarded`/`DeadLettered`/`Delivered`. Owner must confirm whether `resolved → Discarded` (with reason), a new variant, or defer legacy `resolved` rows | Legacy worker lifecycle rewrite, automatic migration of existing rows |
| **W3 — Workflow run completion metadata** | Add `completed_at_ns: Option<u64>` and/or bounded `duration_ms`/`error_summary` if owner selects them for `WorkflowRun`; map `task_run.completed_at`, `duration_ms`, `error_message`, `retry_count`, `worker_id`, `heartbeat_at` | Core has `terminal_outcome`, `updated_at_ns`, `attempts` and lease expiry; raw `stdout`/`stderr` logs are unbounded and proposed to stay legacy/reference. Owner must confirm exact fields and terminal-state invariants | Raw stdout/stderr logs, arbitrary error payloads, external worker identity registry |
| **W4 — Schedule definition fields** | Decide which legacy `scheduled_task` fields (`cron_expression`, `priority`, `timeout_seconds`, `max_retries`, `retry_delay_seconds`, `depends_on`, `is_enabled`, `last_run_at`, `last_duration_ms`, `consecutive_failures`, `command_args`, `allow_overlap`, `dependency_mode`, `run_window_at`) are explicitly deferred versus added to core `WorkflowRun`/new schedule record | Core schedule input carries only `run_id`, `definition_id`, `due_at_ns`; adding cron parsing or job-graph semantics would require owner-confirmed semantics and tests. Proposed default: explicitly defer legacy scheduler fields and keep bounded due-at schedules | Cron/priority/dependency/overlap/resource execution engine, arbitrary command args |
| **W5 — Worker/operator identity + attempt history** | Record/mapping document for legacy Gateway scheduler/outbox operator route scopes and `worker_id`/`lease_owner` to existing core owner/member governance capabilities; decide whether per-attempt history is added as append-only bounded records or deferred | Core authority is caller-derived owner/member capability; crosswalk notes no standalone external worker identity model and core stores only attempts count/last_error | External worker identities, per-attempt raw logs, operator auth rewrite |
| **W6 — Observability/reporting** | Map legacy lease-age/retry/dead-letter/provider metrics and dashboards to ICP monitoring/reporting evidence; no new telemetry pipeline implied | G5 remains owner operational evidence input; reporting/export scope is separate OD-04 input | Production monitoring deployment, live provider/live delivery |

## Proposed first implementation slice (owner selection required)

Recommended smallest candidate: **W2 mapping document + W1 limited to
`delivered_at_ns`** (if owner confirms exact fields/status mapping). W4, W5 and
W6 stay explicit deferrals until separately approved; W3 only if owner selects
the exact completion fields.

Questions for owner:

1. Approve W2 status mapping as proposed (including `resolved` disposition), or
   specify exact mappings?
2. For W1, which exact fields should be added: `delivered_at_ns` only, or also
   bounded source lineage (`source_record` vs `source_table` + `source_id`)?
3. For W3/W4/W5, confirm defer or name the exact fields/history to add next.

## Acceptance gates for any approved slice

- Focused core/kernel PR with typed Candid changes, regenerated bindings,
  receipt replay/conflict, paging, cross-tenant denial, upgrade persistence,
  and budget check within 4096 KiB.
- Preserve bounded strings/digests, fixed retry policy, lease semantics,
  human gates and no arbitrary JSON/credentials/live external effects.
- Update workflows crosswalk/evidence gap statuses without marking the domain
  retired or deleting legacy scheduler/outbox code.

## Non-claims

No live provider, external delivery, ClickHouse/notification sink migration,
worker identity registry, production monitoring, domain retirement, legacy
deletion, cutover or production acceptance is claimed or approved by this
proposal.
