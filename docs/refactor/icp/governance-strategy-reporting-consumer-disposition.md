# Governance + strategy reporting and consumer disposition (G4 / OD-04)

**Status:** owner-selected G4 explicit deferral under OD-04 recorded 26 Dec
2026; **docs-only disposition — no governance/Delphi/strategy reporting,
export, cockpit, projection, dashboard parity, consumer cutover, retention/TTL
change, chain write, legacy deletion or domain retirement is implemented or
approved.** Governance + strategy remains evidence-collection / owner decision
pending.

Source basis: [governance + strategy retirement](retirement/governance-strategy.md)
G4, [reporting consumer mapping](reporting-consumer-mapping-governance-strategy.md),
[reporting/export/retention disposition](reporting-export-retention-disposition.md)
(OD-04 minimal batch posture 19 Dec 2026),
[role capability mapping](governance-strategy-role-capability-mapping.md),
[governance core proposal](incremental-scope-governance-core.md) GC6,
[strategy + Delphi proposal](incremental-scope-strategy-delphi.md) SD6,
`services/analytics/governance_cockpit.py`,
`services/analytics/governance_links.py`,
`services/analytics/governance_proposals.py`,
`services/analytics/governance_roles.py`,
`services/analytics/governance_tactical.py`,
`services/analytics/governance_tensions.py`,
`services/analytics/strategy_governance.py`,
`services/analytics/cooperative_governance.py`,
`services/export/reports/strategy.py`, `wellbeing.py`,
`commons/kokonut.py`, `commons/liberation.py`,
`extensions/kokonut-hooks/src/*`, `dashboards/directus/governance-cockpit.json`,
`dashboards/metabase/27_participatory_governance.json`,
`33_governance_throughput.json`, `45_community_governance.json`,
`97_dao_proposal_history.json` and recorded SQL equivalents, core governance
methods and `kokonut_strategy` canister methods.

## Owner-selected disposition (26 Dec 2026)

Owner selected **G4 explicit deferral under OD-04**: legacy governance,
Delphi and strategy analytics, cockpit queries, reports/exports, public
summaries, Directus/Metabase dashboards and analytics consumers remain
**legacy reference** under the OD-04 mapping-docs-only/minimal retention
posture (19 Dec 2026). No legacy report/export key, analytics view/query,
source/payload digest, cockpit/dashboard or public projection is selected for
metadata-only ICP mapping in this slice. Core governance records/decisions and
`kokonut_strategy` advisory records remain bounded functional coverage only;
generic `kokonut_analytics` metadata-only primitives remain generic only; no
governance/Delphi/strategy reporting/export/cockpit/projection/dashboard
parity is claimed or approved. G4 is deferred-owner-decision; G5 signed-in
Orca gate remains open under OD-02; G1/G2/G3 are covered by a separate
owner-authorized mapping-only deferral recorded 26 Dec 2026 in
[governance + strategy G1/G2/G3 mapping disposition](governance-strategy-g1-g2-g3-mapping-disposition.md)
and are not resolved by this reporting disposition. G3 role/consent/consumer
cutover and G2 Delphi consent/participant privacy remain separate owner inputs.

