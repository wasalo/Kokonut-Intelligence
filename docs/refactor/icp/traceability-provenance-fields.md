# Traceability R5 provenance fields (OD-14)

**Status:** owner-selected bounded R5 contract recorded and implemented 23 Dec
2026; **the optional `location_name` field, documented mapping and
Candid/meta/TS bindings are implemented with PocketIC tests, while
Traceability remains evidence-collection / owner decision pending for R7 and
remaining gaps.** This document records the confirmed owner contract and
implementation evidence.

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

## Implementation evidence (23 Dec 2026)

- Core `ProvenanceLink` adds optional `location_name` (max 250 bytes);
  `add_provenance_link` accepts the optional argument between `reason` and
  `evidence_refs` and validates the bound. No new service method is added
  (**230 core methods** unchanged); Candid/meta and generated TypeScript
  bindings are synced.
- `traceability_crosswalk.json` records event_type→relationship,
  description→reason, evidence_urls→evidence_refs, actor/event_time envelope
  mapping and the optional location_name field; PocketIC coverage is in
  `rust/canisters/kokonut-core/tests/traceability.rs::traceability_r5_provenance_location_name_validate_replay_isolation_and_upgrade`.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4544.4 KiB**
  (4,653,486 bytes; **575.6 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `72427822a4b967cdc10737c7da3d6e3b5bacfedc4a6dbf4c43de2705d0224562`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut_core
  --test traceability` (4 passed), `python3 -m pytest
  tests/test_icp_contract.py tests/test_icp_traceability_crosswalk.py
  tests/test_icp_true_cost_crosswalk.py tests/test_icp_metric_fixtures.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (36 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (230
  core service methods, all four traceability PocketIC tests passed, 169
  upgrade tests passed (3 ignored)).

## Deferred / out of scope

- Legacy `data` JSON, GPS latitude/longitude, `actor_name`/`actor_type`,
  `chain_verified`/`onchain_tx_hash`, metadata, arbitrary note blobs,
  chain calls/metadata, reporting/export parity, public projection, binary
  media and legacy deletion remain deferred; Phase 9 R6b implements the closed
  `ProvenanceStatus` lifecycle (`recorded`/`verified`/`disputed`) in
  [R6b status lifecycles](traceability-r6b-status-lifecycles.md).

## Non-claims

- This implementation record does not add schema migration, formulas, chain
  integration, import, public reporting, retention policy, legacy deletion or
  domain retirement, and does not claim production or live integration.
- No GPS scale, status lifecycle, chain metadata or reporting behavior is
  inferred beyond the recorded owner decision.
