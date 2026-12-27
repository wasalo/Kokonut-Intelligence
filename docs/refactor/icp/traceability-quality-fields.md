# Traceability R3 quality measurement fields (OD-14)

**Status:** owner-selected bounded R3 contract recorded and implemented 23 Dec
2026; **the bounded `Quality` fields and `QualityMeasurementsInput` contract
are implemented with Candid/meta/TS bindings and PocketIC tests, while
Traceability remains evidence-collection / owner decision pending for R4/R5,
R7 and remaining gaps.** This document records the confirmed owner contract
and implementation evidence.

Source references:
`schemas/postgres/143_traceability.sql`,
`services/gateway/traceability.py`,
`services/analytics/traceability.py`,
`rust/canisters/kokonut-core/src/lib.rs`,
`tests/fixtures/icp/traceability_crosswalk.json`,
`docs/refactor/icp/incremental-scope-traceability.md`,
`docs/refactor/icp/retirement/traceability.md`,
`docs/refactor/icp/owner-decision-packet.md`.

## Legacy source facts

Legacy `quality_inspection` stores `inspection_date TIMESTAMPTZ`,
`inspector_name`/`inspector_org VARCHAR(250)`, `inspection_point VARCHAR(100)`
(check harvest/receiving/processing/pre_dispatch/delivery/retail), `overall_grade`,
`score NUMERIC(5,2)` (0..100 check), `moisture_pct`,
`foreign_material_pct`, `temperature_c`, `appearance_score`,
`freshness_score`, `size_uniformity` (all `NUMERIC(5,2)`),
`defect_count INTEGER DEFAULT 0`, `defect_notes`, `passed BOOLEAN`,
`rejection_reason`, `corrective_action`, `evidence_urls JSONB`,
`status VARCHAR(50)` constrained to `recorded`/`reviewed`/`escalated`/`closed`,
`notes`, `metadata`, `created_at`/`updated_at`.

Core `Quality` currently stores `quality_key`, `inspection_point`, `passed`,
`grade`, `reason` (optional), and `evidence_refs`, appended via
`record_quality` under `farm_review_access` with replay/conflict/audit/paging/
tenant isolation and upgrade persistence.

## Owner-selected contract (23 Dec 2026)

Owner selected **Option A — bounded quality measurements**:

| Field | Core representation | Validation / bounds |
|---|---|---|
| `inspector_name` | `Option<String>` | optional; trimmed non-empty max 250 UTF-8 bytes |
| `inspector_org` | `Option<String>` | optional; trimmed non-empty max 250 UTF-8 bytes |
| `score_scaled` | `Option<u64>` | optional; exact `10^-2`; range `0..=10,000` (legacy 0..100) |
| `moisture_pct_scaled` | `Option<i64>` | optional; exact `10^-2`; range `-99,999..=99,999` (legacy NUMERIC(5,2)) |
| `foreign_material_pct_scaled` | `Option<i64>` | as above |
| `temperature_c_scaled` | `Option<u64>` | optional; exact `10^-2`; range `0..=99,999` (non-negative; negative values reject) |
| `appearance_score_scaled` | `Option<i64>` | optional; exact `10^-2`; range `-99,999..=99,999` |
| `freshness_score_scaled` | `Option<i64>` | as above |
| `size_uniformity_scaled` | `Option<i64>` | as above |
| `defect_count` | `Option<u32>` | optional; non-negative; zero allowed |
| `defect_notes` | `Option<String>` | optional; trimmed non-empty max 4096 UTF-8 bytes |
| `corrective_action` | `Option<String>` | optional; trimmed non-empty max 4096 UTF-8 bytes |
| `notes` | `Option<String>` | optional; trimmed non-empty max 4096 UTF-8 bytes |

- Existing `inspection_point`, `passed`, `grade` (maps legacy `overall_grade`),
  `reason` (maps legacy `rejection_reason`) and `evidence_refs` (maps legacy
  `evidence_urls`) remain unchanged.
- `inspection_date` maps to the append-only event observed time
  (`occurred_at_ns`); no separate inspection-date field is added.
- `record_quality` adds an optional bounded `QualityMeasurementsInput` record
  argument between `reason` and `evidence_refs` carrying the 13 selected
  optional fields (Candid update tuple arity limit; selected field names and
  bounds are unchanged). Request canonicalization/replay/conflict and serde
  defaults for existing stored `Quality`/receipts are preserved. No new method,
  lifecycle/status transition, score formula/threshold, or authorization change
  is introduced; `farm_review_access` and registered-agent rejection remain.

## Implementation evidence (23 Dec 2026)

- Core `Quality` adds the 13 bounded optional fields and a
  `QualityMeasurementsInput` Candid record; `record_quality` accepts
  `Option<QualityMeasurementsInput>` between `reason` and `evidence_refs` and
  validates every field bound. No new service method is added (**230 core
  methods** unchanged); Candid/meta and generated TypeScript bindings are
  synced.
- `traceability_crosswalk.json` maps the selected `quality_inspection`
  columns to the new bounded fields and records deferred columns/statuses;
  PocketIC coverage is in
  `rust/canisters/kokonut-core/tests/traceability.rs::traceability_r3_quality_measurements_validate_replay_isolation_and_upgrade`.
- Budget: manifest-equivalent `kokonut_core` Wasm is **4539.5 KiB**
  (4,648,442 bytes; **580.5 KiB** headroom under the owner-raised 5120 KiB
  budget), SHA-256
  `9c0dddbb23790ebd1a0a381b31c359116eef06b41cafdda27168ee2d103931b7`.
- Verification: `cargo fmt --all --check`, `cargo clippy --locked -p
  kokonut_core --tests -- -D warnings`, `cargo test --locked -p kokonut_core
  --test traceability` (2 passed), `python3 -m pytest
  tests/test_icp_contract.py tests/test_icp_traceability_crosswalk.py
  tests/test_icp_true_cost_crosswalk.py tests/test_icp_metric_fixtures.py
  tests/test_icp_retirement_evidence.py
  tests/test_icp_candidate_check_mapping.py -q` (36 passed), frontend
  `npm run typecheck`, `npm test` (262 passed) and `npm run build`,
  retirement evidence/fixture checks, `scripts/check-tracked-secrets.sh`,
  `git diff --check`, and full `./scripts/ci-icp-pocket-ic.sh` exit 0 (230
  core service methods, both traceability tests passed, 169 upgrade tests
  passed (3 ignored)).

## Deferred / out of scope

- Legacy status lifecycle and review gate details: Phase 9 R6b implements the
  closed `QualityStatus` lifecycle in
  [R6b status lifecycles](traceability-r6b-status-lifecycles.md) without new
  review evidence/separation gates; metadata, source tags, reference
  `quality_grade` table, score formulas, thresholds, reporting/export parity,
  public projection, binary media and legacy deletion remain deferred.
- No new storage map or Candid method; only bounded fields added to existing
  `Quality`/`record_quality` and bindings.

## Non-claims

- This implementation record does not add schema migration, formulas, import,
  public reporting, retention policy, legacy deletion or domain retirement, and
  does not claim production or live integration.
- No score formula, threshold, lifecycle or metadata behavior is inferred
  beyond the recorded owner decision.
