# Reporting and consumer mapping — Governance + strategy (OD-04)

**Status:** documentation-only mapping record under the owner-confirmed OD-04
minimal batch posture (19 Dec 2026): **mapping docs only**; legacy reports,
exports and dashboards remain legacy reference; ClickHouse TTL pruning stays
disabled; export manifests remain metadata-only; no binary media, R2/object
write, retention/legal-hold threshold, reporting parity, consumer cutover,
legacy deletion or browser acceptance is approved or implemented. Governance +
strategy remains evidence-collection / owner decision pending. G4 is
deferred-owner-decision with explicit reporting/export/analytics/cockpit/
dashboard deferral recorded 26 Dec 2026 in
[governance/strategy reporting/consumer disposition](governance-strategy-reporting-consumer-disposition.md);
G1/G2/G3 are deferred-owner-decision with mapping-only deferral recorded 26 Dec 2026 in [governance + strategy G1/G2/G3 mapping disposition](governance-strategy-g1-g2-g3-mapping-disposition.md); G5 remains open under OD-02.

## Source basis

- **Retirement evidence:** [governance + strategy retirement](retirement/governance-strategy.md)
  records **G4** (blocking, `deferred-owner-decision`): G4 explicit deferral
  recorded 26 Dec 2026 in
  [governance/strategy reporting/consumer disposition](governance-strategy-reporting-consumer-disposition.md)
  — legacy governance/Delphi/strategy analytics, cockpit, reports/exports,
  public summaries, dashboards and consumers remain legacy reference under
  OD-04; no reporting/export/cockpit/projection/dashboard parity, source-
  digest mapping or consumer cutover; **G5** (blocking, open): signed-in Orca
  browser pass and governance/strategy owner/member workflow capture remain
  open. G1/G2/G3 are deferred-owner-decision with mapping-only deferral
  recorded 26 Dec 2026 in
  [governance + strategy G1/G2/G3 mapping disposition](governance-strategy-g1-g2-g3-mapping-disposition.md)
  (legacy governance tactical/extension-learning/role-proposal/definition-
  mutation and strategy/Delphi flows/permissions remain legacy reference;
  existing role mapping recorded only; no new role templates/grants/OIDC
  rewrite/consumer cutover). The
  [governance core scope proposal](incremental-scope-governance-core.md) GC6
  and [strategy + Delphi scope proposal](incremental-scope-strategy-delphi.md)
  SD6 record the reporting/browser boundary as owner-selected mapping only
  under OD-04.
- **Disposition and sync references:**
  [reporting/export/retention disposition](reporting-export-retention-disposition.md),
  [owner decision packet](owner-decision-packet.md) (OD-01, OD-02, OD-04,
  OD-08),
  [owner disposition gap sync](owner-disposition-gap-sync-batch-two.md),
  [analytics + reporting scope proposal](incremental-scope-analytics-reporting.md),
  [reporting parity inventory](../reporting-parity-inventory.md),
  [report snapshot export contract](../report-snapshot-export-contract.md),
  [strategy canister](strategy-canister.md).
- **Current ICP and fixtures:** `kokonut_core` stable IDs **32–40** for
  circles, roles, assignments, authority domains, tensions, proposals,
  objections, reviews and append-only proposal decisions (`create_*`,
  `list_*`, `get_*`, transitions, proposals/objections/reviews); separate
  `kokonut_strategy` canister (27 methods) for Delphi studies, recommendations,
  minority reports and strategy objectives with core delegation; Control Plane
  `/governance/deliberation`, `/governance/recommendations`,
  `/governance/objectives` and legacy governance screen; tests
  `rust/canisters/kokonut-strategy/tests/strategy_registry.rs`, core
  governance tests in `rust/canisters/kokonut-core/tests/upgrade_persistence.rs`,
  frontend `StrategyWorkspace.test.tsx`, `strategyData.test.ts`,
  `governanceData.test.ts`; synthetic fixture
  `tests/fixtures/icp-retirement/adelphi/governance-strategy.json`.
