# Governance + strategy role/scope → ICP capability mapping (docs-only)

**Status:** documentation-only mapping with owner disposition recorded 26 Dec
2026 (G1/G2/G3 mapping-only deferral in
[governance + strategy G1/G2/G3 mapping disposition](governance-strategy-g1-g2-g3-mapping-disposition.md)).
This document maps documented legacy Governance + strategy roles/scopes to
existing ICP capabilities; it does **not** add per-action role templates,
location-scoped grants, participant/facilitator/consent capabilities, new
governance/strategy records, or remove legacy roles/routes. Governance +
strategy remains evidence-collection / owner decision pending; legacy
governance screens, Gateway/Delphi/strategy routes, Delphi participant app,
workflow/analytics/reporting consumers and dashboards remain legacy reference
under the rollback checkpoint until owner cutover. G1/G2/G3 are
deferred-owner-decision; G4 reporting/consumer is deferred-owner-decision
(separate 26 Dec 2026 disposition); G5 signed-in Orca gate remains open under
OD-02.

Source basis: [Governance + strategy retirement](retirement/governance-strategy.md),
[governance core proposal](incremental-scope-governance-core.md),
[strategy + Delphi proposal](incremental-scope-strategy-delphi.md),
[strategy canister](strategy-canister.md),
`services/gateway/operator_auth.py`,
`services/gateway/router.py`,
`services/gateway/governance*.py`,
`services/gateway/delphi*.py`,
`services/workflow_specs/{governance,objective,extension_enrollment}.py`,
`schemas/seeds/109_adelphi_governance_roles.sql`,
`schemas/seeds/110_adelphi_governance_circles.sql`,
`schemas/postgres/437_governance_operator_binding_and_actions.sql`,
`docs/delphi.md`,
`rust/crates/kokonut-policy/src/lib.rs` (`Capability`,
`capabilities_for`), core governance methods in
`rust/canisters/kokonut-core/src/lib.rs`, and
`rust/canisters/kokonut-strategy/src/lib.rs`
(`strategy_registry.rs`, core `upgrade_persistence.rs`).

## ICP capabilities (existing, unchanged)

- **Owner:** `ReadGovernance`, `ManageGovernance`, `ReviewGovernance`, plus
  registry/membership capabilities. **Member:** `ReadGovernance` and
  `ReviewGovernance` only — no `ManageGovernance` (creating/submitting/
  scheduling governance records is owner only).
- Governance and strategy operations check caller membership capabilities;
  strategy canister delegates authorization to core via
  `IntegrationDomain::Strategy` (`integration_authorize`), which rejects
  registered agents and validates the location exists in the organization.
  Existing creator/submitter separation and independent review guards apply
  where source/tests enforce them.
- Core policy has **no location-scoped grant or per-action role-template
  model** unless separately owner-selected. Membership roles are
  organization-wide; governance record `scope_type`/`scope_id` fields and
  route `location_id` values are data/record scope, not per-location grants.
- Governance role definitions and assignments (`governance_role`,
  `Assignment` records) do **not** confer ICP capabilities; capability checks
  use organization owner/member membership only. There is no participant,
  facilitator, consent-custodian, or operator-party-binding capability in
  `Capability`.

## Core operation → capability

### Core governance (`kokonut_core`)

| Core governance operation | Capability | Effective ICP role |
|---|---|---|
| `get_governance_circle`, `list_governance_circles`, `get_governance_role`, `list_governance_roles`, `get_governance_assignment`, `list_governance_assignments`, `get_governance_authority_domain`, `list_governance_authority_domains`, `get_governance_tension`, `list_governance_tensions`, `get_governance_proposal`, `list_governance_proposals`, `list_governance_objections`, `list_governance_reviews`, `list_governance_decisions` | `ReadGovernance` | owner or member |
| `create_governance_circle`, `create_governance_role`, `create_governance_assignment`, `create_governance_authority_domain`, `create_governance_tension`, `submit_governance_tension`, `create_governance_proposal`, `submit_governance_proposal`, `supersede_governance_proposal`, `cancel_governance_proposal` | `ManageGovernance` | owner only |
| `triage_governance_tension`, `activate_governance_assignment`, `start_governance_proposal_review`, `approve_governance_proposal`, `reject_governance_proposal`, `implement_governance_proposal`, `raise_governance_objection`, `resolve_governance_objection`, `withdraw_governance_objection`, `record_governance_review` | `ReviewGovernance` | owner or member, with existing separation/review guards |
| `schedule_workflow_run` and workflow outbox mutations; `list_workflow_schedules`, `list_workflow_outbox` | `ManageGovernance` (owner only) / `ReadGovernance` (owner or member) | covered in [workflows mapping](workflows-providers-role-capability-mapping.md) |

