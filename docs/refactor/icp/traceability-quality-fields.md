# Traceability R3 quality measurement fields (OD-14)

**Status:** owner-selected bounded R3 contract recorded 23 Dec 2026;
**documentation-only scope record — no field, method, Candid/binding, formula or
status lifecycle is implemented yet, and Traceability remains evidence-collection
/ owner decision pending.** This document records the confirmed owner contract
for a separate focused implementation PR.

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
- `record_quality` adds the optional fields between `reason` and
  `evidence_refs`; request canonicalization/replay/conflict and serde defaults
  for existing stored `Quality`/receipts are preserved. No new method,
  lifecycle/status transition, score formula/threshold, or authorization change
  is introduced; `farm_review_access` and registered-agent rejection remain.

## Deferred / out of scope

- Legacy status lifecycle `recorded`/`reviewed`/`escalated`/`closed`,
  metadata, source tags, reference `quality_grade` table, score formulas,
  thresholds, reporting/export parity, public projection, binary media and
  legacy deletion.
- No new storage map or Candid method; only bounded fields added to existing
  `Quality`/`record_quality` and bindings.

## Non-claims

- This scope record does not implement code, schema, Candid/bindings, formulas,
  import, public reporting, retention policy, legacy deletion or domain
  retirement.
- No score formula, threshold, lifecycle or metadata behavior is inferred
  beyond the recorded owner decision.
