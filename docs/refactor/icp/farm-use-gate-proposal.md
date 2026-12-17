# Field Collector farm activity use-gate proposal (OD-06/G4)

**Status:** documentation-only proposal requested by owner 17 Dec 2026.
**No code, schema, consent or use-gate semantics are implemented; Farm
operations remains evidence-collection / owner decision pending.**
`outputs`/reported metrics, `updated_by`/`submitted_at` and other unlisted
legacy fields remain deferred.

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

## Decision requested

Choose one disposition before implementation:

1. **Keep Field Collector/import-layer owner scope (recommended default if no
   core model selected):** do not add `source_raw`/use-gate fields or predicate
   to core `FarmActivity`; keep intake/eligibility in legacy Field Collector
   and `kokonut_import`, with core retaining bounded source_record/evidence
   refs only. Document consumer cutover/rollback prerequisites.
2. **Model a bounded core gate:** owner specifies exact fields (for example
   source_form_id/form_version, collection ref, eligibility state/reason),
   who computes it, how consent/participant linkage is represented without
   private data, and which read/use/export paths enforce it; requires bounded
   representation, fail-closed tests, human review/consent rules and no raw
   JSON.
3. **Defer:** record no decision and leave gate open.

No option is selected by this proposal; no consent/privacy semantics or
retention policy are invented.