Current Candid has no circle/role approval/activation/suspension/retirement
methods and no tactical/extension-learning/definition-update methods; these
legacy operations map only at authorization class or remain unmapped below.

### Strategy canister (`kokonut_strategy`)

| Core strategy operation | Capability | Effective ICP role |
|---|---|---|
| `strategy_list_studies`, `strategy_list_recommendations`, `strategy_list_minority_reports`, `strategy_list_objectives` | `ReadGovernance` | owner or member |
| `strategy_create_study`, `strategy_open_study`, `strategy_close_study`, `strategy_create_recommendation`, `strategy_submit_recommendation`, `strategy_create_minority_report`, `strategy_submit_minority_report`, `strategy_create_objective`, `strategy_submit_objective`, `strategy_activate_objective`, `strategy_complete_objective` | `ManageGovernance` | owner only |
| `strategy_verify_recommendation`, `strategy_reject_recommendation`, `strategy_rework_recommendation`, `strategy_publish_recommendation`, `strategy_verify_minority_report`, `strategy_publish_minority_report`, `strategy_approve_objective`, `strategy_reject_objective` | `ReviewGovernance` | owner or member, with existing creator/submitter/reviewer separation guards |
| `strategy_configure_core_canister`, `strategy_core_canister`, `strategy_storage_state`, `strategy_list_audit` | controller-only (no membership role) | canister controller |

No facilitator/participant/consent capability exists; study `facilitator_type`
is a study configuration field, not an authorization role.

## Legacy role/scope mapping

"Owner only" means the legacy duty can only be performed by an organization
owner under current ICP capabilities; legacy participants/facilitators/operators
with write duties would require an owner membership (or a future owner-approved
role model) after cutover.

### Legacy Gateway route scopes (location-scoped OIDC operator grants)

| Legacy resource / scopes | Source fact | ICP mapping | Notes / deferred parts |
|---|---|---|---|
| `governance_roles`: `read` | summary/role/circle/proposal reads | `ReadGovernance` (owner or member) | Reads require membership; circle detail route also requires `update` additional scope in legacy policy; review/approval scopes below remain separate capability checks |
| `governance_roles`: `create` | create circles/roles, propose assignment | Authoring → `ManageGovernance` (owner only) | Assignment approval is a separate `ReviewGovernance` step (`activate_governance_assignment`) |
| `governance_roles`: `update` | definition update PATCH | Authorization class `ManageGovernance` (owner only) | No core definition-update Candid method currently; G1/GC3 deferred |
| `governance_roles`: `review`, `approve`, `reject` | assignment review queue/decisions; role/circle approve/reject | `ReviewGovernance` (owner or member) where a core review/decision method exists (`activate_governance_assignment`) | No core circle/role approve/reject methods; legacy lifecycle transitions remain G1/GC3 |
| `governance_roles`: `submit`, `activate`, `suspend`, `retire` | circle/role lifecycle transitions | Submission/authoring class `ManageGovernance` (owner only); activation decision uses `ReviewGovernance` where core `activate_governance_assignment` applies | No core circle/role lifecycle methods; G1/GC3 deferred |
| `governance_tactical`: `read`, `create`, `update`, `start`, `dispose`, `cancel` | tactical items/sessions list/create/update/actions | Read → `ReadGovernance` (owner or member); create/update/action class → `ManageGovernance` (owner only) | Tactical sessions/items/actions records/methods are not implemented in ICP (G1/GC1); no exact method parity claimed |
| `governance_tension`: `read` | tension list/detail | `ReadGovernance` (owner or member) | — |
| `governance_tension`: `create`, `submit` | report/submit tension | `create_governance_tension` / `submit_governance_tension` → `ManageGovernance` (owner only) | Legacy create/submit functions also require operator-party binding (below) |
| `governance_tension`: `triage` | triage action | `triage_governance_tension` → `ReviewGovernance` (owner or member) | — |
| `governance_tension`: `start`, `link`, `link_work_item`, `resolve`, `defer` | remaining tension location actions | No exact core method currently; decision-like actions map only at `ReviewGovernance` authorization class | Tension location actions/fields remain G1/GC4 owner decision; no location authorization model invented |
| `delphi`: `read` | GET studies | `ReadGovernance` (owner or member) (`strategy_list_studies`) | — |
| `delphi`: `draft` | study/item/recommendation draft creation; draft-study reads | Authoring `ManageGovernance` (owner only) (`strategy_create_study`, `strategy_create_recommendation`); draft-study reads `ReadGovernance` (owner or member) | No legacy study item/invite/participant/workspace fields in canister (SD3/G2) |
| `delphi`: `review` | recommendation/minority review reads and decisions | Reads → `ReadGovernance` (owner or member); decisions → `ReviewGovernance` (owner or member) with separation guards | Strategy canister minority report has verify/publish (no reject/rework method); no participant review model |
| `delphi`: `consent_draft`, `consent_review` | consent notice create, queue read, decision | No ICP consent-notice capability or record; **not** mapped to `ReviewGovernance` despite action name | Consent/notice/withdrawal/privacy semantics remain owner/domain input (SD3/G2) |
| `delphi`: `invite`, `invite_revoke` | participant invite list/create/revoke | No ICP participant/invite model or capability | Remains legacy participant identity flow until separately selected (SD3/SD6/G3) |
| `delphi`: `open`, `close` | study lifecycle | `ManageGovernance` (owner only) (`strategy_open_study`, `strategy_close_study`) | — |
| `delphi`: `evaluate_stopping` | stopping evaluation | No ICP stopping-evaluation method; unmapped | SD4/G2 deferred; no stopping formula invented |
| `strategy`: `read` | GET strategy plans | Read gate → `ReadGovernance` (owner or member) authorization class | Legacy strategy plan records have no ICP equivalent; SD1/G2 deferred, no plan/formula parity claimed |
| `extension_learning`: `read`, `create_peer_network`, `update_progress` | extension learning summary/modules/peer network/progress | Read → `ReadGovernance` class; writes → `ManageGovernance` class (owner only) | No ICP extension-learning records/methods (GC2/G1); record mapping deferred |

