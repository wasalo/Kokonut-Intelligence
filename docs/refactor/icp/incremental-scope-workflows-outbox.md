# Incremental scope proposal — Workflows + outbox (OD-12)

**Status:** owner selected W2 + W1 (`delivered_at_ns`) as first slice (16 Dec
2026); see [workflows outbox status mapping](workflows-outbox-status-mapping.md).
Owner-confirmed Phase 9 W1b outbox source lineage fields (`source_table`/`source_id`)
were implemented 27 Dec 2026 in [W1b source lineage](workflows-w1b-source-lineage.md).
**Owner selected W5 mapping-only disposition 24 Dec 2026 in
[workflows role capability mapping](workflows-providers-role-capability-mapping.md):
legacy worker/operator identities map to existing owner/member
`ReadGovernance`/`ManageGovernance` capabilities with no standalone external
worker identity, DB-login role, per-location grant or role-template model;
per-attempt history remains deferred.**
**Owner selected W4 explicit deferral 25 Dec 2026 in
[W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md):
all legacy `scheduled_task` definition/state fields are deferred and bounded
due-at `WorkflowRun` schedules plus fixed retry policy are retained.**
**Owner selected W6 explicit deferral 25 Dec 2026 in
[W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md):
legacy observability metrics/reports/dashboards remain legacy reference under
OD-04 with no telemetry pipeline, metric/dashboard mapping or reporting
parity.** **Owner selected W3 explicit deferral 26 Dec 2026 in
[W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md):
legacy task-run completion/timing/error/log/heartbeat fields remain legacy
reference/deferred; no `WorkflowRun`/`OutboxEvent` completion field, method,
status or schema/Candid/Wasm change.** No field,
worker identity model or provider mapping is implemented by this proposal; the
Workflows + providers domain remains evidence-collection / owner decision
pending.**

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

## Selected slices and owner decisions (16–26 Dec 2026)

- **W2 + W1 `delivered_at_ns`:** owner selected 16 Dec 2026; outbox and
  task-run status mapping (including `resolved` → `Discarded` with reason, no
  new status) recorded in [workflows outbox status mapping](workflows-outbox-status-mapping.md);
  optional `OutboxEvent.delivered_at_ns` implemented (set only on Delivered,
  preserved on exact replay, cleared on replay). W1 source lineage fields were
  not selected and remain deferred.
- **W5 worker/operator identity + attempt history (mapping-only):** owner
  selected 24 Dec 2026; disposition recorded in
  [workflows role capability mapping](workflows-providers-role-capability-mapping.md).
  Legacy Gateway scheduler/outbox global operator scopes and legacy worker/
  operator DB logins map to existing caller-derived owner/member
  `ReadGovernance` (reads) and `ManageGovernance` (owner-only mutations);
  `worker_id`/`lease_owner` map as data fields only to bounded core
  `Lease.owner` with no identity/authority semantics. No standalone external
  worker identity, DB-login role, per-location grant or per-action role
  template is added. Per-attempt history (`notification_outbox_attempt`,
  task-run worker logs/heartbeat, operator-audit prior counters/payload hashes)
  remains **deferred**; docs-only, no schema/Candid/code/migration.
- **W4 schedule definition fields (explicit deferral):** owner selected
  25 Dec 2026 in [W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md).
  All legacy `scheduled_task` definition/state fields (`module_path`,
  `cron_expression`, `priority`, `timeout_seconds`, `max_retries`,
  `retry_delay_seconds`, `depends_on`, `is_enabled`, `last_run_at`,
  `last_duration_ms`, `consecutive_failures`, `command_args`,
  `allow_overlap`, `dependency_mode`, `run_window_at`, `retry_attempt`,
  `retry_at`) are explicitly deferred; bounded due-at `WorkflowRun` schedules
  and fixed retry policy are retained; no cron parser, dependency/overlap/
  window engine, command args, enable/disable toggle or core field is added.
  Task-run completion/logs/heartbeat remain deferred under W3 (explicit owner
  deferral recorded 26 Dec 2026) and W4. Docs-only, no code/schema/Candid/migration.
- **W6 observability and reporting (explicit deferral):** owner selected
  25 Dec 2026 in [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md).
  Legacy lease-age/retry/dead-letter/provider observability metrics, reports
  and dashboards (`dashboards/directus/workflow-health.json`, recorded
  `dashboards/metabase/*` joins, worker/OpenAPI inventories) remain legacy
  reference under OD-04; no telemetry pipeline, metric/dashboard mapping,
  monitoring deployment, retention/TTL change or reporting parity is added.
  Docs-only, no code/schema/Candid/migration.
- **W3 workflow-run completion metadata (explicit deferral):** owner selected
  26 Dec 2026 in
  [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md).
  Legacy `task_run` completion/timing/error/log/heartbeat fields remain legacy
  reference/deferred; no `completed_at_ns`/`duration_ms`/`error_summary` field,
  method, status, timestamp conversion, raw logs/heartbeat or per-attempt
  history added; existing `WorkflowRun`/`OutboxEvent` bounded state and W1/W2
  mapping unchanged; docs-only, no code/schema/Candid/Wasm/migration.
- **Consumer cutover and browser:** live providers remain OD-08 deterministic
  sandbox-only/live-deferred; legacy route/worker consumer cutover and G6
  signed-in Orca pass remain open owner decisions. No domain retirement or
  legacy deletion.

## Open owner questions (W3 answered 26 Dec 2026)

1. **W1 lineage:** Should any bounded source lineage field
   (`source_record` or `source_table` + `source_id`) be added to `OutboxEvent`
   later, or remain deferred? Current target is `originating_workflow` only.
2. **W3 completion metadata and history (answered 26 Dec 2026):** W3 explicit
   deferral recorded in
   [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md):
   no completion timestamp/duration/error-summary/log/heartbeat/per-attempt
   field added; legacy task-run fields remain legacy reference/deferred; future
   selection requires separate owner-approved PR naming exact fields/bounds/
   terminal/replay invariants/tests.
3. **W5 consumer cutover:** Confirm cutover/rollback actions for legacy
   scheduler/outbox/notification workers, operator routes and DB logins; the
   24 Dec 2026 mapping-only disposition does not approve consumer cutover,
   deletion or credential change.
4. **W6 observability/reporting and provider boundary (W6 answered 25 Dec 2026):**
   W6 legacy observability metrics/dashboards remain legacy reference/deferred
   under OD-04 in [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md);
   any future selection needs exact metrics/dashboards/boundary and OD-04
   policy. Keep live providers/workers deferred under OD-08 unless a separate
   owner-approved live-provider PR supplies all required inputs.
5. **G6 browser acceptance:** Supply a signed-in Orca browser pass and
   workflow/provider UI capture, or explicitly accept keeping G6 open.

## Acceptance gates for any approved slice

- Focused core/kernel PR with typed Candid changes, regenerated bindings,
  receipt replay/conflict, paging, cross-tenant denial, upgrade persistence,
  and budget check within the owner-raised 5120 KiB budget.
- Preserve bounded strings/digests, fixed retry policy, lease semantics,
  human gates and no arbitrary JSON/credentials/live external effects.
- Update workflows crosswalk/evidence gap statuses without marking the domain
  retired or deleting legacy scheduler/outbox code.

## Non-claims

No live provider, external delivery, ClickHouse/notification sink migration,
standalone worker identity model, per-attempt history record, worker registry,
production monitoring, domain retirement, legacy deletion, consumer cutover or
production acceptance is claimed or approved by this proposal.
