# Domain retirement evidence: Workflows + providers

## Status

- Status: evidence-collection
- Owner decision: pending
- Last evidence head: pending

**Owner update (24 Dec 2026, Phase 8 Wave 4 W5):** owner confirmed the
W5 mapping-only disposition in
[workflows role capability mapping](../workflows-providers-role-capability-mapping.md):
legacy Gateway scheduler/outbox global operator scopes and legacy worker/
operator DB logins map to existing caller-derived owner/member
`ReadGovernance` (reads) and `ManageGovernance` (owner-only mutations);
`worker_id`/`lease_owner` are data-field mappings only to bounded core
`Lease.owner` with no identity/authority semantics. No standalone external
worker identity, DB-login role, per-location grant or per-action role-template
model is added; per-attempt history, worker logs/heartbeat and operator-audit
prior counters/payload hashes remain deferred. W4 schedule definition/state
fields are explicitly owner-deferred 25 Dec 2026 in
[W4 schedule fields disposition](../workflows-w4-schedule-fields-disposition.md)
(bounded due-at schedules retained; no cron/dependency/overlap/window engine,
command args or enable/disable toggle); W6 observability/reporting is
explicitly owner-deferred 25 Dec 2026 in
[W6 observability/reporting disposition](../workflows-w6-observability-reporting-disposition.md)
(legacy metrics/dashboards reference; no telemetry pipeline/reporting parity);
W3 completion metadata is explicitly owner-deferred 26 Dec 2026 in
[W3 completion metadata disposition](../workflows-w3-completion-metadata-disposition.md)
(legacy task-run completion/timing/error/log/heartbeat fields reference; no
new WorkflowRun/OutboxEvent field, raw logs/heartbeat or per-attempt history);
live providers remain OD-08 deterministic sandbox-only/deferred; G6 signed-in
Orca gate stays open.
Workflows + providers remains evidence-collection / owner decision pending.
**Owner update (28 Dec 2026, Phase 9 reporting):** owner confirmed the bounded
Private-only metadata-only Workflow outbox and Provider operations summary
scopes and they were implemented per [scope
packet](../reporting-scope-workflows-provider-summary.md) and [implementation
evidence](../workflows-provider-summary-reporting.md) (independent single-source
projections: organization-scoped core schedules/outbox and location-scoped
deterministic sandbox provider configs/requests; per-family 512-record scans,
canonical digests, no telemetry pipeline/lease-age/retry/dead-letter aggregate
calculation/live provider/network port; core 264 / provider 15 / Forms 26 / analytics 27
methods on the combined tree, owner-approved 8192 KiB core budget).
Legacy scheduler/outbox/provider reports, metrics, dashboards and adapters
remain reference; W6/OD-08/OD-12 deferrals and G5/G6 gaps remain open;
Workflows + providers remains evidence-collection / owner decision pending.

## Scope and source lineage

- Domain: Workflows + providers
- Legacy source: scheduler schemas `schemas/postgres/073_measurement_schedule.sql`,
  `117_task_scheduler.sql`, `164_scheduler_durability.sql`,
  `337_scheduler_ownership.sql`, `371_scheduler_run_windows.sql`,
  `747_scheduler_run_event_boundary.sql`, `748_scheduler_executor_privileges.sql`,
  `749_scheduler_operator_actions.sql`; outbox schemas
  `335_clickhouse_outbox.sql`, `374_clickhouse_outbox_operator_audit.sql`,
  `375_notification_outbox.sql`, `434_financial_events_clickhouse_outbox.sql`,
  `646_isolated_clickhouse_outbox_worker.sql`,
  `746_clickhouse_outbox_operator_actions.sql`; seeds
  `050_scheduled_tasks.sql`, `073_measurement_schedule.sql`;
  services `services/scheduler/*`, `services/gateway/scheduler_operator.py`,
  `services/events/notification_outbox.py`,
  `services/ingestion/clickhouse_outbox*.py`,
  `services/gateway/clickhouse_outbox_operator.py`,
  `services/workflow_specs/*`, `services/core/providers.py`,
  `services/ingestion/{eas_provider,rpc_provider}.py`,
  provider/notification/export workers and `services/gateway/operator_auth.py`
  scheduler/outbox route scopes; `extensions/kokonut-hooks/src/*`,
  `dashboards/directus/*`, `dashboards/metabase/*`;
  docs `docs/refactor/worker-*`, `docs/refactor/schedule-ownership-inventory.md`,
  `docs/gateway.md`, `docs/openapi.yaml`;
  candidate tests `tests/test_scheduler_*.py`,
  `tests/test_clickhouse_outbox*.py`, `tests/test_notification_*.py`,
  `tests/test_workflow_spec*.py`, `tests/test_prefect_workflow.py`,
  `tests/test_eas_provider.py`, `tests/test_price_provider_error_redaction.py`,
  `tests/test_remote_sensing_provider_records.py`,
  `tests/test_ingestion_outbox_producers.py`, and related worker/outbox tests.
