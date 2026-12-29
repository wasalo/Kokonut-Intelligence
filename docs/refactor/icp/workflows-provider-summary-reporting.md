# Workflow outbox and provider operations summary reporting (Phase 9)

**Status:** owner-confirmed Phase 9 reporting scope implemented 28 Dec 2026 under
[reporting scope packet](reporting-scope-workflows-provider-summary.md), the
Phase 9 reporting authorization (26 Dec 2026), and the owner-approved **8192
KiB** core Wasm budget (28 Dec 2026). This is a bounded metadata-only reporting
slice: **Private only**, no Partner/Public summary visibility, no telemetry
pipeline or production monitoring, no binary media, R2/object writes, URL
fetching, live exports, reporting parity, consumer cutover, legacy deletion or
domain retirement is claimed. Workflows + providers remains evidence-collection
/ owner decision pending.

## Confirmed scope implemented

Two independent single-source projections are implemented (no cross-canister
mixed-state digest):

- **Workflow outbox summary (`WorkflowOutboxSummary`, organization-scoped):**
  new core `integration_authorize_organization(domain, organization_id,
  principal)` (configured integration canisters only; rejects registered agents;
  validates org id; returns organization owner/member role without requiring a
  location) and `analytics_workflow_outbox_summary(organization_id, principal)`
  (Analytics integration only; registered-agent denial; organization-level
  `ReadGovernance`). The source scans the organization schedule and outbox
  prefixes up to **512 raw records per family**, propagating decode errors, and
  returns fixed JSON metadata rows for existing `WorkflowRun`/`OutboxEvent`
  records: schedule `run_id`, `definition_id`, `due_at_ns`, `attempts`, closed
  `OutboxStatus`, lease expiry only, timestamps; outbox `event_id`,
  `idempotency_key`, `schema_version`, `payload_digest`,
  `originating_workflow`, status, attempts, max attempts, due time, poisoned,
  lease expiry only, timestamps, delivered time, source table/id. Terminal
  reason/outcome, last error, lease owner/token, retry backoff, actor/worker
  identity and raw logs are excluded; no current-time comparison, lease-age,
  retry/dead-letter count or aggregation is computed.
- **Provider operations summary (`ProviderOperationsSummary`, location-scoped):**
  `kokonut_provider` appends stable ID **6** (`ANALYTICS_CANISTER`) with
  controller-only `provider_configure_analytics_canister`/`provider_analytics_canister`
  and audit `provider_analytics_canister_configured`, plus
  `provider_analytics_operations_summary(organization_id, location_id,
  principal)` callable only by the configured Analytics principal. The source
  re-checks requester `ReadGovernance` via existing provider
  `authorize`/core `integration_authorize(Provider, ...)` (registered agents
  denied), scans the location config and request prefixes up to **512 raw
  records per family**, propagates decode errors, fails closed `InvalidInput`
  on stored scope mismatch, and returns fixed JSON rows: config `provider_id`,
  `kind`, `enabled`, `max_payload_bytes`, `timeout_seconds`, timestamps;
  request `provider_id`, `request_idempotency_key`, `operation`, `payload_digest`,
  `payload_bytes`, `state`, `reconciliation_result`, `human_disposition`,
  `retry_decision`, nullable human-review disposition/reviewed timestamp,
  recorded/observed timestamps. Endpoint/credential/source references,
  descriptions, request-spec path/headers/body digest, external references,
  confirmation digests, failure reasons, actor identities and raw data are
  excluded; provider remains deterministic **sandbox-only**.
- **Analytics projection, trust and digests:** `kokonut_analytics` appends
  stable ID **8** (`PROVIDER_CANISTER`; ID 7 reserved for Forms) with
  controller-only `analytics_configure_provider_canister`/`analytics_provider_canister`
  and audit `analytics_provider_canister_configured`. Appended
  `ProjectionKind::WorkflowOutboxSummary` (deterministic 84-byte key
  `workflows-outbox-v1:<sha256(scope JSON)>`, `location_id = None`) and
  `ProjectionKind::ProviderOperationsSummary` (deterministic 87-byte key
  `provider-operations-v1:<sha256(scope JSON)>`, required location). New
  owner-only `analytics_create_workflow_outbox_summary(input, idempotency_key)`
  and `analytics_create_provider_operations_summary(input, idempotency_key)`
  authorize before replay (organization-level `ManageGovernance` for workflow,
  location-scoped `ManageGovernance` for provider), perform post-await receipt
  rechecks, parse and validate tagged rows/closed status/state/disposition
  spellings, reject generic summary-kind creation, record audit actions
  `analytics_workflow_outbox_summary_created` and
  `analytics_provider_operations_summary_created`, and emit canonical
  payload/source digests with fixed member order, sorted arrays and
  `source_method`/`source_entry_limit: 512`.
  - Org-scoped projection support: analytics reads (`analytics_get_projection`),
    lifecycle transitions (`analytics_verify_projection`/
    `reject`/`publish`), snapshot create/list and export manifest create/list
    authorize through the new organization-level integration check when
    `projection.location_id` is `None`; location-scoped projections keep the
    existing location authorization and checks. Existing Candid method
    signatures are unchanged; workflow projections are read by deterministic
    key with `ReadGovernance`, and `analytics_list_projections` authorizes the
    location context then returns selected-location plus organization-scoped
    (`location_id = None`) projections so org-scoped workflow summaries remain
    reachable for lifecycle/retraction views.
  - `ReportSnapshot` requires `report_digest == payload_digest`;
    `ExportManifest` requires `Json`, `record_count == 1` and existing
    content-digest verification; no artifact, R2 write or export worker is
    added.

