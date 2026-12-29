# Analytics canister (Phase 7 Completion)

**Status:** separate `kokonut_analytics` canister + core-delegated
authorization + projections/snapshots/export manifests/reconciliation +
PocketIC tests + typed control-plane route. **No arbitrary SQL, private source
inference, provider, chain write, production, or autonomous agent.**

## Boundary and authority

- `kokonut_core` remains the identity/organization/membership authority.
  `configure_integration_canister(Analytics, principal)` is controller-only;
  `integration_authorize(Analytics, organization_id, location_id, principal)`
  is callable only by the configured analytics canister.
- `kokonut_analytics` stores the core principal in stable ID **0**.
  `analytics_configure_core_canister` sets it. Phase 9 Forms capital summary
  appends stable ID **7** for the configured Forms canister principal
  (`analytics_configure_forms_canister` / `analytics_forms_canister`).
- Every protected read/write calls core as an inter-canister **update** and
  treats the role as point-in-time. Registered agents are rejected by core
  delegation.
- Phase 9 True cost statement summary reporting calls core
  `analytics_true_cost_statement_summary` only from the configured Analytics
  canister for the authenticated requester (`ReadRegistry` + registered-agent
  denial), consuming one bounded filtered snapshot (first 512 organization
  entries, location/period filters, verified/published metadata only). The
  analytics canister computes canonical payload/source digests in
  `kokonut-analytics`; no general core source-read capability is added. See
  [True cost statement summary reporting](true-cost-statement-summary-reporting.md).
- Phase 9 Metrics verified-values summary reporting calls core
  `analytics_metric_values_summary` under the same Analytics-only shared
  integration scope helper (bounded first-512 organization metric values,
  location/period/Verified filters, null metric periods unbounded, pipe-
  delimited fixed metadata rows parsed by analytics; no raw input/source/
  actor/public-summary fields). It appends
  `ProjectionKind::VerifiedMetricValuesSummary` and defaults to `Private` (visibility options below). See
  [Metrics verified-values summary reporting](metric-values-summary-reporting.md).
- Phase 9 Harvest loss summary reporting calls core
  `analytics_harvest_loss_summary` under the same shared helper (bounded
  first-512 organization harvest records, strict Gregorian date bounds,
  Verified/Published/location filters, fail-closed malformed stored candidate
  dates, length-prefixed pipe-delimited fixed metadata rows; no reason/quality/
  destination/notes/evidence/source/actor fields). It appends
  `ProjectionKind::HarvestLossSummary` and defaults to `Private` (visibility options below). See
  [Harvest loss summary reporting](harvest-loss-summary-reporting.md).
- Phase 9 Traceability batch/certificate summary reporting calls core
  `analytics_traceability_summary` under the same shared helper (per-family
  first-512 organization batch/event scans, strict Gregorian validation of
  bounds and emitted stored dates, location/date filters, fail-closed malformed
  candidates/missing certificate batches, typed Candid snapshot rows, current
  certificate lifecycle status; no notes/GPS/source/actor/evidence fields). It
  appends `ProjectionKind::TraceabilityBatchCertificateSummary` and is
  defaults to `Private` (visibility options below). See
  [Traceability batch/certificate summary reporting](traceability-summary-reporting.md).
- Phase 9 Forms capital summary reporting calls configured Forms canister
  `forms_analytics_capital_summary` (analytics stable ID **7** stores the Forms
  principal; controller-only `analytics_configure_forms_canister`/getter)
  after core `ManageGovernance` authorization, parses per-family JSON metadata
  rows (first 512 raw records per family; valuations Verified/Published only;
  no formulas/descriptions/evidence/source/actor fields), computes canonical
  digests and appends `ProjectionKind::FormsCapitalSummary` defaults to `Private` (visibility options below). See
  [Forms capital summary reporting](forms-capital-summary-reporting.md).
- Phase 9 Workflow outbox summary reporting calls core
  `analytics_workflow_outbox_summary` under organization-level authorization
  (`integration_authorize_organization`) and returns per-family first-512
  schedule/outbox JSON metadata rows; appends
  `ProjectionKind::WorkflowOutboxSummary` (org-scoped, location_id None) and is
  defaults to `Private` (visibility options below). See
  [Workflow outbox and provider operations summary reporting](workflows-provider-summary-reporting.md).
