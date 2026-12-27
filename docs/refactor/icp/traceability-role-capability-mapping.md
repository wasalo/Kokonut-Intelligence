# Traceability role/scope → ICP capability mapping (docs-only)

**Status:** documentation-only mapping prepared for owner review; no owner
selection or owner decision is recorded here. This document maps documented
legacy Traceability roles/scopes to existing ICP capabilities; it does **not**
add per-action role templates, location-scoped grants, new capabilities, or
remove legacy roles/routes. Traceability remains evidence-collection / owner
decision pending; OD-14 R1/R2/R6 field/lifecycle slices (including Phase 9
R1b/R2b/R6b) are recorded, while role/consumer cutover G3 and remaining gaps
remain open. Legacy Gateway routes,
workflow, certificate/export and analytics consumers remain legacy reference
under the rollback checkpoint until owner cutover.

Source basis: [Traceability retirement](retirement/traceability.md),
[incremental scope proposal](incremental-scope-traceability.md),
[traceability batch lifecycle](traceability-batch-lifecycle.md),
[traceability batch fields](traceability-batch-fields.md),
[traceability custody fields](traceability-custody-fields.md),
`tests/fixtures/icp/traceability_crosswalk.json`,
`services/gateway/operator_auth.py`,
`services/gateway/traceability_routes.py`, `services/gateway/traceability.py`,
`services/workflow_specs/traceability_batch.py`,
`rust/crates/kokonut-policy/src/lib.rs` (`Capability`,
`capabilities_for`), and the traceability methods in
`rust/canisters/kokonut-core/src/lib.rs`
(`rust/canisters/kokonut-core/tests/traceability.rs`).

## ICP capabilities (existing, unchanged)

- **Owner:** read access, authoring (`ManageRegistry`), review
  (`ReviewEvidence`), publication, membership/governance administration.
- **Member:** read access (`ReadRegistry`) and `ReviewEvidence`; no registry
  authoring, publication, membership administration, or audit log read.
- Registered agents are rejected for traceability writes; reads are
  tenant-scoped with cross-tenant/outsider denial and positive owner/member
  controls. Core traceability records have no public projection.
- Core policy has **no location-scoped grant or per-action role-template
  model** unless separately owner-selected. Membership roles are
  organization-wide; a record `location_id` is a data field, not a per-location
  authorization grant.
- No legacy traceability role-template module or write OIDC scope was found:
  `operator_auth.py` exposes only a location-scoped `traceability` `read` route
  for `GET /operator/api/traceability/{location_id}/batches[/{batch_id}]`.

## Core operation → capability

| Core Traceability operation | Capability | Effective ICP role |
|---|---|---|
| `get_batch`, `list_batches`, `list_traceability_events` | `ReadRegistry` | owner or member |
| `create_batch`, `transfer_custody`, `record_shipment`, `add_provenance_link` | `ManageRegistry` | owner only |
| `transition_batch_status` (R6 exact linear transitions, mandatory reason/evidence) | `ManageRegistry` | owner only; no independent-reviewer gate added for batch status transitions |
| `transition_custody_status`, `transition_quality_status`, `transition_certificate_status`, `transition_provenance_status` (R6b owner-confirmed exact transition tables, mandatory reason/evidence, append-only status events) | `ManageRegistry` | owner only; no new review/approval gate or reviewer separation added |
| `record_quality`, `record_certificate` | `ReviewEvidence` | owner or member |

`transition_batch_status` and the four Phase 9 R6b transition methods are
owner-selected lifecycle contracts with `ManageRegistry` only; they are not
mapped to `ReviewEvidence`. `record_quality`
and `record_certificate` use `ReviewEvidence`; this document claims no
creator/submitter self-review separation beyond existing source guards/tests.

## Legacy role/scope mapping

"Owner only" means the legacy duty can only be performed by an organization
owner under current ICP capabilities; legacy farmer/reviewer actors would
require an owner membership (or a future owner-approved role model) after
cutover.

