# Domain retirement evidence: Analytics + reporting

## Status

- Status: evidence-collection
- Owner decision: pending
- Last evidence head: pending

## Scope and source lineage

- Domain: Analytics + reporting
- Legacy source: analytics modules under `services/analytics/` (including
  `data_governance.py`, `data_quality.py`, `consent_resolver.py`,
  `governance_cockpit.py`, `cooperative_governance.py`, `value_stream.py`, and
  domain projection/report modules); reporting/export services
  `services/export/*`, report generator/export workers and spreadsheet/CID
  paths; schemas `schemas/postgres/026_ground_analytics.sql`,
  `343_report_generation_runs.sql`, `377_kokonut_reporting_contract.sql`,
  `420_iri_public_projection_snapshot.sql`, `683_location_scoped_report_snapshot_exports.sql`,
  `684_report_snapshot_export_candidates.sql`,
  `685_report_snapshot_export_requester_isolation.sql`,
  `546_signed_cids_export_source.sql`, related reporting views; Gateway
  reporting/export routes and `operator_auth.py` route scopes;
  `services/workflow_specs/*report*` / workers; `extensions/kokonut-hooks/src/*`,
  `dashboards/directus/*`, `dashboards/metabase/*`;
  docs `docs/export-guide.md`, `docs/openapi.yaml`,
  `docs/refactor/reporting-parity-inventory.md`,
  `docs/refactor/report-generator-*-inventory.json`; candidate tests
  `tests/test_report_*.py`, `tests/test_reporting_*.py`,
  `tests/test_operator_report*.py`, `tests/test_export_*.py`,
  `tests/test_cids_export.py`, `tests/test_analytics_*.py`,
  `tests/test_postgres_analytics.py`, and related projection/report scope tests.
- ICP source: separate `kokonut_analytics` canister with projections, report
  snapshots, export manifests, reconciliation, public allowlist, audit, paging,
  and upgrade persistence; core delegation via `IntegrationDomain::Analytics`;
  Control Plane `/ops/analytics` (`AnalyticsPage.tsx`, `analyticsData.ts`);
  tests `rust/canisters/kokonut-analytics/tests/analytics_registry.rs` and
  frontend analytics tests; docs
  [analytics-canister.md](../analytics-canister.md).
- Source lineage: synthetic fixture only
  (`tests/fixtures/icp-retirement/adelphi/analytics-reporting.json`); real
  legacy source version/checksum/row count and mapping require separate owner
  input.

## Parity matrix

| Property | Status | Evidence | Gap |
|---|---|---|---|
| Projection/report record shape | partial | `Projection`, `ReportSnapshot`, `ExportManifest` cover projection key/org/location/kind/visibility/source+payload digest/public summary+consent/status/actors/timestamps; snapshot/report digests; export format/content digest/record count/status; `analytics_registry.rs` | G1: legacy analytics views/reports and fields across `services/analytics/*` and report/snapshot schemas are not yet mapped to ICP projection/snapshot/export records field by field |
| Projection lifecycle and public allowlist | covered | `analytics_create_projection`, verify/reject/publish, independent review, private/read gating, public allowlist query fails closed for draft/private/no-consent/empty-summary/missing/cross-tenant; tests cover | — |
| Permissions and human gates | partial | Core uses `ReadGovernance`/`ManageGovernance`/`ReviewGovernance`, registered-agent denial, creator/reviewer separation, revocation/regrant replay checks; tests cover | G2: legacy Gateway reporting/export route scopes, reporting-reader roles, consent resolver/privacy rules, and operator roles need mapping to ICP capabilities/public allowlist and consumer cutover |
| Reporting snapshots and exports | partial | Snapshots bind source/payload digests; export manifests are `Ready` with content digest matching projection payload; exact replay/conflict and size bounds tested | G3: legacy report generator, report-snapshot export workers, spreadsheet/CSV, CID/R2/object-artifact and binary media exports are not mapped to ICP metadata-only export manifests; disposition of binary/object artifacts requires owner decision |
| Replay, idempotency, conflict | covered | Analytics receipt replay/conflict tests; synthetic import drill covers deterministic dry-run replay and changed-payload replay-key change | — |
| Paging and bounded queries | covered | Bounded list methods for projections/snapshots/exports/audit and per-location filters; tests cover cursor/limit behavior | — |
| Audit and cross-tenant denial | covered | Controller-only analytics audit and cross-tenant/outsider denial paired with positive controls; upgrade persistence tests | — |
| Reconciliation and stale/missing reporting | covered | `analytics_reconcile` compares bounded source digests and returns missing/stale keys without hidden repair; tests cover empty/stale reconciliation; `analytics_registry.rs` | G1: mapping legacy report/projection source digests into reconciliation inputs remains pending |
| Upgrade, recovery, and budget | covered | Analytics upgrade persistence tests; artifact 830.3 KiB < 4096 KiB; core 4085.0 KiB < 4096 KiB; production restore/canary remain owner-gated | — |
| Browser/user workflow | partial | `/ops/analytics` rendered role/consent/public-allowlist tests; anonymous route capture exists | G4: signed-in Orca browser pass and private/public analytics workflow capture remain open |

