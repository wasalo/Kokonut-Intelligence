# Incremental scope proposal — Strategy + Delphi (G2–G5, advisory portions)

**Status:** proposal for owner decision updated 26 Dec 2026. **Owner selected
G1/G2/G3 mapping-only deferral 26 Dec 2026 in
[governance + strategy G1/G2/G3 mapping disposition](governance-strategy-g1-g2-g3-mapping-disposition.md):
G2 strategy plans/choices/investments/allocation/portfolio/risk/consultation/
communication and Delphi study/item/invite/participant workspace/consent
notice/stopping/minority-participant flows remain legacy reference/deferred;
no new flow/field/consent rule or role template/grant/cutover; G2
deferred-owner-decision.** No strategy-plan, choice, investment, allocation,
portfolio, risk, consultation, communication, Delphi study item, invite,
participant workspace, consent notice, stopping, minority-participant,
capability/role implementation, consumer or reporting mapping is approved by
this document; no code, schema, Candid or deletion change is implemented here,
and the Governance + strategy domain remains evidence-collection / owner
decision pending.** Governance-core records
(circles, roles, assignments, authority domains, tensions, proposals,
objections, reviews, decisions, tactical/extension-learning gaps) are covered
by the companion [governance core proposal](incremental-scope-governance-core.md).

Source basis: [governance + strategy retirement](retirement/governance-strategy.md),
[strategy canister](strategy-canister.md),
`schemas/postgres/161_delphi.sql`, `170_delphi_threat_resolution.sql`,
`177_objective_enhancements.sql`, `208_strategy_map.sql`,
`235_coordination_strategy.sql`, `256_strategy_plans.sql`,
`257_strategy_choices_assumptions.sql`,
`258_strategy_investments_allocation.sql`, `259_strategy_coherence.sql`,
`260_strategy_execution_snapshots.sql`, `261_strategy_governance_reporting.sql`,
`262_strategy_integrity_gates.sql`, `264_strategy_risk_evidence.sql`,
`265_strategy_portfolio_selection.sql`, `266_strategy_control_variance.sql`,
`267_strategy_review_tasks.sql`, `268_competitive_landscape.sql` through
`283_strategy_foresight_frame.sql`, `307_strategy_markup_projection.sql`,
`449_location_scoped_delphi_consultation_read.sql`,
`450_location_scoped_delphi_recommendation_review.sql`,
`451_location_scoped_delphi_recommendation_drafts.sql`,
`452_location_scoped_strategy_plan_read.sql`,
`548_signed_delphi_agent_summary_source.sql`, and the location-scoped Delphi
migrations `630`–`642` under `schemas/postgres/` (including
`630_location_scoped_delphi_study_drafts.sql`,
`634_location_delphi_consent_notice_review.sql`,
`635_location_scoped_delphi_participant_invites.sql`,
`636_location_scoped_delphi_participant_acceptance.sql`,
`637_location_scoped_delphi_participant_workspace.sql`,
`639_location_scoped_delphi_stopping_evaluation.sql`,
`640_location_scoped_delphi_minority_report_review.sql`,
`641_location_delphi_consent_activity_scopes.sql`,
`642_location_scoped_delphi_minority_report_submission.sql`);
`rust/crates/kokonut-governance/src/strategy.rs`,
`rust/canisters/kokonut-strategy/src/lib.rs`,
`rust/canisters/kokonut-strategy/tests/strategy_registry.rs`,
`services/gateway/delphi_*.py`, `services/gateway/strategy_*.py`,
`services/delphi/*`, `docs/refactor/agent-task-attribution-inventory.md`, and
`tests/fixtures/icp-retirement/adelphi/governance-strategy.json`. No
strategy/Delphi-specific crosswalk fixture is present under
`tests/fixtures/icp/`; the retirement fixture is synthetic only.

## Already present in core

