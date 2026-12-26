# Incremental scope proposal — Governance core (G1, G3–G5)

**Status:** proposal for owner decision updated 26 Dec 2026. **Owner selected
G1/G2/G3 mapping-only deferral 26 Dec 2026 in
[governance + strategy G1/G2/G3 mapping disposition](governance-strategy-g1-g2-g3-mapping-disposition.md):
G1 governance tactical/session/extension-learning/role-proposal/definition
mutation and G3 roles/consumer mapping remain legacy reference/deferred;
existing role mapping recorded only; no new records/fields/flows/role
templates/grants/OIDC rewrite or consumer cutover; G1/G3 deferred-owner-
decision.** No tactical/session/action record, extension-learning record,
role-proposal/review, definition-mutation record, tension location field/
action, capability/role mapping implementation, consumer cutover or reporting
mapping is approved by this document; no code, schema, Candid or deletion
change is implemented here, and the Governance + strategy domain remains
evidence-collection / owner decision pending.** Strategy plans and
Delphi advisory gaps (retirement G2/deliberation parts) are covered separately
by the companion [strategy + Delphi proposal](incremental-scope-strategy-delphi.md).

Source basis: [governance + strategy retirement](retirement/governance-strategy.md),
`schemas/postgres/242_governance_circles_roles.sql`,
`243_governance_role_authority.sql`, `244_governance_tensions.sql`,
`246_governance_proposals.sql`, `247_governance_tactical_coordination.sql`,
`248_governance_circle_links.sql`, `249_governance_cockpit.sql`,
`437`–`445` governance operator/role/definition/tactical/session mutations,
`687`–`688` lineage/created-at hardening, `700_governance_tension_location_actions.sql`,
`145_extension.sql`, `701_location_scoped_extension_learning_writes.sql`,
`rust/crates/kokonut-governance/src/model.rs`,
`rust/canisters/kokonut-core/src/lib.rs`,
`services/gateway/governance*.py`,
`services/gateway/extension_learning_*.py`,
`rust/canisters/kokonut-core/tests/upgrade_persistence.rs`,
`tests/fixtures/icp-retirement/adelphi/governance-strategy.json`, and
[candidate acceptance check mapping](retirement/candidate-acceptance-check-mapping.md).
No dedicated governance crosswalk fixture is present under `tests/fixtures/icp/`;
the retirement fixture is synthetic only.

## Already present in core

- Governance records in `kokonut-governance`: `Circle`, `Role`, `Assignment`,
  `AuthorityDomain`, `Tension`, `Proposal`, `ProposalObjection`,
  `ProposalReview`, and append-only `ProposalDecision`.
- `Circle`: `circle_key`, `name`, `purpose`, `description`,
  `parent_circle_key`, `scope_type` (`Network`, `Organization`, `Location`,
  `Farm`, `Cooperative`, `ValueStream`, `Initiative`, `Decision`), `scope_id`,
  status (`Draft`, `Submitted`, `Active`, `Suspended`, `Retired`, `Rejected`),
  creator/timestamps/retirement timestamp.
- `Role`: `role_key`, `name`, `purpose`, `circle_key`, status (`Draft`,
  `Submitted`, `Approved`, `Active`, `Suspended`, `Retired`, `Rejected`),
  effective windows, creator/timestamps.
- `Assignment`: `assignment_key`, `role_key`, `principal`,
  `assignment_type` (`Primary`, `Delegate`, `Representative`, `Interim`),
  status (`Proposed`, `Active`, `Suspended`, `Ended`, `Rejected`),
  `assigned_by`, `approved_by`, `mandate`, `recusal_status` (`Clear`,
  `Declared`, `Recused`), effective windows and timestamps.
- `AuthorityDomain`: `domain_key`, `role_key`, `domain_type` (string),
  `authority_level` (`Observe`, `Recommend`, `Decide`, `Execute`),
  `requires_human_approval`, status (`Draft`, `Active`, `Retired`).
- `Tension`: `tension_key`, `title`, `description`, `tension_type`
  (`Operational`, `Governance`, `Technical`, `Interpersonal`, `Resource`,
  `Other`), bounded `severity`/`urgency` 1–5, status (`Draft`, `Submitted`,
  `Triaged`, `InProgress`, `Resolved`, `Closed`, `Deferred`, `Rejected`),
  optional owner principal/role, `links` (`TensionLink` kinds `Circle`, `Role`,
  `Assignment`, `AuthorityDomain`, `Tension`, `Other`), `deferred_until_ns`,
  `resolution_summary`, creator/timestamps. Tension input has no location
  field.
