# Traceability R7 secondary records and consumers disposition (OD-14)

**Status:** owner-disposed deferred reporting/consumer scope recorded 23 Dec
2026; **no new reference/food-safety record, schema, view, consumer cutover,
public projection, reporting parity or legacy deletion is approved or
implemented by this record; Traceability remains evidence-collection / owner
decision pending.**

Source references:
`schemas/postgres/143_traceability.sql`,
`schemas/seeds/143_traceability.sql`,
`tests/fixtures/icp/traceability_crosswalk.json`,
`services/analytics/traceability.py`,
`services/export/*`,
`services/certificates/*`,
`services/workflow_specs/traceability_batch.py`,
`docs/refactor/icp/reporting-consumer-mapping-traceability.md`,
`docs/refactor/icp/reporting-export-retention-disposition.md`,
`docs/refactor/icp/traceability-role-capability-mapping.md`,
`docs/refactor/icp/owner-decision-packet.md`.

## Owner disposition (23 Dec 2026)

Owner selected **defer R7 reporting/consumer scope** under OD-04/OD-14:

- `certification_type`, `quality_grade`, `food_safety_record`, legacy views
  `v_batch_provenance`, `v_certification_status`, `v_cold_chain_log`,
  analytics/export/certificate consumers, Gateway route scopes/operator roles
  and workflow spec transitions remain legacy/reference-only for this phase;
  no new core reference/food-safety schema, view, public projection or
  consumer cutover is added.
- Existing role/capability mapping in
  [traceability-role-capability-mapping.md](traceability-role-capability-mapping.md)
  is retained without change or new authority.
- OD-04 minimal batch posture remains: mapping docs only; legacy
  reports/exports/dashboards reference; ClickHouse TTL pruning disabled;
  metadata-only export manifests; no binary/R2/object writes; no
  retention/legal-hold threshold approved; no reporting parity/cutover.
- G4 reporting/export/certificate/analytics/chain consumer parity remains open
  for a separate owner decision; no legacy asset is deleted or rewritten.

## Non-claims

- This disposition does not implement code, schema, Candid/bindings, views,
  consumer cutover, public projection, reporting parity, chain integration,
  retention policy, legacy deletion or domain retirement.
- No consumer, role, retention or reporting behavior is inferred beyond the
  recorded owner decision.