## Consumer inventory

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Control Plane `/ops/analytics` (`AnalyticsPage.tsx`, `analyticsData.ts`) | `kokonut_analytics` actor + core-delegated auth | Same ICP route | retain as reference | Legacy analytics/export routes remain available for comparison |
| Legacy analytics services (`services/analytics/*`) | PostgreSQL analytics views/tables and Python projections/reports | `kokonut_analytics` projections/snapshots with explicit source digests | migrate | Preserve legacy services and database checkpoint until owner rollback window closes |
| Report generator and export services (`services/export/*`, report workers, spreadsheet/CID/R2 exports) | PostgreSQL report snapshots, object storage, binary/CSV artifacts | Analytics export manifests plus owner-approved object/import disposition | owner decision | Keep legacy export paths and artifacts until G3 owner decision |
| Gateway reporting/export routes and `operator_auth.py` scopes | OIDC operator scopes and reporting/export endpoints | `kokonut_analytics` methods and `/ops/analytics` | migrate | Retain legacy routes/grants under rollback checkpoint |
| Consent/privacy resolver (`services/analytics/consent_resolver.py`, `data_governance.py`) | Legacy consent and data-governance rules | Core consent/public-summary/visibility gates and analytics public allowlist | migrate | Retain legacy resolver until field-by-field parity and owner review |
| Directus hooks/dashboards (`extensions/kokonut-hooks/src/*`, `dashboards/directus/*`) | Directus analytics/report views and hooks | ICP control-plane and analytics projections | owner decision | Optional compatibility layer; retain reference |
| Metabase dashboards (`dashboards/metabase/*`) | PostgreSQL analytics/report SQL views | `kokonut_analytics` projections/export manifests | owner decision | Retain dashboards as reference until reporting parity |
| Candidate tests (`tests/test_report_*.py`, `tests/test_reporting_*.py`, `tests/test_export_*.py`, `tests/test_cids_export.py`, `tests/test_analytics_*.py`, `tests/test_postgres_analytics.py`) | PostgreSQL/Gateway/export acceptance checks | Rust/PocketIC `analytics_registry.rs`, frontend analytics tests, synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

## Synthetic Adelphi import evidence

- Fixture path: `tests/fixtures/icp-retirement/adelphi/analytics-reporting.json`
- Synthetic source id: `synthetic-adelphi-analytics-reporting`
- Synthetic source version: `1`
- Synthetic checksum: `a8d1766b60e798010fae0cdb722ac0c7ed5762436c15d8d528b540e9471c552f`
- Row count: `2`
- Dry-run: `2 accepted, 0 rejected, 0 conflicts; deterministic replay equal`
- Rejects/conflicts: `missing mapping: 1 rejected / 1 accepted; existing target: 1 conflict / 1 accepted; apply-time target conflict rejected atomically`
- Independent approval: `requester self-approval rejected; independent synthetic-reviewer approval accepted`
- Apply/reconciliation: `2 applied; reconciles=true; duplicate plan apply rejected`
- Rollback/tombstone: `original reviewer rollback: 2 rolled back, 2 tombstones; requester and double rollback rejected`
- Replay/conflict: `changed payload under the same plan key changes replay key; baseline replay deterministic; core receipt replay/conflict tests cover canister idempotency`
- No-duplicate proof: `ImportStore duplicate plan apply and apply-time target conflict rejected; no partial records or execution`

## Rollback proof

Disposable synthetic drill proves approved apply, target conflict rejection,
requester rollback refusal, independent reviewer rollback with two tombstones,
and double-rollback refusal using `ImportStore`. `analytics_registry.rs` proves
projection/snapshot/export replay, public allowlist gates, reconciliation,
paging, isolation, audit, revocation/regrant, and upgrade persistence. This is
not production rollback evidence; owner backup/restore and rollback window
remain prerequisites for cutover.

## Gap register

