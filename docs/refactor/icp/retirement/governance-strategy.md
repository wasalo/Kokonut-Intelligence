# Domain retirement evidence: Governance + strategy

## Status

- Status: evidence-collection
- Owner decision: pending
- Last evidence head: pending

**Owner update (26 Dec 2026, Phase 8 Wave 5 G4/OD-04):** owner selected
**G4 explicit deferral under OD-04** in
[governance/strategy reporting/consumer disposition](../governance-strategy-reporting-consumer-disposition.md):
legacy governance/Delphi/strategy analytics, cockpit queries, reports/exports,
public summaries, Directus/Metabase dashboards and analytics consumers remain
legacy reference under OD-04 minimal batch posture; no reporting/export/
cockpit/projection/dashboard parity, source-digest mapping, telemetry
pipeline, retention/TTL change, chain write or consumer cutover is added; G4
is deferred-owner-decision. G5 signed-in Orca gate remains open under OD-02;
G1/G2/G3 remain open owner-scope items; Governance + strategy remains
evidence-collection / owner decision pending.

## Scope and source lineage

- Domain: Governance + strategy
- Legacy source: governance schemas `schemas/postgres/008_governance.sql`,
  `041_kokonut_commons_governance.sql`, `242_governance_circles_roles.sql`,
  `243_governance_role_authority.sql`, `244_governance_tensions.sql`,
  `246_governance_proposals.sql`, `247_governance_tactical_coordination.sql`,
  `248_governance_circle_links.sql`, `249_governance_cockpit.sql`,
  `437`–`445` governance operator/role/definition/tactical/session mutations,
  `687`–`700` governance lineage/location actions, `321_public_financial_governance.sql`,
  `324_baal_governance.sql`; strategy/Delphi schemas `161_delphi.sql`,
  `170_delphi_threat_resolution.sql`, `177_objective_enhancements.sql`,
  `208_strategy_map.sql`, `235_coordination_strategy.sql`,
  `256`–`283` strategy plans/choices/investments/portfolio/risks/consultation,
  `307_strategy_markup_projection.sql`, `449`–`452`,
  `548`, `630`–`642` location-scoped Delphi/consultation/participant/minority
  flows; seeds `042_*governance*`, `109_adelphi_governance_roles.sql`,
  `110_adelphi_governance_circles.sql`;
  services `services/gateway/governance*.py`, `delphi_*.py`,
  `extension_learning_*.py`, `operator_auth.py`, `services/governance/*`,
  `services/delphi/*`, `services/analytics/{governance_*,strategy_governance,cooperative_governance}.py`,
  `services/workflow_specs/{governance,objective,extension_enrollment}.py`;
  frontend legacy routes `GovernanceScreen.tsx`, `governanceData.ts`, operator
  console governance/Delphi routes; `extensions/kokonut-hooks/src/*`,
  `dashboards/directus/*`, `dashboards/metabase/*`;
  docs `docs/workflow-governance-*.md`, `docs/workflow-objective.md`,
  `docs/delphi.md`, `docs/kokonut-commons-governance.md`,
  `docs/adelphi-role-circle-governance-pilot.md`; candidate tests
  `tests/test_governance*.py`, `tests/test_delphi*.py`,
  `tests/test_strategy_governance.py`, `tests/test_objective_performance.py`,
  `tests/test_kokonut_commons_governance.py`, `tests/test_gateway_governance*.py`,
  `tests/test_gateway_delphi*.py`.
- ICP source: `kokonut_core` stable IDs **32–40** for governance circles,
  roles, assignments, authority domains, tensions, proposals, objections,
  reviews, and append-only proposal decisions with Candid methods
  `create_*`/`list_*`/`get_*`, transitions, proposals/objections/reviews;
  separate `kokonut_strategy` canister (27 methods) for Delphi studies,
  recommendations, minority reports, and strategy objectives with core
  delegation; Control Plane
  `/governance/deliberation`, `/governance/recommendations`,
  `/governance/objectives`, and legacy governance screen; tests
  `rust/canisters/kokonut-strategy/tests/strategy_registry.rs`,
  core governance tests in `upgrade_persistence.rs`, and frontend
  `StrategyWorkspace.test.tsx`, `strategyData.test.ts`,
  `governanceData.test.ts`; docs
  [strategy-canister.md](../strategy-canister.md).
