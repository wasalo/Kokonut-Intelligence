# Traceability R5 provenance fields (OD-14)

**Status:** owner-selected bounded R5 contract recorded 23 Dec 2026;
**documentation-only scope record — no field, method, Candid/binding, chain
metadata or status lifecycle is implemented yet, and Traceability remains
evidence-collection / owner decision pending.** This document records the
confirmed owner contract for a separate focused implementation PR.

Source references:
`schemas/postgres/143_traceability.sql`,
`services/gateway/traceability.py`,
`rust/canisters/kokonut-core/src/lib.rs`,
`tests/fixtures/icp/traceability_crosswalk.json`,
`docs/refactor/icp/incremental-scope-traceability.md`,
`docs/refactor/icp/retirement/traceability.md`,
`docs/refactor/icp/owner-decision-packet.md`.

## Legacy source facts

Legacy `provenance_event` stores `batch_id`, `event_type VARCHAR(100)`,
`event_time TIMESTAMPTZ`, `actor_name VARCHAR(250)`, `actor_type VARCHAR(100)`,
`location_name VARCHAR(250)`, `gps_latitude NUMERIC(10,7)`,
`gps_longitude NUMERIC(10,7)`, `description TEXT`, `data JSONB`,
`evidence_urls JSONB`, `chain_verified BOOLEAN`, `onchain_tx_hash VARCHAR(100)`,
`immutable BOOLEAN DEFAULT TRUE`, `status VARCHAR(50)` constrained to
`recorded`/`verified`/`disputed`, `metadata`, `created_at`.

Core `ProvenanceLink` currently stores `provenance_key`, `linked_batch_key`,
`relationship`, `reason` (optional), `evidence_refs`, appended via
`add_provenance_link` under `farm_manage_access` with replay/conflict/audit/
paging/tenant isolation and upgrade persistence.

## Owner-selected contract (23 Dec 2026)

Owner selected **Option A — mapping plus optional location_name**:

| Field | Core representation | Validation / bounds |
|---|---|---|
| `location_name` | `Option<String>` on `ProvenanceLink` / `add_provenance_link` | optional; trimmed non-empty max 250 UTF-8 bytes |

Recorded mapping:

- `event_type` maps to `relationship`;
- `description` maps to `reason`;
- `evidence_urls` map to existing bounded `evidence_refs`;
- actor and event time use the append-only event envelope (`actor`,
  `occurred_at_ns`);
- `immutable` is not stored as a field because core events are append-only.

`add_provenance_link` adds optional `location_name` between `reason` and
`evidence_refs`; request canonicalization/replay/conflict and serde defaults
for existing stored `ProvenanceLink`/receipts are preserved. No new method,
status lifecycle or chain metadata is added; `farm_manage_access` and
registered-agent rejection remain.

## Deferred / out of scope

- Legacy `data` JSON, GPS latitude/longitude, `actor_name`/`actor_type`,
  `chain_verified`/`onchain_tx_hash`, `status`
  `recorded`/`verified`/`disputed`, metadata, arbitrary note blobs,
  chain calls/metadata, reporting/export parity, public projection, binary
  media and legacy deletion.

## Non-claims

- This scope record does not implement code, schema, Candid/bindings, formulas,
  chain integration, import, public reporting, retention policy, legacy
  deletion or domain retirement.
- No GPS scale, status lifecycle, chain metadata or reporting behavior is
  inferred beyond the recorded owner decision.
