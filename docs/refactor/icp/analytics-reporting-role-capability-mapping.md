# Analytics + reporting role/scope → ICP capability mapping (docs-only)

**Status:** documentation-only mapping with owner disposition recorded 26 Dec
2026 (AR2/G2 mapping-only deferral in
[analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md)).
Phase 9 Partner/Public summary visibility and owner-only summary retraction
were implemented 28 Dec 2026 per
[visibility scope](reporting-scope-partner-public-visibility.md) and
[implementation evidence](partner-public-summary-visibility-reporting.md);
they reuse existing capabilities below and add no role/consent/privacy rule.
This document maps documented legacy Analytics + reporting roles/scopes to
existing ICP capabilities; it does **not** add per-action role templates,
location-scoped grants, new capabilities, consent/privacy schema, reader roles,
or remove legacy roles/routes. The existing role/scope mapping is recorded as
closest capability intent only; legacy routes/scopes, reporting-reader login/
curated views, consent/privacy resolver and data-governance rules remain legacy
reference/deferred. Analytics + reporting remains evidence-collection / owner
decision pending; OD-04 recorded mapping docs only (legacy reports/exports/
dashboards remain reference, no reporting parity migration, retention/TTL
threshold, binary media, or R2/object write). Legacy routes, analytics
services, reporting-reader login, workers, dashboards and artifacts keep their
rollback checkpoint until owner cutover. G2 is deferred-owner-decision; G1/G3
are deferred-owner-decision; G4 is partially-decided with signed-in Orca browser
gate open under OD-02; AR5 port-needed checks are owner-deferred.

Source basis: [Analytics + reporting retirement](retirement/analytics-reporting.md),
[incremental scope proposal](incremental-scope-analytics-reporting.md),
[reporting/export/retention disposition](reporting-export-retention-disposition.md),
[analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md),
`services/gateway/operator_auth.py`,
`services/gateway/operator_review.py`,
`services/gateway/report_exports.py`,
`services/analytics/reporting_reader.py`,
`services/migration/analytics_role.py`,
`services/analytics/consent_resolver.py`,
`services/analytics/data_governance.py`,
`rust/crates/kokonut-policy/src/lib.rs` (`Capability`,
`capabilities_for`), and `rust/canisters/kokonut-analytics/src/lib.rs`
(`rust/canisters/kokonut-analytics/tests/analytics_registry.rs`).

## ICP capabilities (existing, unchanged)

- **Owner:** read governance (`ReadGovernance`), authoring/projection-snapshot-
  export creation (`ManageGovernance`), review (`ReviewGovernance`),
  membership/administration.
- **Member:** `ReadGovernance`, `ReviewGovernance`; no `ManageGovernance`
  (projection/snapshot/export-manifest creation is owner only).
- `ReviewGovernance` transitions enforce creator/reviewer separation;
  registered agents are rejected by core `integration_authorize`; public
  output is only the fail-closed `analytics_public_projection` allowlist
  (published + `Public` visibility + explicit `public_consent` + non-empty
  summary, looked up by organization-scoped projection key; private/draft/
  no-consent/empty-summary/missing/cross-tenant return `null`). Partner
  visibility on summary projections is a metadata label only: reads remain
  `ReadGovernance` owner/member reads and are never returned by the public
  query; no partner reader role/query is added.
- `ManageGovernance` owners can retract a Published summary projection
  through `analytics_retract_projection` (summary kinds only, required reason,
  Published → Rejected, append-only audit, no deletion); this is a privacy
  withdrawal control and adds no review/publisher role.
- Analytics audit query is controller-only. No partner/private analytics query
  exists beyond owner/member reads and the public allowlist.
- Core policy has **no location-scoped grant or per-action role-template
  model** unless separately owner-selected. Membership roles are
  organization-wide; `location_id` is validated by core
  `integration_authorize` as an existing organization location, but does not
  scope a membership grant.
- There is no dedicated reporting-reader membership role, SQL view contract,
  consent resolver, artifact worker identity, or binary-export API in
  `kokonut_analytics`.

## Core operation → capability