- ICP source: `kokonut_core` durable workflow schedules/outbox and deterministic
  adapters (`schedule_workflow_run`, `list_workflow_schedules`,
  `list_workflow_outbox`, `claim_workflow_outbox`,
  `mark_workflow_outbox_{delivered,failed,poisoned,requires_human}`,
  `reclaim_workflow_outbox_lease`, `discard_workflow_outbox_event`,
  `replay_workflow_outbox_event`, `dispatch_workflow_outbox_once`);
  pure `rust/crates/kokonut-workflow` (`adapter`, `provider`,
  `provider_sandbox`); separate `kokonut_provider` canister (15 methods) for
  configs, typed requests, deterministic sandbox receipts, independent human
  disposition, reconciliation, idempotency, audit, paging, and upgrade tests;
  Control Plane `/ops/providers` (`ProviderOutboxPage.tsx`,
  `providerOutboxData.ts`, `providerOutboxData.test.ts`,
  `ProviderOutboxPage.test.tsx`) for provider configs, sandbox requests,
  receipts, independent dispositions, and client-mediated core outbox
  reconciliation;
  tests in `rust/canisters/kokonut-core/tests/upgrade_persistence.rs`
  (`workflow_*` tests) and
  `rust/canisters/kokonut-provider/tests/provider_registry.rs`; docs
  [provider-canister.md](../provider-canister.md),
  [provider-sandbox.md](../provider-sandbox.md),
  [provider-boundary-measurement.md](../provider-boundary-measurement.md).
- Source lineage: synthetic fixture only
  (`tests/fixtures/icp-retirement/adelphi/workflows-providers.json`); real
  legacy source version/checksum/row count and mapping require separate owner
  input.

## Parity matrix

