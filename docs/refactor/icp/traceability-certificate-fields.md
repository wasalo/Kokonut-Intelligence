# Traceability R4 certificate non-chain fields (OD-14)

**Status:** owner-selected bounded R4 contract recorded and implemented 23 Dec
2026; **the bounded non-chain `Certificate` fields and Candid/meta/TS bindings
are implemented with PocketIC tests, while Traceability remains
evidence-collection / owner decision pending for R5, R7 and remaining gaps.**
This document records the confirmed owner contract and implementation
evidence.

Source references:
`schemas/postgres/143_traceability.sql`,
`services/gateway/traceability.py`,
`services/certificates/*`,
`rust/canisters/kokonut-core/src/lib.rs`,
`tests/fixtures/icp/traceability_crosswalk.json`,
`docs/refactor/icp/incremental-scope-traceability.md`,
`docs/refactor/icp/retirement/traceability.md`,
`docs/refactor/icp/owner-decision-packet.md`.

## Legacy source facts

Legacy `certification_verify` stores `location_id`, `certification_type_id`,
`batch_id`, `certificate_number VARCHAR(200)`, `issuing_body VARCHAR(200)`,
`issued_date DATE`, `expiry_date DATE`, `scope VARCHAR(100)`,
`scope_areas JSONB DEFAULT '[]'`, `verified BOOLEAN DEFAULT FALSE`,
`verified_by VARCHAR(200)`, `verified_at TIMESTAMPTZ`,
`chain_verified BOOLEAN DEFAULT FALSE`, `onchain_tx_hash VARCHAR(100)`,
`onchain_schema_uid VARCHAR(100)`, `document_url TEXT`,
`status VARCHAR(50)` constrained to
`pending`/`verified`/`expired`/`revoked`/`suspended`, `notes`,
`metadata`, `created_at`/`updated_at`.

Core `Certificate` currently stores `certificate_key`, `name`,
`issuing_body`, `certificate_number`, `issued_date`, `expiry_date`,
`evidence_refs`, `created_by`, appended via `record_certificate` under
`farm_review_access` with replay/conflict/audit/paging/tenant isolation and
upgrade persistence.

## Owner-selected contract (23 Dec 2026)

Owner selected **Option A — bounded non-chain metadata**:

| Field | Core representation | Validation / bounds |
|---|---|---|
| `scope` | `Option<String>` | optional; trimmed non-empty max 100 UTF-8 bytes |
| `scope_areas` | `Vec<String>` | optional/empty allowed; max 32 refs, each trimmed 1–120 UTF-8 bytes |
| `notes` | `Option<String>` | optional; trimmed non-empty max 4096 UTF-8 bytes |

- `document_url` maps to existing bounded `evidence_refs`; **no URL field is
  added**.
- `location_id` remains derived from the batch; `certification_type_id`
  reference table remains deferred under R7.
- `record_certificate` adds `scope`, `scope_areas` and `notes` between
  `expiry_date` and `evidence_refs`; request canonicalization/replay/conflict
  and serde defaults for existing stored `Certificate`/receipts are preserved.
  No new method, status lifecycle, verification workflow or chain metadata is
  added; `farm_review_access` and registered-agent rejection remain.

## Implementation evidence (23 Dec 2026)

- Core `Certificate` adds optional `scope` (max 100 bytes),
  `scope_areas` (empty allowed; max 32 refs each 1–120 bytes) and `notes`
  (max 4096 bytes); `record_certificate` accepts these three optional
  arguments between `expiry_date` and `evidence_refs` and validates bounds.
  No new service method is added (**230 core methods** unchanged);
  Candid/meta and generated TypeScript bindings are synced.
- `traceability_crosswalk.json` maps selected `certification_verify` columns to
  the bounded fields/evidence_refs and records deferred chain/verification/
  status columns; PocketIC coverage is in
  `rust/canisters/kokonut-core/tests/traceability.rs::traceability_r4_certificate_scope_notes_validate_replay_isolation_and_upgrade`.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4543.4 KiB**
  (4,652,414 bytes; **576.6 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `e41d96d22714b8d85c2d33b4f1f031c4be513d3780a39eca6782e169fa1b41d9`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut_core
  --test traceability` (3 passed), `python3 -m pytest
  tests/test_icp_contract.py tests/test_icp_traceability_crosswalk.py
  tests/test_icp_true_cost_crosswalk.py tests/test_icp_metric_fixtures.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (36 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (230
  core service methods, all three traceability PocketIC tests passed, 169
  upgrade tests passed (3 ignored)).

## Deferred / out of scope

- `chain_verified`, `onchain_tx_hash`, `onchain_schema_uid` and any chain
  call/receipt/anchor; no chain metadata is stored or invented.
- `verified_by`/`verified_at` actor/timestamp mapping, automatic expiry,
  metadata, `certification_type` reference table, certificate generation
  documents, media storage, reporting/export parity, public projection and
  legacy deletion remain deferred; Phase 9 R6b implements the closed
  `CertificateStatus` transition table without automatic expiry in
  [R6b status lifecycles](traceability-r6b-status-lifecycles.md).

## Non-claims

- This implementation record does not add schema migration, formulas, chain
  integration, import, public reporting, retention policy, legacy deletion or
  domain retirement, and does not claim production or live integration.
- No verification lifecycle, chain metadata or reporting behavior is inferred
  beyond the recorded owner decision.
