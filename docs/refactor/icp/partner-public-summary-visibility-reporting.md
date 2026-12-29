# Partner/Public summary visibility and retraction reporting (Phase 9)

**Status:** owner-confirmed Phase 9 reporting scope implemented 28 Dec 2026
under the [visibility scope packet](reporting-scope-partner-public-visibility.md)
and the Phase 9 reporting authorization (26 Dec 2026), delivered as two focused
PRs under the storage-layout/authorization separation rule: the Private/Partner
summary visibility storage-layout slice and this Public enablement +
owner-only retraction/org-scoped listing authorization slice. Together they add
bounded
visibility metadata (Private/Partner/Public) to the seven existing metadata-only
summary projection kinds and an owner-only withdrawal path for Published
summaries. They add **no** new aggregation, formulas, source scans, payload
fields, digests, stable-memory IDs, binary media, R2/object writes, URL fetching,
live exports, production monitoring, partner reader identity/query, retention/
TTL/legal-hold threshold, legacy reporting parity, consumer cutover, legacy
deletion or domain retirement. Private/partner reads and the public allowlist
remain governed by existing capabilities; OD-04/AR2 retention and
consent/privacy mappings remain owner input PENDING.

## Confirmed scope implemented

- **Extended summary creation inputs:** `TrueCostStatementSummaryInput`,
  `MetricValuesSummaryInput`, `HarvestLossSummaryInput`,
  `TraceabilitySummaryInput`, `FormsCapitalSummaryInput`,
  `WorkflowOutboxSummaryInput` and `ProviderOperationsSummaryInput` gain
  `visibility: ProjectionVisibility`, `public_summary: Option<String>` and
  `public_consent: bool`.
- **Shared validation before authorization/source await:** kernel helper
  `summary_visibility_metadata` enforces:
  - `Private` (default behavior) and `Partner` require `public_consent = false`
    and `public_summary = None`;
  - `Public` requires `public_consent = true` and a trimmed non-empty
    `public_summary` of 1–4096 UTF-8 bytes; blank/absent/oversize summaries and
    mismatched consent/summary combinations return `InvalidInput` before any
    source call or write.
  - The normalized summary/consent is stored in the create receipt and projection;
    changed visibility/public metadata under the same idempotency key returns
    `IdempotencyConflict`, exact replay returns the original projection and a
    duplicate scope key returns `AlreadyExists` even if visibility differs.
  - **Pre-upgrade receipt and caller compatibility:** the seven expanded summary
    input records use optional Candid wire fields (`opt ProjectionVisibility` /
    `opt bool`), canonicalize omitted defaults and decode missing visibility/
    public fields with safe defaults (`Private`, `None`, `false`) so existing
    summary receipts persisted in stable memory and old `.did` callers remain
    readable/replayable after upgrade. No new record version or stable memory
    ID is added.
- **Visibility semantics:** each projection persists the validated visibility
  and public metadata. Deterministic scope keys, one projection per scope,
  canonical payload/source digest contents, `ReportSnapshot`
  (`report_digest == payload_digest`) and `ExportManifest`
  (`format == Json`, `record_count == 1`) rules are unchanged; visibility and
  public metadata are not part of the digests. Partner visibility is an
  audience metadata label only: existing `ReadGovernance` owner/member reads
  remain the only read path and `analytics_public_projection` returns `None`.
  `Public` reuses the existing `analytics_public_projection` allowlist
  (`Published` + `Public` + explicit consent + non-empty operator-authored
  summary) and returns only the existing `PublicProjection` fields; no raw
  summary entries, payload, evidence, actor fields or new public fields are
  exposed. `analytics_list_projections` returns both selected-location and
  organization-scoped (`location_id = None`) projections under location/org
  `ReadGovernance`, so an owner can select and retract org-scoped
  `WorkflowOutboxSummary` records from the same UI while unknown/unauthorized
  locations remain fail-closed. Visibility is immutable after creation;
  creating a corrected or different-visibility projection for the same scope
  requires a separate key/version owner decision.
- **Owner-only withdrawal:** new update
  `analytics_retract_projection(input: ProjectionTransitionInput,
  idempotency_key: String) -> ResultProjection` transitions only the seven
  summary kinds from `Published` to `Rejected` with owner-only
  `ManageGovernance` authorization (organization-level for org-scoped
  `WorkflowOutboxSummary`, location-level otherwise), required trimmed non-empty
  reason, idempotency receipt replay/conflict, append-only audit action
  `analytics_projection_retracted` and upgrade persistence. Members/outsiders,
  Draft/Verified/Rejected projections and non-summary kinds are rejected
  without mutation. `analytics_public_projection` immediately returns `None`
  because the status is `Rejected`; no record is deleted, retention is unchanged
  and the scope key remains occupied.
- **Contract and bindings:** `canisters/kokonut-analytics/kokonut_analytics.did`
  and regenerated generated TypeScript/declaration bindings include the seven
  extended input records and `analytics_retract_projection`; analytics contract
  count changes **27 → 28 methods** while core stays **264 methods** and no
  stable memory ID is added. The Control Plane `/ops/analytics` typed wrapper
  routes `retract` to the new method and exposes an owner-only, reason-required
  retract control only for Published summary projections; no new route or
  browser acceptance is added.