### Legacy governance role definitions, workflow roles and participant roles

| Legacy role | Source fact | ICP mapping | Notes / deferred parts |
|---|---|---|---|
| Governance seed roles: `stakeholder-steward`, `circle-steward`, `evidence-custodian`, `consent-custodian`, `grievance-owner`, `ecological-proxy-steward`, `market-relationship-owner`, `governance-facilitator`, `governance-recorder`, `ecological-impact-reviewer` | `governance_role` definitions in seeds `109`/`110` (pilot circles) | Domain role records, not membership/capability templates; no automatic capability grant. Any holder still needs organization owner/member membership and the capability required by the operation | ICP has governance role/assignment records but no actor-to-capability binding; facilitator/consent/proxy duties have no special capability |
| `operator_governance_party_binding` / governance identity admin | Schema `437` binds OIDC operator to `party` for tension create/submit | No ICP operator-party binding or party identity model; core authorizes principal membership only | Unmapped legacy identity binding; cutover/identity mapping owner decision GC5/G1 |
| Governance workflow roles `circle participant` / `human reviewer` | `workflow_specs/governance.py`: draft/submit/cancel by participant; approve/activate/implement by human reviewer | Authoring/draft/submit/cancel/supersede → `ManageGovernance` (owner only); review/approval/decision transitions → `ReviewGovernance` (owner or member) with separation guards (e.g. triage, objection, review, assignment activation) | No per-workflow-role capability; legacy tactical/definition mutation lifecycles not implemented (G1/GC1/GC3) |
| Objective workflow roles `reviewer` / `system` | `workflow_specs/objective.py` health-review states and terminal close | Objective approve/reject → `ReviewGovernance` (owner or member) where mapped to strategy objectives; `system` terminal has no capability | Legacy objective health-review state machine is not in strategy canister (SD5/G2); no autonomous close |
| Extension enrollment roles `farmer` / `trainer` / `system` | `workflow_specs/extension_enrollment.py` draft/submit, verify/publish/reject | If mapped later: authoring `ManageGovernance` (owner only), review `ReviewGovernance` (owner or member); `system` no role | Extension learning records/methods absent in ICP (GC2/G1); no record mapping or autonomous publish |
| Delphi participant/facilitator/consent roles: participant app scopes `delphi_participant` (`preview`, `accept`, `withdraw`, `read`, `write`) / `delphi_participant_app` read; study `facilitator_type`; consent notice roles | `services/gateway/router.py` `/api/participation/delphi/*`, `delphi_participant_*` signed exact-location functions, `docs/delphi.md` | No ICP participant, facilitator, consent, invite, or panel-member capability/identity; none mapped | Participant/consent/privacy/token/withdrawal/workspace rights and facilitator/participant capabilities remain owner/domain decision and explicitly deferred (SD3/SD4/SD6/G3) |

## Consumer cutover and rollback boundary

