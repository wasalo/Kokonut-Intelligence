# Reporting scope packet — Workflows outbox and provider operational summaries (Phase 9)

**Status:** owner-confirmed bounded reporting scope packet (28 Dec 2026) and
implementation evidence in
[Workflow outbox and provider operations summary reporting](workflows-provider-summary-reporting.md).
Under the Phase 9 reporting authorization (26 Dec 2026), **metadata-only**
reporting implementation is authorized after an exact scope packet per
domain/concern is confirmed. Retention/TTL/legal-hold thresholds, binary media,
R2/object writes, URL fetching, live exports, production monitoring, reporting
parity and cutover remain owner-gated.

**Owner confirmation (28 Dec 2026):** all five checkboxes in section 5 were
confirmed as proposed for both independent single-source projections
(`WorkflowOutboxSummary` organization-scoped, 84-byte
`workflows-outbox-v1:<scope_digest>` key; `ProviderOperationsSummary`
location-scoped sandbox configs/requests, 87-byte
`provider-operations-v1:<scope_digest>` key), both Private-only, with canonical
payload/source digests, metadata-only `Json`/`record_count=1` export boundary,
core `integration_authorize_organization` +
`analytics_workflow_outbox_summary`, provider stable ID 6 + 3 methods,
analytics stable ID 8 + 3 methods, existing capability/public-allowlist/W6/
OD-08/OD-12/rollback boundaries, and implementation within the 8192 KiB
owner-approved budget.

**Two independent single-source projections:** this packet proposes two
separate metadata-only report slices in the Workflows + providers domain so
that each digest comes from one canister snapshot and no cross-canister
mixed-state digest is created:

1. `WorkflowOutboxSummary` — organization-scoped durable workflow schedules
   and outbox events from `kokonut_core`.
2. `ProviderOperationsSummary` — location-scoped deterministic sandbox provider
   configs and request receipts from `kokonut_provider`.

Each has its own kind, key, source method and analytics creation method. They
may be implemented in separate focused PRs after confirmation.

## 1A. Proposed source and scope semantics — Workflow outbox summary

- Source semantics: existing core `kokonut_workflow::WorkflowRun` records stored
  in `WORKFLOW_SCHEDULES` and existing `kokonut_workflow::OutboxEvent` records
  stored in `WORKFLOW_OUTBOX`, both already organization-scoped (the records
  carry `tenant_scope` = organization and no location field). No location
  filter is invented or claimed; the summary is organization-scoped. No
  delivery, retry, lease-age, poison, dead-letter or timer computation is
  performed; only existing stored record fields are emitted. No new
  `WorkflowRun`/`OutboxEvent` field, raw logs, heartbeat, per-attempt history or
  W3/W4 legacy field is added or ported.
- Proposed source method and authorization: a new companion core integration
  snapshot `analytics_workflow_outbox_summary(organization_id, principal) ->
  ApiResult<Vec<String>>` callable only by the configured
  `IntegrationDomain::Analytics` canister, with requester registered-agent
  denial and organization-level `ReadGovernance` check (matching existing
  `list_workflow_schedules`/`list_workflow_outbox`). A new core
  `integration_authorize_organization(domain, organization_id, principal) ->
  ApiResult<MembershipRole>` is added for configured integration canisters to
  obtain the point-in-time organization owner/member role without requiring a
  location; it rejects registered agents and validates the organization id,
  and existing `integration_authorize` (location-scoped) is unchanged.
  `analytics_create_workflow_outbox_summary` uses this organization-level
  authorization to require `ManageGovernance` (owner only). Existing paginated
  `list_workflow_schedules`/`list_workflow_outbox` cap a page at 100 via
  `resolve_page_limit` and cannot provide the required one-call bounded
  snapshot, so they are not reused or changed. The source descriptor records
  `source_method: "analytics_workflow_outbox_summary"`.
- Scope inputs: required `organization_id` only. No location, status, time,
  definition, workflow or poisoned filters are included in the first slice.