- Phase 9 Provider operations summary reporting calls configured provider
  canister `provider_analytics_operations_summary` (analytics stable ID **8**
  stores provider principal; ID **7** stores Forms principal; controller-only
  `analytics_configure_provider_canister`/getter) and returns location-scoped
  first-512 config/request JSON metadata rows (sandbox-only); appends
  `ProjectionKind::ProviderOperationsSummary` defaults to `Private` (visibility
  options below). See
  [Workflow outbox and provider operations summary reporting](workflows-provider-summary-reporting.md).
- Phase 9 Partner/Public summary visibility and retraction: the seven dedicated
  summary creation inputs add optional Candid fields `visibility:
  opt ProjectionVisibility`, `public_summary: opt text` and `public_consent:
  opt bool` (stored as Options and canonicalized; `Private` default with no
  consent/summary; `Partner` metadata-only with existing `ReadGovernance`
  owner/member reads and never public; `Public` requires explicit consent +
  non-empty operator-authored summary <= 4096 bytes and reuses the unchanged
  Published + Public + consent + summary allowlist). Optional wire fields preserve
  old `.did` callers; missing new fields in pre-upgrade stored summary receipts
  decode as `Private`/`None`/`false` for backward-compatible replay; no new
  stable memory ID or record version is added. Deterministic scope keys,
  canonical payload/source digests, one projection per scope and snapshots/
  exports are unchanged. `analytics_retract_projection` lets an owner retract a
  Published summary to Rejected with required reason/audit/replay and immediate
  public `null`; no delete or retention change. See
  [visibility scope](reporting-scope-partner-public-visibility.md) and
  [implementation evidence](partner-public-summary-visibility-reporting.md).
- Org-scoped projection support: analytics read/get, lifecycle transitions,
  snapshot create/list and export manifest create/list authorize through core
  `integration_authorize_organization` when `projection.location_id` is `None`;
  org-scoped authorization behavior is unchanged (the summary visibility input
  fields and retract method are additive Candid changes noted below) and
  `analytics_list_projections` authorizes the selected location context while
  returning both selected-location projections and organization-scoped
  (`location_id = None`) projections so org-scoped summaries are reachable for
  owner lifecycle/retraction controls; the page's "Fill from current
  projections" reconciliation helper remains filtered to the selected location
  to match location-only reconciliation scope, and an unknown/unauthorized
  location still fails closed through core delegation.
- `ReadGovernance` protects private reads/reconciliation; `ManageGovernance`
  protects projection/snapshot/export creation; `ReviewGovernance` protects
  verify/reject/publish. The kernel enforces creator/reviewer separation and
  public consent + non-empty summary before publication.
- Projections require a location for authorization. Public output is only the
  `analytics_public_projection` query, which returns `null` unless the
  projection is published, public, consented, and has a non-empty summary.

## Stable state

| ID | Contents |
|---:|---|
| 0 | configured core canister principal |
| 1 | projections |
| 2 | report snapshots |
| 3 | export manifests |
| 4 | idempotency receipts |
| 5 | append-only audit events |
| 6 | audit sequence counter |
| 7 | configured Forms canister principal (Phase 9 Forms capital summary) |
| 8 | configured provider canister principal (Phase 9 Workflows/provider summary) |

All records use `kokonut-storage` versioned CBOR envelopes. Stable IDs are
append-only; no production state migration is claimed.

## Candid surface

- `analytics_configure_core_canister(principal)` /
  `analytics_core_canister()`: controller-only core trust configuration.
- `analytics_configure_forms_canister(principal)` /
  `analytics_forms_canister()`: controller-only Forms trust configuration with
  audit `analytics_forms_canister_configured`.
- `analytics_configure_provider_canister(principal)` /
  `analytics_provider_canister()`: controller-only provider trust configuration
  with audit `analytics_provider_canister_configured`.
- `analytics_create_projection(input, idempotency_key)`: owner-only create;
  exact replay returns the original; changed input conflicts; duplicate id is
  `AlreadyExists`. Phase 9 summary kinds (`TrueCostStatementSummary`,
  `VerifiedMetricValuesSummary`, `HarvestLossSummary`,
  `TraceabilityBatchCertificateSummary`, `FormsCapitalSummary`,
  `WorkflowOutboxSummary`, `ProviderOperationsSummary`) are rejected here and
  must use their dedicated methods below.