- Separate `kokonut_strategy` canister with core-delegated authorization
  (`IntegrationDomain::Strategy`; controller-only
  `configure_integration_canister(Strategy, principal)` and
  `strategy_configure_core_canister`), stable IDs 0–7 (core principal, Delphi
  studies, recommendations, minority reports, strategy objectives, idempotency
  receipts, append-only audit, audit sequence), versioned CBOR records, and
  27 Candid service methods.
- `DelphiStudy` (`study_key`, `location_id: Option<String>`, `title`,
  `description`, `variation` `Classic`/`Policy`/`Argument`/`Disaggregative`/
  `RealTime`/`FastTrack`, `facilitator_type` `Agent`/`Human`/`Hybrid`, status
  `Draft`/`Open`/`Closed`, creator/opened/closed/timestamps) with owner-only
  create, bounded member/owner list, owner-only open/close. Study input
  carries `organization_id`, required `location_id`, `study_key`, title,
  description, variation and facilitator type.
- `DelphiRecommendation` (`study_key`, `recommendation_key`, `title`,
  `summary`, `evidence_refs`, status `Draft`/`Submitted`/`Verified`/`Published`/
  `Rejected`, `created_by`, `submitted_by`, `reviewed_by`, `review_reason`,
  timestamps) with create/list/submit/verify/reject/rework/publish methods.
- `DelphiMinorityReport` (`study_key`, `report_key`, `title`,
  `position_summary`, `rationale`, `evidence_refs`, `implications`, status,
  `created_by`, `submitted_at_ns`, `verified_by`/`verified_at`,
  `verification_notes`, timestamps) with create/list/submit/verify/publish
  methods.
- `StrategyObjective` (`objective_key`, `title`, `description`,
  `owner_role_key`, `evidence_refs`, status `Draft`/`Submitted`/`Approved`/
  `Active`/`Completed`/`Rejected`, `created_by`, `submitted_by`, `approved_by`,
  `reviewed_by`, `review_reason`, timestamps); `ObjectiveRecord` carries
  `organization_id` and `location_id`; submit/approve/reject/activate/complete
  methods with independent approval.
- Authorization: `ReadGovernance` for reads, `ManageGovernance` for
  create/submit/open/close/activate/complete, `ReviewGovernance` for
  verify/reject/rework/publish/approve; creator/submitter separation is
  enforced by the canister; registered agents are rejected by core delegation
  even if a membership row exists; tests cover replay/conflict, paging,
  audit, cross-tenant denial, revocation/regrant and upgrade persistence.
- No strategy-plan, choice/assumption, investment/allocation, portfolio, risk,
  consultation/communication, Delphi item, invite, participant workspace,
  consent notice, stopping evaluation, diversity assessment, calibration or
  threat-forecast records exist in `kokonut_strategy`. Candidate PostgreSQL
  Gateway migrations `630`–`642` implement signed exact-location
  study/item/consent/invite/participant/workspace/stopping/minority flows, and
  [agent task attribution](../agent-task-attribution-inventory.md) records
  that legacy Delphi CLI/direct DB facades fail before shared database access
  while manual panel administration, diversity assessment and calibration
  remain unavailable pending separate scoped contracts.

## Current gap status

| Gap | Status | Current evidence / open part |
|---|---|---|
| G1 — governance-core fields | open, blocking | Tracked in [governance core proposal](incremental-scope-governance-core.md). |
| G2 — strategy and Delphi advisory/field mapping | open, blocking | Strategy canister covers studies, recommendations, minority reports and objectives. Legacy strategy plans/choices/assumptions/investments/allocation/portfolio/risk/consultation/communication and Delphi study items/invites/participant workspace/consent notices/stopping evaluation/minority participant flows are not mapped field-by-field to canister records. |
| G3 — permissions and human gates | open, blocking | Strategy canister uses `ReadGovernance`/`ManageGovernance`/`ReviewGovernance` with creator/submitter separation and registered-agent denial. Legacy Gateway route scopes, role templates, Delphi participant/facilitator/consent roles and location-scoped signed functions need explicit capability mapping/cutover. |
| G4 — reporting/export | open, blocking | Legacy governance/Delphi/strategy analytics, cockpit, reports and exports are not mapped to ICP analytics/export-manifest evidence; OD-04 keeps legacy reports/exports/dashboards as reference and mapping docs only. |
| G5 — browser/user workflow | open, blocking | Frontend strategy tests cover rendered roles/lifecycle and anonymous strategy captures exist; signed-in Orca capture of governance/strategy workflow remains open. |