- **Legacy reporting/consumer sources named by the retirement document:**
  analytics `services/analytics/governance_cockpit.py`,
  `services/analytics/governance_links.py`,
  `services/analytics/governance_proposals.py`,
  `services/analytics/governance_roles.py`,
  `services/analytics/governance_tactical.py`,
  `services/analytics/governance_tensions.py`,
  `services/analytics/strategy_governance.py`,
  `services/analytics/cooperative_governance.py`; reports
  `services/export/reports/strategy.py` (including
  `governance_coordination_health`, `coordination_cockpit`,
  `stakeholder_cockpit`, `tactical_layer`, stakeholder report keys),
  `services/export/reports/wellbeing.py` (`governance_throughput`,
  `dao_proposal_history`), `services/export/reports/commons/kokonut.py`
  (`participatory_signal`, `anti_capture_governance`),
  `services/export/reports/commons/liberation.py` (`governance_inclusion`),
  `services/export/reports/__init__.py`; schema `261_strategy_governance_reporting.sql`,
  `249_governance_cockpit.sql`, `321_public_financial_governance.sql`,
  `324_baal_governance.sql`, `161_delphi.sql`; Gateway/operator services
  `services/gateway/operator_auth.py`, recorded `services/gateway/governance*.py`,
  `services/gateway/delphi_*.py`, `services/gateway/extension_learning_*.py`;
  workflow specs `services/workflow_specs/governance.py`,
  `services/workflow_specs/objective.py`,
  `services/workflow_specs/extension_enrollment.py`; Directus
  `extensions/kokonut-hooks/src/*`, `dashboards/directus/governance-cockpit.json`;
  Metabase `dashboards/metabase/27_participatory_governance.json`,
  `dashboards/metabase/33_governance_throughput.json`,
  `dashboards/metabase/45_community_governance.json`,
  `dashboards/metabase/97_dao_proposal_history.json` and corresponding
  `dashboards/metabase/sql/` files; docs `docs/workflow-governance-*.md`,
  `docs/workflow-objective.md`, `docs/delphi.md`,
  `docs/kokonut-commons-governance.md`,
  `docs/adelphi-role-circle-governance-pilot.md`; candidate tests
  `tests/test_governance*.py`, `tests/test_delphi*.py`,
  `tests/test_strategy_governance.py`, `tests/test_objective_performance.py`,
  `tests/test_kokonut_commons_governance.py`,
  `tests/test_gateway_governance*.py`, `tests/test_gateway_delphi*.py`.
  Source-only report inventories: `docs/refactor/report-generator-source-inventory.json`,
  `docs/refactor/report-generator-query-scope-inventory.json`,
  `docs/refactor/report-generator-helper-scope-inventory.json`.

## Current ICP coverage vs legacy reference

| Surface | Current ICP coverage | Legacy reference (exact sources) | Status under OD-04 |
|---|---|---|---|
| Governance records and lifecycle | Core circles/roles/assignments/authority domains/tensions/proposals/objections/reviews/append-only decisions; lifecycle/authorization tests in `upgrade_persistence.rs`; `/governance/...` rendered tests | Legacy governance schemas (`008_governance.sql`, `041_kokonut_commons_governance.sql`, `242`–`249`, `437`–`445`, `687`–`700`), Gateway routes and `GovernanceScreen.tsx` / `governanceData.ts` | Current core record/lifecycle coverage only; G1/G2/G3 deferred-owner-decision with G1/G2/G3 mapping-only deferral recorded 26 Dec 2026 in [governance + strategy G1/G2/G3 mapping disposition](governance-strategy-g1-g2-g3-mapping-disposition.md); G4 deferred-owner-decision with G4 explicit deferral recorded 26 Dec 2026 in [governance/strategy reporting/consumer disposition](governance-strategy-reporting-consumer-disposition.md); not reporting parity. |
| Strategy / Delphi advisory | `kokonut_strategy` 27 methods for studies, recommendations lifecycle, minority reports, objectives; creator/submitter separation, independent review, registered-agent denial, replay/paging/audit/upgrade/cross-tenant tests in `strategy_registry.rs`; no cross-domain reporting export claim; only immutable decisions, strategy audit and bounded list reads | `schemas/postgres/161_delphi.sql`, `208_strategy_map.sql`, `235_coordination_strategy.sql`, `256`–`283`, `449`–`452`, `548`, `630`–`642`; `services/gateway/delphi_*.py`; `services/delphi/*`; workflow specs; `StrategyWorkspace.tsx`, `strategyData.ts`, `DelphiRecommendationReviewPage.tsx`, `StrategyObjectivesPage.tsx` | Current canister advisory coverage only; G1/G2/G3 deferred-owner-decision with G1/G2/G3 mapping-only deferral recorded 26 Dec 2026 in [governance + strategy G1/G2/G3 mapping disposition](governance-strategy-g1-g2-g3-mapping-disposition.md); G4 deferred-owner-decision with explicit deferral recorded 26 Dec 2026 in [governance/strategy reporting/consumer disposition](governance-strategy-reporting-consumer-disposition.md); no reporting mapping. |
| Analytics / cockpit / reports | Generic `kokonut_analytics` metadata-only primitives (`Projection`, `ReportSnapshot`, `ExportManifest`, reconciliation, public allowlist) only; no governance/strategy projection, digest or dashboard | `services/analytics/governance_cockpit.py`, `governance_links.py`, `governance_proposals.py`, `governance_roles.py`, `governance_tactical.py`, `governance_tensions.py`, `strategy_governance.py`, `cooperative_governance.py`; `services/export/reports/strategy.py`, `wellbeing.py`, `commons/kokonut.py`, `commons/liberation.py`; legacy schemas `249_governance_cockpit.sql`, `261_strategy_governance_reporting.sql`, `321_public_financial_governance.sql` | Legacy reference; G4 explicitly owner-deferred 26 Dec 2026 in [governance/strategy reporting/consumer disposition](governance-strategy-reporting-consumer-disposition.md) (G4 deferred-owner-decision); no field/view/source-digest mapping, report parity or populated-output claim. |
| Exports / artifacts | Metadata-only analytics export manifests only; no file generated | Generic `services/export/exporter.py`, `report_generator.py`, `reports/__init__.py`, `report_snapshot_export.py`, `report_snapshot_export_worker.py`, `artifact_storage.py`; [report snapshot export contract](../report-snapshot-export-contract.md) | Legacy reference; no CSV/binary/PDF/Zip/R2/object write, URL fetch or export-manifest parity. |
| Dashboards / hooks | `/ops/analytics` generic primitives; rendered governance/strategy tests | `extensions/kokonut-hooks/src/*`, `dashboards/directus/governance-cockpit.json`, `dashboards/metabase/27_participatory_governance.json`, `33_governance_throughput.json`, `45_community_governance.json`, `97_dao_proposal_history.json` (plus recorded other governance/strategy SQL joins) | Legacy reference under OD-04; no dashboard cutover or populated-output parity. |
| Chain/governance adapters | Read-first governance adapters; Baal/Moloch v3 on-chain state only and human-approved flow required; legacy Moloch v2 path separate | `services/governance/*` (including read-only Baal/Moloch paths) | Legacy adapters remain reference; no chain write or autonomous execution; OD-08 provider/network boundary applies. |
| Browser / source lineage | Rendered strategy/governance tests; anonymous route captures; synthetic fixture only | Legacy screens and real source exports (owner-gated/private) | Signed-in Orca pass deferred (OD-02), gate open (G5); synthetic-only (OD-01). |

