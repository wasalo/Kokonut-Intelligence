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
  `analytics_configure_core_canister` sets it.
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
  `ProjectionKind::VerifiedMetricValuesSummary` and is Private-only. See
  [Metrics verified-values summary reporting](metric-values-summary-reporting.md).
- Phase 9 Harvest loss summary reporting calls core
  `analytics_harvest_loss_summary` under the same shared helper (bounded
  first-512 organization harvest records, strict Gregorian date bounds,
  Verified/Published/location filters, fail-closed malformed stored candidate
  dates, length-prefixed pipe-delimited fixed metadata rows; no reason/quality/
  destination/notes/evidence/source/actor fields). It appends
  `ProjectionKind::HarvestLossSummary` and is Private-only. See
  [Harvest loss summary reporting](harvest-loss-summary-reporting.md).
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

All records use `kokonut-storage` versioned CBOR envelopes. Stable IDs are
append-only; no production state migration is claimed.

## Candid surface

- `analytics_configure_core_canister(principal)` /
  `analytics_core_canister()`: controller-only core trust configuration.
- `analytics_create_projection(input, idempotency_key)`: owner-only create;
  exact replay returns the original; changed input conflicts; duplicate id is
  `AlreadyExists`. Phase 9 summary kinds (`TrueCostStatementSummary`,
  `VerifiedMetricValuesSummary`, `HarvestLossSummary`) are rejected here and
  must use their dedicated methods below.
- `analytics_create_true_cost_statement_summary(input, idempotency_key)`:
  owner-only create of a **Private** `TrueCostStatementSummary` projection with
  deterministic 86-byte key `truecost-statement-v1:<scope_sha256>`, canonical
  payload/source digests from one bounded core snapshot, required location,
  optional period bounds, exact replay, changed-input conflict and duplicate-key
  `AlreadyExists`.
- `analytics_create_metric_values_summary(input, idempotency_key)`: owner-only
  create of a **Private** `VerifiedMetricValuesSummary` projection with
  deterministic 83-byte key `metrics-summary-v1:<scope_sha256>`, canonical
  payload/source digests from one bounded core metric snapshot (Verified only,
  required location, optional period bounds with null periods unbounded), exact
  replay, post-await receipt recheck, changed-input conflict and duplicate-key
  `AlreadyExists`.
- `analytics_create_harvest_loss_summary(input, idempotency_key)`: owner-only
  create of a **Private** `HarvestLossSummary` projection with deterministic
  88-byte key `harvest-loss-summary-v1:<scope_sha256>`, strict Gregorian date
  bound validation, canonical payload/source digests from one bounded core
  harvest snapshot (Verified/Published only, required location, optional
  inclusive dates, malformed stored candidates fail closed), exact replay,
  post-await receipt recheck, changed-input conflict and duplicate-key
  `AlreadyExists`.
- `analytics_list_projections(organization_id, location_id, after, limit)` and
  `analytics_get_projection(...)`: bounded member/owner reads through core
  delegation.
- `analytics_verify_projection`, `analytics_reject_projection`,
  `analytics_publish_projection`: independent human lifecycle. Public
  publication requires `Public` visibility, explicit consent, and a non-empty
  public summary.
- `analytics_public_projection(organization_id, projection_key)`: public
  query returning only the allowlisted `PublicProjection`; private, draft,
  no-consent, empty-summary, missing, and cross-tenant records return `null`.
- `analytics_create_snapshot` / `analytics_list_snapshots`: report snapshots
  bound to the projection's source/payload digests. Phase 9 summary kinds
  (`TrueCostStatementSummary`, `VerifiedMetricValuesSummary`,
  `HarvestLossSummary`) additionally require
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
  JSON metadata only; no binary file is generated.
- Owner-only and creator-review controls are hidden with explanations. Public
  output is only the allowlisted query result, not the private projection.
- Frontend evidence: analytics data-mapping/cursor/idempotency/source-parsing
  tests and rendered role/consent/public-allowlist tests; Phase 9 local
  frontend typecheck, lint, and **262 tests** passed after regenerated
  bindings. Orca Internal Browser acceptance remains an aggregate Phase 7 gate;
  no screenshot claim is made.

## Evidence

- Manifest artifact (Phase 9 local manifest-equivalent measurement):
  `kokonut_analytics` **870,653 bytes / 850.2 KiB** (far under the current
  8192 KiB per-canister budget); core companion artifact **5,245,758 bytes /
  5122.8 KiB** (3069.2 KiB headroom under the owner-approved 8192 KiB budget,
  261 methods). Earlier Phase 7 values (830.3 KiB manifest / 896.6 KiB raw /
  824.9 KiB shrink-only) were historical.
- Contract check: **19 service methods** match the Candid source and manifest
  artifact (Phase 9 adds the three summary creation methods, appending
  `ProjectionKind::TrueCostStatementSummary`,
  `ProjectionKind::VerifiedMetricValuesSummary` and
  `ProjectionKind::HarvestLossSummary`; the three core source methods bring the
  core contract to **261 methods**).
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
    bounded snapshot, canonical payload/source digest vectors, Private-only
    visibility/public-null gate, owner-only create, replay/conflict/duplicate,
    snapshot digest-equality and Json/record_count=1 metadata-only exports,
    paging, audit and upgrade persistence
    (`true_cost_statement_summary.rs` and core
    `true_cost_accounting.rs`);
  - Phase 9 Metrics verified-values summary reporting: Analytics-only core
    source denial checks, Verified inclusion/Draft/Rejected exclusion, location
    filtering, null-period unbounded overlap, canonical digest vectors,
    Private-only/public-null, owner-only creation, replay/conflict/duplicate,
    generic-kind rejection, snapshot/export metadata gates, paging, audit and
    upgrade persistence (`metric_values_summary.rs`).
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