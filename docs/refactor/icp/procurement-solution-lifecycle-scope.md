# Procurement and solution lifecycle ICP scope (OD-09)

**Status:** owner scope decision and first-slice selections recorded 17 Dec
2026 — **include both** procurement/supplier comparison and solution lifecycle
in ICP scope. **No port, implementation, legacy deletion, script retirement or
candidate check change is made by this decision record.**

## Owner decision

Both candidate-only surfaces are confirmed in ICP scope, each requiring its
own focused scope/implementation PR before any port or retirement:

1. `scripts/check-procurement-supplier-comparison-disposable.py`
   (`services/analytics/procurement.py` supplier comparison): move from
   candidate-only owner-decision row to planned ICP scope; require source
   inventory, exact fields/formulas/units/currency policy, authorization,
   replay/paging, and a synthetic fixture before any port. Documentation-only
   source inventory and owner questions: [procurement/supplier comparison
   proposal](procurement-supplier-comparison-scope-proposal.md).
2. `scripts/check-solution-lifecycle-runtime-boundary-disposable.py`
   (`schemas/postgres/727_runtime_solution_lifecycle_read_only.sql`,
   `solution` and `solution_lifecycle_event` runtime boundary): move from
   candidate-only owner-decision row to planned ICP scope; require field/
   lifecycle/human-gate/authorization/audit and read-only boundary mapping
   before any port. Documentation-only source inventory and owner questions:
   [solution lifecycle scope proposal](solution-lifecycle-scope-proposal.md).

The first bounded implementation slices were selected on 17 Dec 2026:
procurement/supplier comparison limited to `supplier_profile` +
`supplier_quality_assessment` in the
[procurement/supplier comparison proposal](procurement-supplier-comparison-scope-proposal.md),
and solution lifecycle limited to canonical solution identity + append-only
`discovered` lifecycle events in the
[solution lifecycle scope proposal](solution-lifecycle-scope-proposal.md).
Separate focused implementation PRs are still required.

The other port-needed/partially-mapped OD-09 rows stay pending. No legacy
script/table/evidence is deleted by this scope record; candidate acceptance
mapping remains reference until each focused port is merged and verified.
