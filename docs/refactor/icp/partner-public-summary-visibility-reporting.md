# Partner summary visibility storage slice (Phase 9)

**Status:** owner-confirmed Phase 9 reporting scope storage-layout slice
implemented 28 Dec 2026 under the
[visibility scope packet](reporting-scope-partner-public-visibility.md) and the
Phase 9 reporting authorization (26 Dec 2026). This slice adds bounded summary
visibility storage inputs and `Private`/`Partner` metadata validation for the
seven existing metadata-only summary projection kinds and keeps pre-upgrade
stored summary receipts decodable. **Public summary visibility enablement and
the owner-only summary retraction mutation/UI are separate follow-up
authorization PRs** under the repository storage-layout/authorization
separation rule and are **not** implemented or claimed here. This slice adds
**no** new service method, aggregation, formulas, source scans, payload fields,
digests, stable-memory IDs, binary media, R2/object writes, URL fetching, live
exports, production monitoring, partner reader identity/query, retention/TTL/
legal-hold threshold, legacy reporting parity, consumer cutover, legacy
deletion or domain retirement. Private/partner reads and the existing public
allowlist remain governed by existing capabilities; OD-04/AR2 retention and
consent/privacy mappings remain owner input PENDING.

## Confirmed storage-layout scope implemented

- **Extended summary creation inputs:** `TrueCostStatementSummaryInput`,
  `MetricValuesSummaryInput`, `HarvestLossSummaryInput`,
  `TraceabilitySummaryInput`, `FormsCapitalSummaryInput`,
  `WorkflowOutboxSummaryInput` and `ProviderOperationsSummaryInput` gain
  `visibility: Option<ProjectionVisibility>`, `public_summary: Option<String>`
  and `public_consent: Option<bool>`. On the Candid wire these new fields are
  optional (`opt ProjectionVisibility` / `opt bool`) so clients generated from
  the previous `.did` remain decodable; omitted/`None` values canonicalize to
  `Private`/`false`/`None` for replay consistency.
- **Shared storage validation before authorization/source await:** kernel
  helper `summary_visibility_metadata` enforces:
  - `Private` (default behavior) and `Partner` require `public_consent = false`
    and `public_summary = None`; normalized metadata is `(None, false)`;
  - `Public` input is rejected with `InvalidInput` in this storage slice
    because public visibility enablement is a separate authorization change;
  - any mismatched consent/summary on Private/Partner returns `InvalidInput`
    before any source call or write.
  - The normalized summary/consent is stored in the create receipt and
    projection; changed visibility/public metadata under the same idempotency
    key returns `IdempotencyConflict`, exact replay returns the original
    projection and a duplicate scope key returns `AlreadyExists` even if
    visibility differs.
- **Pre-upgrade receipt and caller compatibility:** all seven expanded summary
  input records decode missing visibility/public fields with safe defaults
  (`Private`, `None`, `false`) so existing summary receipts persisted in stable
  memory remain readable/replayable after upgrade, and old Candid callers
  omitting the new optional fields remain accepted. No new record version or
  stable memory ID is added.
- **Visibility semantics:** each projection persists the validated Private or
  Partner visibility and metadata. Deterministic scope keys, one projection per
  scope, canonical payload/source digest contents, `ReportSnapshot`
  (`report_digest == payload_digest`) and `ExportManifest`
  (`format == Json`, `record_count == 1`) rules are unchanged; visibility and
  public metadata are not part of the digests. Partner visibility is an
  audience metadata label only: existing `ReadGovernance` owner/member reads
  remain the only read path and `analytics_public_projection` returns `None`.
  Existing generic-projection public behavior and the existing allowlist are
  unchanged; summary Public enablement/rejection/allowlist tests belong to the
  separate Public authorization follow-up. Visibility is immutable after
  creation; creating a corrected or different-visibility projection for the
  same scope requires a separate key/version owner decision.