- Bounded source disclosure: the source method scans the organization schedule
  prefix (`workflowschedule:{organization_id}:`) in stable `run_id` order up
  to the first **512** raw schedule records and the organization outbox
  prefix (`workflowoutbox:{organization_id}:`) in stable `event_id` order up
  to the first **512** raw outbox records. The report records
  `source_entry_limit: 512`, which applies **independently to each family**;
  decode errors propagate and fail closed. It does not claim full-ledger
  completeness, legacy observability/dashboard parity or a new storage/index
  layout. Changing the scan limit, ordering or filter semantics requires a
  separate owner decision.
- Single-snapshot consistency: implementation must build both entry lists and
  both digests from one bounded read in one call via the proposed companion
  source method. It must not combine paged `list_workflow_schedules`/
  `list_workflow_outbox` calls or mix states; retries recompute from the same
  read and workflow/outbox changes require a new projection attempt. No
  mixed-state digest is permitted.
- Excluded fields: no `tenant_scope` (organization is in scope), stored
  `event_emitted` flag, `terminal_outcome`, `terminal_reason`, `last_error`,
  `lease.owner`, `lease.token`, `retry_policy` backoff fields, actor/worker
  identity or raw payload/log/heartbeat data is exposed. Only lease expiry
  time (when a lease exists) is included as fixed metadata; no lease age,
  retry count computation, status count or aggregate metric is derived.

## 1B. Proposed source and scope semantics — Provider operations summary

- Source semantics: existing `kokonut_provider` `ProviderConfigRecord` and
  `ProviderRequestRecord` records at the requested location only; provider
  mode remains deterministic **sandbox-only** (`sandbox://`) under OD-08. No
  live endpoint, credential, network call, arbitrary URL, external effect,
  payload body, request-spec path/header data or new provider record field is
  added or exposed. No status/retry/disposition count, ratio or aggregate
  metric is computed.
- Proposed source method and trust: a new companion `kokonut_provider`
  snapshot `provider_analytics_operations_summary(organization_id, location_id,
  principal) -> Result<Vec<String>, ProviderCanisterError>` callable only by
  the configured Analytics canister principal, with requester authorization
  re-checked through the existing provider `authorize`/core
  `integration_authorize(Provider, ...)` requiring `ReadGovernance` (which
  already rejects registered agents). Existing `provider_list_configs` /
  `provider_list_requests` cap a page at 100 via `resolve_page_limit` and
  cannot provide the required per-family one-call snapshot, so they are not
  reused or changed. The source descriptor records
  `source_method: "provider_analytics_operations_summary"`.
- Proposed trust configuration (append-only wiring; required because provider
  data lives in a separate canister):
  - `kokonut_provider` appends stable memory ID **6** (`ANALYTICS_CANISTER`,
    default anonymous) and adds controller-only
    `provider_configure_analytics_canister(principal)` (rejects anonymous, sets
    the principal, records provider audit
    `provider_analytics_canister_configured`) plus controller-only query
    `provider_analytics_canister()`; existing stable IDs 0–5 and data records
    are unchanged.
  - `kokonut_analytics` appends stable memory ID **8** (`PROVIDER_CANISTER`,
    default anonymous) and adds controller-only
    `analytics_configure_provider_canister(principal)` (rejects anonymous, sets
    the principal, records analytics audit
    `analytics_provider_canister_configured`) plus controller-only query
    `analytics_provider_canister()`. Analytics stable ID **7** is reserved for
    the separate Forms scope packet if both are implemented; existing stable
    IDs 0–6 and data records are unchanged.
- Scope inputs: required `organization_id`, required exact `location_id`. No
  provider/status/time filters are included in the first slice. Provider
  config records and requests are already location-prefix scoped.
- Bounded source disclosure: the source method scans the location config
  prefix (`config:{organization_id}:{location_id}:`) in stable `provider_id`
  order up to the first **512** raw config records and the location request
  prefix (`request:{organization_id}:{location_id}:`) in stable storage-key
  order (`provider_id`, then `request_idempotency_key`) up to the first **512**
  raw request records. The report records `source_entry_limit: 512`, which
  applies **independently to each family**; decode errors propagate, and a
  stored record whose `organization_id`/`location_id` differs from the
  requested scope returns `InvalidInput` (fail closed, no projection/digest
  created). It does not claim full-ledger completeness, legacy
  observability/dashboard parity or a new storage/index layout. Changing the
  scan limit, ordering or filter semantics requires a separate owner decision.
