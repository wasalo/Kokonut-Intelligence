# Traceability R6b remaining status lifecycles (Phase 9)

**Status:** owner-confirmed Phase 9 defaults recorded 27 Dec 2026 in
[remaining-slice contracts](phase-9-slice-contracts.md); bounded R6b status
lifecycles implemented in core 27 Dec 2026. Traceability remains
evidence-collection / owner decision pending; no production/live/browser/
reporting/retirement claim.

## Owner-confirmed contracts

All four lifecycles add a closed serde-default status enum on the record detail
(with default for pre-existing stored events), owner-only `ManageRegistry`
transition methods, mandatory bounded reason and evidence refs, idempotency
replay/conflict and audit. Each transition appends a typed append-only
`TraceabilityEvent` carrying the record key and `{ from, to }`; no new review
gate, reviewer separation rule, automatic time-based expiration, metadata or
public projection is added. Current lifecycle state is tracked in the internal
`TRACEABILITY_RECORD_STATUSES` map (memory ID 78) for transition guards, with
a batch-scoped fallback that initializes state from a pre-existing record event
after upgrade; original events and creation receipts remain immutable.

| Record | Enum / default | Allowed transitions | Terminal states |
|---|---|---|---|
| Custody | `CustodyStatus` / `Pending` | `Pending -> InTransit \| Cancelled`; `InTransit -> Received \| Rejected \| Cancelled` | `Received`, `Rejected`, `Cancelled` |
| Quality | `QualityStatus` / `Recorded` | `Recorded -> Reviewed \| Escalated \| Closed`; `Reviewed -> Escalated \| Closed`; `Escalated -> Closed` | `Closed` |
| Certificate | `CertificateStatus` / `Pending` | `Pending -> Verified \| Expired \| Revoked \| Suspended`; `Verified -> Expired \| Revoked \| Suspended`; `Suspended -> Verified \| Expired \| Revoked` | `Expired`, `Revoked` (no automatic expiry) |
| Provenance | `ProvenanceStatus` / `Recorded` | `Recorded -> Verified \| Disputed`; `Verified -> Disputed`; `Disputed -> Verified` | none |

Methods (all owner-only `ManageRegistry`, registered agents rejected):

- `transition_custody_status(organization_id, batch_key, custody_key, to, reason, evidence_refs, idempotency_key)` -> `CustodyStatusDetail { custody_key, from, to }` on `TraceabilityDetail::CustodyStatus` / `TraceabilityEventType::CustodyStatus`.
- `transition_quality_status(organization_id, batch_key, quality_key, to, reason, evidence_refs, idempotency_key)` -> `QualityStatusDetail { quality_key, from, to }`.
- `transition_certificate_status(organization_id, batch_key, certificate_key, to, reason, evidence_refs, idempotency_key)` -> `CertificateStatusDetail { certificate_key, from, to }`.
- `transition_provenance_status(organization_id, batch_key, provenance_key, to, reason, evidence_refs, idempotency_key)` -> `ProvenanceStatusDetail { provenance_key, from, to }`.

## Implementation evidence

- `rust/canisters/kokonut-core/src/lib.rs` adds the four status enums,
  `*StatusDetail` records, serde-default `status` fields on
  `Custody`/`Quality`/`Certificate`/`ProvenanceLink`, the four typed event
  detail/type variants, `TRACEABILITY_RECORD_STATUSES` state helpers and the
  four owner-only transition methods; existing create methods initialize the
  lifecycle state at the default. Detail `status` fields are the creation-time
  status (old events decode to the serde default); status transition events
  are the append-only authoritative history.
- Four new service methods are added (237 core methods total); Candid
  (`kokonut_core.did`), compact metadata (`kokonut_core.meta.did`) and generated
  TypeScript bindings are synced. No Candid method existed for these lifecycles
  before this slice.
- PocketIC coverage in
  `rust/canisters/kokonut-core/tests/traceability.rs::traceability_r6b_status_lifecycles_validate_transitions_replay_isolation_and_upgrade`
  covers create-time defaults, allowed chains, terminal/invalid transitions,
  reason/evidence bounds, replay and conflict for request/`reason`/`to`,
  owner-only member denial, absent-record NotFound, cross-tenant denial,
  colon-extended batch-key fallback scan denial, creation replay after
  transitions, original event status decoding, status event paging after
  upgrade and lifecycle state persistence across upgrade.
  Unit test `r6b_status_transition_matrices_are_closed_and_terminal` covers all
  enum transition matrices and defaults.
- Local verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut_core
  --test traceability` (6 passed) plus unit matrix test, contract check (237
  methods), crosswalk/retirement pytest, frontend typecheck and
  `FarmOperationsScreen` Vitest, tracked-secret scan, `git diff --check`.
  Manifest artifact size/hash and 5120 KiB budget are measured by ICP
  foundation CI at the reviewed head.

## Deferred / non-claims

- No new review/approval gate, reviewer separation requirement, automatic
  expiry timer, notification, chain call, metadata field, status getter, public
  projection, reporting/export parity, binary media, consumer cutover, legacy
  deletion, domain retirement, production or live integration is added or
  claimed. OD-02 browser acceptance and OD-04 retention/reporting gates remain
  open.