- **Contract and bindings:** `canisters/kokonut-analytics/kokonut_analytics.did`
  and regenerated generated TypeScript/declaration bindings extend the seven
  input records. Analytics remains **27 service methods** and core remains
  **264 methods**; no new service method or stable memory ID is added.
  Frontend code is unchanged in this slice (existing lifecycle/public UI remains
  at its previous behavior); Public UI enablement and owner-only retract
  control belong to the separate authorization follow-ups.

## Implementation evidence

- Kernel: `rust/crates/kokonut-analytics/src/lib.rs` adds
  `ProjectionKind::is_summary` and `summary_visibility_metadata`, with unit
  tests for Private/Partner validation and summary-kind classification; Public
  metadata is rejected in this slice.
- Canister: `rust/canisters/kokonut-analytics/src/lib.rs` extends all seven
  summary create paths with early shared validation, rejects Public before any
  source call/write and persists validated Private/Partner visibility metadata;
  it uses `ProjectionKind::is_summary` for generic-create rejection, makes the
  new Candid wire fields optional/canonicalized, defaults missing new fields in
  persisted summary inputs for backward-compatible decoding and includes unit
  tests covering all seven legacy stored input shapes, an outer legacy receipt
  and legacy Candid wire requests omitting the new fields.
- Canister tests: existing summary suites pass Private/default fields and
  reject Public input before source calls; PocketIC test
  `rust/canisters/kokonut-analytics/tests/summary_visibility.rs` covers invalid
  visibility metadata, Partner persistence/reads/public-null, replay/conflict/
  duplicate, Public rejection even with consent/summary and org-scoped
  workflow summary persistence/upgrade. Canister unit tests
  `legacy_summary_receipt_tests::legacy_summary_receipts_decode_with_private_defaults`
  and
  `legacy_summary_receipt_tests::legacy_summary_wire_requests_decode_with_defaults`
  cover legacy stored receipts and old Candid callers omitting new fields.
- Verification commands/measurements: `cargo fmt --all --check` and
  `cargo clippy --locked -p kokonut-analytics -p kokonut_analytics_canister
  --all-targets -- -D warnings` passed; `cargo test --locked -p
  kokonut-analytics` 17 passed; `cargo test --locked -p
  kokonut_analytics_canister` passed (2 unit tests plus 9 integration tests
  across 8 suites including `summary_visibility`); contract validation passed
  **27 analytics service methods / 264 core methods** and artifact/Candid
  endpoint checks matched; frontend typecheck, lint and 262 tests passed
  unchanged. Local manifest-equivalent artifacts at this visibility head:
  `kokonut_analytics` **1,140,495 bytes / 1113.8 KiB** (27 methods), core
  companion **5,271,811 bytes / 5148.3 KiB** (3043.7 KiB headroom under
  8192 KiB; 264 methods), Forms **907,979 bytes / 886.7 KiB** (26 methods),
  provider **779,488 bytes / 761.2 KiB** (15 methods); all below the 8192 KiB
  budget. Exact-head full CI/PocketIC rehearsal runs remain the merged-PR
  evidence recorded in the ledger.

## Legacy/rollback boundary

Legacy analytics views/reports/dashboards/exports/consumers remain legacy
reference under existing OD-04/AR1/AR2/AR3/AR4 dispositions; no field/source-
digest mapping, report generator/worker/artifact, partner reader role/query,
consent resolver/schema, retention/TTL/legal-hold threshold, dashboard/consumer
cutover or deletion is added. Rollback: revert the implementation commits;
existing Private/Partner summary records remain unchanged. No automatic TTL,
legal-hold, artifact or deletion behavior is added; Public summary enablement
and withdrawal/retraction remain separate authorization follow-ups.

## Non-claims

No Public summary visibility enablement, owner-only summary retraction method/
UI, reporting/export/dashboard parity, partner reader identity or query,
retention/TTL/legal-hold threshold, binary/CSV/PDF/Zip/JSON artifact, R2/object
write, URL fetch, live export, production monitoring, signed-in Orca browser
acceptance, production deployment/acceptance, legacy deletion, domain
retirement, live provider/chain action or real-source import is implemented or
claimed. All existing owner gates remain open.