- `Proposal`: key/title/description/type (`Process`, `Structure`, `Policy`,
  `Role`, `Technical`, `Resource`, `Other`), status (`Draft`, `Submitted`,
  `InReview`, `Approved`, `Implemented`, `Rejected`, `Superseded`,
  `Cancelled`), proposer, optional circle/role/source-tension keys,
  `required_reviews`, approver, implementation summary/reference, timestamps.
  `ProposalObjection` has closed objection/status/type/reason/evidence/
  resolution fields; `ProposalReview` has closed review type/status/reason/
  evidence; `ProposalDecision` is append-only with decision types `Created`,
  `Submitted`, `ReviewStarted`, `Approved`, `Rejected`, `Implemented`,
  `Superseded`, `Cancelled`, `ObjectionRaised`, `ObjectionResolved`,
  `ObjectionWithdrawn`, `ReviewRecorded`.
- Core methods include `create_/get_/list_` for circles, roles, assignments,
  authority domains, tensions and proposals; tension submit; proposal review
  start/record, approve/reject/implement/supersede/cancel; objection
  create/resolve/withdraw; decision/objection/review listing. Capabilities:
  `ManageGovernance` for creating/editing/submitting/implementing governance
  records, `ReviewGovernance` for triage/approval/rejection/reviews,
  `ReadGovernance` for reads; owner holds all three and member holds
  `ReadGovernance` + `ReviewGovernance`. Separation-of-duties guards are
  enforced by governance transitions. Tests in `upgrade_persistence.rs` cover
  governance lifecycle, append-only decisions, replay/conflict, paging, audit,
  cross-tenant denial and upgrade persistence.

## Current gap status (governance portions)

| Gap | Status | Current evidence / open part |
|---|---|---|
| G1 — governance fields and lifecycle | open, blocking | Core covers circles/roles/assignments/authority domains/tensions/proposals/objections/reviews/decisions. Legacy tactical sessions/items/action events, extension learning, role assignment proposals/reviews, definition lifecycle/mutation events and broader legacy schema fields/constraints are not mapped field-by-field. |
| G2 — strategy/Delphi advisory | open, blocking (companion) | Tracked in [strategy + Delphi proposal](incremental-scope-strategy-delphi.md). |
| G3 — permissions and human gates | open, blocking | Core governance uses owner/member capabilities and transition separation rules. Legacy Gateway route scopes, role templates, operator-party bindings (`437`), extension-learning write authorization (`701`) and related consumer roles need explicit capability mapping/cutover. Core policy has no per-location role-grant model. |
| G4 — reporting/export | open, blocking | Legacy governance/Delphi/strategy analytics, cockpit, reports and exports are not mapped to ICP analytics/export-manifest evidence. OD-04 keeps legacy reports/exports/dashboards as reference and mapping docs only. |
| G5 — browser/user workflow | open, blocking | Frontend governance/strategy tests cover rendered roles/lifecycle and anonymous captures exist; signed-in Orca governance workflow capture remains open. |

Relevant candidate-check facts from the [candidate acceptance check mapping](retirement/candidate-acceptance-check-mapping.md):
`check-governance-proposal-lineage-created-at-disposable.py` and
`check-governance-tension-created-at-disposable.py` are `mapped-existing`;
`check-governance-tension-location-actions-disposable.py` and
`check-extension-learning-writes-disposable.py` are `port-needed` and blocked
pending owner scope/schema/authorization decisions. No legacy script is
deleted by this proposal.

## Candidate incremental slices

