# Field Collector farm activity use-gate proposal (OD-06/G4)

**Status:** owner disposition recorded 17 Dec 2026 — **Option 1: keep Field
Collector/import-layer owner scope**. No core schema, use-gate fields,
predicate, consent semantics or code are added; Farm operations remains
evidence-collection / owner decision pending for other gaps. `outputs`/reported
metrics, `updated_by`/`submitted_at` and other unlisted legacy fields remain
deferred.

## Legacy source facts

`schemas/postgres/386_farm_activity_consent_use_gate.sql` defines
`farm_activity_source_eligible_for_use(source_system, source_id, source_raw,
location_id)`:

- non-`field_collector` rows return `TRUE` (existing governance path);
- Field Collector rows require valid `source_raw` object with
  `form_id = 'farm_activity_v1'`, `offline_collection_id == source_id`,
  non-empty `form_version`, source UUID valid;
- matching `offline_collection` in same location, matching form/version,
  `collection_type='farm_activity'`, `sync_status='synced'`,
  `form_validation_status='active'`, `form_review_required=FALSE`;
- matching active `mobile_form_version` revision and
  `v_mobile_collection_use_eligibility.eligible_for_use IS TRUE`
  (participant/consent eligibility);
- update guards block content/productive-status changes when ineligible;
  Directus read gate and dashboard queries use the predicate; failed
  eligibility is fail-closed while canonical records remain available to
  authorized private operator review/retention paths.

## Decision recorded (17 Dec 2026)

**Owner selected Option 1 — keep Field Collector/import-layer owner scope:**

- Do not add `source_raw`, use-gate fields, eligibility state/reason or the
  legacy predicate to core `FarmActivity`.
- Intake, Field Collector promotion and use-gate/consent eligibility remain in
  legacy Field Collector and `kokonut_import`; core retains bounded
  `source_record`/`source_version`/`evidence_refs` only.
- `outputs`/reported metrics, `updated_by`/`submitted_at` and other unlisted
  legacy fields remain deferred/unmodeled.
- Consumer cutover prerequisite: before any legacy `/field/records` or intake
  route retirement, the owner must record cutover/rollback prerequisites for
  Field Collector/import-layer scope, including how eligible-use enforcement
  stays on the legacy/import path and how authorized private operator
  review/retention paths continue; no legacy route, hook, dashboard, predicate
  or table is deleted by this decision.

Options 2 (bounded core gate) and 3 (defer) were not selected; no consent,
privacy or retention semantics are invented.