| Core Analytics operation | Capability | Effective ICP role |
|---|---|---|
| `analytics_list_projections`, `analytics_get_projection`, `analytics_list_snapshots`, `analytics_list_export_manifests`, `analytics_reconcile` | `ReadGovernance` | owner or member (org-scoped projections use organization-level integration authorization when `location_id` is absent) |
| `analytics_create_projection`, `analytics_create_true_cost_statement_summary`, `analytics_create_metric_values_summary`, `analytics_create_harvest_loss_summary`, `analytics_create_traceability_summary`, `analytics_create_forms_capital_summary`, `analytics_create_workflow_outbox_summary`, `analytics_create_provider_operations_summary`, `analytics_create_snapshot`, `analytics_create_export_manifest` | `ManageGovernance` | owner only (Phase 9 summary kinds default `Private` and may select validated `Partner` metadata-only or `Public` with explicit consent + non-empty operator summary; org-scoped workflow projections authorize with organization-level ManageGovernance; generic create rejects summary kinds) |
| `analytics_verify_projection`, `analytics_reject_projection`, `analytics_publish_projection` | `ReviewGovernance` | owner or member, with creator/reviewer separation and public consent/summary gates |
| `analytics_retract_projection` | `ManageGovernance` | owner only; summary kinds only, Published → Rejected with required reason, audit and replay/conflict; no deletion or new role |
| `analytics_public_projection` (public allowlist query) | no membership capability (fail-closed public gate) | anonymous/public only when published + public + explicit consent + non-empty summary; otherwise `null` (organization-scoped key lookup) |
| `analytics_configure_core_canister`, `analytics_core_canister`, `analytics_configure_forms_canister`, `analytics_forms_canister`, `analytics_configure_provider_canister`, `analytics_provider_canister`, `analytics_storage_state`, `analytics_list_audit` | controller-only (no membership role) | canister controller |

Export manifests are metadata-only digest/record-count/status records; core
has no artifact generation or binary download operation.

## Legacy role/scope mapping

"Owner only" means the legacy duty can only be performed by an organization
owner under current ICP capabilities; a legacy analyst/reporting-reader with
write duties would require an owner membership (or a future owner-approved role
model) after cutover.

| Legacy role/scope | Source fact | ICP mapping | Notes / deferred parts |
|---|---|---|---|
| `report_snapshot_review.read` (location-scoped report review queue/detail) | `operator_auth.py` (`report_snapshot_review` `read`), `operator_review.py` location grant recheck | Read-only metadata intent → `ReadGovernance` (owner or member) for `analytics_list_projections`/`analytics_list_snapshots`; review decisions, if mapped, would be `ReviewGovernance` | Legacy submitted report content/fields are not mapped to ICP snapshots (G1); legacy scope is read-only, so no legacy review-write scope is claimed |
| `report_snapshot_export.read` (list exportable snapshots/exports) | `operator_auth.py` route policy `report_snapshot_export` `read` | Metadata reads → `ReadGovernance` (owner or member) (`analytics_list_snapshots`, `analytics_list_export_manifests`) | Legacy location-scoped grant vs ICP org membership; no list output parity claimed |
| `report_snapshot_export.create` (request export) | `operator_auth.py` `create`; SQL request function with location grants | Metadata creation → `ManageGovernance` (owner only) (`analytics_create_snapshot`/`analytics_create_export_manifest` authorization class) | No legacy report generator/worker/CSV/CID/R2/artifact mapping; export manifest is metadata-only; G3 owner decision |
| `report_snapshot_export.download` (artifact download) | `operator_auth.py` `download`; artifact route in `report_exports` | No ICP equivalent | Core export manifests have no binary/artifact endpoint; remains legacy until owner G3 disposition |
| Reporting-reader login `kokonut_analytics_ro` (curated read-only views, exact-location query scope) | `reporting_reader.py` and `analytics_role.py`; views `v_farm_summary`, `v_verified_metric_values`, `v_attestation_summary` | No ICP membership role or SQL-view identity; read-only intent maps closest to `ReadGovernance` (owner or member) for analytics projection reads | No field-by-field view/source-digest mapping (G1); no reporting parity; legacy reader remains reference |
| Report snapshot export worker login `kokonut_report_snapshot_export_login` | Isolated worker DB login claiming export batches (`683`/`685`, `report_snapshot_export_worker.py`) | No ICP worker identity or artifact worker model; core export creation is owner `ManageGovernance` metadata only | G3 owner decision before any artifact/worker gap-fix |
| Legacy public analytics summary routes (`/api/analytics/{location_id}/summary`, `/api/v1/analytics/{location_id}/summary`) | `services/gateway/router.py` public read routes | No legacy role; ICP equivalent is only `analytics_public_projection` allowlist | No public summary output, consent-resolver, or view parity claimed; public release of private data is never implied |
| Consent/privacy resolver and data-governance scopes (`scope_type` network/organization/location/farm/cooperative/value_stream/initiative/decision; `grant`/`withdraw`/`deny`/`expire`; portability/access audit/sharing agreements) | `services/analytics/consent_resolver.py`, `data_governance.py` | Not authorization capabilities or membership roles; no scope-to-capability mapping | ICP has projection visibility + `public_consent` boolean + public-summary gates only; consent/privacy/redaction/reader scope mapping remains owner-input pending (G2/AR2) |