- Source lineage: synthetic fixture only
  (`tests/fixtures/icp-retirement/adelphi/governance-strategy.json`); real
  legacy source version/checksum/row count and field mapping require separate
  owner input.

## Parity matrix

| Property | Status | Evidence | Gap |
|---|---|---|---|
| Core governance fields and lifecycle | partial | Core records cover circles, roles, assignments, authority domains, tensions, proposals, objections, reviews, proposal decisions; lifecycle methods and immutable decision history tested in core tests | G1: legacy tactical sessions/actions, extension learning, role assignment proposals/reviews, definition mutation lifecycles, and legacy schema fields/constraints are not yet mapped field-by-field to core records |
| Strategy and Delphi advisory | partial | `kokonut_strategy` implements study open/close, recommendations lifecycle/review/rework/publish, minority report lifecycle, objectives submit/approve/activate/complete; replay/paging/audit/upgrade/cross-tenant tests in `strategy_registry.rs` | G2: legacy strategy plans/choices/investments/allocation/portfolio/risk/consultation/communication and Delphi study items/invites/participant workspace/consent notices/stopping evaluation/minority participant flows are not fully mapped to canister records |
| Permissions and human gates | partial | Core governance uses owner/member capabilities and separation rules; strategy canister enforces creator/submitter separation, independent review, registered-agent denial, and revocation/regrant replay checks | G3: legacy Gateway route scopes/role templates/Delphi participant/facilitator/consent roles need explicit mapping to ICP capabilities and consumer cutover |
| Evidence and consent | partial | Core governance/strategy records support bounded references/reasons/evidence; strategy tests cover lifecycle and independent review | G2/G3: legacy Delphi consent notices/participant acceptance and evidence fields require explicit owner/domain mapping; no private pilot data claim |
| Replay, idempotency, conflict | covered | Core governance and strategy receipt replay/conflict tests; synthetic import drill covers deterministic dry-run replay and changed-payload replay-key change | — |
| Paging and bounded queries | covered | Core governance list methods and strategy canister list methods have bounded cursor/limit tests | — |
| Audit and cross-tenant denial | covered | Core governance audit/decision paging and strategy audit controller-only reads; cross-tenant/outsider denial paired with positive controls; upgrade persistence tests | — |
| Reporting/export | partial | Core immutable decisions, strategy audit, and bounded list reads; no cross-domain reporting export claim | G4 explicit deferral recorded 26 Dec 2026 in [governance/strategy reporting/consumer disposition](../governance-strategy-reporting-consumer-disposition.md) — legacy governance/Delphi/strategy analytics, cockpit, reports and export consumers remain legacy reference under OD-04; no analytics/export-manifest parity or consumer cutover; G4 deferred-owner-decision |
| Upgrade, recovery, and budget | covered | Core and strategy upgrade persistence tests; strategy artifact 1018.2 KiB, core artifact budget owner-raised 5120 KiB; current manifest-equivalent 4615.9 KiB (4,726,643 bytes; 504.1 KiB headroom; 233 methods); production restore/canary remain owner-gated | — |
| Browser/user workflow | partial | Strategy/Governance frontend tests cover rendered roles/lifecycle; anonymous route captures exist for strategy routes | G5: signed-in Orca browser pass and governance/strategy workflow capture remain open |

