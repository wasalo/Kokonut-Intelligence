# Metrics verified-values summary reporting (Phase 9)

**Status:** owner-confirmed Phase 9 reporting scope implemented 28 Dec 2026
under [reporting scope packet](reporting-scope-metrics-summary.md) and the
Phase 9 reporting authorization (26 Dec 2026). This is a bounded metadata-only
reporting slice: **Private only**, no Partner/Public summary visibility, no
binary media, R2/object writes, URL fetching, live exports, production
monitoring, reporting parity, consumer cutover, legacy deletion or domain
retirement is claimed. Metrics remains evidence-collection / owner decision
pending; the 5120 KiB core Wasm budget is unchanged.

## Confirmed scope implemented

- **Source snapshot:** new core `analytics_metric_values_summary(
  organization_id, location_id, period_start_ns, period_end_ns, principal)`
  integration method callable only by the configured
  `IntegrationDomain::Analytics` canister; the principal must be a non-agent
  org/location member with `ReadRegistry`. It scans the organization metric
  prefix in stable `value_id` order from the prefix start (not a `range(..)`
  early stop) up to the first **512** raw metric values, then filters exact
  location equality, `MetricValueStatus::Verified` only (`Draft`/`Rejected`
  excluded), and period overlap. Null metric period fields are treated as
  unbounded on that side: a null `period_end_ns` matches any requested start,
  a null `period_start_ns` matches any requested end, and both null match any
  requested bounds; numeric bounds use existing `>=`/`<=` overlap. No
  `metric_key` filter, formula recomputation, aggregation, average, ratio,
  rounding, display conversion or lossy scaling is added.
- **Single-snapshot transport:** the method builds one filtered vector and
  returns it from the same call as pipe-delimited fixed metadata rows ordered
  `value_id|metric_key|formula_version|value|unit|scale|period_start_ns|period_end_ns|input_digest`
  (empty `value`/period fields encode `None`; all fields are core-generated
  static/validated values containing no `|`). Raw `MetricInput`, source-record
  refs, `computed_by`/`reviewed_by`/`review_reason`/actor fields,
  `public_summary` and `public_consent` are not returned, stored in the payload
  or digested. Existing `list_my_metric_values` is capped at 100 per page and
  is not used. Analytics parses the rows into fixed entries sorted by
  `value_id` UTF-8 bytes; no second source read is combined.
- **Core contract:** source method added (**259 → 260 core service methods**);
  Candid/meta and generated TS bindings synced. The first typed-return attempt
  measured 5,244,977 bytes / 5122.0 KiB local (2,097 bytes over budget) and
  stopped; the owner authorized a bounded optimization pass within the
  unchanged 5120 KiB cap. Factoring the shared analytics-summary auth helper
  and compacting the internal transport yielded **5,240,858 bytes / 5118.0 KiB
  local manifest-equivalent (2.0 KiB headroom; 260 methods)** and analytics
  **838,932 bytes / 819.3 KiB**; exact reviewed-head CI manifest evidence is
  recorded in the [exact-commit ledger](cutover-and-ledger.md). No budget
  change was made.
- **Analytics projection:** new append-only
  `ProjectionKind::VerifiedMetricValuesSummary` (existing `MetricSummary`
  remains unmapped); new owner-only
  `analytics_create_metric_values_summary(input, idempotency_key)` (**17 → 18
  analytics Candid methods**). The projection key is
  `metrics-summary-v1:<sha256(canonical scope JSON)>` (**83 bytes**: 19-byte
  ASCII prefix + 64 lowercase hex). `Private` visibility is fixed for this
  first slice; `Partner`/`Public` is deferred. Generic
  `analytics_create_projection` rejects summary kinds; exact replay returns
  the original projection, changed input returns `IdempotencyConflict`
  (including after the core await), and duplicate scope/key returns
  `AlreadyExists`.