| Slice | Candidate scope | Source facts / owner confirmation needed | Explicitly out of scope |
|---|---|---|---|
| **GC1 — Tactical sessions and actions** | Decide whether to model legacy tactical coordination in ICP or explicitly defer. Legacy `governance_tactical_session` (`circle_id`, `session_type`, `title`, `scheduled_at`, facilitator/recorder role refs, `status`, `agenda_scope`, `notes`, `outcome_summary`, creator/timestamps) and `governance_tactical_item` (`session_id`, `tension_id`, `work_item_id`, `decision_id`, proposer/owner role/party refs, `requested_next_action`, `priority`, `due_at`, `status`, `disposition_type`, `disposition_summary`, `disposed_by_party_id`, `disposed_at`, timestamps), plus append-only event tables/functions in `441`/`444`/`445` | Core has no tactical session/item/action records. Owner must confirm scope/deferral, exact bounded fields, status/disposition vocabularies, actor/role/party references mapped to core `Role`/`Assignment`/`Principal`, priority/date bounds, human gates and location/organization scope; no semantics inferred from legacy strings | New tactical schema/lifecycle invented by this document, work-item/decision domain integration, external calendar/workflow effects |
| **GC2 — Extension learning** | Decide scope/deferral for legacy extension/learning records: `extension_module`, `learning_progress`, `peer_network`, `peer_network_member`, `content_delivery`, `extension_advisory`, `skill_assessment` (`145_extension.sql`) and signed location-scoped write functions/receipts (`701`: `create_extension_peer_network`, `update_extension_learning_progress`) | Core has no extension-learning record. Candidate check `check-extension-learning-writes-disposable.py` is `port-needed` and needs an owner-scoped extension-learning model or explicit deferral. Owner must name any selected records/fields, bounded types, location workflow, roles/authorization, lifecycle and privacy rules, or record explicit deferral | New extension schema/worker/profile automation, media/content delivery pipeline, field-collector/training integration, invented learning scores/progress semantics |
| **GC3 — Role assignment proposals/reviews and definition mutations** | Decide mapping or explicit deferral for legacy role-assignment request/proposal/decision flows (`438`–`440`: `governance_role_assignment_request`, `governance_role_assignment_decision`, role assignment proposal/review functions) and definition lifecycle/mutation flows (`442`–`443`: `governance_definition_action_event`, `governance_definition_mutation_event`, circle/role transition/mutation functions) | Core `Assignment` already has `Proposed`/`Active`/`Suspended`/`Ended`/`Rejected`, `approved_by`, mandate, recusal and effective windows; core `Circle`/`Role` carry current fields/status/timestamps but no dedicated proposal/review or definition-mutation event records mapped to legacy flows. Owner must confirm whether existing statuses/approver fields suffice or bounded proposal/review/mutation records are added; exact transitions, separation-of-duties/approval gates, actor fields, reasons/evidence bounds and location scope | Automatic migration of legacy rows, new governance approval math/quorum rules invented, rewrite of legacy functions/tables |
| **GC4 — Tension location actions and field parity** | Decide whether core tensions need a location field and location-specific action authorization (or explicit deferral) and map remaining legacy tension fields/links/events: `circle_id`, `scope_type`/`scope_id`, reported/affected party or interest refs, `owner_role_id`, `owner_party_id`, work-item/decision/grievance refs, `review_due_at`, evidence, metadata disposition, `governance_tension_link` extra fields and `governance_tension_event` actor/from/to/action/note; `700` location action function | Core `Tension` has no location field; candidate check `check-governance-tension-location-actions-disposable.py` is `port-needed` because location-specific tension actions need a domain schema/authorization decision. Owner must name exact fields/bounds, status/event semantics, cross-domain reference mapping, human gates and whether location scope is added or deferred; no location semantics invented | New location authorization model or cross-domain work-item/decision/grievance schema invented without owner selection |
| **GC5 — Governance role/capability and consumer mapping document** | Record a mapping/disposition document for legacy Gateway governance route scopes/OIDC grants/role templates/operator-party bindings (`437`, `operator_auth.py`, `governance*.py`) to existing core `ReadGovernance`/`ManageGovernance`/`ReviewGovernance`; document each consumer's cutover/rollback/retained-reference status | Core capabilities are organization membership-level; legacy governance route scopes and role templates are broader and may encode per-action/operator roles. Owner must confirm exact scope mapping, whether any new role template/location-scoped grant/capability is in scope or deferred, and which Gateway routes/screens/adapters cut over vs remain reference | OIDC/grant rewrites, new capability/role templates, removal of legacy routes/screens, approval workflow implementation |
| **GC6 — Reporting and browser boundary** | Map legacy governance analytics/cockpit/report/export consumers (`services/analytics/governance_*.py`, `strategy_governance.py`, `cooperative_governance.py`, `governance_cockpit.py`, `services/export/reports/strategy.py`, Directus/Metabase governance views) against OD-04 disposition; owner supplies signed-in Orca browser pass or explicitly accepts keeping G5 open | OD-04 records mapping docs only, legacy reports/exports/dashboards remain reference, no reporting parity/TTL/binary media/R2 change. Frontend governance/strategy tests and anonymous captures exist; signed-in governance workflow capture is missing | New governance reports/dashboards/projections, reporting parity, binary artifacts, browser acceptance claim |

