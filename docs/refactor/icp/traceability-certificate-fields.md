# Traceability R4 certificate non-chain fields (OD-14)

**Status:** owner-selected bounded R4 contract recorded 23 Dec 2026;
**documentation-only scope record — no field, method, Candid/binding, chain
metadata or status lifecycle is implemented yet, and Traceability remains
evidence-collection / owner decision pending.** This document records the
confirmed owner contract for a separate focused implementation PR.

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

## Deferred / out of scope

- `chain_verified`, `onchain_tx_hash`, `onchain_schema_uid` and any chain
  call/receipt/anchor; no chain metadata is stored or invented.
- `verified`, `verified_by`, `verified_at`, status lifecycle
  `pending`/`verified`/`expired`/`revoked`/`suspended`, metadata,
  `certification_type` reference table, certificate generation documents,
  media storage, reporting/export parity, public projection and legacy deletion.

## Non-claims

- This scope record does not implement code, schema, Candid/bindings, formulas,
  chain integration, import, public reporting, retention policy, legacy
  deletion or domain retirement.
- No verification lifecycle, chain metadata or reporting behavior is inferred
  beyond the recorded owner decision.
