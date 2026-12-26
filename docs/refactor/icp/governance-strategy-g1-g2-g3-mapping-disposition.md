# Governance + strategy G1/G2/G3 mapping and deferral disposition

**Status:** separate owner-authorized G1/G2/G3 mapping-only deferral recorded 26 Dec 2026 (not part of the OD-04 reporting/export/retention decision);
**docs-only disposition — no new governance/strategy/Delphi record, field,
flow, role template, location grant, code/schema/Candid/Wasm change,
migration, consumer cutover, legacy deletion or domain retirement is
implemented or approved.** Governance + strategy remains evidence-collection /
owner decision pending.

Source basis: [governance + strategy retirement](retirement/governance-strategy.md)
G1/G2/G3, [role capability mapping](governance-strategy-role-capability-mapping.md),
[reporting consumer mapping](reporting-consumer-mapping-governance-strategy.md),
[governance core proposal](incremental-scope-governance-core.md),
[strategy + Delphi proposal](incremental-scope-strategy-delphi.md),
[strategy canister](strategy-canister.md),
`services/gateway/operator_auth.py`, `services/gateway/router.py`,
recorded `services/gateway/governance*.py` and `delphi_*.py`,
`services/delphi/*`, `services/governance/*`,
`services/workflow_specs/{governance,objective,extension_enrollment}.py`,
`schemas/postgres/008`, `041`, `161`, `208`, `235`, `242`–`249`,
`256`–`283`, `437`–`445`, `449`–`452`, `548`, `630`–`642`, `687`–`700`,
`schemas/seeds/109_adelphi_governance_roles.sql`,
`110_adelphi_governance_circles.sql`,
`rust/crates/kokonut-policy/src/lib.rs`, core governance methods in
`rust/canisters/kokonut-core/src/lib.rs`, and `rust/canisters/kokonut-strategy/src/lib.rs`
(`strategy_registry.rs`, core `upgrade_persistence.rs`).

## Owner-selected disposition (26 Dec 2026)

Owner selected **G1/G2/G3 mapping-only deferral** in a separate 26 Dec 2026 authorization (OD-04 remains the separate reporting/export/retention posture for the G4 disposition): legacy
governance tactical/session/action, extension-learning, role-proposal/review,
definition-mutation and schema semantics (G1); legacy strategy plans,
investments, portfolio, risk, consultation and Delphi study items/invites/
participant workspace/consent notices/stopping/minority-participant flows
(G2); and legacy Gateway/role/Delphi participant/facilitator/consent
permissions and consumer cutover (G3) remain **legacy reference / deferred**
under the rollback checkpoint. The existing role/scope mapping in
[role capability mapping](governance-strategy-role-capability-mapping.md) is
recorded as mapping-only: no new per-action role template, participant/
facilitator/consent capability, location-scoped grant, OIDC grant rewrite or
consumer cutover is added. Core governance records/decisions and
`kokonut_strategy` advisory lifecycle remain bounded functional coverage only;
no new flow, field, record or policy is added. G1/G2/G3 are
deferred-owner-decision; G4 reporting/consumer disposition is separately
recorded 26 Dec 2026 in
[governance/strategy reporting/consumer disposition](governance-strategy-reporting-consumer-disposition.md);
G5 signed-in Orca gate remains open under OD-02.