| Property | Status | Evidence | Gap |
|---|---|---|---|
| Durable schedules/outbox and leases | covered | Core schedule/outbox methods, timer recovery/missed-work sweep, claim/lease/deliver/fail/poison/requires-human/reclaim/replay/discard tests, atomic approved-proposal outbox intent, paging/cross-tenant/upgrade tests in `upgrade_persistence.rs`; field/status crosswalk in `tests/fixtures/icp/workflows_outbox_crosswalk.json`; W1 `OutboxEvent.delivered_at_ns` set only on Delivered and preserved on exact replay; W2 legacy outbox status mapping recorded in [workflows outbox status mapping](../workflows-outbox-status-mapping.md) | G1: W5 mapping-only recorded 24 Dec 2026 with per-attempt history deferred; W4 legacy schedule definition/state fields explicitly owner-deferred 25 Dec 2026 in [W4 schedule fields disposition](../workflows-w4-schedule-fields-disposition.md); W6 observability/reporting explicitly owner-deferred 25 Dec 2026 in [W6 observability/reporting disposition](../workflows-w6-observability-reporting-disposition.md); W3 completion metadata explicitly owner-deferred 26 Dec 2026 in [W3 completion metadata disposition](../workflows-w3-completion-metadata-disposition.md); sink/provider adapters remain owner-deferred; W2 maps legacy outbox statuses including `resolved → Discarded` with reason; W3 completion metadata explicitly owner-deferred 26 Dec 2026 in [W3 completion metadata disposition](../workflows-w3-completion-metadata-disposition.md); task-run status mapping recorded 17 Dec 2026 |
| Retry, dead-letter, replay, idempotency, conflict | covered | Core bounded retry/dead-letter/replay/discard/requires-human transitions and replay/conflict tests; synthetic import drill covers deterministic dry-run replay and changed-payload replay-key change | — |
| Typed provider adapters and human disposition | partial | `kokonut-workflow` provider/provider_sandbox typed allowlist/request/response/retry rules; separate `kokonut_provider` configs/requests/deterministic sandbox receipts/independent disposition/reconciliation/audit/paging/upgrade tests | G2: legacy provider adapters (`services/core/providers.py`, ingestion/notification/remote-sensing/export workers) are not mapped to provider canister records; owner disposition 17 Dec 2026 keeps deterministic sandbox as the only provider mode and explicitly defers live providers until a separate owner-approved PR supplies/approves all live inputs; legacy adapters remain reference with rollback checkpoint |
| Provider/outbox client workflow | covered | Control Plane `/ops/providers` exposes provider configs, deterministic sandbox requests/receipts, independent human disposition, and core outbox read/claim/deliver/fail/poison/requires-human/reclaim/discard/replay/dispatch actions; typed client wrapper + `providerOutboxData.test.ts` and rendered `ProviderOutboxPage.test.tsx` cover role boundaries, self-review denial, and sandbox-only labels | — |
| Permissions and human gates | partial | Core workflow/provider operations check current authorization; registered agents rejected; provider human disposition requires independent `ReviewGovernance` reviewer and rejects self-review/repeat dispositions; tests cover; crosswalk records worker/operator-scope gaps | G4: legacy Gateway scheduler/outbox operator route scopes, worker identities and operator roles mapped to existing owner/member capabilities (W5 mapping-only 24 Dec 2026; no standalone worker identity/DB-login role/per-location grant/role template; per-attempt history deferred); consumer cutover remains open (OD-12)
| Evidence and consent | partial | Provider sandbox references `sandbox://` only, no network/credentials/external effects; records bounded evidence refs and audit | G1/G2: legacy outbox/provider credential references and payload/evidence fields need explicit owner/data-policy mapping; no secrets or live credentials in canister |
| Replay, idempotency, conflict | covered | Core workflow and provider receipt replay/conflict tests; synthetic import drill covers deterministic replay and changed-payload conflict | — |
| Paging and bounded queries | covered | Core schedules/outbox and provider config/request/audit paging tests | — |
| Audit and cross-tenant denial | covered | Core workflow/provider audit and cross-tenant/outsider denial paired with positive controls; provider controller-only audit; upgrade persistence tests | — |
| Reporting/observability | partial | Core audit/outbox states and provider reconciliation metadata; Phase 9 owner-confirmed Private-only metadata-only Workflow outbox and Provider operations summary slices implemented ([evidence](../workflows-provider-summary-reporting.md)); no telemetry pipeline claim | G5: bounded workflow/provider metadata summaries do not map legacy outbox lease-age/retry/dead-letter/provider metrics, reports or dashboards; W6 explicit deferral remains for legacy reporting/observability selection; no telemetry pipeline, metric/dashboard mapping or reporting parity |
| Upgrade, recovery, and budget | covered | Core workflow/provider upgrade persistence and timer recovery tests; owner-approved 8192 KiB core budget; reviewed-head CI manifest at #511 (`60a337f6`, run `52389114577`) core 5,270,612 bytes / 5147.1 KiB (3044.9 KiB headroom; 264 methods), provider 779,982 bytes / 761.7 KiB (15 methods); production restore/canary remain owner-gated | — |
| Browser/user workflow | partial | `/ops/providers` rendered config/request/disposition/outbox/dispatch tests in `ProviderOutboxPage.test.tsx` | G6: signed-in Orca browser pass and workflow/provider UI capture remain open |

