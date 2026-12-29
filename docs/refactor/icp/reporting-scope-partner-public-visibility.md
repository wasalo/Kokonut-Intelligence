# Reporting scope packet — Partner/Public summary visibility (Phase 9)

**Status:** owner-confirmed bounded reporting scope packet (28 Dec 2026).
Implementation is split into focused PRs under the repository
storage-layout/authorization separation rule: the Private/Partner summary
visibility storage-layout slice (validated input fields, Public rejection and
backward-compatible receipt decoding) is implemented
([evidence](partner-public-summary-visibility-reporting.md)); Public summary
visibility enablement and the owner-only summary retraction mutation/UI remain
pending separate authorization PRs (not claimed implemented here).
Under the Phase 9 reporting authorization (26 Dec 2026), metadata-only
reporting implementation is authorized after an exact scope packet per
concern is confirmed. Retention/TTL/legal-hold thresholds, binary media,
R2/object writes, URL fetching, live exports, production monitoring, reporting
parity and cutover remain owner-gated.

**Owner confirmation (28 Dec 2026):** all six checkboxes in section 6 were
confirmed as proposed: shared visibility metadata on all seven summary kinds
with validated `visibility`/`public_summary`/`public_consent` inputs;
Partner as a metadata-only label using existing `ReadGovernance` owner/member
reads; Public requiring explicit `public_consent` + non-empty operator-authored
`public_summary` and reusing the unchanged Published + Public + consent +
summary allowlist; adding owner-only summary-only `analytics_retract_projection`
(analytics 27 → 28 methods; core 264 unchanged) for Published → Rejected
withdrawal with required reason/audit/replay/conflict; Candid/meta/generated TS
bindings, owner-only frontend retract control, tests and rollback constraints;
and the stated non-claims.

This packet selects Partner/Public visibility options for the existing seven
summary projection kinds implemented under the six reporting slices. It does
not select any legacy report/view/dashboard mapping, formula, aggregation,
rounding, retention rule, binary/R2/export artifact, signed-in browser
acceptance, production acceptance, legacy deletion or domain retirement.

## 1. Proposed scope

Apply a shared visibility policy to all seven existing summary projection
kinds created by their dedicated owner-only methods:

- `TrueCostStatementSummary` (`analytics_create_true_cost_statement_summary`);
- `VerifiedMetricValuesSummary` (`analytics_create_metric_values_summary`);
- `HarvestLossSummary` (`analytics_create_harvest_loss_summary`);
- `TraceabilityBatchCertificateSummary` (`analytics_create_traceability_summary`);
- `FormsCapitalSummary` (`analytics_create_forms_capital_summary`);
- `WorkflowOutboxSummary` (`analytics_create_workflow_outbox_summary`);
- `ProviderOperationsSummary` (`analytics_create_provider_operations_summary`).

No other projection kind or generic `analytics_create_projection` behavior is
changed by this slice. Existing source scope filters, bounded 512-entry scans,
malformed-record fail-closed rules, canonical payload/source digest contents,
deterministic scope keys, ownership/organization/location scope, replay/
conflict/duplicate rules, snapshots (`report_digest = payload_digest`) and
metadata-only `Json`/`record_count = 1` exports remain unchanged. Visibility
and public-summary metadata are not part of the canonical payload/source
digests or the report/export digest values.

## 2. Proposed creation inputs and validation

Each of the seven dedicated summary input structs (`TrueCostStatementSummaryInput`,
`MetricValuesSummaryInput`, `HarvestLossSummaryInput`, `TraceabilitySummaryInput`,
`FormsCapitalSummaryInput`, `WorkflowOutboxSummaryInput`,
`ProviderOperationsSummaryInput`) gains these fields:

- `visibility: ProjectionVisibility` — existing enum value `Private`,
  `Partner` or `Public`;
- `public_summary: Option<String>`;
- `public_consent: bool`.

A shared analytics validation rule (reused by all seven create methods before
authorization/source await) enforces:

- **`Private` (unchanged first-slice default):** `public_consent` must be
  `false` and `public_summary` must be `None`.
- **`Partner`:** `public_consent` must be `false` and `public_summary` must be
  `None`. Partner visibility is an audience metadata label only for this
  slice: private/partner reads remain the existing `ReadGovernance`
  owner/member reads (`analytics_get_projection`, location/org-scoped
  `analytics_list_projections` and core-delegated authorization). No partner
  reader role, partner principal identity, partner query, consent resolver or
  public-allowlist entry is added; the public query must return `None` for
  Partner projections.
- **`Public`:** requires `public_consent == true` and a non-empty
  `public_summary` after trimming; the trimmed summary is persisted, bounded by
  the existing 4096-byte `Projection::new` summary bound. Missing/empty
  consent or summary is `InvalidInput` before any source call. The public
  summary is operator-authored only; it is not derived automatically from
  source entries and must not contain raw rows, private evidence, credentials
  or personal data. No automated redaction/consent-resolver/schema rule is
  added in this slice; the existing independent review/publication gates and
  owner/human responsibility for the supplied summary remain, and
  OD-04/AR2 consent/privacy/reader mapping remains owner input PENDING.
