# True cost statement summary reporting (Phase 9)

**Status:** owner-confirmed Phase 9 reporting scope implemented 27 Dec 2026
under [reporting scope packet](reporting-scope-true-cost-statement-summary.md)
and the Phase 9 reporting authorization (26 Dec 2026). This is a bounded
metadata-only reporting slice: **Private only**, no Partner/Public summary
visibility, no binary media, R2/object writes, URL fetching, live exports,
production monitoring, reporting parity, consumer cutover, legacy deletion or
domain retirement is claimed. True cost + controls remains
evidence-collection / owner decision pending.

## Confirmed scope implemented

- **Source snapshot:** new core `analytics_true_cost_statement_summary(
  organization_id, location_id, period_start_ns, period_end_ns, principal)`
  integration method (callable only by the configured
  `IntegrationDomain::Analytics` canister; principal must not be a registered
  agent and must hold `ReadRegistry` through the org/location membership). It
  reuses the existing `get_true_cost_statement` bounded organization-prefix
  scan (first 512 ledger entries, then exact location equality and period
  overlap `entry.period_end_ns >= period_start_ns` and
  `entry.period_start_ns <= period_end_ns`). Statement totals and the included
  entry metadata are derived from the same single filtered vector; no separate
  `list_true_cost_entries` read is combined. `Draft`/`Rejected` entries are
  excluded and never exposed in `entries`; raw descriptions, evidence refs,
  `source_system`/`source_id`, lineage and actor fields are not returned or
  digested. Required location is enforced; optional period bounds require
  `period_start_ns <= period_end_ns`.
- **Core contract:** `TrueCostStatementSummaryEntry` and
  `TrueCostStatementSummarySnapshot` added to `kokonut-true-cost`; core exports
  the new method (**258 → 259 core service methods**), Candid/meta and
  generated TS bindings updated.
- **Analytics projection:** new append-only
  `ProjectionKind::TrueCostStatementSummary`; new owner-only
  `analytics_create_true_cost_statement_summary(input, idempotency_key)`
  (17 analytics Candid methods). The projection key is
  `truecost-statement-v1:<sha256(canonical scope JSON)>` (**86 bytes**: 22-byte
  prefix + 64 lowercase hex, corrected from the packet's earlier 87-byte
  annotation). `Private` visibility is fixed for this first slice;
  `Partner`/`Public` visibility is deferred. Generic
  `analytics_create_projection` rejects the new kind. Exact idempotency replay
  returns the original projection, changed input returns
  `IdempotencyConflict`, and duplicate scope/key returns `AlreadyExists`.
- **Canonical payload/source digests:** canonical JSON byte rules (UTF-8, no
  BOM/insignificant whitespace/trailing newline, fixed member order, minimal
  escaping with lowercase `\u00xx` control escapes, raw other Unicode, signed
  decimal i64 strings for cents, `null` absent periods, `source_entry_limit:
  512`, fixed `entries` sorting by `entry_key` UTF-8 bytes, `verified`/
  `published` status strings) produce `payload_digest` and `source_digest` from
  one returned snapshot. Canonical unit vectors are tested in
  `kokonut-analytics`.
- **Snapshot/export metadata:** for the new kind, `analytics_create_snapshot`
  enforces `report_digest == payload_digest`; `analytics_create_export_manifest`
  enforces `format == Json` and `record_count == 1`, with existing
  `content_digest == payload_digest` verification. No artifact/file is
  generated and no R2/object write or export worker is added.
- **Visibility/capabilities:** create projection/snapshot/export metadata uses
  `ManageGovernance` (owner only); private reads use `ReadGovernance` (owner or
  member); review/publish uses `ReviewGovernance` with creator/reviewer
  separation. The projection remains `Private`, so the public allowlist query
  returns `null` even after publication. No new public output, reader role or
  external share is added.

## Implementation evidence

- `rust/crates/kokonut-true-cost/src/lib.rs`: summary entry/snapshot types.
- `rust/crates/kokonut-analytics/src/lib.rs`: new kind, scope JSON/key helper,
  canonical payload/source digest helpers and hard-coded digest/canonical
  vectors (including escaping and absent-period coverage).
- `rust/canisters/kokonut-core/src/lib.rs`,
  `canisters/kokonut-core/kokonut_core.did` / `.meta.did`,
  `tests/test_icp_contract.py`: bounded source snapshot method and contract
  update to **259 core methods**.
- `rust/canisters/kokonut-analytics/src/lib.rs`,
  `canisters/kokonut-analytics/kokonut_analytics.did`: new method, kind,
  validation gates, replay/audit and upgrade-safe receipts; generated
  `apps/frontend/packages/icp-client/src/generated` bindings updated with
  optional `period_start_ns`/`period_end_ns` zero-preserving normalization in
  `scripts/normalize-generated-bindings.py`.
- PocketIC coverage:
  `rust/canisters/kokonut-core/tests/true_cost_accounting.rs::analytics_true_cost_statement_summary_is_bounded_integration_scoped_and_read_only`
  proves integration-caller restriction, owner/member read, outsider/foreign
  denial, registered-agent denial, location/period filtering, Draft/Rejected
  exclusion, bounded metadata (no description/source fields returned) and
  period-bound validation;
  `rust/canisters/kokonut-analytics/tests/true_cost_statement_summary.rs::true_cost_statement_summary_reporting_enforces_scope_visibility_metadata_replay_and_upgrade`
  proves canonical payload/source digests, required location, Private-only
  visibility, owner-only creation, member/outsider/cross-tenant denial,
  replay/conflict/duplicate, generic-kind rejection, snapshot digest equality,
  Json/record_count=1 metadata-only export manifest rules, paging, audit and
  analytics upgrade persistence/replay.
- Known commands: `cargo test --locked -p kokonut-true-cost -p
  kokonut-analytics`; the two PocketIC tests above with
  `KOKONUT_CORE_WASM`/`KOKONUT_ANALYTICS_WASM`; `python3
  scripts/check_icp_contract.py`; `python3 scripts/icp_candid_metadata.py
  --check`; frontend generated-binding/typecheck/tests; `git diff --check`.
- Boundary measurement: local manifest-equivalent `kokonut_core` artifact
  **5,236,366 bytes / 5113.6 KiB** (**6.4 KiB headroom** under the unchanged
  owner-set 5120 KiB budget; 259 service methods). The reviewed-head CI
  manifest/build gate and exact run IDs are recorded in the
  [exact-commit evidence ledger](cutover-and-ledger.md).

## Legacy/rollback boundary

Legacy True cost views (`v_true_cost_statement`, hidden/natural/social views),
`services/analytics/true_cost_accounting.py`, Gateway summary/routes,
exports/reports, Directus/Metabase dashboards and `/ops/true-cost` remain
reference/legacy under the rollback checkpoint. No formula/margin/ratio/float/
rounding port, dashboard change, consumer cutover, deletion or automatic
retention/TTL/legal-hold change is included. Rollback is revert of the
implementation commit(s) with metadata history retained under the current
retention posture.

## Non-claims

No reporting/export/dashboard parity, Partner/Public summary visibility,
binary/CSV/PDF/Zip/JSON artifact, R2/object write, URL fetch, live export,
production monitoring, retention/TTL/legal-hold threshold, signed-in Orca
browser acceptance, production deployment/acceptance, legacy deletion, domain
retirement, live provider/chain action or real-source import is implemented or
claimed.