No strategy or Delphi-specific row is listed in the 30-check
[candidate acceptance check mapping](retirement/candidate-acceptance-check-mapping.md);
the port-needed governance checks listed there concern governance-core
tactical/tension/extension-learning scope. No legacy script is deleted by this
proposal.

## Candidate incremental slices

| Slice | Candidate scope | Source facts / owner confirmation needed | Explicitly out of scope |
|---|---|---|---|
| **SD1 — Strategy plans, choices and assumptions** | Decide whether to map/model legacy `strategy_plan`, `strategy_choice`, `strategy_alternative`, `strategy_tradeoff`, `strategy_assumption`, plan cascades/transitions and strategy-map/markup projections (`256`, `257`, `259`–`262`, `276`–`277`, `307`, `452`) or explicitly defer to legacy reference | Legacy plan fields include scope type/id, name, version, planning horizon, diagnosis/guiding policy/theory of change/uncertainty, approval mode, visibility, status, supersedes/parent plan, creator/approver/timestamps; choices/tradeoffs/assumptions carry rationales, evidence, stakeholder impact, confidence/importance, triggers and thresholds. Core strategy canister has objectives only. Owner must name exact records/fields/bounds, status/approval/visibility semantics, plan cascade rules and whether any formula/threshold is adopted; no semantics invented | Strategy plan formulas/tradeoff scoring invented, automatic strategy execution, treasury/budget execution, plan approval workflow implementation without owner selection |
| **SD2 — Strategy investment, allocation, portfolio, risk, evidence, consultation and communication** | Decide scope/deferral for `strategy_allocation_policy`, `strategy_investment_case`, `strategy_allocation_decision`, portfolio selection/execution, benefits/variance, review tasks, risk/contingencies/adaptation, evidence links, competitive landscape/positioning/advantage/foresight, governance links/reporting and `strategy_consultation` / `strategy_consultation_response` / `strategy_communication` (`258`, `264`–`283`, `235`, `208`, `177`) | Legacy records carry weights/scores/composite scores, budget/capacity limits, selection/deferral/infeasible IDs, benefits/variances, risks/probabilities, competitive/advantage scores, consultation response fields (`respondent_party_id`, `response`, `consent_checked`, status), communications (`audience_type`, `channel`, subject/message, approval/publish timestamps). Core has no matching records. Owner must select any bounded subset/fields or explicit deferral; exact enums, scales, weights, formulas, statuses, consent/privacy rules and approval gates must come from owner, not this proposal | Invented allocation/scoring/formula/weights/thresholds, portfolio optimization/execution, treasury or financial writes, external messaging channels, public strategy projections, binary/document markup storage |
| **SD3 — Delphi study items, invites, participant workspace and consent notices** | Decide mapping to `kokonut_strategy` or deferral for legacy `delphi_item` (item type, label, description, scale/min/max, target refs, forecast question link), `delphi_panel_member` (participant reference, display token, anonymity, expert weight/role/stakeholder group), `delphi_consent_notice` (version, notice text/digest, status, collection scopes, submit/review/decision receipts), `delphi_participant_invite` (notice version/digest, token digest, status, expiry, revocation, acceptance), participant session/consent event/acceptance/withdrawal/contribution request/workspace and invite inventory (`161`, `630`–`638`, `641`, `642`) | Only studies, recommendations, minority reports and objectives exist in `kokonut_strategy`. Candidate PostgreSQL Gateway flows implement signed exact-location study/item/consent/invite/participant/acceptance/withdrawal/workspace/contribution functions and append-only receipts. Owner must confirm exact records/fields/bounds, notice version/consent/withdrawal semantics, token handling (no plaintext tokens), pseudonymity/anonymity and privacy rules, location/organization scope, role/permission mapping and human review gates; no consent policy or PII semantics invented | Plaintext invite/session tokens, private pilot data, arbitrary participant metadata/evidence, public participant listings, email/messaging dispatch, participant-led panel administration unless separately selected |
| **SD4 — Delphi stopping, diversity, minority-participant, calibration and threat flows** | Decide scope/deferral for `delphi_stopping_evaluation` (consensus/participation/stability/duration/completion flags, normalized IQR, median shift, outcome/detail), `delphi_diversity_target`/`delphi_diversity_assessment`, `delphi_consensus`/history, `delphi_expert_calibration`, threat forecast question/forecast/resolution/score tables, participant minority-report submission/review (`170`, `640`, `642`) and remaining minority report fields | These are candidate PostgreSQL/Delphi legacy flows, not canister records. Owner must decide whether stopping/diversity/consensus/calibration/forecast/minority-participant models are in scope or explicitly deferred, and if selected name exact fields, formulas/thresholds/algorithms, privacy/consent constraints and human gates. Manual panel administration, diversity assessment and calibration are currently unavailable pending scoped contracts | Invented stopping thresholds, consensus/median/IQR/Brier/calibration formulas, automated consensus or publication, threat-forecast scoring, private participant data exposure |
| **SD5 — Recommendation, minority-report and objective field parity** | Map legacy `delphi_recommendation` (`summary`, `recommendation_text`, status, creator/approver/approved_at), `delphi_minority_report` (`item_id`, title, position/rationale/evidence/implications, creator/participant ref, submitted/verified fields, status) and objective enhancements (`objective_kpi`, `objective_review`, plan/review status) to existing canister records or name exact additions | Canister records use bounded fields/statuses (`AdvisoryStatus` Draft/Submitted/Verified/Published/Rejected; study Recommendation has title/summary/evidence_refs; Minority report has title/position_summary/rationale/evidence_refs/implications; Objective has status Draft..Completed/Rejected). Owner must confirm exact legacy-status mapping, whether `item_id`/KPI/review/plan links need new bounded fields or are deferred, bounds for text/evidence lists (including 4096-byte style limits only if owner confirms), and independent review gates | New lifecycle statuses invented without mapping, report/export generation, automatic publication/execution, binary media or private pilot data |
| **SD6 — Roles, consumers, reporting and browser boundary** | Record a mapping/disposition document for legacy Gateway/Delphi/strategy route scopes, facilitator/participant/consent roles, operator scopes and location-scoped functions to core/strategy capabilities; map legacy analytics/report consumers (`services/analytics/governance_*.py`, `strategy_governance.py`, `cooperative_governance.py`, `governance_cockpit.py`, `services/export/reports/strategy.py`, Directus/Metabase views) under OD-04; owner supplies signed-in Orca strategy/Delphi browser capture or accepts keeping G5 open | Core capabilities are organization membership-level with strategy creator/submitter separation and registered-agent denial; no participant/facilitator role model exists. OD-04 keeps reports/exports/dashboards reference and mapping docs only. Owner must confirm exact role/capability mapping, whether participant/facilitator capabilities or location-scoped grants are added or deferred, consumer cutover/rollback status, reporting disposition and browser acceptance | OIDC/grant rewrites, new capabilities/role templates, legacy service/route deletion, reporting parity/dashboards/exports, browser acceptance claim |