- All seven dedicated summary creation methods below accept the extended input
  fields `visibility: Option<ProjectionVisibility>`, `public_summary:
  Option<String>` and `public_consent: Option<bool>` (Candid `opt
  ProjectionVisibility` / `opt text` / `opt bool`), normalized and validated
  before authorization/source await: `None` defaults to `Private`/`false`;
  `Private`/`Partner` require no consent and no summary; `Public` requires
  explicit consent and a trimmed non-empty `public_summary` (<= 4096 UTF-8
  bytes). Optional wire fields preserve old `.did` callers and canonicalize
  defaults for replay. The persisted projection stores the validated
  visibility/summary/consent; canonical digests, deterministic keys, replay/
  conflict and duplicate-key rules are unchanged (visibility chosen at
  creation, immutable; changed metadata under an existing idempotency key
  conflicts; duplicate scope key is `AlreadyExists`).
- `analytics_create_true_cost_statement_summary(input, idempotency_key)`:
  owner-only create of a visibility-selected `TrueCostStatementSummary` projection with
  deterministic 86-byte key `truecost-statement-v1:<scope_sha256>`, canonical
  payload/source digests from one bounded core snapshot, required location,
  optional period bounds, exact replay, changed-input conflict and duplicate-key
  `AlreadyExists`.
- `analytics_create_metric_values_summary(input, idempotency_key)`: owner-only
  create of a visibility-selected `VerifiedMetricValuesSummary` projection with
  deterministic 83-byte key `metrics-summary-v1:<scope_sha256>`, canonical
  payload/source digests from one bounded core metric snapshot (Verified only,
  required location, optional period bounds with null periods unbounded), exact
  replay, post-await receipt recheck, changed-input conflict and duplicate-key
  `AlreadyExists`.
- `analytics_create_harvest_loss_summary(input, idempotency_key)`: owner-only
  create of a visibility-selected `HarvestLossSummary` projection with
  deterministic
  88-byte key `harvest-loss-summary-v1:<scope_sha256>`, strict Gregorian date
  bound validation, canonical payload/source digests from one bounded core
  harvest snapshot (Verified/Published only, required location, optional
  inclusive dates, malformed stored candidates fail closed), exact replay,
  post-await receipt recheck, changed-input conflict and duplicate-key
  `AlreadyExists`.
- `analytics_create_traceability_summary(input, idempotency_key)`: owner-only
  create of a visibility-selected `TraceabilityBatchCertificateSummary`
  projection with
  deterministic 88-byte key `traceability-summary-v1:<scope_sha256>`, strict
  Gregorian bounds and stored-date validation, canonical payload/source digests
  from one bounded core batch/certificate snapshot (per-family 512 scan,
  required location, optional inclusive `harvest_date` bounds, malformed
  candidates/missing certificate batches fail closed), exact replay, post-await
  receipt recheck, changed-input conflict and duplicate-key `AlreadyExists`.
- `analytics_create_forms_capital_summary(input, idempotency_key)`: owner-only
  create of a visibility-selected `FormsCapitalSummary` projection with
  deterministic
  81-byte key `forms-capital-v1:<scope_sha256>`, canonical payload/source
  digests across the four bounded Forms families, exact replay, post-await
  receipt recheck, changed-input conflict and duplicate-key `AlreadyExists`.
- `analytics_create_workflow_outbox_summary(input, idempotency_key)`:
  owner-only create of a visibility-selected organization-scoped
  `WorkflowOutboxSummary` projection with deterministic 84-byte key
  `workflows-outbox-v1:<scope_sha256>`, canonical payload/source digests from
  one bounded core schedule/outbox snapshot, exact replay, post-await receipt
  recheck, conflict/duplicate handling and org-level authorization for read,
  snapshot, export and lifecycle transitions.
- `analytics_create_provider_operations_summary(input, idempotency_key)`:
  owner-only create of a visibility-selected `ProviderOperationsSummary`
  projection with deterministic 87-byte key `provider-operations-v1:<scope_sha256>`,
  canonical payload/source digests from one bounded provider config/request
  snapshot (sandbox-only), exact replay, post-await receipt recheck,
  conflict/duplicate handling and metadata-only snapshot/export gates.
- `analytics_list_projections(organization_id, location_id, after, limit)` and
  `analytics_get_projection(...)`: bounded member/owner reads through core
  delegation; the list includes selected-location and organization-scoped
  (`location_id = None`) projections under the location/org read authorization
  so org-scoped Workflow outbox summaries can be selected and retracted in the
  owner UI.
