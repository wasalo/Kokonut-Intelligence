# Reporting and consumer mapping — Workflows + providers (OD-04)

**Status:** documentation-only mapping record under the owner-confirmed OD-04
minimal batch posture (19 Dec 2026): **mapping docs only**; legacy reports,
exports and dashboards remain legacy reference; ClickHouse TTL pruning stays
disabled; export manifests remain metadata-only; no binary media, R2/object
write, retention/legal-hold threshold, reporting parity, consumer cutover,
legacy deletion or browser acceptance is approved or implemented. Workflows +
providers remains evidence-collection / owner decision pending. OD-08 keeps
providers deterministic **sandbox-only / live-deferred**.

## Source basis

- **Retirement evidence:** [workflows + providers retirement](retirement/workflows-providers.md)
  records **G5** (blocking, `deferred-owner-decision`): W6 explicit deferral
  recorded 25 Dec 2026 in
  [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md)
  — legacy outbox/provider observability, lease-age/retry/dead-letter metrics
  and dashboards remain legacy reference under OD-04; **G2** (blocking,
  `deferred-owner-decision`):
  legacy provider adapters not mapped to `kokonut_provider`, live provider
  owner-gated; **G4** (blocking, partially-decided): W5 mapping-only recorded
  24 Dec 2026 for legacy Gateway scheduler/outbox operator scopes and worker/
  operator identities (existing owner/member capabilities; no standalone
  worker identity/DB-login role/location grant/role template; per-attempt
  history deferred), while consumer cutover remains open (OD-12); **G6**
  (blocking, open): signed-in Orca browser pass and workflow/provider UI
  evidence remain open. G1 is partially-decided (W1/W2 applied; W5 mapping-only
  recorded; W4 and W6 explicitly owner-deferred 25 Dec 2026 in
  [W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md)
  and
  [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md);
  W3 completion metadata explicitly owner-deferred 26 Dec 2026 in [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md)); G3 is closed. None is
  changed here.
- **Disposition and sync references:**
  [reporting/export/retention disposition](reporting-export-retention-disposition.md),
  [owner decision packet](owner-decision-packet.md) (OD-01, OD-02, OD-04,
  OD-08, OD-12),
  [owner disposition gap sync](owner-disposition-gap-sync-batch-two.md),
  [live-provider scope proposal](live-provider-proposal.md) (owner disposition
  17 Dec 2026: sandbox-only/live-deferred),
  [workflows outbox status mapping](workflows-outbox-status-mapping.md),
  [workflows + outbox scope proposal](incremental-scope-workflows-outbox.md),
  [analytics + reporting scope proposal](incremental-scope-analytics-reporting.md),
  [reporting parity inventory](../reporting-parity-inventory.md),
  [report snapshot export contract](../report-snapshot-export-contract.md),
  [provider canister](provider-canister.md),
  [provider sandbox](provider-sandbox.md),
  [provider boundary measurement](provider-boundary-measurement.md).
- **Current ICP and fixtures:** core durable workflow schedules/outbox and
  deterministic adapters (`schedule_workflow_run`, `list_workflow_schedules`,
  `list_workflow_outbox`, `claim_workflow_outbox`,
  `mark_workflow_outbox_{delivered,failed,poisoned,requires_human}`,
  `reclaim_workflow_outbox_lease`, `discard_workflow_outbox_event`,
  `replay_workflow_outbox_event`, `dispatch_workflow_outbox_once`);
  `rust/crates/kokonut-workflow` (`adapter`, `provider`,
  `provider_sandbox`); `kokonut_provider` canister (12 methods, sandbox-only);
  Control Plane `/ops/providers` (`ProviderOutboxPage.tsx`,
  `providerOutboxData.ts`, `providerOutboxData.test.ts`,
  `ProviderOutboxPage.test.tsx`); tests in
  `rust/canisters/kokonut-core/tests/upgrade_persistence.rs` (`workflow_*`)
  and `rust/canisters/kokonut-provider/tests/provider_registry.rs`;
  `tests/fixtures/icp/workflows_outbox_crosswalk.json` and
  `tests/test_icp_workflows_outbox_crosswalk.py`; W1 `OutboxEvent.delivered_at_ns`
  tests; synthetic fixture
  `tests/fixtures/icp-retirement/adelphi/workflows-providers.json`.