- Any mismatched combination (`public_consent=true` with Private/Partner,
  `public_summary` supplied with Private/Partner, or Public without consent/
  summary) is rejected before authorization/write and is not silently
  normalized. Existing `Projection::new` and publication gates remain in force
  (Public publication still requires Published + Public + `public_consent` +
  non-empty `public_summary`; creator/reviewer separation and `ReviewGovernance`
  remain unchanged).

## 3. Proposed projection, key and public-allowlist contract

- **Projection key:** unchanged deterministic per-kind scope keys (for example
  `truecost-statement-v1:<scope_digest>`, `metrics-summary-v1:<scope_digest>`,
  etc.). Visibility is chosen at creation and is immutable; there is one
  projection per scope key regardless of visibility. Reusing the same scope
  with a different visibility returns `AlreadyExists`; changed visibility or
  public metadata under the same idempotency key returns `IdempotencyConflict`;
  exact replay returns the original projection. Creating a Partner/Public
  variant of an already-Private scope or changing visibility in place is not
  included; that would require a separate owner decision/key scope change.
- **Persisted fields:** existing `Projection` fields `visibility`,
  `public_summary` and `public_consent` are populated from the validated
  inputs; no new stable-memory ID, field, record layout or migration is
  required because those fields and the visibility enum already exist. Existing
  stored Private summary records remain valid and unchanged.
- **Public query:** `analytics_public_projection` is unchanged. It continues to
  return the existing `PublicProjection` fields (`projection_key`,
  `organization_id`, `location_id`, `kind`, `source_digest`, `payload_digest`,
  `public_summary`, `published_at_ns`) only for Published + Public +
  explicit `public_consent` + non-empty `public_summary`, and `None` otherwise
  (Draft, Verified, Rejected, Private, Partner, missing, cross-tenant/wrong
  organization, no consent or empty summary). No raw summary entries, payload,
  evidence rows, actor fields or new public fields are exposed.
- **Snapshot/export:** existing summary `ReportSnapshot` and `ExportManifest`
  metadata rules are unchanged (`report_digest == payload_digest`,
  `format == Json`, `record_count == 1`, no artifact/file/R2/live export).
  Public visibility does not create or expose an export artifact.
- **Partner reads:** existing owner/member reads of `Projection` metadata
  continue; Partner visibility has no distinct partner query/reader in this
  slice (see section 6 owner confirmation; a real partner reader identity/
  consent mapping would need a separate privacy/consent scope).

## 4. Proposed consent-withdrawal / retract path for Public summaries

Existing lifecycle allows `reject` only from Draft/Verified; `Published` is
terminal and no method removes a Published projection from the public
allowlist. Because `analytics_public_projection` serves any Published + Public
+ consented summary record, Public visibility needs an owner-controlled
withdrawal path so consent/content can be retracted and rollback does not leave
a public record exposed.

Owner-selected bounded addition (confirmed 28 Dec 2026):

- New analytics method `analytics_retract_projection(input:
  ProjectionTransitionInput, idempotency_key: String) -> ResultProjection`
  (**27 → 28 analytics Candid methods; core stays 264 methods**).
- Scope guard: applies only when the loaded projection kind is one of the seven
  summary kinds above; other kinds return `InvalidInput` and are not changed by
  this slice.
- Authorization: authenticated caller with owner-only `ManageGovernance`
  through existing core-delegated `authorize_projection` (organization-level
  authorization for org-scoped `WorkflowOutboxSummary`, location-level for the
  other six kinds); registered-agent denial and cross-tenant/outsider denial
  apply. This is a privacy-withdrawal control so the organization/location
  owner may retract even if they created the projection (creator/reviewer
  separation remains unchanged for verify/reject/publish; existing Published
  state and audit history are retained).
- Behavior: requires existing bounded trimmed non-empty `reason`
  (`ProjectionTransitionInput`); transitions only `Published -> Rejected`
  (terminal); exact idempotency replay returns the original Rejected result;
  changed input/reason under the same key conflicts; retrying a new key on an
  already-Rejected/draft/verified projection is rejected without mutation.
  Records an append-only audit action `analytics_projection_retracted` with the
  existing receipt/audit pattern and persists the Rejected state across
  upgrade. `analytics_public_projection` immediately returns `None` because
  the status is Rejected; no deletion/retention change is introduced.
- Limitation: the projection key remains occupied after retraction (no
  delete/recreate); publishing a corrected Public summary for the same scope
  requires a separate owner-approved key/version decision.
- If the owner prefers not to add this method now, the alternative is to
  implement **Partner-only** visibility in this first slice and defer Public
  visibility until retract/withdrawal is separately scoped (section 6).

## 5. Proposed contract, budget, tests and rollback boundary