## Consumer inventory

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Core durable workflow and provider canisters | `kokonut_core` workflow methods + `kokonut_provider` methods | Same ICP canisters | retain as reference | Legacy scheduler/outbox stack remains until owner cutover |
| Legacy scheduler engine/worker (`services/scheduler/*`, `services/gateway/scheduler_operator.py`) | PostgreSQL scheduler tables and task runs | Core durable workflow schedules/outbox | migrate | Keep legacy scheduler and database checkpoint until owner rollback window closes |
| Notification outbox (`services/events/notification_outbox.py`, notification worker) | Legacy notification outbox rows and delivery worker | Core workflow outbox + deterministic adapter; future owner-approved provider | migrate | Retain legacy notification path until owner cutover |
| ClickHouse outbox (`services/ingestion/clickhouse_outbox*.py`, `services/gateway/clickhouse_outbox_operator.py`) | PostgreSQL ClickHouse outbox and optional analytics projection | Optional analytical projection; core workflow outbox for owned orchestration | owner decision | Retain optional worker/operator until analytics disposition |
| Workflow specs (`services/workflow_specs/*`) | Legacy workflow definitions and worker renderers | Core durable workflow/outbox and state-machine tests | migrate | Retain specs as reference until all spec dispositions are mapped |
| Provider adapters (`services/core/providers.py`, ingestion/EAS/RPC/notification/remote-sensing/export providers) | Legacy provider HTTP/RPC/notification adapters and credentials | `kokonut_provider` deterministic sandbox records; live adapter only if separately owner-approved | owner decision | Retain existing providers/worker identities until live-provider or retirement decision |
| Gateway scheduler/outbox operator routes and `operator_auth.py` scopes | OIDC route-scoped scheduler/outbox actions | Core workflow methods and `/ops/providers`/provider route | migrate | Preserve legacy routes/scopes under rollback checkpoint |
| Directus hooks/dashboards (`extensions/kokonut-hooks/src/*`, `dashboards/directus/*`) | Directus workflow/provider integration views | Core/Provider routes and audit | owner decision | Optional compatibility layer; retain reference |
| Metabase dashboards (`dashboards/metabase/*` workflow/outbox/status joins) | PostgreSQL workflow/outbox reads | Analytics projections/monitoring evidence | owner decision | Retain reference until reporting/observability parity |
| Candidate tests (`tests/test_scheduler_*.py`, `tests/test_clickhouse_outbox*.py`, `tests/test_notification_*.py`, `tests/test_workflow_spec*.py`, provider/worker tests) | PostgreSQL/Gateway/worker acceptance checks | Rust/PocketIC workflow/provider tests, synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

## Synthetic Adelphi import evidence

- Fixture path: `tests/fixtures/icp-retirement/adelphi/workflows-providers.json`
- Synthetic source id: `synthetic-adelphi-workflows-providers`
- Synthetic source version: `1`
- Synthetic checksum: `ee306010189c1b18150cec401246b71bb7835881dc33102a7bc13ad60957d3d2`
- Row count: `2`
- Dry-run: `2 accepted, 0 rejected, 0 conflicts; deterministic replay equal`
- Rejects/conflicts: `missing mapping: 1 rejected / 1 accepted; existing target: 1 conflict / 1 accepted; apply-time target conflict rejected atomically`
- Independent approval: `requester self-approval rejected; independent synthetic-reviewer approval accepted`
- Apply/reconciliation: `2 applied; reconciles=true; duplicate plan apply rejected`
- Rollback/tombstone: `original reviewer rollback: 2 rolled back, 2 tombstones; requester and double rollback rejected`
- Replay/conflict: `changed payload under the same plan key changes replay key; baseline replay deterministic; core receipt replay/conflict tests cover canister idempotency`
- No-duplicate proof: `ImportStore duplicate plan apply and apply-time target conflict rejected; no partial records or execution`

## Rollback proof

Disposable synthetic drill proves approved apply, target conflict rejection,
requester rollback refusal, independent reviewer rollback with two tombstones,
and double-rollback refusal using `ImportStore`. Core workflow tests prove timer
recovery, leases, retry/dead-letter/replay/discard, provider tests prove
deterministic sandbox and independent disposition, and both survive upgrade.
This is not production rollback evidence; owner backup/restore and rollback
window remain prerequisites for cutover.

## Gap register