## Proposed first implementation slice (owner selection required)

Candidate smallest next step for owner consideration, not selected: **SD6
mapping/consumer/browser disposition** plus explicit owner scope/deferral
decisions for **SD3/SD4** (participant consent/privacy and stopping/minority
semantics) and **SD2** investment/portfolio/risk breadth. Any `kokonut_strategy`
stable-state/Candid change (SD1/SD3/SD4/SD5) should be a separate focused PR
only after the owner names exact records, fields, bounds, statuses and
privacy/human-gate rules. No slice is selected here.

## Questions for owner

1. **SD1 strategy plans/choices:** Which strategy plan, choice/alternative/
   tradeoff/assumption and markup/map tables are in ICP scope or explicitly
   deferred/reference? For any selected record, confirm exact fields, bounded
   types/list limits, status/approval/visibility vocabularies, plan cascade and
   supersession semantics, and whether any scores/weights/thresholds exist at
   all (no invented values).
2. **SD2 investments/allocation/portfolio/risk/consultation:** Are any
   investment case, allocation policy/decision, portfolio selection/execution,
   risk/contingency, evidence/landscape/positioning/advantage/foresight or
   consultation/communication records in scope, or all deferred? If selected,
   name exact records/fields/bounds, formulas/scales only if owner-defined,
   approval/consent/privacy gates, statuses and audience/channel disposition;
   confirm no treasury execution or external messaging.