- **Legacy reporting/consumer sources named by the retirement document:**
  scheduler schemas `073_measurement_schedule.sql`, `117_task_scheduler.sql`,
  `164_scheduler_durability.sql`, `337_scheduler_ownership.sql`,
  `371_scheduler_run_windows.sql`, `747_scheduler_run_event_boundary.sql`,
  `748_scheduler_executor_privileges.sql`, `749_scheduler_operator_actions.sql`;
  outbox schemas `335_clickhouse_outbox.sql`,
  `374_clickhouse_outbox_operator_audit.sql`, `375_notification_outbox.sql`,
  `434_financial_events_clickhouse_outbox.sql`,
  `646_isolated_clickhouse_outbox_worker.sql`,
  `746_clickhouse_outbox_operator_actions.sql`; seeds
  `050_scheduled_tasks.sql`, `073_measurement_schedule.sql`;
  services `services/scheduler/*`, `services/gateway/scheduler_operator.py`,
  `services/events/notification_outbox.py`,
  `services/ingestion/clickhouse_outbox*.py`,
  `services/gateway/clickhouse_outbox_operator.py`,
  `services/workflow_specs/*`, `services/core/providers.py`,
  `services/ingestion/eas_provider.py`, `services/ingestion/rpc_provider.py`,
  provider/notification/export workers, `services/gateway/operator_auth.py`;
  `extensions/kokonut-hooks/src/*`, `dashboards/directus/*`,
  `dashboards/directus/workflow-health.json`, recorded `dashboards/metabase/*`
  workflow/outbox/status joins; docs `docs/refactor/schedule-ownership-inventory.md`,
  `docs/refactor/worker-effect-inventory.json`,
  `docs/refactor/worker-job-contract-inventory.json`,
  `docs/refactor/worker-sql-inventory.json`, `docs/gateway.md`,
  `docs/openapi.yaml`; candidate tests `tests/test_scheduler_*.py`,
  `tests/test_clickhouse_outbox*.py`, `tests/test_notification_*.py`,
  `tests/test_workflow_spec*.py`, `tests/test_prefect_workflow.py`,
  `tests/test_eas_provider.py`, `tests/test_price_provider_error_redaction.py`,
  `tests/test_remote_sensing_provider_records.py`,
  `tests/test_ingestion_outbox_producers.py`.

## Current ICP coverage vs legacy reference

| Surface | Current ICP coverage | Legacy reference (exact sources) | Status under OD-04 |
|---|---|---|---|
| Durable workflow / outbox | Core schedule/outbox methods, leases, bounded retry/dead-letter/replay/discard/requires-human transitions, timer recovery, W1 `delivered_at_ns`, W2 status mapping (`resolved`→`Discarded` with reason; task-run mapping recorded); crosswalk fixture; `/ops/providers` core outbox actions | Scheduler schemas `073`, `117`, `164`, `337`, `371`, `747`–`749`; outbox schemas `335`, `374`, `375`, `434`, `646`, `746`; `services/scheduler/*`, `services/events/notification_outbox.py`, `services/ingestion/clickhouse_outbox*.py` | Current durable workflow coverage plus W5 mapping-only disposition recorded 24 Dec 2026 (worker/operator identities map to owner/member capabilities; per-attempt history deferred), W4 explicit owner deferral of legacy schedule fields recorded 25 Dec 2026 and W6 explicit deferral of legacy observability metrics/dashboards recorded 25 Dec 2026 and W3 completion metadata explicit owner deferral recorded 26 Dec 2026 in [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md); G1 W3/W4/W6 dispositions recorded; not reporting/observability parity. |
| Provider canister / sandbox | `kokonut_provider` 15 methods including analytics trust config + bounded metadata summary, configs, typed requests, deterministic `sandbox://` receipts, independent human disposition (`ReviewGovernance`, self-review denial), reconciliation, idempotency, audit, paging, upgrade tests; `/ops/providers` rendered boundaries; sandbox is only provider mode | `services/core/providers.py`, `services/ingestion/eas_provider.py`, `services/ingestion/rpc_provider.py`, provider/notification/export workers, legacy credential/HTTP/RPC adapters | Current sandbox-only coverage; G2 `deferred-owner-decision` under OD-08; no live adapter/credential/network/external effect; legacy adapters remain reference with rollback checkpoint. |
| Reporting / observability / dashboards | Core audit/outbox states and provider reconciliation metadata; **no telemetry pipeline claim**; Phase 9 owner-confirmed Private-only metadata-only Workflow outbox and Provider operations summary slices implemented ([evidence](workflows-provider-summary-reporting.md)); no legacy metrics/dashboard mapping | `dashboards/directus/workflow-health.json`, recorded `dashboards/metabase/*` workflow/outbox/status joins; `docs/refactor/schedule-ownership-inventory.md`, `docs/refactor/worker-*-inventory.json`; `docs/gateway.md`, `docs/openapi.yaml` | Legacy reference. W6 explicitly owner-deferred 25 Dec 2026 in [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md); G5 deferred-owner-decision; no lease-age/retry/dead-letter/provider metric/dashboard mapping or monitoring/reporting parity. |
| ClickHouse outbox / retention | Optional analytical projection; core workflow outbox owns orchestration; **no ClickHouse TTL pruning or retention change** | `services/ingestion/clickhouse_outbox*.py`, `services/gateway/clickhouse_outbox_operator.py`; schemas `335`, `374`, `434`, `646`, `746`; `scripts/check-clickhouse-retention-disposable.py` (reference) | Legacy optional worker/operator retained; owner decision pending; TTL pruning disabled; no retention/legal-hold threshold approved. |
| Browser / consumer routes | `/ops/providers` rendered config/request/disposition/outbox/dispatch tests (`ProviderOutboxPage.test.tsx`, `providerOutboxData.test.ts`) only | `services/gateway/scheduler_operator.py`, `services/gateway/operator_auth.py` scopes; legacy routes/screens | Signed-in Orca capture deferred (OD-02), gate open (G6); G4 consumer/scopes cutover open. |
| Source lineage | Synthetic fixture/drill only | Real source exports/checksums/mappings owner-gated/private | Synthetic-only batch disposition (OD-01); no real-data parity/rollback claim. |

