# Domain retirement evidence: Analytics + reporting

## Status

- Status: evidence-collection
- Owner decision: pending
- Last evidence head: pending

**Owner update (26 Dec 2026, Phase 8 Wave 5 AR1/AR3/AR4 / OD-04):** owner
selected AR1/AR3/AR4 disposition under OD-04 in
[analytics reporting OD-04 export/consumer disposition](../analytics-reporting-od04-export-consumer-disposition.md):
AR1/G1 legacy analytics views/reports/fields/source-digest lineage and AR3/G3
legacy report generators/workers/artifacts remain legacy reference/deferred; no
field/view/source-digest/reconciliation mapping, binary/CSV/PDF/Zip/JSON
generation, R2/object write, URL fetch, spreadsheet bridge, generator worker or
export-manifest parity; AR4/G4 consumer mapping records all legacy consumers as
legacy reference/owner-gated under rollback checkpoint with no cutover and
browser gate open under OD-02; G1/G3 deferred-owner-decision, G4
partially-decided; Analytics + reporting remains evidence-collection / owner
decision pending.

**Owner update (26 Dec 2026, Phase 8 Wave 5 AR2/AR5 / OD-04):** owner selected
AR2/G2 and AR5 docs-only mapping/deferral in
[analytics reporting AR2/AR5 disposition](../analytics-reporting-ar2-ar5-disposition.md):
existing role/scope mapping recorded only; legacy Gateway reporting/export
route scopes, reporting-reader roles/curated views, consent/privacy resolver
and data-governance rules remain legacy reference/deferred; no new role
template, location grant, OIDC rewrite, consent schema/resolver, redaction or
retention threshold; AR5 port-needed/partial candidate checks remain
reference/deferred with no port or script deletion; G2 deferred-owner-decision
(AR5 owner-deferred); G1/G3 deferred-owner-decision, G4 partially-decided with
browser gate open under OD-02; Analytics + reporting remains evidence-
collection / owner decision pending.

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
| Projection/report record shape | partial | `Projection`, `ReportSnapshot`, `ExportManifest` cover projection key/org/location/kind/visibility/source+payload digest/public summary+consent/status/actors/timestamps; snapshot/report digests; export format/content digest/record count/status; `analytics_registry.rs` | G1: AR1 explicit deferral recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](../analytics-reporting-od04-export-consumer-disposition.md) — legacy analytics views/reports/fields/source-digest lineage remain legacy reference; no field/view/digest/reconciliation mapping; G1 deferred-owner-decision |
| Projection lifecycle and public allowlist | covered | `analytics_create_projection`, verify/reject/publish, independent review, private/read gating, public allowlist query fails closed for draft/private/no-consent/empty-summary/missing/cross-tenant; tests cover | — |
| Permissions and human gates | partial | Core uses `ReadGovernance`/`ManageGovernance`/`ReviewGovernance`, registered-agent denial, creator/reviewer separation, revocation/regrant replay checks; tests cover | G2: AR2 mapping-only deferral recorded 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](../analytics-reporting-ar2-ar5-disposition.md) — existing role/scope mapping recorded only; legacy Gateway reporting/export route scopes, reporting-reader roles/curated views, consent/privacy resolver and data-governance rules remain legacy reference/deferred; no new role template, location grant, OIDC rewrite, consent schema/resolver or redaction rule; G2 deferred-owner-decision |
| Reporting snapshots and exports | partial | Snapshots bind source/payload digests; export manifests are `Ready` with content digest matching projection payload; exact replay/conflict and size bounds tested | G3: AR3 explicit deferral recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](../analytics-reporting-od04-export-consumer-disposition.md) — legacy report generators/workers, 94 report types/format metadata, report snapshot export fields/attempts/leases/artifacts/errors, private artifact stores and spreadsheet/CSV/CID/R2/binary artifacts remain legacy reference; no binary/R2/object write, URL fetch, spreadsheet bridge or export-manifest parity; G3 deferred-owner-decision |
| Replay, idempotency, conflict | covered | Analytics receipt replay/conflict tests; synthetic import drill covers deterministic dry-run replay and changed-payload replay-key change | — |
| Paging and bounded queries | covered | Bounded list methods for projections/snapshots/exports/audit and per-location filters; tests cover cursor/limit behavior | — |
| Audit and cross-tenant denial | covered | Controller-only analytics audit and cross-tenant/outsider denial paired with positive controls; upgrade persistence tests | — |
| Reconciliation and stale/missing reporting | covered | `analytics_reconcile` compares bounded source digests and returns missing/stale keys without hidden repair; tests cover empty/stale reconciliation; `analytics_registry.rs` | G1: AR1 explicit deferral recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](../analytics-reporting-od04-export-consumer-disposition.md) — legacy report/projection source-digest/reconciliation-input mapping remains legacy reference; G1 deferred-owner-decision |
| Upgrade, recovery, and budget | covered | Analytics upgrade persistence tests; owner-approved 8192 KiB core budget; reviewed-head CI manifest at #517 (`6149f152`, run `52468058346`) core 5,270,612 bytes / 5147.1 KiB (3044.9 KiB headroom; 264 methods), analytics 1,145,815 bytes / 1119.0 KiB (28 methods); production restore/canary remain owner-gated | — |
| Browser/user workflow | partial | `/ops/analytics` rendered role/consent/public-allowlist tests; anonymous route capture exists | G4: AR4 consumer mapping recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](../analytics-reporting-od04-export-consumer-disposition.md) — all legacy consumers legacy reference/owner-gated, no cutover/deletion; signed-in Orca browser pass and private/public analytics workflow capture remain open under OD-02; G4 partially-decided |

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
| G1: Legacy analytics projections/reports/views and source-digest lineage across `services/analytics/*` and reporting schemas not mapped to ICP projection/snapshot records | yes | deferred-owner-decision | AR1 explicit deferral recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](../analytics-reporting-od04-export-consumer-disposition.md): legacy analytics views/reports/fields/source-digest lineage remain legacy reference; no field/view/digest/reconciliation mapping; future selection requires separate owner-approved PR naming exact surfaces/digests/scope/fixture/rollback. no arbitrary SQL or private source inference; OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-analytics-reporting.md](../reporting-consumer-mapping-analytics-reporting.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; AR1 mapping explicitly deferred; remaining OD-04 open inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and any future selected projection/view/report/source-digest mapping remain pending; OD-01 synthetic-only batch disposition; real exports/checksums/mappings/dry-run/apply/reconciliation/rollback remain owner-gated/private ([owner-decision-packet.md](../owner-decision-packet.md) OD-01) |
| G2: Legacy Gateway/reporting/export route scopes, reporting-reader roles, and consent/privacy resolver rules not mapped to ICP capabilities/public allowlist | yes | deferred-owner-decision | AR2/G2 mapping-only deferral recorded 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](../analytics-reporting-ar2-ar5-disposition.md): existing role/scope mapping recorded (owner/member ReadGovernance, owner-only ManageGovernance, ReviewGovernance review, creator/reviewer separation, registered-agent denial, controller-only audit, fail-closed analytics_public_projection allowlist); legacy Gateway reporting/export scopes, reporting-reader DB login/SQL views, export worker login, legacy public summary routes, consent_resolver.py and data_governance.py rules remain legacy reference/deferred; no new per-location grant/role template, dedicated reporting-reader membership role, OIDC/grant rewrite, consent schema/resolver, redaction/audience rule, access-audit deletion or retention/legal-hold threshold; future selection requires separate owner-approved PR. OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-analytics-reporting.md](../reporting-consumer-mapping-analytics-reporting.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; remaining OD-04 owner inputs: global retention/legal-hold policy and any future selected mapping/reader/consent/privacy rule remain pending |
| G3: Legacy report generator/workers, spreadsheet/CSV/CID/R2/object artifacts and binary exports not mapped to metadata-only ICP export manifests | yes | deferred-owner-decision | AR3 explicit deferral recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](../analytics-reporting-od04-export-consumer-disposition.md): legacy report generators/workers, 94 report types/format metadata, report snapshot export fields/attempts/leases/artifacts/errors, private artifact stores, spreadsheet/CSV/CID/R2/binary artifacts and export workers remain legacy reference; no binary/R2/object write, URL fetch, spreadsheet bridge or export-manifest parity; future selection requires separate owner-approved PR. OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-analytics-reporting.md](../reporting-consumer-mapping-analytics-reporting.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; AR3 explicitly deferred; remaining OD-04 open inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and any future selected report/projection/digest/artifact boundary mapping remain pending |
| G4: Legacy analytics/report consumer cutover and signed-in Orca browser pass remain open | yes | partially-decided | AR4 consumer mapping recorded 26 Dec 2026 in [analytics reporting OD-04 export/consumer disposition](../analytics-reporting-od04-export-consumer-disposition.md): all legacy consumers legacy reference/owner-gated under rollback checkpoint; no cutover/migration/deletion; rendered /ops/analytics tests functional only; signed-in Orca browser pass remains open owner gate; OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-analytics-reporting.md](../reporting-consumer-mapping-analytics-reporting.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; remaining owner inputs: signed-in Orca browser pass (G4 browser gate), reporting-reader/consent/privacy mapping, retention/legal-hold policy and any future selected report/projection/digest mapping; OD-02 explicit batch deferral 19 Dec 2026; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02 and [browser-acceptance-runbook.md](../browser-acceptance-runbook.md) |

## Evidence

- Commands: `cargo test --locked -p kokonut_analytics_canister --test analytics_registry`;
  `cargo test --locked -p kokonut-import --test retirement_fixtures`;
  `python3 scripts/check_icp_retirement_evidence.py`;
  `python3 scripts/icp_retirement_fixtures.py --check`; frontend
  `cd apps/frontend && npm test` and typecheck/lint/build.
- AR1/AR3/AR4 disposition evidence (26 Dec 2026, docs-only): owner explicit
  deferrals/mapping recorded in
  [analytics reporting OD-04 export/consumer disposition](../analytics-reporting-od04-export-consumer-disposition.md)
  keep legacy analytics views/reports/source-digest lineage and report
  generators/workers/artifacts as legacy reference and record all consumers as
  legacy reference/owner-gated; no field/source-digest mapping, binary/R2/object
  write, URL fetch, spreadsheet bridge, generator worker, consumer cutover or
  export-manifest parity.
- AR2/AR5 disposition evidence (26 Dec 2026, docs-only): owner mapping-only
  deferral/selection recorded in
  [analytics reporting AR2/AR5 disposition](../analytics-reporting-ar2-ar5-disposition.md)
  keeps legacy Gateway reporting/export route scopes, reporting-reader roles/
  curated views, consent/privacy resolver and data-governance rules as legacy
  reference and keeps AR5 port-needed/partial candidate checks reference/
  deferred; no new role template/location grant/OIDC rewrite/consent schema/
  resolver/redaction/retention threshold, script port or deletion.
- Artifact budget (current reviewed-head reference): owner-approved 8192 KiB
  core budget; reviewed-head CI manifest at #517 (`6149f152`, run
  `52468058346`) is **5,270,612 bytes / 5147.1 KiB** (**3044.9 KiB headroom;
  264 core methods**) and analytics **1,145,815 bytes / 1119.0 KiB** (28
  methods); production restore/canary remain owner-gated.