| Surface | Legacy reference (kept for rollback/reference) | ICP state today | G4 disposition |
|---|---|---|---|
| Governance/Delphi/strategy analytics and cockpit queries | `services/analytics/governance_cockpit.py`, `governance_links.py`, `governance_proposals.py`, `governance_roles.py`, `governance_tactical.py`, `governance_tensions.py`, `strategy_governance.py`, `cooperative_governance.py`; legacy schemas `249_governance_cockpit.sql`, `261_strategy_governance_reporting.sql`, `321_public_financial_governance.sql` | Core governance records/decisions and `kokonut_strategy` advisory records; generic `kokonut_analytics` metadata-only primitives; no governance/strategy projection, digest, reconciliation input or dashboard | **Deferred / legacy reference:** no field/view/query/source-digest/projection/reconciliation mapping; no populated-output parity; legacy reads preserved until owner cutover |
| Reports, exports and artifacts | `services/export/reports/strategy.py`, `wellbeing.py`, `commons/kokonut.py`, `commons/liberation.py`; generic `services/export/exporter.py`, `report_generator.py`, `reports/__init__.py`, `report_snapshot_export.py`, `report_snapshot_export_worker.py`, `artifact_storage.py`; report snapshot export contract | Core immutable decisions, strategy audit and bounded list reads; metadata-only analytics export manifests only; no file generated | **Deferred / legacy reference:** no CSV/PDF/Zip/JSON/binary artifact generation, spreadsheet-bridge replacement, URL fetch, R2/object-store write, CID change or export-manifest parity |
| Directus and Metabase dashboards | `extensions/kokonut-hooks/src/*`, `dashboards/directus/governance-cockpit.json`, `dashboards/metabase/27_participatory_governance.json`, `33_governance_throughput.json`, `45_community_governance.json`, `97_dao_proposal_history.json` and SQL equivalents/recorded joins | `/ops/analytics` generic primitives and rendered governance/strategy tests; no dashboard projection | **Deferred / legacy reference:** no dashboard migration, cutover, public projection or populated-output parity; no deletion |
| Governance/Delphi/strategy routes, screens, workflow specs and adapters | `GovernanceScreen.tsx`, `StrategyWorkspace.tsx`, `DelphiRecommendationReviewPage.tsx`, `StrategyObjectivesPage.tsx`, Gateway `governance*.py`/`delphi_*.py`/`operator_auth.py`, `services/delphi/*`, workflow specs, read-only `services/governance/*` adapters | Core governance and `kokonut_strategy` methods; rendered tests; read-first adapters/human-approved flows only | **Legacy reference / owner-gated:** no consumer cutover/migration, role/consent change, chain write or autonomous execution; G3 role/consent/consumer mapping and G5 browser gate remain open; OD-08 read-first boundary preserved |
| Public summaries/projections and participant/Delphi privacy | Legacy cockpit/public-financial projections, Delphi aggregate/consent/participant/minority privacy boundaries | Core public allowlist/consent gates generic only; no governance/strategy public projection or privacy mapping | **Deferred / owner input:** no public summary/projection, private participant/evidence exposure, reporting-reader/consent/privacy rule or retention/legal-hold threshold approved |
| Candidate tests/scripts | `tests/test_governance*.py`, `test_delphi*.py`, `test_strategy_governance.py`, `test_objective_performance.py`, `test_kokonut_commons_governance.py`, `test_gateway_governance*.py`, `test_gateway_delphi*.py`, `scripts/check-clickhouse-retention-disposable.py` (reference) | Rust/PocketIC strategy/core tests, frontend strategy/governance tests, synthetic retirement drill | **Retain as reference:** do not delete until the 30-check mapping records disposition; ClickHouse TTL pruning stays disabled |

Any future G4 selection requires a separate owner-approved PR naming exact
report/view/query, source files/fields, canonical source/payload digest,
scope/lifecycle/publication filters, public-summary/consent/privacy rules,
reporting-reader/retention/legal-hold policy, fixture and rollback path. No
telemetry pipeline, reporting parity or production monitoring is implied or
approved.

## Out of scope / non-claims

- No governance/Delphi/strategy reporting/export/cockpit parity, field/view/
  source-digest mapping, dashboard parity or populated-output parity is added
  or approved; G4 explicit deferral keeps legacy outputs reference-only.
- No consumer cutover/migration, legacy screen/route/service/adapter/
  dashboard/script deletion or domain retirement is approved; G4 is
  deferred-owner-decision, G5 remains open under OD-02, and G1/G2/G3 are
  deferred-owner-decision under the separate 26 Dec 2026 mapping-only
  disposition (not part of OD-04).
- No new governance/strategy reports, dashboards, public projections/public
  summaries, binary media/CSV/PDF/Zip/JSON artifact generation, URL fetch,
  R2/object write or CID change is approved; no ClickHouse TTL pruning,
  retention/legal-hold threshold or reporting-reader/consent/privacy rule is
  approved.
- No chain write, autonomous execution, private evidence/participant leakage,
  live provider/network effect (OD-08), real source export/private pilot data
  (OD-01), production acceptance or browser acceptance (OD-02) is claimed; no
  code, schema/migration, Candid/bindings or Wasm change is implemented.
