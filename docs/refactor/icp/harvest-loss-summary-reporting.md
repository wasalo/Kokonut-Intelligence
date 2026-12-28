# Harvest loss summary reporting (Phase 9)

**Status:** owner-confirmed Phase 9 reporting scope implemented 28 Dec 2026
under [reporting scope packet](reporting-scope-harvest-loss-summary.md),
the Phase 9 reporting authorization (26 Dec 2026), and the owner-approved
**8192 KiB** core Wasm budget update (28 Dec 2026). This is a bounded
metadata-only reporting slice: **Private only**, no Partner/Public summary
visibility, no binary media, R2/object writes, URL fetching, live exports,
production monitoring, reporting parity, consumer cutover, legacy deletion or
domain retirement is claimed. Inventory + harvest remains evidence-collection /
owner decision pending.

## Confirmed scope implemented

- **Date validation and source snapshot:** new core
  `analytics_harvest_loss_summary(organization_id, location_id,
  harvest_date_from, harvest_date_to, principal)` integration method shares the
  Analytics-only source scope helper (configured
  `IntegrationDomain::Analytics` canister only; requester registered-agent
  denial and `ReadRegistry`). Optional date bounds use strict Gregorian
  `YYYY-MM-DD` validation (real year > 0, leap-year/month/day checks via the
  existing core calendar-date rule) and require `harvest_date_from <=
  harvest_date_to`; invalid bounds return `InvalidInput`. The method scans the
  organization harvest prefix from the prefix start in stable `harvest_key`
  order up to the first **512** raw harvest records, propagating decode errors
  instead of dropping records. It filters exact `location_id` and
  `Verified`/`Published` statuses (`Draft`/`Submitted`/`Rejected` excluded).
  For each location/status candidate, stored `harvest_date` is validated
  strictly before applying inclusive date bounds; a malformed/non-Gregorian
  stored candidate returns `InvalidInput` (fail closed, no projection/digest)
  rather than silently including or excluding the row. Records outside the
  location/status candidate set are not date-validated by this report.
- **Single-snapshot transport:** one filtered vector is serialized in the same
  call as length-prefixed pipe-delimited fixed metadata rows
  `<byte_len>:<harvest_key>|harvest_date|quantity|unit|loss_quantity|loss_estimated_value_hundredths|loss_unit|status`
  (empty optional fields encode `None`; length prefix keeps arbitrary
  user-supplied `harvest_key` bytes safe). No `loss_reason`, `quality_grade`,
  `destination`, `notes`, `evidence_refs`, `evidence_hashes`,
  `source_record`/`source_version`, `schema_version`, `source_system`/
  `source_id` or actor/lineage fields are returned, stored in the payload or
  digested.
- **Core contract and budget:** source method added (**260 → 261 core service
  methods**); Candid/meta and generated TS bindings synced. The compact
  companion-method attempt measured **5,245,758 bytes / 5122.8 KiB local
  manifest-equivalent**, exceeding the prior 5120 KiB budget by 2,878 bytes;
  implementation stopped and the owner explicitly approved raising the core
  Wasm budget to **8192 KiB** on 28 December 2026 per
  [wasm-opt-packaging.md](wasm-opt-packaging.md) and `AGENTS.md`. Under the new
  owner-approved budget the local artifact has **3069.2 KiB headroom** and the
  analytics artifact is **870,653 bytes / 850.2 KiB**; reviewed-head CI
  manifest run `52234615071` measured **5,244,554 bytes / 5121.6 KiB**
  (3069.4 KiB headroom; analytics **869,792 bytes / 849.4 KiB**). The exact
  merge commit and CI/Security/ICP run IDs are recorded through the separate
  docs-only [exact-commit ledger](cutover-and-ledger.md) refresh required after
  merge. Packaging/runtime behavior is unchanged.
- **Analytics projection:** new append-only
  `ProjectionKind::HarvestLossSummary`; new owner-only
  `analytics_create_harvest_loss_summary(input, idempotency_key)` (**18 → 19
  analytics Candid methods**). The key is
  `harvest-loss-summary-v1:<sha256(canonical scope JSON)>` (**88 bytes**: 24-byte
  ASCII prefix + 64 lowercase hex). `Private` visibility is fixed for this
  first slice; `Partner`/`Public` is deferred. Analytics independently validates
  and trims the optional strict Gregorian date bounds before scope-key
  derivation; generic `analytics_create_projection` rejects all summary kinds;
  exact replay returns the original projection, changed input returns
  `IdempotencyConflict` (including after the core await receipt recheck), and
  duplicate scope/key returns `AlreadyExists`.