## Consumer mapping

| Consumer | Legacy source files (exact) | Current ICP target / coverage | Recorded retirement action | OD-04 disposition and open owner input |
|---|---|---|---|---|
| Legacy Control Plane governance screen | `GovernanceScreen.tsx`, `governanceData.ts`; `services/gateway/operator_auth.py` and recorded `services/gateway/governance*.py` | Core governance methods and strategy routes | migrate | Legacy screen retained until owner cutover; no migration approved here. |
| Strategy/Governance Control Plane routes | `StrategyWorkspace.tsx`, `strategyData.ts`, `DelphiRecommendationReviewPage.tsx`, `StrategyObjectivesPage.tsx` | `kokonut_strategy` canister + core agent | retain as reference | Retained reference; rendered tests only; signed-in Orca capture open (G5/OD-02). |
| Gateway governance/Delphi/strategy routes | `services/gateway/operator_auth.py`, recorded `services/gateway/governance*.py`, `delphi_*.py`, `extension_learning_*.py` | Core governance + `kokonut_strategy` methods | migrate | Legacy routes/database checkpoint retained; G3 mapping-only deferral recorded 26 Dec 2026 in [governance + strategy G1/G2/G3 mapping disposition](governance-strategy-g1-g2-g3-mapping-disposition.md); no new role templates/grants/OIDC rewrite or consumer cutover; legacy routes/roles reference. |
| Legacy Delphi service and workflow specs | `services/delphi/*`, `services/workflow_specs/governance.py`, `objective.py`, `extension_enrollment.py` | `kokonut_strategy` lifecycle and durable workflows (generic) | migrate | Retained reference until G2/G3 parity gaps close; no workflow migration approved. |
| Governance adapters | `services/governance/*` (read-only Baal/Moloch paths) | Read-only governance/chain observation records; human-approved flows only | owner decision | Retain adapters; never point legacy Moloch v2 path at Baal contracts; no chain write/OD-08 live effect. |
| Analytics/reporting consumers | `services/analytics/governance_cockpit.py`, `governance_links.py`, `governance_proposals.py`, `governance_roles.py`, `governance_tactical.py`, `governance_tensions.py`, `strategy_governance.py`, `cooperative_governance.py`; `services/export/reports/strategy.py`, `wellbeing.py`, `commons/kokonut.py`, `commons/liberation.py` | `kokonut_analytics` projections/export manifests (unmapped) | migrate | Legacy reference under OD-04; G4 deferred-owner-decision (explicit deferral recorded 26 Dec 2026); no reporting/export parity. |
| Directus hooks/dashboards | `extensions/kokonut-hooks/src/*`, `dashboards/directus/*` (including `governance-cockpit.json`) | Core/strategy routes and projections (unmapped) | owner decision | Legacy reference; optional compatibility layer; no dashboard migration/parity; G4 deferred-owner-decision (explicit deferral recorded 26 Dec 2026). |
| Metabase dashboards | `dashboards/metabase/27_participatory_governance.json`, `33_governance_throughput.json`, `45_community_governance.json`, `97_dao_proposal_history.json` and `dashboards/metabase/sql/` equivalents; other recorded governance/strategy SQL joins | `/ops/analytics` projections/export manifests (generic only) | owner decision | Legacy reference; no dashboard cutover or populated-output parity; G4 deferred-owner-decision (explicit deferral recorded 26 Dec 2026). |
| Candidate tests | `tests/test_governance*.py`, `tests/test_delphi*.py`, `tests/test_strategy_governance.py`, `tests/test_objective_performance.py`, `tests/test_kokonut_commons_governance.py`, `tests/test_gateway_governance*.py`, `tests/test_gateway_delphi*.py` | Rust/PocketIC strategy/core tests, frontend strategy/governance tests, synthetic retirement drill | retain as reference | Retained reference; do not delete until the 30-check mapping records disposition. |

