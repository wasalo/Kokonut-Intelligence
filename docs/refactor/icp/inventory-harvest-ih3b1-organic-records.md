# Inventory IH3b-1 organic certification/transition/checklist/readiness records (Phase 9)

**Status:** owner-confirmed Phase 9 defaults recorded 27 Dec 2026 in
[remaining-slice contracts](phase-9-slice-contracts.md); bounded IH3b-1 records
implemented in core 27 Dec 2026. Inventory + harvest remains
evidence-collection / owner decision pending; no production/live/browser/
reporting/retirement claim; IH3b-1 boundary measurement recorded in
[IH3b-2 organic compliance](inventory-harvest-ih3b2-organic-compliance.md),
where the remaining confirmed organic records are implemented.

## Owner-confirmed scope

- Add four bounded core records with stable IDs/maps, owner-only `ManageRegistry`
  authoring, `ReadRegistry` reads, registered-agent rejection, replay/conflict,
  paging, audit, cross-tenant denial and upgrade persistence:
  - `OrganicCertificationRecord`: `certification_key`, location, required
    `standard` max 100 bytes, closed `OrganicCertificationType`
    (`Initial`/`Renewal`/`Extension`), optional `certification_body` max 200,
    optional YYYY-MM-DD `application_date`/`inspection_date`/
    `certification_date`/`expiration_date`, optional `certificate_number` max
    100, closed `OrganicCertificationStatus` (`Planned`/`Preparing`/`Submitted`/
    `Inspected`/`Certified`/`Suspended`/`Revoked`/`Expired`), optional closed
    `OrganicCertificationScope` (`Full`/`Partial`/`Transitioning`), bounded
    `scope_areas` refs (max 32 × 120 bytes), optional `notes` max 4096, bounded
    `evidence_refs` (max 32 × 120 bytes).
  - `OrganicTransitionPlan`: `plan_key`, location, optional plot (validated),
    required `standard` max 100, required `transition_start_date`, optional
    `expected_certification_date`, `current_year` `1..=5`, `total_years_required`
    `2..=5`, closed `OrganicTransitionStatus` (`Planned`/`Active`/`Paused`/
    `Completed`/`Failed`), five optional milestone dates, optional
    `readiness_score_hundredths: Option<u64>` `0..=10_000` exact hundredths (no
    default or formula/threshold), bounded `barriers` refs, optional `notes`,
    bounded `evidence_refs`.
  - `OrganicComplianceChecklist`: `checklist_key`, location, optional
    `certification_record_key` (must reference an existing same-org core
    certification record when present), required `inspection_date`, optional
    `inspector_name`/`inspector_organization` max 200, closed
    `OrganicInspectionType` (`Initial`/`Renewal`/`FollowUp`/`Unannounced`),
    bounded `checklist_items`, optional `findings` max 4096, bounded
    `non_conformances`/`corrective_actions_required`, optional `follow_up_date`,
    closed `OrganicChecklistResult` (`Pass`/`Conditional`/`Fail`/`Pending`),
    optional `notes`, bounded `evidence_refs`.
  - `OrganicReadinessAssessment`: `assessment_key`, location, required
    `assessment_date`, required `standard` max 100, ten optional score/percent
    fields as `Option<u64>` exact hundredths `0..=10_000` (absent `None`; zero
    preserved; no default/formula/threshold), bounded `barriers` and
    `recommendations` refs, optional `assessor` max 200, optional `notes` max
    4096.
- Methods: `create_`/`get_`/`list_` for each record (`create_*` takes input +
  idempotency key; `get_*` takes organization id + record key; `list_*` takes
  organization id + cursor + limit and returns `scanned`/next cursor).
  Maps append stable IDs **79–82** (`ORGANIC_CERTIFICATION_RECORDS`,
  `ORGANIC_TRANSITION_PLANS`, `ORGANIC_COMPLIANCE_CHECKLISTS`,
  `ORGANIC_READINESS_ASSESSMENTS`).
- Deferred/reference: `metadata`, `source_system`, `source_id`, `source_raw`,
  `certificate_url`/ANN fee, public views/projections, score/readiness formulas
  or thresholds, binary/photo media, URL fetching; booleans/enums have no
  invented defaults.

## Implementation evidence

- Core adds the enums/input/record/page structs, four create/get/list method
  groups (12 new service methods; **249 core service methods**), fixed-map
  persistence, validation/bounds helpers and audit actions. Candid
  (`kokonut_core.did`), compact metadata (`kokonut_core.meta.did`) and generated
  TypeScript bindings are synced; `scripts/normalize-generated-bindings.py`
  preserves explicit zero values for all new optional numeric score fields.
- PocketIC coverage in
  `rust/canisters/kokonut-core/tests/inventory_harvest.rs::inventory_ih3b1_organic_records_validate_replay_isolation_paging_and_upgrade`
  covers populated/minimal records, optional None/zero preservation, date/
  string/ref/year/score bounds, duplicate key `AlreadyExists`, replay/conflict,
  missing-location and missing-certification-reference `NotFound`, owner-only
  write denial, member reads, cross-tenant denial, cursor paging, paged lists
  after upgrade and create replay/persistence after upgrade.
- Local verification (implementation head): `cargo fmt --all --check`, `cargo
  clippy --locked -p kokonut_core --tests -- -D warnings`, focused
  `inventory_harvest` PocketIC test, contract/metadata checks, crosswalk/
  retirement pytest, frontend typecheck/tests, tracked-secret scan and
  `git diff --check`. Manifest artifact size/hash and 5120 KiB budget are
  measured by ICP foundation CI at the reviewed head (4949.0 KiB / 171.0 KiB
  headroom measured at the reviewed IH3b-1 head); IH3b-2 prohibited substance/
  buffer zone/input audit is implemented in
  [IH3b-2 organic compliance](inventory-harvest-ih3b2-organic-compliance.md)
  after that boundary measurement.

## Non-claims

- No readiness/risk/compliance formula or threshold, default score, metadata or
  source raw JSON, certificate/media generation, URL fetching, public
  projection, reporting/export parity, consumer cutover, legacy deletion,
  domain retirement, production or live integration is added or claimed.
  OD-02 browser acceptance and OD-04 retention/reporting gates remain open.