- `analytics_verify_projection`, `analytics_reject_projection`,
  `analytics_publish_projection`: independent human lifecycle. Public
  publication requires `Public` visibility, explicit consent, and a non-empty
  public summary.
- `analytics_retract_projection(input, idempotency_key)`: owner-only
  (`ManageGovernance`) withdrawal limited to the seven summary kinds; requires
  a trimmed non-empty reason, transitions only Published → Rejected with
  idempotency receipt/conflict, audit action `analytics_projection_retracted`
  and upgrade persistence; Draft/Verified/Rejected, non-summary, cross-tenant,
  member/outsider and registered-agent callers are rejected without mutation;
  `analytics_public_projection` returns `null` immediately and no record is
  deleted or retained differently.
- `analytics_public_projection(organization_id, projection_key)`: public
  query returning only the allowlisted `PublicProjection`; private, draft,
  no-consent, empty-summary, missing, and cross-tenant records return `null`.
- `analytics_create_snapshot` / `analytics_list_snapshots`: report snapshots
  bound to the projection's source/payload digests. Phase 9 summary kinds
  (`TrueCostStatementSummary`, `VerifiedMetricValuesSummary`,
  `HarvestLossSummary`, `TraceabilityBatchCertificateSummary`,
  `FormsCapitalSummary`, `WorkflowOutboxSummary`,
  `ProviderOperationsSummary`) additionally require
  `report_digest == payload_digest`.
- `analytics_create_export_manifest` / `analytics_list_export_manifests`:
  manifests are `Ready` and their content digest must match the projection
  payload digest. No binary file is generated. Phase 9 summary kinds
  additionally require `format == Json` and `record_count == 1`.
- `analytics_reconcile(input)`: bounded source-digest comparison returning
  missing/stale keys; no arbitrary SQL and no hidden repair.
- `analytics_list_audit(after_sequence, limit)`: controller-only audit.
- `analytics_storage_state()`: record version bounds.

## Control-plane route

- `/ops/analytics` is registered in General Operations.
- `VITE_KOKONUT_ANALYTICS_CANISTER_ID` configures the analytics canister. The
  private workspace reuses the authenticated core agent; the public allowlist
  query uses a read-only actor and needs no session.
- The page creates projections, applies independent verify/reject/publish
  actions, shows public consent/summary gates, creates digest-bound snapshots
  and export manifests, and runs bounded source reconciliation. It displays
  JSON metadata only; no binary file is generated. Owners also see a
  reason-required retract control for Published summary projections (no delete;
  public query returns `null` after retraction).
- Owner-only and creator-review controls are hidden with explanations. Public
  output is only the allowlisted query result, not the private projection.
- Frontend evidence: analytics data-mapping/cursor/idempotency/source-parsing
  tests and rendered role/consent/public-allowlist tests; Phase 9 local
  frontend typecheck, lint, and **265 tests** passed after regenerated
  bindings. Orca Internal Browser acceptance remains an aggregate Phase 7 gate;
  no screenshot claim is made.

## Evidence

- Manifest artifact: latest reviewed-head CI manifest at PR #517 reviewed head
  `6149f152` (ICP foundation run `52468058346`) measured `kokonut_analytics`
  **1,145,815 bytes / 1119.0 KiB** (28 methods, far under the current 8192 KiB
  per-canister budget), core companion **5,270,612 bytes / 5147.1 KiB**
  (3044.9 KiB headroom under the owner-approved 8192 KiB budget, 264 methods),
  Forms **906,437 bytes / 885.2 KiB** (26 methods) and provider **779,982 bytes
  / 761.7 KiB** (15 methods). Local manifest-equivalent measurement at this
  implementation head: analytics **1,146,596 bytes / 1119.7 KiB** (28 methods),
  core **5,271,811 bytes / 5148.3 KiB** (3043.7 KiB headroom; 264 methods),
  Forms **907,979 bytes / 886.7 KiB** (26 methods) and provider **779,488 bytes
  / 761.2 KiB** (15 methods). Earlier slice and Phase 7 values are historical.