- **Canonical payload/source digests:** canonical JSON byte rules produce
  `payload_digest` and `source_digest` from one parsed snapshot:
  - payload schema `harvest_loss_summary.v1`: fixed order `schema`,
    `organization_id`, `location_id`, `harvest_date_from`, `harvest_date_to`,
    `source_entry_limit` (512), `entries`; each entry fixed order
    `harvest_key`, `harvest_date`, `quantity` (quoted unsigned decimal u64
    string), `unit` (`QuantityUnit` spelling), `loss_quantity` (quoted unsigned
    decimal string or `null`), `loss_estimated_value_hundredths` (quoted
    unsigned decimal string or `null`), `loss_unit` (string or `null`),
    `status` (`"verified"`/`"published"`);
  - source schema `harvest_loss_summary_source.v1` with `source_method:
    "analytics_harvest_loss_summary"` and the same sorted fixed entry fields;
  - entries sorted ascending by `harvest_key` UTF-8 bytes; canonical escaping
    (UTF-8 no BOM/no insignificant whitespace, `\"`, `\\`, lowercase `\u00xx`
    controls, raw other Unicode) and quoted unsigned strings without leading
    `+`/leading zeros.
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
  `tests/test_icp_contract.py`: bounded source method (261 core methods),
  strict date validation/fail-closed malformed candidate handling and
  length-prefixed compact transport.
- `rust/crates/kokonut-analytics/src/lib.rs`: appended kind, scope key,
  canonical payload/source digest helpers, strict Gregorian date validator,
  length-prefixed row parser and hard-coded canonical vectors.
- `rust/canisters/kokonut-analytics/src/lib.rs`,
  `canisters/kokonut-analytics/kokonut_analytics.did`: owner-only create
  (19 methods), validation, post-await receipt recheck, audit and summary
  snapshot/export gates; generated frontend bindings updated.
- PocketIC coverage:
  `rust/canisters/kokonut-analytics/tests/harvest_loss_summary.rs::harvest_loss_summary_reporting_enforces_scope_visibility_metadata_replay_and_upgrade`
  proves core integration-caller/outsider denial, Verified/Published inclusion
  and Draft/Submitted/Rejected exclusion, required location filtering, strict
  date bound validation (leap-year/year/order), malformed stored candidate
  fail-closed `InvalidInput`, inclusive date-bounded filtering, canonical
  payload/source digests, Private-only/public-null, owner-only creation,
  replay/conflict/duplicate, generic-kind rejection, snapshot digest equality,
  Json/record_count=1 metadata-only export rules, paging, audit and analytics
  upgrade persistence/replay.
- Known commands: `cargo test --locked -p kokonut-true-cost -p
  kokonut-analytics`; `cargo test --locked -p kokonut_analytics_canister
  --test harvest_loss_summary`; `python3 scripts/check_icp_contract.py` (261
  core, 19 analytics); `python3 scripts/icp_candid_metadata.py --check`;
  frontend typecheck/tests; `git diff --check`.

## Legacy/rollback boundary

Legacy inventory/harvest ingestion (`services/ingestion/harvest_manager.py`),
reports/export (`services/export/reports/operations.py`,
`services/export/exporter.py`), `loss_rate_pct` calculators,
dashboards/Metabase/Directus consumers and legacy analytics remain
reference/legacy under the rollback checkpoint. No inventory aggregation,
unit conversion, loss-rate/valuation formula, rounding, dashboard change,
consumer cutover, deletion or automatic retention/TTL/legal-hold change is
included. Rollback is revert of the implementation commit(s) with metadata
history retained under the current retention posture.

## Non-claims

No reporting/export/dashboard parity, Partner/Public summary visibility,
binary/CSV/PDF/Zip/JSON artifact, R2/object write, URL fetch, live export,
production monitoring, retention/TTL/legal-hold threshold, signed-in Orca
browser acceptance, production deployment/acceptance, legacy deletion, domain
retirement, live provider/chain action or real-source import is implemented or
claimed.