## Consumer inventory

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Legacy Control Plane governance screen (`GovernanceScreen.tsx`, `governanceData.ts`) | Gateway governance routes/PostgreSQL governance tables | Core governance methods and strategy routes | migrate | Retain legacy screen until owner cutover |
| Strategy/Governance Control Plane routes (`StrategyWorkspace.tsx`, `strategyData.ts`, `DelphiRecommendationReviewPage.tsx`, `StrategyObjectivesPage.tsx`) | `kokonut_strategy` canister + core agent | Same ICP routes | retain as reference | Legacy governance screen remains available for comparison |
| Gateway governance/Delphi/strategy routes (`services/gateway/governance*.py`, `delphi_*.py`, `operator_auth.py`) | PostgreSQL governance/Delphi/strategy tables and OIDC route scopes | Core governance + `kokonut_strategy` methods | migrate | Keep legacy routes and database checkpoint until owner rollback window closes |
| Legacy Delphi service (`services/delphi/*`) and workflow specs (`services/workflow_specs/{governance,objective,extension_enrollment}.py`) | Legacy study lifecycle/items/consultation/panel/minority and worker workflows | `kokonut_strategy` lifecycle and durable workflows | migrate | Retain reference until full strategy/Delphi parity gaps close |
| Governance adapters (`services/governance/*`, including read-only Baal/Moloch paths) | External governance read adapters and legacy records | Read-only governance/chain observation records; human-approved flows only | owner decision | Retain adapters; never point legacy Moloch v2 path at Baal contracts |
| Analytics/reporting consumers (`services/analytics/governance_*.py`, `strategy_governance.py`, `cooperative_governance.py`, `governance_cockpit.py`, `services/export/reports/strategy.py`) | PostgreSQL governance/strategy reads and cockpit/report queries | `kokonut_analytics` projections/export manifests | migrate | Preserve legacy analytics reads until G4 closes |
| Directus hooks/dashboards (`extensions/kokonut-hooks/src/*`, `dashboards/directus/*`) | Directus governance/extension views and hooks | Core/strategy routes and projections | owner decision | Optional compatibility layer; retain reference |
| Metabase dashboards (`dashboards/metabase/*` governance/strategy SQL) | PostgreSQL governance/strategy joins | `/ops/analytics` projections | owner decision | Retain reference until reporting parity |
| Candidate tests (`tests/test_governance*.py`, `tests/test_delphi*.py`, `tests/test_strategy_governance.py`, `tests/test_objective_performance.py`, `tests/test_gateway_governance*.py`, `tests/test_gateway_delphi*.py`) | PostgreSQL/Gateway/analytics candidate checks | Rust/PocketIC strategy/core tests, frontend strategy/governance tests, synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

## Synthetic Adelphi import evidence

- Fixture path: `tests/fixtures/icp-retirement/adelphi/governance-strategy.json`
- Synthetic source id: `synthetic-adelphi-governance-strategy`
- Synthetic source version: `1`
- Synthetic checksum: `05d4127c0f0592e8ac01e6b945a3b9134efcc1ff592c0aee807d68d4874ef859`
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
and double-rollback refusal using `ImportStore`. Core governance and
`strategy_registry.rs` prove replay/conflict, independent review, paging,
isolation, audit, revocation/regrant, and upgrade persistence. This is not
production rollback evidence; owner backup/restore and rollback window remain
prerequisites for cutover.

## Gap register

| Gap | Blocking | Status | Link or owner decision |
|---|---|---|---|
| G1: Legacy governance tactical/session/action, extension learning, role proposal/review, definition mutation, and schema field semantics not fully mapped to core governance records | yes | open | Pending gap-fix PR and owner/domain scope review |
| G2: Legacy strategy plans/investments/portfolio/risk/consultation and Delphi study items/invites/consent/participant/minority flows not fully mapped to strategy canister | yes | open | Pending gap-fix PRs; no invented governance/strategy semantics |
| G3: Legacy Gateway/role/Delphi participant/facilitator/consent permissions need mapping and consumer cutover | yes | open | Pending consumer cutover mapping |
| G4: Legacy governance/strategy analytics, cockpit, reporting, and export consumers not mapped to ICP reporting/export parity | yes | deferred-owner-decision | G4 explicit deferral recorded 26 Dec 2026 in [governance/strategy reporting/consumer disposition](../governance-strategy-reporting-consumer-disposition.md): legacy analytics/cockpit/reports/exports/public summaries/dashboards/consumers remain legacy reference; no reporting/export/cockpit/projection/dashboard parity, telemetry pipeline or consumer cutover; future selection requires separate owner-approved PR naming exact report/view/query/digest/privacy/retention/fixture/rollback. OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-governance-strategy.md](../reporting-consumer-mapping-governance-strategy.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), and [owner-decision-packet.md](../owner-decision-packet.md) OD-04; G4 is explicitly deferred (no governance/Delphi/strategy report/cockpit/export/dashboard selected); remaining OD-04 open inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and any future selected governance/Delphi/strategy report/cockpit/export/projection/digest mapping remain pending |
| G5: Signed-in Orca browser pass and governance/strategy owner/member workflow capture remain open | yes | open | Owner browser pass / explicit acceptance of gate open; OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02 and [browser-acceptance-runbook.md](../browser-acceptance-runbook.md) |