- Contract check: **28 service methods** match the Candid source and manifest
  artifact (Phase 9 adds summary creation methods appending
  `ProjectionKind::TrueCostStatementSummary`,
  `ProjectionKind::VerifiedMetricValuesSummary`,
  `ProjectionKind::HarvestLossSummary`,
  `ProjectionKind::TraceabilityBatchCertificateSummary`,
  `ProjectionKind::FormsCapitalSummary`, `ProjectionKind::WorkflowOutboxSummary`
  and `ProjectionKind::ProviderOperationsSummary`, Forms/provider trust
  configuration/getters, the extended summary visibility inputs and
  `analytics_retract_projection`; core source methods bring the core contract
  to **264 methods**).
- PocketIC installs core + analytics, configures both trust directions,
  creates organization/location/member, and proves:
  - owner create, member/outsider denial, exact replay, private list/read;
  - independent verify/publish, self-review denial;
  - private projections never appear publicly;
  - public projection without consent cannot publish;
  - public projection with consent + summary publishes and is publicly
    readable;
  - snapshots bind source/payload digests; export manifests reject a digest
    mismatch;
  - reconciliation reports empty and stale sets;
  - audit actions and controller-only audit reads;
  - upgrade persistence for records/receipts;
  - revoked member replay denial and exact replay after re-grant;
  - Phase 9 True cost statement summary reporting: core integration-scoped
    bounded snapshot, canonical payload/source digest vectors, visibility/
    public-null gate, owner-only create, replay/conflict/duplicate,
    snapshot digest-equality and Json/record_count=1 metadata-only exports,
    paging, audit and upgrade persistence
    (`true_cost_statement_summary.rs` and core
    `true_cost_accounting.rs`);
  - Phase 9 Metrics verified-values summary reporting: Analytics-only core
    source denial checks, Verified inclusion/Draft/Rejected exclusion, location
    filtering, null-period unbounded overlap, canonical digest vectors,
    visibility/public-null, owner-only creation, replay/conflict/duplicate,
    generic-kind rejection, snapshot/export metadata gates, paging, audit and
    upgrade persistence (`metric_values_summary.rs`).
  - Phase 9 Traceability batch/certificate summary reporting: core
    integration/requester denial, batch/certificate location and date filtering,
    strict bound and stored-date validation, malformed stored candidate
    fail-closed, current certificate lifecycle status, canonical digests,
    visibility/public-null, owner-only creation, replay/conflict/duplicate,
    generic-kind rejection, snapshot/export metadata gates, paging, audit and
    upgrade persistence (`traceability_summary.rs`).
  - Phase 9 Forms capital summary reporting: Forms/analytics controller-only
    trust configuration, source caller/outsider/registered-agent denial,
    verified/published valuation filtering, all four families, canonical
    digests, visibility/public-null, owner-only creation, replay/conflict/
    duplicate, generic-kind rejection, snapshot/export metadata gates, audit
    and Forms/analytics upgrade persistence (`forms_capital_summary.rs`).
  - Phase 9 Workflow outbox / Provider operations summary reporting:
    organization-scoped workflow creation/read/snapshot/export/lifecycle with
    no location required, provider trust configuration and sandbox config/
    request summary including independent human disposition, canonical digest
    vectors, visibility/public-null, replay/conflict/duplicate, generic-kind
    rejection, snapshot/export metadata gates and provider/analytics upgrade
    persistence (`workflows_provider_summary.rs`).
  - Phase 9 Partner/Public summary visibility and retraction
    (`summary_visibility.rs`): invalid visibility/consent/summary combinations
    rejected before source calls across all seven summary create methods;
    Partner metadata persisted/readable by members and never public; Public
    operator summary trimmed/persisted and withheld until consent + publish;
    changed visibility conflicts, duplicate scope key `AlreadyExists`; owner-
    only summary retract transitions Published → Rejected with required
    reason/audit/replay/conflict and immediate public `null`, rejects members/
    outsiders/non-summary kinds; org-scoped public summary survives upgrade and
    retraction receipt persists; audit records `analytics_projection_retracted`.
- `scripts/ci-icp-pocket-ic.sh` builds, shrinks, metadata-wraps, endpoint
  checks, contract-checks, and tests the analytics artifact.

## Limits

- No Orca Internal Browser screenshot or interaction claim yet; aggregate
  browser acceptance is still required.
- No arbitrary SQL, source database connection, automatic projection rebuild
  from live data, provider, chain write, binary media, private pilot data,
  production deployment, or owner acceptance.
- No cross-canister atomicity claim. Source digests and reconciliation are
  explicit; stale/missing records are reported, not hidden.