| Surface | Legacy reference (kept for rollback/reference) | ICP state today | Disposition |
|---|---|---|---|
| Governance tactical/session/action, extension learning, role proposals/reviews and definition mutation | `services/gateway/governance*.py`, `services/workflow_specs/{governance,objective,extension_enrollment}.py`, schemas `242`–`249`, `437`–`445`, `687`–`700` and related governance records | Core governance circles, roles, assignments, authority domains, tensions, proposals, objections, reviews and append-only decisions; lifecycle/authorization tests in `upgrade_persistence.rs` | **G1 deferred / legacy reference:** no tactical/session/action, extension-learning, role-proposal/review or definition-mutation record/field/flow added; no new governance semantics or thresholds invented |
| Strategy plans, choices, investments, allocation, portfolio, risk, consultation and communication | Legacy strategy/Delphi schemas `161`, `208`, `235`, `256`–`283`, `449`–`452`, `548`; services/workflow specs and gateway routes | `kokonut_strategy` studies open/close, recommendations lifecycle/review/rework/publish, minority-report lifecycle and objectives submit/approve/activate/complete; core delegation/independent review | **G2 deferred / legacy reference:** no strategy plan/choice/investment/allocation/portfolio/risk/consultation/communication flow or field added; no new advisory policy or consensus/calibration formula invented |
| Delphi study items, invites, participant workspace, consent notices, stopping evaluation and minority-participant flows | `services/delphi/*`, `services/gateway/delphi_*.py`, schemas `161`, `208`, `235`, `256`–`283`, `449`–`452`, `548`, `630`–`642`; legacy participant app | Core `kokonut_strategy` study lifecycle, recommendation review/rework/publish, minority-report lifecycle and objectives; participant consent/privacy mapping remains owner input pending | **G2 deferred / legacy reference:** no new Delphi invite/participant workspace/consent notice/stopping/minority-participant flow, no consent schema/rule or private participant/evidence exposure; no autopublish/chain write |
| Gateway/role/Delphi participant/facilitator/consent permissions and role templates | `services/gateway/operator_auth.py`, `router.py`, `governance*.py`, `delphi_*.py`; `schemas/seeds/109`, `110`; `docs/delphi.md`; role behavior recorded in [role capability mapping](governance-strategy-role-capability-mapping.md) | Owner/member `ReadGovernance`/`ManageGovernance`/`ReviewGovernance` and strategy creator/submitter/independent-review separation; registered agents rejected; no participant/facilitator/consent capability or location-scoped grant model | **G3 deferred / mapping-only:** existing role/scope mapping recorded; no new role template, participant/facilitator/consent capability, location grant, OIDC rewrite or consumer cutover; legacy routes/roles remain reference |
| Screens, routes, workflow specs, read-only adapters and dashboards | `GovernanceScreen.tsx`, `StrategyWorkspace.tsx`, `DelphiRecommendationReviewPage.tsx`, `StrategyObjectivesPage.tsx`, Gateway routes, `services/delphi/*`, `services/governance/*` (read-only Baal/Moloch), Directus/Metabase consumers | Core/strategy routes and rendered tests; read-first governance adapters, human-approved flows only; G4 reporting disposition separately deferred; G5 Orca gate open | **Legacy reference / owner-gated:** no consumer cutover/migration/deletion, chain write, autonomous execution or chain semantics change; retain read-first/human-approved boundary and role/consent open inputs |

Any future G1/G2/G3 selection requires a separate owner-approved PR naming
exact record/field/flow or role/consumer scope, representation/bounds,
lifecycle/review/consent/privacy rules, tests, fixture and rollback path. No
new governance/strategy policy, threshold, role template, grant or chain write
is implied or approved.

## Out of scope / non-claims

- No new governance tactical/session/action, extension-learning, role-proposal/
  review, definition-mutation, strategy plan/investment/portfolio/risk/
  consultation, Delphi invite/participant/consent/stopping/minority-participant
  flow, role template, participant/facilitator/consent capability,
  location-scoped grant, OIDC rewrite or consumer cutover is added or approved.
- No code, schema/migration, Candid/bindings, contract, new core/strategy
  field/method, Wasm change, migration, consumer cutover, legacy deletion or
  domain retirement is implemented; OD-08 remains read-first/no live chain or
  provider effect, OD-04 mapping-docs-only/minimal retention remains the separate
  reporting/export/retention posture, OD-02 Orca gate
  open and OD-01 synthetic-only.
- No private pilot data, participant/operator identity exposure, chain write,
  autonomous execution, reporting/dashboard parity, production acceptance or
  browser acceptance is claimed; core governance/strategy records, owner/member
  gates, creator/submitter/independent-review separation and registered-agent
  denial remain unchanged.
- Governance + strategy remains evidence-collection / owner decision pending;
  G1/G2/G3 deferred-owner-decision, G4 deferred-owner-decision, G5 open; no
  domain retired or legacy deleted.