| Legacy role/scope | Source fact | ICP mapping | Notes / deferred parts |
|---|---|---|---|
| Gateway `traceability.read` (location-scoped batch list/detail) | `operator_auth.py` and `traceability_routes.py` expose read-only `GET` routes | `ReadRegistry` (owner or member) for core batch/event reads | No Gateway traceability write route is present in `operator_auth.py`; legacy write/review paths are workflow/direct-DB consumers, not OIDC route scopes |
| workflow role `farmer` (`tb_draft_entry`, `tb_submit`) | `services/workflow_specs/traceability_batch.py` creates/submits batches | Batch authoring/status transitions → `ManageRegistry` (owner only); reads → `ReadRegistry` (owner/member) | Batch lifecycle in core is owner-managed; no separate submitter capability |
| workflow role `reviewer` (`tb_verify`, rejection steps, `human_approval=True`) | `traceability_batch.py` verifies/rejects/publishes batches | No batch verify/reject/publish review capability maps from ICP; batch and R6b status transitions use `ManageRegistry` (owner only); `ReviewEvidence` applies to `record_quality`/`record_certificate` authoring | Legacy review/verification workflow gates/separation and consumer transitions remain deferred under OD-14 G2; R6/R6b status transitions are owner-only without new reviewer gate |
| workflow role `system` (terminal `published` step) | `traceability_batch.py` labels published terminal step `system` | No ICP system actor capability; no autonomous publish role; core has no public batch projection | Registered agents rejected; human owner lifecycle transition only; publication/consumer projection is not claimed |

Legacy consumer scopes (analytics, certificate generation, Directus/Metabase,
export services) have no separate operator role templates in the retirement
inventory; they remain legacy reference below.

## Consumer cutover and rollback boundary

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Gateway traceability routes (`traceability_routes.py`, `traceability.py`, `traceability_models.py`) | PostgreSQL traceability tables and operator route scopes | `kokonut_core` batch/traceability event methods | migrate | Keep legacy routes and database checkpoint until owner rollback window closes |
| Workflow spec (`services/workflow_specs/traceability_batch.py`) | Legacy traceability batch workflow transitions | Core traceability events and future review lifecycle | migrate | Retain workflow spec until lifecycle gap G2 closes |
| Analytics traceability (`services/analytics/traceability.py`, `cli_traceability.py`) | PostgreSQL traceability joins and CLI reads | `kokonut_analytics` projections and owner reporting | migrate | Preserve legacy analytics reads until reporting parity |
| Certificate generation (`services/certificates/*`) | Legacy certificate templates and records | Core certificate records and future certificate/attestation reporting | owner decision | Retain certificate service until owner attestation/reporting scope is decided |
| Directus hooks/dashboards | Directus traceability hooks/views | Core writes, audit, and control-plane views | owner decision | Directus optional compatibility; retain reference |
| Metabase dashboards and export services | PostgreSQL traceability joins and CSV/report exports | `/ops/analytics` projections/export manifests | owner decision / migrate | Retain reference/export until G4 closes |
| Candidate tests/scripts | PostgreSQL/Gateway/operator acceptance checks | Rust/PocketIC `traceability.rs` and synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

Rollback proof for this domain remains the disposable synthetic import drill
and core `traceability.rs` replay/conflict, custody-bound, paging, isolation,
and upgrade tests. It is not production rollback evidence; owner backup/restore
and rollback window remain cutover prerequisites.

## Open owner questions

1. **G3 roles/consumers:** Confirm the legacy `farmer`/`reviewer`/`system`
   workflow role and `traceability.read` mapping to existing ICP capabilities
   (or name exact differences). Is a per-location grant or role-template model
   in scope, or explicitly deferred?
2. **Consumer cutover:** Confirm cutover/rollback actions for Gateway routes,
   workflow spec, analytics, certificate generation, Directus/Metabase, and
   export consumers (R7/OD-14).
3. **Remaining fields/statuses:** Confirm dispositions for remaining batch/
   custody/quality/certificate/provenance fields (R3–R5/remaining R1/R2) and
   legacy status/review lifecycles (G1/G2); only R1/R2/R6 are recorded.
4. **Reporting/export/certificate/chain scope:** Decide G4 reporting,
   certificate/document, food-safety/reference, analytics and chain consumer
   scope under OD-14; no chain metadata/public view is approved.
5. **G5 browser acceptance:** Supply a signed-in Orca browser pass and
   traceability workflow capture, or explicitly accept keeping G5 open.

## Browser boundary

`/ops/farm-operations` renders traceability batch/event states with component
tests (`FarmOperationsScreen.test.tsx`). The signed-in Orca browser pass and
traceability workflow capture remain open (G5); no browser acceptance is
claimed.

## Non-claims

- Documentation-only mapping; no owner selection, policy approval, or OD-14
  scope expansion is made or implied here.
- No code, schema/migration, Candid/bindings, contract, role-template,
  location-scoped authorization, public projection, or legacy route/role
  change.
- No domain retirement, legacy deletion, consumer cutover, data migration,
  production acceptance, certificate/chain verification, or reporting/export
  parity is claimed.
- No new traceability field, status lifecycle, GPS/event/chain metadata, or
  private evidence exposure is approved by this document.