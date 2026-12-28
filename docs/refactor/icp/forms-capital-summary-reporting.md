# Forms capital summary reporting (Phase 9)

**Status:** owner-confirmed Phase 9 reporting scope implemented 28 Dec 2026 under
[reporting scope packet](reporting-scope-forms-capital-summary.md), the Phase 9
reporting authorization (26 Dec 2026), and the owner-approved **8192 KiB** core
Wasm budget (28 Dec 2026). This is a bounded metadata-only reporting slice:
**Private only**, no Partner/Public summary visibility, no binary media,
R2/object writes, URL fetching, live exports, production monitoring, reporting
parity, consumer cutover, legacy deletion or domain retirement is claimed.
8 Forms of Capital remains evidence-collection / owner decision pending.

## Confirmed scope implemented

- **Cross-canister trust configuration (append-only):**
  - `kokonut_forms` appends stable memory ID **10** (`ANALYTICS_CANISTER`,
    default anonymous) and adds controller-only
    `forms_configure_analytics_canister(principal)` (rejects anonymous,
    records Forms audit `forms_analytics_canister_configured`) plus
    controller-only query `forms_analytics_canister()`.
  - `kokonut_analytics` appends stable memory ID **7** (`FORMS_CANISTER`,
    default anonymous) and adds controller-only
    `analytics_configure_forms_canister(principal)` (rejects anonymous,
    records analytics audit `analytics_forms_canister_configured`) plus
    controller-only query `analytics_forms_canister()`.
  - Core `forms_authorize` now rejects registered-agent principals
    (`reject_registered_agent(principal)?`) before role lookup, aligning Forms
    authorization with `integration_authorize`; core method count is unchanged.
- **Forms source snapshot:** new
  `forms_analytics_capital_summary(organization_id, location_id, principal) ->
  Result<Vec<String>, FormsError>` callable only by the configured Analytics
  canister principal. It validates ids, re-checks the requester through core
  `forms_authorize` requiring `ReadRegistry` (registered agents denied), then
  scans each location prefix up to **512 raw records per family**
  (`valuation`, `assessment`, `diversion`, `capture-risk`), propagating decode
  errors; because existing colon-delimited keys are ambiguous when identifiers
  contain `:`, each record's map key is recomputed from its stored identifiers
  and must equal the entry key (fail closed `InvalidInput`), while valid
  other-scope records sharing an ambiguous prefix are skipped. Valuations include only `Verified`/`Published` statuses
  (`Draft`/`Rejected` excluded); all existing capacity-assessment,
  diversion-observation and capture-risk records at the location are included.
  Each row is a JSON line carrying only fixed metadata (no description, notes,
  evidence refs, source record/version, actors or timestamps).
- **Canonical payload/source digests:** new append-only
  `ProjectionKind::FormsCapitalSummary`; owner-only
  `analytics_create_forms_capital_summary(input, idempotency_key)` with
  deterministic 81-byte key `forms-capital-v1:<sha256(canonical scope JSON)>`.
  Analytics authorizes `ManageGovernance` before replay, performs a post-await
  receipt recheck, parses the four tagged row families, rejects generic
  `analytics_create_projection` creation of summary kinds, and records audit
  `analytics_forms_capital_summary_created`. Canonical payload schema
  `forms_capital_summary.v1` and source schema
  `forms_capital_summary_source.v1` (`source_method:
  "forms_analytics_capital_summary"`, `source_entry_limit: 512`) use fixed
  member order, sorted arrays by corresponding keys, canonical escaping, exact
  signed/unsigned string/null rules and canonical lowercase form keys /
  `ValuationMethod::as_str()` spellings. `ReportSnapshot` requires
  `report_digest == payload_digest`; `ExportManifest` requires `Json`,
  `record_count == 1` and existing content-digest verification; no artifact,
  R2 write or export worker is added.
- **Visibility/capabilities:** owner-only `ManageGovernance` create metadata;
  `ReadGovernance` private reads (owner/member); `ReviewGovernance`
  review/publish with creator/reviewer separation; public allowlist output
  remains `null` for this Private-only slice.

## Contract, budget and evidence

- **Candid contract:** Forms adds 3 methods (**23 → 26**); analytics adds 3
  methods (**20 → 23** combined with the Traceability slice); core method count
  remains **262**. Readable Candid and generated TS bindings synced; metadata
  check clean.
- **Local manifest-equivalent measurements (28 Dec 2026, combined Traceability
  + Forms tree after rebase):** core **5,278,376 bytes / 5154.7 KiB** (3037.3
  KiB headroom; 262 methods); Forms **907,083 bytes / 885.8 KiB** (26 methods);
  analytics **1,023,869 bytes / 999.9 KiB** (23 methods); all far below the
  owner-approved 8192 KiB budget. Reviewed-head CI manifest run `52373795577`
  measured core **5,261,421 bytes / 5138.1 KiB** (3053.9 KiB headroom; 262
  methods), Forms **906,437 bytes / 885.2 KiB** (26 methods), analytics
  **1,023,726 bytes / 999.7 KiB** (23 methods); exact merge commit/run IDs are
  recorded in the [exact-commit ledger](cutover-and-ledger.md).
- **Tests/evidence:**
  - `rust/crates/kokonut-analytics/src/lib.rs`: canonical scope/key/payload/
    source vectors across all four families.
  - `rust/canisters/kokonut-analytics/tests/forms_capital_summary.rs::forms_capital_summary_reporting_enforces_scope_visibility_metadata_replay_and_upgrade`:
    controller-only trust configuration/audit for Forms and analytics,
    analytics-canister-only Forms source caller check, outsider/registered
    agent denial, owner/member/outsider creation authorization, all four
    families with Valuation Verified/Published inclusion vs Draft/Rejected
    exclusion and south-location exclusion, canonical digests, replay/
    conflict/duplicate, generic-kind rejection, Private-only/public-null,
    snapshot digest equality, Json/record_count=1 metadata-only export rules,
    member export listing, audit actions and Forms/analytics upgrade
    persistence.
  - `python3 scripts/check_icp_contract.py` Forms 26 / analytics 23 / core 262
    methods; `python3 scripts/icp_candid_metadata.py --check`.

## Non-claims and rollback

Legacy capital accounting/valuation fields, statuses, formulas, thresholds,
composite report and credit ledger remain deferred under OD-11 and legacy
reference; legacy capital accounting reports, analytics/export/dashboard
consumers remain legacy reference under OD-04. No formula, aggregation, count,
unit conversion, rounding, credit/reward/payment, binary/R2/live export,
retention/TTL/legal-hold change, consumer cutover, legacy deletion, domain
retirement, browser acceptance or production claim is made. Rollback is
reverting the implementation commit(s); appended stable IDs 10 (Forms) and 7
(analytics) are additive and existing records/exports remain intact under the
current retention posture.