| Consumer | Current dependency | ICP target | Cutover action | Rollback path |
|---|---|---|---|---|
| Legacy Control Plane governance screen (`GovernanceScreen.tsx`, `governanceData.ts`) | Gateway governance routes/PostgreSQL governance tables | Core governance methods and strategy routes | migrate | Retain legacy screen until owner cutover |
| Strategy/Governance Control Plane routes (`StrategyWorkspace.tsx`, `strategyData.ts`, Delphi/Objectives pages) | `kokonut_strategy` canister + core agent | Same ICP routes | retain as reference | Legacy governance screen remains available for comparison |
| Gateway governance/Delphi/strategy routes (`governance*.py`, `delphi_*.py`, `operator_auth.py`) | PostgreSQL tables and OIDC route scopes | Core governance + `kokonut_strategy` methods | migrate | Keep legacy routes/database checkpoint until owner rollback window closes |
| Legacy Delphi service (`services/delphi/*`) and workflow specs (`governance`, `objective`, `extension_enrollment`) | Legacy study lifecycle/items/consultation/panel/minority and worker workflows | `kokonut_strategy` lifecycle and durable workflows | migrate | Retain reference until full strategy/Delphi parity gaps close |
| Governance adapters (`services/governance/*`, read-only Baal/Moloch paths) | External governance read adapters and legacy records | Read-only governance/chain observation records; human-approved flows only | owner decision | Retain adapters; never point legacy Moloch v2 path at Baal contracts |
| Analytics/reporting consumers (`governance_*.py`, `strategy_governance.py`, `cooperative_governance.py`, `governance_cockpit.py`, `services/export/reports/strategy.py`) | PostgreSQL governance/strategy reads and cockpit/report queries | `kokonut_analytics` projections/export manifests | migrate | Preserve legacy analytics reads until G4 closes |
| Directus hooks/dashboards and Metabase dashboards | Directus/PostgreSQL governance/extension views and joins | Core/strategy routes and projections | owner decision | Optional compatibility/reference until reporting parity |
| Candidate tests | PostgreSQL/Gateway/analytics candidate checks | Rust/PocketIC strategy/core tests, frontend tests, synthetic retirement drill | retain as reference | Do not delete until the 30-check mapping PR records disposition |

Rollback proof for this domain remains the disposable synthetic import drill,
core governance replay/decision/upgrade tests, and `strategy_registry.rs`
replay/conflict, independent review, paging, isolation, audit,
revocation/regrant, and upgrade tests. It is not production rollback evidence;
owner backup/restore and rollback window remain cutover prerequisites.

## Open owner questions (historical; G1/G2/G3 mapping-only answered 26 Dec 2026; G4 separately deferred; G5 open)

Owner disposition recorded 26 Dec 2026 in
[governance + strategy G1/G2/G3 mapping disposition](governance-strategy-g1-g2-g3-mapping-disposition.md):
existing role mapping recorded only; legacy roles/routes/consumers remain
legacy reference; no new role templates, participant/facilitator/consent
capabilities, location grants, OIDC rewrite or consumer cutover; G1/G2/G3
deferred-owner-decision; G4 deferred separately; G5 open.

1. **GC5/SD6 roles and cutover:** Confirm how legacy Gateway governance/
   Delphi/strategy/extension-learning route scopes, `governance_role`
   definitions, workflow roles, operator-party bindings, and Delphi
   participant/facilitator/consent roles map to `ReadGovernance`/
   `ManageGovernance`/`ReviewGovernance`. Is any participant/facilitator
   capability, role template, operator-party binding, or location-scoped grant
   in scope or explicitly deferred?
2. **Consumer cutover:** Confirm cutover/rollback actions for Gateway routes,
   legacy governance screen, Delphi service/workflows, governance adapters,
   analytics/reporting, Directus/Metabase, and candidate tests.
3. **G1 governance core scope:** Decide tactical sessions/items/actions,
   extension learning, role-assignment proposals/reviews, circle/role
   definition mutation lifecycles, tension location actions/operator-party
   bindings, and remaining schema fields (GC1–GC4).
4. **G2/SD1–SD5 strategy + Delphi scope:** Decide strategy plans/investments/
   portfolio/risk/consultation, Delphi items/invites/participant workspace/
   consent notices/stopping/diversity/minority-participant flows, and field
   parity; no consent/privacy/stopping formula invented.
5. **G4 reporting and G5 browser acceptance:** Apply OD-04 mapping-only
   disposition to governance/strategy reports/exports/dashboards; supply a
   signed-in Orca browser pass and governance/strategy workflow capture, or
   explicitly accept keeping G5 open.

## Browser boundary

Strategy/Governance frontend tests cover rendered roles/lifecycle and anonymous
strategy route captures exist; `/governance/*` routes and legacy governance
screen have no signed-in Orca capture. The signed-in Orca browser pass and
governance/strategy workflow capture remain open (G5); no browser acceptance is
claimed.

## Non-claims

- Documentation-only mapping; no owner selection, policy approval, or
  incremental-scope expansion is made or implied here.
- No code, schema/migration, Candid/bindings, contract, role-template,
  location-scoped authorization, participant/facilitator/consent capability,
  governance/strategy record, or legacy route/role change.
- No domain retirement, legacy deletion, consumer cutover, data migration,
  production acceptance, public projection, or reporting/export parity is
  claimed.
- No treasury/budget execution, on-chain governance transaction,
  participant privacy/consent policy, stopping/consensus formula, secret/token
  handling, or private pilot data claim is approved by this document.