## Evidence

- Commands: `cargo test --locked -p kokonut-core --test upgrade_persistence`;
  `cargo test --locked -p kokonut_strategy_canister --test strategy_registry`;
  `cargo test --locked -p kokonut-import --test retirement_fixtures`;
  `python3 scripts/check_icp_retirement_evidence.py`;
  `python3 scripts/icp_retirement_fixtures.py --check`; frontend
  `cd apps/frontend && npm test` and typecheck/lint/build.
- G4 reporting/consumer evidence (26 Dec 2026, docs-only): owner explicit
  deferral in
  [governance/strategy reporting/consumer disposition](../governance-strategy-reporting-consumer-disposition.md)
  keeps legacy governance/Delphi/strategy analytics, cockpit, reports/exports,
  public summaries, dashboards and consumers as legacy reference under OD-04;
  no reporting/export/cockpit/projection/dashboard parity, source-digest/
  dashboard mapping, telemetry pipeline, retention/TTL change or consumer
  cutover.
- Artifact budget: owner-raised 5120 KiB; strategy 1018.2 KiB; current
  manifest-equivalent core artifact 4615.9 KiB (4,726,643 bytes; 504.1 KiB
  headroom; 233 core methods) at the #440 docs-only head, unchanged by G4
  disposition PR.
- Browser/role evidence: rendered strategy/governance tests exist; signed-in
  Orca capture is open (G5).
- Candid/bindings reproduction: `python3 scripts/check_icp_contract.py` for
  core/strategy and `npm run generate:icp-bindings` diff gate; no Candid method
  changes in G4 disposition PR.

## Owner decision

Recorded owner scope input (26 Dec 2026, Phase 8 Wave 5 G4/OD-04): explicit
reporting/export/analytics/cockpit/dashboard deferral recorded in
[governance/strategy reporting/consumer disposition](../governance-strategy-reporting-consumer-disposition.md):
legacy analytics/cockpit/reports/exports/public summaries/dashboards/consumers
remain legacy reference under OD-04; no reporting/export/cockpit/projection/
dashboard parity, telemetry pipeline, retention/TTL change or consumer
cutover; G4 deferred-owner-decision.

Recorded batch dispositions (owner decision remains pending; G4 deferred-owner-decision after reporting deferral; G1–G3 remain open owner-scope items; G5 remains open owner browser gate):
- OD-01: OD-01 synthetic-only batch disposition; real exports/checksums/mappings/dry-run/apply/reconciliation/rollback remain owner-gated/private ([owner-decision-packet.md](../owner-decision-packet.md) OD-01).
- OD-02: OD-02 explicit batch deferral 19 Dec 2026; signed-in Orca gate stays open; no browser acceptance claim; human passkey/biometric pass open. See [owner-decision-packet.md](../owner-decision-packet.md) OD-02, [browser-acceptance-runbook.md](../browser-acceptance-runbook.md)).
- OD-04: OD-04 minimal batch posture 19 Dec 2026: mapping docs only; legacy reports/exports/dashboards reference; ClickHouse TTL pruning disabled; metadata-only export manifests; no binary/R2/object writes; no retention/legal-hold threshold approved; no reporting parity/cutover. See [reporting-consumer-mapping-governance-strategy.md](../reporting-consumer-mapping-governance-strategy.md), [reporting-export-retention-disposition.md](../reporting-export-retention-disposition.md), [owner-decision-packet.md](../owner-decision-packet.md) OD-04). G4 is explicitly deferred (no governance/Delphi/strategy report/cockpit/export/dashboard selected); remaining OD-04 open inputs: reporting-reader/consent/privacy mapping, retention/legal-hold policy, and any future selected governance/Delphi/strategy report/cockpit/export/projection/digest mapping remain pending.

<pending: proceed / repeat-evidence / defer / stop — owner only>