## Implementation evidence

- Kernel: `rust/crates/kokonut-analytics/src/lib.rs` adds
  `ProjectionKind::is_summary`, `summary_visibility_metadata` and
  `Projection::retract`, with unit tests for visibility combinations, trimming/
  bounds, summary-kind classification and Published-only retraction.
- Canister: `rust/canisters/kokonut-analytics/src/lib.rs` extends all seven
  summary create paths with early shared validation and persisted visibility/
  public metadata, uses `ProjectionKind::is_summary` for generic-create
  rejection and adds `analytics_retract_projection`.
- Canister tests: existing summary suites pass Private/default fields and
  reject Public-without-consent before source calls; `summary_visibility.rs`
  covers invalid visibility metadata, Partner persistence/reads/public-null,
  Public consent/summary/allowlist/replay/conflict/duplicate, owner-only
  summary retraction, member/outsider denial, non-summary guard, required
  reason/replay/conflict, audit action, org-scoped `WorkflowOutboxSummary`
  discovery through `analytics_list_projections` for owner retraction and
  upgrade persistence for org-scoped public summary/retraction receipts.
  Canister unit test
  `legacy_summary_receipt_tests::legacy_summary_receipts_decode_with_private_defaults`
  decodes legacy stored shapes for all seven summary inputs plus an outer
  pre-upgrade receipt with Private/None/false defaults, and
  `legacy_summary_receipt_tests::legacy_summary_wire_requests_decode_with_defaults`
  verifies old Candid requests omitting the new optional fields decode.
- Frontend: `analyticsData.ts` (`ProjectionAction` includes `retract`,
  `isSummaryProjectionKind`), `AnalyticsPage.tsx` owner-only retract control
  and rendered/data tests; generated `kokonut_analytics` bindings updated;
  full frontend typecheck/lint/tests pass (264 tests).
- Verification commands/measurements: `cargo fmt --all --check` and
  `cargo clippy --locked -p kokonut-analytics -p kokonut_analytics_canister
  --all-targets -- -D warnings` passed; `cargo test --locked -p
  kokonut-analytics` 17 passed; `python3 scripts/check_icp_contract.py` 28
  analytics / 264 core methods and `scripts/icp_candid_metadata.py --check`
  passed; `python3 -m pytest tests/test_icp_contract.py
  tests/test_icp_retirement_evidence.py tests/test_icp_candidate_check_mapping.py
  tests/test_icp_wasm_opt_packaging.py -q` 30 passed; frontend typecheck, lint,
  build and 264 tests passed. Local manifest-equivalent artifacts at this
  implementation head: `kokonut_analytics` **1,144,983 bytes / 1118.1 KiB**
  (28 methods), core companion **5,271,811 bytes / 5148.3 KiB** (3043.7 KiB
  headroom under 8192 KiB; 264 methods), Forms **907,979 bytes / 886.7 KiB**
  (26 methods), provider **779,488 bytes / 761.2 KiB** (15 methods); all below
  the 8192 KiB budget. Full PocketIC acceptance rehearsal before the
  receipt-compatibility follow-up: `./scripts/ci-icp-pocket-ic.sh` **passed**
  (exit 0; 506 passed, 0 failed, 5 ignored across 96 test-result entries
  including doc tests); contract validation passed all canisters (core **264**,
  analytics **28**, ops **34**, Forms **26**, strategy **27**, field **24**,
  import **16**, provider **15** service methods) and artifact/Candid endpoints
  matched at that tested head. After the receipt-compatibility follow-up,
  `cargo test --locked -p kokonut_analytics_canister --lib` passed (1 test),
  Clippy and fmt passed; exact-head CI reruns the full suite.

## Legacy/rollback boundary

Legacy analytics views/reports/dashboards/exports/consumers remain legacy
reference under existing OD-04/AR1/AR2/AR3/AR4 dispositions; no field/source-
digest mapping, report generator/worker/artifact, partner reader role/query,
consent resolver/schema, retention/TTL/legal-hold threshold, dashboard/consumer
cutover or deletion is added. Rollback: revert the implementation commits;
existing Private summary records remain unchanged. Before any code rollback,
retract every Published Public summary projection through
`analytics_retract_projection` (or a separately owner-approved restore) because
the existing read path would otherwise continue to serve Published Public
records through `analytics_public_projection`; no automatic TTL, legal-hold,
artifact or deletion behavior is added.

## Non-claims

No reporting/export/dashboard parity, partner reader identity or query,
retention/TTL/legal-hold threshold, binary/CSV/PDF/Zip/JSON artifact, R2/object
write, URL fetch, live export, production monitoring, signed-in Orca browser
acceptance, production deployment/acceptance, legacy deletion, domain
retirement, live provider/chain action or real-source import is implemented or
claimed. All existing owner gates remain open.