## Open owner decisions

1. **OD-04 / GC6 / SD6 / G4 reporting selection (answered 26 Dec 2026):** G4
   explicit deferral recorded in
   [governance/strategy reporting/consumer disposition](governance-strategy-reporting-consumer-disposition.md):
   no legacy governance/Delphi/strategy analytics, cockpit, report/export
   key, dashboard or public summary is selected; all remain legacy reference
   under OD-04. Any future selection requires a separate owner-approved PR
   naming exact reports/views/fields, source/payload digests, scope/lifecycle/
   publication filters, public-summary/consent/privacy rules, fixture and
   rollback path.
2. **OD-04 / G3 consumer and role cutover (answered 26 Dec 2026):** G3
   mapping-only deferral recorded in
   [governance + strategy G1/G2/G3 mapping disposition](governance-strategy-g1-g2-g3-mapping-disposition.md):
   existing role mapping to owner/member ReadGovernance/ManageGovernance/
   ReviewGovernance and strategy creator/submitter/independent-review
   separation recorded; no new role template, participant/facilitator/consent
   capability, OIDC grant rewrite, location-scoped grant or consumer cutover;
   legacy routes/roles reference.
3. **OD-04 / G2 privacy:** Delphi consent notices, participant acceptance and
   evidence fields, reporting-reader/consent/privacy mapping and public/
   partner/private audience rules remain owner/domain input pending; no private
   pilot data or participant identity exposure is claimed.
4. **OD-04 retention/legal hold:** Global analytics/ClickHouse retention and
   legal-hold policy remain owner-input pending; TTL pruning stays disabled;
   `scripts/check-clickhouse-retention-disposable.py` remains reference; no
   threshold approved.
5. **OD-01 source lineage:** Real source exports/checksums/mappings/dry-run/
   apply/rollback remain owner-gated/private; synthetic Adelphi fixture only.
6. **OD-02 browser:** Explicit batch deferral (19 Dec 2026) leaves signed-in
   Orca gate open (G5); no browser acceptance claim.
7. **OD-08 providers/chain:** No live provider, chain call, credentials,
   network or external effect is approved; governance adapters stay read-first
   and human-approved.
8. **Existing G1/G2/G3 gaps (answered 26 Dec 2026):** G1/G2/G3 mapping-only
   deferral recorded in
   [governance + strategy G1/G2/G3 mapping disposition](governance-strategy-g1-g2-g3-mapping-disposition.md):
   legacy tactical sessions/actions, extension learning, role-assignment
   proposals/definition mutations, strategy plans/investments/portfolio/risk/
   consultation and Delphi flows remain legacy reference/deferred; no port or
   new records/fields/flows/role templates/grants/consent rules.

## Explicit non-claims

- No governance/Delphi/strategy reporting/export/cockpit parity, field/view/
  source-digest mapping, dashboard parity or populated-output parity is claimed
  or approved; G4 explicit deferral recorded 26 Dec 2026 keeps legacy outputs
  reference-only.
- No consumer cutover/migration, legacy screen/route/service/adapter/
  dashboard/script deletion or domain retirement is approved; **G1/G2/G3/G4
  are deferred-owner-decision with mapping/reporting dispositions recorded
  26 Dec 2026; G5 remains open**.
- No new governance/strategy reports, dashboards, public projections, public
  summaries or binary media/CSV/PDF/Zip/JSON artifact generation, URL fetch,
  R2/object write or CID change is approved.
- No ClickHouse TTL pruning, retention/legal-hold threshold or
  reporting-reader/consent/privacy rule is approved.
- No chain write, autonomous execution, private evidence/participant leakage
  or production acceptance is claimed; no live provider is approved (OD-08).
- No real source export/private data, production deployment/acceptance or
  browser acceptance is claimed (OD-01/OD-02).