## Consumer mapping

| Consumer | Legacy source files (exact) | Current ICP target / coverage | Recorded retirement action | OD-04 disposition and open owner input |
|---|---|---|---|---|
| Core durable workflow and provider canisters | `kokonut_core` workflow methods + `kokonut_provider` methods | Same ICP canisters | retain as reference | Retained reference; rendered tests only; no reporting parity claim. |
| Legacy scheduler engine/worker | `services/scheduler/*`, `services/gateway/scheduler_operator.py`; scheduler schemas above | Core durable workflow schedules/outbox | migrate | Legacy scheduler/database checkpoint retained; W5 mapping-only recorded 24 Dec 2026; W4 and W6 explicitly owner-deferred 25 Dec 2026; W3 explicitly owner-deferred 26 Dec 2026; G4 consumer cutover remains open; no cutover approved. |
| Notification outbox | `services/events/notification_outbox.py`, notification worker; `375_notification_outbox.sql` | Core workflow outbox + deterministic adapter; future owner-approved provider | migrate | Legacy notification path retained; no worker migration or live delivery approved; OD-08 sandbox-only. |
| ClickHouse outbox | `services/ingestion/clickhouse_outbox*.py`, `services/gateway/clickhouse_outbox_operator.py`; `335_clickhouse_outbox.sql`, `374_clickhouse_outbox_operator_audit.sql`, `434_financial_events_clickhouse_outbox.sql`, `646_isolated_clickhouse_outbox_worker.sql`, `746_clickhouse_outbox_operator_actions.sql` | Optional analytical projection; core workflow outbox for owned orchestration | owner decision | Retained optional worker/operator; ClickHouse retention/TTL owner-input pending and **TTL pruning disabled**; no reporting/export parity. |
| Workflow specs | `services/workflow_specs/*` | Core durable workflow/outbox and state-machine tests | migrate | Retained specs as reference until dispositions mapped; no cutover approved. |
| Provider adapters | `services/core/providers.py`, `services/ingestion/eas_provider.py`, `services/ingestion/rpc_provider.py`, provider/notification/export workers | `kokonut_provider` deterministic sandbox records; live adapter only if separately owner-approved | owner decision | Legacy reference with rollback checkpoint; **G2 deferred-owner-decision** (OD-08); no live endpoint, credentials, network, arbitrary URL or external effect. |
| Gateway scheduler/outbox operator routes | `services/gateway/scheduler_operator.py`, `services/gateway/clickhouse_outbox_operator.py`, `services/gateway/operator_auth.py` | Core workflow methods and `/ops/providers` / provider route | migrate | Legacy routes/scopes under rollback checkpoint; W5 mapping-only recorded 24 Dec 2026; G4 consumer cutover remains open; no migration approved. |
| Directus hooks/dashboards | `extensions/kokonut-hooks/src/*`, `dashboards/directus/*` (including `workflow-health.json`) | Core/Provider routes and audit | owner decision | Legacy reference; optional compatibility layer; no dashboard migration/parity. |
| Metabase dashboards | recorded `dashboards/metabase/*` workflow/outbox/status joins (no exact workflow dashboard file is named in the retirement record) | Analytics projections/monitoring evidence (unmapped) | owner decision | Legacy reference under OD-04; W6 explicitly owner-deferred 25 Dec 2026; G5 deferred-owner-decision; no dashboard cutover or referenced metric parity. |
| Candidate tests | `tests/test_scheduler_*.py`, `tests/test_clickhouse_outbox*.py`, `tests/test_notification_*.py`, `tests/test_workflow_spec*.py`, `tests/test_prefect_workflow.py`, `tests/test_eas_provider.py`, `tests/test_price_provider_error_redaction.py`, `tests/test_remote_sensing_provider_records.py`, `tests/test_ingestion_outbox_producers.py` | Rust/PocketIC workflow/provider tests, synthetic retirement drill | retain as reference | Retained reference; do not delete until the 30-check mapping records disposition. |

