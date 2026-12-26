# Workflows W6 observability and reporting disposition (OD-12)

**Status:** owner-selected W6 explicit deferral recorded 25 Dec 2026;
**docs-only disposition — no telemetry pipeline, metrics computation,
dashboard/report mapping, monitoring deployment, retention/TTL change,
consumer cutover, legacy deletion or domain retirement is implemented or
approved.** Workflows + providers remains evidence-collection / owner decision
pending.

Source basis: [workflows-providers.md](retirement/workflows-providers.md)
G5, [incremental scope](incremental-scope-workflows-outbox.md),
[reporting consumer mapping](reporting-consumer-mapping-workflows-providers.md),
[reporting/export/retention disposition](reporting-export-retention-disposition.md)
(OD-04 minimal batch posture 19 Dec 2026),
[outbox status mapping](workflows-outbox-status-mapping.md),
[role capability mapping](workflows-providers-role-capability-mapping.md),
[W4 schedule fields disposition](workflows-w4-schedule-fields-disposition.md),
`dashboards/directus/workflow-health.json`, recorded `dashboards/metabase/*`
workflow/outbox/status joins, `docs/refactor/schedule-ownership-inventory.md`,
`docs/refactor/worker-*-inventory.json`, `docs/gateway.md`,
`docs/openapi.yaml`, and `tests/fixtures/icp/workflows_outbox_crosswalk.json`.

## Owner-selected disposition (25 Dec 2026)

Owner selected **W6 explicit deferral**: legacy Workflows + providers
observability metrics, reports and dashboards remain **legacy reference**
under the OD-04 mapping-docs-only/minimal retention posture (19 Dec 2026). No
legacy lease-age, retry, dead-letter or provider metric/dashboard is selected
for metadata-only ICP mapping in this slice. Existing core audit/outbox
states and provider reconciliation metadata remain bounded functional
evidence only; `/ops/providers` rendered tests remain functional UI evidence;
no telemetry pipeline, production monitoring, observability parity or
reporting/export parity is claimed or approved.

| Surface | Legacy reference (kept for rollback/reference) | ICP state today | W6 disposition |
|---|---|---|---|
| Legacy outbox/scheduler lease-age, retry and dead-letter observability | Scheduler/outbox schemas (`073`, `117`, `164`, `335`, `374`, `375`, `434`, `646`, `746`–`749`), `services/scheduler/*`, `services/events/notification_outbox.py`, `services/ingestion/clickhouse_outbox*.py`, `services/gateway/clickhouse_outbox_operator.py`; inventory docs `docs/refactor/schedule-ownership-inventory.md` and `docs/refactor/worker-*-inventory.json` | Bounded core outbox/schedule states, attempts count, `last_error`, lease/due/terminal timestamps and audit entries; no metric computation, aggregation, alerting or dashboard projection | **Deferred / legacy reference:** no lease-age/retry/dead-letter metric formula, query, dashboard, telemetry export, alert, retention/TTL or monitoring deployment is added |
| Provider/outbox observability and reconciliation metadata | `services/core/providers.py`, `services/ingestion/eas_provider.py`, `services/ingestion/rpc_provider.py`, provider/notification/export workers and legacy credential/log references | `kokonut_provider` deterministic sandbox records, typed requests/receipts, independent disposition, reconciliation metadata and audit; rendered `/ops/providers` tests; no live provider telemetry | **Deferred / legacy reference:** no live provider/worker telemetry, external monitoring, reporting pipeline or observability parity; OD-08 remains sandbox-only/live-deferred |
| Directus/Metabase dashboards and reports | `dashboards/directus/workflow-health.json`, recorded `dashboards/metabase/*` workflow/outbox/status joins, `extensions/kokonut-hooks/src/*` | Core/Provider routes and audit only; no dashboard/report projection or export-manifest parity | **Deferred / legacy reference:** no dashboard/report migration, ClickHouse projection parity, TTL/retention change, binary media, CSV/PDF/ZIP/JSON artifact or R2/object write |
| Gateway/worker/OpenAPI observability inventories and contracts | `docs/gateway.md`, `docs/openapi.yaml`, `docs/refactor/schedule-ownership-inventory.md`, `docs/refactor/worker-effect-inventory.json`, `docs/refactor/worker-job-contract-inventory.json`, `docs/refactor/worker-sql-inventory.json` | Reference documents only | **Deferred / legacy reference:** no monitoring boundary, metric/API contract, source digest/lineage mapping or fixture parity is approved |
| Signed-in Orca browser capture | Legacy operator workflow/provider screens and rendered `/ops/providers` tests | Rendered `ProviderOutboxPage.test.tsx` and `providerOutboxData.test.ts` only | **Open G6 / OD-02:** W6 disposition does not approve browser capture, UI cutover or browser acceptance |

Any future W6 selection requires a separate owner-approved PR naming the exact
metrics, dashboard/report files, relations/fields, source digest or lineage,
tenant/location/privacy/consent scope, retention/legal-hold policy (OD-04),
fixture and rollback path. No telemetry pipeline or production monitoring
deployment is implied or approved by this disposition.

## Out of scope / non-claims

- No observability metric formula/aggregation, telemetry collector/exporter,
  alerting, dashboard/report projection, production monitoring deployment or
  reporting parity is added or approved.
- No ClickHouse projection parity, TTL pruning change, retention/legal-hold
  threshold, binary media, CSV/PDF/ZIP/JSON artifact generation, spreadsheet
  bridge, R2/object write or public projection is approved.
- No live provider/worker telemetry, credential, network call or external
  effect is approved (OD-08 remains deterministic sandbox-only/live-deferred).
- No code, schema/migration, Candid/bindings, new core field/method, Wasm
  change, consumer cutover, legacy deletion or domain retirement is
  implemented; G6 signed-in Orca gate remains open (OD-02).
- Workflows + providers remains evidence-collection / owner decision pending;
  W6 deferral leaves G5 deferred-owner-decision, G1 partially-decided (W3
  completion metadata explicitly owner-deferred 26 Dec 2026 in
  [W3 completion metadata disposition](workflows-w3-completion-metadata-disposition.md)),
  G2 deferred-owner-decision, G4 partially-decided with consumer cutover open
  and G6 open.