## Consumer cutover and rollback boundary

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Control Plane `/ops/analytics` | `kokonut_analytics` actor + core-delegated auth | Same ICP route | retain as reference | Legacy analytics/export routes remain available for comparison |
| Legacy analytics services (`services/analytics/*`) | PostgreSQL analytics views/tables and Python projections/reports | `kokonut_analytics` projections/snapshots with explicit source digests | migrate | Preserve legacy services and database checkpoint until owner rollback window closes |
| Report generator/export services, workers, spreadsheet/CID/R2 artifacts | PostgreSQL snapshots, object storage, binary/CSV artifacts | Analytics export manifests plus owner-approved object/import disposition | owner decision | Keep legacy export paths and artifacts until G3 owner decision |
| Gateway reporting/export routes and `operator_auth.py` scopes | OIDC operator scopes and reporting/export endpoints | `kokonut_analytics` methods and `/ops/analytics` | migrate | Retain legacy routes/grants under rollback checkpoint |
| Consent/privacy resolver (`consent_resolver.py`, `data_governance.py`) | Legacy consent/data-governance rules | Core consent/public-summary/visibility gates and public allowlist | migrate | Retain legacy resolver until field-by-field parity and owner review |
| Directus hooks/dashboards and Metabase dashboards | Directus/PostgreSQL analytics/report views | ICP control-plane and analytics projections | owner decision | Optional compatibility/reference until reporting parity |
| Candidate tests | PostgreSQL/Gateway/export acceptance checks | Rust/PocketIC `analytics_registry.rs`, frontend analytics tests, synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

Rollback proof for this domain remains the disposable synthetic import drill
and `analytics_registry.rs` replay, public-allowlist gates, reconciliation,
paging, isolation, audit, revocation/regrant, and upgrade tests. It is not
production rollback evidence; owner backup/restore and rollback window remain
cutover prerequisites.

## Open owner questions (AR2/G2 mapping-only answered 26 Dec 2026; G4 browser and remaining OD-04 inputs open)

Owner disposition recorded 26 Dec 2026 in
[analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md):
existing role/scope mapping recorded only; legacy Gateway reporting/export
scopes, reporting-reader login/curated views, consent/privacy resolver and
data-governance rules remain legacy reference/deferred; no per-location grant,
reader role-template, new consent/privacy/redaction/audience rule; G2
deferred-owner-decision; retention/legal-hold policy remains OD-04 owner input
pending; AR5 checks owner-deferred.

1. **G2 roles/reader/consent (answered 26 Dec 2026):** AR2/G2 mapping-only
   deferral recorded in
   [analytics reporting AR2/AR5 disposition](analytics-reporting-ar2-ar5-disposition.md):
   existing mapping to `ReadGovernance`/`ManageGovernance`/`ReviewGovernance`
   and public allowlist recorded only; legacy reporting/export scopes,
   reporting-reader roles/curated views and consent/privacy resolver/data-
   governance rules remain legacy reference/deferred; no new per-location
   grant, reader role-template, OIDC/grant rewrite, consent/privacy/redaction/
   audience rule or consumer cutover.
2. **Consumer cutover:** Confirm cutover/rollback actions for Gateway routes,
   analytics services, report generator/export workers, consent resolver,
   Directus/Metabase (G4).
3. **G1 source-digest lineage:** Decide whether any legacy projection/view/
   report maps to ICP `Projection`/digest/reconciliation inputs; no arbitrary
   SQL or private source inference.
4. **G3 artifacts:** Decide disposition of report generator/workers, CSV/
   spreadsheet/CID/R2/object artifacts and binary exports relative to
   metadata-only export manifests. No retention/TTL/legal-hold threshold is
   invented; ClickHouse TTL pruning stays disabled.
5. **G4 browser acceptance:** Supply a signed-in Orca browser pass and
   private/public analytics workflow capture, or explicitly accept keeping G4
   open.

## Browser boundary

`/ops/analytics` renders role, consent, and public-allowlist states in
frontend tests; anonymous route captures exist only. The signed-in Orca browser
pass and private/public analytics workflow capture remain open (G4); no
browser acceptance is claimed.

## Non-claims

- Documentation-only mapping plus AR2/G2 mapping-only deferral recorded 26 Dec
  2026; no policy approval, new role/consent/privacy rule or OD-04 scope
  expansion is made or implied here.
- No code, schema/migration, Candid/bindings, contract, role-template,
  location-scoped authorization, consent resolver, reader role, report
  generator, worker identity, artifact endpoint, or legacy route/role change.
- No domain retirement, legacy deletion, consumer cutover, data migration,
  production acceptance, public/partner analytics query, binary media/R2/object
  write, retention/TTL/legal-hold threshold, or reporting/export parity is
  claimed.
- No private evidence publication, inferred audience grant, or deletion of
  access-audit records is approved by this document.