# Traceability batch lifecycle contract (OD-14 R6)

**Status:** owner-selected R6 contract recorded and implemented in core
(`Batch.status`, `transition_batch_status`, append-only `BatchStatus`
traceability events); Traceability remains evidence-collection / owner
decision pending. R1–R5 fields and R7 secondary/consumer/reporting scope remain
deferred/pending; Phase 9 R6b remaining custody/quality/certificate/provenance
status lifecycles are implemented separately in
[R6b status lifecycles](traceability-r6b-status-lifecycles.md).

## Owner-selected contract

- Add closed `BatchStatus` values: `Active`, `InTransit`, `Delivered`,
  `Consumed`, `Rejected`, `Expired`.
- Add `status: BatchStatus` to core `Batch`, defaulting to `Active` for new and
  legacy/pre-existing records (serde default for old stored records).
- Each transition appends a `BatchStatus` `TraceabilityEvent` carrying
  `detail = BatchStatusDetail { from, to }`; existing event envelope supplies
  actor `Principal`, required `reason`, optional bounded `evidence_refs` and
  `occurred_at_ns`; existing idempotency/receipt replay/conflict, paging,
  cross-tenant denial, upgrade persistence and no public projection remain.
- Allowed transitions and terminal states:
  - `Active -> InTransit | Consumed | Rejected | Expired`
  - `InTransit -> Delivered | Rejected | Expired`
  - `Delivered -> Consumed | Rejected | Expired`
  - `Consumed`, `Rejected`, `Expired` are terminal (no outgoing transitions)
  - no other transitions are accepted.
- Actor authority: existing traceability authoring guard (`ManageRegistry`,
  owner only); registered agents rejected; independent-reviewer gate is **not**
  added for batch status transitions; independent human review remains the
  existing traceability/domain governance where separately required.
- Reason is mandatory for every transition; evidence refs are bounded using
  existing traceability evidence bounds.
- No custody/quality/certificate/provenance status lifecycles are added in this
  slice; no chain metadata/public view/consumer cutover is implied.