| Gap | Blocking | Status | Link or owner decision |
|---|---|---|---|
| G1: Legacy scheduler/job graph/run windows/ownership and ClickHouse/notification outbox schemas/workers not mapped field-by-field to core workflow/outbox records | yes | partially-decided | OD-12 W2 outbox status mapping recorded (including `resolved → Discarded` with reason) and W1 `delivered_at_ns` implemented; W5 mapping-only recorded 24 Dec 2026 with per-attempt history deferred; W4 schedule definition/state fields explicitly owner-deferred 25 Dec 2026 in [W4 schedule fields disposition](../workflows-w4-schedule-fields-disposition.md); W6 observability/reporting explicitly owner-deferred 25 Dec 2026 in [W6 observability/reporting disposition](../workflows-w6-observability-reporting-disposition.md) (legacy metrics/dashboards reference; no telemetry/reporting parity); sink/provider adapters (OD-08) remain deferred/owner-gated |
| G2: Legacy provider adapters and credential/config references not mapped to `kokonut_provider`; live provider remains owner-gated | yes | deferred-owner-decision | Owner disposition 17 Dec 2026: keep deterministic sandbox-only and defer live providers; no live adapter, credentials, network or arbitrary URL is approved; future live work requires separate owner-approved PR with inputs in [live-provider-proposal.md](../live-provider-proposal.md); legacy adapters remain reference with rollback checkpoint; OD-08 sandbox-only/live-deferred; legacy adapters reference with rollback checkpoint; future live work needs separate owner-approved PR with inputs in ../live-provider-proposal.md; no live acceptance ([live-provider-proposal.md](../live-provider-proposal.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-08) |
| G3: No Control Plane provider/outbox reconciliation workflow route or browser evidence (typed client wrapper only) | no | closed | Closed by `/ops/providers` route (`ProviderOutboxPage.tsx`, `providerOutboxData.ts`) with rendered/data tests; signed-in browser capture remains G6 |
| G4: Legacy Gateway scheduler/outbox operator scopes and worker identities need capability/consumer cutover mapping | yes | partially-decided | W5 mapping-only disposition recorded 24 Dec 2026 in [role capability mapping](../workflows-providers-role-capability-mapping.md): legacy operator scopes and worker/operator DB logins map to caller-derived owner/member `ReadGovernance`/`ManageGovernance`; no standalone external worker identity, DB-login role, per-location grant or per-action role template; `worker_id`/`lease_owner` are data-only mappings to bounded `Lease.owner`; per-attempt history deferred; crosswalk fixture records no standalone external worker identity model; consumer cutover/rollback remains open OD-12 |
| G5: Legacy outbox/provider observability, retry/dead-letter/lease metrics, and dashboards not mapped to ICP monitoring/reporting evidence | yes | deferred-owner-decision | W6 explicit deferral recorded 25 Dec 2026 in [W6 observability/reporting disposition](../workflows-w6-observability-reporting-disposition.md): legacy observability metrics/dashboards remain legacy reference, no telemetry pipeline or reporting parity; future selection requires separate owner-approved PR naming exact metrics/dashboards/boundary. OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-workflows-providers.md](../reporting-consumer-mapping-workflows-providers.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; Phase 9 owner-confirmed bounded Private-only metadata-only Workflow outbox and Provider operations summary slices implemented 28 Dec 2026 per [scope](../reporting-scope-workflows-provider-summary.md) and [evidence](../workflows-provider-summary-reporting.md) (core org auth + workflow source, provider analytics trust + source, canonical digests, metadata-only snapshot/export rules, no artifact/R2/telemetry); legacy reports/metrics/dashboards/adapters remain reference. Open OD-04 inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, operational evidence input and any future legacy observability/report/dashboard/projection/digest mapping remain pending |
| G6: Signed-in Orca browser pass and workflow/provider UI evidence remain open | yes | open | Owner browser pass / explicit acceptance of gate open; OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02 and [browser-acceptance-runbook.md](../browser-acceptance-runbook.md) |

## Evidence

- Commands: `python3 -m pytest tests/test_icp_workflows_outbox_crosswalk.py -q`;
  `cd apps/frontend && npm test -- --run
  apps/control-plane/src/modules/general-operations/ProviderOutboxPage.test.tsx
  apps/control-plane/src/modules/general-operations/providerOutboxData.test.ts`;
  `cargo test --locked -p kokonut-core --test upgrade_persistence`;
  `cargo test --locked -p kokonut_provider_canister --test provider_registry`;
  `cargo test --locked -p kokonut-workflow`;
  `cargo test --locked -p kokonut-import --test retirement_fixtures`;
  `python3 scripts/check_icp_retirement_evidence.py --require-all`;
  `python3 scripts/icp_retirement_fixtures.py --check`; frontend
  `cd apps/frontend && npm test` and typecheck/lint/build.
- Crosswalk fixture: `tests/fixtures/icp/workflows_outbox_crosswalk.json`
  accounts for every primary legacy column/core workflow field, secondary
  tables, status vocabularies and boundary notes; owner decision OD-12.
- W1/W2 evidence: `OutboxEvent.delivered_at_ns` tests in
  `rust/crates/kokonut-workflow/src/lib.rs` and
  `upgrade_persistence.rs`; mapping recorded in
  [workflows outbox status mapping](../workflows-outbox-status-mapping.md).
- W5 mapping evidence (24 Dec 2026, docs-only): owner disposition in
  [workflows role capability mapping](../workflows-providers-role-capability-mapping.md)
  maps legacy scheduler/outbox global operator scopes and worker/operator DB
  logins to existing owner/member `ReadGovernance`/`ManageGovernance`,
  records `worker_id`/`lease_owner` as data-only mappings to bounded
  `Lease.owner`, and defers per-attempt history, worker logs/heartbeat and
  operator-audit prior counters/payload hashes; W4/W6 remain deferred, OD-08
  sandbox-only, G6 open, no code/schema/migration.
- W4 schedule-fields disposition (25 Dec 2026, docs-only): owner explicit
  deferral in
  [W4 schedule fields disposition](../workflows-w4-schedule-fields-disposition.md)
  defers legacy `scheduled_task` definition/state fields (`module_path`,
  `cron_expression`, `priority`, `timeout_seconds`, `max_retries`,
  `retry_delay_seconds`, `depends_on`, `is_enabled`, `last_run_at`,
  `last_duration_ms`, `consecutive_failures`, `command_args`,
  `allow_overlap`, `dependency_mode`, `run_window_at`, `retry_attempt`,
  `retry_at`) and retains bounded due-at `WorkflowRun` schedules and fixed
  retry policy; no cron/dependency/overlap/window engine, command args,
  enable/disable toggle or code/schema/Candid/migration change.
- W6 observability/reporting disposition (25 Dec 2026, docs-only): owner
  explicit deferral in
  [W6 observability/reporting disposition](../workflows-w6-observability-reporting-disposition.md)
  keeps legacy lease-age/retry/dead-letter/provider metrics, reports and
  dashboards (`dashboards/directus/workflow-health.json`, recorded
  `dashboards/metabase/*` joins, worker/OpenAPI inventories) as legacy
  reference under OD-04; no telemetry pipeline, metric/dashboard mapping,
  monitoring deployment, retention/TTL change or reporting parity is added;
  future W6 selection requires a separate owner-approved PR naming exact
  metrics/dashboards/boundary and OD-04 policy.
- W3 workflow-run completion metadata disposition (26 Dec 2026, docs-only):
  owner explicit deferral in
  [W3 completion metadata disposition](../workflows-w3-completion-metadata-disposition.md)
  keeps legacy task-run completion/timing/error/log/heartbeat fields as legacy
  reference/deferred; no completed_at_ns/duration_ms/error_summary field,
  method, status, timestamp conversion, raw logs/heartbeat, per-attempt history
  or schema/Candid/Wasm change.
- Artifact budget (reviewed-head CI manifest at #511, reviewed head `60a337f6`,
  run `52389114577`): owner-approved 8192 KiB core budget; core **5,270,612
  bytes / 5147.1 KiB** (**3044.9 KiB headroom**; 264 methods), provider
  **779,982 bytes / 761.7 KiB** (15 methods), Forms **906,437 bytes / 885.2
  KiB** (26 methods), analytics **1,122,370 bytes / 1096.1 KiB** (27 methods).
  Local #511 implementation measurements (core 5,287,592 / 5163.7 KiB;
  analytics 1,123,152 / 1096.8 KiB; provider 778,853 / 760.6 KiB) are
  retained and labeled local in the slice evidence docs.