| Gap | Blocking | Status | Link or owner decision |
|---|---|---|---|
| G1: Legacy analytics projections/reports/views and source-digest lineage across `services/analytics/*` and reporting schemas not mapped to ICP projection/snapshot records | yes | open | Pending parity inventory/gap-fix PRs; no arbitrary SQL or private source inference; OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-analytics-reporting.md](../reporting-consumer-mapping-analytics-reporting.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; open owner inputs: selected projection/view/report/source-digest mapping and reconciliation keys, reporting-reader/consent/privacy mapping, and retention/legal-hold policy remain pending; OD-01 synthetic-only batch disposition; real exports/checksums/mappings/dry-run/apply/reconciliation/rollback remain owner-gated/private ([owner-decision-packet.md](../owner-decision-packet.md) OD-01) |
| G2: Legacy Gateway/reporting/export route scopes, reporting-reader roles, and consent/privacy resolver rules not mapped to ICP capabilities/public allowlist | yes | open | Pending consumer/capability cutover mapping; OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-analytics-reporting.md](../reporting-consumer-mapping-analytics-reporting.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; open owner inputs: reporting-reader/consent/privacy mapping (route scopes, reporting-reader roles, consent/privacy resolver rules), retention/legal-hold policy, and selected report/projection/digest mapping remain pending |
| G3: Legacy report generator/workers, spreadsheet/CSV/CID/R2/object artifacts and binary exports not mapped to metadata-only ICP export manifests | yes | open | Owner reporting/export disposition before gap-fix PRs; OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-analytics-reporting.md](../reporting-consumer-mapping-analytics-reporting.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; open owner inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and selected report/projection/digest/artifact boundary mapping remain pending |
| G4: Legacy analytics/report consumer cutover and signed-in Orca browser pass remain open | yes | open | Owner browser pass / explicit acceptance of gate open; OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-analytics-reporting.md](../reporting-consumer-mapping-analytics-reporting.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; open owner inputs: consumer reference/migrate/defer selection, selected report/projection/digest mapping, reporting-reader/consent/privacy mapping, and retention/legal-hold policy remain pending; OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02 and [browser-acceptance-runbook.md](../browser-acceptance-runbook.md) |

## Evidence

- Commands: `cargo test --locked -p kokonut_analytics_canister --test analytics_registry`;
  `cargo test --locked -p kokonut-import --test retirement_fixtures`;
  `python3 scripts/check_icp_retirement_evidence.py`;
  `python3 scripts/icp_retirement_fixtures.py --check`; frontend
  `cd apps/frontend && npm test` and typecheck/lint/build.
- Artifact budget: 4096 KiB unchanged; analytics 830.3 KiB, core 4085.0 KiB
  (11.0 KiB headroom); refresh at merged domain head.
- Browser/role evidence: rendered analytics tests exist; signed-in Orca
  capture is open (G4).
- Candid/bindings reproduction: `python3 scripts/check_icp_contract.py` for
  core/analytics and `npm run generate:icp-bindings` diff gate; no Candid method
  changes in this evidence PR.

## Owner decision

Recorded owner scope input (17 Dec 2026): OD-04 mapping docs only in
[reporting/export/retention disposition](../reporting-export-retention-disposition.md);
legacy reports/exports/dashboards remain reference; no reporting parity
migration, TTL/retention/legal-hold threshold, binary media or R2/object write.

Recorded batch dispositions (owner decision remains pending; gap statuses/blocking unchanged; AR1–AR5 remain unselected owner inputs):
- OD-01: OD-01 synthetic-only batch disposition; real exports/checksums/mappings/dry-run/apply/reconciliation/rollback remain owner-gated/private ([owner-decision-packet.md](../owner-decision-packet.md) OD-01).
- OD-02: OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02, [browser-acceptance-runbook.md](../browser-acceptance-runbook.md)).
- OD-04: OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-analytics-reporting.md](../reporting-consumer-mapping-analytics-reporting.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-04). Open owner inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, selected projection/view/report/consumer/artifact/digest mapping, and AR1–AR5 selection remain pending.
- Candidate-check disposition notes (rows unchanged in [candidate acceptance check mapping](candidate-acceptance-check-mapping.md)): `scripts/check-clickhouse-retention-disposable.py` remains `partially-mapped` with TTL pruning disabled and retention/legal-hold policy owner-input pending; `scripts/check-forecast-resource-location-scope-disposable.py` remains `partially-mapped` with OD-08 owner-gated dependency ([live-provider-proposal.md](../live-provider-proposal.md); sandbox-only/live-deferred, no live acceptance); `scripts/check-isolated-worker-runtime-write-boundary-disposable.py` remains `partially-mapped` with OD-12 owner-gated dependency.

<pending: proceed / repeat-evidence / defer / stop — owner only>