- **Canonical payload/source digests:** canonical JSON byte rules produce
  `payload_digest` and `source_digest` from one parsed snapshot:
  - payload schema `metrics_summary.v1`: fixed order `schema`,
    `organization_id`, `location_id`, `period_start_ns`, `period_end_ns`,
    `source_entry_limit` (512), `entries`; each entry fixed order `value_id`,
    `metric_key`, `formula_version`, `value` (quoted signed decimal i64 string
    or JSON `null` when core `value` is `None`), `unit` (`MetricUnit::as_str()`
    string), `scale`, `period_start_ns`, `period_end_ns`, `input_digest`,
    `status: "verified"`;
  - source schema `metrics_summary_source.v1` with `source_method:
    "analytics_metric_values_summary"` and the same sorted fixed entry fields;
  - entries sorted ascending by `value_id` UTF-8 bytes; canonical escaping
    (UTF-8 no BOM/no insignificant whitespace, `\"`, `\\`, lowercase `\u00xx`
    controls, raw other Unicode) and absence of +/leading-zero signed strings.
  - `ReportSnapshot.report_digest == payload_digest`; `ExportManifest` requires
    `format == Json`, `record_count == 1` and existing
    `content_digest == payload_digest` verification; no artifact/file, R2
    write or export worker is added.
- **Visibility/capabilities:** owner-only `ManageGovernance` create metadata;
  `ReadGovernance` private reads (owner/member); `ReviewGovernance`
  review/publish with creator/reviewer separation; public output remains only
  the existing allowlist query and returns `null` for this Private-only slice.

## Implementation evidence

- `rust/canisters/kokonut-core/src/lib.rs`,
  `canisters/kokonut-core/kokonut_core.did` / `.meta.did`,
  `tests/test_icp_contract.py`: bounded source method, shared analytics-summary
  source scope helper and 260-method contract.
- `rust/crates/kokonut-analytics/src/lib.rs`: kind variant, scope key, canonical
  payload/source digest helpers, row parser and hard-coded canonical vectors
  (including null `value`, null periods and sorting).
- `rust/canisters/kokonut-analytics/src/lib.rs`,
  `canisters/kokonut-analytics/kokonut_analytics.did`: owner-only create,
  validation, receipt-after-await recheck, audit and summary snapshot/export
  gates; generated bindings updated in
  `apps/frontend/packages/icp-client/src/generated` (optional period zero
  normalization already present).
- PocketIC coverage:
  `rust/canisters/kokonut-analytics/tests/metric_values_summary.rs::metric_values_summary_reporting_enforces_scope_visibility_metadata_replay_and_upgrade`
  proves core integration-caller/outsider denial, Verified inclusion and
  Draft/Rejected exclusion, location filtering, null-period unbounded overlap
  (requested 3..4 still includes null-period value), canonical payload/source
  digests, required location, Private-only/public-null, owner-only creation,
  replay/conflict/duplicate, generic-kind rejection, snapshot digest equality,
  Json/record_count=1 metadata-only export rules, paging, audit and analytics
  upgrade persistence/replay.
- Known commands: `cargo test --locked -p kokonut-true-cost -p
  kokonut-analytics`; `cargo test --locked -p kokonut_analytics_canister --test
  metric_values_summary`; `python3 scripts/check_icp_contract.py` (260 core,
  18 analytics); `python3 scripts/icp_candid_metadata.py --check`; frontend
  typecheck/tests; `git diff --check`.

## Legacy/rollback boundary

Legacy Metrics calculators (`services/metrics/calculators/*`), ad hoc helpers,
reports/exports/dashboards/Metabase/Directus consumers and legacy analytics
remain reference/legacy under the rollback checkpoint. No formula, aggregation,
average, ratio, rounding, display conversion, dashboard change, consumer
cutover, deletion or automatic retention/TTL/legal-hold change is included.
Rollback is revert of the implementation commit(s) with metadata history
retained under the current retention posture.

## Non-claims

No reporting/export/dashboard parity, Partner/Public summary visibility,
binary/CSV/PDF/Zip/JSON artifact, R2/object write, URL fetch, live export,
production monitoring, retention/TTL/legal-hold threshold, signed-in Orca
browser acceptance, production deployment/acceptance, legacy deletion, domain
retirement, live provider/chain action or real-source import is implemented or
claimed.