- Single-snapshot consistency: implementation must build both entry lists and
  both digests from one bounded read in one call via the proposed companion
  source method. It must not combine paged provider list calls or mix states;
  retries recompute from the same read and provider changes require a new
  projection attempt. No mixed-state digest is permitted.
- Excluded fields: no `endpoint_ref`, `credential_ref`, `source_record`,
  `source_version`, `created_by`, `updated_by`, `request_spec` (method, path,
  header names, body digest), `request.source_record`/`source_version`/
  `credential_ref`, `request.tenant_scope`, `response.provider_response` raw
  duplicate identity/source fields, `external_reference`,
  `confirmation_digest`, `failure_reason`, `human_review.reason`,
  `human_review.reviewed_by`, `human_review.idempotency_key`, `recorded_by` or
  any raw payload/url/credential/network data is exposed. Only exact fixed
  fields below are included.

## 2A. Proposed metadata-only report contract — Workflow outbox summary

### Projection

- Proposed new closed `ProjectionKind::WorkflowOutboxSummary` appended to the
  analytics enum; no legacy dashboard/metric name is claimed as mapped.
- `projection_key` proposal: `workflows-outbox-v1:<scope_digest>` where
  `scope_digest` is lowercase 64-hex SHA-256 of canonical UTF-8 JSON
  `{"schema":"workflows_outbox_scope.v1","organization_id":"..."}` (fixed
  member order, canonical string escaping below). The literal key is **84
  bytes** (20-byte ASCII prefix + 64 hex), deterministic and within the
  analytics 1–120-byte ID limit. Duplicate key remains `AlreadyExists`; exact
  replay/conflict uses existing analytics idempotency rules.
- Initial visibility proposal: **`Private` only** for this first slice;
  `Partner`/`Public` summary visibility and metadata gates are deferred to a
  separately confirmed slice. Private/partner reads never appear through
  `analytics_public_projection`; no new public projection or reader identity
  is introduced.

### Canonical payload (exactly these fields, fixed order)

```json
{
  "schema": "workflows_outbox.v1",
  "organization_id": "<string>",
  "source_entry_limit": 512,
  "schedules": [
    {
      "run_id": "<string>",
      "definition_id": "<string>",
      "due_at_ns": 0,
      "attempts": 0,
      "status": "pending|leased|retry_scheduled|delivered|dead_lettered|discarded",
      "lease_expires_at_ns": null,
      "created_at_ns": 0,
      "updated_at_ns": 0
    }
  ],
  "outbox": [
    {
      "event_id": "<string>",
      "idempotency_key": "<string>",
      "schema_version": 1,
      "payload_digest": "<string>",
      "originating_workflow": "<string or null>",
      "status": "pending|leased|retry_scheduled|delivered|dead_lettered|discarded",
      "attempts": 0,
      "max_attempts": 3,
      "due_at_ns": 0,
      "poisoned": false,
      "lease_expires_at_ns": null,
      "created_at_ns": 0,
      "updated_at_ns": 0,
      "delivered_at_ns": null,
      "source_table": "<string or null>",
      "source_id": "<string or null>"
    }
  ]
}
```

- `schedules` are sorted ascending by `run_id` UTF-8 byte lexicographic order;
  `outbox` entries are sorted ascending by `event_id` UTF-8 byte lexicographic
  order; both arrays are `[]` when none are included; object member order is
  fixed exactly as shown. `status` uses the existing closed `OutboxStatus`
  spellings above; timestamps/attempts/schema_version/max_attempts are JSON
  numbers; nullable fields are JSON `null` when absent; `lease_expires_at_ns`
  is the existing `lease.expires_at_ns` when a lease is present and `null`
  otherwise; `max_attempts` is `retry_policy.max_attempts`;
  `idempotency_key`, `payload_digest`, `source_table` and `source_id` are the
  existing bounded stored strings. No current time is embedded and no field is
  computed relative to now.
