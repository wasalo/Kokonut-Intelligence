# Workflows + outbox status mapping (OD-12 W2)

**Status:** owner-selected W2 mapping recorded 16 Dec 2026 and paired with
the focused W1 `delivered_at_ns` increment (implemented on `OutboxEvent`).
**Owner selected W5 mapping-only disposition 24 Dec 2026 in
[workflows role capability mapping](workflows-providers-role-capability-mapping.md)
(worker/operator identities map to existing owner/member capabilities;
per-attempt history deferred; no standalone external worker identity or
DB-login role model).** **Owner selected W4 explicit deferral 25 Dec 2026 in
[W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md)
(all legacy scheduler definition/state fields deferred; bounded due-at
schedules retained).** **Owner selected W6 explicit deferral 25 Dec 2026 in
[W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md)
(legacy observability metrics/reports/dashboards remain legacy reference under
OD-04; no telemetry pipeline or reporting parity).** **Owner selected W3
explicit deferral 26 Dec 2026 in
[W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md)
(legacy task-run completion/timing/error/log/heartbeat fields remain legacy
reference; no new WorkflowRun/OutboxEvent completion field or raw logs/
heartbeat/per-attempt history).** No scheduler/payload/worker
identity model/sink/provider or live-delivery change is implemented by this
document; Workflows + providers remains evidence-collection / owner decision
pending.**

Source basis: [workflows-providers.md](retirement/workflows-providers.md),
[incremental-scope-workflows-outbox.md](incremental-scope-workflows-outbox.md),
`tests/fixtures/icp/workflows_outbox_crosswalk.json`,
`schemas/postgres/` scheduler/outbox migrations,
`rust/crates/kokonut-workflow/src/lib.rs`, and the core workflow/outbox methods.

## Legacy outbox status → core `OutboxStatus`

Applies to legacy `clickhouse_outbox.status` and `notification_outbox.status`:
`pending`, `processing`, `retryable`, `succeeded`, `dead_letter`, `resolved`,
`discarded`.

| Legacy status | Core `OutboxStatus` | Notes |
|---|---|---|
| `pending` | `Pending` | Due/eligible time maps to core `due_at_ns`; attempts/lease fields remain existing core semantics. |
| `processing` | `Leased` | An active processor claim maps to a bounded core `Lease`; no external worker identity is created. |
| `retryable` | `RetryScheduled` | Core fixed retry policy/backoff and due time apply; legacy per-row retry settings are not silently copied. |
| `succeeded` | `Delivered` | Terminal delivered state; W1 `delivered_at_ns` is set only on this transition. |
| `dead_letter` | `DeadLettered` | Terminal dead-letter state; poisoned/human disposition remain existing core flags/transitions. |
| `discarded` | `Discarded` | Terminal discarded state; terminal reason captured on core event/audit as applicable. |
| `resolved` | `Discarded` with reason | Owner decision 16 Dec 2026: no new core `OutboxStatus` variant. Reason is recorded in `OutboxEvent.terminal_reason`; prior state/operator audit remains in legacy history until consumer cutover. |

- Core authority remains caller-derived owner/member workflow governance
  capability; no standalone external worker identity/role model is added.
- Legacy arbitrary JSON `columns`/`rows`/`payload`, target tables/channels,
  destination keys, credentials and live sink/provider effects remain outside
  the core outbox target (W4 explicitly owner-deferred 25 Dec 2026 in
  [W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md);
  W5 mapping-only disposition recorded separately 24 Dec 2026 with per-attempt
  history deferred; W6 explicitly owner-deferred 25 Dec 2026 in
  [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md)).
- No automatic migration of existing legacy rows is implied; this is mapping
  evidence, not a data migration or public parity claim.

## Legacy task-run status mapping (owner-confirmed 17 Dec 2026)

Legacy `task_run` statuses map to core workflow/outbox states as confirmed by
the owner:

| Legacy task-run status | Core `OutboxStatus` |
|---|---|
| `running` | `Leased` |
| `completed` | `Delivered` |
| `failed` | `DeadLettered` |
| `timeout` | `DeadLettered` |
| `cancelled` | `Discarded` |

The unconstrained legacy `scheduled_task.last_status` uses the same mapping.
No scheduler/task-run fields (W4 explicitly owner-deferred 25 Dec 2026 in
[W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md)),
worker identity model or per-attempt history (W5 mapping-only disposition
recorded separately 24 Dec 2026), observability (W6 explicitly owner-deferred
25 Dec 2026 in
[W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md)),
or automatic migration of existing rows is implemented by this mapping; those
remain owner-deferred and no code/import mapping is claimed.

## W1 `delivered_at_ns` contract (paired increment)

- Added optional `delivered_at_ns: Option<u64>` to `OutboxEvent`, set to the
  transition timestamp only when `mark_delivered` moves an event to
  `Delivered`; preserved on exact replay; cleared by `replay` (only
  DeadLettered/Discarded replay, never created from Delivered); `discard` only
  accepts DeadLettered so delivered timestamp cannot originate there. Legacy
  stored events without the field decode as `None` via serde default.
- Candid metadata/bindings, workflow unit test, replay/conflict/upgrade test
  assertions and crosswalk fixture are updated; no arbitrary payload/sink/
  credential fields are added.

## Non-claims

No live provider/sink, ClickHouse/notification worker migration, scheduler
fields (W4 explicitly owner-deferred 25 Dec 2026), standalone worker identity
model or per-attempt history record (W5 mapping-only recorded separately),
observability (W6 explicitly owner-deferred 25 Dec 2026 in
[W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md)),
legacy deletion, domain retirement, consumer cutover or production acceptance
is claimed or approved by this mapping.