## Contract, budget and evidence

- **Candid contract:** combined Traceability + Forms + Workflows/provider tree:
  core adds **3** methods versus the pre-Phase 9 baseline and is **264** methods
  (Workflow adds 2, Traceability adds 1); provider adds **3** (**12 → 15**);
  analytics adds summary/trust/visibility methods and is **28** methods
  (Traceability +1, Forms +3, Workflows/provider +4, summary visibility and
  owner-only retraction +1 on the earlier 19); Forms is **26** methods.
  Readable Candid, compact core metadata and generated TS bindings synced.
  Post-slice #517 reviewed-head CI manifest run `52468058346` measured core
  5,270,612 bytes / 5147.1 KiB (3044.9 KiB headroom; 264 methods), Forms
  906,437 / 885.2 KiB (26), analytics 1,145,815 / 1119.0 KiB (28) and provider
  779,982 / 761.7 KiB (15); exact merge commit/run IDs are recorded in the
  [exact-commit ledger](cutover-and-ledger.md).
- **Local manifest-equivalent measurements (28 Dec 2026, combined Traceability
  + Forms + Workflows/provider tree after rebase):** core **5,287,592 bytes /
  5163.7 KiB** (264 methods; 3028.3 KiB headroom under 8192 KiB), provider
  **778,853 bytes / 760.6 KiB** (15 methods), Forms **907,083 bytes / 885.8 KiB**
  (26 methods), analytics **1,123,152 bytes / 1096.8 KiB** (27 methods); all
  below the owner-approved 8192 KiB budget. Reviewed-head CI manifest run
  `52389114577` measured core **5,270,612 bytes / 5147.1 KiB** (3044.9 KiB
  headroom; 264 methods), Forms **906,437 bytes / 885.2 KiB** (26 methods),
  analytics **1,122,370 bytes / 1096.1 KiB** (27 methods) and provider
  **779,982 bytes / 761.7 KiB** (15 methods); exact merge commit/run IDs are
  recorded in the [exact-commit ledger](cutover-and-ledger.md).
- **Tests/evidence:** canonical vectors in
  `rust/crates/kokonut-analytics/src/lib.rs` for both schemas/keys/digests;
  `rust/canisters/kokonut-analytics/tests/workflows_provider_summary.rs` proves:
  - workflow: core integration-caller/outsider denial, owner-only creation,
    member/outsider denial, scheduled/outbox event creation through timer/claim/
    delivered path, org-scoped projection read/verify/publish, Private-only/
    public-null, snapshot/export metadata gates, replay/conflict/duplicate,
    generic-kind rejection and upgrade persistence;
  - provider: controller-only trust configuration/audit for provider and
    analytics, provider-source caller/outsider denial, owner-only creation and
    member/outsider denial, two configs/two requests including independent
    human disposition, scope/cross-tenant denial, canonical digests, replay/
    conflict/duplicate, generic rejection, Private-only/public-null, snapshot/
    export metadata gates, audit actions and provider/analytics upgrade
    persistence.
  - `python3 scripts/check_icp_contract.py` core 264 / provider 15 / Forms 26 /
    analytics 28 methods and manifest contract checks;
    `python3 scripts/icp_candid_metadata.py --check`.

## Non-claims and rollback

Legacy scheduler/outbox/provider observability metrics, reports and dashboards
(`dashboards/directus/workflow-health.json`, recorded Metabase joins, worker
inventories, legacy Gateway operator routes/scopes, ClickHouse outbox,
workflow specs and provider adapters) remain legacy reference under the
rollback checkpoint; W6 explicit deferral of legacy reporting/observability
selection remains in force, and no telemetry pipeline, monitoring deployment,
lease-age/retry/dead-letter calculation, metric/dashboard mapping or reporting
parity is added. OD-08 live providers remain deferred and sandbox-only; OD-12
consumer cutover remains open; no legacy deletion or cutover is included.
Rollback is reverting the implementation commit(s); appended stable IDs 6
(provider) and 8 (analytics) are additive and existing records remain intact
under the current retention posture; no automatic TTL, legal-hold or artifact
deletion is introduced.