- Browser/role evidence: `/ops/providers` rendered boundaries/config/request/
  disposition/outbox/dispatch states in `ProviderOutboxPage.test.tsx` and typed
  client behavior in `providerOutboxData.test.ts`; signed-in Orca capture open
  (G6).
- Candid/bindings reproduction: `python3 scripts/check_icp_contract.py` for
  core/provider and `npm run generate:icp-bindings` diff gate;
  `OutboxEvent.delivered_at_ns` and regenerated bindings remain from prior W1
  implementation; no Candid method changes in W3 disposition PR.

- Phase 9 preparation refresh (28 Dec 2026): evidence baseline refreshed at
  `develop` `898d5b724b517750b9ff4fca73c748ea3be58960` (#512; source tree
  unchanged from #511 merge `271a6630`); reviewed-head CI manifest at #511
  (`60a337f6`, run `52389114577`) is core 5,270,612 bytes / 5147.1 KiB
  (3044.9 KiB headroom under the owner-approved 8192 KiB budget; 264 methods),
  Forms 906,437 / 885.2 KiB (26), provider 779,982 / 761.7 KiB (15), analytics
  1,122,370 / 1096.1 KiB (27); [synthetic import rehearsal](../phase-9-synthetic-import-rehearsal.md)
  revalidated all ten synthetic fixtures and the `kokonut-import` drill at
  this head; [owner input manifest](../phase-9-owner-input-manifest.md) keeps
  this domain's real-source inputs `PENDING — owner input`. No real source/
  import, production or retirement claim.

## Owner decision

Preparation refresh (28 Dec 2026): this per-domain decision packet links the
current-head rehearsal and PENDING owner inputs above; all recorded owner
scope inputs and open gates remain unchanged, and the owner decision remains
pending and owner-only.

Recorded owner scope input (16 Dec 2026):
- OD-12 first incremental slice W2+W1: legacy outbox status mapping
  (`resolved` → `Discarded` with reason, no new core status) recorded in
  [workflows outbox status mapping](../workflows-outbox-status-mapping.md); W1
  `delivered_at_ns` implemented on `OutboxEvent` (set on Delivered, cleared on
  replay); task-run status mapping recorded 17 Dec 2026
  (`running→Leased`, `completed→Delivered`, `failed/timeout→DeadLettered`,
  `cancelled→Discarded`, same for `scheduled_task.last_status`); W6 remains
  deferred; W5 mapping-only disposition recorded 24 Dec 2026 in
  [workflows role capability mapping](../workflows-providers-role-capability-mapping.md)
  (legacy worker/operator identities map to existing owner/member capabilities;
  per-attempt history deferred; no standalone worker identity/DB-login role/
  per-location grant/role-template model); W4 legacy scheduler definition/
  state fields explicitly owner-deferred 25 Dec 2026 in
  [W4 schedule fields disposition](../workflows-w4-schedule-fields-disposition.md)
  (bounded due-at schedules retained; no cron/dependency/overlap/window engine,
  command args or enable/disable toggle); W6 observability/reporting
  explicitly owner-deferred 25 Dec 2026 in
  [W6 observability/reporting disposition](../workflows-w6-observability-reporting-disposition.md)
  (legacy metrics/dashboards reference under OD-04; no telemetry pipeline or
  reporting parity); W3 workflow-run completion metadata explicitly
  owner-deferred 26 Dec 2026 in
  [W3 completion metadata disposition](../workflows-w3-completion-metadata-disposition.md)
  (legacy task-run completion/timing/error/log/heartbeat fields reference; no
  new WorkflowRun/OutboxEvent field or schema/Candid change); live-provider
  disposition recorded 17 Dec 2026 — keep
  deterministic sandbox-only and defer live providers per
  [live-provider-proposal.md](../live-provider-proposal.md); no live
  integration, credentials or network effects without a separate
  owner-approved PR.

Recorded batch dispositions (owner decision remains pending; G1/G4 partially-decided; G2/G5 deferred-owner-decision; G6 open):
- OD-01: OD-01 synthetic-only batch disposition; real exports/checksums/mappings/dry-run/apply/reconciliation/rollback remain owner-gated/private ([owner-decision-packet.md](../owner-decision-packet.md) OD-01).
- OD-02: OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02, [browser-acceptance-runbook.md](../browser-acceptance-runbook.md)).
- OD-04: OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-workflows-providers.md](../reporting-consumer-mapping-workflows-providers.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-04). Open owner inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, operational evidence input, and selected observability/report/dashboard/projection/digest mapping remain pending.
- OD-08: OD-08 sandbox-only/live-deferred; legacy adapters reference with rollback checkpoint; future live work needs separate owner-approved PR with inputs in ../live-provider-proposal.md; no live acceptance ([live-provider-proposal.md](../live-provider-proposal.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-08).

<pending: proceed / repeat-evidence / defer / stop — owner only>