- Browser/role evidence: rendered analytics tests exist; signed-in Orca
  capture is open (G4).
- Candid/bindings reproduction: `python3 scripts/check_icp_contract.py` for
  core/analytics and `npm run generate:icp-bindings` diff gate; no Candid method
  changes in AR1/AR3/AR4 or AR2/AR5 disposition PRs.

- Phase 9 preparation refresh (28 Dec 2026): evidence baseline refreshed at
  `develop` `898d5b724b517750b9ff4fca73c748ea3be58960` (#512; source tree
  unchanged from #511 merge `271a6630`); reviewed-head CI manifest at #511
  (`60a337f6`, run `52389114577`) is core 5,270,612 bytes / 5147.1 KiB
  (3044.9 KiB headroom under the owner-approved 8192 KiB budget; 264 methods),
  Forms 906,437 / 885.2 KiB (26), provider 779,982 / 761.7 KiB (15), analytics
  1,122,370 / 1096.1 KiB (27); [synthetic import rehearsal](../phase-9-synthetic-import-rehearsal.md)
  revalidated all ten synthetic fixtures and the `kokonut-import` drill at
  this head; [owner input manifest](../phase-9-owner-input-manifest.md) keeps
  this domain's real-source inputs `PENDING — owner input`. No real source/
  import, production or retirement claim.
- Phase 9 Partner/Public summary visibility and retraction (28 Dec 2026):
  owner-confirmed scope implemented per
  [visibility scope](../reporting-scope-partner-public-visibility.md) and
  [implementation evidence](../partner-public-summary-visibility-reporting.md);
  the seven summary kinds accept validated visibility/public metadata (Private
  default, Partner metadata-only `ReadGovernance` reads, Public requiring
  operator-authored summary + explicit consent and unchanged allowlist) and
  owner-only `analytics_retract_projection` withdraws Published → Rejected;
  analytics **28 methods** / core **264** unchanged; no partner reader
  identity/query, retention/TTL/legal-hold, binary/R2/live export, legacy
  parity/cutover or browser claim.

## Owner decision

Preparation refresh (28 Dec 2026): this per-domain decision packet links the
current-head rehearsal and PENDING owner inputs above; all recorded owner
scope inputs and open gates remain unchanged, and the owner decision remains
pending and owner-only.

Recorded owner scope input (26 Dec 2026, Phase 8 Wave 5 AR1/AR3/AR4):
explicit deferrals/mapping recorded in
[analytics reporting OD-04 export/consumer disposition](../analytics-reporting-od04-export-consumer-disposition.md):
AR1/G1 legacy analytics views/reports/source-digest lineage and AR3/G3 legacy
generators/workers/artifacts remain legacy reference; AR4/G4 all consumers
legacy reference/owner-gated with no cutover and browser gate open; G1/G3
deferred-owner-decision; G4 partially-decided.

Recorded owner scope input (26 Dec 2026, Phase 8 Wave 5 AR2/AR5): docs-only
mapping/deferral recorded in
[analytics reporting AR2/AR5 disposition](../analytics-reporting-ar2-ar5-disposition.md):
existing role/scope mapping recorded only; legacy Gateway reporting/export
route scopes, reporting-reader roles/curated views, consent/privacy resolver
and data-governance rules remain legacy reference/deferred; no new role
template, location grant, OIDC rewrite, consent schema/resolver, redaction/
reader/audience rule, access-audit deletion or retention/legal-hold threshold;
AR5 port-needed/partial candidate checks remain reference/deferred with no
port or script deletion; G2 deferred-owner-decision; AR5 owner-deferred.

Recorded owner scope input (17 Dec 2026): OD-04 mapping docs only in
[reporting/export/retention disposition](../reporting-export-retention-disposition.md);
legacy reports/exports/dashboards remain reference; no reporting parity
migration, TTL/retention/legal-hold threshold, binary media or R2/object write.

Recorded batch dispositions (owner decision remains pending; G1/G2/G3 deferred-owner-decision and G4 partially-decided after AR1/AR3/AR4 and AR2/AR5 dispositions; AR5 owner-deferred):
- OD-01: OD-01 synthetic-only batch disposition; real exports/checksums/mappings/dry-run/apply/reconciliation/rollback remain owner-gated/private ([owner-decision-packet.md](../owner-decision-packet.md) OD-01).
- OD-02: OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02, [browser-acceptance-runbook.md](../browser-acceptance-runbook.md)).
- OD-04: OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-analytics-reporting.md](../reporting-consumer-mapping-analytics-reporting.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-04). AR1/AR3/AR4 are explicitly deferred/mapped (G1/G3 deferred-owner-decision; G4 partially-decided with browser gate open); AR2/G2 and AR5 are separately mapped/deferred 26 Dec 2026 in [analytics reporting AR2/AR5 disposition](../analytics-reporting-ar2-ar5-disposition.md) (existing role/scope mapping recorded only; legacy route scopes/reader roles/consent-privacy rules reference; AR5 checks deferred; no new role template/consent rule/script deletion; G2 deferred-owner-decision, AR5 owner-deferred); remaining OD-04 open inputs: global retention/legal-hold policy and any future selected projection/view/report/consumer/artifact/digest/reader/consent rule remain pending.
- Candidate-check disposition notes (rows unchanged in [candidate acceptance check mapping](candidate-acceptance-check-mapping.md)): `scripts/check-clickhouse-retention-disposable.py` remains `partially-mapped` with TTL pruning disabled and retention/legal-hold policy owner-input pending; `scripts/check-forecast-resource-location-scope-disposable.py` remains `partially-mapped` with OD-08 owner-gated dependency ([live-provider-proposal.md](../live-provider-proposal.md); sandbox-only/live-deferred, no live acceptance); `scripts/check-isolated-worker-runtime-write-boundary-disposable.py` remains `partially-mapped` with OD-12 owner-gated dependency; AR5 disposition 26 Dec 2026 records port-needed/partial analytics checks as owner-deferred with all scripts retained ([analytics reporting AR2/AR5 disposition](../analytics-reporting-ar2-ar5-disposition.md)).

<pending: proceed / repeat-evidence / defer / stop — owner only>