- **Contract change:** the seven summary Candid input record types and existing
  generated TypeScript bindings/client wrappers are extended with the new
  fields; `analytics_retract_projection` is added to `kokonut_analytics.did`
  if section 4 is confirmed. `python3 scripts/check_icp_contract.py`,
  `python3 scripts/icp_candid_metadata.py --check` and the generated-bindings
  diff gate must pass. No core method/Candid change is required; core stays
  **264 methods** and analytics becomes **28 methods** if retract is selected
  (otherwise 27 methods remain). No new stable-memory ID is allocated.
- **Budget:** measure the analytics and core manifest-equivalent artifacts at
  the reviewed implementation head. Current reference baseline at #511
  reviewed head `60a337f6` (ICP foundation run `52389114577`): core
  5,270,612 bytes / 5147.1 KiB (3044.9 KiB headroom under the owner-approved
  8192 KiB budget; 264 methods), analytics 1,122,370 bytes / 1096.1 KiB
  (27 methods). This slice authorizes no budget increase and must stop/return
  for owner decision if a measured artifact exceeds the current 8192 KiB
  budget.
- **Proposed tests:** focused unit/PocketIC coverage across the seven summary
  test suites and `analytics_registry.rs`: Private behavior unchanged; Partner
  create persists visibility with consent false/summary none and public query
  `None`; Public create requires trimmed non-empty summary + explicit consent,
  rejects mismatched fields before source calls, verifies/rejects/publishes with
  existing creator/reviewer separation, returns the existing `PublicProjection`
  only after publication, includes the operator summary + unchanged digests
  and no raw entries, rejects wrong organization/cross-tenant reads; canonical
  payload/source digest vectors and snapshot/export metadata unchanged across
  visibility values; visibility/public metadata included in idempotency replay/
  conflict and duplicate scope `AlreadyExists` even across visibility values;
  upgrade persistence preserves visibility/consent/summary; retract tests
  (owner-only authorization, summary-kind guard, Published-only transition,
  required reason, immediate public `None`, audit, replay/conflict, upgrade)
  if confirmed. Candid/meta/bindings check and frontend typecheck/rendered
  wrapper tests (and an owner-only retract control with reason/confirmation if
  UI is included) pass without claiming signed-in Orca acceptance or OD-02
  closure.
- **Rollback / legacy boundary:** revert implementation commit(s); existing
  Private summary records remain unchanged and metadata history is retained
  under the current retention posture. Before any code rollback, retract all
  Published Public summary projections through the new method (if selected),
  because existing storage read paths would otherwise continue to serve
  Published Public records through `analytics_public_projection`. No automatic
  TTL, legal-hold, deletion, binary/R2 artifact, legacy report/dashboard
  migration, consumer cutover or domain retirement is included. Legacy
  reporting/view/dashboard/export assets remain reference-only under existing
  OD-04/AR2 dispositions.

## 6. Owner confirmation requested (confirmed 28 Dec 2026)

- [x] Confirm the seven summary kinds and added creation fields
      (`visibility`, `public_summary`, `public_consent`) with the proposed
      validation rules, unchanged deterministic scope keys, one projection per
      scope key, and no in-place visibility change or Partner/Public variant
      key in this slice.
- [x] Confirm **Partner** visibility is a metadata label only using existing
      `ReadGovernance` owner/member reads; no new partner reader role/query,
      consent resolver or public exposure is included (or select a separate
      partner reader/consent scope instead).
- [x] Confirm **Public** visibility reuses the existing
      Published + Public + explicit `public_consent` + non-empty operator-
      authored `public_summary` gate and unchanged `analytics_public_projection`
      response, with no automatic summary generation/redaction/consent
      resolver, no raw payload/entries public release and no new public field.
- [x] Confirm the consent-withdrawal path choice: owner selected adding the
      owner-only summary-only `analytics_retract_projection` method (analytics
      27 → 28, Published → Rejected, required reason, audit, replay/conflict,
      immediate public `None`); Partner-only fallback is not selected.
- [x] Confirm Candid/meta/generated TS binding changes (analytics 27 → 28;
      core 264 unchanged), analytics/core manifest measurement within the
      current 8192 KiB budget with stop-if-over stop rule, proposed tests and
      rollback constraints.
- [x] Confirm the non-claims: no retention/TTL/legal-hold threshold, no
      binary/R2/live export, no partner reader identity/role, no legacy
      reporting parity or consumer cutover, no browser/OD-02 acceptance,
      production/deployment, legacy deletion or domain retirement is
      authorized or claimed.

## 7. Non-claims

This scope packet selects no legacy report/view/dashboard mapping, formula,
aggregation, rounding, retention/TTL/legal-hold threshold, binary media,
R2/object write, URL fetch, live export, production monitoring, reporting
parity, consumer cutover, partner reader identity, consent resolver/schema,
legacy deletion, domain retirement, production deployment or browser
acceptance. Implementation follows the owner confirmation above in the focused
implementation PR; all other existing owner gates remain open.