## Open owner decisions

1. **OD-04 / W6 / G5 observability and reporting (W6 answered 25 Dec 2026):**
   W6 explicit deferral recorded in
   [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md):
   legacy lease-age/retry/dead-letter/provider metrics, outbox monitors,
   reports and dashboards remain legacy reference under OD-04. Any future
   selection requires a separate owner-approved PR naming exact
   metrics/relations/fields, source digest or monitoring boundary, scope,
   retention/privacy rules, fixture and rollback path. No telemetry pipeline
   or production monitoring deployment is implied.
2. **OD-08 / G2 live-provider deferral:** Keep deterministic sandbox-only and
   defer live providers. No live adapter, endpoint allowlist, credential store/
   secret reference, network call, external effect, live provider route or
   payload export is approved. Any future live work requires a separate
   owner-approved PR supplying the inputs enumerated in
   [live-provider-proposal.md](live-provider-proposal.md) (provider/endpoint,
   protocol schema, credentials/rotation, jurisdiction/privacy/minimization,
   reconciliation, human disposition, metering/budget, incident/rollback,
   observability, security review).
3. **OD-12 / G4 / G1 consumer and worker mapping:** W5 mapping-only recorded
   24 Dec 2026 in [workflows role capability mapping](workflows-providers-role-capability-mapping.md):
   legacy operator scopes and worker/operator identities map to existing
   owner/member capabilities; per-attempt history remains deferred; no
   standalone external worker identity model exists in core. W4 legacy
   schedule definition/state fields are explicitly owner-deferred 25 Dec 2026
   in [W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md);
   W6 observability/reporting is explicitly owner-deferred 25 Dec 2026 in
   [W6 observability/reporting disposition](workflows-w6-observability-reporting-disposition.md);
   W3 completion metadata is explicitly owner-deferred 26 Dec 2026 in [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md) and sink/provider adapters remain
   deferred/owner-gated; consumer cutover/rollback remains an owner decision.
4. **OD-04 retention/legal hold:** Global analytics/ClickHouse retention and
   legal-hold policy remain owner-input pending; TTL pruning stays disabled;
   no threshold approved; `scripts/check-clickhouse-retention-disposable.py`
   remains reference.
5. **OD-01 source lineage:** Real source exports/checksums/mappings/dry-run/
   apply/rollback remain owner-gated/private; synthetic fixture only.
6. **OD-02 browser:** Explicit batch deferral (19 Dec 2026) leaves signed-in
   Orca gate open (G6); no browser acceptance claim.
7. **Consumer cutover:** Confirm reference/migrate/defer and rollback for
   scheduler, notification outbox, ClickHouse outbox, workflow specs, provider
   adapters, legacy operator routes, Directus/Metabase; no cutover approved.

## Explicit non-claims

- No workflow/provider reporting, observability, monitoring, metric or
  dashboard parity, field/view/source-digest mapping or populated-output parity
  is claimed or approved.
- No consumer cutover/migration, legacy scheduler/outbox/provider/worker/
  route/dashboard/script deletion or domain retirement is approved; **G5/G2
  remain `deferred-owner-decision`, G6 remains open, G1/G4 are partially-decided
  with consumer cutover and sink/provider adapters still open**; W3 explicit deferral recorded 26 Dec 2026.
- No live provider adapter, endpoint, credential/secret, network call, URL
  fetch, external effect, live provider route or payload export is approved
  (OD-08).
- No ClickHouse TTL pruning, retention/legal-hold threshold, analytics
  projection parity or public projection is approved; TTL remains disabled.
- No binary media, CSV/PDF/Zip/JSON artifact generation, spreadsheet bridge,
  R2/object write or CID behavior change is approved.
- No real source export/private data, production deployment/acceptance or
  browser acceptance is claimed (OD-01/OD-02); no automatic dispatch or
  external worker provisioning is claimed.