3. **SD3 Delphi items/consent/invites/workspace:** Should study items, consent
   notices, invites, participant sessions/consent events/withdrawal/workspace
   and contributions map into `kokonut_strategy` or remain deferred? Name exact
   fields/bounds, notice version/digest/collection-scope semantics, token
   storage/expiry/revocation (never plaintext), anonymity/pseudonymity and
   privacy rules, exact location/organization scope, role mapping and human
   review gates.
4. **SD4 stopping/diversity/minority-participant/calibration/threat:** Which of
   these flows are selected vs explicitly deferred? If selected, provide exact
   fields, algorithms/formulas/thresholds (owner-defined; not invented here),
   consent/privacy constraints, participant submission/review boundaries and
   whether manual panel administration/diversity assessment/calibration remain
   unavailable. Confirm minority-participant flow mapping and review gates.
5. **SD5 recommendation/minority/objective parity:** Name exact legacy fields
   (recommendation text/summary/evidence, approver/timestamps, item reference,
   minority evidence/implications/verification notes, objective KPI/review/plan
   links) that should be added or mapped, and confirm legacy-to-canister status
   mapping and text/evidence bounds. Are any new statuses needed, or do the
   existing closed canister enums stand?
6. **SD6 roles/consumers/reporting/browser:** Confirm exact mapping of legacy
   Gateway/Delphi/strategy scopes and facilitator/participant/consent roles to
   `ReadGovernance`/`ManageGovernance`/`ReviewGovernance`, whether any
   participant/facilitator capability, role template or location-scoped grant
   is in scope or deferred, which consumers cut over vs remain legacy
   reference with rollback, whether reporting stays OD-04 legacy reference, and
   whether a signed-in Orca browser pass is supplied or G5 stays open.

## Acceptance gates for any approved slice

- One focused PR per concern; any `kokonut_strategy` stable-state/Candid change
  gets its own PR with typed Candid/bindings diff gate, append-only stable IDs,
  record-version/upgrade-persistence tests and manifest budget evidence within
  4096 KiB (current strategy artifact is recorded at 1018.2 KiB in domain
  evidence; refresh at merged head).
- Preserve core delegation point-in-time authorization, creator/submitter
  separation, independent review, replay/conflict, bounded paging, audit,
  cross-tenant denial, revocation/regrant behavior and registered-agent denial;
  do not claim cross-canister atomicity.
- No invented strategy/Delphi fields, statuses, weights, thresholds, formulas,
  consent/privacy rules, participant identity semantics, plaintext tokens,
  private pilot data, external model/provider/chain/treasury effect or binary
  media; exact owner-confirmed bounds and mappings only.
- Update retirement gap statuses/evidence and synthetic fixtures only in the
  evidence PR; do not mark the domain retired or delete legacy code/scripts.

## Non-claims

No strategy plan, choice, investment, allocation, portfolio, risk, consultation,
communication, Delphi item, invite, participant workspace, consent notice,
stopping, diversity, calibration, minority-participant, role/capability,
consumer cutover, reporting parity, browser acceptance, domain retirement,
legacy deletion, cutover or production acceptance is claimed or approved by
this proposal. No owner selection is made or implied, and no code, schema or
Candid change is implemented by it.