- Canonical JSON byte rule for all digest inputs (payload, source descriptor,
  scope descriptor): UTF-8 without BOM, no insignificant whitespace or trailing
  newline, fixed member order, JSON strings use minimal escapes (`"` -> `\"`,
  `\` -> `\\`, control U+0000–U+001F -> lowercase `\u00xx`; other Unicode raw
  UTF-8; `/` not escaped), booleans/null/unsigned integers use canonical JSON
  tokens.
- `payload_digest`: lowercase 64-hex SHA-256 of canonical payload UTF-8 bytes.
- `source_digest`: lowercase 64-hex SHA-256 of this exact canonical source
  descriptor JSON object (fixed member order; same sorted entries and fields;
  no excluded fields):

```json
{
  "schema": "workflows_outbox_source.v1",
  "organization_id": "<string>",
  "source_method": "analytics_workflow_outbox_summary",
  "source_entry_limit": 512,
  "schedules": [
    {
      "run_id": "<string>",
      "definition_id": "<string>",
      "due_at_ns": 0,
      "attempts": 0,
      "status": "pending|leased|retry_scheduled|delivered|dead_lettered|discarded",
      "lease_expires_at_ns": null,
      "created_at_ns": 0,
      "updated_at_ns": 0
    }
  ],
  "outbox": [
    {
      "event_id": "<string>",
      "idempotency_key": "<string>",
      "schema_version": 1,
      "payload_digest": "<string>",
      "originating_workflow": "<string or null>",
      "status": "pending|leased|retry_scheduled|delivered|dead_lettered|discarded",
      "attempts": 0,
      "max_attempts": 3,
      "due_at_ns": 0,
      "poisoned": false,
      "lease_expires_at_ns": null,
      "created_at_ns": 0,
      "updated_at_ns": 0,
      "delivered_at_ns": null,
      "source_table": "<string or null>",
      "source_id": "<string or null>"
    }
  ]
}
```

- `ReportSnapshot`: existing metadata-only `ReportSnapshot` bound to the
  projection/digests; proposed `report_digest = payload_digest`.
- `ExportManifest`: existing metadata-only `ExportManifest` with proposed
  `format = Json`, `content_digest = payload_digest`, `record_count = 1` (one
  summary object); **no artifact/file is generated and no R2/object write or
  export worker is introduced**.

### Visibility / reader capability mapping

- Private read: existing `ReadGovernance` (owner or member); private/partner
  reads are never exposed through `analytics_public_projection`.
- Create projection/snapshot/export metadata: existing `ManageGovernance`
  (owner only); review/publish: existing `ReviewGovernance` with
  creator/reviewer separation.
- Source method requester check: organization-level `ReadGovernance` plus
  registered-agent denial through the Analytics integration canister, matching
  existing workflow outbox read access.
- Public read: only existing `analytics_public_projection` allowlist after
  published + public + explicit consent + non-empty summary; first slice is
  Private-only so no public summary is enabled. No legacy dashboard, metric,
  CSV/PDF/Zip/binary artifact, live export or external share is added.

## 2B. Proposed metadata-only report contract — Provider operations summary

### Projection

- Proposed new closed `ProjectionKind::ProviderOperationsSummary` appended to
  the analytics enum; no legacy dashboard/metric name is claimed as mapped.
- `projection_key` proposal: `provider-operations-v1:<scope_digest>` where
  `scope_digest` is lowercase 64-hex SHA-256 of canonical UTF-8 JSON
  `{"schema":"provider_operations_scope.v1","organization_id":"...","location_id":"..."}`
  (fixed member order, canonical string escaping below). The literal key is
  **87 bytes** (23-byte ASCII prefix + 64 hex), deterministic and within the
  analytics 1–120-byte ID limit. Duplicate key remains `AlreadyExists`; exact
  replay/conflict uses existing analytics idempotency rules.
- Initial visibility proposal: **`Private` only** for this first slice;
  `Partner`/`Public` summary visibility and metadata gates are deferred to a
  separately confirmed slice. Private/partner reads never appear through
  `analytics_public_projection`; no new public projection or reader identity
  is introduced.

### Canonical payload (exactly these fields, fixed order)

```json
{
  "schema": "provider_operations.v1",
  "organization_id": "<string>",
  "location_id": "<string>",
  "source_entry_limit": 512,
  "configs": [
    {
      "provider_id": "<string>",
      "kind": "webhook_alert|email_notification|chain_read",
      "enabled": false,
      "max_payload_bytes": 0,
      "timeout_seconds": 0,
      "created_at_ns": 0,
      "updated_at_ns": 0
    }
  ],
  "requests": [
    {
      "provider_id": "<string>",
      "request_idempotency_key": "<string>",
      "operation": "deliver|query",
      "payload_digest": "<string>",
      "payload_bytes": 0,
      "state": "confirmed|retryable_failure|permanent_failure|poisoned|requires_human|unknown",
      "reconciliation_result": "not_required|confirmed|not_found|conflict|unknown|requires_human|rejected",
      "human_disposition": "not_required|pending_review|required|approved_replay|rejected|discarded|human_intervention",
      "retry_decision": "retry|no_retry|human",
      "human_review_disposition": "<same HumanDisposition spelling or null>",
      "reviewed_at_ns": null,
      "recorded_at_ns": 0,
      "observed_at_ns": 0
    }
  ]
}
```

- `configs` are sorted ascending by `provider_id` UTF-8 byte lexicographic
  order; `requests` are sorted ascending by `provider_id` then
  `request_idempotency_key` UTF-8 byte lexicographic order (the stored key
  order); both arrays are `[]` when none are included; object member order is
  fixed exactly as shown. `kind` uses `ProviderKind::as_str()` spellings above;
  `operation` uses lowercase `deliver`/`query` for the closed
  `ProviderOperation` variants; `state` uses `AdapterDeliveryState::as_str()`;
  `reconciliation_result` uses `ReconciliationResult::as_str()`;
  `human_disposition` and `human_review_disposition` use
  `HumanDisposition::as_str()` spellings; `retry_decision` maps
  `ProviderRetryDecision::Retry|NoRetry|Human` to `retry|no_retry|human`;
  `human_review_disposition`/`reviewed_at_ns` are JSON `null` when
  `human_review` is absent; timestamps/bytes/timeouts are JSON numbers.
- Canonical JSON byte rule for all digest inputs (payload, source descriptor,
  scope descriptor): UTF-8 without BOM, no insignificant whitespace or trailing
  newline, fixed member order, JSON strings use minimal escapes (`"` -> `\"`,
  `\` -> `\\`, control U+0000–U+001F -> lowercase `\u00xx`; other Unicode raw
  UTF-8; `/` not escaped), booleans/null/unsigned integers use canonical JSON
  tokens.
- `payload_digest`: lowercase 64-hex SHA-256 of canonical payload UTF-8 bytes.
- `source_digest`: lowercase 64-hex SHA-256 of this exact canonical source
  descriptor JSON object (fixed member order; same sorted entries and fields;
  no excluded fields):

```json
{
  "schema": "provider_operations_source.v1",
  "organization_id": "<string>",
  "location_id": "<string>",
  "source_method": "provider_analytics_operations_summary",
  "source_entry_limit": 512,
  "configs": [
    {
      "provider_id": "<string>",
      "kind": "webhook_alert|email_notification|chain_read",
      "enabled": false,
      "max_payload_bytes": 0,
      "timeout_seconds": 0,
      "created_at_ns": 0,
      "updated_at_ns": 0
    }
  ],
  "requests": [
    {
      "provider_id": "<string>",
      "request_idempotency_key": "<string>",
      "operation": "deliver|query",
      "payload_digest": "<string>",
      "payload_bytes": 0,
      "state": "confirmed|retryable_failure|permanent_failure|poisoned|requires_human|unknown",
      "reconciliation_result": "not_required|confirmed|not_found|conflict|unknown|requires_human|rejected",
      "human_disposition": "not_required|pending_review|required|approved_replay|rejected|discarded|human_intervention",
      "retry_decision": "retry|no_retry|human",
      "human_review_disposition": "<same HumanDisposition spelling or null>",
      "reviewed_at_ns": null,
      "recorded_at_ns": 0,
      "observed_at_ns": 0
    }
  ]
}
```

- `ReportSnapshot`: existing metadata-only `ReportSnapshot` bound to the
  projection/digests; proposed `report_digest = payload_digest`.
- `ExportManifest`: existing metadata-only `ExportManifest` with proposed
  `format = Json`, `content_digest = payload_digest`, `record_count = 1` (one
  summary object); **no artifact/file is generated and no R2/object write or
  export worker is introduced**.

### Visibility / reader capability mapping

- Private read: existing `ReadGovernance` (owner or member); private/partner
  reads are never exposed through `analytics_public_projection`.
- Create projection/snapshot/export metadata: existing `ManageGovernance`
  (owner only); review/publish: existing `ReviewGovernance` with
  creator/reviewer separation.
- Source method caller check: only the configured Analytics canister; provider
  re-checks the requester with existing core `integration_authorize(Provider,
  organization_id, location_id, principal)` requiring `ReadGovernance`
  (registered agents denied by core). Analytics creation uses existing
  location-scoped `integration_authorize(Analytics, ...)` requiring
  `ManageGovernance`.
- Public read: only existing `analytics_public_projection` allowlist after
  published + public + explicit consent + non-empty summary; first slice is
  Private-only so no public summary is enabled. No legacy dashboard, metric,
  CSV/PDF/Zip/binary artifact, live export or external share is added.

## 3. Canister contract, source-read and Wasm budget boundary (owner-confirmed)

At #504 reviewed head `829bef12` (ICP foundation manifest run `52241689128`)
the core manifest-equivalent artifact is **5,244,554 bytes / 5121.6 KiB**
(**3070.4 KiB headroom** under the owner-approved 8192 KiB budget, raised from
5120 KiB on 28 December 2026 per
[wasm-opt-packaging.md](wasm-opt-packaging.md) and `AGENTS.md`), with **261
core service methods**; the analytics artifact is **869,792 bytes / 849.4
KiB** (19 methods) and the provider artifact is **757,188 bytes / 739.4 KiB**
(12 methods). Proposed additions: core **261 → 263** methods
(`integration_authorize_organization` and `analytics_workflow_outbox_summary`),
analytics **19 → 23** methods (`analytics_configure_provider_canister`,
`analytics_provider_canister`, `analytics_create_workflow_outbox_summary`,
`analytics_create_provider_operations_summary`), and provider **12 → 15**
methods (`provider_configure_analytics_canister`,
`provider_analytics_canister`, `provider_analytics_operations_summary`).
Other reporting slices may add methods before this is implemented; exact
reviewed-head counts and manifests are recorded in the
[exact-commit ledger](cutover-and-ledger.md). This packet does not authorize a
budget increase, live provider, telemetry pipeline or new storage/index layout.
The owner confirmed implementation within the current **8192 KiB**
owner-approved budget with a stop-and-return rule if any compiled
manifest-equivalent would exceed budget. Combined Traceability + Forms + Workflows/provider
local measurement: core **5,287,592 bytes / 5163.7 KiB** (264 methods, 3028.3
KiB headroom), provider **778,853 bytes / 760.6 KiB** (15 methods), Forms
**907,083 bytes / 885.8 KiB** (26 methods), analytics **1,121,049 bytes /
1094.8 KiB** (27 methods); final reviewed-head CI manifest evidence is recorded
in the [exact-commit ledger](cutover-and-ledger.md).

## 4. Proposed tests and rollback/consumer boundary

- Implementation (after this packet is confirmed) should add deterministic
  unit/fixture coverage for canonical scope/payload/source vectors, all closed
  status/state/disposition spellings and nullable fields, schedule/outbox and
  provider config/request field filters/exclusions, per-family 512-record scan
  bounds, malformed/mismatched stored record fail-closed behavior,
  organization-level authorization with no location required, caller
  configuration checks, controller-only config/audit, registered-agent denial,
  member/outsider/cross-tenant denial, replay/conflict/duplicate/paging/audit,
  generic summary-kind creation rejection, snapshot/export metadata-only gates
  and core/provider/analytics upgrade persistence.
- Legacy scheduler/outbox/provider observability metrics and dashboards
  (`dashboards/directus/workflow-health.json`, recorded
  `dashboards/metabase/*` joins, `docs/refactor/schedule-ownership-inventory.md`,
  worker inventories, legacy Gateway operator routes/scopes, ClickHouse
  outbox, workflow specs, provider adapters) remain legacy reference under the
  rollback checkpoint; W6 explicit deferral of legacy reporting/observability
  selection remains in force for legacy metrics/dashboards and no telemetry
  pipeline, monitoring deployment, lease-age/retry/dead-letter calculation,
  metric mapping or reporting parity is added. OD-08 live providers remain
  deferred and sandbox-only; OD-12 consumer cutover remains open; no legacy
  deletion or cutover is included.
- Rollback: revert the implementation commit(s); appended stable IDs 6
  (provider) and 7/8 (analytics Forms/Provider configuration slots as
  applicable) are additive and existing core/provider/analytics records remain
  intact under the current retention posture; no automatic TTL, legal-hold or
  artifact deletion is introduced. G1/G2/G4/G5/G6 statuses remain unchanged
  except for this bounded metadata-only projection; no domain retirement is
  approved.

## 5. Owner confirmation requested (confirmed 28 Dec 2026)

- [x] Confirm scope semantics for **both** independent single-source
  projections: core organization-scoped `WorkflowRun`/`OutboxEvent` summary
  (no location filter, exact schedules/outbox fields, closed status spellings,
  lease expiry only, no terminal reason/error/owner/token/retry backoff,
  no current-time/lease-age/retry/dead-letter computation or aggregation) and
  provider location-scoped sandbox configs/requests summary (exact fields,
  status/operation/disposition spellings, excluded references/payloads/reasons/
  actors, no live provider/network/credentials/external effect), each with
  per-family 512-record bounded scan via proposed companion methods and no
  legacy telemetry metric/dashboard mapping.
- [x] Confirm projection kind choices (`WorkflowOutboxSummary` 84-byte
  `workflows-outbox-v1:<scope_digest>` key and `ProviderOperationsSummary`
  87-byte `provider-operations-v1:<scope_digest>` key), and **`Private` only**
  for both first slices.
- [x] Confirm canonical payload/source digest rules, `ReportSnapshot`
  `report_digest = payload_digest`, and `ExportManifest` `Json`/`record_count=1`
  metadata-only boundary for both summaries.
- [x] Confirm the API/trust/auth additions and capability mapping: core
  `integration_authorize_organization` and
  `analytics_workflow_outbox_summary`, provider stable ID 6 +
  `provider_configure_analytics_canister`/`provider_analytics_canister`/
  `provider_analytics_operations_summary`, analytics stable ID 8 +
  `analytics_configure_provider_canister`/`analytics_provider_canister` +
  both creation methods, owner-only `ManageGovernance` creation and
  `ReadGovernance` reads, public allowlist gates unchanged, W6/OD-08/OD-12
  deferrals and rollback/legacy-reference boundary, and no binary/R2/live
  export/retention change.
- [x] Confirm the canister contract/source-read/Wasm budget option in section
  3: implement within the current 8192 KiB owner-approved budget (core 261 →
  263, analytics 19 → 23, provider 12 → 15 methods), stop/return for a separate
  owner decision if measured over budget, and disclose the per-family
  512-record source scans.

## 6. Non-claims

This scope packet selects no legacy scheduler/outbox/provider observability
metric, dashboard, report/view or telemetry pipeline mapping, no lease-age/
retry/dead-letter/provider aggregate calculation, no live provider, endpoint,
credential, network call, URL fetch, external effect or payload body exposure,
no consumer cutover/migration, legacy deletion, domain retirement, retention/
TTL/legal-hold threshold, binary media, R2/object write, live export,
production monitoring, reporting parity, production or browser acceptance. No
implementation may begin until the checkboxes above are confirmed by the owner
in a focused implementation PR; all existing owner gates remain open.