## Proposed first implementation slice (owner selection required)

Candidate smallest next step for owner consideration, not selected: **GC5
mapping document** plus explicit owner scope/deferral decisions for **GC2** and
**GC4**, and a **GC6** reporting/browser boundary record. Any core storage or
Candid change (GC1/GC3/GC4 or a later extension-learning model) should follow
only after the owner names exact records, fields, bounded types, transition
semantics, roles/authorization and location scope in a focused PR. No slice is
selected here.

## Questions for owner

1. **GC1 tactical scope:** Are tactical sessions/items/actions in ICP scope or
   explicitly deferred? If selected, name exact fields, bounds, status and
   disposition vocabularies, actor/role/party reference mapping, priority and
   date semantics, append-only event/human-gate rules, and location scope.
   Which legacy action/session/content mutation semantics must be preserved?
2. **GC2 extension learning:** Is extension learning in ICP scope or deferred?
   If in scope, which `145`/`701` tables, fields, receipts and write functions
   are selected, what bounded model/lifecycle/privacy/roles/location workflow
   applies, and what assertion would replace the port-needed candidate check?
   If deferred, confirm the domain evidence records an explicit deferral and
   keeps the check reference-only.
3. **GC3 proposals/definitions:** Should role-assignment request/review and
   circle/role lifecycle/mutation flows map onto existing `Assignment` status/
   approval fields and `Circle`/`Role` fields, or require new bounded
   proposal/review/mutation records? Name exact transitions, approval/separation
   gates, actor/reason/evidence fields and bounds, and location/organization
   scope (or confirm deferral).
4. **GC4 tensions/location:** Should core tensions gain a location field and
   location-specific action authorization, or is that explicitly deferred?
   Which legacy tension fields/links/events/cross-domain references are in
   scope, what bounds/statuses/events apply, and how does
   `check-governance-tension-location-actions-disposable.py` become satisfiable
   (or explicitly candidate-only)?
5. **GC5/GC6 roles, consumers, reporting and browser:** Confirm how legacy
   governance route scopes/role templates/operator bindings map to
   `ReadGovernance`/`ManageGovernance`/`ReviewGovernance`, whether any new
   role template/capability/location grant is in scope or deferred, and which
   consumers cut over vs remain legacy reference with rollback. Confirm
   reporting remains OD-04 legacy reference unless a bounded projection is
   selected, and provide a signed-in Orca governance workflow pass or accept
   G5 staying open.

## Acceptance gates for any approved slice

- One focused PR per concern; storage-layout/Candid changes get their own
  migration, typed Candid/bindings diff gate, upgrade-persistence tests and
  budget evidence within 4096 KiB.
- Preserve append-only decision/event history, immutable governance decisions,
  separation-of-duties/self-review guards, capability checks, replay/conflict,
  bounded paging, audit, cross-tenant denial and no arbitrary metadata/JSON
  blobs; exact bounds and status vocabularies require owner confirmation.
- No invented quorum/approval/tactical/extension/definition-mutation/location
  semantics, no new capability/role template without owner selection, no live
  external adapter/chain write, and no legacy code/script deletion or domain
  retirement.
- Update governance gap statuses/evidence and any mapping fixture only with
  the evidence PR; keep legacy routes, tables, scripts and rollback paths
  available until a separate owner cutover decision.

## Non-claims

No governance field, tactical/session/action, extension-learning, role
proposal/review, definition mutation, tension location action, capability/role
mapping, reporting parity, browser acceptance, domain retirement, legacy
deletion, cutover or production acceptance is claimed or approved by this
proposal. No owner selection is made or implied, and no code, schema or Candid
change is implemented by it.